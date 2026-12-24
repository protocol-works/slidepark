//! What the bathhouse does: balls, ball of water, wheel, shutter, bowl, bridge and lamps.
//!
//! A [`Bath`] is stepped a beat at a time from nothing but what everybody does in that beat
//! ([`Moment`]), the player included, who is written down first and read like the others. So it comes to
//! the same thing every time it is run through with the same attempts, whatever the screen's rate, and an
//! attempt that is done again on top of others finds what they have left lying about.

use relic::prelude::*;

use super::plan::{
    self, BALL, BASKET, BOWL, BOWL_WIDE, Block, CAGE, DOOR, HALF, JET, Side, on_plate,
};
use crate::echo::{Deed, Moment, RATE};

/// How many balls there are, and how large they are.
pub const BALLS: usize = 9;
pub const ROUND: f32 = 0.2;
/// How far the wheel can be wound, in turns, and the seconds that each of them keeps the shutter up for.
pub const WOUND: f32 = 4.0;
pub const RUNS: f32 = 10.0;
/// In so many of its last seconds the shutter comes down, slowly; the same part of a turn takes it up.
pub const COMES: f32 = 5.0;
/// How far it stays up over whatever stands in its way.
const HELD: f32 = 0.86;
/// Seconds the bowl takes to sink, and the bridge to come down.
const SINKS: f32 = 0.9;
const FALLS: f32 = 1.6;
/// Seconds all three lamps have to burn together.
pub const TOGETHER: f32 = 0.8;

/// The ball that shows what the water is for: the one on top of the basket hops into the pink one's jet, goes up with
/// it, floats about, and drops back into the basket, until somebody has thrown one themselves. Which one, and when it
/// does what, in seconds after everybody's time begins.
pub const SHOWS: usize = 7;
const HOPS: f32 = 1.4;
const RIDES: f32 = 2.2;
const BOBS: f32 = 3.5;
const DROPS: f32 = 9.0;
const HOME: f32 = 10.05;
const AGAIN: f32 = 12.5;

/// The ball that lies on the pink floor from the start, by the wall that is the floor of the green one: a step from
/// their cabin, for whom it hangs on the wall.
pub const LIES: usize = 8;
const LIES_AT: [f32; 3] = [-7.72, ROUND, 6.7];

/// The time of one beat.
const DT: f32 = 1.0 / RATE;
const GRAVITY: f32 = 9.81;
/// How much of its speed a ball keeps off the tiles.
const BOUNCE: f32 = 0.55;
/// What rolling costs it, per second.
const ROLLS: f32 = 0.9;
/// How fast the ball of water takes the speed out of what is in it, and how gently it brings it to its
/// place.
const DRAG: f32 = 3.0;
const DRIFT: f32 = 2.2;
/// How fast a jet carries a ball up.
const JETS: f32 = 6.0;
/// How far from where it was once taken a ball is still found, and any other.
const REACH: f32 = 1.7;
const ANOTHER: f32 = 1.0;

/// What has a ball.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Has {
    /// Nobody: it lies, rolls or flies, and falls to the floor of [`Ball::way`].
    Air,
    /// The ball of water.
    Water,
    /// The hand of one of the three.
    Hand(Side),
    /// The bowl.
    Bowl,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ball {
    pub at: Vec3,
    /// Where it was a beat ago.
    pub was: Vec3,
    pub speed: Vec3,
    pub turn: Quat,
    pub has: Has,
    /// Whose floor it falls to.
    pub way: Side,
    /// Whose air it is in: it bends as it comes into another's.
    air: Side,
}

/// What there was to hear in a beat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Heard {
    Splash,
    Bounce,
    Clank,
    Landed,
    Lamp(Side),
}

