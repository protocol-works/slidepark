//! The audio device: every sound decoded into memory at start-up, the beds and loops started
//! once and left running at their levels, and one-shots started as the director cues them.
//! This is the only file that knows the audio library.

use std::io::Cursor;
use std::time::Duration;

use kira::effect::compressor::CompressorBuilder;
use kira::sound::static_sound::{StaticSoundData, StaticSoundHandle};
use kira::track::{MainTrackBuilder, TrackBuilder, TrackHandle};
use kira::{AudioManager, AudioManagerSettings, Decibels, DefaultBackend, Easing, Panning, Tween};

use super::ASSET_DIR;
use super::cue::{BEDS, Cue, LOOPS, LoopLevel, Mix, Sound};
use super::mix::placed;
use super::speech::{Recording, Saying};
use crate::files::Files;
use crate::narrator;

/// Level of the whole mix, dB. The assets are normalised per category with headroom; this
/// leaves room for several to play at once, and the compressor catches the rest.
const MASTER_DB: f32 = -4.0;

/// Seconds over which a loop follows a change of level (no zipper noise, no clicks).
const FOLLOW: Duration = Duration::from_millis(120);

/// A level change smaller than this, dB, is not sent to the mixer.
const SEND_DB: f32 = 0.2;

/// How far everything else goes down while the narrator speaks, dB, and in what time it goes down
/// and comes back.
const MAKES_WAY: (f32, Duration, Duration) =
    (-5.0, Duration::from_millis(350), Duration::from_millis(900));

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
    /// Whether it begins at its beginning when it is heard again: a tune does.
    begins: bool,
}

impl Running {
    fn set(&mut self, db_now: f32, pan: f32, rate: f32) {
        // Silence is always sent exactly, so a loop does not hang on at a whisper.
        let silent = db_now <= Decibels::SILENCE.0;
        if self.begins && !silent && self.db <= Decibels::SILENCE.0 {
            self.handle.seek_to(0.0);
        }
        if (db_now - self.db).abs() > SEND_DB || (silent && self.db > Decibels::SILENCE.0) {
            self.handle.set_volume(db_now, tween(FOLLOW));
            self.db = db_now;
        }
        if (pan - self.pan).abs() > 0.02 {
            self.handle.set_panning(pan, tween(FOLLOW));
            self.pan = pan;
        }
        // A thirtieth of a semitone: what rises slowly must not go up in steps.
        if (rate - self.rate).abs() > 0.002 * self.rate {
            self.handle
                .set_playback_rate(f64::from(rate), tween(FOLLOW));
            self.rate = rate;
        }
    }
}

/// Every sound, decoded.
pub struct Bank {
    /// By [`Sound::index`], one entry per variant.
    sounds: Vec<Vec<StaticSoundData>>,
    /// What the narrator says, in the order of [`narrator::lines`], as far as it is recorded.
    voice: Vec<Option<Recording>>,
}

/// Decodes [`Sound::ALL`] and the narrator's recordings a few files at a time so the browser's loading screen stays
/// responsive while tuning the sound.
pub struct BankLoader {
    decoded: Vec<Vec<StaticSoundData>>,
    voice: Vec<Option<Recording>>,
}

impl BankLoader {
    /// Starts an empty loader ready to decode [`Sound::ALL`] in order.
    pub fn new() -> Self {
        Self {
            decoded: Vec::with_capacity(Sound::ALL.len()),
            voice: Vec::with_capacity(narrator::COUNT),
        }
    }

    /// `(decoded, total)` sound count so far.
    pub fn progress(&self) -> (usize, usize) {
        (
            self.decoded.len() + self.voice.len(),
            Sound::ALL.len() + narrator::COUNT,
        )
    }

