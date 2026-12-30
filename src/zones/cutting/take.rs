//! The take: twenty seconds of a pool corner on the last afternoon, filmed so fast that it plays
//! slowly. Somebody dives in, the water stands up in a crown, a ball is thrown about by it, and it
//! all comes down again.
//!
//! Everything here is a function of the moment `t` and of nothing else. It is the same moment
//! whichever way it was reached.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use crate::interact::spec::Pose3;
use crate::zones::cinema::{hash, shash};

/// Seconds of it.
pub const LONG: f32 = 20.0;
/// What pulls everything down in it, in metres per second squared: it was filmed at twice the speed.
pub const PULL: f32 = 2.4;
/// The moments worth stopping at: the diver hangs head down over the water, the crown of the splash
/// stands, and the water that springs back up in the middle does.
pub const MOMENTS: [f32; 3] = [4.25, CROWN, SPRING];
/// When all of the crown is at its highest, and all of what springs back.
pub const CROWN: f32 = 6.5;
pub const SPRING: f32 = 9.0;

/// The pool from corner to corner at its surface, and how deep it is.
pub const POOL: (Vec3, Vec3) = (Vec3::new(-5.5, 0.0, -5.5), Vec3::new(-0.5, 0.0, -0.5));
pub const DEEP: f32 = 1.2;
/// The arm of it that goes on under the hedge, out of the picture.
pub const ARM: (Vec3, Vec3) = (Vec3::new(-5.5, 0.0, -11.5), Vec3::new(-2.75, 0.0, -5.5));
/// Where the diver goes in.
pub const ENTRY: Vec3 = Vec3::new(-3.0, 0.0, -3.0);
/// The top of the board, and where its tip is.
pub const BOARD: Vec3 = Vec3::new(-4.75, 1.3, -4.1);

/// Lumps of water large enough to stand on: those of the crown first, then those that spring back.
pub const CLOTS: usize = 7;
/// Those of the crown.
pub const RIM: usize = 5;
/// Radius of a lump of the crown and of one that springs back.
pub const WIDE: (f32, f32) = (0.52, 0.52);
/// Radius of the ball.
pub const BALL: f32 = 0.42;

/// How far round the crown a lump of it stands, in degrees from the side of the ledge towards who
/// turns the wheel, and how high: a rim one steps up on, and nobody takes it for the way to the ledge. It is on the
/// last that an airbed comes to rest which the gust has carried out over the pool.
const ROUND: [(f32, f32); RIM] = [
    (167.0, 0.24),
    (132.0, 0.31),
    (97.0, 0.37),
    (62.0, 0.42),
    (27.0, 0.46),
];
/// How far from the middle it leaves the water, and how far it is at its highest.
const OUT: (f32, f32) = (1.25, 2.0);
/// Where those that spring back are at their highest: out of reach from the water, and high enough for the
/// ledge. Whoever is up there stood on the water before it rose.
const BACK: [Vec3; CLOTS - RIM] = [Vec3::new(-3.42, 1.36, -3.0), Vec3::new(-2.42, 2.0, -3.0)];

/// Something thrown up by the water: where it is at its highest, when, and where it left.
#[derive(Clone, Copy, Debug)]
struct Throw {
    top: Vec3,
    when: f32,
    from: Vec3,
}

impl Throw {
    /// Seconds from leaving the water at the height of `from` to the highest point.
    fn rise(&self) -> f32 {
        (2.0 * (self.top.y - self.from.y).max(1e-3) / PULL).sqrt()
    }

    /// Where it is at `t`, and how fast. It is under water before and after.
    fn at(&self, t: f32) -> (Vec3, Vec3) {
        let rise = self.rise();
        let since = t - self.when;
        let along = (self.top - self.from).with_y(0.0) / rise;
        let at = self.top + along * since - Vec3::Y * (0.5 * PULL * since * since);
        (at, along - Vec3::Y * (PULL * since))
    }
}

/// The way out from the middle at `degrees`.
fn way(degrees: f32) -> Vec3 {
    let (s, c) = degrees.to_radians().sin_cos();
    Vec3::new(c, 0.0, s)
}

