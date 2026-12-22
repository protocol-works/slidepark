//! The audio device: every sound decoded into memory at start-up, the beds and loops started
//! once and left running at their levels, and one-shots started as the director cues them.
//! This is the only file that knows the audio library.

use std::io::Cursor;
use std::time::Duration;

use kira::effect::compressor::CompressorBuilder;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::track::MainTrackBuilder;
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Easing, Panning, Tween};

use super::ASSET_DIR;
use super::cue::{BEDS, Cue, LOOPS, LoopLevel, Mix, Sound};
use super::mix::placed;
use crate::files::Files;

/// Level of the whole mix, dB. The assets are normalised per category with headroom; this
/// leaves room for several to play at once, and the compressor catches the rest.
const MASTER_DB: f32 = -4.0;

/// Seconds over which a loop follows a change of level (no zipper noise, no clicks).
const FOLLOW: Duration = Duration::from_millis(120);

/// A level change smaller than this, dB, is not sent to the mixer.
const SEND_DB: f32 = 0.2;

/// Linear gain to decibels, floored at silence.
fn db(gain: f32) -> f32 {
    if gain <= 0.001 {
        Decibels::SILENCE.0
    } else {
        (20.0 * gain.log10()).max(Decibels::SILENCE.0)
    }
}

fn tween(duration: Duration) -> Tween {
    Tween {
        duration,
        easing: Easing::Linear,
        ..Tween::default()
    }
}

/// A running loop and what was last sent to it.
struct Running {
    handle: StaticSoundHandle,
    db: f32,
    pan: f32,
    rate: f32,
}

impl Running {
    fn set(&mut self, db_now: f32, pan: f32, rate: f32) {
        // Silence is always sent exactly, so a loop does not hang on at a whisper.
        let silent = db_now <= Decibels::SILENCE.0;
        if (db_now - self.db).abs() > SEND_DB || (silent && self.db > Decibels::SILENCE.0) {
            self.handle.set_volume(db_now, tween(FOLLOW));
            self.db = db_now;
        }
        if (pan - self.pan).abs() > 0.02 {
            self.handle.set_panning(pan, tween(FOLLOW));
            self.pan = pan;
        }
        if (rate - self.rate).abs() > 0.005 {
            self.handle
                .set_playback_rate(f64::from(rate), tween(FOLLOW));
            self.rate = rate;
        }
    }
}

/// The open audio device and the decoded sounds.
/// Every sound, decoded: by [`Sound::index`], one entry per variant.
pub struct Bank(Vec<Vec<StaticSoundData>>);

/// Decodes [`Sound::ALL`] a few files at a time so the browser's loading screen stays
/// responsive while tuning the sound.
pub struct BankLoader {
    decoded: Vec<Vec<StaticSoundData>>,
}

impl BankLoader {
    /// Starts an empty loader ready to decode [`Sound::ALL`] in order.
    pub fn new() -> Self {
        Self {
            decoded: Vec::with_capacity(Sound::ALL.len()),
        }
    }

    /// `(decoded, total)` sound count so far.
    pub fn progress(&self) -> (usize, usize) {
        (self.decoded.len(), Sound::ALL.len())
    }

    /// Decodes up to `count` more sounds from `files`. Returns `Ok(true)` once every sound
    /// in [`Sound::ALL`] has been decoded.
    pub fn step(&mut self, files: &Files, count: usize) -> Result<bool, String> {
        let limit = (self.decoded.len() + count.max(1)).min(Sound::ALL.len());
        while self.decoded.len() < limit {
            let sound = Sound::ALL[self.decoded.len()];
            self.decoded.push(load(files, sound)?);
        }
        Ok(self.decoded.len() >= Sound::ALL.len())
    }

    /// Turns the completed loader into a [`Bank`].
    pub fn finish(self) -> Bank {
        Bank(self.decoded)
    }
}

impl Default for BankLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl Bank {
    /// Decodes every sound from `audio/` in `files`. Fails when a file is missing or
    /// unreadable.
    pub fn load(files: &Files) -> Result<Self, String> {
        let mut loader = BankLoader::new();
        loader.step(files, Sound::ALL.len())?;
        Ok(loader.finish())
    }
}

pub struct Output {
    manager: AudioManager<DefaultBackend>,
    bank: Vec<Vec<StaticSoundData>>,
    beds: Vec<Running>,
    loops: Vec<Running>,
    muted: bool,
    volume: f32,
}

