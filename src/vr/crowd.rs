//! How sharp the picture is on the headset where the house is full.

use super::VrConfig;
use crate::game::{Game, Stage};
use crate::interact::film::Year;
use crate::zones::HOUSE;

/// From how many reels on there is somebody on nearly every seat of the picture house in 1936.
const FULL_FROM: u8 = 3;
/// How wide the picture is there, as a part of what it is elsewhere. A hundred guests take a quarter of
/// the frame, and the picture must not begin to stutter while they get up and clap.
const FULL_HOUSE: f32 = 0.875;

impl VrConfig {
    /// How wide the picture of what is on screen now has to be, as a part of its full width.
    pub fn share_of_width(&self, game: &Game) -> f32 {
        let Stage::Zone(zone) = game.stage() else {
            return 1.0;
        };
        let full = zone == HOUSE && game.route().reels() >= FULL_FROM;
        let film = || (game.play().film(zone)).is_some_and(|film| film.year() == Year::Film);
        if self.cull_specular_only_lamps && full && film() {
            FULL_HOUSE
        } else {
            1.0
        }
    }
}
