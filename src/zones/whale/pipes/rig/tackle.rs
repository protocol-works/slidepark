//! What hangs over a gap: the arm out from the wall with a small hoist on it, the bar on its hook and
//! the two slings, all on the bones that [`super::hang`] moves.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::super::WALL_Z;
use super::super::super::body::Skinned;
use super::super::super::kit::eased;
use super::super::length::Cell;
use super::super::{PIPE, on};
use super::{APART, HUNG, SLING, WEBBING, eye, taut};
use crate::interact::kit::Parts;

/// The arm over gap `k` at `x`, the hoist on it, the bar on its hook and the slings from that.
pub(super) fn tackle(skin: &mut Skinned, k: usize, x: f32) {
    let first = (1 + k * HUNG) as u16;
    let rigid = |bone: u16| move |_: Vec3| ([bone, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
    let at = eye(x);
    let wall = Vec3::new(x, at.y, -WALL_Z);
    let mut steel = Parts::new();
    // A plate on the wall, a square tube out from it and a stay under that.
    steel.add(
        &eased(Vec3::new(0.15, 0.40, 0.010), 0.003),
        Mat4::from_rotation_translation(Quat::IDENTITY, wall + Vec3::new(0.0, -0.11, 0.022)),
    );
    let long = at.z + 0.09 + WALL_Z;
    steel.add(
        &eased(Vec3::new(0.050, 0.050, long - 0.02), 0.006),
        Mat4::from_rotation_translation(
            Quat::IDENTITY,
            wall + Vec3::new(0.0, 0.045, long * 0.5 + 0.02),
        ),
    );
    let (low, high) = (
        wall + Vec3::new(0.0, -0.26, 0.030),
        wall + Vec3::new(0.0, 0.025, 0.34),
    );
    steel.add(
        &eased(Vec3::new(0.034, 0.012, (high - low).length()), 0.003),
        Mat4::from_rotation_translation(
            Quat::from_rotation_arc(Vec3::Z, (high - low).normalize()),
            (low + high) * 0.5,
        ),
    );
    for (dx, dy) in [(-0.05, 0.06), (0.05, 0.06), (-0.05, -0.28), (0.05, -0.28)] {
        let p = wall + Vec3::new(dx, dy, 0.026);
        steel.rod(p, p + Vec3::Z * 0.014, 0.0115, 6);
    }
    // The eye and the shackle in it.
    steel.ring(at + Vec3::Y * 0.004, Vec3::X, 0.024, 0.0065);
    skin.add(Cell::Steel.dye(steel.mesh()), rigid(0));
    // A small wire hoist: its drum between two cheeks, and the lever it is worked with.
    let drum = at - Vec3::Y * 0.085;
    let mut body = Parts::new();
    body.rod(drum - Vec3::X * 0.052, drum - Vec3::X * 0.034, 0.066, 24);
    body.rod(drum + Vec3::X * 0.034, drum + Vec3::X * 0.066, 0.066, 24);
    body.add(
        &eased(Vec3::new(0.104, 0.030, 0.050), 0.006),
        Mat4::from_rotation_translation(Quat::IDENTITY, drum + Vec3::Y * 0.062),
    );
    let lever = Quat::from_rotation_x(-0.5);
    body.add(
        &eased(Vec3::new(0.012, 0.210, 0.026), 0.004),
        Mat4::from_rotation_translation(lever, drum + Vec3::X * 0.074 + lever * Vec3::Y * -0.09),
    );
    skin.add(Cell::Enamel.dye(body.mesh()), rigid(0));
    let mut dark = Parts::new();
    dark.rod(drum - Vec3::X * 0.034, drum + Vec3::X * 0.034, 0.044, 20);
    dark.rod(
        drum + Vec3::X * 0.074 + lever * Vec3::Y * -0.15,
        drum + Vec3::X * 0.074 + lever * Vec3::Y * -0.215,
        0.017,
        12,
    );
    skin.add(Cell::Rubber.dye(dark.mesh()), rigid(0));
    // The wire: its upper end stays, its lower goes with the hook.
    let bar = taut(x, 0);
    let mut wire = Parts::new();
    wire.rod(drum + Vec3::Z * 0.020, bar + Vec3::Y * 0.105, 0.0042, 8);
    let middle = (drum.y + bar.y) * 0.5;
    skin.add(Cell::Bright.dye(wire.mesh()), |p| {
        let bone = if p.y > middle { 0 } else { first };
        ([bone, 0, 0, 0], [1.0, 0.0, 0.0, 0.0])
    });
    // The hook, and the bar that keeps the slings apart.
    let mut hook = Parts::new();
    hook.rod(bar + Vec3::Y * 0.066, bar + Vec3::Y * 0.118, 0.015, 12);
    hook.bent(
        &[
            bar + Vec3::new(0.0, 0.075, 0.0),
            bar + Vec3::new(0.0, 0.060, 0.016),
            bar + Vec3::new(0.0, 0.036, 0.024),
            bar + Vec3::new(0.0, 0.012, 0.010),
            bar + Vec3::new(0.0, 0.010, -0.010),
            bar + Vec3::new(0.0, 0.026, -0.024),
        ],
        0.0078,
        7,
    );
    hook.rod(
        bar - Vec3::X * (APART + 0.045),
        bar + Vec3::X * (APART + 0.045),
        0.0165,
        16,
    );
    skin.add(Cell::Steel.dye(hook.mesh()), rigid(first));

    for (s, aside) in [-APART, APART].into_iter().enumerate() {
        let cradle = first + 1 + 3 * s as u16;
        let (line, webbing) = sling(x + aside);
        let bind = |p: Vec3| {
            // Up the run it goes over from the cradle to the bar, by way of the middle.
            let f = ((p.y - RISES) / (SLING - RISES)).clamp(0.0, 1.0);
            let run = cradle + if p.z < 0.0 { 1 } else { 2 };
            (
                [first, run, cradle, 0],
                [f * f, 2.0 * f * (1.0 - f), (1.0 - f) * (1.0 - f), 0.0],
            )
        };
        for (cell, mesh) in [(Cell::Webbing, webbing), (Cell::Stitching, line)] {
            skin.add(cell.dye(mesh), |p| bind(p - on(x + aside)));
        }
    }
}

/// Where the webbing leaves the round of the length, over its axis.
const RISES: f32 = 0.012;

/// A sling at `x`, taut round a length in its place: the stripe woven into it, and the webbing.
fn sling(x: f32) -> (MeshData, MeshData) {
    let r = PIPE + 0.0065;
    let mut points = Vec::new();
    let mut run = |side: f32, up: bool| {
        for k in 0..=7 {
            let f = k as f32 / 7.0;
            let f = if up { f } else { 1.0 - f };
            // It comes together on the bar.
            let z = side * (r + (0.019 - r) * f);
            points.push(on(x) + Vec3::new(0.0, RISES + (SLING + 0.004 - RISES) * f, z));
        }
        if !up {
            for k in 1..10 {
                let a = PI * k as f32 / 10.0;
                points.push(on(x) + Vec3::new(0.0, -a.sin() * r, side * a.cos() * r));
            }
        }
    };
    run(-1.0, false);
    run(1.0, true);
    let (mut line, mut webbing) = (Parts::new(), Parts::new());
    webbing.strap(&points, Vec3::X, WEBBING, 0.0046);
    line.strap(&points, Vec3::X, WEBBING * 0.30, 0.0060);
    // Sewn round the bar.
    webbing.rod(
        on(x) + Vec3::new(-WEBBING * 0.5, SLING, 0.0),
        on(x) + Vec3::new(WEBBING * 0.5, SLING, 0.0),
        0.0215,
        16,
    );
    (line.mesh(), webbing.mesh())
}
