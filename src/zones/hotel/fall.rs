//! The fall through the building: one way in through the front, and out of it four, by how the three
//! doors stand. Every path is a line of knots with the speed things have there; between them they
//! speed up and slow down as hard as a fall does, and round the corners the next room's down takes
//! over. Nothing here is simulated, so it is the same fall every time.

use relic::prelude::*;

use super::plan::{Cell, PERCH};

/// Where a fall ends.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum End {
    /// Door 1 is shut: it is a folding bed, and there is somebody in it.
    Bed,
    /// Door 2 is open: out through the roof, onto a cloud on ropes.
    Cloud,
    /// Door 3 is shut: it is the bandstand.
    Band,
    /// On the safe.
    Safe,
}

impl End {
    /// All of them.
    pub const ALL: [Self; 4] = [Self::Bed, Self::Cloud, Self::Band, Self::Safe];

    /// Where a fall ends while `open` says which doors are open.
    pub const fn with(open: [bool; 3]) -> Self {
        match open {
            [false, _, _] => Self::Bed,
            [true, true, _] => Self::Cloud,
            [true, false, false] => Self::Band,
            [true, false, true] => Self::Safe,
        }
    }
}

/// What happens at a knot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// It goes on.
    No,
    /// It lands on something, this hard.
    Soft,
    Knock,
    Crash,
}

/// A point of a path.
#[derive(Clone, Copy, Debug)]
struct Knot {
    at: Vec3,
    /// The speed it comes with and the one it leaves with.
    into: Vec3,
    out: Vec3,
    /// How far it has turned: about the axis through the front, about its own upright, and about
    /// its keyboard.
    turn: Vec3,
    /// Towards what it lies against here, if it does.
    lean: Vec3,
    hit: Hit,
}

const fn by(at: Vec3, speed: Vec3, turn: Vec3) -> Knot {
    Knot {
        at,
        into: speed,
        out: speed,
        turn,
        lean: Vec3::ZERO,
        hit: Hit::No,
    }
}

const fn hit(at: Vec3, into: Vec3, out: Vec3, turn: Vec3, lean: Vec3, hit: Hit) -> Knot {
    Knot {
        at,
        into,
        out,
        turn,
        lean,
        hit,
    }
}

const fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Depth at which it goes through the rooms, clear of their backs and in full view.
const DEEP: f32 = -5.75;

