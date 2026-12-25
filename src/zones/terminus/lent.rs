//! The two steps of the stair that somebody else had a use for: what becomes of them when they are let go of,
//! while time stands still and otherwise, and which of the two gaps takes them.

use relic::prelude::*;

use super::plan::{self, SLAB, STEPS};
use super::stair::LEAP;
use super::state::{LENT, SLABS, Terminus, ease};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

/// How near a gap a step has to be let go of to be drawn there, and how much farther off for whoever looks
/// straight at the gap.
const DRAWN: f32 = 2.5;
const SIGHTED: (f32, f32) = (4.6, 0.965);
/// Seconds that takes, and as many for a step that goes back to where it can be reached.
const GLIDES: f32 = 0.45;
const SETTLES: f32 = 0.9;
/// Seconds after which a step that does not move any more has come to rest, and how upright it lies then.
const RESTS: f32 = 0.6;
const LEVEL: f32 = 0.985;
/// How far from what it leans on a step is laid down.
const ASIDE: f32 = 0.65;
/// Where a floor is that is not there.
const GONE: Vec3 = Vec3::new(0.0, -40.0, 0.0);

/// A step somebody else had a use for.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Slab {
    /// It lies there, or is in a hand, as things are.
    #[default]
    Loose,
    /// It was let go of while time stood still, and comes to rest: from where, to where, for so long.
    Glides(Pose3, Pose3, f32),
    /// It hangs in the air with its middle there.
    Hangs(Vec3),
    /// It had come to lie where nobody gets to it, or on its edge, and lies down where it can be taken.
    Settles(Pose3, Pose3, f32),
}

impl Slab {
    /// Where its middle hangs, or will in a moment, if it does.
    fn at(self) -> Option<Vec3> {
        match self {
            Self::Loose | Self::Settles(..) => None,
            Self::Glides(_, to, _) => Some(to.position),
            Self::Hangs(at) => Some(at),
        }
    }

    /// Whether it hangs in one of the gaps of the stair.
    pub fn mends(self) -> bool {
        matches!(self, Self::Hangs(_)) && self.fills().is_some()
    }

    /// The gap it is in, or on its way to.
    pub fn fills(self) -> Option<usize> {
        let at = self.at()?;
        gaps().iter().position(|gap| gap.distance(at) < 0.05)
    }

    /// Whether it lies about, in no hand and in no gap.
    pub fn lies(self) -> bool {
        matches!(self, Self::Loose | Self::Settles(..))
    }
}

/// How a lent step lies while nothing holds it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lies {
    /// Where it last lay as it should.
    from: Pose3,
    /// Where it was a tick ago, and for how many seconds.
    was: Vec3,
    still: f32,
}

impl Lies {
    /// Both of them where the tram and the shelter have them.
    pub fn at_home() -> [Self; 2] {
        super::props::lent().map(|from| Self {
            from,
            was: from.position,
            still: 0.0,
        })
    }
}

/// Where the middles of the two missing steps belong.
pub fn gaps() -> [Vec3; 2] {
    LENT.map(|k| plan::stair(k).0 - Vec3::Y * SLAB.y * 0.5)
}

/// The gap that takes a lent step which is at `at` and let go of by whoever looks from `eye` along `look`, if there
/// is one that the `other` does not fill: the one looked at, or else the nearest.
pub fn takes(at: Vec3, eye: Vec3, look: Vec3, other: Slab) -> Option<usize> {
    let sight = |gap: Vec3| (gap - eye).normalize_or(look).dot(look);
    let near = |gap: Vec3| {
        gap.distance(at) < DRAWN || (gap.distance(eye) < SIGHTED.0 && sight(gap) > SIGHTED.1)
    };
    let score = |gap: Vec3| {
        if sight(gap) > SIGHTED.1 {
            -sight(gap)
        } else {
            gap.distance(at)
        }
    };
    (gaps().into_iter().enumerate())
        .filter(|(n, gap)| other.fills() != Some(*n) && near(*gap))
        .min_by(|(_, a), (_, b)| score(*a).total_cmp(&score(*b)))
        .map(|(n, _)| n)
}

/// How high the middle of a lent step gets to hang at most: level with the landing, so nobody can build themselves
/// a way to where they never get it back from.
fn highest() -> f32 {
    plan::stair(STEPS - 1).0.y - SLAB.y * 0.5
}

