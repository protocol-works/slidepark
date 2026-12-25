//! The beach ball in the sea of the first visit: it comes up from the setts to over head height, goes as far as
//! somebody throws it, and drifts back into sight. The whale behind the first arch gives it back. On the last visit a
//! child holds it out, and gets it back when it is lost.

use relic::prelude::*;

use super::people::OFFERS;
use super::plan::{self, THROUGH, arch};
use super::state::{BALL, HOOK, RING, Terminus};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts};
use crate::interact::spec::Pose3;

/// Where it keeps to: over the setts between the arches and the shelter, and how far it bobs up and down there and
/// how often a second.
const KEEPS: Vec3 = Vec3::new(-12.2, 2.35, 9.6);
const BOBS: (f32, f32) = (0.13, 1.3);
/// How hard the sea draws it back, per metre it is off, how hard at most, in metres a second, every second, and how much
/// of its speed the water takes every second.
const DRAWS: (f32, f32) = (0.5, 1.1);
const DRAG: f32 = 1.05;
/// Seconds after somebody has let go of it before the sea has it.
const LEAVES: f32 = 0.05;
/// As good as nothing, so that it does not hang in the air like what has no weight.
const LIGHT: f32 = 1e-3;
/// Where the whale swims, how near to her it is given back, and how fast.
const WHALE: (f32, f32) = (3.3, 0.95);
const GIVES: (f32, f32) = (1.9, 3.4);

/// How long after somebody let go of it, and up to which speed, the hook still catches it.
const LINGERS: f32 = 1.5;
const SLOW: f32 = 1.3;

/// How far from the child's hands it may be before it is put back into them, after how many seconds nobody wants it any
/// more that lies about, or that lies where nobody gets to it, and how near it somebody still might.
const SLIPS: f32 = 0.03;
const LOST: (f32, f32) = (20.0, 2.5);
const WANTS: f32 = 2.6;

/// How it goes to the tower on the third visit while nobody has touched it: how hard that pulls at it, how far out it
/// jumps from one time to the next, at most as a share of the way it came, and how large it is.
const PULLS: f32 = 3.2;
const JUMPS: [f32; 3] = [1.3, 0.40, 0.10];
const SHARE: f32 = 0.10;
const LARGE: f32 = 0.2;

/// The ball in the water, or let go of on the last visit.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Afloat {
    /// Where it was a tick ago, and for how many seconds the water has had it.
    was: Vec3,
    since: f32,
    /// How fast it goes, in metres a second.
    speed: f32,
    /// Seconds it has lain about on the last visit.
    lies: f32,
    /// Where it lay on the third visit when down was elsewhere all of a sudden.
    from: Option<Vec3>,
    /// How often the whale has given it back.
    pub given: u8,
}

/// The middle of the whale.
fn whale() -> Vec3 {
    arch(0) + Vec3::Y * WHALE.0 + THROUGH[0] * WHALE.1
}

/// Where the ball is drawn to that is at `at`: out from behind an arch by the way it went in.
fn draws(at: Vec3, time: f32) -> Vec3 {
    let bob = Vec3::Y * BOBS.0 * (time * BOBS.1).sin();
    for (k, through) in THROUGH.into_iter().enumerate() {
        let off = at - arch(k);
        if off.dot(through) > -0.9 && off.with_y(0.0).length() < 5.0 {
            return arch(k) - through * 2.2 + Vec3::Y * KEEPS.y + bob;
        }
    }
    KEEPS + bob
}

/// Where the ball is `t` seconds after down has gone over to the tower, if it lay at `from`: along the setts, and up
/// from the tower again a few times, less and less.
fn falls_over(from: Vec3, t: f32) -> Vec3 {
    let wall = plan::TOWER.z - LARGE;
    let far = (wall - from.z).max(0.0);
    let there = (2.0 * far / PULLS).sqrt();
    if t < there {
        return from.with_z(from.z + 0.5 * PULLS * t * t);
    }
    let mut t = t - there;
    for (k, high) in JUMPS.into_iter().enumerate() {
        let high = high.min(far * SHARE / (k + 1) as f32);
        let half = (2.0 * high / PULLS).sqrt();
        if t < 2.0 * half {
            return from.with_z(wall - high + 0.5 * PULLS * (t - half).powi(2));
        }
        t -= 2.0 * half;
    }
    from.with_z(wall)
}

/// Where the ball is while the child has it: on two hands held out towards the board.
fn on_hands() -> Vec3 {
    let way = (super::shelter::BOARD - OFFERS)
        .with_y(0.0)
        .normalize_or(Vec3::X);
    OFFERS + way * 0.36 + Vec3::Y * 1.05
}

impl Terminus {
    /// The child has the ball for as long as nobody has taken it, whoever pushes past, and gets it back when it is
    /// lost. On the first night it lies there.
    pub(super) fn offers(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(ball) = facts.items.get(BALL) else {
            return;
        };
        let at = ball.pose.position;
        let switched = self.arrives(0.02) || self.since == 0.0;
        if self.alone() {
            if switched && !self.taken(BALL) {
                acts.fall(BALL, Fall::down(1.0));
                let lies = Pose3::new(OFFERS.with_y(0.2), ball.pose.rotation);
                super::hands::put(BALL, lies, acts);
            }
            return;
        }
        if self.taken(BALL) {
            let off = (at - plan::MIDDLE).with_y(0.0).length();
            // On a roof, over the edge or under it.
            let away = ball.gone() || at.y > 2.0 || at.y < 0.0 || off > plan::ROUND + 1.0;
            self.afloat.lies = if self.held[BALL] {
                0.0
            } else {
                self.afloat.lies + dt
            };
            let patience = if away { LOST.1 } else { LOST.0 };
            if self.afloat.lies < patience || !away && self.eye.distance(at) < WANTS {
                return;
            }
            self.touched_once[BALL] = false;
            self.afloat.lies = 0.0;
            acts.toast = Some("The child has the ball again");
        }
        if switched || at.distance(on_hands()) > SLIPS {
            acts.fall(BALL, Fall::nowhere());
            super::hands::put(BALL, Pose3::new(on_hands(), ball.pose.rotation), acts);
        }
    }

