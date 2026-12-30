//! The stair to the second arch, which has come apart. Time and again its steps leap up from the setts,
//! are a stair for the blink of an eye, and fall down again on the other side. Whoever puts the diamond
//! on stops the clock: what stands still holds. Two steps are missing: what
//! becomes of them is in [`super::lent`].

use relic::prelude::*;

use super::plan::{self, STEPS};
use super::state::{MENDED, Terminus, ease};
use crate::interact::film::{Acts, Facts};
use crate::interact::spec::Pose3;

/// Seconds from one leap to the next, and when in between the steps are where they belong.
pub const PERIOD: f32 = 6.4;
pub const APEX: f32 = 2.7;
/// How heavily they fall, in metres a second, every second: in a dream things take their time.
const PULL: f32 = 2.1;
/// Seconds before and after that moment in which time that is stopped still comes to rest there, and as many for
/// whoever has missed it twice.
pub const NEAR: [f32; 2] = [1.1, 1.6];
/// Seconds from the beat of one step to that of the next.
const BEAT: f32 = 0.24;
/// How near somebody has to be for the steps to leap at all: whoever arrives sees it from where they stand.
const CALLS: f32 = 11.0;
/// How straight somebody has to look at the stair, and for how many seconds round its moment, to have seen it, and how
/// long round that is.
const LOOKS: (f32, f32) = (0.90, 0.80);
const ROUND: f32 = 0.55;

/// The last step that takes along whoever stands on it when it leaps: from there on up one has to walk.
const TAKES: usize = 2;

/// What of it are floors that move ([`crate::interact::film::FilmSet::decks`]): the steps that leap, by
/// their number, and then the two lent ones.
pub const LEAP: [usize; 6] = [0, 1, 2, 5, 6, 7];
/// Half the thickness of the floor that lies on a lent step.
pub const FILM: f32 = 0.01;
/// Where a floor is that is not there.
const GONE: Vec3 = Vec3::new(0.0, -40.0, 0.0);

/// What is said when time is stopped for the first time, and no longer than it is.
pub const STILL: &str = "Time stands still";

/// The stair.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Stair {
    /// In pieces, on the setts.
    Lies,
    /// On its way up or down: seconds since its steps last lay still, and whether they go over to the
    /// other side or come back from there.
    Leaps(f32, bool),
    /// Whole again, for good.
    Mended,
}

/// How far step `k` is from its place, `off` seconds after it was there, and how it is turned.
fn flies(k: usize, off: f32, over: bool) -> Pose3 {
    let (top, size) = plan::stair(k);
    let home = top - Vec3::Y * size.y * 0.5;
    let rest = size.y * 0.5 + 0.004;
    let long = (2.0 * (home.y - rest) / PULL).sqrt();
    let side = if k.is_multiple_of(2) { 1.0 } else { -1.0 };
    let speed = Vec3::new(0.10, 0.0, side * (1.45 - 0.05 * k as f32));
    let off = off.clamp(-long, long);
    let way = if over { off } else { -off };
    let share = way / long;
    Pose3::new(
        (home + speed * way).with_y(home.y - 0.5 * PULL * off * off),
        Quat::from_rotation_y(share * share.abs() * side * 0.55),
    )
}

impl Stair {
    /// Where step `k` is.
    pub fn step_at(self, k: usize, time: f32) -> Pose3 {
        let (since, over) = match self {
            Self::Mended => (APEX, true),
            Self::Lies => (0.0, true),
            Self::Leaps(since, over) => (since, over),
        };
        if k + 1 >= STEPS {
            return flies(k, 0.0, true);
        }
        let mut pose = flies(k, since - APEX, over);
        if since <= 0.0 && self != Self::Lies {
            // Lying there they twitch, one after the other, as if somebody had called them. On the first night
            // nobody has.
            let beat = (time * 0.26 + k as f32 * 0.171).fract() / 0.16;
            if beat < 1.0 {
                pose.position.y += 0.07 * (beat * std::f32::consts::PI).sin();
            }
        }
        pose
    }

    /// Whether its steps are on the ground, where one can stand on any of them.
    pub fn lies(self) -> bool {
        matches!(self, Self::Lies | Self::Leaps(..=0.0, _))
    }

    /// Whether it was stopped too early to come to rest in its moment, which it does from as far off as `near`, or
    /// too late, if either.
    pub fn missed(self, near: f32) -> Option<bool> {
        let Self::Leaps(since, _) = self else {
            return None;
        };
        let left = APEX - since;
        (left.abs() >= near).then_some(left > 0.0)
    }

