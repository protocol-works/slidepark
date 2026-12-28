//! VR locomotion, zone-jump, reset-position, and streamed-scene cache rebinding hooks on [`Game`].

use relic::prelude::*;

use super::{FlashlightOverride, Game, Mode, peek};
use crate::goggles::{self, Goggles};
use crate::hud_state::STOP_COUNT;
use crate::interact::kit;
use crate::player::Player;
use crate::route::Route;
use crate::zones::{GREENHOUSE, OBSERVATORY, SKY_BALL};

impl Game {
    /// Overrides the zone flashlight's position, direction, and state (used by VR toolbelt torch).
    pub fn set_flashlight_override(&mut self, override_: Option<FlashlightOverride>) {
        self.flashlight_override = override_;
    }

    /// Teleports the player's feet to `feet` while walking, resetting velocity and signaling a
    /// camera cut so temporal / SpaceWarp history resets cleanly.
    pub fn teleport_player(&mut self, feet: Vec3) {
        if matches!(self.mode, Mode::Walk { .. }) {
            self.player.feet = feet;
            self.player.velocity = Vec3::ZERO;
            self.player.grounded = true;
            self.cut();
        }
    }

    /// Resets the player to the current walking zone's `spawn` pose and clears velocity.
    pub fn reset_player_in_zone(&mut self) -> bool {
        let Mode::Walk { zone } = self.mode else {
            return false;
        };
        let Some(loaded) = self.world.zone(zone) else {
            return false;
        };
        self.player = Player::at(loaded.zone.spawn);
        self.cut();
        self.settle();
        true
    }

    /// Jumps directly to `zone`'s spawn point on foot if `zone` is loaded in `self.world`.
    pub fn jump_to_zone(&mut self, zone: usize) -> bool {
        let Some(spawn) = self.world.zone(zone).map(|l| l.zone.spawn) else {
            return false;
        };
        self.title = None;
        self.fade = 1.0;
        self.mode = Mode::Walk { zone };
        self.player = Player::at(spawn);
        if zone >= STOP_COUNT && !self.goggles.found() {
            self.goggles = Goggles::worn();
        }
        self.route = self.route.moved_to(zone);
        self.catch_up();
        self.cut();
        self.settle();
        true
    }

    /// When it is all over, with only the rooms around the player in memory: the game goes back to
    /// the first lap at once, so that the observatory is what is streamed in next.
    pub fn rewind(&mut self) {
        self.route = Route::starting(OBSERVATORY);
    }

    /// Opens the picture again in the observatory, which has streamed in. `false` when it has not.
    pub fn open_again(&mut self) -> bool {
        self.rewind();
        if !self.jump_to_zone(OBSERVATORY) {
            return false;
        }
        self.goggles = Self::goggles_at(OBSERVATORY);
        // Out of the dark it closed to.
        self.fade = 0.0;
        true
    }

    /// Rebuilds arrival-lip visibility [`peek::Peek`] caches and clears per-frame tube scratch
    /// lists after a streamed link joins new lining geometry into resident zones.
    pub fn refresh_streamed_peeks(&mut self) {
        self.peeks = peek::Peek::all(&self.world);
        self.screens.clear();
        self.hiding.clear();
        self.pools.clear();
    }

    /// Refreshes all `Scene`-bound caches (`Play`'s `ZoneRuntime`, Greenhouse `cue`, `goggles`
    /// screen node `tubes[zone]`, and `peeks`) whenever `zone` streams into or out of `self.world`.
    pub fn refresh_streamed_zone(&mut self, zone: usize) {
        if self.came_by.len() <= zone {
            self.came_by.resize(zone + 1, None);
        }
        if self.tubes.len() <= zone {
            self.tubes.resize(zone + 1, None);
        }
        if self.logo.as_ref().is_some_and(|(lz, _)| *lz == zone) && self.world.zone(zone).is_none()
        {
            self.logo = None;
        }
        self.play.rebind_streamed_zone(zone, &mut self.world);
        self.catch_up();
        self.tubes[zone] = self
            .world
            .zones
            .get_mut(zone)
            .and_then(Option::as_mut)
            .map(|loaded| {
                let scene = &mut loaded.zone.scene;
                kit::find(scene, goggles::SCREEN)
                    .first()
                    .copied()
                    .unwrap_or_else(|| scene.add(goggles::screen()))
            });
        if zone == GREENHOUSE {
            self.cue = Self::cue_in(&self.world);
        }
        if zone == OBSERVATORY && self.encore {
            self.uncover(SKY_BALL);
        }
        self.refresh_streamed_peeks();
    }
}
