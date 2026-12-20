//! The stickers on the whale: the delivery note, `FRAGILE`, which way is up.

use relic::prelude::*;

use super::*;

/// A sticker: where it is, its size in metres, which part of the sheet it shows, how far one
/// corner has come away.
struct Sticker {
    at: (f32, f32),
    size: (f32, f32),
    rect: [f32; 4],
    tilt: f32,
    peel: f32,
}

/// The parts of the sheet of stickers.
pub mod sheets {
    /// The delivery note in its plastic pocket.
    pub const NOTE: [f32; 4] = [0.0, 0.0, 0.5, 0.5];
    /// `FRAGILE`, white on red.
    pub const FRAGILE: [f32; 4] = [0.5, 0.0, 1.0, 0.1875];
    /// Two arrows up.
    pub const THIS_WAY: [f32; 4] = [0.5, 0.1875, 0.75, 0.5];
    /// `LIFT HERE`.
    pub const LIFT: [f32; 4] = [0.75, 0.1875, 1.0, 0.5];
    /// A quality check, signed.
    pub const CHECKED: [f32; 4] = [0.0, 0.5, 0.25, 0.75];
    /// `PART 1 OF 1`.
    pub const PART: [f32; 4] = [0.25, 0.5, 0.75, 0.625];
    /// A strip of parcel tape.
    pub const TAPE: [f32; 4] = [0.25, 0.625, 0.75, 0.75];
}

/// The stickers, bent to the skin they are stuck on.
pub fn stickers() -> Skinned {
    use sheets::{CHECKED, FRAGILE, LIFT, NOTE, PART, TAPE, THIS_WAY};
    let all = [
        Sticker {
            at: (0.268, 1.10),
            size: (0.36, 0.36),
            rect: NOTE,
            tilt: 0.05,
            peel: 0.5,
        },
        Sticker {
            at: (0.262, 5.20),
            size: (0.36, 0.36),
            rect: NOTE,
            tilt: -0.07,
            peel: 0.0,
        },
        Sticker {
            at: (0.690, 1.40),
            size: (0.56, 0.21),
            rect: FRAGILE,
            tilt: 0.10,
            peel: 0.8,
        },
        Sticker {
            at: (0.238, 5.62),
            size: (0.46, 0.17),
            rect: FRAGILE,
            tilt: -0.06,
            peel: 0.2,
        },
        Sticker {
            at: (0.312, 0.95),
            size: (0.24, 0.30),
            rect: THIS_WAY,
            tilt: 0.02,
            peel: 0.0,
        },
        Sticker {
            at: (0.665, 4.85),
            size: (0.24, 0.30),
            rect: THIS_WAY,
            tilt: 0.22,
            peel: 0.3,
        },
        Sticker {
            at: (0.262, 0.42),
            size: (0.22, 0.28),
            rect: LIFT,
            tilt: 0.0,
            peel: 0.0,
        },
        Sticker {
            at: (0.700, 5.80),
            size: (0.20, 0.25),
            rect: LIFT,
            tilt: 0.0,
            peel: 0.0,
        },
        Sticker {
            at: (0.172, 5.75),
            size: (0.16, 0.16),
            rect: CHECKED,
            tilt: 0.3,
            peel: 0.0,
        },
        Sticker {
            at: (0.760, 1.30),
            size: (0.40, 0.10),
            rect: PART,
            tilt: -0.04,
            peel: 0.0,
        },
        Sticker {
            at: (0.315, 5.35),
            size: (0.42, 0.10),
            rect: TAPE,
            tilt: 1.3,
            peel: 0.6,
        },
        Sticker {
            at: (0.640, 0.95),
            size: (0.50, 0.10),
            rect: TAPE,
            tilt: 1.45,
            peel: 0.4,
        },
    ];
    let mut out = Skinned::default();
    for k in all {
        let radius = {
            let p = skin(k.at.0, k.at.1);
            Vec2::new(p.x, p.y).length().max(0.1)
        };
        // Upright on either side: its top towards the back.
        let mirror = if k.at.1 > PI { -1.0 } else { 1.0 };
        let (sin, cos) = k.tilt.sin_cos();
        let point = |u: f32, v: f32| {
            let (x, y) = ((u - 0.5) * k.size.0, (v - 0.5) * k.size.1);
            let (x, y) = (x * cos - y * sin, x * sin + y * cos);
            // Read from outside: its left is the tail end on the right-hand side of the whale.
            let s = k.at.0 - mirror * x / body::LENGTH;
            let a = k.at.1 + mirror * y / radius;
            let far = ((u + (1.0 - v)) - 1.25).max(0.0) / 0.75;
            let lift = 0.0035 + k.peel * 0.10 * far * far;
            let uv = [
                k.rect[0] + (k.rect[2] - k.rect[0]) * u,
                k.rect[1] + (k.rect[3] - k.rect[1]) * v,
            ];
            (skin(s, a) + normal(s, a) * lift, uv)
        };
        let mut mesh = sheet(12, 12, point);
        for v in &mut mesh.vertices {
            // Outward, whichever way the sheet was wound.
            let p = Vec3::from(v.pos);
            let n = Vec3::from(v.normal);
            if n.dot(Vec3::new(p.x, p.y, 0.0)) < 0.0 {
                v.normal = (-n).to_array();
            }
        }
        fix_winding(&mut mesh);
        out.add(mesh, by_place);
    }
    out
}
