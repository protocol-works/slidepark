//! What becomes of the loose things of Terminus when somebody takes them and lets go of them: they fall the
//! way things fell where they were last picked up.

use relic::prelude::*;

use super::plan;
use super::stair::{self, Slab};
use super::state::{BALL, POT, RING, SLABS, THINGS, Terminus};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

/// How slowly things rise and sink in the water.
const AFLOAT: f32 = 0.32;
/// How near its place a thing still is there.
const THERE: f32 = 0.35;

/// Puts item `index` back to `pose`, whichever year is on show, and lets it be there.
fn put(index: usize, pose: Pose3, acts: &mut Acts) {
    acts.drives.push((index, Drive::To(pose)));
    acts.drives.push((index, Drive::Free(Vec3::ZERO)));
}

impl Terminus {
    /// How things fall for whoever picks `index` up now.
    fn falls(&self, index: usize) -> Fall {
        if self.wall || self.lit == 2 && self.beside {
            // Down is towards the tower.
            Fall::new(Vec3::Z, 1.0)
        } else if self.beside && self.lit == 0 && !SLABS.contains(&index) {
            Fall::up(AFLOAT)
        } else if self.stopped() {
            Fall::nowhere()
        } else {
            // Stone does so in the sea as well.
            Fall::down(1.0)
        }
    }

    /// Notes what was taken and what was let go of. Returns which of the two lent steps come to rest in the
    /// air where they were let go of.
    pub(super) fn hands(&mut self, facts: &Facts<'_>, acts: &mut Acts) -> [bool; 2] {
        let had = self.held;
        for index in 0..THINGS {
            let held = facts.holds(index);
            if held && !self.held[index] {
                self.touched_once[index] = true;
                acts.fall(index, self.falls(index));
                if index == RING {
                    self.dry = !(self.beside && self.lit == 0);
                }
                if let Some(n) = SLABS.iter().position(|slab| *slab == index) {
                    self.still[n] = self.stopped();
                }
            }
            self.held[index] = held;
        }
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
        }
        self.untouched(facts, acts);
        self.lets_go(had, facts, acts)
    }

    /// A lent step hangs in the air if it was picked up while time stood still, and in a gap of the stair in
    /// any case.
    fn lets_go(&mut self, had: [bool; THINGS], facts: &Facts<'_>, acts: &mut Acts) -> [bool; 2] {
        let mut rests = [false; 2];
        for (n, index) in SLABS.into_iter().enumerate() {
            let Some(step) = facts.items.get(index) else {
                continue;
            };
            if !had[index] || self.held[index] || !self.stopped() {
                continue;
            }
            if !self.still[n] {
                if stair::gap(step.pose.position, self.slabs[1 - n]).is_none() {
                    acts.toast = Some("It still remembers falling");
                    continue;
                }
                // What it remembers would have it down again as soon as nothing holds it.
                self.still[n] = true;
                acts.fall(index, Fall::nowhere());
            }
            rests[n] = true;
        }
        rests
    }

    /// The ring and the ball are part of the place until somebody takes them: in the water they want to go
    /// up, and the ring tugs at its line. Out of it they fall back.
    fn untouched(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let wet = self.beside && self.lit == 0;
        // So do the lent steps, for as long as they do not hang anywhere.
        let loose = |n: usize| self.lit < 2 && self.slabs[n] == Slab::Loose;
        acts.follows = 1 << BALL
            | u32::from(self.lit == 0 || !self.touched_once[RING]) << RING
            | u32::from(loose(0)) << SLABS[0]
            | u32::from(loose(1)) << SLABS[1];
        let waits = !self.held[RING] && !self.hooked && !self.basket.is_open();
        if wet && self.since == 0.0 && self.touched_once[RING] && waits {
            // Wherever somebody has put it down, the sea takes it back to its post, where it shows what it
            // wants.
            self.touched_once[RING] = false;
            self.dry = false;
            put(RING, super::props::buoy(), acts);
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

    /// Whether the ring is on the hook now: hung there, or let go of in the sea so near it that it is caught
    /// on its way up.
    pub(super) fn catches(&self, facts: &Facts<'_>) -> bool {
        const CATCHES: f32 = 1.0;
        let floats = self.beside && self.touched_once[RING] && !self.held[RING] && !self.dry;
        self.hooked
            || floats
                && facts.items.get(RING).is_some_and(|ring| {
                    !ring.gone() && ring.pose.position.distance(plan::hook()) < CATCHES
                })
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
