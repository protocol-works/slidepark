//! The beach ball that goes to and fro between the guests and the rider: the one thing to do with the
//! hands. When it comes down before the rider a press of the key sends it off, high and far; whoever does
//! nothing is hit by it, and it hops back to the nearest of them by itself. So it never stops.

use relic::prelude::*;

use crate::links::meshkit::{hash1, smooth};

/// The rider among the players; the guests are the numbers after it.
pub const YOU: usize = 0;
/// How long a throw takes, how much longer one that was hit, and one that only bounced: seconds.
const TAKES: f32 = 1.5;
const HIT: f32 = 2.1;
const BOUNCED: f32 = 1.3;
/// How high it goes over the line from hand to hand, for each of those.
const HIGH: [f32; 3] = [1.6, 3.4, 0.8];
/// For so long before it is there it can be hit.
const REACH: f32 = 0.6;
/// How much faster the rest of its way goes once the rider has struck out for it.
const MEETS: f32 = 2.2;
/// Every so many throws at the latest it comes to the rider.
const TURN: u32 = 3;

/// How the last throw came about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Throw {
    Thrown,
    Hit,
    Bounced,
}

/// Where it is.
#[derive(Clone, Copy, Debug, PartialEq)]
enum State {
    /// Nobody has it yet, or somebody has kept it.
    Away,
    /// From one to another, so many seconds under way.
    Flies {
        from: usize,
        to: usize,
        since: f32,
        throw: Throw,
        /// The rider's hand is on its way to it.
        struck: bool,
    },
}

/// The game.
#[derive(Clone, Copy, Debug)]
pub struct Ball {
    state: State,
    /// Throws so far, and those since the rider had it.
    count: u32,
    since_you: u32,
    /// How often the rider hit it, and seconds since the last time.
    pub hits: u32,
    pub cheered: f32,
}

impl Ball {
    pub const fn new() -> Self {
        Self {
            state: State::Away,
            count: 0,
            since_you: 0,
            hits: 0,
            cheered: 99.0,
        }
    }

    fn lasts(throw: Throw) -> f32 {
        match throw {
            Throw::Thrown => TAKES,
            Throw::Hit => HIT,
            Throw::Bounced => BOUNCED,
        }
    }

    /// Whether the rider can hit it now.
    pub fn in_reach(&self) -> bool {
        matches!(self.state, State::Flies { to: YOU, since, throw, struck: false, .. }
            if Self::lasts(throw) - since < REACH)
    }

    /// Who has their hands out for it.
    pub fn wanted_by(&self) -> Option<usize> {
        match self.state {
            State::Flies { to, .. } => Some(to),
            State::Away => None,
        }
    }

    /// Moves it on by `dt`. `hit` is whether the rider struck out just now; `plays` whether somebody is
    /// in the game, by their number, with `many` of them at most; `far` how far they are from the rider.
    pub fn step(
        &mut self,
        dt: f32,
        hit: bool,
        many: usize,
        plays: impl Fn(usize) -> bool,
        far: impl Fn(usize) -> f32,
    ) {
        self.cheered += dt;
        // Somebody of those who play, but `not` that one: each time another.
        let somebody = |count: u32, not: usize| {
            let others = || (1..=many).filter(|k| *k != not && plays(*k));
            let left = others().count();
            (left > 0)
                .then(|| others().nth((hash1(count, 951) * left as f32) as usize % left))
                .flatten()
        };
        let State::Flies {
            from,
            to,
            since,
            throw,
            struck,
        } = self.state
        else {
            if let Some(first) = somebody(self.count, YOU)
                && let Some(next) = somebody(self.count + 1, first)
            {
                self.throw(first, next, Throw::Thrown);
            }
            return;
        };
        if hit && self.in_reach() {
            self.hits += 1;
        }
        let struck = struck || (hit && self.in_reach());
        let since = since + if struck { MEETS * dt } else { dt };
        self.state = State::Flies {
            from,
            to,
            since,
            throw,
            struck,
        };
        if to == YOU {
            if since < Self::lasts(throw) {
                return;
            }
            if struck {
                self.cheered = 0.0;
                match somebody(self.count + 7, from).or(somebody(self.count, YOU)) {
                    Some(next) => self.throw(YOU, next, Throw::Hit),
                    None => self.state = State::Away,
                }
                return;
            }
            // It hops off the rider to whoever is nearest.
            let next = (1..=many)
                .filter(|k| plays(*k))
                .min_by(|a, b| far(*a).total_cmp(&far(*b)));
            match next {
                Some(next) => self.throw(YOU, next, Throw::Bounced),
                None => self.state = State::Away,
            }
            return;
        }
        if since < Self::lasts(throw) {
            return;
        }
        if !plays(to) {
            // They went off with it.
            self.state = State::Away;
            return;
        }
        let next = if self.since_you + 1 >= TURN || hash1(self.count, 952) < 0.45 {
            Some(YOU)
        } else {
            somebody(self.count, to)
        };
        self.throw(to, next.unwrap_or(YOU), Throw::Thrown);
    }

    fn throw(&mut self, from: usize, to: usize, throw: Throw) {
        self.count += 1;
        self.since_you = if to == YOU { 0 } else { self.since_you + 1 };
        self.state = State::Flies {
            from,
            to,
            since: 0.0,
            throw,
            struck: false,
        };
    }

    /// Where it is, with everybody's hands at `hands`.
    pub fn at(&self, hands: impl Fn(usize) -> Vec3) -> Option<Vec3> {
        let State::Flies {
            from,
            to,
            since,
            throw,
            ..
        } = self.state
        else {
            return None;
        };
        let k = (since / Self::lasts(throw)).clamp(0.0, 1.0);
        let high = HIGH[throw as usize];
        // It hangs a little before it comes down, as a ball does that is mostly air.
        let eased = k + 0.10 * (k * std::f32::consts::TAU).sin() * smooth(0.0, 0.2, k);
        Some(hands(from).lerp(hands(to), eased) + Vec3::Y * (4.0 * high * k * (1.0 - k)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn play(seconds: f32, hits: bool) -> (Ball, u32) {
        let mut ball = Ball::new();
        let mut came = 0;
        let mut reached = false;
        for _ in 0..(seconds * 60.0) as u32 {
            let now = ball.in_reach();
            came += u32::from(now && !reached);
            reached = now;
            ball.step(1.0 / 60.0, hits && now, 6, |_| true, |k| k as f32);
        }
        (ball, came)
    }

    #[test]
    fn it_comes_again_whether_one_hits_it_or_not() {
        let (ball, came) = play(24.0, false);
        assert_eq!(ball.hits, 0);
        assert!(came >= 4, "{came}");
        let (ball, came) = play(24.0, true);
        assert_eq!(ball.hits, came);
        assert!(came >= 4, "{came}");
    }

    #[test]
    fn it_flies_without_a_jump_and_goes_when_nobody_is_left() {
        let hands = |k: usize| Vec3::new(k as f32 * 1.4 - 3.0, 1.0, k as f32);
        let mut ball = Ball::new();
        let mut last: Option<Vec3> = None;
        for tick in 0..2400 {
            ball.step(
                1.0 / 60.0,
                tick % 170 == 0,
                6,
                |_| tick < 1800,
                |k| k as f32,
            );
            let at = ball.at(hands);
            if let (Some(a), Some(b)) = (last, at) {
                assert!(a.distance(b) < 0.45, "{} m in a frame", a.distance(b));
            }
            last = at;
        }
        assert!(last.is_none());
    }
}
