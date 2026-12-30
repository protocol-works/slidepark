//! The turns the story takes from one lap to the next, and starting a game in the middle of it.

use relic::prelude::*;

use super::{ENCORE_SECONDS, Game, Mode};
use crate::goggles::Goggles;
use crate::hud_state::{Phase, STOP_COUNT};
use crate::interact::film::Story;
use crate::links::door::LEAF;
use crate::player::Player;
use crate::route::{Later, REELS, Route};
use crate::zone::{Pose, yaw_towards};
use crate::zones::{HOUSE, OBSERVATORY, SKY_BALL, WAY_BACK};

/// Which door is in the wall behind where one begins: whoever turns round sees the one they have come through.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Behind {
    /// The one of the tram up the hill, which is there from the start.
    Tram,
    /// The last one.
    Last,
}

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

    /// The game as it is at `later`, but in `zone` already.
    pub fn at_later_in(self, later: Later, zone: usize) -> Self {
        let mut game = self.at_later(later);
        game.stand_in(zone);
        game.settle();
        game
    }

    /// The game as it is at `later` with everything done in `zone` that there is to do, for whoever is on their
    /// way out of it.
    pub fn all_done_in(mut self, later: Later, zone: usize) -> Self {
        self = self.at_later(later);
        self.play.finish(zone, &mut self.world);
        self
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
            Later::Late(_) => REELS + 1,
        };
        self.route = Route::later(later);
        self.catch_up();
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

    /// The late tram runs because the line has been live since the first lap, and stands behind the gate that lap has
    /// opened. Whoever is on the last lap without having played the first finds all of that done.
    pub(super) fn catch_up(&mut self) {
        if !self.route.is_late() {
            return;
        }
        for stop in 0..STOP_COUNT {
            if !self.play.solved(stop, &self.world) {
                self.play.finish(stop, &mut self.world);
            }
        }
    }

    /// The film is over, and the lights in `zone` go up again on today: the way on is open.
    pub(super) fn lights_up(&mut self, zone: usize) {
        self.route.film_over();
        self.catch_up();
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
    pub(crate) fn encore(&mut self) {
        self.encore = true;
        self.restart();
        // The picture opens again out of the dark it closed to.
        self.fade = 0.0;
        self.uncover(SKY_BALL);
    }

    /// Uncovers whatever is called `name` in the first room: it is only there for who has been to the end.
    pub(super) fn uncover(&mut self, name: &str) {
        self.set_there(name, true);
    }

    /// Hangs one of the two doors in the first room, and takes down the other: there is one place for both.
    pub(super) fn hang_behind(&mut self, door: Behind) {
        self.set_there(LEAF, door == Behind::Tram);
        self.set_there(WAY_BACK, door == Behind::Last);
    }

    /// Shows whatever is called `name` in the first room, or hides it.
    fn set_there(&mut self, name: &str, there: bool) {
        let Some(loaded) = (self.world.zones.get_mut(OBSERVATORY)).and_then(Option::as_mut) else {
            return;
        };
        let scene = &mut loaded.zone.scene;
        let nodes: Vec<NodeId> = (scene.graph().iter())
            .filter(|(_, node)| node.name == name)
            .map(|(id, _)| id)
            .collect();
        for node in nodes {
            scene.set_visible(node, there);
        }
    }

    /// Through the first doorway of `zone` that shows another room and into that room, without a change of
    /// scene: the game begins again there. Returns whether there is one, and the first lap's room behind it.
    pub(super) fn go_through(&mut self, zone: usize) -> bool {
        let carries = (self.world.zone(zone))
            .and_then(|loaded| loaded.zone.portals.first())
            .filter(|portal| portal.zone == OBSERVATORY)
            .map(crate::portal::Portal::carries);
        let Some(carries) = carries.filter(|_| self.world.zone(OBSERVATORY).is_some()) else {
            return false;
        };
        let feet = carries.transform_point3(self.player.feet);
        let look = carries.transform_vector3(self.player.look_dir());
        let velocity = carries.transform_vector3(self.player.velocity);
        let narrator = self.narrator.anew();
        self.encore();
        // Whoever turns round sees that it has shut behind them.
        self.hang_behind(Behind::Last);
        self.narrator = narrator;
        // They are on their feet already, and it is not dark: there is no title to wait for.
        self.title = None;
        let hud = self.play.hud_mut();
        (hud.phase, hud.title_fade) = (Phase::Playing, 0.0);
        self.fade = 1.0;
        let way = look.with_y(0.0).normalize_or(Vec3::NEG_Z);
        self.player = Player::at(Pose::new(feet, yaw_towards(Vec3::ZERO, way)));
        self.player.pitch = look.y.clamp(-1.0, 1.0).asin();
        self.player.velocity = velocity;
        self.mode = Mode::Walk { zone: OBSERVATORY };
        true
    }
}
