//! The culvert's ironwork: the lamps on their conduit, the main along one wall, the grated eyes
//! in the vault and the trestles under the trough.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::culvert::{BAY, ENDS, FLOOR, LAMP, Masonry, Plan, RISE, SPRING, WIDE};
use super::stretch::{Stretch, empty, patch};
use crate::interact::kit::Parts;
use crate::links::meshkit::Batch;
use crate::links::rail::Rail;

/// A cast bulkhead lamp at `at` on a wall that faces `out`: dish, glass and cage.
fn lamp(iron: &mut Batch, glass: &mut Batch, at: Vec3, out: Vec3) {
    let place = Mat4::from_rotation_translation(Quat::from_rotation_arc(Vec3::Y, out), at);
    let mut body = Parts::new();
    body.turned(
        &[
            (0.0, 0.0),
            (0.155, 0.0),
            (0.155, 0.02),
            (0.143, 0.03),
            (0.14, 0.062),
            (0.152, 0.068),
            (0.152, 0.082),
            (0.128, 0.088),
            (0.122, 0.08),
            (0.122, 0.05),
            (0.0, 0.05),
        ],
        26,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for k in 0..3 {
        let a = k as f32 * PI / 3.0;
        let line: Vec<Vec3> = (0..=8)
            .map(|i| {
                let t = i as f32 / 8.0 * PI;
                Vec3::new(a.cos(), 0.0, a.sin()) * (-0.14 * t.cos())
                    + Vec3::Y * (0.078 + 0.108 * t.sin().max(0.0).powf(0.8))
            })
            .collect();
        body.bent(&line, 0.005, 6);
    }
    body.ring(Vec3::Y * 0.155, Vec3::Y, 0.1, 0.0045);
    iron.append(&body.mesh(), place);
    let mut lens = Parts::new();
    lens.turned(
        &[
            (0.12, 0.07),
            (0.118, 0.1),
            (0.1, 0.135),
            (0.065, 0.158),
            (0.0, 0.168),
        ],
        22,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    glass.append(&lens.mesh(), place);
}

/// The lamps on their conduit, the main along one wall, and the grated eyes.
pub(super) fn fittings(out: &mut Masonry, plan: &Plan) {
    for x in plan.lamps() {
        for side in [-1.0, 1.0] {
            let at = Vec3::new(x, LAMP, side * WIDE);
            lamp(&mut out.iron, &mut out.glass, at, Vec3::NEG_Z * side);
            let wall = at - Vec3::Z * (side * 0.02);
            out.iron
                .rod(wall + Vec3::Y * 0.14, wall.with_y(SPRING - 0.2), 0.0125, 10);
        }
    }
    let ends = (ENDS, plan.length - ENDS);
    for side in [-1.0, 1.0] {
        let line = |x: f32| Vec3::new(x, SPRING - 0.215, side * (WIDE - 0.022));
        out.iron.rod(line(ends.0), line(ends.1), 0.0125, 10);
        // Conduit saddle clips and cast-iron tie-rod pattress plates on each pier.
        let mut sx = ends.0 + 0.9;
        while sx < ends.1 - 0.4 {
            let mut clip = Parts::new();
            clip.ring(line(sx), Vec3::X, 0.018, 0.006);
            out.iron.append(&clip.mesh(), Mat4::IDENTITY);
            sx += 1.5;
        }
        for (px, lit) in plan.piers() {
            if lit || px < ends.0 + 0.4 || px > ends.1 - 0.4 {
                continue;
            }
            let at = Vec3::new(px, LAMP, side * (WIDE - 0.004));
            let turn = Quat::from_rotation_arc(Vec3::Y, Vec3::NEG_Z * side);
            let mut plate = Parts::new();
            plate.turned(
                &[
                    (0.0, 0.0),
                    (0.115, 0.0),
                    (0.115, 0.014),
                    (0.055, 0.022),
                    (0.028, 0.044),
                    (0.0, 0.044),
                ],
                6,
                at,
                turn,
            );
            out.iron.append(&plate.mesh(), Mat4::IDENTITY);
        }
    }
    // The main: cast iron with a collar at every pier, on a hook.
    let main = |x: f32| Vec3::new(x, -2.62, -(WIDE - 0.17));
    out.rust.rod(main(ends.0), main(ends.1), 0.075, 20);
    for (x, _) in plan.piers() {
        if x < ends.0 + 0.2 || x > ends.1 - 0.2 {
            continue;
        }
        let turn = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
        let mut collar = Parts::new();
        for off in [-0.17, 0.13] {
            collar.turned(
                &[
                    (0.0, 0.0),
                    (0.112, 0.0),
                    (0.118, 0.005),
                    (0.118, 0.016),
                    (0.112, 0.02),
                    (0.0, 0.02),
                ],
                24,
                main(x + off),
                turn,
            );
            for b in 0..6 {
                let a = b as f32 / 6.0 * TAU;
                let p = main(x + off + 0.01) + Vec3::new(0.0, a.sin(), a.cos()) * 0.097;
                collar.rod(p - Vec3::X * 0.022, p + Vec3::X * 0.022, 0.008, 6);
            }
        }
        let wall = main(x).with_z(-WIDE);
        collar
            .bent(
                &[
                    wall - Vec3::Y * 0.02,
                    main(x) - Vec3::Y * 0.088 - Vec3::Z * 0.06,
                    main(x) - Vec3::Y * 0.088 + Vec3::Z * 0.03,
                    main(x) + Vec3::Z * 0.092,
                    main(x) + Vec3::Z * 0.09 + Vec3::Y * 0.04,
                ],
                0.012,
                8,
            )
            .block(
                Vec3::new(0.09, 0.16, 0.016),
                0.005,
                wall + Vec3::new(0.0, -0.03, 0.008),
                Quat::IDENTITY,
            );
        out.rust.append(&collar.mesh(), Mat4::IDENTITY);
    }
    let crown = SPRING + RISE;
    for x in plan.eyes {
        let at = Vec3::new(x, crown - 0.05, 0.0);
        let mut disc = empty();
        patch(&mut disc, (32, 1), |a, b| {
            let (sin, cos) = (a * TAU).sin_cos();
            let p = at + Vec3::new(cos, 0.0, sin) * (0.46 * b);
            (p, Vec3::NEG_Y, [a, b])
        });
        out.eyes.append(&disc, Mat4::IDENTITY);
        let mut grate = Parts::new();
        grate.ring(at - Vec3::Y * 0.02, Vec3::Y, 0.47, 0.03);
        for k in -3_i32..=3 {
            let z = k as f32 * 0.125;
            let reach = (0.47_f32 * 0.47 - z * z).sqrt();
            grate.rod(
                at + Vec3::new(-reach, -0.03, z),
                at + Vec3::new(reach, -0.03, z),
                0.012,
                6,
            );
        }
        out.iron.append(&grate.mesh(), Mat4::IDENTITY);
    }
}

/// Angle-iron trestles with a cradle for the trough, every bay.
pub(super) fn trestles(out: &mut Masonry, plan: &Plan, rail: &Rail, stretch: &Stretch) {
    for (x, _) in plan.piers() {
        let x = x + BAY * 0.5;
        if x < ENDS + 0.6 || x > plan.length - ENDS - 0.6 {
            continue;
        }
        let axis = rail.position(stretch.from + x).y - stretch.origin.y - plan.start;
        let mut steel = Parts::new();
        let cradle: Vec<Vec3> = (0..=16)
            .map(|i| {
                let a = FRAC_PI_2 * 0.92 * (i as f32 / 8.0 - 1.0);
                Vec3::new(x, axis - a.cos() * 1.03, a.sin() * 1.03)
            })
            .collect();
        steel.strap(&cradle, Vec3::X, 0.07, 0.012);
        for side in [-1.0, 1.0] {
            let top = Vec3::new(x, axis - 0.5, side * 0.93);
            let foot = Vec3::new(x, FLOOR, side * 1.18);
            steel.cone(foot, top, 0.036, 0.036, 8);
            steel.block(
                Vec3::new(0.24, 0.03, 0.24),
                0.006,
                foot + Vec3::Y * 0.015,
                Quat::IDENTITY,
            );
            steel.rod(
                Vec3::new(x, axis - 1.08, side * 0.95),
                Vec3::new(x, FLOOR + 0.3, side * -1.14),
                0.016,
                6,
            );
        }
        steel.block(
            Vec3::new(0.07, 0.07, 2.0),
            0.006,
            Vec3::new(x, axis - 1.07, 0.0),
            Quat::IDENTITY,
        );
        out.rust.append(&steel.mesh(), Mat4::IDENTITY);
    }
}
