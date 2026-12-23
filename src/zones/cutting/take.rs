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
/// Where the diver goes in.
pub const ENTRY: Vec3 = Vec3::new(-3.0, 0.0, -3.0);
/// The top of the board, and where its tip is.
pub const BOARD: Vec3 = Vec3::new(-4.75, 1.3, -4.1);

/// Lumps of water large enough to stand on: those of the crown first, then those that spring back.
pub const CLOTS: usize = 7;
/// Those of the crown.
pub const RIM: usize = 5;
/// Radius of a lump of the crown and of one that springs back.
pub const WIDE: (f32, f32) = (0.50, 0.44);
/// Radius of the ball.
pub const BALL: f32 = 0.42;

/// How far round the crown a lump of it stands, in degrees from the side of the ledge towards who
/// turns the wheel, and how high.
const ROUND: [(f32, f32); RIM] = [
    (155.0, 0.36),
    (120.0, 0.82),
    (85.0, 1.28),
    (50.0, 1.70),
    (15.0, 2.02),
];
/// How far from the middle it leaves the water, and how far it is at its highest.
const OUT: (f32, f32) = (1.25, 2.0);
/// Where those that spring back are at their highest.
const BACK: [Vec3; CLOTS - RIM] = [Vec3::new(-3.42, 0.60, -3.0), Vec3::new(-2.42, 1.22, -3.0)];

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

/// Drops, all kinds together.
pub const DROPS: usize = RIM * STALK + FINGERS * (STALK + 1) + SPRAY + JET;
/// Drops under each lump and in each of the fingers round the back of the crown.
const STALK: usize = 8;
/// Those fingers: too thin for anybody to stand on.
const FINGERS: usize = 6;
/// Drops that fly by themselves.
const SPRAY: usize = 34;
/// Drops of what springs back.
const JET: usize = 24;

/// Drop `index` at `t`, if it is over the water.
pub fn drop(index: usize, t: f32) -> Option<Drop> {
    let id = index as u32;
    // A stalk follows the way its head went: what left later is lower, and all of it is at its highest
    // at once.
    let stalk = |head: Throw, nth: usize, thick: (f32, f32)| {
        let k = (nth as f32 + 0.5) / STALK as f32;
        let own = |k: f32| {
            let flat = head.from.lerp(head.top, k.powf(0.8)).with_y(0.0);
            flat + Vec3::Y * (head.top.y * (0.03 + 0.92 * k * k))
        };
        let throw = Throw {
            top: own(k),
            when: head.when,
            from: head.from,
        };
        let size = thick.0 + (thick.1 - thick.0) * (1.0 - k).powi(2);
        let along = (own((k + 0.06).min(1.0)) - own((k - 0.06).max(0.0))).normalize_or(Vec3::Y);
        let apart = own(k).distance(own((k + 1.0 / STALK as f32).min(1.0)));
        let long = (0.95 * apart / size).clamp(1.0, 4.5);
        (throw, size, Some((along, long)))
    };
    let (throw, size, drawn) = if index < RIM * STALK {
        let mut head = thrown(index / STALK);
        head.top.y -= 0.16;
        stalk(head, index % STALK, (0.055, 0.13))
    } else if index < RIM * STALK + FINGERS * (STALK + 1) {
        let own = index - RIM * STALK;
        let (finger, nth) = (own / (STALK + 1), own % (STALK + 1));
        // Highest away from the side the diver came from.
        let round = 185.0 + 32.0 * finger as f32 + 7.0 * shash(finger as u32, 21);
        let high = 1.0 + 0.27 * finger as f32 + 0.25 * shash(finger as u32, 22);
        let head = Throw {
            top: ENTRY + way(round) * (OUT.1 - 0.15) + Vec3::Y * high,
            when: CROWN,
            from: ENTRY + way(round) * (OUT.0 - 0.1),
        };
        if nth == STALK {
            (head, 0.13, None)
        } else {
            stalk(head, nth, (0.035, 0.10))
        }
    } else if index < DROPS - JET {
        let round = way(360.0 * hash(id, 1));
        let high = 0.5 + 2.7 * hash(id, 2);
        let throw = Throw {
            top: ENTRY + round * (0.9 + 1.5 * hash(id, 3)) + Vec3::Y * high,
            // None of it leaves before the diver is in.
            when: (CROWN + 0.45 * shash(id, 4)).max(5.02 + (2.0 * high / PULL).sqrt()),
            from: ENTRY + round * (0.5 + 0.6 * hash(id, 3)),
        };
        (throw, 0.018 + 0.05 * hash(id, 5).powi(2), None)
    } else {
        // It leans the way the diver went.
        let k = (index + JET - DROPS) as f32 / JET as f32;
        let lean = Vec3::new(0.75 * k, 0.0, 0.12 * shash(id, 7));
        let throw = Throw {
            top: ENTRY + Vec3::new(-0.5, 0.0, -0.35) + lean * k + Vec3::Y * (0.1 + 2.7 * k),
            when: SPRING,
            from: ENTRY + Vec3::new(-0.35, 0.0, -0.25),
        };
        (throw, 0.13 * (1.0 - k) + 0.035, None)
    };
    let (at, speed) = throw.at(t);
    let (along, long) = drawn.unwrap_or_else(|| {
        let fast = speed.length();
        (speed.normalize_or(Vec3::Y), 1.0 + 0.12 * fast.min(4.0))
    });
    // It comes out of the water and goes back into it.
    (at.y > -size).then_some(Drop {
        at,
        size,
        along,
        long,
    })
}

/// The ball at `t`: it floats, is thrown up by the crown, floats, is thrown up by what springs back,
/// and floats again.
pub fn ball(t: f32) -> Pose3 {
    const FLOATS: f32 = 0.62 * BALL;
    const LIES: [Vec3; 3] = [
        Vec3::new(-1.6, FLOATS, -4.3),
        Vec3::new(-1.92, FLOATS, -3.3),
        Vec3::new(-0.98, FLOATS, -2.7),
    ];
    const FIRST: (f32, f32) = (5.4, 7.6);
    /// Its middle at its highest the second time: its top is one step of the way up.
    const TOP: f32 = 1.86 - BALL;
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
    let spun = |from: f32, to: f32, turns: f32| {
        turns * ((t - from) / (to - from)).clamp(0.0, 1.0) * TAU
    };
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
        4 => (7.6, ball(7.6).position),
        _ => (10.0, ball(10.0).position),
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
