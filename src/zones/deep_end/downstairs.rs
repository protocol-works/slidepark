//! What runs through the plant room from end to end: the lamps on their cables, and the line of the
//! lane on its floor and steps.

use relic::prelude::*;

use super::kit::Sheet;
use super::plant::{self, LANDING_Y, RISE, ROOM};
use super::works::{FLOOR, Set};
use super::{door, keeper, marks};
use crate::interact::kit::Parts;

/// Enamel shades on their cables, with the bulbs that burn in 1988.
pub(super) fn lamps(set: &mut Set<'_, '_, '_>) {
    let (mut shades, mut cords, mut bulbs) = (Parts::new(), Parts::new(), Parts::new());
    for (k, (at, ..)) in keeper::BULBS.into_iter().enumerate() {
        let roof = match k {
            0 => plant::LOBBY.2,
            3 => plant::LANDING_TOP,
            _ => ROOM.2.1,
        };
        shades.turned(
            &[
                (0.026, 0.115),
                (0.030, 0.070),
                (0.052, 0.050),
                (0.120, 0.020),
                (0.168, -0.010),
                (0.170, -0.016),
                (0.164, -0.014),
                (0.116, 0.012),
                (0.048, 0.040),
                (0.020, 0.046),
            ],
            32,
            at + Vec3::Y * 0.03,
            Quat::IDENTITY,
        );
        cords.rod(at + Vec3::Y * 0.14, at.with_y(roof), 0.004, 6);
        cords.turned(
            &[
                (0.045, 0.0),
                (0.040, -0.022),
                (0.006, -0.030),
                (0.0, -0.030),
            ],
            18,
            at.with_y(roof),
            Quat::IDENTITY,
        );
        bulbs.egg(Vec3::new(0.030, 0.038, 0.030), at, Quat::IDENTITY);
        set.shade
            .cone(at + Vec3::Y * 0.028, at + Vec3::Y * 0.075, 0.155, 0.03, 16);
    }
    let stuff = set.baths.stuff;
    let enamel = stuff.paint(0x3c5c50).with_double_sided(true);
    set.baths.works("plant-shades", shades.mesh(), enamel);
    set.baths
        .works("plant-cords", cords.mesh(), stuff.matt(0x24211d));
    let glass = StandardMaterial::from_hex(0xffe2b0).with_roughness(0.2);
    set.baths.works("plant-lens", bulbs.mesh(), glass);
}

/// The blue line of the lane, painted on the concrete: from under its first mark by the window over
/// the floor, up both flights and out under the door.
pub(super) fn lane(set: &mut Set<'_, '_, '_>) {
    let mut paint = Sheet::new();
    let half = 0.05;
    let lift = 0.0025;
    let mut flat = |x: (f32, f32), z: (f32, f32), y: f32| {
        let p = [(x.0, z.1), (x.1, z.1), (x.1, z.0), (x.0, z.0)]
            .map(|(x, z)| Vec3::new(x, y + lift, z));
        paint.quad(p, Vec3::Y, p.map(|q| Vec2::new(q.x, q.z)));
    };
    let mark = marks::FIRST.0;
    let (x0, middle) = (ROOM.0.0, (plant::SECOND_X + ROOM.0.1) * 0.5);
    let turn = 4.55;
    flat((x0, 4.95 + half), (-mark - half, -mark + half), FLOOR);
    flat(
        (4.95 - half, 4.95 + half),
        (-mark + half, turn + half),
        FLOOR,
    );
    flat(
        (4.95 + half, middle + half),
        (turn - half, turn + half),
        FLOOR,
    );
    flat(
        (middle - half, middle + half),
        (turn + half, ROOM.1.1),
        FLOOR,
    );
    let ((_, lx1), (lz0, lz1), _) = plant::LOBBY;
    let run = (lz0 + lz1) * 0.5;
    let door = (door::OPENING.0 + door::OPENING.1) * 0.5;
    flat((door - half, door + half), (run + half, lz1 - 0.03), 0.0);
    flat((door - half, lx1), (run - half, run + half), 0.0);
    for (x, z, y) in plant::treads() {
        if x.1 - x.0 < 0.3 {
            flat(x, (run - half, run + half), y);
        } else if z.1 - z.0 < 0.3 {
            flat((middle - half, middle + half), z, y);
        } else {
            flat((x.0, middle + half), (run - half, run + half), y);
            flat((middle - half, middle + half), (z.0, run - half), y);
        }
    }
    // The risers.
    for k in 0..9 {
        let (x, y) = (lx1 + k as f32 * plant::GOING + lift, -(k as f32) * RISE);
        let p = [
            Vec3::new(x, y - RISE, run + half),
            Vec3::new(x, y - RISE, run - half),
            Vec3::new(x, y - 0.012, run - half),
            Vec3::new(x, y - 0.012, run + half),
        ];
        paint.quad(p, Vec3::X, p.map(|q| Vec2::new(q.z, q.y)));
    }
    for k in 0..5 {
        let (z, y) = (
            lz0 - k as f32 * plant::TURN - lift,
            LANDING_Y - k as f32 * RISE,
        );
        let p = [
            Vec3::new(middle + half, y - RISE, z),
            Vec3::new(middle - half, y - RISE, z),
            Vec3::new(middle - half, y - 0.012, z),
            Vec3::new(middle + half, y - 0.012, z),
        ];
        paint.quad(p, Vec3::NEG_Z, p.map(|q| Vec2::new(q.x, q.y)));
    }
    let blue = set.baths.stuff.paint(0x2c4a86);
    for mesh in paint.finish() {
        set.baths.works("plant-lane", mesh, blue);
    }
}