    /// Decodes up to `count` more sounds from `files`. Returns `Ok(true)` once every sound
    /// has been decoded. A line without a recording is passed over.
    pub fn step(&mut self, files: &Files, count: usize) -> Result<bool, String> {
        let limit = (self.decoded.len() + count.max(1)).min(Sound::ALL.len());
        while self.decoded.len() < limit {
            let sound = Sound::ALL[self.decoded.len()];
            self.decoded.push(load(files, sound)?);
        }
        if self.decoded.len() < Sound::ALL.len() {
            return Ok(false);
        }
        let mut left = count.max(1);
        for line in narrator::lines().skip(self.voice.len()) {
            let recording = Recording::load(files, line.id)?;
            left -= usize::from(recording.is_some());
            self.voice.push(recording);
            if left == 0 {
                break;
            }
        }
        Ok(self.voice.len() >= narrator::COUNT)
    }

    /// Turns the completed loader into a [`Bank`].
    pub fn finish(self) -> Bank {
        Bank {
            sounds: self.decoded,
            voice: self.voice,
        }
    }
}

impl Default for BankLoader {
    fn default() -> Self {
        Self::new()
    }
}

impl Bank {
    /// Decodes every sound from `audio/` in `files`, and what there is in `voice/`. Fails when a sound
    /// is missing or a file unreadable.
    pub fn load(files: &Files) -> Result<Self, String> {
        let mut loader = BankLoader::new();
        while !loader.step(files, Sound::ALL.len())? {}
        Ok(loader.finish())
    }

    /// How many lines are recorded, and how many bytes they take in memory.
    pub fn voice(&self) -> (usize, usize) {
        let recorded = || self.voice.iter().flatten();
        (recorded().count(), recorded().map(Recording::bytes).sum())
    }
}

/// The open audio device and the decoded sounds.
pub struct Output {
    manager: AudioManager<DefaultBackend>,
    /// Everything but the voice, so that it can make way for that.
    world: TrackHandle,
    bank: Bank,
    beds: Vec<Running>,
    loops: Vec<Running>,
    muted: bool,
    volume: f32,
    /// The line that is being said.
    saying: Option<Saying>,
}

impl Output {
    /// Opens the default output device and starts the beds and loops of `bank`, silent.
    /// Fails when there is no device.
    pub fn open(bank: Bank, muted: bool) -> Result<Self, String> {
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
        let mut world = manager
            .add_sub_track(TrackBuilder::new())
            .map_err(|e| format!("cannot set up the mixer: {e}"))?;
        let mut start = |sound: Sound| -> Result<Running, String> {
            let data = (bank.sounds)
                .get(sound.index())
                .and_then(|v| v.first())
                .ok_or_else(|| format!("{sound:?} is not loaded"))?
                .loop_region(..)
                .volume(Decibels::SILENCE);
            let handle = world
                .play(data)
                .map_err(|e| format!("cannot play {sound:?}: {e}"))?;
            Ok(Running {
                handle,
                db: Decibels::SILENCE.0,
                pan: 0.0,
                rate: 1.0,
                begins: matches!(sound, Sound::SummerSong | Sound::SummerThin),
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
            world,
            bank,
            beds,
            loops,
            muted,
            volume: 1.0,
            saying: None,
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
        let Some(variants) = self.bank.sounds.get(cue.sound.index()) else {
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
        let _ = self.world.play(data);
    }

    /// Says line `index` of [`narrator::lines`], if it is recorded. The rest makes way for it.
    pub fn say(&mut self, index: usize) {
        self.hush();
        let Some(Some(recording)) = self.bank.voice.get(index) else {
            return;
        };
        if let Ok(saying) = self.manager.play(recording.clone()) {
            self.world.set_volume(MAKES_WAY.0, tween(MAKES_WAY.1));
            self.saying = Some(saying);
        }
    }

    /// Breaks off what is being said.
    pub fn hush(&mut self) {
        if let Some(saying) = &self.saying {
            saying.stop();
        }
    }

    /// Brings the rest back once the line is over. Call once per frame.
    pub fn listen(&mut self) {
        if self.saying.as_ref().is_some_and(Saying::over) {
            self.saying = None;
            self.world.set_volume(0.0, tween(MAKES_WAY.2));
        }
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
