//! Sound: ambience beds, footsteps, carrying, puzzles, rides and the title.
//!
//! Sound watches the game rather than being driven by it. Once per drawn frame,
//! [`observe::snapshot`] reads public game state (mode, player, HUD, item positions) into
//! plain data, the [`director::Director`] turns successive snapshots into a [`cue::Mix`]
//! (one-shot cues plus the levels of the beds and loops), and [`out::Output`] sends that to
//! the audio device. What has a place in the room goes through [`space`], the engine's mixer,
//! which gives it a direction, walls and the room's echo. Game logic knows nothing of sound.
//!
//! Every file is decoded at start-up; nothing is read or decoded during play. Only the
//! windowed game opens a device: headless runs and tests never construct [`Audio`].

pub mod answers;
pub mod cue;
pub mod director;
pub mod mix;
pub mod observe;
pub mod out;
pub mod passing;
pub mod reels;
pub mod sound;
pub mod space;
pub mod speech;
pub mod voices;
pub mod winding;
pub mod zones;

#[cfg(test)]
mod route_test;
#[cfg(test)]
mod space_tests;
#[cfg(test)]
mod tape;

use crate::clock::Stopwatch;
use crate::files::Files;
use crate::game::Game;
use crate::hud_state::{HudState, Phase};
use crate::narrator;

/// Where the sound files are, under the asset root.
pub const ASSET_DIR: &str = "audio";

pub use out::{Bank, BankLoader};

/// The game's sound: the director and the open device.
pub struct Audio {
    director: director::Director,
    output: out::Output,
    /// Whether the player wants to hear the narrator, and the line that was heard last.
    voice: bool,
    line: Option<&'static str>,
    /// Game time of the last frame.
    time: f32,
}

impl Audio {
    /// Opens the default audio device and plays `bank` through it. Returns an error (and the
    /// game plays silently) when there is no device.
    pub fn open(bank: Bank, muted: bool) -> Result<Self, String> {
        let output = out::Output::open(bank, muted)?;
        Ok(Self {
            director: director::Director::default(),
            output,
            voice: true,
            line: None,
            time: 0.0,
        })
    }

    /// Decodes every sound from `files` and opens the default audio device, logging how long
    /// it took. Returns an error (and the game plays silently) when there is no device or a
    /// file is missing.
    pub fn load_and_open(files: &Files, muted: bool) -> Result<Self, String> {
        let start = Stopwatch::start();
        let bank = Bank::load(files)?;
        let (lines, bytes) = bank.voice();
        let audio = Self::open(bank, muted)?;
        println!(
            "sound: {} sounds decoded and the device open in {:.2} s{}",
            cue::Sound::ALL.len(),
            start.seconds(),
            if muted { " (muted; M toggles)" } else { "" }
        );
        if lines > 0 {
            let megabytes = bytes as f64 / 1e6;
            println!("voice: {lines} lines recorded, {megabytes:.1} MB in memory");
        }
        Ok(audio)
    }

    /// Follows `game` for one drawn frame. Call after the game has stepped.
    pub fn update(&mut self, game: &Game) {
        let snapshot = observe::snapshot(game);
        let dt = (snapshot.time - self.time).clamp(0.0, 0.1);
        self.time = snapshot.time;
        let mix = self.director.step(&snapshot);
        self.output.apply(mix, game.walls(), dt);
        self.speak(game.hud());
        self.output.listen();
    }

    /// Says what the narrator says, where there is a recording of it.
    fn speak(&mut self, hud: &HudState) {
        let line = hud.subtitle.map(|line| line.id);
        let silent = hud.quiet || hud.bare || matches!(hud.phase, Phase::Title | Phase::Starting);
        if line != self.line {
            self.line = line;
            // One that takes longer to say than to read is said to its end.
            if let Some(id) = line.filter(|_| self.voice)
                && let Some(index) = narrator::lines().position(|line| line.id == id)
            {
                self.output.say(index);
            }
        }
        if silent {
            self.output.hush();
        }
    }

    /// Whether the narrator is heard. What is being said breaks off when not.
    pub fn set_voice(&mut self, on: bool) {
        if !on {
            self.output.hush();
        }
        self.voice = on;
    }

    /// Mutes or unmutes.
    pub fn toggle_mute(&mut self) {
        let muted = !self.output.muted();
        self.output.set_muted(muted);
    }

    /// Whether output is currently muted.
    pub fn muted(&self) -> bool {
        self.output.muted()
    }

    /// Sets master output volume in `0.0..=1.0`.
    pub fn set_volume(&mut self, volume: f32) {
        self.output.set_volume(volume);
    }
}