/// Everything in the room that moves by itself.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bath {
    pub balls: [Ball; BALLS],
    /// How far the wheel is wound, in turns, and how far it has gone round altogether.
    pub wound: f32,
    pub round: f32,
    /// How far the shutter is up, `0.0..=1.0`.
    pub up: f32,
    /// How far the bowl has sunk and how far the bridge is down.
    pub sunk: f32,
    pub down: f32,
    /// Whose lamps burn: whoever stands on their plate.
    pub lamps: [bool; 3],
    /// Whether the ball that shows what the water is for still does so.
    pub shows: bool,
    /// Seconds all of them have.
    pub together: f32,
    /// What there was to hear in the last beat.
    pub heard: Option<(Heard, Vec3)>,
}

/// Where ball `index` lies at the start: four in the basket, three on them, one on top, and one that is by itself.
fn starts(index: usize) -> Vec3 {
    if index == LIES {
        let [x, y, z] = LIES_AT;
        return Side::Pink.lies(x, y, z);
    }
    let [x, y, z] = BASKET;
    let (k, of, out, high) = match index {
        0..4 => (index, 4.0, 0.29, 0.30),
        4..7 => (index - 4, 3.0, 0.235, 0.58),
        _ => (0, 1.0, 0.0, 0.88),
    };
    let turn = k as f32 * std::f32::consts::TAU / of + high;
    Side::Pink.lies(x + turn.cos() * out, y + high, z + turn.sin() * out)
}

/// Where ball `index` floats in the ball of water at `time`: over the green one's jet, so that whoever comes up there
/// comes up among them.
fn floats(index: usize, time: f32) -> Vec3 {
    let turn = index as f32 * 2.4 + time * 0.05;
    let high = (index as f32 + 0.5) / BALLS as f32 * 2.0 - 1.0;
    let round = (1.0 - high * high).sqrt();
    Vec3::NEG_X * 1.5 + Vec3::new(high * 0.5, turn.cos() * round, turn.sin() * round) * 1.15
}

/// Where the ball is that shows what the water is for, `time` seconds after everybody's time began, and whether it is
/// in the water.
fn shows(time: f32) -> (Vec3, bool) {
    let t = time % AGAIN;
    let nest = starts(SHOWS);
    let mouth = Side::Pink.lies(0.0, 0.7, 0.0);
    let into = Vec3::NEG_Y * (BALL - 0.5);
    let over = |from: Vec3, to: Vec3, k: f32, high: f32| {
        from.lerp(to, k) + Vec3::Y * (high * 4.0 * k * (1.0 - k))
    };
    // Where it is let go of again: over the basket, at the skin of the water.
    let leaves = Vec3::new(nest.x, 0.0, nest.z).normalize_or(Vec3::Z) * 1.6 + Vec3::NEG_Y * 2.75;
    let k = |from: f32, to: f32| ((t - from) / (to - from)).clamp(0.0, 1.0);
    let at = match t {
        t if t < HOPS => nest,
        t if t < RIDES => over(nest, mouth, k(HOPS, RIDES), 0.55),
        t if t < BOBS => mouth.lerp(into, k(RIDES, BOBS)),
        t if t < DROPS => {
            // Up through the water, a round, and down again on the side of the basket.
            let k = k(BOBS, DROPS);
            let ease = k * k * (3.0 - 2.0 * k);
            let round = Vec3::new(
                (k * 5.0).sin() * 1.3,
                (k * std::f32::consts::PI).sin() * 3.0,
                (k * 4.0).sin() * 0.9,
            );
            into.lerp(leaves, ease) + round * (k * std::f32::consts::PI).sin()
        }
        t if t < HOME => leaves.lerp(nest, k(DROPS, HOME).powi(2)),
        _ => nest,
    };
    (at, (BOBS..DROPS).contains(&t))
}

impl Default for Bath {
    fn default() -> Self {
        Self {
            balls: std::array::from_fn(|index| {
                let at = starts(index);
                Ball {
                    at,
                    was: at,
                    speed: Vec3::ZERO,
                    turn: Quat::from_rotation_x(index as f32 * 1.3),
                    has: Has::Air,
                    way: Side::Pink,
                    air: Side::Pink,
                }
            }),
            wound: 0.0,
            round: 0.0,
            up: 0.0,
            sunk: 0.0,
            down: 0.0,
            lamps: [false; 3],
            shows: true,
            together: 0.0,
            heard: None,
        }
    }
}

