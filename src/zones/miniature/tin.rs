//! What becomes of the can of colour: once it has run out it is another thing, an empty can, that
//! slips off the hook, drops in front of the table and lies there.

use relic::prelude::*;

use super::loose::{CAN, EMPTY};
use super::state::{POUR, Stage};
use crate::interact::film::{Acts, Drive, Facts, Leak};

/// How it leaves the hook: forward over the edge of the table, metres per second.
const SLIPS: Vec3 = Vec3::new(-0.42, 0.25, 1.75);
/// How far the rest of the colour in it reaches.
const DREGS: f32 = 0.42;

/// The can.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Tin {
    /// There is colour in it.
    Full,
    /// It has just run out, where it hangs.
    RunsOut,
    /// Empty, and falling so fast.
    Empty(f32),
}

impl Stage {
    /// One tick of it.
    pub(super) fn empties(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        if !self.film {
            return;
        }
        let (Some(can), Some(tin)) = (facts.items.get(CAN), facts.items.get(EMPTY)) else {
            return;
        };
        self.tin = match self.tin {
            Tin::Full if self.pours >= POUR && !can.gone() => {
                acts.drives.push((CAN, Drive::Away));
                acts.drives.push((EMPTY, Drive::To(can.pose)));
                Tin::RunsOut
            }
            Tin::Full => Tin::Full,
            Tin::RunsOut => {
                acts.drives.push((EMPTY, Drive::Free(SLIPS)));
                acts.cue("tin-slips", can.pose.position, 0.7);
                Tin::Empty(0.0)
            }
            Tin::Empty(fell) => {
                // A little of every colour is left in it, and that is enough to weigh something.
                if self.items[EMPTY].1 {
                    acts.leaks.push(Leak::new(tin.pose.position, DREGS));
                }
                let falls = -self.speeds[EMPTY].y;
                if fell > 0.9 && falls < fell * 0.4 {
                    acts.cue("tin-lands", tin.pose.position, (fell * 0.3).min(1.0));
                }
                Tin::Empty(falls.max(0.0))
            }
        };
    }
}