/// From its place over the edge down the well, up through the study and into the bedroom.
const START: [Knot; 6] = [
    by(PERCH, v(0.0, 0.0, 0.0), v(0.0, 0.0, 0.0)),
    by(
        v(-2.45, 4.35, 2.2),
        v(-0.8, -4.6, -2.6),
        v(12.0, 8.0, -14.0),
    ),
    by(
        v(-3.35, 2.35, -0.7),
        v(-1.6, 0.4, -7.0),
        v(50.0, 35.0, -34.0),
    ),
    by(
        v(-4.35, 4.75, -3.75),
        v(-0.7, 6.2, -4.0),
        v(140.0, 60.0, 10.0),
    ),
    by(
        v(-4.7, 7.5, DEEP),
        v(0.35, 7.2, -0.25),
        v(215.0, 30.0, 25.0),
    ),
    by(v(-4.1, 9.0, DEEP), v(3.4, 0.6, 0.0), v(330.0, 5.0, 8.0)),
];
/// Onto the folded-out bed, which has springs.
const BED: [Knot; 5] = [
    hit(
        v(-3.42, 9.0, DEEP),
        v(5.0, -0.2, 0.0),
        v(-3.0, 0.1, 0.0),
        v(448.0, 0.0, 0.0),
        v(1.0, 0.0, 0.0),
        Hit::Soft,
    ),
    by(v(-4.1, 9.02, DEEP), v(0.0, 0.0, 0.0), v(462.0, 10.0, 9.0)),
    hit(
        v(-3.42, 9.0, DEEP),
        v(3.0, 0.0, 0.0),
        v(-1.3, 0.0, 0.0),
        v(450.0, 14.0, 0.0),
        v(1.0, 0.0, 0.0),
        Hit::Soft,
    ),
    by(v(-3.58, 9.0, DEEP), v(0.0, 0.0, 0.0), v(446.0, 15.0, 2.0)),
    hit(
        v(-3.42, 9.0, DEEP),
        v(1.2, 0.0, 0.0),
        v(0.0, 0.0, 0.0),
        v(450.0, 16.0, 0.0),
        v(1.0, 0.0, 0.0),
        Hit::Soft,
    ),
];
/// Through door 1.
const THROUGH: [Knot; 1] = [by(
    v(-2.3, 9.0, DEEP),
    v(5.7, 0.5, 0.0),
    v(452.0, 0.0, -10.0),
)];
/// Up through the roof, and down onto the cloud.
const CLOUD: [Knot; 6] = [
    by(v(-0.12, 10.75, DEEP), v(1.6, 5.9, 0.0), v(505.0, 0.0, 0.0)),
    by(v(1.35, 12.95, DEEP), v(1.7, 0.0, 0.0), v(640.0, 6.0, 0.0)),
    hit(
        v(2.75, 12.45, DEEP),
        v(1.6, -3.0, 0.0),
        v(0.35, 1.5, 0.0),
        v(724.0, 0.0, 0.0),
        v(0.0, -1.0, 0.0),
        Hit::Soft,
    ),
    by(v(2.86, 12.6, DEEP), v(0.3, 0.0, 0.0), v(714.0, 0.0, 0.0)),
    hit(
        v(2.95, 12.45, DEEP),
        v(0.2, -1.2, 0.0),
        v(0.0, 0.0, 0.0),
        v(720.0, 0.0, 0.0),
        v(0.0, -1.0, 0.0),
        Hit::Soft,
    ),
    by(v(2.95, 12.42, DEEP), v(0.0, 0.0, 0.0), v(720.0, 0.0, 0.0)),
];
/// Against the shut door in the ceiling that is the ballroom's floor, along it and down through the
/// loft, and sideways out of the parlour.
const ROUND: [Knot; 9] = [
    hit(
        v(-0.25, 10.17, DEEP),
        v(3.9, 4.6, 0.0),
        v(1.9, -2.5, 0.0),
        v(536.0, 0.0, 0.0),
        v(0.0, 1.0, 0.0),
        Hit::Crash,
    ),
    by(v(0.38, 9.76, DEEP), v(1.9, 0.0, 0.0), v(556.0, 9.0, 6.0)),
    hit(
        v(1.0, 10.17, DEEP),
        v(1.9, 2.4, 0.0),
        v(2.3, 0.0, 0.0),
        v(541.0, 12.0, 0.0),
        v(0.0, 1.0, 0.0),
        Hit::Knock,
    ),
    by(v(2.55, 10.14, DEEP), v(3.1, -0.3, 0.0), v(549.0, 5.0, 0.0)),
    by(v(4.35, 8.95, DEEP), v(1.5, -4.6, 0.0), v(690.0, 0.0, 8.0)),
    by(v(4.78, 7.4, DEEP), v(-0.1, -5.9, 0.0), v(745.0, 0.0, 14.0)),
    by(v(4.35, 6.2, DEEP), v(-3.0, -2.7, 0.0), v(842.0, 0.0, 6.0)),
    by(v(2.3, 5.95, DEEP), v(-5.6, 0.2, 0.0), v(985.0, 0.0, 0.0)),
    by(v(0.85, 5.72, DEEP), v(-4.2, -2.4, 0.0), v(1052.0, 0.0, 0.0)),
];
/// Onto the bandstand, on its feet.
const BAND: [Knot; 5] = [
    hit(
        v(0.02, 5.14, DEEP),
        v(-1.5, -4.0, 0.0),
        v(0.1, 1.5, 0.0),
        v(1083.0, 0.0, 0.0),
        v(0.0, -1.0, 0.0),
        Hit::Knock,
    ),
    by(v(0.03, 5.27, DEEP), v(0.0, 0.0, 0.0), v(1077.0, 0.0, 0.0)),
    hit(
        v(0.02, 5.14, DEEP),
        v(0.0, -1.3, 0.0),
        v(0.0, 0.5, 0.0),
        v(1080.0, 0.0, 0.0),
        v(0.0, -1.0, 0.0),
        Hit::Knock,
    ),
    by(v(0.01, 5.155, DEEP), v(0.0, 0.0, 0.0), v(1080.6, 0.0, 0.0)),
    by(v(0.0, 5.14, DEEP), v(0.0, 0.0, 0.0), v(1080.0, 0.0, 0.0)),
];
/// Through door 3, and that is that.
const SAFE: [Knot; 7] = [
    by(
        v(0.1, 4.3, DEEP - 0.1),
        v(-0.9, -6.2, -0.5),
        v(1078.0, 0.0, 5.0),
    ),
    hit(
        v(0.02, 2.95, -6.2),
        v(-0.3, -7.7, -1.1),
        v(0.25, 2.7, -0.7),
        v(1090.0, 0.0, 9.0),
        v(0.0, -1.0, 0.0),
        Hit::Crash,
    ),
    by(
        v(0.1, 3.34, -6.55),
        v(0.25, 0.0, -0.95),
        v(1066.0, 6.0, -9.0),
    ),
    hit(
        v(0.18, 2.95, -6.88),
        v(0.2, -2.8, -0.5),
        v(0.05, 1.1, 0.0),
        v(1088.0, 9.0, 2.0),
        v(0.0, -1.0, 0.0),
        Hit::Crash,
    ),
    by(v(0.2, 3.02, -6.92), v(0.0, 0.0, 0.0), v(1082.0, 10.0, 3.0)),
    hit(
        v(0.2, 2.95, -6.94),
        v(0.0, -1.1, 0.0),
        v(0.0, 0.0, 0.0),
        v(1083.0, 11.0, 2.0),
        v(0.0, -1.0, 0.0),
        Hit::Knock,
    ),
    by(v(0.2, 2.945, -6.94), v(0.0, 0.0, 0.0), v(1083.0, 11.0, 1.5)),
];