    /// The ball that lies before whoever arrives on the third visit goes to the tower as soon as that is down, and can be
    /// taken on the way. Out of there it lies on the setts again.
    pub(super) fn goes_to_the_tower(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(ball) = facts.items.get(BALL).filter(|_| self.lit == 2) else {
            return;
        };
        if self.taken(BALL) || !self.beside {
            if self.afloat.from.take().is_some() && !self.taken(BALL) {
                acts.fall(BALL, Fall::down(1.0));
                acts.drives.push((BALL, Drive::Free(Vec3::ZERO)));
            }
            return;
        }
        let from = *self.afloat.from.get_or_insert(ball.pose.position);
        let at = falls_over(from, self.since);
        let rolled = Quat::from_rotation_x((at.z - from.z) / LARGE);
        let pose = Pose3::new(at, rolled * super::props::rolls().rotation);
        acts.drives.push((BALL, Drive::Offer(pose)));
    }

    /// Moves the ball in the water, and lets the whale have it.
    pub(super) fn floats(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(ball) = facts.items.get(BALL).filter(|ball| !ball.gone()) else {
            return;
        };
        let at = ball.pose.position;
        let wet = self.beside && !self.held[BALL] && !self.caught(facts, BALL);
        if !wet {
            (self.afloat.was, self.afloat.since) = (at, 0.0);
            return;
        }
        let speed = (at - self.afloat.was) / dt.max(1e-4);
        self.afloat.was = at;
        self.afloat.since += dt;
        self.afloat.speed = speed.length();
        if self.afloat.since < LEAVES {
            acts.fall(BALL, Fall::up(LIGHT));
            return;
        }
        let pull = ((draws(at, self.time) - at) * DRAWS.0).clamp_length_max(DRAWS.1);
        let mut speed = speed.clamp_length_max(9.0) * (-DRAG * dt).exp() + pull * dt;
        let off = whale() - at;
        if off.length() < GIVES.0 && speed.dot(off) > 0.0 {
            speed = -THROUGH[0] * GIVES.1 + Vec3::Y * 0.5;
            self.afloat.given = self.afloat.given.saturating_add(1);
            acts.note("terminus-jelly-low", whale(), 0.8, 0.75);
            if self.afloat.given == 1 {
                acts.toast = Some("She gives it back");
            }
        }
        acts.drives.push((BALL, Drive::Free(speed)));
    }

    /// Whether item `index` is on the hook.
    pub(super) fn caught(&self, facts: &Facts<'_>, index: usize) -> bool {
        facts.cradled.get(HOOK).copied().flatten() == Some(index)
    }

    /// What pulls at the hook now, if anything does: hung there, or let go of in the sea so near it that it is caught
    /// on its way up. The ring only does if it was taken in the water, and the ball only if it was let go of there and
    /// not thrown past.
    pub(super) fn catches(&self, facts: &Facts<'_>) -> Option<usize> {
        const CATCHES: f32 = 1.0;
        let near = |index: usize| {
            facts.items.get(index).is_some_and(|item| {
                !item.gone() && item.pose.position.distance(plan::hook()) < CATCHES
            })
        };
        let gently = LEAVES * 2.0 < self.afloat.since
            && self.afloat.since < LINGERS
            && self.afloat.speed < SLOW;
        [(RING, !self.dry), (BALL, true)]
            .into_iter()
            .filter(|(index, wet)| self.beside && *wet && !self.held[*index])
            .find(|(index, _)| {
                self.caught(facts, *index)
                    || self.touched_once[*index] && near(*index) && (*index != BALL || gently)
            })
            .map(|(index, _)| index)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It never jumps from one place to another, never goes into the tower, and comes to lie on it.
    #[test]
    fn it_rolls_to_the_tower_and_lies_there() {
        let from = super::super::props::rolls().position;
        let mut was = from;
        for n in 0..60 * 14 {
            let at = falls_over(from, n as f32 / 60.0);
            assert!(at.distance(was) < 0.2, "{was} to {at}");
            assert!(at.z <= plan::TOWER.z - LARGE + 1e-3, "{at}");
            was = at;
        }
        assert!((was.z - plan::TOWER.z + LARGE).abs() < 1e-3, "{was}");
        assert_eq!(falls_over(was, 0.5), was);
    }

    /// It keeps to where somebody sees it who stands on the setts, and comes out from behind every arch.
    #[test]
    fn the_sea_brings_it_back() {
        assert!((plan::MIDDLE - KEEPS).with_y(0.0).length() < plan::ROUND * 0.5);
        assert!((2.0..3.2).contains(&KEEPS.y));
        for (k, through) in THROUGH.into_iter().enumerate() {
            let behind = arch(k) + through * 2.0 + Vec3::Y * 4.0;
            let to = draws(behind, 0.0);
            assert!((to - arch(k)).dot(through) < -1.0, "{to}");
        }
    }
}
