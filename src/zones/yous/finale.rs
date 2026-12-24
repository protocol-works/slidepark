//! The end: everybody the player has been goes back to their cabin, comes out again hand in hand, and
//! goes round all the walls in one long line, over the bridge and down the drain.

use relic::prelude::*;

use super::plan::Side;

/// Seconds everybody takes to go back to where they began, all of them at the same time.
pub const RETURNS: f32 = 3.0;
/// How fast they go round, and how far apart.
const PACE: f32 = 5.0;
const SPACING: f32 = 1.2;
/// So many go round, however few attempts it took.
pub const AT_LAST: usize = 108;
/// The green ones go beside the pink ones, both so far from the middle of the way.
const ABREAST: f32 = 0.62;

/// The way of the pink ones: a place in the room and which way is up there.
const WAY: [([f32; 3], [f32; 3]); 34] = [
    ([-4.1, -8.5, 11.4], [0.0, 1.0, 0.0]),
    ([-4.0, -8.5, 9.0], [0.0, 1.0, 0.0]),
    ([0.4, -8.5, 6.4], [0.0, 1.0, 0.0]),
    ([5.6, -8.5, 5.4], [0.0, 1.0, 0.0]),
    ([7.9, -8.1, 3.4], [-0.6, 0.8, 0.0]),
    ([8.5, -6.4, 0.5], [-1.0, 0.0, 0.0]),
    ([8.5, -4.2, -5.0], [-1.0, 0.0, 0.0]),
    ([8.5, -3.2, -10.2], [-1.0, 0.0, 0.0]),
    ([7.6, -2.8, -11.8], [-0.7, 0.0, 0.7]),
    ([4.0, -2.0, -12.0], [0.0, 0.0, 1.0]),
    ([0.0, 0.0, -12.0], [0.0, 0.0, 1.0]),
    ([-4.0, 2.3, -12.0], [0.0, 0.0, 1.0]),
    ([-7.5, 3.1, -11.8], [0.7, 0.0, 0.7]),
    ([-8.5, 3.4, -10.0], [1.0, 0.0, 0.0]),
    ([-8.5, 3.8, -4.0], [1.0, 0.0, 0.0]),
    ([-8.5, 4.2, 4.0], [1.0, 0.0, 0.0]),
    ([-8.5, 4.4, 10.0], [1.0, 0.0, 0.0]),
    ([-7.5, 4.5, 11.8], [0.7, 0.0, -0.7]),
    ([-3.0, 4.6, 12.0], [0.0, 0.0, -1.0]),
    ([3.0, 5.0, 12.0], [0.0, 0.0, -1.0]),
    ([7.6, 5.4, 11.8], [-0.7, 0.0, -0.7]),
    ([8.5, 5.8, 10.0], [-1.0, 0.0, 0.0]),
    ([8.5, 6.6, 4.0], [-1.0, 0.0, 0.0]),
    ([8.5, 7.4, -2.0], [-1.0, 0.0, 0.0]),
    ([7.9, 8.3, -6.0], [-0.6, -0.8, 0.0]),
    ([5.6, 8.5, -8.6], [0.0, -1.0, 0.0]),
    ([0.0, 8.5, -9.4], [0.0, -1.0, 0.0]),
    ([-6.4, 8.5, -8.0], [0.0, -1.0, 0.0]),
    ([-7.7, 8.5, 0.0], [0.0, -1.0, 0.0]),
    ([-6.0, 8.5, 7.8], [0.0, -1.0, 0.0]),
    ([-1.4, 8.5, 8.2], [0.0, -1.0, 0.0]),
    ([0.0, 8.5, 6.4], [0.0, -1.0, 0.0]),
    ([0.0, 8.5, 2.6], [0.0, -1.0, 0.0]),
    ([0.0, 11.0, 0.0], [0.0, -1.0, 0.0]),
];
/// How the green ones and the blue ones come to it, and where they join it.
const GREEN: [([f32; 3], [f32; 3]); 4] = [
    ([-8.5, -5.6, 11.4], [1.0, 0.0, 0.0]),
    ([-8.5, -5.4, 9.0], [1.0, 0.0, 0.0]),
    ([-8.5, -1.0, 5.4], [1.0, 0.0, 0.0]),
    ([-8.5, 3.2, 5.4], [1.0, 0.0, 0.0]),
];
const GREEN_JOINS: usize = 16;
const BLUE: [([f32; 3], [f32; 3]); 2] = [
    ([-5.6, 8.5, 11.4], [0.0, -1.0, 0.0]),
    ([-5.2, 8.5, 8.8], [0.0, -1.0, 0.0]),
];
const BLUE_JOINS: usize = 30;

