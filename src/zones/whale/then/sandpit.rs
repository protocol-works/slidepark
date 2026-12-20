//! What the heap of sand was for: a pit, and in it a castle that is not finished.

use super::furniture::{Put, stripe};
use super::*;

/// A child's bucket, upside down on `foot`, its handle hanging.
fn bucket(put: &mut Put, foot: Vec3) {
    let side = [
        (0.108, 0.0),
        (0.112, 0.004),
        (0.108, 0.016),
        (0.101, 0.018),
        (0.082, 0.190),
        (0.076, 0.197),
        (0.0, 0.197),
    ];
    put.coral.at(&kit::lathe(&side, 30), foot, Quat::IDENTITY);
    let p = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z);
    let mut handle = Parts::new();
    handle.bent(
        &[
            p(-0.106, 0.020, 0.0),
            p(-0.085, 0.030, -0.085),
            p(0.0, 0.022, -0.125),
            p(0.085, 0.030, -0.085),
            p(0.106, 0.020, 0.0),
        ],
        0.0042,
        8,
    );
    put.white.parts(handle);
}

/// The heap was for this: a pit with a castle in it.
pub(super) fn sandpit(put: &mut Put) {
    let at = Vec3::new(13.2, 0.0, -7.75);
    for (dx, dz, sx, sz) in [
        (0.0_f32, 0.90_f32, 2.02_f32, 0.16_f32),
        (0.0, -0.90, 2.02, 0.16),
        (0.93, 0.0, 0.16, 1.64),
        (-0.93, 0.0, 0.16, 1.64),
    ] {
        // The long sides take in the corners, the others run in between them.
        let (sx0, sz0) = if sx > sz {
            (sx - 0.03, sz - 0.03)
        } else {
            (sx - 0.03, sz + 0.06)
        };
        put.white.block(
            Vec3::new(sx0, 0.24, sz0),
            0.01,
            at + Vec3::new(dx, 0.12, dz),
            Quat::IDENTITY,
        );
        put.wood.block(
            Vec3::new(sx, 0.036, sz),
            0.012,
            at + Vec3::new(dx, 0.256, dz),
            Quat::IDENTITY,
        );
    }
    let bumpy = |x: f32, z: f32| {
        0.185
            + 0.020 * ((x * 5.1 + 0.6).sin() * (z * 4.3).cos())
            + 0.010 * ((x * 13.0).sin() * (z * 11.0 + 1.0).sin())
            + 0.07 * (-((x - 0.05).powi(2) + (z - 0.12).powi(2)) / 0.16).exp()
    };
    let bed = |u: f32, v: f32| {
        let (x, z) = ((u - 0.5) * 1.72, (v - 0.5) * 1.66);
        (at + Vec3::new(x, bumpy(x, z), z), [x, z])
    };
    put.sand
        .add(&towards(sheet(30, 30, bed), Vec3::Y), Mat4::IDENTITY);
    // Towers out of a bucket, walls between them, and one for the middle with a flag on it.
    let tower = |put: &mut Put, x: f32, z: f32, r: f32, high: f32| {
        let foot = at + Vec3::new(x, bumpy(x, z) - 0.02, z);
        put.sand.at(
            &kit::lathe(
                &[
                    (r * 1.16, 0.0),
                    (r, high * 0.86),
                    (r * 0.97, high * 0.90),
                    (0.0, high * 0.90),
                ],
                22,
            ),
            foot,
            Quat::IDENTITY,
        );
        for k in 0..7 {
            let a = k as f32 / 7.0 * TAU;
            put.sand.block(
                Vec3::new(r * 0.30, high * 0.17, r * 0.46),
                0.006,
                foot + Vec3::new(a.cos() * r * 0.84, high * 0.96, a.sin() * r * 0.84),
                Quat::from_rotation_y(-a),
            );
        }
        foot + Vec3::Y * high
    };
    let corners = [
        (-0.24_f32, -0.16_f32),
        (0.32, -0.18),
        (0.30, 0.40),
        (-0.22, 0.42),
    ];
    for (k, (x, z)) in corners.into_iter().enumerate() {
        // Half done: the last tower is still in its bucket, and nobody has walled it in.
        if k == 2 {
            bucket(put, at + Vec3::new(x, bumpy(x, z) - 0.02, z));
            continue;
        }
        tower(put, x, z, 0.085, 0.20);
        if k == 1 {
            continue;
        }
        let (x1, z1) = corners[(k + 1) % 4];
        let (a, b) = (Vec3::new(x, 0.0, z), Vec3::new(x1, 0.0, z1));
        let way = b - a;
        let middle = (a + b) * 0.5;
        put.sand.block(
            Vec3::new(way.length() - 0.13, 0.17, 0.07),
            0.016,
            at + middle + Vec3::Y * (bumpy(middle.x, middle.z) + 0.045),
            Quat::from_rotation_y((-way.z).atan2(way.x)),
        );
    }
    let top = tower(put, 0.05, 0.12, 0.125, 0.30);
    let mut pole = Parts::new();
    pole.rod(top - Vec3::Y * 0.10, top + Vec3::Y * 0.30, 0.0075, 8);
    put.steel.parts(pole);
    let flag = |u: f32, v: f32| {
        (
            top + Vec3::new(
                0.005 + 0.17 * u,
                0.29 - 0.11 * v * (1.0 - u) - 0.055 * u,
                0.012 * (u * 7.0).sin(),
            ),
            stripe(0, 0.33, v),
        )
    };
    put.cloth.add(&sheet(8, 2, flag), Mat4::IDENTITY);
    // The spade it was built with.
    let spade = at + Vec3::new(-0.60, 0.20, 0.30);
    let lean = Quat::from_rotation_z(0.34) * Quat::from_rotation_x(0.16);
    let mut grip = Parts::new();
    grip.rod(spade, spade + lean * Vec3::Y * 0.42, 0.010, 10);
    grip.rod(
        spade + lean * Vec3::new(-0.045, 0.42, 0.0),
        spade + lean * Vec3::new(0.045, 0.42, 0.0),
        0.011,
        10,
    );
    put.coral.parts(grip);
    put.coral.block(
        Vec3::new(0.12, 0.16, 0.008),
        0.003,
        spade + lean * Vec3::Y * -0.01,
        lean,
    );
}
