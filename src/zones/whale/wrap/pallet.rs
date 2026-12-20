//! The pallet under the whale and what rides on it: foam, and cardboard under the straps.

use relic::prelude::*;

use super::super::body::{self, Skinned};
use super::super::errand::SEAT;
use super::super::kit::{Eased, Rng, sheet};
use super::super::swim::{self, DROP, PALLET, PALLET_S};
use super::{BELLY_STRAP, Bound, PALLET_STRAPS, by_place, taut};
use crate::interact::kit::Parts;

/// Binds a point to the pallet.
pub(super) fn on_pallet(_: Vec3) -> Bound {
    ([PALLET as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
}

/// The pallet: length along the whale, width across and height, metres.
const PALLET_LONG: f32 = 2.4;
const PALLET_WIDE: f32 = 1.2;
pub(super) const PALLET_HIGH: f32 = 0.144;

/// Where the strap at `s` meets the top edge of the pallet on one side.
pub(super) fn pallet_edge(s: f32, side: f32) -> Vec3 {
    let z = (s - 0.5) * body::LENGTH;
    Vec3::new(side * (PALLET_WIDE * 0.5 + 0.006), swim::bind(PALLET).y, z)
}

/// The pallet itself, its deck's top at its bone.
pub fn pallet() -> MeshData {
    let mut rng = Rng::new(41);
    let mut parts = Parts::new();
    let turned = |yaw: f32| Quat::from_rotation_y(yaw);
    let lay = |parts: &mut Parts, size: Vec3, at: Vec3, yaw: f32| {
        parts.eased(size, 0.004, at, turned(yaw));
    };
    // Deck boards run across the whale, one of them split off short.
    for k in 0..14 {
        let z = (k as f32 - 6.5) * (PALLET_LONG - 0.1) / 13.0;
        let short = if k == 10 { 0.47 } else { 0.0 };
        let wide = if k % 2 == 0 { 0.12 } else { 0.098 };
        let size = Vec3::new(wide, 0.022, PALLET_WIDE - short);
        let at = Vec3::new(short * 0.5, -0.011, z + rng.jitter(0.006));
        lay(
            &mut parts,
            size,
            at,
            std::f32::consts::FRAC_PI_2 + rng.jitter(0.012),
        );
    }
    for x in [-1.0, 0.0, 1.0] {
        let x = x * (PALLET_WIDE * 0.5 - 0.05);
        lay(
            &mut parts,
            Vec3::new(PALLET_LONG, 0.022, 0.1),
            Vec3::new(x, -0.033, 0.0),
            std::f32::consts::FRAC_PI_2,
        );
        lay(
            &mut parts,
            Vec3::new(PALLET_LONG, 0.022, 0.1),
            Vec3::new(x, -0.133, 0.0),
            std::f32::consts::FRAC_PI_2,
        );
        for z in [-1.0, -0.33, 0.33, 1.0] {
            let at = Vec3::new(x, -0.083, z * (PALLET_LONG * 0.5 - 0.07));
            parts.eased(
                Vec3::new(0.1, 0.078, 0.14),
                0.005,
                at,
                turned(rng.jitter(0.03)),
            );
        }
    }
    // The two timbers the length of pipe lies on, with a wedge on either side of it.
    for z in [-0.34_f32, 0.34] {
        let at = SEAT.with_y(0.0) + Vec3::Z * z;
        for (high, wide) in [(0.050, 0.62), (0.138, 0.50)] {
            lay(
                &mut parts,
                Vec3::new(wide, if wide > 0.6 { 0.098 } else { 0.074 }, 0.11),
                at.with_y(high),
                rng.jitter(0.02),
            );
        }
        for side in [-1.0_f32, 1.0] {
            parts.eased(
                Vec3::new(0.11, 0.045, 0.09),
                0.004,
                at + Vec3::new(side * 0.135, 0.196, 0.0),
                Quat::from_rotation_z(side * 0.62),
            );
        }
    }
    let mut mesh = parts.mesh();
    let home = swim::bind(PALLET);
    for v in &mut mesh.vertices {
        v.pos = (Vec3::from(v.pos) + home).to_array();
    }
    debug_assert!(home.y < -DROP * 0.9 && PALLET_S > 0.0);
    mesh
}

/// Two broken blocks of packing foam that ride on the pallet.
pub fn foam() -> Skinned {
    let mut out = Skinned::default();
    let home = swim::bind(PALLET);
    let mut blocks = Parts::new();
    blocks
        .eased(
            Vec3::new(0.34, 0.13, 0.20),
            0.012,
            home + Vec3::new(-0.30, 0.066, -0.82),
            Quat::from_rotation_y(0.2),
        )
        .eased(
            Vec3::new(0.10, 0.10, 0.20),
            0.012,
            home + Vec3::new(-0.41, 0.176, -0.80),
            Quat::from_rotation_y(0.26),
        )
        .eased(
            Vec3::new(0.30, 0.15, 0.17),
            0.012,
            home + Vec3::new(0.27, 0.076, 0.80),
            Quat::from_rotation_y(-0.35),
        );
    out.add(blocks.mesh(), on_pallet);
    out
}

/// Folded cardboard under the straps where they cross the back and the shoulders, and what is
/// left of a box on the pallet.
pub fn card() -> Skinned {
    let mut out = Skinned::default();
    for (s, a, long, wide) in [
        (PALLET_STRAPS[0], 0.0, 0.030, 0.36),
        (PALLET_STRAPS[1], 0.10, 0.026, 0.40),
        (PALLET_STRAPS[0], 1.62, 0.024, 0.17),
        (PALLET_STRAPS[1], -1.66, 0.026, 0.16),
        (BELLY_STRAP, 0.05, 0.026, 0.32),
        (BELLY_STRAP, 2.9, 0.024, 0.28),
    ] {
        let point = |u: f32, v: f32| {
            let (du, dv) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            // Pressed down under the strap; the free edges spring up, the corners most.
            let spring = 0.030 * du.abs().powi(3) + 0.016 * dv.abs().powi(4) * du.abs();
            let (s, a) = (s + du * long + 0.0015 * (dv * 9.0).sin(), a + dv * wide);
            let (on, n) = taut(s, a);
            // Its ribs are laid out in metres: she is sixteen long and a good three and a half wide.
            let metres = Vec2::new(long * body::LENGTH, wide * 1.75) * 2.0;
            (on + n * (0.036 + spring), [u * metres.x, v * metres.y])
        };
        out.add(sheet(14, 14, point), by_place);
    }
    // Clear of the pipe, and of the way it is lifted off.
    let home = swim::bind(PALLET) + Vec3::new(0.26, 0.0, -0.90);
    let turn = Quat::from_rotation_y(0.16);
    let mut tray = Parts::new();
    let (w, d, h) = (0.42, 0.32, 0.12);
    tray.cuboid(Vec3::new(w, 0.005, d), home + Vec3::Y * 0.004, turn);
    for (size, at, lean) in [
        (
            Vec3::new(w, h, 0.005),
            Vec3::new(0.0, h * 0.5, d * 0.5),
            Quat::from_rotation_x(0.16),
        ),
        (
            Vec3::new(w, h, 0.005),
            Vec3::new(0.0, h * 0.5, -d * 0.5),
            Quat::from_rotation_x(-0.05),
        ),
        (
            Vec3::new(0.005, h, d),
            Vec3::new(w * 0.5, h * 0.5, 0.0),
            Quat::from_rotation_z(-0.35),
        ),
        (
            Vec3::new(0.005, h, d),
            Vec3::new(-w * 0.5, h * 0.5, 0.0),
            Quat::from_rotation_z(0.08),
        ),
    ] {
        tray.cuboid(size, home + turn * at, turn * lean);
    }
    out.add(tray.mesh(), on_pallet);
    out
}
