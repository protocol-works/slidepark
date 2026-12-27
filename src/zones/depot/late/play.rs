//! What there is to play with while one waits for the late tram: a ball for the queue, a boombox
//! and a photo booth.

use relic::prelude::*;

use super::queue::{CAST, CONDUCTOR, FIRST};
use super::state::{
    BALL, BALLS, BOOMBOX, BOOTH, CAP, Call, Night, OLD_BALL, PHONES, SHADES, SKY, STRIP, ease,
};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;
use crate::zones::guests::Act;

/// Seconds the ball is in the air from one guest to the next, and how high it goes over a head.
const HOPS: f32 = 0.78;
const ARCS: f32 = 0.55;
/// Times they get the ball until they do not want to stop, and how often it changes hands then.
const RALLY: u8 = 3;
const LONG: u8 = 22;
/// How near to somebody a ball has to come, and how fast, for them to get a hand to it.
const CATCH: (f32, f32) = (0.95, 1.2);

/// How fast a ball leaves a hand that throws it, in metres a second, and how near to somebody that is a throw at them.
const THROWN: f32 = 2.0;
const NEAR: f32 = 9.0;

/// The ball between the guests.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ball {
    /// It is not in the air, or not from any of them. They have had it so many times.
    Idle(u8),
    /// On the way from one to another.
    Flies(Pass),
}

/// One pass of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pass {
    /// Which ball.
    item: usize,
    from: Vec3,
    to: usize,
    /// Whether it goes towards the back of the queue.
    back: bool,
    /// Seconds it has been in the air.
    t: f32,
    /// Hands it still goes through, and how many times they have had it.
    left: u8,
    times: u8,
}

impl Default for Ball {
    fn default() -> Self {
        Self::Idle(0)
    }
}

impl Ball {
    /// The one they have in the air, if they have one there.
    pub fn flies(&self) -> Option<usize> {
        match self {
            Self::Flies(pass) => Some(pass.item),
            Self::Idle(_) => None,
        }
    }

    /// How many times they have had it.
    fn times(&self) -> u8 {
        match *self {
            Self::Idle(times) | Self::Flies(Pass { times, .. }) => times,
        }
    }

    /// What `who` does if the ball is on its way to them.
    pub fn catches(&self, who: usize) -> Option<(Act, Option<Vec3>)> {
        match *self {
            Self::Flies(pass) if pass.to == who => {
                let at = pass.from + Vec3::Y * (ARCS * (pass.t / HOPS));
                Some((Act::Raise(at), Some(pass.from)))
            }
            Self::Flies(pass) if who.abs_diff(pass.to) == 1 => Some((Act::Hang, Some(pass.from))),
            _ => None,
        }
    }
}

/// The boombox.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Music {
    /// Seconds it goes on, and how long it has been playing.
    left: f32,
    played: f32,
    /// Seconds that somebody spins.
    spins: f32,
}

/// Beats in a second, seconds of the phrase that was recorded, and how many of them are
/// played for one press.
const BEATS: f32 = 1.9;
pub const PHRASE: f32 = 16.0 / BEATS;
const PHRASES: f32 = 3.0;
/// Seconds somebody stays on their head.
const SPINS: f32 = 9.0;

impl Music {
    /// Whether it plays.
    pub fn plays(&self) -> bool {
        self.left > 0.0
    }

    /// Whether somebody spins to it.
    pub fn spins(&self) -> bool {
        self.spins > 0.0
    }

    /// How far the music is, in beats.
    pub fn beat(&self) -> f32 {
        self.played * BEATS
    }

    /// Somebody pressed play: the second time while it plays, there is something to see.
    fn press(&mut self) {
        if self.plays() {
            self.spin();
        } else {
            self.left = PHRASES * PHRASE;
            self.played = 0.0;
        }
    }

    fn spin(&mut self) {
        self.spins = SPINS;
        self.left = self.left.max(SPINS + 1.0);
    }

    /// Moves on. With the second phrase somebody cannot keep still.
    fn step(&mut self, dt: f32) {
        // Those who have a tune of their own keep the same time.
        let was = (self.played / PHRASE).floor();
        self.played += dt;
        self.spins = (self.spins - dt).max(0.0);
        let on = self.plays();
        self.left = (self.left - dt).max(0.0);
        let now = (self.played / PHRASE).floor();
        if on && was == 0.0 && now > was {
            self.spin();
        }
    }
}

