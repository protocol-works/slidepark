//! The car from outside: the roof, the underframe and running gear, the steps and the
//! trolley pole.

use std::f32::consts::PI;

use relic::prelude::*;

use super::parts::arch_skin;
use super::{BULKHEAD, Batches, END, FLOOR, HALF_WIDTH, SPRING};

/// Adds everything a passenger never sees; the trolley pole only if it is `tied` down.
pub(super) fn add(b: &mut Batches, tied: bool) {
    // Tarred canvas over the roof boards, a hand's width proud of the sides.
    arch_skin(
        &mut b.roof,
        (-END - 0.1, END + 0.1),
        (0.0, PI),
        20,
        -0.09,
        false,
        |t, z| [t * 3.4, z],
    );
    for side in [-1.0_f32, 1.0] {
        b.roof.cuboid(
            Vec3::new(side * (HALF_WIDTH + 0.06), SPRING - 0.01, 0.0),
            Vec3::new(0.05, 0.02, END + 0.1),
            Quat::IDENTITY,
        );
    }
    // The trolley pole, tied down long ago.
    b.iron.cuboid(
        Vec3::new(0.0, SPRING + 0.63, 0.4),
        Vec3::new(0.2, 0.06, 0.3),
        Quat::IDENTITY,
    );
    if tied {
        b.iron.rod(
            Vec3::new(0.0, SPRING + 0.68, 0.4),
            Vec3::new(0.0, SPRING + 1.15, 4.9),
            0.022,
            8,
        );
    }

    // Underframe, fenders, bogies and wheels.
    b.iron.cuboid(
        Vec3::new(0.0, FLOOR - 0.15, 0.0),
        Vec3::new(HALF_WIDTH + 0.03, 0.12, END + 0.1),
        Quat::IDENTITY,
    );
    for end in [-1.0_f32, 1.0] {
        b.iron.cuboid(
            Vec3::new(0.0, FLOOR - 0.12, end * (END + 0.22)),
            Vec3::new(0.95, 0.08, 0.07),
            Quat::IDENTITY,
        );
        for side in [-1.0_f32, 1.0] {
            let step_x = side * (HALF_WIDTH + 0.2);
            let step_z = end * (BULKHEAD + 0.7);
            b.iron.cuboid(
                Vec3::new(step_x, FLOOR - 0.3, step_z),
                Vec3::new(0.15, 0.015, 0.5),
                Quat::IDENTITY,
            );
            // Vertical hanger irons suspending each boarding step board from the underframe.
            for dz in [-0.42_f32, 0.42] {
                b.iron.cuboid(
                    Vec3::new(side * (HALF_WIDTH + 0.07), FLOOR - 0.22, step_z + dz),
                    Vec3::new(0.018, 0.10, 0.022),
                    Quat::IDENTITY,
                );
            }
        }
        let z = end * 2.9;
        b.iron.cuboid(
            Vec3::new(0.0, 0.27, z),
            Vec3::new(0.82, 0.1, 0.95),
            Quat::IDENTITY,
        );
        for dz in [-0.6_f32, 0.6] {
            b.iron.rod(
                Vec3::new(-0.74, 0.25, z + dz),
                Vec3::new(0.74, 0.25, z + dz),
                0.05,
                8,
            );
            for side in [-1.0_f32, 1.0] {
                b.iron.rod(
                    Vec3::new(side * 0.66, 0.25, z + dz),
                    Vec3::new(side * 0.78, 0.25, z + dz),
                    0.25,
                    18,
                );
                // Inner steel wheel flange riding inside the rail head.
                b.iron.rod(
                    Vec3::new(side * 0.64, 0.25, z + dz),
                    Vec3::new(side * 0.665, 0.25, z + dz),
                    0.28,
                    18,
                );
            }
        }
    }
}