/// Where somebody is on the way, and how they stand there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub at: Vec3,
    pub up: Vec3,
    /// The way they go.
    pub ahead: Vec3,
}

/// One way through the room, a place every few centimetres.
#[derive(Clone, Debug)]
pub struct Path {
    spots: Vec<(Vec3, Vec3)>,
    /// How far along each of them is.
    along: Vec<f32>,
}

/// Places between two corners of the way.
const FINE: usize = 12;

impl Path {
    /// The way of `side`.
    pub fn of(side: Side) -> Self {
        let (first, rest): (&[_], &[_]) = match side {
            Side::Pink => (&[], &WAY),
            Side::Green => (&GREEN, &WAY[GREEN_JOINS..]),
            Side::Blue => (&BLUE, &WAY[BLUE_JOINS..]),
        };
        let corners: Vec<(Vec3, Vec3)> = (first.iter().chain(rest))
            .map(|(at, up)| (Vec3::from_array(*at), Vec3::from_array(*up)))
            .collect();
        let last = corners.len() - 1;
        let beside = match side {
            Side::Pink => -ABREAST,
            Side::Green => ABREAST,
            Side::Blue => 0.0,
        };
        let (mut spots, mut along) = (Vec::new(), Vec::new());
        let mut far = 0.0;
        for i in 0..=last * FINE {
            let (from, part) = (i / FINE, (i % FINE) as f32 / FINE as f32);
            let corner = |k: usize| corners[k.min(last)].0;
            let at = bend(
                [
                    corner(from.saturating_sub(1)),
                    corner(from),
                    corner(from + 1),
                    corner(from + 2),
                ],
                part,
            );
            let up = corners[from]
                .1
                .lerp(corners[(from + 1).min(last)].1, part)
                .normalize_or(Vec3::Y);
            spots.push((at, up));
        }
        // Whoever goes beside others takes the same bends.
        let middle: Vec<Vec3> = spots.iter().map(|(at, _)| *at).collect();
        for (i, (at, up)) in spots.iter_mut().enumerate() {
            let to = middle[(i + 3).min(middle.len() - 1)] - middle[i.saturating_sub(3)];
            *at += to.cross(*up).normalize_or_zero() * beside;
        }
        for (i, (at, _)) in spots.iter().enumerate() {
            if i > 0 {
                far += at.distance(spots[i - 1].0);
            }
            along.push(far);
        }
        Self { spots, along }
    }

    /// How long it is.
    pub fn length(&self) -> f32 {
        self.along.last().copied().unwrap_or_default()
    }

    /// Whoever has gone `far`, or `None` before the beginning and after the end.
    pub fn at(&self, far: f32) -> Option<Stands> {
        if far < 0.0 || far >= self.length() {
            return None;
        }
        let next = self.along.partition_point(|a| *a <= far).max(1);
        let ((a, up), (b, to)) = (*self.spots.get(next - 1)?, *self.spots.get(next)?);
        let part =
            (far - self.along[next - 1]) / (self.along[next] - self.along[next - 1]).max(1e-5);
        let up = up.lerp(to, part).normalize_or(Vec3::Y);
        let ahead = (b - a).normalize_or(Vec3::Z);
        Some(Stands {
            at: a.lerp(b, part),
            up,
            ahead: (ahead - up * ahead.dot(up)).normalize_or(up.any_orthonormal_vector()),
        })
    }
}

/// A smooth curve through four places, `k` of the way from the second to the third.
fn bend([a, b, c, d]: [Vec3; 4], k: f32) -> Vec3 {
    let (k2, k3) = (k * k, k * k * k);
    (b * 2.0
        + (c - a) * k
        + (a * 2.0 - b * 5.0 + c * 4.0 - d) * k2
        + (b * 3.0 - a - c * 3.0 + d) * k3)
        * 0.5
}

/// The ways of all three.
pub struct Round([Path; 3]);

impl Round {
    pub fn new() -> Self {
        Self(Side::ALL.map(Path::of))
    }

    /// Where the `k`th of `side` to come out is, `t` seconds after the iris opened. Whoever has gone down
    /// the drain comes out of the cabin again.
    pub fn at(&self, side: Side, k: usize, t: f32) -> Option<Stands> {
        let path = &self.0[side as usize];
        let far = (t - RETURNS) * PACE - k as f32 * SPACING;
        let round = path.length().max(AT_LAST as f32 / 3.0 * SPACING) + SPACING;
        path.at(if far > round { far % round } else { far })
    }
}