/// Where a lent step comes to hang that is let go of at `at`, far from the gaps: there, and level.
fn hangs(at: Vec3) -> Vec3 {
    at.with_y(at.y.clamp(SLAB.y * 0.5 + 0.01, highest()))
}

/// Whether somebody gets to a step that lies or hangs at `at`.
fn reached(at: Vec3) -> bool {
    let round = (at - plan::MIDDLE).with_y(0.0).length() < plan::BRINK;
    let (far, near, along) = plan::STRIP;
    let strip = (far..1.4).contains(&at.x) && (near..along).contains(&at.z);
    (round || strip) && (0.0..highest() + 0.1).contains(&at.y)
}

/// Where a step is laid down that leans on something at `at`, turned as `turned`: flat, a little nearer to the
/// middle of the round.
fn laid(at: Vec3, turned: Quat) -> Pose3 {
    let long = (turned * Vec3::Z).with_y(0.0).normalize_or(Vec3::Z);
    let inwards = (plan::MIDDLE - at).with_y(0.0).normalize_or(Vec3::X);
    Pose3::new(
        (at + inwards * ASIDE).with_y(SLAB.y * 0.5 + 0.004),
        Quat::from_rotation_y(long.x.atan2(long.z)),
    )
}

/// On its way from one place to the other.
fn between(from: Pose3, to: Pose3, k: f32) -> Pose3 {
    let k = ease(k);
    Pose3::new(
        from.position.lerp(to.position, k),
        from.rotation.slerp(to.rotation, k),
    )
}

impl Terminus {
    /// The gap that would take the step in somebody's hands if they let go of it now.
    pub(super) fn offers_gap(&self, facts: &Facts<'_>) -> Option<usize> {
        let n = SLABS.iter().position(|slab| self.held[*slab])?;
        let at = facts.items.get(SLABS[n])?.pose.position;
        self.stopped()
            .then(|| takes(at, facts.eye, facts.look, self.slabs[1 - n]))
            .flatten()
    }

    /// Lets go of step `n`. While time stands still it goes into a gap or, if it was picked up in such time, hangs
    /// where it is.
    pub(super) fn lets_go_of(&mut self, n: usize, facts: &Facts<'_>, acts: &mut Acts) {
        let index = SLABS[n];
        let Some(step) = facts.items.get(index) else {
            return;
        };
        if self.lit != 1 {
            return;
        }
        let gap = takes(step.pose.position, facts.eye, facts.look, self.slabs[1 - n]);
        if !self.stopped() {
            if gap.is_some() && !self.told[1] {
                self.told[1] = true;
                acts.toast = Some("Nothing stays up there while time goes on");
            }
            return;
        }
        if gap.is_none() && !self.told[0] {
            self.told[0] = true;
            acts.toast = Some("Not a gap");
        } else if gap.is_none() && !self.still[n] {
            acts.toast = Some("It still remembers falling");
        }
        let to = match gap {
            Some(gap) => gaps()[gap],
            None if self.still[n] && reached(step.pose.position) => hangs(step.pose.position),
            None => return,
        };
        // What it remembers would have it down again as soon as nothing holds it.
        self.still[n] = true;
        acts.fall(index, Fall::nowhere());
        self.slabs[n] = Slab::Glides(step.pose, Pose3::new(to, Quat::IDENTITY), 0.0);
        acts.cue("terminus-rises", step.pose.position, 0.6);
    }

    /// Moves the lent steps to where they come to rest, and lays down what can be stood on.
    pub(super) fn lends(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for (n, item) in SLABS.into_iter().enumerate() {
            let Some(state) = facts.items.get(item) else {
                continue;
            };
            if state.is_held() {
                self.slabs[n] = Slab::Loose;
                self.lies[n].still = 0.0;
            }
            match &mut self.slabs[n] {
                Slab::Glides(from, to, since) => {
                    *since += dt;
                    let (to, there) = (*to, *since >= GLIDES);
                    acts.drives
                        .push((item, Drive::To(between(*from, to, *since / GLIDES))));
                    if there {
                        acts.drives.push((item, Drive::Free(Vec3::ZERO)));
                        acts.cue("terminus-step", to.position, 0.6);
                        self.slabs[n] = Slab::Hangs(to.position);
                    }
                }
                Slab::Settles(from, to, since) => {
                    *since += dt;
                    let there = *since >= SETTLES;
                    acts.drives
                        .push((item, Drive::To(between(*from, *to, *since / SETTLES))));
                    if there {
                        acts.fall(item, Fall::down(1.0));
                        acts.drives.push((item, Drive::Free(Vec3::ZERO)));
                        acts.cue("terminus-step", to.position, 0.35);
                        self.slabs[n] = Slab::Loose;
                    }
                }
                Slab::Loose if !state.is_held() && !state.gone() => {
                    self.settles(n, dt, state.pose, acts);
                }
                Slab::Loose | Slab::Hangs(_) => {}
            }
            let deck = LEAP.len() + n;
            let floor = match self.slabs[n] {
                Slab::Hangs(at) if facts.year == Year::Beside => Some(at),
                _ => None,
            };
            acts.decks[deck] = floor.unwrap_or(GONE);
            // It waits for whoever stands where it comes to be.
            acts.deck(deck as u32, floor.is_none());
        }
    }