impl Bath {
    /// Moves on by the beat `at`, in which everybody does what `all` says, by [`Side`]. `solids` is what
    /// stands in the way of balls.
    pub fn beat(&mut self, at: u32, all: &[Option<Moment>; 3], solids: &[Block]) {
        self.heard = None;
        for (side, moment) in Side::ALL.into_iter().zip(all) {
            if let Some(moment) = moment {
                self.does(side, moment);
            }
        }
        // The wheel has a pawl: while somebody turns it, it does not run down.
        let turned: f32 = all.iter().flatten().map(|m| m.turns).sum();
        if turned > 0.0 {
            self.wound = (self.wound + turned).min(WOUND);
            self.round += turned;
        } else {
            let runs = (DT / RUNS).min(self.wound);
            self.wound -= runs;
            self.round -= runs;
        }
        let someone = |at: fn(Vec3) -> bool| all.iter().flatten().any(|moment| at(moment.feet));
        let to = (self.wound * RUNS / COMES).min(1.0);
        // It comes to rest on whoever stands in it, or on a ball, and whoever wants out lifts it by themselves.
        let ball = self
            .balls
            .iter()
            .any(|b| b.has == Has::Air && in_door(b.at));
        let to = if ball || someone(in_door) {
            to.max(self.up.min(HELD))
        } else {
            to
        };
        let to = if someone(wants_out) { 1.0 } else { to };
        // It goes up at a run, and nothing makes it drop.
        let fast = if to > self.up { 1.4 } else { 0.45 };
        self.up = near(self.up, to, fast * DT);

        self.sunk = near(self.sunk, f32::from(u8::from(self.loaded())), DT / SINKS);
        let to = if self.sunk >= 1.0 { 1.0 } else { 0.0 };
        let was = self.down;
        self.down = near(self.down, to, DT / FALLS);
        if was < 1.0 && self.down >= 1.0 {
            self.heard = Some((Heard::Landed, plan::bridge().centre()));
        }

        let time = at as f32 * DT;
        self.play(time);
        let shut = (self.up < 0.7).then(plan::shutter);
        for index in 0..BALLS {
            if let Some(what) = self.fly(index, time, solids, shut) {
                self.heard = Some((what, self.balls[index].at));
            }
        }

        for (side, moment) in Side::ALL.into_iter().zip(all) {
            let stands = moment.is_some_and(|m| on_plate(side, m.feet));
            if stands && !self.lamps[side as usize] {
                self.heard = Some((Heard::Lamp(side), plan::plate(side)));
            }
            self.lamps[side as usize] = stands;
        }
        self.together = if self.lamps == [true; 3] {
            self.together + DT
        } else {
            0.0
        };
    }

    /// Whether there is a ball in the bowl.
    pub fn loaded(&self) -> bool {
        self.balls.iter().any(|ball| ball.has == Has::Bowl)
    }

    /// Seconds the shutter still stays up if nobody touches the wheel again, if it is up.
    pub fn stays_up(&self) -> Option<f32> {
        let left = self.wound * RUNS;
        (self.up >= 0.8 || left > COMES).then_some((left - 0.8 * COMES).max(0.0))
    }

    /// Whole seconds until the shutter is down, if `beat` is the one in which another of them has gone.
    pub fn ticks(&self, beat: u32) -> Option<u32> {
        let left = self.wound * RUNS;
        (self.up > 0.0 && left > 0.0 && beat.is_multiple_of(RATE as u32)).then_some(left as u32)
    }

    /// What each of the three sees to for the others, and whether it is so: the shutter is up, the bridge is down, the
    /// blue one is on their plate.
    pub fn serves(&self) -> [bool; 3] {
        [self.up >= 0.8, self.down >= 1.0, self.lamps[2]]
    }

    /// Whether nobody has touched ball `index` yet.
    pub fn untouched(&self, index: usize) -> bool {
        self.balls
            .get(index)
            .is_some_and(|b| b.has == Has::Air && at_rest(b, index))
    }

