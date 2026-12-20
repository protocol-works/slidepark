//! The ground round the baths, which keeps the sun out of them but where there is glass.

use relic::prelude::*;

use super::roof::{LIGHT_A, LIGHT_C};
use super::{Baths, HALL_H, HALL_X, HALL_Z, ROOM_A, ROOM_C, VAULT, plant};
use crate::interact::kit::Parts;

/// How far behind the walls the ground on the sunny side begins, and how far over the ceilings it
/// goes. A ceiling has only an underside and does not stop the sun; this does.
const EARTH: (f32, f32) = (0.02, 0.1);

/// Solid ground behind the walls on the sunny side, so that no light creeps in under them.
pub(super) fn build(baths: &mut Baths<'_, '_>) {
    let mut earth = Parts::new();
    // Over the end wall of the plunge room it could come in too, past the rooms behind.
    let plunge = (ROOM_C.0, (ROOM_C.1.0 - 2.9, ROOM_C.1.1), ROOM_C.2);
    // The plant room lies under the hall, with ground of its own, and its steps beside the
    // changing room.
    let (end, roof) = (plant::ROOM.1.0 - 0.15, plant::ROOM.2.1 + 0.03);
    for (half, z, height, low) in [
        (HALL_X, (HALL_Z.0 - 0.3, end), HALL_H, -0.7),
        (HALL_X, (end, HALL_Z.1 + 0.3), HALL_H, roof),
        (
            ROOM_A.0,
            (plant::FRONT + 0.02, ROOM_A.1.1 + 0.3),
            ROOM_A.2,
            -0.7,
        ),
        (
            plunge.0,
            (plunge.1.0 - 0.3, plunge.1.1 + 0.3),
            plunge.2,
            -0.7,
        ),
    ] {
        let top = height + EARTH.1;
        let size = Vec3::new(0.3, top - low, z.1 - z.0);
        let at = Vec3::new(half + EARTH.0 + 0.15, (low + top) * 0.5, (z.0 + z.1) * 0.5);
        earth.cuboid(size, at, Quat::IDENTITY);
    }
    // And over the ceilings on both sides of the vault, so that it comes in through the glass only.
    for side in [-1.0_f32, 1.0] {
        let (near, out) = (VAULT.0 + 0.1, HALL_X + 0.4);
        earth.cuboid(
            Vec3::new(out - near, 0.2, HALL_Z.1 - HALL_Z.0 + 0.6),
            Vec3::new(
                side * (near + out) * 0.5,
                HALL_H + EARTH.1 + 0.1,
                (HALL_Z.0 + HALL_Z.1) * 0.5,
            ),
            Quat::IDENTITY,
        );
    }
    // And round the lanterns, up to their glass.
    for ((half, z, height), light, back) in [(ROOM_A, &LIGHT_A, 0.3), (ROOM_C, &LIGHT_C, 3.2)] {
        let ((a0, a1), (b0, b1)) = light.hole();
        let (x0, x1, z0, z1) = (-half - 0.4, half + 0.4, z.0 - back, z.1 + 0.3);
        let (low, top) = (height + 0.02, light.glass() + 0.02);
        for (x, z) in [
            ((x0, a0), (z0, z1)),
            ((a1, x1), (z0, z1)),
            ((a0, a1), (z0, b0)),
            ((a0, a1), (b1, z1)),
        ] {
            earth.cuboid(
                Vec3::new(x.1 - x.0, top - low, z.1 - z.0),
                Vec3::new((x.0 + x.1) * 0.5, (low + top) * 0.5, (z.0 + z.1) * 0.5),
                Quat::IDENTITY,
            );
        }
    }
    let black = StandardMaterial::from_hex(0x020303).with_roughness(1.0);
    baths.fitting("earth", earth.mesh(), black);
}