/// How big half a piano is towards what it lies on, by which the knots are set.
const HALF_PIANO: f32 = 0.5;

/// Where something is on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sample {
    /// The middle of a piano there.
    pub at: Vec3,
    /// How it is turned.
    pub turn: Quat,
    /// How fast it goes.
    pub speed: Vec3,
    /// Towards what it lies against, the nearer the longer, up to `1.0`.
    pub lean: Vec3,
}

impl Sample {
    /// Where something of half the size `half` is on the same way: against the same floors.
    pub fn small(&self, half: f32) -> Vec3 {
        self.at + self.lean * (HALF_PIANO - half)
    }
}

/// A path with its times.
#[derive(Clone, Debug)]
pub struct Path {
    knots: Vec<Knot>,
    times: Vec<f32>,
    turning: Vec<(Vec3, Vec3)>,
}

impl Path {
    /// The path that ends at `end`.
    pub fn new(end: End) -> Self {
        let mut knots = START.to_vec();
        match end {
            End::Bed => knots.extend(BED),
            End::Cloud => knots.extend(THROUGH.iter().chain(&CLOUD)),
            End::Band => knots.extend(THROUGH.iter().chain(&ROUND).chain(&BAND)),
            End::Safe => knots.extend(THROUGH.iter().chain(&ROUND).chain(&SAFE)),
        }
        let mut times = vec![0.0];
        let mut now = 0.0;
        for pair in knots.windows(2) {
            // As long as it takes at the mean of both speeds, which is what a steady pull gives.
            let far = pair[0].at.distance(pair[1].at);
            let mean = (pair[0].out.length() + pair[1].into.length()) * 0.5;
            now += (far * 1.02 / mean.max(0.2)).clamp(0.05, 1.6);
            times.push(now);
        }
        // How fast it turns at every knot: evenly through, anew after a hit.
        let turning = (0..knots.len())
            .map(|i| {
                let rate = |a: usize, b: usize| {
                    (knots[b].turn - knots[a].turn) / (times[b] - times[a]).max(1e-3)
                };
                let last = knots.len() - 1;
                let before = if i > 0 { rate(i - 1, i) } else { Vec3::ZERO };
                let after = if i < last { rate(i, i + 1) } else { Vec3::ZERO };
                if i == 0 || i == last {
                    (Vec3::ZERO, Vec3::ZERO)
                } else if knots[i].hit == Hit::No {
                    let both = (before + after) * 0.5;
                    (both, both)
                } else {
                    (before, after)
                }
            })
            .collect();
        Self {
            knots,
            times,
            turning,
        }
    }