    /// Seconds until the bridge is down, if there is a ball in the bowl.
    pub fn comes_down(&self) -> Option<f32> {
        (self.sunk > 0.0).then_some((1.0 - self.sunk) * SINKS + (1.0 - self.down) * FALLS)
    }

    /// Lets the ball go round that shows what the water is for, `time` seconds after everybody's time began.
    fn play(&mut self, time: f32) {
        let ball = &mut self.balls[SHOWS];
        if !self.shows || matches!(ball.has, Has::Hand(_)) {
            // Whoever takes it has understood.
            self.shows = false;
            return;
        }
        let (at, wet) = shows(time);
        if wet && ball.has == Has::Air {
            self.heard = Some((Heard::Splash, at));
        }
        ball.has = if wet { Has::Water } else { Has::Air };
        (ball.was, ball.at) = (ball.at, at);
        ball.speed = (ball.at - ball.was) / DT;
        (ball.way, ball.air) = (Side::Pink, Side::Pink);
        let axis = Vec3::new(0.6, 0.2, 0.75).normalize();
        ball.turn = (Quat::from_axis_angle(axis, ball.speed.length().min(3.0) * 0.8 * DT)
            * ball.turn)
            .normalize();
    }

    /// The ball in the hand of `side`.
    pub fn holds(&self, side: Side) -> Option<usize> {
        self.balls.iter().position(|b| b.has == Has::Hand(side))
    }

    /// Which ball a hand at `hand` finds that once took ball `index` there.
    fn finds(&self, index: usize, hand: Vec3) -> Option<usize> {
        let free = |ball: &Ball| !matches!(ball.has, Has::Hand(_));
        let far = |ball: &Ball| ball.at.distance(hand);
        if (self.balls.get(index)).is_some_and(|ball| free(ball) && far(ball) < REACH) {
            return Some(index);
        }
        // Whoever reaches into the water gets one if there is one.
        let wet = hand.length() < BALL + 0.6;
        (self.balls.iter().enumerate())
            .filter(|(_, b)| free(b) && (far(b) < ANOTHER || (wet && b.has == Has::Water)))
            .min_by(|(_, a), (_, b)| far(a).total_cmp(&far(b)))
            .map(|(index, _)| index)
    }

    fn does(&mut self, side: Side, moment: &Moment) {
        match moment.deed {
            Some(Deed::Took(index)) if self.holds(side).is_none() => {
                if let Some(index) = self.finds(usize::from(index), moment.hand) {
                    self.balls[index].has = Has::Hand(side);
                }
            }
            Some(Deed::Let(speed)) => {
                if let Some(index) = self.holds(side) {
                    let ball = &mut self.balls[index];
                    (ball.at, ball.was, ball.speed) = (moment.hand, moment.hand, speed);
                    (ball.has, ball.way) = (Has::Air, side);
                    ball.air = Side::nearest(moment.hand);
                    // Somebody has thrown one: nobody has to be shown any more.
                    self.shows = false;
                }
            }
            _ => {}
        }
        if let Some(index) = self.holds(side) {
            let ball = &mut self.balls[index];
            (ball.was, ball.at, ball.speed) = (ball.at, moment.hand, Vec3::ZERO);
        }
    }

