//! What the narrator is told about the game, once per tick.

use crate::hud_state::Phase;
use crate::links::LINKS;
use crate::narrator::{Hush, Moment, Narrator, Place};
use crate::zones::ZONES;

use super::{Game, Mode};

impl Game {
    /// Says `text` in a toast: what a key of the window has just changed.
    pub fn announce(&mut self, text: &'static str) {
        self.play.hud_mut().push_toast(text);
    }

    /// Moves the narrator on by `dt` seconds, and puts what it says on the HUD.
    pub(super) fn narrate(&mut self, dt: f32) {
        if self.title.is_some() {
            // Over the title nothing is said, and after it everything is news again.
            self.narrator = Narrator::default();
            self.play.hud_mut().subtitle = None;
            return;
        }
        let (mut steps, mut open, mut curtain, mut puzzled) = (0, false, 0.0, false);
        let place = match self.mode {
            Mode::Walk { zone } => {
                if let Some(loaded) = self.world.zone(zone) {
                    steps = self.play.steps(zone);
                    open = self.play.progress(zone, &loaded.zone.gameplay).1;
                }
                let acts = self.play.film(zone).map(|film| &film.acts);
                if let Some(told) = acts.and_then(|acts| acts.told) {
                    steps = u8::MAX.checked_shr(8 - u32::from(told.min(8))).unwrap_or(0);
                }
                curtain = acts.map_or(0.0, |acts| acts.curtain);
                puzzled = acts.is_some_and(|acts| acts.puzzled);
                Some(Place::room(zone))
            }
            Mode::Ride { link, .. } => Some(Place::Ride {
                from: ZONES[LINKS[link].from].name,
                to: ZONES[LINKS[link].to].name,
                along: self.ride_progress().unwrap_or(0.0),
            }),
            // Getting in or out.
            _ => None,
        };
        let hud = self.play.hud();
        let in_play = matches!(hud.phase, Phase::Playing | Phase::Riding);
        let hush = if !in_play || hud.quiet || hud.bare || curtain > 0.0 {
            Hush::Silent
        } else if hud.toasts.is_empty() {
            Hush::Free
        } else {
            Hush::Wait
        };
        let now = Moment {
            place,
            chapter: hud.chapter,
            depth: hud.depth,
            steps,
            open,
            viewer: hud.viewer,
            carrying: hud.carrying,
            puzzled,
            hush,
        };
        self.narrator.step(dt, &now);
        self.play.hud_mut().subtitle = self.narrator.saying();
    }
}
