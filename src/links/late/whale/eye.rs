//! Her eye as one sees it from a few metres off: a ball as round as a ball is, and the lids it lies
//! between. The ones of `crate::zones::whale::body` are made for a whale a sixth as large.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use crate::links::meshkit::smooth;
use crate::zones::whale::body::{self, LENGTH};

/// How large the ball is and how deep its middle lies under her skin, in her own metres.
pub(super) const BALL: f32 = 0.120;
pub(super) const DEEP: f32 = 0.072;
/// Half the opening between the lids: along her, above the middle and below it.
const OPEN: (f32, f32, f32) = (0.098, 0.064, 0.055);
/// How far the folds round it reach, along her and across.
const FOLDS: (f32, f32) = (0.40, 0.31);

/// How the shader knows the ball: the middle of the range of `u` it has there, and how the front of
/// it lies in that.
pub(super) const MIDDLE: f32 = 2.5;
pub(super) const ACROSS: (f32, f32) = (0.2, 0.4);

/// Metres of her skin round her for each radian at her eye.
pub(super) fn round() -> f32 {
    let (s, a) = body::EYE;
    body::skin(s, a + 0.01).distance(body::skin(s, a - 0.01)) / 0.02
}

/// The ball about its own middle: `+X` back along her, `+Y` down, `+Z` out. Only its front half.
pub(super) fn ball() -> MeshData {
    const RINGS: u16 = 30;
    const ROUND: u16 = 64;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let polar = f32::from(ring) / f32::from(RINGS) * PI * 0.5;
        for turn in 0..=ROUND {
            let a = f32::from(turn) / f32::from(ROUND) * TAU;
            let n = Vec3::new(polar.sin() * a.cos(), polar.sin() * a.sin(), polar.cos());
            mesh.vertices.push(Vertex::new(
                (n * BALL).to_array(),
                n.to_array(),
                [MIDDLE + ACROSS.0 * n.x, 0.5 + ACROSS.1 * n.y],
            ));
        }
    }
    weave(&mut mesh, RINGS, ROUND);
    mesh
}

fn weave(mesh: &mut MeshData, rings: u16, round: u16) {
    let across = round + 1;
    for ring in 0..rings {
        for turn in 0..round {
            let a = ring * across + turn;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
}

/// The lids: up out of the ball, over a thick lip, and down in folds to the skin of her head.
pub(super) fn lids() -> MeshData {
    const RINGS: u16 = 44;
    const ROUND: u16 = 96;
    let metres = round();
    let point = |v: f32, a: f32| {
        let (c, n) = (a.cos(), a.sin());
        let below = smooth(-0.35, 0.35, n);
        let high = OPEN.1 + (OPEN.2 - OPEN.1) * below;
        let k = v.powf(1.5);
        let at = Vec2::new(
            c * (OPEN.0 + (FOLDS.0 - OPEN.0) * k),
            n * (high + (FOLDS.1 - high) * k),
        );
        // Drawn down a little at the front.
        let at = at - Vec2::Y * (0.10 * at.x * (1.0 - k));
        let inner = Vec2::new(c * OPEN.0, n * high);
        let ball = (BALL * BALL - inner.length_squared()).max(0.0).sqrt() - DEEP;
        // A heavy lid above, with two folds in it, and a bag below.
        let heavy = 1.0 - 0.45 * below;
        // They wander, and run out before and behind.
        let wander = v + 0.035 * (3.0 * a + 1.0).sin() + 0.022 * (5.0 * a + 0.4).sin();
        let ridge = |at: f32, wide: f32| (-((wander - at) / wide).powi(2)).exp();
        let runs = 0.25 + 0.75 * n * n;
        let other = 0.35 + 0.65 * (0.5 + 0.5 * (2.0 * a + 2.2).sin());
        let height = (ball - 0.006) * (1.0 - smooth(0.0, 0.85, v))
            + 0.022 * heavy * smooth(0.0, 0.10, v) * (1.0 - smooth(0.16, 0.95, v))
            + 0.0085 * heavy * runs * ridge(0.44, 0.085)
            + 0.0040 * other * ridge(0.62, 0.080)
            - 0.0055 * runs * ridge(0.33, 0.030)
            - 0.0045 * smooth(0.86, 1.0, v);
        let (s, round) = (body::EYE.0 + at.x / LENGTH, body::EYE.1 + at.y / metres);
        (
            body::skin(s, round) + body::normal(s, round) * height,
            body::texel(s, round),
        )
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let out = body::eye(1.0).1;
    for ring in 0..=RINGS {
        let v = f32::from(ring) / f32::from(RINGS);
        for turn in 0..=ROUND {
            let a = f32::from(turn) / f32::from(ROUND) * TAU;
            let (at, uv) = point(v, a);
            const E: f32 = 0.006;
            let along = point((v + E).min(1.0), a).0 - point((v - E).max(0.0), a).0;
            let round = point(v, a + 0.02).0 - point(v, a - 0.02).0;
            let n = along.cross(round).normalize_or(out);
            let n = if n.dot(out) < 0.0 { -n } else { n };
            mesh.vertices
                .push(Vertex::new(at.to_array(), n.to_array(), uv));
        }
    }
    weave(&mut mesh, RINGS, ROUND);
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The lids close round the ball: nowhere can one see past it into her head.
    #[test]
    fn the_ball_fills_the_opening() {
        let (at, out) = body::eye(1.0);
        let middle = at - out * DEEP;
        let lids = lids();
        for v in lids.vertices.iter().take(97) {
            let off = Vec3::from(v.pos).distance(middle);
            assert!((off - BALL).abs() < 0.012, "{off}");
        }
        assert!(ball().vertices.iter().all(|v| v.pos[2] >= -1e-6));
    }
}