/// How lump `index` flies.
fn thrown(index: usize) -> Throw {
    if let Some(&(degrees, high)) = ROUND.get(index) {
        let out = way(degrees);
        Throw {
            top: ENTRY + out * OUT.1 + Vec3::Y * high,
            when: CROWN,
            from: ENTRY + out * OUT.0,
        }
    } else {
        let top = BACK[(index - RIM).min(BACK.len() - 1)];
        Throw {
            top,
            when: SPRING,
            from: ENTRY + (top - ENTRY).with_y(0.0) * 0.35,
        }
    }
}

/// The middle of the upper side of lump `index` at `t`, while any of it is over the water.
pub fn clot(index: usize, t: f32) -> Option<Vec3> {
    let (at, _) = thrown(index).at(t);
    (at.y > -0.05).then_some(at)
}

/// Where lump `index` is at `t`, over the water or under it.
pub fn lump(index: usize, t: f32) -> Vec3 {
    thrown(index).at(t).0
}

/// How high the crown holds up at `t` what lies on it, or on the water where there is none of it.
pub fn holds(t: f32) -> f32 {
    /// How thick that is.
    const THICK: f32 = 0.12;
    lump(RIM - 1, t).y.max(0.0) + THICK
}

/// When lump `index` is back at the height of the water.
pub fn lands(index: usize) -> f32 {
    let throw = thrown(index);
    throw.when + throw.rise()
}

/// The strands that hold the lumps, and those round the back of the crown that are too thin for
/// anybody to stand on.
pub const STEMS: usize = CLOTS + FINGERS;
const FINGERS: usize = 6;

/// Where strand `index` leaves the water at `t`, where it ends, and how thick it is against others.
/// It is one piece all the way: what left later is lower, and all of it is at its highest at once.
pub fn stem(index: usize, t: f32) -> Option<(Vec3, Vec3, f32)> {
    let (throw, thick) = if index < CLOTS {
        (thrown(index), if index < RIM { 1.0 } else { 1.25 })
    } else {
        let finger = (index - CLOTS) as f32;
        let own = index as u32;
        // Highest at the back, as the wall is.
        let round = way(214.0 + 22.0 * finger + 5.0 * shash(own, 21));
        let high =
            1.75 + 0.75 * (PI * (finger + 0.4) / FINGERS as f32).sin() + 0.2 * shash(own, 22);
        let throw = Throw {
            top: ENTRY + round * (OUT.1 - 0.15) + Vec3::Y * high,
            when: CROWN,
            from: ENTRY + round * (OUT.0 - 0.1),
        };
        (throw, 0.15 + 0.09 * hash(own, 23))
    };
    let (head, _) = throw.at(t);
    let grows = ((head.y - 0.02) * 4.0).clamp(0.0, 1.0);
    let along = (throw.top - throw.from).with_y(0.0);
    let foot = throw.from + along * (0.18 * (t - throw.when) / throw.rise());
    (grows > 0.0).then_some((foot, head, thick * grows))
}

/// How high the tongues of the wall stand up at the crown, at `round` degrees: low before whoever turns the
/// wheel, where one climbs, and higher than anybody behind that.
fn stands(round: f32) -> f32 {
    const HIGH: [(f32, f32); 12] = [
        (15.0, 0.38),
        (50.0, 0.34),
        (85.0, 0.32),
        (120.0, 0.28),
        (155.0, 0.34),
        (185.0, 1.10),
        (212.0, 1.95),
        (240.0, 2.75),
        (270.0, 3.05),
        (300.0, 2.45),
        (330.0, 1.35),
        (375.0, 0.38),
    ];
    let round = (round - 15.0).rem_euclid(360.0) + 15.0;
    let high = HIGH.windows(2).find(|pair| round <= pair[1].0);
    high.map_or(0.38, |pair| {
        let k = (round - pair[0].0) / (pair[1].0 - pair[0].0);
        let k = k * k * (3.0 - 2.0 * k);
        pair[0].1 + (pair[1].1 - pair[0].1) * k
    })
}

/// The tongues that the wall of the crown ends in.
pub const TONGUES: usize = 23;

/// Where round the wall tongue `index` is, in radians.
fn tongue(index: usize) -> f32 {
    let turn = index as f32 / TONGUES as f32 * TAU;
    turn - 0.16 * (turn * 5.0).sin() * TAU / TONGUES as f32
}

