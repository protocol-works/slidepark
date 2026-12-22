//! The grey picture of 1936, handed to the engine: it is drawn into every surface, so that the
//! headset, which has no picture to work on afterwards, shows it too.

use relic::prelude::*;

use super::{Game, Stage};
use crate::look::FILM_CONTRAST;

/// How far the grey of the film leans to a warm silver, linear.
const SILVER: [f32; 3] = [1.03, 1.0, 0.95];
/// The part of a patch over which it fades, as [`crate::interact::film::SHARP`] has it.
const SOFT: f32 = 1.0 - crate::interact::film::SHARP;

impl Game {
    /// Gives the scene of `stage` the film the goggles show, or none.
    pub(super) fn roll_film(&mut self, stage: Stage) {
        let grey = if self.route.summer() {
            self.goggles.greyness()
        } else {
            0.0
        };
        let contrast = match stage {
            Stage::Zone(zone) => self.world.zones.get(zone).and_then(Option::as_ref),
            Stage::Link(_) => None,
        }
        .map_or(FILM_CONTRAST, |loaded| loaded.zone.film_contrast);
        let film = (grey > 0.0).then(|| {
            let mut film = Film::new()
                .with_grey(grey)
                .with_tint(SILVER)
                .with_grain(0.035)
                .with_contrast(contrast);
            if let Stage::Zone(zone) = stage {
                let eye = self.eye().map_or(self.player.eye(), |eye| eye.at);
                let (leaks, count) = self.play.patches(zone, eye);
                for (patch, leak) in film.patches.iter_mut().zip(&leaks[..count]) {
                    *patch = FilmPatch::new(leak.at, leak.radius)
                        // What is grey in the middle of colour is so to its very edge.
                        .with_softness(if leak.strength < 0.0 { 0.05 } else { SOFT })
                        .with_strength(leak.strength);
                }
            }
            film
        });
        let scene = match stage {
            Stage::Zone(zone) => (self.world.zones.get_mut(zone))
                .and_then(Option::as_mut)
                .map(|loaded| &mut loaded.zone.scene),
            Stage::Link(link) => (self.world.links.get_mut(link))
                .and_then(Option::as_mut)
                .map(|loaded| &mut loaded.link.scene),
        };
        if let Some(scene) = scene {
            scene.set_film(film);
        }
    }
}
