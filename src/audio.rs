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

pub mod cue;
pub mod director;
pub mod mix;
pub mod observe;
pub mod out;
pub mod zones;

#[cfg(test)]
mod route_test;

use std::path::Path;

use crate::game::Game;

/// Where the sound files are, relative to the working directory.
pub const ASSET_DIR: &str = "assets/audio";

/// The game's sound: the director and the open device.
pub struct Audio {
    director: director::Director,
    output: out::Output,
}

impl Audio {
    /// Opens the default audio device and loads every sound. Returns an error (and the game
    /// plays silently) when there is no device or a file is missing.
    pub fn open(muted: bool) -> Result<Self, String> {
        let start = std::time::Instant::now();
        let output = out::Output::open(Path::new(ASSET_DIR), muted)?;
        println!(
            "sound: {} sounds decoded and the device open in {:.2} s{}",
            cue::Sound::ALL.len(),
            start.elapsed().as_secs_f32(),
            if muted { " (muted; M toggles)" } else { "" }
        );
        Ok(Self {
            director: director::Director::default(),
            output,
        })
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
}