/// How high the wall of the crown is at its highest, `round` radians round it: a sheet that ends in tongues,
/// each of another height, and is torn between them.
pub fn wall(round: f32) -> f32 {
    let base = stands(round.to_degrees());
    let turn = round * TONGUES as f32 / TAU + 0.16 * (round * 5.0).sin();
    let own = turn.round();
    let off = ((turn - own) * 2.0).abs();
    let id = own.rem_euclid(TONGUES as f32) as u32;
    // Each is round at its end, and between two of them it is torn down a little way.
    let peg = 1.0 - off.powf(2.6);
    let torn =
        0.045 * (round * 71.0).sin() * (round * 29.0 + 1.0).sin() + 0.03 * (round * 113.0).sin();
    base * (0.52
        + 0.06 * (round * 3.0 + 1.0).sin()
        + 0.7 * torn
        + (0.10 + 0.32 * hash(id, 31)) * peg)
}

/// How far out the wall is `k` of the way up it.
pub fn leans(k: f32) -> f32 {
    1.19 + 0.44 * k.max(0.0).powf(1.4)
}

/// How wide and how high the wall is at `t`, as a share of what it is at the crown.
pub fn crown(t: f32) -> Option<(f32, f32)> {
    const FROM: f32 = 5.03;
    let s = (t - CROWN) / if t < CROWN { CROWN - FROM } else { 1.35 };
    let high = 1.0 - s * s;
    let wide = 1.0 - 0.55 * (-s).max(0.0).powf(1.5) + 0.14 * s.max(0.0);
    (high > 0.01).then_some((wide, high))
}

/// How high what springs back in the middle is at `t`, as a share of what it is at its highest.
pub fn jet(t: f32) -> Option<f32> {
    let rise = (2.0 * JET_HIGH / PULL).sqrt();
    let high = 1.0 - ((t - SPRING) / rise).powi(2);
    (high > 0.01).then_some(high)
}
/// How high that is, and where it leaves the water.
pub const JET_HIGH: f32 = 2.75;
pub const JET: Vec3 = Vec3::new(-3.36, 0.0, -3.28);

/// A drop: where it is, how large, which way it is drawn out and how far.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drop {
    /// Its middle.
    pub at: Vec3,
    /// Its radius.
    pub size: f32,
    /// The way it is long.
    pub along: Vec3,
    /// How much longer than wide.
    pub long: f32,
}

/// Drops, all kinds together: those that have just left a tongue of the wall, those that end the
/// strands nobody can stand on, and those that fly by themselves, of the crown and of what springs back.
pub const DROPS: usize = TONGUES + FINGERS + SPRAY + MIST;
const SPRAY: usize = 1900;
const MIST: usize = 260;

/// How a drop flies, and its radius.
#[derive(Clone, Copy, Debug)]
pub struct Flies(Throw, f32);

impl Flies {
    /// Where it is at `t`, if it is over the water.
    pub fn at(&self, t: f32) -> Option<Drop> {
        let Self(throw, size) = self;
        let (at, speed) = throw.at(t);
        let fast = speed.length();
        // It comes out of the water and goes back into it.
        (at.y > -size).then_some(Drop {
            at,
            size: *size,
            along: speed.normalize_or(Vec3::Y),
            long: 1.0 + 0.30 * fast.min(4.0),
        })
    }
}

/// Drop `index` at `t`, if it is over the water.
#[cfg(test)]
pub fn drop(index: usize, t: f32) -> Option<Drop> {
    flies(index)?.at(t)
}