    /// Looks after step `n`, which nobody holds and which is at `pose`: once it has come to rest it lies flat, where
    /// somebody gets to it.
    fn settles(&mut self, n: usize, dt: f32, pose: Pose3, acts: &mut Acts) {
        let lies = &mut self.lies[n];
        lies.still = if pose.position.distance(lies.was) < 2e-3 {
            lies.still + dt
        } else {
            0.0
        };
        lies.was = pose.position;
        if lies.still < RESTS {
            return;
        }
        let flat = (pose.rotation * Vec3::Y).y.abs() > LEVEL;
        if flat && reached(pose.position) {
            lies.from = pose;
            return;
        }
        lies.still = 0.0;
        let beside = laid(pose.position, pose.rotation);
        let to = if flat || !reached(beside.position) {
            lies.from
        } else {
            beside
        };
        self.slabs[n] = Slab::Settles(pose, to, 0.0);
        acts.cue("terminus-rises", pose.position, 0.35);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From in front of a gap, from beside it, from below and from the stair: whoever lets go near it has let go in
    /// it, and nobody has in both.
    #[test]
    fn a_gap_takes_what_is_let_go_of_near_it() {
        let [low, high] = gaps();
        let away = |off: Vec3| takes(low + off, low + off * 1.3, -off.normalize(), Slab::Loose);
        for off in [Vec3::X, Vec3::Z, Vec3::NEG_Z, Vec3::NEG_Y * 0.6] {
            assert!(away(off * 2.3).is_some(), "{off}");
            assert_eq!(away(off * 6.0), None, "{off}");
        }
        let aside = low + Vec3::Z * 1.2;
        // Looking past both, the nearest; looking at one, that.
        assert_eq!(takes(aside, aside, Vec3::Z, Slab::Loose), Some(0));
        let eye = low + Vec3::Z * 3.0;
        for (n, gap) in gaps().into_iter().enumerate() {
            let look = (gap - eye).normalize();
            assert_eq!(takes(aside, eye, look, Slab::Loose), Some(n));
        }
        // Two steps never come to hang in the same one.
        assert_eq!(takes(aside, aside, Vec3::Z, Slab::Hangs(low)), Some(1));
        assert_eq!(takes(aside, aside, Vec3::Z, Slab::Hangs(high)), Some(0));
        assert!(Slab::Hangs(high).mends() && !Slab::Hangs(low.lerp(high, 0.4)).mends());
    }

    #[test]
    fn no_step_hangs_higher_than_the_stair() {
        for y in [0.0, 1.5, 3.0, 9.0, 24.0] {
            let hangs = hangs(Vec3::new(-9.0, y, 3.0)).y;
            assert!((0.0..=highest() + 1e-4).contains(&hangs), "{y}: {hangs}");
        }
    }

    /// What is laid down lies flat where somebody gets to it, and so do both of them at home.
    #[test]
    fn a_step_that_leans_on_a_pier_is_laid_down_within_reach() {
        for home in super::super::props::lent() {
            assert!(reached(home.position), "{}", home.position);
        }
        for k in 0..3 {
            let pier = plan::arch(k) - plan::THROUGH[k] * 0.4 + Vec3::Y * 0.4;
            let laid = laid(pier, Quat::from_rotation_x(0.7));
            assert!(reached(laid.position), "{}", laid.position);
            assert!((laid.rotation * Vec3::Y).y > 0.9999);
        }
        assert!(!reached(plan::MIDDLE + Vec3::X * 13.0 + Vec3::Z * 9.0));
    }
}
