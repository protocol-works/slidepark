//! An arched window leaded with coloured glass, as the ride has them round its tunnel (`links/late/passage.rs`): the
//! same bars, the same panes in the same colours. Here it is in two pieces that meet where the arch begins, so that one
//! mesh fits the narrow openings of the shed and the wide bays of the tunnel: the head is only made larger, and the body
//! is stretched as well.

use std::f32::consts::PI;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::state::ease;
use crate::interact::kit::Parts;

/// Half as wide as it is, and half as high; the arch is half round and begins so far over the middle.
pub const HALF: Vec2 = Vec2::new(2.10, 2.60);
pub const SPRING: f32 = HALF.y - HALF.x;
/// How far the bays of the tunnel are from its middle, how many stand round it, and how far from one row to the next.
pub const ROUND: f32 = 6.0;
pub const FOLDS: usize = 8;
pub const APART: f32 = 5.6;
/// How high the body is, from the foot to where the arch begins.
pub const BODY: f32 = HALF.y + SPRING;
/// How many leaves of glass there are round each.
pub const LEAVES: usize = 22;

/// The arch of a window and its two sides, from the foot on the left over the top to the foot on the right, `off` metres
/// outside its edge, from where the arch begins.
pub fn arch(off: f32, steps: u32) -> Vec<Vec2> {
    let wide = HALF.x + off;
    let mut points = vec![Vec2::new(-wide, -BODY)];
    for k in 0..=steps {
        points.push(Vec2::from_angle(PI * (1.0 - k as f32 / steps as f32)) * wide);
    }
    points.push(Vec2::new(wide, -BODY));
    points
}

/// The bars of the head and of the body.
pub fn iron() -> [Parts; 2] {
    let (mut head, mut body) = (Parts::new(), Parts::new());
    for (off, z, thick) in [(0.05, 0.0, 0.085), (-0.05, 0.06, 0.035)] {
        let round = arch(off, 24);
        for (i, pair) in round.windows(2).enumerate() {
            let part = if i == 0 || i + 2 == round.len() { &mut body } else { &mut head };
            part.rod(pair[0].extend(z), pair[1].extend(z), thick, 6);
        }
    }
    let mut across = |y: f32, more: f32, thick: f32| {
        body.rod(Vec3::new(-HALF.x - more, y, 0.0), Vec3::new(HALF.x + more, y, 0.0), thick, 6);
    };
    across(-BODY, 0.1, 0.085);
    for y in [-1.57 - SPRING, -0.53 - SPRING, 0.0] {
        across(y, 0.0, 0.032);
    }
    for x in [-0.70_f32, 0.70] {
        body.rod(Vec3::new(x, -BODY, 0.0), Vec3::new(x, 0.0, 0.0), 0.032, 6);
    }
    let on = |turn: f32, r: f32| (Vec2::from_angle(PI * turn) * r).extend(0.0);
    for k in 1..6 {
        head.rod(on(k as f32 / 6.0, 0.62), on(k as f32 / 6.0, HALF.x), 0.028, 5);
    }
    for k in 0..12 {
        head.rod(on(k as f32 / 12.0, 0.62), on((k + 1) as f32 / 12.0, 0.62), 0.032, 5);
    }
    [head, body]
}

/// What holds a window in the tunnel, round the middle of its bay: a rib at either side, and one across.
pub fn ribs() -> Parts {
    let half = PI / FOLDS as f32;
    let side = ROUND * half.tan();
    let mut iron = Parts::new();
    for x in [-side, side] {
        // To the middle of the next bay, which is nearer than its corners.
        let to = Vec3::new(x * half.cos(), APART * 0.5 + 0.22, ROUND * (1.0 - half.cos()) - 0.05);
        iron.rod(Vec3::new(x, -APART * 0.5, -0.05), to, 0.055, 6);
    }
    iron.rod(Vec3::new(-side, -APART * 0.5, -0.05), Vec3::new(side, -APART * 0.5, -0.05), 0.10, 7);
    iron
}

