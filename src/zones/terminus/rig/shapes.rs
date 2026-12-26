//! What the rig is made of that has a shape of its own: the cut stone, the basket over the first mouth, and the chain
//! with its hook.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::plan::{self, CHAIN, THROUGH};
use super::super::set::{self, Stick, hewn};
use crate::interact::kit::Parts;

/// A cut stone nine centimetres across, on the ring it was lost off.
pub fn brilliant() -> Parts {
    const ROUND: u32 = 8;
    let mut parts = Parts::new();
    let at = |r: f32, y: f32, k: f32| {
        let a = k / ROUND as f32 * TAU;
        Vec3::new(a.cos() * r, y, a.sin() * r)
    };
    let mut face = |p: [Vec3; 4]| {
        // Every facet is a thin plate of its own, so that its edges stay sharp.
        hewn(&mut parts, p, p.map(|c| c * 0.96));
    };
    let (wide, table) = (0.045, 0.026);
    for k in 0..ROUND {
        let k = k as f32;
        face([
            at(wide, 0.0, k),
            at(wide, 0.0, k + 1.0),
            at(table, 0.017, k + 1.0),
            at(table, 0.017, k),
        ]);
        face([
            at(wide, -0.003, k),
            at(wide, -0.003, k + 1.0),
            at(0.004, -0.042, k + 1.0),
            at(0.004, -0.042, k),
        ]);
        face([
            at(table, 0.017, k),
            at(table, 0.017, k + 1.0),
            at(0.001, 0.018, k + 1.0),
            at(0.001, 0.018, k),
        ]);
    }
    parts
}

/// The basket: hoops and staves over the mouth, hinged at the top. Its origin is the hinge.
pub fn basket() -> Parts {
    let mut parts = Parts::new();
    let middle = Vec3::NEG_Y * 1.08 + THROUGH[0] * 0.08;
    let (out, across) = (-THROUGH[0], THROUGH[0].cross(Vec3::Y));
    let on = |ring: f32, a: f32| {
        // From the lip outwards: a dome a little flat at the front.
        let t = ring * std::f32::consts::FRAC_PI_2;
        let r = 1.08 * t.cos().max(0.0);
        middle + across * (a.cos() * r) + Vec3::Y * (a.sin() * r) + out * (0.95 * t.sin())
    };
    for (ring, thick) in [(0.0, 0.026), (0.3, 0.014), (0.56, 0.014), (0.78, 0.014)] {
        let hoop: Vec<Vec3> = (0..=36).map(|k| on(ring, k as f32 / 36.0 * TAU)).collect();
        set::bar(&mut parts, &hoop, thick, 6);
    }
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let stave: Vec<Vec3> = (0..=10).map(|j| on(j as f32 / 10.0 * 0.98, a)).collect();
        set::bar(&mut parts, &stave, 0.013, 5);
    }
    parts.egg(Vec3::splat(0.06), on(1.0, 0.0), Quat::IDENTITY);
    // The hinge, and the eye the chain is made fast to.
    parts.stick(across * -0.24, across * 0.24, 0.035, 10);
    parts.ring(plan::rim() - plan::hinge(), across, 0.045, 0.012);
    parts
}

/// A chain that hangs down from its first link.
pub fn links() -> Parts {
    let mut parts = Parts::new();
    const LINK: f32 = 0.075;
    let count = (CHAIN / LINK) as u32;
    for k in 0..count {
        let y = -(k as f32 + 0.5) * LINK;
        let side = if k % 2 == 0 { Vec3::X } else { Vec3::Z };
        let ends: Vec<Vec3> = (0..=6)
            .map(|j| {
                let a = j as f32 / 6.0 * TAU;
                Vec3::Y * (y + a.sin() * LINK * 0.62) + side * (a.cos() * 0.02)
            })
            .collect();
        for pair in ends.windows(2) {
            parts.stick(pair[0], pair[1], 0.0065, 4);
        }
    }
    parts
}

/// The hook at its end, from the same origin: a swivel, and a bow as thick as a thumb.
pub fn hook() -> Parts {
    let mut parts = Parts::new();
    let end = -(CHAIN - 0.05);
    let at = |x: f32, y: f32| Vec3::new(x, end + y, 0.0);
    parts.cone(at(0.0, 0.03), at(0.0, -0.05), 0.026, 0.034, 14);
    parts.egg(Vec3::splat(0.030), at(0.0, 0.035), Quat::IDENTITY);
    let curl = [
        (0.0, -0.04),
        (0.005, -0.10),
        (0.075, -0.17),
        (0.055, -0.26),
        (-0.02, -0.285),
        (-0.085, -0.225),
        (-0.095, -0.155),
    ]
    .map(|(x, y)| at(x, y));
    parts.bent(&curl, 0.019, 12);
    parts.egg(Vec3::splat(0.026), at(-0.095, -0.150), Quat::IDENTITY);
    parts
}
