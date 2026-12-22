//! The narrator's recordings: held in memory as 16-bit mono, and played dry and close with a faint
//! second copy a moment behind.
//!
//! The audio library keeps every sound it has decoded as two 32-bit floats a sample, whatever the
//! file was: eight bytes, where speech needs two. Six minutes at 24 kHz would be 69 MB instead of 17.
//! It does take sounds of other makes, though, so a recording is decoded with the library at
//! start-up, kept as plain samples, and read out by [`Speech`].

use std::io::Cursor;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use kira::info::Info;
use kira::sound::static_sound::StaticSoundData;
use kira::sound::{Sound, SoundData};
use kira::{Frame, Panning, interpolate_frame};

use crate::files::Files;

/// Where the recordings are, under the asset root.
pub const VOICE_DIR: &str = "voice";

/// How loud the recording itself is played.
const CLOSE: f32 = 0.9;
/// The second copy: seconds behind, how loud, and how far to the side.
const SECOND: (f64, f32, f32) = (0.042, 0.2, 0.45);
/// Seconds in which it breaks off when it has to.
const BREAKS_OFF: f32 = 0.18;

/// One recording, decoded.
#[derive(Clone, Debug)]
pub struct Recording {
    samples: Arc<[i16]>,
    rate: u32,
}

impl Recording {
    /// The recording of the line called `id`, or `None` when there is none. Fails only for a file that
    /// is there and cannot be read.
    pub fn load(files: &Files, id: &str) -> Result<Option<Self>, String> {
        let name = format!("{VOICE_DIR}/{id}.ogg");
        if !files.exists(&name) {
            return Ok(None);
        }
        let bytes = files.read(&name).map_err(|e| e.to_string())?;
        let sound = StaticSoundData::from_cursor(Cursor::new(bytes))
            .map_err(|e| format!("{}: {e}", files.describe(&name)))?;
        let samples = (sound.frames.iter())
            .map(|frame| {
                let mono = (frame.left + frame.right) * 0.5;
                (mono.clamp(-1.0, 1.0) * f32::from(i16::MAX)) as i16
            })
            .collect();
        Ok(Some(Self {
            samples,
            rate: sound.sample_rate,
        }))
    }

    /// Bytes it takes in memory.
    pub fn bytes(&self) -> usize {
        self.samples.len() * size_of::<i16>()
    }

    /// The sample at `at` seconds, silence before the first and after the last.
    fn at(&self, at: f64) -> Frame {
        let place = at * f64::from(self.rate);
        let whole = place.floor();
        let sample = |step: i64| {
            let index = usize::try_from(whole as i64 + step).ok();
            let sample = index.and_then(|i| self.samples.get(i)).copied();
            Frame::from_mono(f32::from(sample.unwrap_or(0)) / f32::from(i16::MAX))
        };
        interpolate_frame(
            sample(-1),
            sample(0),
            sample(1),
            sample(2),
            (place - whole) as f32,
        )
    }

    /// Its length in seconds.
    fn seconds(&self) -> f64 {
        self.samples.len() as f64 / f64::from(self.rate.max(1))
    }
}

/// What the game and the sound thread know in common about a line that is being said.
#[derive(Debug, Default)]
struct Shared {
    /// It is to break off.
    stop: AtomicBool,
    /// It is over.
    over: AtomicBool,
}

/// A line that is being said.
#[derive(Debug)]
pub struct Saying(Arc<Shared>);

impl Saying {
    /// Breaks it off, quickly but without a click.
    pub fn stop(&self) {
        self.0.stop.store(true, Ordering::Relaxed);
    }

    /// Whether it has been said.
    pub fn over(&self) -> bool {
        self.0.over.load(Ordering::Relaxed)
    }
}

/// A recording on its way through the mixer.
struct Speech {
    recording: Recording,
    /// Seconds into it.
    t: f64,
    /// Goes to nothing when it breaks off.
    level: f32,
    shared: Arc<Shared>,
}

impl Speech {
    fn done(&self) -> bool {
        self.level <= 0.0 || self.t >= self.recording.seconds() + SECOND.0
    }
}

impl SoundData for Recording {
    type Error = std::convert::Infallible;
    type Handle = Saying;