    /// Itself as it is to be seen `stopped` seconds after time was: whoever missed its moment sees the
    /// steps strain towards it once, and give up. What has not left the setts stays there.
    pub fn strains(self, stopped: f32, near: f32) -> Self {
        let (Self::Leaps(since, over), Some(early)) = (self, self.missed(near)) else {
            return self;
        };
        if since <= 0.0 {
            return self;
        }
        let way = if early { 1.0 } else { -1.0 };
        let lean = 0.30 * ease(stopped / 0.35) * (1.0 - ease((stopped - 0.45) / 0.9));
        // What lies on the setts cannot get any lower.
        Self::Leaps((since + way * lean).clamp(0.01, PERIOD - 0.01), over)
    }

    /// The step whose beat it is between this and `next`: one after the other they announce themselves on
    /// the way up, and the landing is the last.
    pub fn beat(self, next: Self) -> Option<usize> {
        let (Self::Leaps(was, _), Self::Leaps(now, _)) = (self, next) else {
            return None;
        };
        (0..STEPS).find(|k| {
            let at = APEX - (STEPS - 1 - k) as f32 * BEAT;
            was < at && now >= at
        })
    }

    /// How far the run up to the moment has got, `1.0` being the moment itself, and how much of that is
    /// left when it is over.
    pub fn runs(self) -> Option<(f32, f32)> {
        let Self::Leaps(since, _) = self else {
            return None;
        };
        let long = STEPS as f32 * BEAT;
        let up = 1.0 + (since - APEX) / long;
        let after = ease(1.0 - (since - APEX) / 1.3);
        (up > 0.0 && after > 0.0).then_some((up.min(1.0), if up < 1.0 { 0.0 } else { after }))
    }

    /// Moves on: `calls` says whether somebody is near enough for it to leap, and `near` from how far off its
    /// moment it comes to rest there. Returns whether the steps have just struck the setts.
    pub fn step(&mut self, dt: f32, stopped: bool, calls: bool, near: f32) -> bool {
        let Self::Leaps(since, over) = self else {
            return false;
        };
        if stopped {
            let left = APEX - *since;
            if left.abs() < near {
                *since += left * (1.0 - (-dt * 7.0).exp());
            }
            return false;
        }
        if *since <= 0.0 && !calls {
            return false;
        }
        let was = *since;
        *since += dt;
        if *since >= PERIOD {
            (*since, *over) = (0.0, !*over);
        }
        let lands = APEX + 1.45;
        was < lands && *since >= lands
    }
}

/// Whether somebody at `feet` is near enough for the steps to leap.
pub fn calls(feet: Vec3) -> bool {
    let foot = plan::stair(3).0;
    (feet - foot).with_y(0.0).length() < CALLS
}

/// The floors of the steps that leap: solid while they hang still or lie, and in between only for
/// whoever stands on one of the first few.
pub fn floors(stair: Stair, stopped: bool, feet: Option<Vec3>, time: f32, acts: &mut Acts) {
    for (n, k) in LEAP.into_iter().enumerate() {
        let (top, size) = plan::stair(k);
        let pose = stair.step_at(k, time);
        let off = pose.position - (top - Vec3::Y * size.y * 0.5);
        let carries = k <= TAKES
            && feet.is_some_and(|feet| {
                let from = feet - pose.position - Vec3::Y * size.y * 0.5;
                from.x.abs() < size.x * 0.5 + 0.1
                    && from.z.abs() < size.z * 0.5 + 0.1
                    && (-0.08..0.3).contains(&from.y)
            });
        let there = match stair {
            Stair::Leaps(since, _) => since <= 0.0 || stopped || carries,
            Stair::Lies => true,
            Stair::Mended => false,
        };
        acts.decks[super::bodies::VISITS + n] = if there { off } else { GONE };
    }
}

