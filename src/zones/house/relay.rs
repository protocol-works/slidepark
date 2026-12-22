//! What is thrown among the audience in 1936 goes from glove to glove over the hats, towards the
//! back of the house, where the hoist is: people who pass their coats along like that know where a
//! reel belongs.

use relic::prelude::*;

use super::cast::{self, GUESTS};
use super::visits::TRAY;
use crate::zones::guests::Manner;

/// How far over the place of a head something is passed.
const OVER: f32 = 0.5;
/// How far from their middle they still catch it, and how much lower than they pass it.
const CATCH: f32 = 0.62;
const LOW: f32 = 0.75;
/// How far back the next pair of gloves has to be at least.
const BACK: f32 = 0.55;
/// Seconds one pair takes to give it to the next, and more for every metre in between.
const TAKES: (f32, f32) = (0.3, 0.085);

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
    pub fn palm(&self, who: usize) -> Option<Vec3> {
        self.who(who).map(|guest| guest.posture().palm)
    }

    /// Whoever catches something at `at`.
    pub fn under(&self, at: Vec3) -> Option<usize> {
        let near = |guest: &Manner| {
            let there = passes(guest);
            let apart = (there - at).with_y(0.0).length();
            (apart < CATCH && at.y < there.y + 0.35 && at.y > there.y - LOW).then_some(apart)
        };
        (self.all())
            .filter_map(|(who, guest)| Some((who, near(guest)?)))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(who, _)| who)
    }

    /// Who gets it next from somebody at `from`: a row further back, and a little nearer to the
    /// hoist.
    fn next(&self, from: Vec3) -> Option<usize> {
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
    from: Vec3,
    to: Vec3,
    /// Who has it at the end of this toss; nobody if that is the hoist.
    pub who: Option<usize>,
    /// Seconds since it left.
    t: f32,
}

/// What has come of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Got {
    /// It is in the air.
    Along(Relay),
    /// Somebody else has it now.
    Caught(Relay),
    /// It lies on the hoist.
    Up,
    /// The last one keeps it for the player.
    Kept(usize),
}

impl Relay {
    /// It is caught at `at` by `who`.
    pub fn caught(at: Vec3, who: usize, hands: &Hands<'_>) -> Self {
        Self {
            from: at,
            to: hands.over(who).unwrap_or(at),
            who: Some(who),
            t: 0.0,
        }
    }

    fn takes(&self) -> f32 {
        TAKES.0 + TAKES.1 * self.from.distance(self.to)
    }

    /// Where it is.
    pub fn at(&self) -> Vec3 {
        let k = (self.t / self.takes()).clamp(0.0, 1.0);
        let high = 0.10 + 0.13 * self.from.distance(self.to);
        // It leaves quickly, and hangs for a moment before it is caught.
        let ease = k + 0.12 * (k * std::f32::consts::TAU).sin();
        self.from.lerp(self.to, ease.clamp(0.0, 1.0)) + Vec3::Y * (high * 4.0 * k * (1.0 - k))
    }

    /// How it is turned: its broad side to the front, and flat when it comes to the hoist.
    pub fn turn(&self) -> Quat {
        let k = (self.t / self.takes()).clamp(0.0, 1.0);
        let up = if self.who.is_none() { 1.0 - k } else { 1.0 };
        let at = self.at();
        Quat::from_rotation_y((at.z - at.x) * 0.25 * up) * Quat::from_rotation_x(1.3 * up)
    }

    /// Moves on by `dt`. At the last pair of gloves it is `kept` there, or thrown on to the hoist.
    pub fn step(self, dt: f32, hands: &Hands<'_>, kept: bool) -> Got {
        let t = self.t + dt;
        if t < self.takes() {
            return Got::Along(Self { t, ..self });
        }
        let Some(who) = self.who else {
            return Got::Up;
        };
        let on = |to: Vec3, who: Option<usize>| {
            Got::Caught(Self {
                from: self.to,
                to,
                who,
                t: 0.0,
            })
        };
        match hands.next(self.to) {
            Some(next) => on(hands.over(next).unwrap_or(TRAY), Some(next)),
            None if kept => Got::Kept(who),
            None => on(TRAY, None),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::premiere::Gala;
    use super::*;

    /// How it goes from `at`: how many have it, how long it takes, and who keeps it.
    fn pass(at: Vec3, hands: &Hands<'_>, kept: bool) -> (usize, f32, Option<usize>) {
        let who = hands.under(at).expect("somebody catches it");
        let mut relay = Relay::caught(at, who, hands);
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
                assert!(seconds < 9.0 && keeps.is_none(), "{seconds} s from {who}");
            }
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
            assert!(seconds < 9.0, "{seconds}");
            let there = keeps.and_then(|who| hands.over(who)).unwrap_or_default();
            assert!((there - TRAY).with_y(0.0).length() < 2.6, "{there}");
        }
    }
}