    fn into_sound(self) -> Result<(Box<dyn Sound>, Saying), Self::Error> {
        let shared = Arc::new(Shared::default());
        let speech = Speech {
            recording: self,
            t: 0.0,
            level: 1.0,
            shared: Arc::clone(&shared),
        };
        Ok((Box::new(speech), Saying(shared)))
    }
}

impl Sound for Speech {
    fn process(&mut self, out: &mut [Frame], dt: f64, _: &Info) {
        let (behind, faint, side) = SECOND;
        let fades = if self.shared.stop.load(Ordering::Relaxed) {
            dt as f32 / BREAKS_OFF
        } else {
            0.0
        };
        for frame in out {
            let (first, second) = (
                self.recording.at(self.t),
                self.recording.at(self.t - behind),
            );
            *frame = (first + second.panned(Panning(side)) * faint) * (CLOSE * self.level);
            self.t += dt;
            self.level = (self.level - fades).max(0.0);
        }
        if self.done() {
            self.shared.over.store(true, Ordering::Relaxed);
        }
    }

    fn finished(&self) -> bool {
        self.done()
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use kira::info::MockInfoBuilder;

    use super::*;

    fn play(speech: &mut dyn Sound, seconds: f64) -> Vec<Frame> {
        let rate = 48_000.0;
        let mut out = vec![Frame::ZERO; (seconds * rate) as usize];
        let info = MockInfoBuilder::new().build();
        for chunk in out.chunks_mut(128) {
            speech.process(chunk, 1.0 / rate, &info);
        }
        out
    }

    fn tap() -> Recording {
        // A short thud at the very beginning, and a second of nothing.
        let samples = (0..24_000).map(|i| if i < 24 { 20_000 } else { 0 });
        Recording {
            samples: samples.collect(),
            rate: 24_000,
        }
    }

    #[test]
    fn it_is_said_once_and_a_moment_later_faintly_beside_it() {
        let Ok((mut speech, saying)) = tap().into_sound();
        let out = play(speech.as_mut(), 0.5);
        let loudest = |from: f64, to: f64| {
            (out[(from * 48_000.0) as usize..(to * 48_000.0) as usize].iter())
                .fold(Frame::ZERO, |max, f| {
                    Frame::new(max.left.max(f.left.abs()), max.right.max(f.right.abs()))
                })
        };
        let (first, second) = (loudest(0.0, 0.005), loudest(0.04, 0.05));
        assert!(first.left > 0.4 && first.left == first.right, "{first:?}");
        assert!(second.right > second.left && second.left > 0.0);
        assert!(second.right < first.right * 0.35, "{second:?}");
        assert_eq!(loudest(0.01, 0.035), Frame::ZERO);
        assert!(!saying.over() && !speech.finished());
        play(speech.as_mut(), 0.6);
        assert!(saying.over() && speech.finished());
    }

    #[test]
    fn it_can_break_off() {
        let Ok((mut speech, saying)) = tap().into_sound();
        play(speech.as_mut(), 0.1);
        saying.stop();
        play(speech.as_mut(), 0.2);
        assert!(saying.over() && speech.finished());
    }

    #[test]
    fn a_line_nobody_has_recorded_is_no_mistake_but_a_broken_file_is() {
        let files = Files::memory(HashMap::from([(
            "voice/broken.ogg".to_owned(),
            Arc::from(&b"no sound at all"[..]),
        )]));
        assert!(matches!(Recording::load(&files, "missing"), Ok(None)));
        let why = Recording::load(&files, "broken").expect_err("cannot be read");
        assert!(why.contains("broken.ogg"), "{why}");
    }

    #[test]
    fn a_recording_takes_two_bytes_a_sample() {
        let sound = "audio/chain_swing.flac";
        let files = Files::default();
        let bytes = files.read(sound).expect("a sound of the game");
        let there = Files::memory(HashMap::from([("voice/x.ogg".to_owned(), bytes)]));
        let recording = (Recording::load(&there, "x").expect("decodes")).expect("is there");
        assert_eq!(recording.bytes(), recording.samples.len() * 2);
        assert!(recording.samples.iter().any(|s| s.unsigned_abs() > 1000));
    }
}