/// The panes of the head and of the body, with their part of [`leaded`].
pub fn panes() -> [Parts; 2] {
    [(0.0, HALF.x), (-BODY, 0.0)].map(|(low, high)| {
        let mut pane = Parts::new();
        pane.sheet(1, 1, |u, v| {
            let (x, y) = (HALF.x * (2.0 * u - 1.0), low + (high - low) * v);
            (Vec3::new(x, y, 0.0), [u, (HALF.x - y) / (2.0 * HALF.y)])
        });
        pane
    })
}

/// Where the leaves round it are and how each stands, in metres from where the arch begins: two and two, as they grow on
/// a stem.
pub fn leaves(seed: u32) -> impl Iterator<Item = Mat4> {
    let outline = arch(0.36, 24);
    let total: f32 = outline.windows(2).map(|p| p[0].distance(p[1])).sum();
    (0..LEAVES).map(move |k| {
        let roll = |salt: u32| crate::vision::chance(seed * 64 + k as u32 * 7 + salt) - 0.5;
        let mut left = total * (k as f32 + 0.5) / LEAVES as f32;
        let mut place = (outline[0], Vec2::Y);
        for pair in outline.windows(2) {
            let long = pair[0].distance(pair[1]);
            place = (
                pair[0].lerp(pair[1], (left / long).clamp(0.0, 1.0)),
                (pair[1] - pair[0]).normalize_or(Vec2::Y),
            );
            if left <= long {
                break;
            }
            left -= long;
        }
        let (at, way) = place;
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let grows = Vec2::from_angle(side * (0.62 + 0.3 * roll(1))).rotate(way);
        let long = 0.80 + 0.22 * roll(2);
        let up = grows.extend(0.30 * roll(3)).normalize();
        let across = up.cross(Vec3::Z).normalize_or(Vec3::X);
        let wide = long * 0.56;
        Mat4::from_cols(
            (across * wide).extend(0.0),
            (up * long).extend(0.0),
            (across.cross(up) * wide).extend(0.0),
            (at.extend(0.10) + up * (long * 0.42)).extend(1.0),
        )
    })
}

/// The colours of the glass, linear.
const POTS: [[f32; 3]; 6] = [
    [0.86, 0.10, 0.13],
    [0.95, 0.46, 0.07],
    [0.06, 0.58, 0.48],
    [0.13, 0.25, 0.92],
    [0.52, 0.12, 0.78],
    [0.92, 0.22, 0.52],
];

/// Smooth noise from `0.0` to `1.0` with features about one unit across.
fn noise(x: f32, y: f32, salt: i32) -> f32 {
    let (i, j) = (x.floor(), y.floor());
    let (u, v) = (ease(x - i), ease(y - j));
    let at = |a: i32, b: i32| hash(i as i32 + a + (j as i32 + b) * 613, salt);
    let (low, high) = (at(0, 0) + (at(1, 0) - at(0, 0)) * u, at(0, 1) + (at(1, 1) - at(0, 1)) * u);
    low + (high - low) * v
}