impl Output {
    /// Opens the default output device and starts the beds and loops of `bank`, silent.
    /// Fails when there is no device.
    pub fn open(bank: Bank, muted: bool) -> Result<Self, String> {
        let Bank(bank) = bank;
        let main = MainTrackBuilder::new()
            .volume(if muted {
                Decibels::SILENCE.0
            } else {
                MASTER_DB
            })
            .with_effect(
                CompressorBuilder::new()
                    .threshold(-12.0)
                    .ratio(6.0)
                    .attack_duration(Duration::from_millis(5))
                    .release_duration(Duration::from_millis(150)),
            );
        let mut manager = AudioManager::<DefaultBackend>::new(AudioManagerSettings {
            main_track_builder: main,
            ..AudioManagerSettings::default()
        })
        .map_err(|e| format!("cannot open the audio device: {e}"))?;
        let mut start = |sound: Sound| -> Result<Running, String> {
            let data = bank
                .get(sound.index())
                .and_then(|v| v.first())
                .ok_or_else(|| format!("{sound:?} is not loaded"))?
                .loop_region(..)
                .volume(Decibels::SILENCE);
            let handle = manager
                .play(data)
                .map_err(|e| format!("cannot play {sound:?}: {e}"))?;
            Ok(Running {
                handle,
                db: Decibels::SILENCE.0,
                pan: 0.0,
                rate: 1.0,
            })
        };
        let beds = BEDS
            .iter()
            .map(|s| start(*s))
            .collect::<Result<Vec<_>, _>>()?;
        let loops = LOOPS
            .iter()
            .map(|s| start(*s))
            .collect::<Result<Vec<_>, _>>()?;
        Ok(Self {
            manager,
            bank,
            beds,
            loops,
            muted,
            volume: 1.0,
        })
    }

    /// Whether the output is muted.
    pub fn muted(&self) -> bool {
        self.muted
    }

    /// Applies the current mute + volume level to the main track.
    fn apply_master(&mut self, duration_ms: u64) {
        let level = if self.muted || self.volume <= 0.001 {
            Decibels::SILENCE.0
        } else {
            MASTER_DB + db(self.volume)
        };
        self.manager
            .main_track()
            .set_volume(level, tween(Duration::from_millis(duration_ms)));
    }

    /// Mutes or unmutes with a short fade.
    pub fn set_muted(&mut self, muted: bool) {
        if muted != self.muted {
            self.muted = muted;
            self.apply_master(250);
        }
    }

    /// Sets master output volume in `0.0..=1.0`.
    pub fn set_volume(&mut self, volume: f32) {
        let clamped = if volume.is_finite() {
            volume.clamp(0.0, 1.0)
        } else {
            1.0
        };
        if (clamped - self.volume).abs() > 1e-4 {
            self.volume = clamped;
            self.apply_master(80);
        }
    }

    /// Sends one frame of `mix` to the mixer.
    pub fn apply(&mut self, mix: &Mix) {
        for (running, gain) in self.beds.iter_mut().zip(mix.beds) {
            running.set(db(gain), 0.0, 1.0);
        }
        for (running, level) in self.loops.iter_mut().zip(&mix.loops) {
            let (pan, gain) = place(mix, level);
            running.set(db(gain), pan, level.rate);
        }
        for cue in &mix.cues {
            self.play(mix, cue);
        }
    }

    fn play(&mut self, mix: &Mix, cue: &Cue) {
        let (pan, distance_gain) = match cue.at {
            Some(at) => placed(&mix.listener, at, cue.size),
            None => (0.0, 1.0),
        };
        let gain = cue.gain * distance_gain;
        if gain <= 0.001 {
            return;
        }
        let Some(variants) = self.bank.get(cue.sound.index()) else {
            return;
        };
        let count = variants.len().max(1) as u32;
        let Some(data) = variants.get((cue.variant % count) as usize) else {
            return;
        };
        let data = data
            .volume(db(gain))
            .panning(Panning(pan))
            .playback_rate(f64::from(cue.rate.clamp(0.25, 4.0)));
        // A full mixer drops the sound; there is nothing better to do mid-frame.
        let _ = self.manager.play(data);
    }
}

/// Pan and gain of a loop for this frame's listener.
fn place(mix: &Mix, level: &LoopLevel) -> (f32, f32) {
    match level.at {
        Some(at) => {
            let (pan, g) = placed(&mix.listener, at, level.size);
            (pan, level.gain * g)
        }
        None => (0.0, level.gain),
    }
}

/// Decodes every variant of `sound` from `audio/` in `files`.
fn load(files: &Files, sound: Sound) -> Result<Vec<StaticSoundData>, String> {
    let (stem, variants) = sound.file();
    // FLAC throughout: sample-exact loop points, and short files stay small.
    let names: Vec<String> = if variants == 0 {
        vec![format!("{ASSET_DIR}/{stem}.flac")]
    } else {
        (1..=variants)
            .map(|i| format!("{ASSET_DIR}/{stem}_{i}.flac"))
            .collect()
    };
    names
        .iter()
        .map(|name| {
            let bytes = files.read(name).map_err(|e| e.to_string())?;
            StaticSoundData::from_cursor(Cursor::new(bytes))
                .map_err(|e| format!("{}: {e}", files.describe(name)))
        })
        .collect()
}
