//! The two straps she wears on the way to Phase Two: webbing pulled tight round her with a
//! ratchet, which lies on the folds of her throat and bridges the grooves between them.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::shape::flesh;
use crate::interact::kit::Parts;
use crate::zones::whale::body::LENGTH;

/// Their own ranges of `u`, by which the shader knows webbing, its loose ends and steel.
const WEBBING: f32 = 6.0;
const LOOSE: f32 = 7.0;
const STEEL: f32 = 8.0;
/// Half the width of the webbing and its thickness, metres.
const HALF: f32 = 0.085;
const THICK: f32 = 0.016;

/// The outline of her at station `at` as a cord pulled tight round it would lie, anticlockwise.
fn taut(at: f32, bites: &[f32]) -> Vec<Vec2> {
    let mut points: Vec<Vec2> = (0..720)
        .map(|k| flesh(at, k as f32 / 720.0 * TAU, bites).truncate())
        .collect();
    points.sort_by(|a, b| a.x.total_cmp(&b.x).then(a.y.total_cmp(&b.y)));
    let chain = |points: &mut dyn Iterator<Item = Vec2>| {
        let mut out: Vec<Vec2> = Vec::new();
        for p in points {
            while let [.., a, b] = out[..] {
                if (b - a).perp_dot(p - b) > 0.0 {
                    break;
                }
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut hull = chain(&mut points.iter().copied());
    hull.extend(chain(&mut points.iter().rev().copied()));
    hull
}

/// Where the cord lies `a` radians round from her back, and which way is out there.
fn on(hull: &[Vec2], a: f32) -> (Vec2, Vec2) {
    let way = Vec2::new(a.sin(), a.cos());
    let middle = Vec2::new(0.0, -0.12);
    let hit = |way: Vec2| {
        (0..hull.len())
            .filter_map(|i| {
                let (p, q) = (hull[i] - middle, hull[(i + 1) % hull.len()] - middle);
                let along = q - p;
                let det = way.perp_dot(along);
                let reach = p.perp_dot(along) / det;
                let share = p.perp_dot(way) / det;
                (det.abs() > 1e-9 && reach > 0.0 && (-1e-4..=1.0001).contains(&share))
                    .then_some(middle + way * reach)
            })
            .next()
            .unwrap_or(middle + way)
    };
    let beside = |d: f32| hit(Vec2::from_angle(d).rotate(way));
    let round = beside(-0.03) - beside(0.03);
    let out = Vec2::new(-round.y, round.x).normalize_or(way);
    (hit(way), if out.dot(way) < 0.0 { -out } else { out })
}

/// The strap at `at` with its ratchet and its loose end.
pub(super) fn strap(at: f32, bites: &[f32]) -> MeshData {
    const ROUND: u32 = 112;
    let hull = taut(at, bites);
    let z = (at - 0.5) * LENGTH;
    let mut band = MeshData::new(Vec::new(), Vec::new());
    // Across it: up one edge, over the top with its corners taken off, and down the other.
    let across = [
        (-1.0, -0.6, -1.0, 0.0),
        (-1.0, 0.55, -0.8, 0.6),
        (-0.88, 1.0, -0.2, 1.0),
        (0.88, 1.0, 0.2, 1.0),
        (1.0, 0.55, 0.8, 0.6),
        (1.0, -0.6, 1.0, 0.0),
    ];
    let cells = across.len() as u32 - 1;
    for i in 0..=ROUND {
        let a = i as f32 / ROUND as f32 * TAU;
        let (p, out) = on(&hull, a);
        // It was never put on quite straight.
        let skew = 0.07 * (a + at * 40.0).sin();
        for (w, h, nz, n) in across {
            let p = p + out * (0.006 + h * THICK);
            let normal = (out * n).extend(nz).normalize();
            let uv = [WEBBING + 0.45 + 0.45 * w, a * 0.35];
            band.vertices.push(Vertex::new(
                [p.x, p.y, z + skew + w * HALF],
                normal.to_array(),
                uv,
            ));
        }
    }
    for i in 0..ROUND {
        for k in 0..cells {
            let a = i * (cells + 1) + k;
            let (b, c, d) = (a + 1, a + cells + 1, a + cells + 2);
            band.indices.extend([a, b, c, b, d, c].map(|k| k as u16));
        }
    }
    super::shape::facing_out(&mut band);

    let mut all = Parts::new();
    all.add(&band, Mat4::IDENTITY);
    for side in [1.0_f32, -1.0] {
        // On the flank, where somebody on the ground could reach it.
        let a = if side > 0.0 { 1.36 } else { TAU - 1.52 };
        let (p, out) = on(&hull, a);
        let skew = 0.07 * (a + at * 40.0).sin();
        let down = Vec2::new(-out.y, out.x) * -side;
        let axes = relic::glam::Mat3::from_cols(
            Vec3::Z,
            down.extend(0.0),
            Vec3::Z.cross(down.extend(0.0)),
        );
        let turn = Quat::from_mat3(&axes);
        let seat = p.extend(z + skew);
        let out = out.extend(0.0);
        let mut steel = Parts::new();
        let place = |x: f32, y: f32, h: f32| seat + turn * Vec3::new(x, y, 0.0) + out * h;
        for x in [-0.105_f32, 0.105] {
            // The two cheeks, and the lever folded back over them.
            steel.block(
                Vec3::new(0.014, 0.36, 0.085),
                0.006,
                place(x, 0.0, 0.052),
                turn,
            );
            steel.block(
                Vec3::new(0.014, 0.40, 0.050),
                0.006,
                place(x * 0.80, 0.055, 0.105),
                turn,
            );
        }
        for (y, h, r) in [
            (-0.13_f32, 0.055_f32, 0.020_f32),
            (0.03, 0.070, 0.034),
            (0.14, 0.045, 0.018),
            (0.245, 0.108, 0.024),
        ] {
            steel.rod(place(-0.115, y, h), place(0.115, y, h), r, 10);
        }
        all.add(
            &super::recoded(steel.mesh(), |_| [STEEL, 0.5]),
            Mat4::IDENTITY,
        );
        // What was left over after pulling, which the water lays back along her.
        let mut tail = Parts::new();
        let long = if side > 0.0 { 0.75 } else { 0.5 };
        let points: Vec<Vec3> = (0..=14)
            .map(|k| {
                let t = k as f32 / 14.0;
                let down = 0.14 + 0.52 * (t * PI * 0.5).sin();
                place(0.0, down, 0.030 + 0.22 * t.sqrt()) + Vec3::Z * (long * t.powi(2))
            })
            .collect();
        tail.strap(
            &points,
            out.cross(Vec3::Z).lerp(Vec3::Z, 0.75),
            HALF * 1.5,
            0.010,
        );
        all.add(
            &super::recoded(tail.mesh(), |[u, v]| {
                [LOOSE + 0.45 * v / (HALF * 1.5), u * 0.25]
            }),
            Mat4::IDENTITY,
        );
    }
    all.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The webbing lies on her: never under her skin, and never more than a groove away from it.
    #[test]
    fn the_straps_lie_tight_on_her() {
        let bites = [0.374, 0.572];
        for at in bites {
            let hull = taut(at, &bites);
            assert!(hull.len() > 30, "{}", hull.len());
            for k in 0..360 {
                let a = k as f32 / 360.0 * TAU;
                let p = flesh(at, a, &bites).truncate();
                let turn = p.x.atan2(p.y + 0.12);
                let (cord, out) = on(&hull, turn);
                let over = (cord - p).dot(out);
                assert!((-0.004..0.09).contains(&over), "{at} {a}: {over}");
            }
        }
    }
}