/// How drop `index` flies.
pub fn flies(index: usize) -> Option<Flies> {
    let id = index as u32;
    let round = |a: f32| Vec3::new(a.cos(), 0.0, a.sin());
    // None of it leaves before the diver is in.
    let after = |high: f32, off: f32| (CROWN + off).max(5.02 + (2.0 * high / PULL).sqrt());
    let (throw, size) = if index < TONGUES {
        // What has just left the tip of a tongue.
        let a = tongue(index);
        let high = wall(a) + 0.05 + 0.09 * hash(id, 32);
        let throw = Throw {
            top: ENTRY + round(a) * (leans(1.0) + 0.05) + Vec3::Y * high,
            when: CROWN,
            from: ENTRY + round(a) * 1.15,
        };
        (throw, 0.007 + 0.006 * hash(id, 33))
    } else if index < TONGUES + FINGERS {
        let own = CLOTS + index - TONGUES;
        let (foot, head, _) = stem(own, CROWN)?;
        let throw = Throw {
            top: head + Vec3::Y * 0.05,
            when: CROWN,
            from: foot,
        };
        (throw, 0.016)
    } else if index < TONGUES + FINGERS + SPRAY {
        // As fine as rain. Most of it has been torn off the tips and off the edge between them, and thins
        // out the further it has got from there.
        let far = hash(id, 2);
        let tip = hash(id, 9) < 0.62;
        // More of it where the wall is high.
        let a = if tip {
            let index = (hash(id, 1) * TONGUES as f32) as usize;
            let other = (hash(id, 10) * TONGUES as f32) as usize;
            let high = |index: usize| wall(tongue(index));
            let own = if high(index) > high(other) {
                index
            } else {
                other
            };
            tongue(own) + (0.03 + 0.11 * far) * shash(id, 11)
        } else {
            TAU * hash(id, 1)
        };
        let edge = wall(a);
        let up = far * far * (0.22 + 0.26 * edge);
        let high = (edge * (0.90 + 0.12 * shash(id, 6)) + up).max(0.06);
        let out = leans(1.0) + 0.10 * shash(id, 3) + (0.05 + 0.75 * hash(id, 7)) * far * far;
        let throw = Throw {
            top: ENTRY + round(a) * out + Vec3::Y * high,
            when: after(high, 0.30 * far * shash(id, 4)),
            from: ENTRY + round(a) * (0.8 + 0.35 * hash(id, 3)),
        };
        (throw, 0.0032 + 0.0050 * hash(id, 5).powi(2))
    } else {
        // Round the head of what springs back.
        let k = hash(id, 8);
        let a = TAU * hash(id, 1);
        let wide = 0.05 + 0.42 * hash(id, 3) * (0.4 + k);
        let throw = Throw {
            top: JET + Vec3::X * (0.26 * k) + round(a) * wide + Vec3::Y * (0.7 + 2.4 * k),
            when: SPRING + 0.22 * shash(id, 4),
            from: JET + round(a) * 0.12,
        };
        (throw, 0.0032 + 0.0060 * hash(id, 5).powi(2))
    };
    Some(Flies(throw, size))
}

/// The ball at `t`: it floats, is thrown up by the crown, floats, is thrown up by what springs back,
/// and floats again.
pub fn ball(t: f32) -> Pose3 {
    const FLOATS: f32 = 0.62 * BALL;
    const LIES: [Vec3; 3] = [
        Vec3::new(-3.75, FLOATS, -4.95),
        // Clear of the airbed that comes down next to it.
        Vec3::new(-1.92, FLOATS, -3.50),
        Vec3::new(-0.98, FLOATS, -2.7),
    ];
    const FIRST: (f32, f32) = (5.4, 7.6);
    /// Its middle at its highest the second time: its top is one step of the way up.
    const TOP: f32 = 1.98 - BALL;
    let throw = |from: Vec3, to: Vec3, top: f32, when: f32| Throw {
        top: from.midpoint(to).with_y(top),
        when,
        from,
    };
    let middle = (FIRST.0 + FIRST.1) * 0.5;
    let half = middle - FIRST.0;
    let first = throw(LIES[0], LIES[1], FLOATS + 0.5 * PULL * half * half, middle);
    let second = throw(LIES[1], LIES[2], TOP, SPRING);
    let lands = SPRING + second.rise();
    // It rocks a little where it lies, more so just after it came down.
    let rocks = |at: Vec3, since: f32, left: f32| {
        let calm = 0.014 + 0.07 * (-0.9 * since).exp();
        let calm = calm * (left * 3.0).clamp(0.0, 1.0);
        at - Vec3::Y * (calm * (0.5 - 0.5 * (since * 2.6).cos()))
    };
    let at = if t < FIRST.0 {
        rocks(LIES[0], t + 8.0, FIRST.0 - t)
    } else if t < FIRST.1 {
        first.at(t).0
    } else if t < SPRING - second.rise() {
        rocks(LIES[1], t - FIRST.1, SPRING - second.rise() - t)
    } else if t < lands {
        second.at(t).0
    } else {
        rocks(LIES[2], t - lands, LONG)
    };
    let spun =
        |from: f32, to: f32, turns: f32| turns * ((t - from) / (to - from)).clamp(0.0, 1.0) * TAU;
    let turn = Quat::from_axis_angle(
        Vec3::new(0.3, 0.2, -0.93).normalize(),
        spun(FIRST.0, FIRST.1, 1.0) + spun(SPRING - second.rise(), lands, 1.0),
    );
    Pose3::new(at, turn)
}

