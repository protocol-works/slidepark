//! Sound: ambience beds, footsteps, carrying, puzzles, rides and the title.
//!
//! Sound watches the game rather than being driven by it. Once per drawn frame,
//! [`observe::snapshot`] reads public game state (mode, player, HUD, item positions) into
//! plain data, the [`director::Director`] turns successive snapshots into a [`cue::Mix`]
//! (one-shot cues plus the levels of the beds and loops), and [`out::Output`] sends that to
//! the audio device. Game logic knows nothing of sound.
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
pub mod voices;
pub mod winding;
pub mod zones;

#[cfg(test)]
mod route_test;

use crate::clock::Stopwatch;
use crate::files::Files;
use crate::game::Game;

/// Where the sound files are, under the asset root.
pub const ASSET_DIR: &str = "audio";

pub use out::{Bank, BankLoader};

/// The game's sound: the director and the open device.
pub struct Audio {
    director: director::Director,
    output: out::Output,
}

impl Audio {
    /// Opens the default audio device and plays `bank` through it. Returns an error (and the
    /// game plays silently) when there is no device.
    pub fn open(bank: Bank, muted: bool) -> Result<Self, String> {
        let output = out::Output::open(bank, muted)?;
        Ok(Self {
            director: director::Director::default(),
            output,
        })
    }

    /// Decodes every sound from `files` and opens the default audio device, logging how long
    /// it took. Returns an error (and the game plays silently) when there is no device or a
    /// file is missing.
    pub fn load_and_open(files: &Files, muted: bool) -> Result<Self, String> {
        let start = Stopwatch::start();
        let audio = Self::open(Bank::load(files)?, muted)?;
        println!(
            "sound: {} sounds decoded and the device open in {:.2} s{}",
            cue::Sound::ALL.len(),
            start.seconds(),
            if muted { " (muted; M toggles)" } else { "" }
        );
        Ok(audio)
    }

    /// Follows `game` for one drawn frame. Call after the game has stepped.
    pub fn update(&mut self, game: &Game) {
        let snapshot = observe::snapshot(game);
        let mix = self.director.step(&snapshot);
        self.output.apply(mix);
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
