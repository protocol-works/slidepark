//! The grey picture of 1936 ([`crate::film`]), handed to the scenes: how grey it is, how hard, and
//! what keeps its colour.

use relic::prelude::Vec3;

use super::{Game, Mode, Stage};
use crate::film::{Film, FilmPatch, Filmed};
use crate::links::LINKS;
use crate::look::{FILM_CONTRAST, RIDE_CONTRAST};

/// How far the grey of the film leans to a warm silver, linear.
const SILVER: [f32; 3] = [1.03, 1.0, 0.95];
/// How far everything is: a patch as large as that keeps the colour of the whole world and its sky.
const EVERYTHING: f32 = 4.0 * Film::SKY_DISTANCE;
/// The part of a patch over which it fades, as [`crate::interact::film::SHARP`] has it.
const SOFT: f32 = 1.0 - crate::interact::film::SHARP;

impl Game {
    /// Gives the scene of `stage` the film the goggles show, or none.
    pub(super) fn roll_film(&mut self, stage: Stage) {
        let grey = self.goggles.greyness();
        // Between a room and a ride it goes over like the rest of the picture, so that the same is
        // seen on both sides of the exchange.
        let of = |zone: usize| {
            (self.world.zones.get(zone).and_then(Option::as_ref))
                .map_or(FILM_CONTRAST, |loaded| loaded.zone.film_contrast)
        };
        let contrast = match (self.crossing(), stage) {
            (Some((zone, _, k)), _) => of(zone) + (RIDE_CONTRAST - of(zone)) * k,
            (None, Stage::Zone(zone)) => of(zone),
            // Through an opening one sees it with the room it begins in.
            (None, Stage::Link(link)) if matches!(self.mode, Mode::Walk { .. }) => {
                LINKS.get(link).map_or(RIDE_CONTRAST, |def| of(def.from))
            }
            (None, Stage::Link(_)) => RIDE_CONTRAST,
        };
        let (leaks, count) = match stage {
            Stage::Zone(zone) => {
                let eye = self.eye().map_or(self.player.eye(), |eye| eye.at);
                self.play.patches(zone, eye)
            }
            Stage::Link(_) => Default::default(),
        };
        // Outside the film, only what was carried out of it is grey.
        let whole = grey <= 0.0 && count > 0;
        let grey = if whole { 1.0 } else { grey };
        let film = (grey > 0.0).then(|| {
            let mut film = Film::new()
                .with_grey(grey)
                .with_tint(SILVER)
                .with_grain(if whole { 0.0 } else { 0.035 })
                .with_contrast(contrast);
            let (all, others) = film.patches.split_at_mut(usize::from(whole));
            for patch in all {
                *patch = FilmPatch::new(Vec3::ZERO, EVERYTHING).with_softness(0.01);
            }
            for (patch, leak) in others.iter_mut().zip(&leaks[..count]) {
                *patch = FilmPatch::new(leak.at, leak.radius)
                    // What is grey in the middle of colour is so to its very edge.
                    .with_softness(if leak.strength < 0.0 { 0.05 } else { SOFT })
                    .with_strength(leak.strength);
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
