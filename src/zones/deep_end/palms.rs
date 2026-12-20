//! The palms in the tubs: lush in 1988, dead stalks with a few brown leaves today.

use relic::prelude::*;

use super::HALL_X;
use super::dress::{STILL, TUB, TUBS};
use super::kit::Sheet;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;

/// The palms: a dozen arching fronds each in 1988, and a few brown ones that have come down.
pub(super) fn palms(scene: &mut Scene, stuff: &Stuff, alive: bool) -> Vec<NodeId> {
    let (mut stalks, mut leaves) = (Parts::new(), [Sheet::new(), Sheet::new()]);
    for (k, at) in TUBS.iter().enumerate() {
        let root = *at + Vec3::Y * (TUB.1 - 0.05);
        let count = if alive { 13 } else { 5 };
        for j in 0..count {
            let h = |s: f32| {
                (((k * 31 + j) as f32 * 12.9898 + s * 78.233).sin() * 43_758.547)
                    .fract()
                    .abs()
            };
            let a = j as f32 * 2.399 + k as f32;
            // A wall behind it keeps the fronds in the room.
            let mut out = Vec3::new(a.cos(), 0.0, a.sin());
            let wall = (*at).with_y(0.0) - Vec3::new(0.0, 0.0, -3.2);
            let away = -wall.normalize_or(Vec3::Z);
            if out.dot(away) < 0.0 {
                out -= away * (1.55 * out.dot(away));
            }
            let up = if alive {
                1.05 + 0.75 * h(1.0)
            } else {
                0.5 + 0.5 * h(1.0)
            };
            let far = if alive {
                0.45 + 0.4 * h(2.0)
            } else {
                0.42 + 0.25 * h(2.0)
            };
            let fall = if alive {
                0.55 + 0.35 * h(3.0)
            } else {
                1.5 + 0.35 * h(3.0)
            };
            let stem = |t: f32| {
                let y = up * (1.75 * t - fall * t * t * t);
                let p = root + out * (0.05 + far * (0.25 * t + 1.05 * t * t)) + Vec3::Y * y;
                p.with_y(p.y.max(0.02))
            };
            let line: Vec<Vec3> = (0..=3).map(|i| stem(i as f32 / 3.0)).collect();
            stalks.bent(&line, if alive { 0.0062 } else { 0.005 }, 4);
            let side = Vec3::Y.cross(out).normalize_or(Vec3::X);
            let pairs = if alive { 17 } else { 11 };
            for i in 0..pairs {
                let t = 0.3 + 0.7 * i as f32 / pairs as f32;
                let way = (stem((t + 0.02).min(1.0)) - stem(t - 0.02)).normalize_or(Vec3::Y);
                let long =
                    (if alive { 0.34 } else { 0.2 }) * (1.0 - (2.0 * t - 1.15).powi(2) * 0.8);
                for s in [-1.0_f32, 1.0] {
                    if !alive && h(i as f32 * 3.1 + s) > 0.62 {
                        continue;
                    }
                    let tip_fall = if alive { 0.10 + 0.22 * t } else { 0.7 };
                    let dir = (way * 0.75 + side * s - Vec3::Y * tip_fall).normalize_or(side);
                    let across = way.cross(dir).cross(dir).normalize_or(way);
                    let n = dir.cross(across).normalize_or(Vec3::Y);
                    let n = if n.y < 0.0 { -n } else { n };
                    let base = stem(t);
                    leaves[j % 2].grid(1, 3, |x, y| {
                        let v = y as f32 / 3.0;
                        let wide = 0.013 * (4.0 * v * (1.0 - v) + 0.12);
                        let droop = Vec3::Y * (long * 0.35 * v * v * (1.0 + tip_fall));
                        let w = (x as f32 * 2.0 - 1.0) * wide;
                        let p = base + dir * (long * v) + across * w - droop;
                        (
                            p.with_x(p.x.clamp(0.02 - HALL_X, HALL_X - 0.02)),
                            n,
                            Vec2::new(x as f32 * 0.03, v * long),
                        )
                    });
                }
            }
        }
    }
    let colours = if alive {
        [0x4f9a3c, 0x2f7a36]
    } else {
        [0x7d6238, 0x5d4728]
    };
    let mut nodes = vec![stalks.spawn(
        scene,
        stuff.matt(if alive { 0x6f9a45 } else { 0x6b5230 }),
        "palm-stalks",
        STILL,
    )];
    for (sheet, colour) in leaves.into_iter().zip(colours) {
        for mesh in sheet.finish() {
            let mut parts = Parts::new();
            parts.add(&mesh, Mat4::IDENTITY);
            let leaf = stuff
                .matt(colour)
                .with_double_sided(true)
                .with_roughness(if alive { 0.5 } else { 0.9 })
                .with_translucency(if alive { 0.4 } else { 0.1 }, colour);
            nodes.push(parts.spawn(scene, leaf, "palm", STILL));
        }
    }
    nodes
}
