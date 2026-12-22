//! What is thrown among the audience in 1936 goes from glove to glove over the hats: a reel towards
//! the back of the house, where the hoist is, and a ball to those who stand in front of the door.
//! People who pass their coats along like that know where things belong.

use relic::prelude::*;

use super::cast::{self, GUESTS};
use super::visits::{OVER as CROWD_OVER, TRAY};
use crate::zones::guests::Manner;

/// How far over the place of a head something is passed: as high as two gloves get, and just over the
/// hat.
const OVER: f32 = 0.27;
/// How far from their middle they still catch it, and how much higher and lower than they pass it: down
/// to their knees, since whoever throws from the stage throws low.
const CATCH: f32 = 0.85;
const HIGH: f32 = 0.58;
const LOW: f32 = 1.0;
/// How far back the next pair of gloves has to be at least.
const BACK: f32 = 0.55;
/// Seconds the first pair has it, how much less each one after that needs, and the least.
const TAKES: (f32, f32, f32) = (1.1, 0.9, 0.62);
/// The part of that in which it is in their gloves, and more seconds for every metre over the first
/// that it flies.
const HOLDS: f32 = 0.34;
const FAR: f32 = 0.13;
/// How near a guest has to be to something on the floor to pick it up: where nobody else gets to it,
/// and where it has landed at their feet.
const STOOPS: f32 = 2.4;
const AT_FEET: f32 = 1.35;
/// Seconds arms stay up after it has left.
const AFTER: f32 = 0.4;

/// Where something goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    /// To the hoist at the back.
    Hoist,
    /// To those who stand in front of the door.
    Door,
}

impl Goal {
    /// Where that is.
    fn at(self) -> Vec3 {
        match self {
            Self::Hoist => TRAY,
            Self::Door => CROWD_OVER[0],
        }
    }
}

/// Everybody who could lend a hand.
#[derive(Clone, Copy, Debug)]
pub struct Hands<'a> {
    /// Those who come every time, by index, and the reels that are back.
    pub guests: &'a [Manner],
    pub reels: u8,
    /// Those who only come on opening night, if it is that.
    pub house: &'a [Manner],
}