    /// Moves ball `index` on by a beat, unless a hand has it.
    fn fly(
        &mut self,
        index: usize,
        time: f32,
        solids: &[Block],
        shut: Option<Block>,
    ) -> Option<Heard> {
        if self.shows && index == SHOWS {
            return None;
        }
        let ball = &mut self.balls[index];
        ball.was = ball.at;
        match ball.has {
            Has::Hand(_) => return None,
            Has::Bowl => {
                let [x, y, z] = BOWL;
                let rest = Side::Green.lies(x, y - 0.2 - 0.45 * self.sunk, z);
                ball.at = ball.at.lerp(rest, 0.2);
                return None;
            }
            Has::Water => {
                let to = floats(index, time) - ball.at;
                ball.speed += (to * DRIFT - ball.speed) * (DRAG * DT);
                ball.at += ball.speed * DT;
                ball.turn = Quat::from_rotation_y(0.4 * DT) * ball.turn;
                return None;
            }
            Has::Air => {}
        }
        // Two of the jets carry up what comes into them.
        for side in [Side::Pink, Side::Green] {
            let own = side.way(ball.at) + Vec3::Y * HALF.y;
            if Vec2::new(own.x, own.z).length() < JET && own.y < HALF.y {
                let up = -side.down();
                let middle = ball.at - side.back(Vec3::new(own.x, 0.0, own.z));
                let wish = up * JETS + (middle - ball.at) * 3.0;
                ball.speed += (wish - ball.speed) * (6.0 * DT);
                ball.way = side;
            }
        }
        // As it comes into another's air it falls their way.
        let air = Side::nearest(ball.at);
        if air != ball.air {
            (ball.air, ball.way) = (air, air);
        }
        let asleep = ball.speed.length_squared() < 1e-6 && at_rest(ball, index);
        if asleep {
            return None;
        }
        ball.speed += ball.way.down() * (GRAVITY * DT);
        ball.at += ball.speed * DT;
        if ball.at.length() < BALL {
            ball.has = Has::Water;
            ball.speed *= 0.5;
            return Some(Heard::Splash);
        }
        let [x, y, z] = BOWL;
        let bowl = Side::Green.lies(x, y, z);
        if ball.at.distance(bowl) < BOWL_WIDE {
            ball.has = Has::Bowl;
            ball.speed = Vec3::ZERO;
            return Some(Heard::Clank);
        }
        let mut hard: f32 = 0.0;
        for block in solids.iter().chain(shut.as_ref()) {
            hard = hard.max(bounce(ball, block));
        }
        if self.down < 1.0 {
            // The lid of the iris, and a bridge that is down, are as good as the floor.
        } else {
            hard = hard.max(bounce(ball, &plan::bridge()));
        }
        hard = hard.max(bounce(ball, &plan::iris()));
        // It rolls.
        let axis = (-ball.way.down()).cross(ball.speed);
        if let Some(axis) = axis.try_normalize() {
            let angle = ball.speed.length() / ROUND * DT;
            ball.turn = (Quat::from_axis_angle(axis, angle) * ball.turn).normalize();
        }
        (hard > 1.2).then_some(Heard::Bounce)
    }
}

/// Whether nothing has touched ball `index` yet.
fn at_rest(ball: &Ball, index: usize) -> bool {
    ball.at.distance_squared(starts(index)) < 1e-6
}

/// Keeps `ball` out of `block`. Returns how hard they met.
fn bounce(ball: &mut Ball, block: &Block) -> f32 {
    let on = block.nearest(ball.at);
    let off = ball.at - on;
    let far = off.length();
    if far >= ROUND || far < 1e-5 {
        return 0.0;
    }
    let out = off / far;
    ball.at = on + out * ROUND;
    let into = -ball.speed.dot(out);
    if into <= 0.0 {
        return 0.0;
    }
    let along = ball.speed + out * into;
    // What comes down gently stays down.
    let back = if into < 0.6 { 0.0 } else { into * BOUNCE };
    ball.speed = along * (1.0 - ROLLS * DT) + out * back;
    into
}

/// Whether somebody whose feet are at `feet` stands where the shutter runs.
fn in_door(feet: Vec3) -> bool {
    let door = plan::shutter();
    let grown = Block {
        low: door.low - 0.42,
        high: door.high + 0.42,
    };
    grown.holds(feet)
}

/// Whether somebody whose feet are at `feet` stands behind the shutter: nobody is ever shut in.
fn wants_out(feet: Vec3) -> bool {
    let own = Side::Green.way(feet) + Vec3::Y * HALF.y;
    let (left, right, _) = DOOR;
    let behind = CAGE.4 - own.z;
    own.y < 0.4 && own.x > left - 0.2 && own.x < right + 0.2 && (0.35..1.2).contains(&behind)
}

fn near(from: f32, to: f32, by: f32) -> f32 {
    from + (to - from).clamp(-by, by)
}
