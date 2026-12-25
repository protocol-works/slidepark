//! What is thrown at somebody: whoever it is thrown at catches it, on their collar, and whoever throws past everybody is
//! told at once where it is.

use relic::prelude::*;

use super::*;

/// How fast something leaves a hand that throws it and does not just let go, in metres a second.
const THROWN: f32 = 2.0;
/// How far whoever a thing belongs to reaches for it, in metres along the floor, and anybody else.
pub const REACHES: f32 = 9.0;
const OTHERS: f32 = 6.0;
/// How far beside them one may look all the same, in radians.
const ASIDE: (f32, f32) = (0.42, 0.13);
/// How far beside the middle of what is aimed at the reticle may be for a throw to be offered: so much, and so much more
/// for every metre. It is a little more than [`crate::interact::aim`] allows, since they turn on after they have pressed.
const MEANT: (f32, f32) = (0.72, 0.03);
/// Seconds it is in the air towards somebody: at least, and for every metre. And how high it goes.
const FLIGHT: (f32, f32, f32) = (0.34, 0.065, 0.55);
/// Seconds after which a miss is said to be one, if it has not come down yet.
const DOWN: f32 = 1.1;

/// What became of the last of the [`HEADS`] that was in the player's hand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum Toss {
    #[default]
    Nothing,
    /// The thing of that head is in the hand.
    Held(usize),
    /// It was thrown so many seconds ago, and nobody has it.
    Falls { index: usize, t: f32 },
}

/// How long the thing flies from `from` to `to`.
fn flight(from: Vec3, to: Vec3) -> f32 {
    FLIGHT.0 + FLIGHT.1 * from.distance(to)
}

/// Where it is after `t` seconds of that, and whether it is there.
pub(super) fn on_the_way(from: Vec3, to: Vec3, t: f32) -> (Vec3, bool) {
    let k = (t / flight(from, to)).min(1.0);
    let up = FLIGHT.2 * 4.0 * k * (1.0 - k);
    (from.lerp(to, k) + Vec3::Y * up, k >= 1.0)
}

/// Whether somebody at `eye` who looks along `look` may have been offered to throw something at `at`.
fn meant(eye: Vec3, look: Vec3, at: Vec3) -> bool {
    let along = (at - eye).dot(look);
    along > 0.0 && (at - eye - look * along).length() < MEANT.0 + MEANT.1 * along
}

/// How far something that flies off at `went` from somebody at `eye` who looks along `look` goes past `at`, in radians:
/// only to the side, for one throws high and low.
fn past(eye: Vec3, [look, went]: [Vec3; 2], at: Vec3) -> f32 {
    let to = at - eye;
    let (flat, way) = (to.with_y(0.0), went.with_y(0.0));
    if flat.length() < 1.3 {
        // Right below them there is no side: up is good enough.
        return if look.dot(to.normalize_or(Vec3::Y)) > 0.55 { 0.0 } else { f32::MAX };
    }
    // Whoever looks at the floor throws nothing at a head.
    let low = look.y.asin() < to.normalize_or(Vec3::Y).y.asin() - 0.75;
    if low || way.length() < 0.05 { f32::MAX } else { way.angle_between(flat) }
}

impl Night {
    /// Whether whoever thing `index` belongs to would catch it from `eye`.
    pub(super) fn in_reach(&self, index: usize, eye: Vec3) -> bool {
        let head = self.queue.all[HEADS[index].1].head();
        (head - eye).with_y(0.0).length() < REACHES
    }

    /// Who catches thing `index`, thrown by somebody at `eye`, who looks one way and lets it go another: whose it is, if they may be meant, or else
    /// whoever stands right there.
    fn catcher(&self, index: usize, eye: Vec3, look: [Vec3; 2]) -> Option<usize> {
        let owner = HEADS[index].1;
        let head = |who: usize| self.queue.all[who].head();
        // What was offered lands, from right under them as well, where every arc leads far past them.
        let offered = meant(eye, look[0], head(owner));
        if self.in_reach(index, eye) && (offered || past(eye, look, head(owner)) < ASIDE.0) {
            return Some(owner);
        }
        // The lifeguard bats it back.
        (0..CAST)
            .filter(|who| *who != LIFEGUARD && *who != owner)
            .filter(|who| (head(*who) - eye).with_y(0.0).length() < OTHERS)
            .filter(|who| past(eye, look, head(*who)) < ASIDE.1)
            .min_by(|a, b| head(*a).distance(eye).total_cmp(&head(*b).distance(eye)))
    }

    /// Follows what leaves the player's hand.
    pub(super) fn toss(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if let Some(index) = Self::in_hand(facts) {
            self.toss = Toss::Held(index);
            return;
        }
        self.toss = match self.toss {
            Toss::Nothing => Toss::Nothing,
            Toss::Held(index) => {
                let state = facts.items.get(HEADS[index].0).filter(|state| state.lies());
                let Some(state) = state.filter(|state| state.went.length() > THROWN) else {
                    self.toss = Toss::Nothing;
                    return;
                };
                let waits = facts.year == Year::Then && self.call == Call::Waits;
                let who = waits.then(|| self.catcher(index, facts.eye, [facts.look, state.went])).flatten();
                if let Some(who) = who.filter(|_| self.heads[index] == Head::Missing) {
                    self.heads[index] = Head::Flies { who, from: state.pose.position, t: 0.0 };
                    Toss::Nothing
                } else {
                    Toss::Falls { index, t: 0.0 }
                }
            }
            Toss::Falls { index, .. } if self.heads[index] != Head::Missing => Toss::Nothing,
            Toss::Falls { index, t } => {
                let low = (facts.items.get(HEADS[index].0)).is_some_and(|state| state.pose.position.y < 0.3);
                if t > DOWN || (t > 0.2 && low) {
                    acts.toast = Some(missed(index, facts.year));
                    Toss::Nothing
                } else {
                    Toss::Falls { index, t: t + dt }
                }
            }
        };
    }
}

/// What is said when nobody has caught thing `index`.
const fn missed(index: usize, year: Year) -> &'static str {
    match (year, index) {
        (Year::Then, 0) => "Nobody caught that. The headphones lie on the floor",
        (Year::Then, 1) => "Nobody caught that. The sunglasses lie on the floor",
        (Year::Then, _) => "Nobody caught that. The cap lies on the floor",
        (_, 0) => "Nobody is here to catch that. The headphones lie on the floor",
        (_, 1) => "Nobody is here to catch that. The sunglasses lie on the floor",
        _ => "Nobody is here to catch that. The cap lies on the floor",
    }
}

/// What is said when thing `index` is back where it was found.
pub(super) const fn returned(index: usize) -> &'static str {
    match index {
        0 => "The headphones are back on the lost-property shelf, today",
        1 => "The sunglasses are back on the lost-property shelf, today",
        _ => "The cap is back on the lamp of No. 9, today",
    }
}