impl Hands<'_> {
    /// Everybody who is there and tall enough, those of opening night from [`GUESTS`] on.
    fn all(&self) -> impl Iterator<Item = (usize, &Manner)> {
        let regulars =
            (self.guests.iter().enumerate()).filter(|(index, _)| cast::since(*index) <= self.reels);
        let others = (self.house.iter().enumerate()).map(|(index, guest)| (index + GUESTS, guest));
        regulars
            .chain(others)
            .filter(|(_, guest)| guest.size() > 0.9)
    }

    fn who(&self, who: usize) -> Option<&Manner> {
        if who < GUESTS {
            self.guests.get(who)
        } else {
            self.house.get(who - GUESTS)
        }
    }

    /// Where guest `who` has something they pass along.
    pub fn over(&self, who: usize) -> Option<Vec3> {
        self.who(who).map(passes)
    }

    /// The glove guest `who` holds something out with.
    pub fn palms(&self, who: usize) -> Option<Vec3> {
        let both = |guest: &Manner| guest.posture().palm.midpoint(guest.left().palm);
        self.who(who).map(both)
    }

    /// Whoever catches something at `at`.
    pub fn under(&self, at: Vec3) -> Option<usize> {
        let near = |guest: &Manner| {
            let there = passes(guest);
            let apart = (there - at).with_y(0.0).length();
            (apart < CATCH && at.y < there.y + HIGH && at.y > there.y - LOW).then_some(apart)
        };
        (self.all())
            .filter_map(|(who, guest)| Some((who, near(guest)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(who, _)| who)
    }

    /// Whoever picks up what lies on the floor at `at`: with `lost`, where nobody else gets to it.
    pub fn beside(&self, at: Vec3, lost: bool) -> Option<usize> {
        let near = if lost { STOOPS } else { AT_FEET };
        let far = |guest: &Manner| (passes(guest) - at).with_y(0.0).length();
        (self.all())
            .map(|(who, guest)| (who, far(guest)))
            .filter(|(_, far)| *far < near)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(who, _)| who)
    }

    /// Who gets it next from somebody at `from`.
    fn next(&self, from: Vec3, goal: Goal) -> Option<usize> {
        match goal {
            Goal::Hoist => self.further_back(from),
            Goal::Door => self.nearer_to(from, goal.at()),
        }
    }

    /// Somebody in a seat who is nearer to `to` than `from` is, and not far from the straight way.
    fn nearer_to(&self, from: Vec3, to: Vec3) -> Option<usize> {
        let left = (to - from).with_y(0.0);
        let score = |guest: &Manner| {
            let there = passes(guest);
            let step = (there - from).with_y(0.0);
            let on = step.dot(left.normalize_or_zero());
            let off = (step.length_squared() - on * on).max(0.0).sqrt();
            (on > BACK && on < left.length() - BACK).then_some(on + 1.5 * off)
        };
        (self.all())
            .filter(|(who, _)| !cast::on_their_feet(*who))
            .filter_map(|(who, guest)| Some((who, score(guest)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(who, _)| who)
    }

    /// Somebody a row further back, and a little nearer to the hoist.
    fn further_back(&self, from: Vec3) -> Option<usize> {
        let score = |guest: &Manner| {
            let there = passes(guest);
            let back = there.z - from.z;
            if back < BACK {
                return None;
            }
            let part = (back / (TRAY.z - from.z).max(0.1)).min(1.0);
            let wanted = from.x + (TRAY.x - from.x) * part;
            Some(back + 1.5 * (there.x - wanted).abs())
        };
        (self.all())
            .filter_map(|(who, guest)| Some((who, score(guest)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(who, _)| who)
    }
}

/// Where `guest` has something they pass along.
fn passes(guest: &Manner) -> Vec3 {
    guest.head() + Vec3::Y * OVER
}

/// Something on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Relay {
    goal: Goal,
    from: Vec3,
    to: Vec3,
    /// Who has it at the end of this toss; nobody if that is where it goes.
    pub who: Option<usize>,
    /// Who has just had it, and how many had it before.
    last: Option<usize>,
    nth: u8,
    /// Seconds since the last one got it.
    t: f32,
}

/// What has come of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Got {
    /// It is in the air.
    Along(Relay),
    /// Somebody else has it now.
    Caught(Relay),
    /// It is where it goes: on the hoist, or over those by the door.
    Up,
    /// The last one keeps it for the player.
    Kept(usize),
}

impl Relay {
    /// It is caught at `at` by `who`, who knows its `goal`.
    pub fn caught(at: Vec3, who: usize, hands: &Hands<'_>, goal: Goal) -> Self {
        Self {
            goal,
            from: at,
            to: hands.over(who).unwrap_or(at),
            who: Some(who),
            last: None,
            nth: 0,
            t: 0.0,
        }
    }

    /// Seconds they have it, and those it is in the air after that.
    fn takes(&self) -> (f32, f32) {
        let far = self.from.distance(self.to);
        if self.last.is_none() {
            // It only settles in the first pair of gloves.
            return (0.0, 0.2 + 0.2 * far);
        }
        let (first, less, least) = TAKES;
        let whole = (first * less.powi(i32::from(self.nth))).max(least);
        let holds = whole * HOLDS;
        (holds, whole - holds + FAR * (far - 1.0).max(0.0))
    }

    /// How far through the air it is, `0.0..=1.0`.
    fn way(&self) -> f32 {
        let (holds, flies) = self.takes();
        ((self.t - holds) / flies).clamp(0.0, 1.0)
    }

    /// Where it is.
    pub fn at(&self) -> Vec3 {
        let k = self.way();
        let far = self.from.distance(self.to);
        let high = if self.last.is_some() {
            0.05 + 0.12 * far
        } else {
            0.0
        };
        // It leaves quickly, and hangs for a moment before it is caught.
        let ease = k + 0.08 * (k * std::f32::consts::TAU).sin();
        // Two arms give a little when they get it, and before they let go.
        let (holds, _) = self.takes();
        let sink = 0.05 * (std::f32::consts::PI * (self.t / holds.max(1e-3)).min(1.0)).sin();
        let up = high * 4.0 * k * (1.0 - k) - sink;
        self.from.lerp(self.to, ease.clamp(0.0, 1.0)) + Vec3::Y * up
    }

    /// How it is turned: tipped towards the front over the hats, so that it can be seen from there,
    /// and flat when it comes to the hoist.
    pub fn turn(&self) -> Quat {
        let up = if self.who.is_none() {
            1.0 - self.way()
        } else {
            1.0
        };
        let at = self.at();
        Quat::from_rotation_x(0.62 * up) * Quat::from_rotation_y((at.z - at.x) * 0.5 * up)
    }

    /// Where guest `index` lifts their gloves for it: whoever gets it next is ready before it comes,
    /// and whoever had it looks after it for a moment.
    pub fn reaches(&self, index: usize, guest: &Manner) -> Option<Vec3> {
        let theirs = passes(guest);
        let follows = |at: Vec3| {
            if at.distance(theirs) < 0.3 {
                at
            } else {
                theirs
            }
        };
        let gone = self.t - self.takes().0;
        if self.who == Some(index) || (self.last == Some(index) && gone < AFTER) {
            Some(follows(self.at()))
        } else {
            None
        }
    }

    /// Moves on by `dt`. At the last pair of gloves it is `kept` there, or thrown on to the hoist.
    pub fn step(self, dt: f32, hands: &Hands<'_>, kept: bool) -> Got {
        let t = self.t + dt;
        let (holds, flies) = self.takes();
        if t < holds + flies {
            return Got::Along(Self { t, ..self });
        }
        let Some(who) = self.who else {
            return Got::Up;
        };
        let on = |to: Vec3, next: Option<usize>| {
            Got::Caught(Self {
                goal: self.goal,
                from: self.to,
                to,
                who: next,
                last: Some(who),
                nth: self.nth.saturating_add(u8::from(self.last.is_some())),
                t: 0.0,
            })
        };
        let there = self.goal.at();
        match hands.next(self.to, self.goal) {
            Some(next) => on(hands.over(next).unwrap_or(there), Some(next)),
            None if kept => Got::Kept(who),
            None => on(there, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::premiere::Gala;
    use super::*;
    use crate::zones::guests::Act;

    /// How it goes from `at`: how many have it, how long it takes, and who keeps it.
    fn pass(at: Vec3, hands: &Hands<'_>, kept: bool) -> (usize, f32, Option<usize>) {
        let who = hands.under(at).expect("somebody catches it");
        let mut relay = Relay::caught(at, who, hands, Goal::Hoist);
        let (mut count, mut last) = (1, at);
        for tick in 1..3000 {
            match relay.step(1.0 / 60.0, hands, kept) {
                Got::Along(on) => relay = on,
                Got::Caught(on) => {
                    relay = on;
                    count += 1;
                }
                Got::Up => return (count, tick as f32 / 60.0, None),
                Got::Kept(who) => return (count, tick as f32 / 60.0, Some(who)),
            }
            assert!(relay.at().distance(last) < 0.45, "{last} to {}", relay.at());
            last = relay.at();
        }
        panic!("it never gets there");
    }

    #[test]
    fn a_reel_thrown_from_the_stage_gets_to_the_hoist() {
        let guests = cast::everybody();
        for reels in 1..3 {
            let hands = Hands {
                guests: &guests,
                reels,
                house: &[],
            };
            for who in (0..GUESTS).filter(|who| cast::since(*who) <= reels) {
                if guests[who].size() < 0.9 {
                    continue;
                }
                let at = hands.over(who).unwrap_or_default() - Vec3::Y * 0.3;
                let (_, seconds, keeps) = pass(at, &hands, false);
                assert!(seconds < 13.0 && keeps.is_none(), "{seconds} s from {who}");
            }
        }
    }

    #[test]
    fn a_ball_thrown_at_anybody_gets_to_those_by_the_door() {
        let guests = cast::everybody();
        let hands = Hands {
            guests: &guests,
            reels: 2,
            house: &[],
        };
        for who in (0..GUESTS).filter(|who| guests[*who].size() > 0.9) {
            let at = hands.over(who).unwrap_or_default();
            let mut relay = Relay::caught(at, who, &hands, Goal::Door);
            let mut last = at;
            let there = (1..1500).find_map(|tick| {
                match relay.step(1.0 / 60.0, &hands, false) {
                    Got::Along(on) | Got::Caught(on) => relay = on,
                    Got::Up => return Some(tick as f32 / 60.0),
                    Got::Kept(who) => panic!("{who} keeps it"),
                }
                assert!(relay.at().distance(last) < 0.45, "{last} to {}", relay.at());
                last = relay.at();
                None
            });
            assert!(there.is_some_and(|t| t < 13.0), "{there:?} s from {who}");
            assert!(last.distance(CROWD_OVER[0]) < 0.4, "{last}");
        }
    }

    #[test]
    fn a_full_house_hands_it_back_row_by_row_to_somebody_by_the_hoist() {
        let mut guests = cast::everybody();
        for (index, guest) in guests.iter_mut().enumerate() {
            if cast::on_their_feet(index) {
                let (at, yaw) = cast::stands(index, 3, 0.0);
                guest.stand_at(at, yaw);
            }
        }
        let gala = Gala::default();
        let hands = Hands {
            guests: &guests,
            reels: 3,
            house: &gala.house,
        };
        for x in [-4.0, -1.4, 1.4, 4.6] {
            let (count, seconds, keeps) = pass(Vec3::new(x, 1.7, -3.4), &hands, true);
            assert!((9..18).contains(&count), "{count} of them have it");
            assert!((6.0..13.0).contains(&seconds), "{seconds}");
            let there = keeps.and_then(|who| hands.over(who)).unwrap_or_default();
            assert!((there - TRAY).with_y(0.0).length() < 2.6, "{there}");
        }
    }

    #[test]
    fn it_is_in_somebodys_gloves_whenever_it_is_not_in_the_air() {
        let mut guests = cast::everybody();
        let at = passes(&guests[1]) - Vec3::Y * 0.2;
        let mut relay = {
            let hands = Hands {
                guests: &guests,
                reels: 2,
                house: &[],
            };
            Relay::caught(at, 1, &hands, Goal::Hoist)
        };
        let (mut held, mut apart) = (0, Vec::new());
        for _ in 0..2000 {
            for (index, guest) in guests.iter_mut().enumerate() {
                let reaches = relay.reaches(index, guest);
                guest.act(reaches.map_or(Act::Rest, Act::Raise));
                guest.step(1.0 / 60.0);
            }
            let hands = Hands {
                guests: &guests,
                reels: 2,
                house: &[],
            };
            let was = relay;
            relay = match relay.step(1.0 / 60.0, &hands, false) {
                Got::Along(on) => on,
                Got::Caught(on) => {
                    // Now two gloves are on it.
                    if let Some(who) = was.who {
                        held += 1;
                        for palm in [guests[who].posture().palm, guests[who].left().palm] {
                            apart.push(palm.distance(was.at()));
                        }
                    }
                    if let (Some(who), Some(next)) = (was.who, on.who) {
                        let step = guests[who].feet().distance(guests[next].feet());
                        assert!(step < 2.9, "{step} m from {who} to {next}");
                    }
                    on
                }
                Got::Up | Got::Kept(_) => break,
            };
        }
        assert!(held > 6, "{held} of them have it");
        let most = apart.iter().copied().fold(0.0, f32::max);
        assert!(most < 0.3, "a glove is {most} m from its middle");
    }
}