/// The photo booth.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Booth {
    /// It waits for somebody.
    #[default]
    Dark,
    /// It has been taking pictures for so many seconds.
    Poses(f32),
    /// The strip has been coming out for so many seconds.
    Drops(f32),
}

/// The strip of pictures that came out last.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Strip {
    /// What the goggles had in hand in them, as a column of the sheet they are painted on.
    pub shows: usize,
    pub paper: Paper,
    /// Where it is held up, for as long as it is in the hand.
    pub held: Option<Pose3>,
}

/// What has become of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Paper {
    /// Nobody has had it yet.
    #[default]
    New,
    /// For so many seconds it has been before the eyes of whoever took it, and it is there.
    Eyed(f32, Pose3),
    /// They have seen it.
    Kept,
    /// The conductor has had his punch at it for so many seconds.
    Under(f32),
    /// It has a hole in it, and is a ticket.
    Punched,
}

/// Seconds the strip stays before the eye, and how far off.
const EYED: (f32, f32) = (3.0, 0.40);
/// Where it is in the hand afterwards, upright and towards the eye: right of it, below it and before it.
const UPRIGHT: Vec3 = Vec3::new(0.21, -0.135, -0.50);
/// Seconds the conductor takes over a ticket, and how near he has to be.
const PUNCH: (f32, f32) = (1.8, 2.0);
/// Seconds he shows afterwards that it is not the ticket that is wanting.
const REFUSES: f32 = 3.2;

impl Strip {
    /// Whether there is a hole in it.
    fn punched(&self) -> bool {
        match self.paper {
            Paper::Under(t) => t > PUNCH.0 * 0.6,
            paper => paper == Paper::Punched,
        }
    }

    /// Where on the sheet its pictures are.
    pub fn part(&self) -> [f32; 2] {
        [
            self.shows as f32 / 8.0,
            if self.punched() { 0.5 } else { 0.0 },
        ]
    }
}

/// Seconds for four pictures, and until the strip has come out.
const POSES: f32 = 6.0;
const DROPS: f32 = 2.2;
/// What there are pictures of somebody with, column by column of the sheet; the two balls share the last.
const POSED: [usize; 6] = [PHONES, SHADES, CAP, SKY, BALL, OLD_BALL];

/// When the booth takes picture `k` of the four, in seconds.
fn click_at(k: usize) -> f32 {
    0.8 + 1.2 * k as f32
}

impl Booth {
    /// How bright the lamp behind the glass is, `0.0..=1.0`: it swells and sinks with every picture, slowly.
    pub fn glow(self) -> f32 {
        match self {
            Self::Poses(t) => {
                let swell = |k: usize| super::state::ease(1.0 - (t - click_at(k)).abs() / 0.6);
                // Between them it does not go quite out.
                let on = super::state::ease(t / 0.8)
                    * (1.0 - super::state::ease((t - click_at(3)) / 1.0));
                (0..4).map(swell).fold(0.30 * on, f32::max)
            }
            _ => 0.0,
        }
    }
}

impl Night {
    /// Whether the queue is at play with a ball, or was a moment ago.
    pub(super) fn plays_ball(&self) -> bool {
        self.ball.flies().is_some() || self.rest > 0.0
    }

    /// Whoever throws a ball at those who wait is told that it is only for fun, whether anybody gets a hand to it or not:
    /// it is not what is missing.
    pub(super) fn throws_ball(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let had = std::mem::replace(&mut self.had_ball, BALLS.iter().any(|ball| facts.holds(*ball)));
        let near = |who: usize| (self.queue.all[who].head() - facts.eye).with_y(0.0).length() < NEAR;
        let thrown = |ball: &usize| facts.items.get(*ball).is_some_and(|state| state.lies() && state.went.length() > THROWN);
        if had
            && !self.had_ball
            && facts.year == Year::Then
            && self.call == Call::Waits
            && BALLS.iter().any(thrown)
            && (0..CAST).any(near)
        {
            acts.toast = Some("Just for fun. Nobody here is missing a ball");
        }
    }

