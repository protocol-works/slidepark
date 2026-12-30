//! What there is to be read about whatever somebody looks at that they cannot use: her empty places, while there is a
//! star in the hand, and everybody who is here. Nobody says anything.

use relic::prelude::*;

use super::super::plan::{
    self, CATCHES, CAUGHT, GLOWS, LEAVES, RING, RING_MIDDLE, RING_WIDE, SHOWS, STREAK,
};
use super::thing::At;
use super::way::in_a_rock;
use super::{FALLING, Sky};
use crate::interact::film::{Acts, Remark};

/// How high the middle of somebody is who stands, how far round it counts, and from how far off.
const CHEST: Vec3 = Vec3::new(0.0, 1.15, 0.0);
const ROUND: f32 = 0.50;
const REACH: f32 = 3.6;
/// The one with the net is asked about from the lawn, and the one on the parasol from under the diving board: they
/// never come nearer to anywhere one stands than some twelve metres.
const FAR: f32 = 14.0;
const PASSES: f32 = 20.0;
/// Where the net is over whoever holds it while they wait for the next.
const RESTS: Vec3 = Vec3::new(-0.5, 3.1, -0.55);
/// How large an empty place is to whoever looks at it, and from how far off.
const PLACE: (f32, f32) = (1.3, 9.0);

impl Sky {
    pub fn remarks(&self, eye: Vec3, acts: &mut Acts) {
        self.places(eye, acts);
        self.people(acts);
    }

    /// Whether an eye at `eye` sees her empty place `hole`: from the side it opens to, past the rocks and,
    /// where she is more than a drawing one sees through, past her.
    pub fn sees(&self, eye: Vec3, hole: usize) -> bool {
        let (own, out) = plan::hole(hole);
        let berth = self.berth();
        let (at, out) = (berth.place(own), berth.turn * out);
        let way = at - eye;
        // Flat along her skin there is nothing of it to be seen.
        if self.wet && way.normalize_or_zero().dot(out) > -0.20 {
            return false;
        }
        let steps = (way.length() / 0.25).ceil().max(1.0) as u32;
        let hull = self.hull();
        !(0..steps).any(|k| {
            let on = eye + way * (k as f32 / steps as f32);
            in_a_rock(on) || self.wet && on.distance(at) > 1.0 && hull.against(on, 0.0).is_some()
        })
    }

    /// Her empty places, for whoever holds a star.
    fn places(&self, eye: Vec3, acts: &mut Acts) {
        let Some((held, _)) = self.brings() else {
            return;
        };
        let (filled, berth) = (self.filled(), self.berth());
        for leaves in LEAVES {
            let at = berth.place(plan::hole(leaves.hole).0);
            let near = at.distance(eye) < PLACE.0 + PLACE.1;
            if filled[leaves.hole] || !near || !self.sees(eye, leaves.hole) {
                continue;
            }
            let says = match (self.wet, self.things[held].wet) {
                (true, _) => "She sleeps in the sea. Her places open at night",
                (_, true) => "Let go of it, and it goes in by itself",
                _ => "Too heavy: it has never been in the sea",
            };
            acts.remarks.push(Remark {
                of: "empty place",
                says,
                at,
                radius: PLACE.0,
                reach: PLACE.1,
            });
        }
    }

    /// Everybody who is here.
    fn people(&self, acts: &mut Acts) {
        let mut say = |of, says, at, radius, reach| {
            acts.remarks.push(Remark {
                of,
                says,
                at,
                radius,
                reach,
            });
        };
        let shows = if self.things[1].untouched() {
            "Points at the star on the lamp post. Cannot reach it either"
        } else {
            "Lets go of a pebble, to see which way is down today"
        };
        say("visitor", shows, SHOWS + CHEST, ROUND, REACH);

        let falls = &self.things[FALLING];
        let catches = match falls.at {
            At::Falls(_) if falls.netted() => "Catches what falls. It never stays in for long",
            At::Sinks(_) => "Catches what falls. In the sea it sinks, right below the rock",
            At::Falls(_) => "Catches what falls. The butterfly net has a hole",
            _ => "Catches what falls. Nothing has, for a while",
        };
        say(
            "guest with the butterfly net",
            catches,
            CATCHES + CHEST,
            0.8,
            FAR,
        );
        if !self.wet {
            // Out over the edge as long as there is one coming or in it, and over their shoulder in between.
            let out = matches!(falls.at, At::Falls(t) if (STREAK * 0.6..STREAK + GLOWS + 0.3).contains(&t));
            let net = if out { CAUGHT } else { CATCHES + RESTS };
            say("butterfly net", catches, net, 0.55, FAR);
        }

        let hangs = if self.wet {
            "Going up. The parasol knows the way"
        } else {
            "Coming down, slowly. Then once more from the top"
        };
        let at = plan::floats(self.drifts) - Vec3::Y * 0.8;
        say("one with the parasol", hangs, at, 0.9, PASSES);

        if self.wet {
            let says = "They do what you did, a moment later";
            say("swimmers", says, RING_MIDDLE, RING_WIDE + 0.4, REACH);
            return;
        }
        for k in 0..RING {
            let says = match k {
                0 => "Next on the diving board. Has been for years",
                k if k + 1 == RING => "Last in the queue, and glad of it",
                k if k % 2 == 1 => "Queues for the diving board. Nobody has gone yet",
                _ => "Would jump at once, but it is not their turn",
            };
            say("bather", says, plan::queue(k) + CHEST, 0.34, REACH);
        }
    }
}
