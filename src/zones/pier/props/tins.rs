//! The pot of paint between the waves of 1936, and what is left of it today.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::{at, v};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, unshadowed};
use crate::zone::Collider;
use crate::zones::pier::plan::{DRIED, FLOOR, POT};
use crate::zones::pier::shell::Set;

/// A tin for paint.
fn tin(at: Pose3) -> Parts {
    let mut tin = Parts::new();
    tin.turned(
        &[
            (0.001, 0.0),
            (0.105, 0.0),
            (0.11, 0.01),
            (0.11, 0.2),
            (0.116, 0.205),
            (0.11, 0.21),
            (0.1, 0.2),
            (0.1, 0.17),
            (0.001, 0.17),
        ],
        28,
        at.position,
        at.rotation,
    );
    tin
}

/// What is left of it.
fn dried(set: &mut Set<'_>, stuff: &Stuff) {
    let lies = Pose3::new(
        DRIED + Vec3::Y * 0.112,
        Quat::from_rotation_y(2.2) * Quat::from_rotation_x(FRAC_PI_2 + 0.04),
    );
    let rust = stuff.metal(0x6b5a4a, 0.85);
    let node = tin(lies).spawn(set.scene, rust, "today-pot", at(Vec3::ZERO));
    let mut crust = Parts::new();
    // It ran out of it once, and has cracked since.
    let mouth = DRIED + (lies.rotation * Vec3::Y * 0.21).with_y(0.0);
    let way = (lies.rotation * Vec3::Y).with_y(0.0).normalize_or(Vec3::Z);
    crust.sheet(32, 3, |u, k| {
        let turn = -u * TAU;
        let r = k * (0.13 + 0.03 * (turn * 3.0).sin() + 0.02 * (turn * 7.0 + 1.0).sin());
        let p = way * (turn.cos() * r * 1.5 + 0.12) + Vec3::Y.cross(way) * (turn.sin() * r);
        let up = 0.012 * (1.0 - k) + 0.002;
        (mouth + p + Vec3::Y * up, [p.x * 4.0, p.z * 4.0])
    });
    let crust = crust.spawn(
        set.scene,
        plain(0x4f2d27, 0.95, 0.0),
        "today-pot-crust",
        at(Vec3::ZERO),
    );
    set.loose.extend([node, crust]);
}

/// Paint, left between the waves of 1936, still dripping: as grey as everything there. It floats. Today
/// it lies on its side, next to the wave that came down on its place, with a crust in it.
pub fn pot(set: &mut Set<'_>, stuff: &Stuff) -> [(NodeId, Vec3, f32); 3] {
    let base = Vec3::ZERO;
    let home = POT.with_y(FLOOR);
    let mut tin = tin(Pose3::new(base, Quat::IDENTITY));
    tin.bent(
        &[
            base + v(-0.11, 0.18, 0.0),
            base + v(-0.1, 0.3, 0.05),
            base + v(0.0, 0.35, 0.08),
            base + v(0.1, 0.3, 0.05),
            base + v(0.11, 0.18, 0.0),
        ],
        0.004,
        6,
    );
    // Brush resting across the rim of the tin: bristles dipped inside, ferrule on the rim, handle out.
    let tilt = Quat::from_rotation_z(0.28);
    let along = tilt * Vec3::X;
    let pivot = base + v(0.06, 0.218, 0.015);
    // Metal ferrule merged into the tin mesh so it shares metallic roughness.
    tin.cuboid(v(0.036, 0.016, 0.052), pivot + along * 0.015, tilt);
    let tin = tin.spawn(set.scene, stuff.metal(0xa9a59b, 0.45), "film-pot", at(home));
    let mut paint = Parts::new();
    paint.turned(
        &[(0.1, 0.17), (0.1, 0.178), (0.001, 0.178)],
        28,
        base,
        Quat::IDENTITY,
    );
    for k in 0..7_u8 {
        let a = f32::from(k) * 0.52 + 0.4;
        let long = 0.06 + 0.12 * (f32::from(k) * 2.7).sin().abs();
        let (s, c) = a.sin_cos();
        let top = base + v(c * 0.112, 0.207, s * 0.112);
        paint.rod(top, top - Vec3::Y * long, 0.009, 6).egg(
            v(0.012, 0.017, 0.012),
            top - Vec3::Y * long,
            Quat::IDENTITY,
        );
    }
    paint.cuboid(v(0.062, 0.014, 0.050), pivot - along * 0.032, tilt);
    let grey = plain(0x777773, 0.34, 0.0).with_clearcoat(0.25, 0.3);
    let paint = paint.spawn(set.scene, grey, "film-pot-paint", at(home));
    unshadowed(set.scene, paint);
    let mut handle = Parts::new();
    handle.cuboid(v(0.17, 0.013, 0.028), pivot + along * 0.115, tilt);
    let handle = handle.spawn(set.scene, stuff.timber(0x8a8885), "film-pot", at(home));
    set.colliders.push(Collider::cylinder(home, 0.12, 0.2));
    dried(set, stuff);
    set.loose.extend([tin, paint, handle]);
    [tin, paint, handle].map(|node| (node, home, 0.12))
}