    /// One tick of all that, in 1988.
    pub(super) fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if facts.used == Some(BOOMBOX) {
            self.music.press();
            acts.cue("depot-press", super::booth::BOX, 0.8);
        }
        self.music.step(dt);
        self.booth(dt, facts, acts);
        self.bat(dt, facts, acts);
    }

    fn booth(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let slot = super::booth::SLOT;
        match &mut self.booth {
            Booth::Dark => {
                if facts.used == Some(BOOTH) {
                    self.booth = Booth::Poses(0.0);
                    acts.cue("depot-press", slot, 0.7);
                }
            }
            Booth::Poses(t) => {
                let was = *t;
                *t += dt;
                // Four clicks in there.
                let click = |t: f32| ((t - 0.8) / 1.2).floor().clamp(-1.0, 3.0);
                if click(*t) > click(was) {
                    acts.cue("depot-shutter", slot, 0.6);
                }
                if *t >= POSES {
                    // Whoever has the last one in hand has it as it was.
                    if !facts.holds(STRIP) {
                        let shows = |item: &usize| facts.holds(*item);
                        self.strip = Strip {
                            shows: POSED.iter().position(shows).map_or(0, |k| k.min(4) + 1),
                            paper: Paper::New,
                            held: None,
                        };
                    }
                    self.booth = Booth::Drops(0.0);
                }
            }
            Booth::Drops(t) => {
                *t += dt;
                let held = facts.holds(STRIP);
                let k = super::state::ease(*t / DROPS);
                if !held {
                    let out =
                        Pose3::new(slot - Vec3::Y * (0.26 * k - 0.06), super::booth::turned());
                    acts.drives.push((STRIP, Drive::To(out)));
                }
                if *t >= DROPS {
                    if !held {
                        acts.fall(STRIP, super::HANGS);
                        acts.drives.push((STRIP, Drive::Free(Vec3::ZERO)));
                    }
                    self.booth = Booth::Dark;
                }
            }
        }
    }

    /// The strip in the hand of whoever took it: first they look at it, and then it may be punched.
    pub(super) fn look_at_strip(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let held = (facts.items.get(STRIP)).filter(|_| facts.holds(STRIP));
        let staff = &self.queue.all[CONDUCTOR];
        let near = |feet: Vec3| feet.distance(staff.manner.feet()) < PUNCH.1;
        let reach =
            facts.year == Year::Then && self.call == Call::Waits && facts.feet.is_some_and(near);
        let look = facts.look.normalize_or(Vec3::NEG_Z);
        let turn = Quat::from_rotation_y((-look.x).atan2(-look.z))
            * Quat::from_rotation_x(look.y.clamp(-1.0, 1.0).asin());
        // Turned in a little, and never quite straight.
        let upright = Pose3::new(
            facts.eye + turn * UPRIGHT,
            turn * Quat::from_rotation_y(-0.30) * Quat::from_rotation_z(-0.07),
        );
        self.strip.paper = match (self.strip.paper, held) {
            (Paper::New, Some(_)) => Paper::Eyed(0.0, upright),
            (Paper::Eyed(t, _), Some(_)) if t < EYED.0 => {
                let k = ease(t / 0.45) * ease((EYED.0 - t) / 0.45);
                let at = facts.eye + look * EYED.1;
                let pose = Pose3::new(
                    upright.position.lerp(at, k),
                    upright.rotation.slerp(turn, k),
                );
                Paper::Eyed(t + dt, pose)
            }
            (Paper::Eyed(..), _) => Paper::Kept,
            (Paper::Kept, Some(_)) if reach => Paper::Under(0.0),
            (Paper::Under(t), Some(state)) if t < PUNCH.0 => {
                let at = PUNCH.0 * 0.6;
                if t <= at && t + dt > at {
                    acts.cue("depot-press", state.pose.position, 0.9);
                }
                Paper::Under(t + dt)
            }
            (Paper::Under(t), _) if t >= PUNCH.0 => {
                self.refuses = REFUSES;
                Paper::Punched
            }
            (Paper::Under(_), None) => Paper::Kept,
            (paper, _) => paper,
        };
        self.strip.held = held.map(|_| match self.strip.paper {
            Paper::Eyed(_, pose) => pose,
            _ => upright,
        });
    }

    /// The queue bats a ball from hand to hand, and in the end back to whoever threw it.
    fn bat(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.rest = (self.rest - dt).max(0.0);
        if self.queue.called() {
            if let Some(item) = self.ball.flies() {
                acts.drives.push((item, Drive::Free(Vec3::NEG_X)));
            }
            self.ball = Ball::Idle(self.ball.times());
            return;
        }
        let hands = |who: usize| self.queue.all[who].head() + Vec3::Y * 0.12;
        let pass = match self.ball {
            Ball::Idle(times) => {
                for (slot, item) in BALLS.into_iter().enumerate() {
                    let here = facts.tints.get(item).is_some_and(|t| t.year == Year::Then);
                    let Some(state) = facts.items.get(item).filter(|_| here) else {
                        continue;
                    };
                    let at = state.pose.position;
                    let far = at.distance(self.balls_were[slot]);
                    self.balls_were[slot] = at;
                    // What jumps from one place to another was not thrown.
                    let quick = far > CATCH.1 * dt && far < 0.6;
                    if state.lies() && quick && self.rest <= 0.0 && at.y > 0.7 {
                        self.struck_by(item, at, times + 1, acts);
                    }
                }
                return;
            }
            Ball::Flies(pass) => pass,
        };
        let t = pass.t + dt;
        let k = (t / HOPS).min(1.0);
        let there = hands(pass.to);
        let at = pass.from.lerp(there, k) + Vec3::Y * (4.0 * ARCS * k * (1.0 - k));
        let turn = Quat::from_rotation_x(self.time * 2.6);
        acts.drives
            .push((pass.item, Drive::To(Pose3::new(at, turn))));
        if k < 1.0 {
            self.ball = Ball::Flies(Pass { t, ..pass });
            return;
        }
        acts.cue("depot-ball", there, 0.7);
        if pass.left <= 1 {
            // Back to whoever began it, in a high arc, and out of their reach before anybody can think
            // of it again.
            let feet = facts.feet.unwrap_or(there + Vec3::NEG_X * 3.0);
            let speed = lob(there, feet + Vec3::Y * 1.25);
            acts.drives.push((pass.item, Drive::Free(speed)));
            let again = pass.times < RALLY;
            self.ball = Ball::Idle(if again { pass.times } else { 0 });
            self.rest = 1.2;
            return;
        }
        let end = if pass.back { CAST - 1 } else { FIRST };
        let back = pass.back != (pass.to == end);
        self.ball = Ball::Flies(Pass {
            item: pass.item,
            from: there,
            to: if back { pass.to + 1 } else { pass.to - 1 },
            back,
            t: 0.0,
            left: pass.left - 1,
            times: pass.times,
        });
    }

    /// Ball `item` flies past at `at`: whoever stands nearest gets a hand to it, if they can.
    fn struck_by(&mut self, item: usize, at: Vec3, times: u8, acts: &mut Acts) {
        let body = |who: usize| self.queue.all[who].head() - Vec3::Y * 0.35;
        let near = (FIRST..CAST)
            .min_by(|a, b| body(*a).distance(at).total_cmp(&body(*b).distance(at)))
            .filter(|who| body(*who).distance(at) < CATCH.0);
        let Some(who) = near else { return };
        let back = who < FIRST + (CAST - FIRST) / 2;
        // Down the line to the end of it, and once they have got into it, up and down and up again.
        let down = if back { CAST - 1 - who } else { who - FIRST };
        let left = if times >= RALLY { LONG } else { down as u8 };
        acts.cue("depot-ball", at, 0.8);
        self.ball = Ball::Flies(Pass {
            item,
            from: at,
            to: if back { who + 1 } else { who - 1 },
            back,
            t: 0.0,
            left,
            times,
        });
    }
}

/// The speed that takes a ball from `from` to `to` in a high arc.
pub(super) fn lob(from: Vec3, to: Vec3) -> Vec3 {
    let t = 0.55 + 0.11 * from.distance(to);
    (to - from) / t + Vec3::Y * (0.5 * 9.81 * t)
}