/// The middle of the diver at `t`, who is as tall as anybody, and how they are turned.
pub fn diver(t: f32) -> Pose3 {
    const HALF: f32 = 0.88;
    /// Off the board, and into the water.
    const LEAVES: f32 = 3.0;
    const MEETS: f32 = 5.0;
    const REACH: f32 = 0.95;
    let smooth = |from: f32, to: f32| {
        let k = ((t - from) / (to - from)).clamp(0.0, 1.0);
        k * k * (3.0 - 2.0 * k)
    };
    let ahead = (ENTRY - BOARD).with_y(0.0).normalize_or(Vec3::X);
    // Forwards, feet over head.
    let turned = |angle: f32| Quat::from_axis_angle(Vec3::Y.cross(ahead), angle);
    let stands = BOARD + Vec3::Y * HALF;
    let long = MEETS - LEAVES;
    let up = (REACH - stands.y) / long + 0.5 * PULL * long;
    if t < LEAVES {
        let back = stands - ahead * (1.5 * (1.0 - smooth(0.8, 2.3)));
        // The board gives before they go.
        let gives = 0.10 * (smooth(2.4, 2.75) - smooth(2.75, LEAVES));
        Pose3::new(back - Vec3::Y * gives, Quat::IDENTITY)
    } else if t < MEETS {
        let s = t - LEAVES;
        let flat = stands.lerp(ENTRY.with_y(stands.y), s / long);
        let y = stands.y + up * s - 0.5 * PULL * s * s;
        let k = smooth(LEAVES + 0.15, MEETS - 0.35);
        Pose3::new(flat.with_y(y), turned(PI * k))
    } else {
        // Down, along the floor to the far corner, and up on their feet.
        let s = t - MEETS;
        let (sinks, fast) = (REACH + 0.78, PULL * long - up);
        let low = -0.78 + sinks * (-s * fast / sinks).exp();
        let far = Vec3::new(-1.35, 0.0, -4.85);
        let flat = ENTRY.lerp(far, smooth(MEETS, 11.5) * 0.98);
        let rises = smooth(10.0, 12.0);
        let y = low + (HALF - DEEP - low) * rises;
        let angle = PI - FRAC_PI_2 * smooth(MEETS, 6.4) - FRAC_PI_2 * rises;
        Pose3::new(flat.with_y(y), turned(angle))
    }
}

/// Rings on the water.
pub const RINGS: usize = 6;

/// Ring `index` at `t`: its middle, its radius and how high it is, while there is one.
pub fn ring(index: usize, t: f32) -> Option<(Vec3, f32, f32)> {
    let (from, at) = match index {
        0..=3 => (5.05 + 0.4 * index as f32, ENTRY),
        // Where something has fallen in: whoever remembers where stands well there.
        _ => {
            let lump = RIM + (index - 4) % (CLOTS - RIM);
            (lands(lump), self::lump(lump, lands(lump)))
        }
    };
    let since = t - from;
    let radius = 0.2 + 0.85 * since;
    // They are gone before they come to an edge.
    let room = (at - POOL.0)
        .with_y(9.0)
        .min((POOL.1 - at).with_y(9.0))
        .min_element();
    let fades = (1.0 - radius / room).max(0.0) * (since * 3.0).min(1.0);
    (since > 0.0 && fades > 0.0).then_some((at.with_y(0.0), radius, 0.06 * fades))
}