    /// How long it takes.
    pub fn seconds(&self) -> f32 {
        self.times.last().copied().unwrap_or_default()
    }

    /// Where it is `t` seconds after it was let go.
    pub fn at(&self, t: f32) -> Sample {
        let last = self.knots.len() - 2;
        let i = (self.times.partition_point(|time| *time <= t).max(1) - 1).min(last);
        let (a, b) = (&self.knots[i], &self.knots[i + 1]);
        let span = self.times[i + 1] - self.times[i];
        let k = ((t - self.times[i]) / span).clamp(0.0, 1.0);
        let turn = hermite(
            (a.turn, self.turning[i].1 * span),
            (b.turn, self.turning[i + 1].0 * span),
            k,
        )
        .0;
        let (at, speed) = hermite((a.at, a.out * span), (b.at, b.into * span), k);
        Sample {
            at,
            turn: turned(turn),
            speed: speed / span,
            lean: a.lean.lerp(b.lean, smooth(k)),
        }
    }

    /// What it hits after `from` seconds and not after `to`.
    pub fn hits(&self, from: f32, to: f32) -> impl Iterator<Item = (Hit, Sample)> + '_ {
        (self.knots.iter().zip(&self.times))
            .filter(move |(knot, time)| knot.hit != Hit::No && **time > from && **time <= to)
            .map(|(knot, time)| {
                let there = Sample {
                    at: knot.at,
                    speed: knot.into,
                    lean: knot.lean,
                    ..self.at(*time)
                };
                (knot.hit, there)
            })
    }
}

/// The orientation of a piano that has turned by `degrees`.
pub fn turned(degrees: Vec3) -> Quat {
    let r = degrees * (std::f32::consts::PI / 180.0);
    Quat::from_rotation_z(r.x) * Quat::from_rotation_y(r.y) * Quat::from_rotation_x(r.z)
}

/// A curve from `a` to `b`, each a value and how fast it changes there, and how fast it changes.
pub fn hermite(a: (Vec3, Vec3), b: (Vec3, Vec3), k: f32) -> (Vec3, Vec3) {
    let (k2, k3) = (k * k, k * k * k);
    let value = a.0 * (2.0 * k3 - 3.0 * k2 + 1.0)
        + a.1 * (k3 - 2.0 * k2 + k)
        + b.0 * (3.0 * k2 - 2.0 * k3)
        + b.1 * (k3 - k2);
    let rate = (a.0 - b.0) * (6.0 * k2 - 6.0 * k)
        + a.1 * (3.0 * k2 - 4.0 * k + 1.0)
        + b.1 * (3.0 * k2 - 2.0 * k);
    (value, rate)
}

/// An even start and an even end.
pub fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Seconds into the path at which something small that was let go joins it.
pub const JOIN: f32 = 1.25;

/// Where the guest at `end` holds up what they caught.
pub fn caught(end: End) -> Vec3 {
    match end {
        End::Bed => Cell::Bed.at(-0.25, 1.35, 1.45),
        End::Cloud => Vec3::new(4.35, 13.05, -5.6),
        End::Band => Cell::Band.at(-1.18, 1.62, 1.1),
        End::Safe => Vec3::new(-1.52, 1.75, -5.35),
    }
}
