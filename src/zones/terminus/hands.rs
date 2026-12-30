//! What becomes of the loose things of Terminus when somebody takes them, lets go of them or switches the goggles:
//! they fall the way things fall on that side of the diamond, and one feels it in the hand.

use relic::prelude::*;

use super::state::{BALL, POT, RING, SLABS, THINGS, Terminus};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

/// How slowly things rise and sink in the water.
const AFLOAT: f32 = 0.32;
/// How near its place a thing still is there, and how far it goes in one tick if it is put back.
const THERE: f32 = 0.35;
const BACK: f32 = 1.5;

/// Puts item `index` back to `pose`, whichever year is on show, and lets it be there.
pub(super) fn put(index: usize, pose: Pose3, acts: &mut Acts) {
    acts.drives.push((index, Drive::To(pose)));
    acts.drives.push((index, Drive::Free(Vec3::ZERO)));
}

impl Terminus {
    /// How `index` falls now.
    fn falls(&self, index: usize) -> Fall {
        if self.wall || self.lit == 2 && self.beside {
            // Down is towards the tower. The ball is light, and one sees it go there.
            Fall::new(Vec3::Z, if index == BALL { 0.5 } else { 1.0 })
        } else if self.beside && self.lit == 0 && !SLABS.contains(&index) {
            Fall::up(AFLOAT)
        } else if self.stopped() {
            Fall::nowhere()
        } else {
            // Stone does so in the sea as well.
            Fall::down(1.0)
        }
    }

    /// Whether `index` falls another way as soon as the goggles are switched: everything does that is in a hand or was,
    /// but for the plant, which belongs to the wall. What becomes of a step out of the hand is in [`super::lent`].
    fn turns(&self, index: usize) -> bool {
        if self.held[index] {
            return index != POT;
        }
        match SLABS.iter().position(|slab| *slab == index) {
            Some(_) => false,
            None => index != POT && self.touched_once[index],
        }
    }

    /// Says so when something somebody has had is back where it was: nobody sees it go there.
    fn says_where(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let [doorstep, footstool] = super::props::lent();
        for (index, home, says) in [
            (
                RING,
                super::props::buoy(),
                "The lifebuoy is back at its post",
            ),
            (BALL, super::props::rolls(), "The ball is back where it lay"),
            (SLABS[0], doorstep, "The step is back at the tram"),
            (SLABS[1], footstool, "The step is back in the shelter"),
        ] {
            let Some(item) = facts.items.get(index).filter(|item| !item.gone()) else {
                continue;
            };
            let (at, was) = (item.pose.position, self.last[index]);
            self.last[index] = at;
            let jumped = at.distance(home.position) < THERE && at.distance(was) > BACK;
            if jumped && !self.fresh && self.touched_once[index] && !self.held[index] {
                acts.toast = Some(says);
            }
        }
    }

    /// Notes what was taken and what was let go of.
    pub(super) fn hands(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let had = self.held;
        for index in 0..THINGS {
            let held = facts.holds(index);
            if held && !self.held[index] {
                self.touched_once[index] = true;
                acts.fall(index, self.falls(index));
            }
            self.held[index] = held;
            if self.since == 0.0 && self.turns(index) {
                acts.fall(index, self.falls(index));
            }
        }
        self.says_where(facts, acts);
        let at = |index: usize| facts.items.get(index).map(|item| item.pose.position);
        self.carried = at(RING).filter(|_| self.lit == 0 && self.held[RING]);
        self.potted = !self.held[POT]
            && at(POT).is_none_or(|at| at.distance(super::props::pot().position) < THERE);
        if self.fresh && self.lit == 1 {
            // Whatever somebody did with them the night before, the stair can be mended.
            for (index, home) in SLABS.into_iter().zip(super::props::lent()) {
                acts.fall(index, Fall::down(1.0));
                put(index, home, acts);
            }
            self.lies = super::lent::Lies::at_home();
        }
        if self.fresh && self.lit == 2 {
            // It may have gone up with the basket.
            acts.fall(BALL, Fall::down(1.0));
            put(BALL, super::props::rolls(), acts);
        }
        self.untouched(facts, acts);
        if !self.fresh {
            self.goes_to_the_tower(facts, acts);
        }
        for (n, index) in SLABS.into_iter().enumerate() {
            if had[index] && !self.held[index] {
                self.lets_go_of(n, facts, acts);
            }
        }
        self.gap = self.offers_gap(facts);
        acts.sets = self.gap.map(|_| super::lent::FILLS);
    }

    /// The ring and the ball are part of the place until somebody takes them: in the water they want to go
    /// up, and the ring tugs at its line. Out of it they fall back.
    fn untouched(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let wet = self.beside && self.lit == 0;
        // So do the lent steps, for as long as they do not hang anywhere.
        let loose = |n: usize| self.lit < 2 && self.slabs[n].lies();
        acts.follows = 1 << BALL
            | u32::from(self.lit == 0 || !self.touched_once[RING]) << RING
            | u32::from(loose(0)) << SLABS[0]
            | u32::from(loose(1)) << SLABS[1];
        let waits = !self.held[RING] && !self.basket.is_open();
        if wet && self.since == 0.0 && self.touched_once[RING] && waits {
            // Wherever somebody has put it down, the sea takes it back to its post, where it shows what it
            // wants.
            self.touched_once[RING] = false;
            put(RING, super::props::buoy(), acts);
            acts.toast = Some("The lifebuoy is back at its post");
        }
        for index in [RING, BALL] {
            // Two throw it to each other, a child holds it out, and the ring stands out from its post by itself.
            let moves = [(BALL, 1), (BALL, 3), (RING, 2)].contains(&(index, self.lit));
            if moves || self.touched_once[index] || self.since != 0.0 {
                continue;
            }
            acts.fall(index, self.falls(index));
            if index == RING && !wet {
                acts.drives.push((RING, Drive::Home));
            }
        }
        let tethered = wet && !self.touched_once[RING];
        self.buoy = (facts.items.get(RING))
            .filter(|_| tethered)
            .map(|ring| ring.pose.position);
        acts.barrier(super::state::LINE, !tethered);
        let home = super::props::lent()[1].position;
        self.stool = (facts.items.get(SLABS[1]))
            .is_some_and(|slab| !slab.gone() && slab.pose.position.distance(home) < 0.3);
    }

    /// The plant belongs to the wall: let go of today it would lie up there where nobody gets to.
    pub(super) fn keeps_the_plant(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let today = facts.tints.get(POT).is_some_and(|t| t.year == Year::Today);
        if today && !self.held[POT] {
            if self.touched_once[POT] {
                acts.toast = Some("It goes back to where it is watered");
            }
            self.touched_once[POT] = false;
            acts.drives.push((POT, Drive::Home));
        }
    }
}