/// The panes of a whole window: a border of small ones, a fan in the arch, and below it lozenges, some of which are clear
/// or long gone, so that the night looks in.
pub fn leaded() -> Texture2D {
    const WIDE: u32 = 640;
    const HIGH: u32 = 800;
    // How far `v` is from the nearest of the lines that are `every` metres apart, and between which it is.
    let line = |v: f32, every: f32| {
        let k = v / every;
        ((k - k.round()).abs() * every, k.floor())
    };
    let mut texels = Vec::with_capacity((WIDE * HIGH * 4) as usize);
    for y in 0..HIGH {
        for x in 0..WIDE {
            let p = Vec2::new(
                ((x as f32 + 0.5) / WIDE as f32 * 2.0 - 1.0) * HALF.x,
                HALF.x - (y as f32 + 0.5) / HIGH as f32 * 2.0 * HALF.y,
            );
            // How far inside the edge it is, and how far round it.
            let (within, run) = if p.y > 0.0 {
                (HALF.x - p.length(), p.y.atan2(p.x) * HALF.x)
            } else {
                let (side, foot) = (HALF.x - p.x.abs(), p.y + BODY);
                if foot < side { (foot, p.x + 20.0) } else { (side, (p.y + SPRING) * p.x.signum() + 40.0) }
            };
            // The nearest lead, the number of the pane, and its pot, if it is not a clear one.
            let (lead, pane, pot) = if within < 0.0 {
                (0.0, 0.0, None)
            } else if within < 0.26 {
                let (cut, nth) = line(run, 0.38);
                let pot = usize::from((nth as i32).rem_euclid(2) == 0);
                (cut.min(0.26 - within).min(within), nth + 400.0, Some(pot))
            } else if p.y > 0.0 {
                fan(p)
            } else {
                // Lozenges, 0.42 wide and 0.62 high.
                let up = p.y + SPRING;
                let ((a, i), (b, j)) = (line(p.x / 0.42 + up / 0.62, 1.0), line(p.x / 0.42 - up / 0.62, 1.0));
                let nth = i * 17.0 + j * 41.0 + 3000.0;
                let pot = (hash(nth as i32, 731) >= 0.46).then(|| (hash(nth as i32, 732) * 5.99) as usize);
                ((a.min(b) * 0.35).min(within - 0.26), nth, pot)
            };
            let roll = |salt: i32| hash(pane.abs() as i32, 740 + salt);
            let leaded = ease((0.020 - lead) / 0.008);
            let wave = noise(p.x * 7.0 + pane, p.y * 3.0, 750) * 0.6 + noise(p.x * 21.0, p.y * 9.0 + pane, 751) * 0.4;
            let glass = pot.map_or([0.015, 0.018, 0.045], |pot| {
                let light = (0.40 + 0.60 * roll(1)) * (0.62 + 0.66 * wave) * (0.55 + 0.45 * ease(lead / 0.10));
                POTS[pot].map(|c| (c + 0.10 * roll(2)) * light)
            });
            let there = if within < 0.0 {
                0.0
            } else if pot.is_some() {
                1.0
            } else {
                leaded
            };
            for c in glass {
                let value = (c * (1.0 - leaded) + 0.006 * leaded).clamp(0.0, 1.0);
                texels.push((value.powf(1.0 / 2.2) * 255.0) as u8);
            }
            texels.push((there * 255.0) as u8);
        }
    }
    Texture2D::from_rgba8(WIDE, HIGH, texels)
}

/// What is at `p` in the fan: how far the nearest lead is, the number of the pane, and its pot.
fn fan(p: Vec2) -> (f32, f32, Option<usize>) {
    let r = p.length();
    let part = p.y.atan2(p.x) / PI * 12.0;
    let cut = (part - part.round()).abs() / 12.0 * PI * r;
    let nth = part.floor();
    if r < 0.62 {
        return ((0.62 - r).min(cut + 0.02), nth + 900.0, Some(1));
    }
    // Petals: a round end in each part.
    let across = (part - nth) * 2.0 - 1.0;
    let reach = 0.92 + 0.62 * (1.0 - across * across).max(0.0).sqrt();
    let edge = (r - reach).abs() * 0.8;
    let (far, pot) = if r < reach {
        (0.0, [5, 4, 0, 5, 3, 4][nth as usize % 6])
    } else {
        (40.0, [3, 2][nth as usize % 2])
    };
    (cut.min(edge), nth + 500.0 + far, Some(pot))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_two_pieces_meet_where_the_arch_begins() {
        let heights = |part: Parts| {
            let mesh = part.mesh();
            let all = mesh.vertices.iter().map(|v| v.pos[1]);
            all.fold((f32::MAX, f32::MIN), |(low, high), y| (low.min(y), high.max(y)))
        };
        let [head, body] = panes().map(heights);
        assert_eq!((head.0, body.1), (0.0, 0.0));
        assert!((head.1 - body.0 - 2.0 * HALF.y).abs() < 1e-4);
    }

    #[test]
    fn some_panes_are_clear_and_most_are_not() {
        let picture = leaded();
        let clear = picture.rgba().as_chunks::<4>().0.iter().filter(|texel| texel[3] < 128).count();
        let share = clear as f32 / (640.0 * 800.0);
        assert!((0.12..0.55).contains(&share), "{share}");
    }
}
