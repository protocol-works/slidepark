//! The way out of the water. Whoever wades up to something that is open towards them is lifted by the
//! swell, until it is no more than a step.

use relic::prelude::*;

use super::{Pier, Sea};
use crate::interact::film::Facts;
use crate::player::{RADIUS, STEP_HEIGHT};
use crate::zones::pier::plan::{
    BOARD, BOARDS, BOAT, BRIDGE, BRIDGE_SIZE, EDGE, HALL, JETTY, LANDINGS, REST, STAIR, TOWER,
};
use crate::zones::pier::tide::WADES;

/// How near to its edge one has to be, and how straight for it one has to look.
const NEAR: f32 = RADIUS + 0.42;
const TOWARDS: f32 = 0.25;
/// How high over the feet of somebody who wades it may be, to be within reach.
const HIGH: (f32, f32) = (0.2, 1.65);
/// How fast one is lifted, and set down again, in metres a second.
const LIFTS: (f32, f32) = (1.0, 1.3);
/// The step that is left.
const STEP: f32 = STEP_HEIGHT - 0.07;

/// A floor over the water: two of its corners, and its height.
type Shore = (Vec2, Vec2, f32);

fn round(at: Vec2, half: Vec2, top: f32) -> Shore {
    (at - half, at + half, top)
}

impl Pier {
    /// Everything one gets out of the water at.
    fn shores(&self) -> impl Iterator<Item = Shore> {
        let (out, inner) = (STAIR.1 + 0.02, STAIR.0);
        let west = TOWER.x - out;
        let boat = self.ferry.deck(self.tide.level);
        let fixed = [
            // The jetty, all round, and the floor of the hall.
            (Vec2::new(JETTY.0, JETTY.2), Vec2::new(JETTY.1, EDGE), 0.0),
            (Vec2::new(-HALL, EDGE), Vec2::new(HALL, EDGE + 2.0), 0.0),
            // The lighthouse is open to the west, where the boat lies: down here and at the top.
            (
                Vec2::new(west, TOWER.z - out),
                Vec2::new(TOWER.x - inner, TOWER.z + out),
                LANDINGS[0],
            ),
            (
                Vec2::new(west, TOWER.z - out),
                Vec2::new(TOWER.x - inner, TOWER.z - inner),
                LANDINGS[3],
            ),
            round(
                Vec2::new(BRIDGE.x, BRIDGE.z),
                Vec2::new(BRIDGE_SIZE.x * 0.5, BRIDGE_SIZE.z * 0.5),
                BRIDGE.y,
            ),
        ];
        let boat = (self.ferry.afloat()).then(|| round(Vec2::new(boat.x, boat.z), BOAT, boat.y));
        let there = self.boards.iter().all(|up| *up > 0.9);
        let boards = BOARDS
            .into_iter()
            .filter(move |_| there)
            .map(|at| round(at, BOARD, self.board(0).y));
        fixed.into_iter().chain(boat).chain(boards)
    }

    /// How far the floor somebody wades on comes up under them, for them to get out.
    fn out(&self, facts: &Facts<'_>) -> f32 {
        let (Some(feet), false) = (facts.feet, self.sea == Sea::Painted) else {
            return 0.0;
        };
        let wades = self.tide.level - WADES;
        if self.tide.level < REST - 0.1 || feet.y > wades + HIGH.1 {
            return 0.0;
        }
        let at = Vec2::new(feet.x, feet.z);
        let look = Vec2::new(facts.look.x, facts.look.z).normalize_or_zero();
        self.shores()
            .filter(|(.., top)| (HIGH.0..HIGH.1).contains(&(top - wades)) && feet.y < top - 0.05)
            .filter_map(|(low, high, top)| {
                let to = at.clamp(low, high) - at;
                let far = to.length();
                let towards = far < 1e-3 || to.dot(look) > TOWARDS * far;
                (far < NEAR && towards).then_some((far, top))
            })
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map_or(0.0, |(_, top)| (top - STEP - wades).max(0.0))
    }

    /// Lifts whoever wants to get out of the water, and returns how far.
    pub(super) fn climb(&mut self, dt: f32, facts: &Facts<'_>) -> f32 {
        let to = self.out(facts);
        self.lift += (to - self.lift).clamp(-LIFTS.1 * dt, LIFTS.0 * dt);
        self.lift
    }
}
