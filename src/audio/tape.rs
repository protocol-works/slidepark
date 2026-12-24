//! What a run is heard to do, written down: by scene, how often each sound starts and how loud each loop gets; and, if
//! `SOUND_TAPES` names a directory, frame by frame for `assets/audio/tools/listen.py`, which mixes and measures it.

use std::collections::BTreeMap;
use std::fmt::Write as _;
use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::PathBuf;

use super::cue::{BEDS, LOOPS, LoopLevel, Mix, Sound};
use super::mix::placed;
use super::observe::Snapshot;

/// What was heard in one scene, from coming into it to leaving it.
#[derive(Debug, Default)]
pub struct Scene {
    /// Its name.
    pub name: String,
    /// How many frames it lasted.
    pub frames: usize,
    /// How often each sound started.
    pub counts: BTreeMap<&'static str, usize>,
    /// How loud each bed and loop got, before distance.
    pub loudest: BTreeMap<&'static str, f32>,
    /// What the room called out, in order.
    pub called: Vec<&'static str>,
    /// The most sounds that started in one frame.
    pub busiest: usize,
}

impl Scene {
    /// How often `sound` started.
    pub fn count(&self, sound: Sound) -> usize {
        self.counts.get(sound.file().0).copied().unwrap_or(0)
    }

    /// How loud the loop or bed `sound` got.
    pub fn loudest(&self, sound: Sound) -> f32 {
        self.loudest.get(sound.file().0).copied().unwrap_or(0.0)
    }

    /// Whether the room has called out `name`.
    pub fn has_called(&self, name: &str) -> bool {
        self.called.contains(&name)
    }

    /// All of it in one line.
    pub fn line(&self) -> String {
        let mut line = format!("{} {:.1}s", self.name, self.frames as f32 / 60.0);
        for (stem, count) in &self.counts {
            let _ = write!(line, " {stem}:{count}");
        }
        line.push_str(" |");
        for (stem, gain) in &self.loudest {
            let _ = write!(line, " {stem}:{gain:.2}");
        }
        line
    }
}

/// A run being written down.
#[derive(Default)]
pub struct Tape {
    /// The scenes so far; the last is still going on.
    pub scenes: Vec<Scene>,
    count: u32,
    file: Option<BufWriter<File>>,
}

impl Tape {
    /// An empty one, that is also written to `<name>.tape` if anybody asks for it.
    pub fn new(name: &str) -> Self {
        let file = std::env::var_os("SOUND_TAPES").map(|dir| {
            let path = PathBuf::from(dir).join(format!("{name}.tape"));
            BufWriter::new(File::create(&path).expect("the tape can be written"))
        });
        Self {
            file,
            ..Self::default()
        }
    }

    /// Writes down a frame in the scene called `scene`; `line` is what the narrator says.
    pub fn hear(&mut self, scene: &str, snap: &Snapshot, mix: &Mix, line: Option<&str>) {
        if self.scenes.last().is_none_or(|last| last.name != scene) {
            // What the room before called out last is still written there.
            self.count = snap.heard.score.count;
            self.scenes.push(Scene {
                name: scene.to_owned(),
                ..Scene::default()
            });
            self.write(&format!("S {scene}"));
        }
        let Some(now) = self.scenes.last_mut() else {
            return;
        };
        now.frames += 1;
        now.busiest = now.busiest.max(mix.cues.len());
        let score = &snap.heard.score;
        let new: Vec<_> = score.since(self.count).collect();
        self.count = score.count;
        now.called.extend(new.iter().map(|cue| cue.name));
        let mut text = format!("F {:.4} {}", snap.time, line.unwrap_or("-"));
        for cue in &new {
            let _ = write!(text, "\nN {}", cue.name);
        }
        for (sound, gain) in BEDS.iter().zip(mix.beds).filter(|(_, gain)| *gain > 0.0) {
            let stem = sound.file().0;
            let most = now.loudest.entry(stem).or_default();
            *most = most.max(gain);
            let _ = write!(text, "\nB {stem} {gain}");
        }
        let playing = LOOPS.iter().zip(&mix.loops).enumerate();
        for (slot, (sound, level)) in playing.filter(|(_, (_, level))| level.gain > 0.0) {
            let LoopLevel {
                gain,
                rate,
                at,
                size,
            } = *level;
            let stem = sound.file().0;
            let most = now.loudest.entry(stem).or_default();
            *most = most.max(gain);
            let (pan, near) = at.map_or((0.0, 1.0), |at| placed(&mix.listener, at, size));
            let _ = write!(text, "\nL {slot} {stem} {} {pan} {rate}", gain * near);
        }
        for cue in &mix.cues {
            let (stem, variants) = cue.sound.file();
            *now.counts.entry(stem).or_default() += 1;
            let (pan, near) = cue
                .at
                .map_or((0.0, 1.0), |at| placed(&mix.listener, at, cue.size));
            let file = match variants {
                0 => stem.to_owned(),
                n => format!("{stem}_{}", cue.variant % n as u32 + 1),
            };
            let _ = write!(text, "\nC {file} {} {pan} {}", cue.gain * near, cue.rate);
        }
        self.write(&text);
    }

    fn write(&mut self, text: &str) {
        if let Some(file) = &mut self.file {
            writeln!(file, "{text}").expect("the tape can be written");
        }
    }
}