impl Terminus {
    /// The second: the stair to the next arch does not stay whole for longer than a blink.
    pub fn second(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let stopped = self.stopped();
        if !stopped && self.since == 0.0 && self.missed().is_some() {
            self.misses = self.misses.saturating_add(1);
        }
        let calls = facts.feet.is_some_and(calls);
        let (was, near) = (self.stair, self.window());
        if self.stair.step(dt, stopped, calls, near) {
            acts.cue("terminus-step", plan::stair(3).0.with_y(0.1), 0.9);
        }
        if let Some(beat) = was.beat(self.stair) {
            let note = [
                "terminus-beat-1",
                "terminus-beat-2",
                "terminus-beat-3",
                "terminus-beat-4",
                "terminus-beat-5",
                "terminus-beat-6",
                "terminus-beat-7",
                "terminus-beat-8",
                "terminus-beat-9",
            ][beat];
            acts.cue(note, plan::stair(beat).0, 0.7);
        }
        self.watches(dt, facts);
        if stopped && self.since == 0.0 && !self.told[2] {
            // On the visit before the same key made water of the air.
            self.told[2] = true;
            acts.toast = Some(STILL);
        }
        if !stopped && self.since == 0.0 {
            acts.unsays = Some(STILL);
        }
        if stopped && self.since == 0.0 {
            // One hears by how much it was missed.
            if let Some(early) = self.missed() {
                let name = if early {
                    "terminus-early"
                } else {
                    "terminus-late"
                };
                acts.cue(name, self.stair.step_at(4, self.time).position, 0.8);
            }
        }
        self.lends(dt, facts, acts);
        self.stood |= stopped && self.missed().is_none();
        let up = plan::stair(STEPS - 1).0;
        let climbs =
            (facts.feet).is_some_and(|feet| feet.y > up.y - 0.1 && feet.distance(up) < 1.6);
        // It has to be a stair: nobody rides up on what is only on its way.
        if climbs && stopped && self.slabs.iter().all(|slab| slab.mends()) {
            acts.step(MENDED);
        }
    }

    /// Whoever has had the whole stair before their eyes for a moment knows that it was one, and nobody else does.
    fn watches(&mut self, dt: f32, facts: &Facts<'_>) {
        let whole = matches!(self.stair, Stair::Leaps(since, _) if (since - APEX).abs() < ROUND);
        let to = (plan::stair(4).0 - facts.eye).normalize_or(facts.look);
        self.watched = if whole && facts.feet.is_some() && to.dot(facts.look) > LOOKS.0 {
            self.watched + dt
        } else {
            0.0
        };
        self.leapt |= self.watched > LOOKS.1;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_steps_are_a_stair_for_a_moment_and_never_jump() {
        for k in 0..STEPS {
            let at = |since: f32, over| Stair::Leaps(since, over).step_at(k, 0.9).position;
            let top = at(APEX, true) + Vec3::Y * plan::stair(k).1.y * 0.5;
            assert!(top.distance(plan::stair(k).0) < 1e-3, "step {k}");
            let ends = at(PERIOD, true).distance(at(1e-4, false));
            assert!(ends < 0.02, "step {k} jumps by {ends}");
            for j in 1..640 {
                let far = at(j as f32 * 0.01, true).distance(at(j as f32 * 0.01 + 0.01, true));
                assert!(far < 0.05, "step {k}: {far}");
            }
        }
    }

    #[test]
    fn time_that_is_stopped_near_the_moment_comes_to_rest_in_it() {
        let [near, wide] = NEAR;
        for (off, near) in [
            (-1.05, near),
            (0.0, near),
            (1.05, near),
            (-1.5, wide),
            (1.5, wide),
        ] {
            let since = APEX + off;
            let mut stair = Stair::Leaps(since, true);
            assert_eq!(stair.missed(near), None);
            for _ in 0..90 {
                stair.step(1.0 / 60.0, true, true, near);
            }
            let Stair::Leaps(rests, _) = stair else {
                panic!("it is still in the air")
            };
            assert!((rests - APEX).abs() < 0.01, "from {since} to {rests}");
        }
    }

    /// On the first night the pieces lie as still as anything: there is no stair to be had yet.
    #[test]
    fn the_pieces_lie_still_until_their_night() {
        for k in 0..STEPS {
            let lies = |time: f32| Stair::Lies.step_at(k, time).position;
            assert!(
                (0..200).all(|j| lies(j as f32 * 0.1) == lies(0.0)),
                "step {k}"
            );
        }
        let twitches = |time: f32| Stair::Leaps(0.0, true).step_at(2, time).position;
        assert!((0..200).any(|j| twitches(j as f32 * 0.1) != twitches(0.0)));
    }

    /// Whoever stands where one comes out of the slide sees it leap without a step.
    #[test]
    fn it_leaps_for_whoever_arrives() {
        assert!(calls(plan::arrival().position));
        assert!(!calls(Vec3::new(-9.0, 0.0, 6.8)));
    }
}
