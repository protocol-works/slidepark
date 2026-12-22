//! The turns the story takes from one lap to the next, and starting a game in the middle of it.

use relic::prelude::*;

use super::{ENCORE_SECONDS, Game, Mode};
use crate::goggles::Goggles;
use crate::hud_state::{Phase, STOP_COUNT};
use crate::interact::film::Story;
use crate::player::Player;
use crate::route::{Later, REELS, Route};
use crate::zones::{HOUSE, OBSERVATORY, SKY_BALL};

impl Game {
    /// Puts the player into `zone`, on foot where one arrives, if it is loaded and they are on foot.
    fn stand_in(&mut self, zone: usize) {
        if !matches!(self.mode, Mode::Walk { .. }) {
            return;
        }
        let Some(loaded) = self.world.zone(zone) else {
            return;
        };
        self.player = Player::at(loaded.zone.arrival);
        self.mode = Mode::Walk { zone };
        if self.title.take().is_some() {
            // The title belongs to the room the game would have begun in.
            let hud = self.play.hud_mut();
            (hud.phase, hud.title_fade) = (Phase::Playing, 0.0);
        }
        self.cut();
    }

    /// Puts the game on its second lap with `found` of the hall's right mouths behind the player,
    /// for looking at it without playing the first.
    pub fn on_lap_two(mut self, found: u8) -> Self {
        self.route = Route::lap_two(found);
        if self.route.home() {
            // Out of the last slide, where there is nothing left to do but look round.
            self.goggles = Goggles::worn();
            self.stand_in(Later::LapTwo(found).starts_in());
        }
        for stop in 0..STOP_COUNT {
            self.play.finish(stop, &mut self.world);
        }
        self.settle();
        self
    }

    /// Puts the game wherever in the story `later` is, and the player into the room it starts in if
    /// that is loaded.
    pub fn at_later(mut self, later: Later) -> Self {
        let evenings = match later {
            Later::LapTwo(found) => return self.on_lap_two(found),
            Later::Summer(reels) => usize::from(reels),
            Later::Late(_) => {
                // The late tram runs because the line has been live since the first lap.
                for stop in 0..STOP_COUNT {
                    self.play.finish(stop, &mut self.world);
                }
                REELS + 1
            }
        };
        self.route = Route::later(later);
        self.goggles = Goggles::worn();
        self.stand_in(later.starts_in());
        // What was done on the visits before: two steps on each, and one on the last.
        let steps = (evenings * 2).min(REELS * 2 + 1);
        let done = (0..steps).fold(0, |mask, step| mask | 1 << step);
        self.settle();
        let story = Story {
            chapter: self.route.chapter().0,
            reels: self.route.reels(),
            lit: self.route.lit(),
        };
        (self.play).finish_steps(HOUSE, done, story, &mut self.world);
        self.settle();
        self
    }

    /// The film is over, and the lights in `zone` go up again on today: the way on is open.
    pub(super) fn lights_up(&mut self, zone: usize) {
        self.route.film_over();
        let feet = self.player.feet;
        if self.play.no_switching(zone, feet).is_some()
            && let Some(loaded) = self.world.zone(zone)
        {
            // Today something lies where they stand. Nobody sees them take a step in the dark.
            self.player = Player::at(loaded.zone.arrival);
        }
        self.goggles = Goggles::worn();
        (self.fade, self.fade_in) = (0.0, ENCORE_SECONDS);
        self.settle();
        self.cut();
    }

    /// The last door is reached, and the game is back where it began, but for the ball in the sky.
    pub(super) fn encore(&mut self) {
        self.encore = true;
        self.restart();
        // The picture opens again out of the dark it closed to.
        self.fade = 0.0;
        if let Some(scene) = (self.world.zones.get_mut(OBSERVATORY))
            .and_then(Option::as_mut)
            .map(|loaded| &mut loaded.zone.scene)
        {
            let ball: Vec<NodeId> = (scene.graph().iter())
                .filter(|(_, node)| node.name == SKY_BALL)
                .map(|(id, _)| id)
                .collect();
            for node in ball {
                scene.set_visible(node, true);
            }
        }
    }
}
