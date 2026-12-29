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
    // The trolley pole, tied down long ago, plus roof ventilator cowls and end grab rails.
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
    for z in [-2.4_f32, 0.0, 2.4] {
        b.iron.rod(
            Vec3::new(0.0, SPRING + 0.54, z),
            Vec3::new(0.0, SPRING + 0.64, z),
            0.07,
            8,
        );
        b.iron.rod(
            Vec3::new(0.0, SPRING + 0.64, z),
            Vec3::new(0.0, SPRING + 0.67, z),
            0.11,
            8,
        );
    }
    for end in [-1.0_f32, 1.0] {
        // Exterior brass headlamp bezel & destination-blind hood on each end of the tram car.
        let hz = end * (END + 0.065);
        b.iron.rod(
            Vec3::new(0.0, FLOOR + 0.48, hz),
            Vec3::new(0.0, FLOOR + 0.48, hz + end * 0.07),
            0.135,
            14,
        );
        b.poles.rod(
            Vec3::new(0.0, FLOOR + 0.48, hz + end * 0.065),
            Vec3::new(0.0, FLOOR + 0.48, hz + end * 0.095),
            0.145,
            14,
        );
        b.cream.rod(
            Vec3::new(0.0, FLOOR + 0.48, hz + end * 0.088),
            Vec3::new(0.0, FLOOR + 0.48, hz + end * 0.098),
            0.115,
            12,
        );
        // Brass warning bell beside the headlamp.
        b.poles.cone(
            Vec3::new(end * 0.48, FLOOR + 0.34, hz + end * 0.04),
            Vec3::new(end * 0.48, FLOOR + 0.44, hz + end * 0.04),
            0.075,
            0.025,
            10,
        );
        // Clerestory destination roller-blind box on the roof end.
        b.iron.cuboid(
            Vec3::new(0.0, SPRING + 0.16, end * (END + 0.04)),
            Vec3::new(0.52, 0.11, 0.055),
            Quat::IDENTITY,
        );
        b.cream.cuboid(
            Vec3::new(0.0, SPRING + 0.16, end * (END + 0.098)),
            Vec3::new(0.45, 0.075, 0.006),
            Quat::IDENTITY,
        );
        for side in [-1.0_f32, 1.0] {
            let x = side * (HALF_WIDTH + 0.06);
            let z = end * (BULKHEAD + 0.14);
            b.poles.rod(
                Vec3::new(x, FLOOR + 0.35, z),
                Vec3::new(x, FLOOR + 1.48, z),
                0.016,
                8,
            );
            for y in [FLOOR + 0.35, FLOOR + 1.48] {
                b.poles.rod(
                    Vec3::new(side * HALF_WIDTH, y, z),
                    Vec3::new(x, y, z),
                    0.014,
                    6,
                );
            }
        }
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
