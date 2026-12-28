//! What is said about the things in the loft that look as if they had a part to play and have none,
//! or have played it.

use relic::prelude::*;

use super::fittings::HOOK_AT;
use super::loft::BORE;
use super::myself;
use super::projector::SPINDLE;
use super::reel::Reel;
use super::scale::{TABLE_TOP, outside};
use super::state::{MOUTH, POUR, Stage};
use crate::interact::film::{Acts, Remark};

/// From how far off the things in the loft are looked at.
const NEAR: f32 = 2.8;
const SHEET: &str =
    "Stiff with dust, it will not come off. In 1936 nobody has covered the park yet";

impl Stage {
    /// Says it anew in every tick, as things stand.
    pub(super) fn remark(&self, pouring: bool, acts: &mut Acts) {
        let mut say = |of, says, at, radius, reach| {
            acts.remarks.push(Remark {
                of,
                says,
                at,
                radius,
                reach,
            });
        };
        let projector = match (self.film, self.reel) {
            (false, _) => "No light, no reel, no picture. In 1936 it burns",
            (true, Reel::Tiny | Reel::Loose) => {
                "Its picture stands still. It wants a reel, and a real one"
            }
            (true, Reel::Threaded(_)) => "It has its reel, and the picture on the wall runs",
            (true, Reel::Leaves(_) | Reel::Gone) => "Its reel has rolled ahead, down the slide",
        };
        let body = SPINDLE - Vec3::Y * 0.28;
        say("projector", projector, body, 0.48, NEAR);
        if let Some(wants) = self.shut() {
            say("picture on the wall", wants, MOUTH, 0.80, 3.6);
        }
        // Close to the mouth one looks over what the game takes for the slide.
        let close = |feet: Vec3| feet.x > MOUTH.x - 0.68 && (feet.z - MOUTH.z).abs() < BORE;
        if self.open() && self.player.is_some_and(|(feet, _)| close(feet)) {
            let deep = MOUTH + Vec3::new(1.2, 0.35, 0.0);
            say("slide", "One more step, and down it goes", deep, 0.9, 2.2);
        }
        let ring = match (self.film, self.pours >= POUR) {
            (false, _) => "In 1936 it holds whatever pours over the park",
            (true, false) => "It holds whatever pours over the park: a jug, a can",
            (true, true) => "The can hung in it. A jug would hang there too",
        };
        say("ring on the chain", ring, HOOK_AT, 0.17, NEAR);
        let scale = Vec3::new(MOUTH.x, 1.24, -1.78);
        say(
            "height scale",
            "1.70 m is you in here. 0.08 m is you in the loft on the table",
            scale,
            0.55,
            3.4,
        );
        if !self.film {
            // It lies over the whole back of the table, higher where the buildings are.
            for (x, z) in [
                (-1.2, -0.7),
                (-1.2, 0.2),
                (-0.4, -0.7),
                (-0.4, 0.2),
                (0.25, -0.8),
                (0.25, -0.1),
                (0.2, 0.4),
            ] {
                let at = Vec3::new(x, TABLE_TOP + 0.2, z);
                say("dust sheet", SHEET, at, 0.55, 3.0);
            }
            return;
        }
        let hill = if pouring {
            "The park on the table is what is grey. Pour it there"
        } else {
            "Here the park runs off the table and goes on as the floor"
        };
        say("hill", hill, Vec3::new(2.10, 0.34, -0.62), 0.48, 2.4);
        if let Some((feet, _)) = self.player.filter(|(feet, _)| myself::stands_clear(*feet)) {
            // It stands as far away as a church tower would.
            say(
                "somebody in a raincoat",
                "That is you. Look round, and so does it",
                outside(feet + Vec3::Y * 1.2),
                11.0,
                170.0,
            );
        }
    }
}
