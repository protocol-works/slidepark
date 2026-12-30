//! The inside of a tramcar: matchboard dado, slatted benches on iron standards, brass rails
//! with leather straps, lamp globes, ceiling ribs, advertisement cards and the driving
//! controls. Also the colliders of the car that can be boarded.

use std::f32::consts::PI;

use relic::prelude::*;

use super::kit::{Local, Rng};
use super::tram::{
    BULKHEAD, BULKHEAD_DOOR, CANT, CROWN, Car, CarParts, DOORWAY, EAVE, FLOOR, HALF_LEN, HALF_WID,
    STEP, WAIST, roof_section,
};

/// Fits out `car`.
pub(super) fn fit(p: &mut CarParts, car: &Car, rng: &mut Rng) {
    let m = car.at;
    let wreck = car.wreck;
    let v = Vec3::new;
    macro_rules! on {
        ($part:ident) => {
            Local {
                part: &mut p.$part,
                m,
            }
        };
    }
    let saloon = BULKHEAD * 2.0;

    // Slatted mats down the aisle, worn and gapped.
    for k in 0..8 {
        if wreck && rng.chance(0.2) {
            continue;
        }
        on!(slat).bx(
            v(-0.35 + k as f32 * 0.1, FLOOR + 0.012, 0.0),
            v(0.07, 0.024, saloon - 0.5),
        );
    }
    // Brass tread plates in the bulkhead doors.
    for end in [-1.0_f32, 1.0] {
        on!(brass).bx(
            v(0.0, FLOOR + 0.004, end * BULKHEAD),
            v(BULKHEAD_DOOR * 2.0, 0.008, 0.16),
        );
    }

    let bay = saloon / 6.0;
    for side in [-1.0_f32, 1.0] {
        let wall = side * (HALF_WID - 0.034);
        // Matchboard dado with a skirting and a capping rail under the windows.
        on!(wood).bx(
            v(wall, (FLOOR + WAIST) * 0.5, 0.0),
            v(0.022, WAIST - FLOOR, saloon - 0.1),
        );
        on!(wood).bx(
            v(wall - side * 0.018, FLOOR + 0.06, 0.0),
            v(0.02, 0.12, saloon - 0.1),
        );
        on!(wood).bx(
            v(wall - side * 0.03, WAIST + 0.005, 0.0),
            v(0.085, 0.035, saloon - 0.1),
        );
        // Window pillars cased in varnished wood, and the cove board above the windows.
        for i in 0..=6 {
            let z = -BULKHEAD + bay * i as f32;
            on!(wood).bx(
                v(wall - side * 0.012, (WAIST + CANT) * 0.5, z),
                v(0.03, CANT - WAIST, 0.07),
            );
        }
        on!(wood).bx(
            v(wall - side * 0.01, CANT - 0.015, 0.0),
            v(0.04, 0.05, saloon - 0.1),
        );
        // Advertisement cards along the cove: intact and framed on the working tram to match
        // the ride car's enamel frieze, sparse on the wreck.
        if !wreck {
            on!(wood).bx(
                v(wall - side * 0.09, 2.8, 0.0),
                v(0.026, 0.028, saloon - 0.12),
            );
        }
        for i in 0..6 {
            if wreck && rng.chance(0.6) {
                continue;
            }
            let z = -BULKHEAD + bay * (i as f32 + 0.5) + if wreck { rng.jitter(0.05) } else { 0.0 };
            let (u, w, t, h) = if wreck {
                (
                    rng.range(0.0, 0.6),
                    rng.range(0.25, 0.4),
                    rng.range(0.05, 0.6),
                    0.3,
                )
            } else {
                let col = (i % 2) as f32 * 0.5;
                let row = ((i / 2) % 3) as f32 * 0.33;
                (col + 0.02, 0.46, row + 0.02, 0.29)
            };
            let card_y = if wreck { 2.74 } else { 2.7 };
            let card_half_z = if wreck { 0.4 } else { bay * 0.46 };
            let card_up = if wreck {
                v(-side * 0.035, 0.085, 0.0)
            } else {
                v(-side * 0.045, 0.105, 0.0)
            };
            on!(cards).card(
                v(wall - side * 0.06, card_y, z),
                v(0.0, 0.0, -side * card_half_z),
                card_up,
                [u, t, u + w, t + h],
            );
        }

        // Bench: seat and back slats on cast standards, with a shaped end board.
        for k in 0..5 {
            if wreck && rng.chance(0.2) {
                continue;
            }
            let dip = if k == 0 { -0.012 } else { 0.0 };
            on!(slat).bx(
                v(side * (0.66 + k as f32 * 0.082), FLOOR + 0.45 + dip, 0.0),
                v(0.066, 0.024, saloon - 0.3),
            );
        }
        for k in 0..4 {
            if wreck && rng.chance(0.25) {
                continue;
            }
            on!(slat).bx(
                v(
                    side * (1.035 - k as f32 * 0.012),
                    FLOOR + 0.57 + k as f32 * 0.1,
                    0.0,
                ),
                v(0.022, 0.078, saloon - 0.3),
            );
        }
        for k in 0..7 {
            let z = -3.45 + k as f32 * 1.15;
            // Front leg with a spread foot, a bearer under the slats and a brace to the wall.
            on!(iron).beam(
                v(side * 0.66, FLOOR, z),
                v(side * 0.7, FLOOR + 0.43, z),
                0.03,
                0.045,
            );
            on!(iron).bx(v(side * 0.655, FLOOR + 0.012, z), v(0.11, 0.024, 0.07));
            on!(iron).bx(v(side * 0.85, FLOOR + 0.425, z), v(0.42, 0.028, 0.03));
            on!(iron).beam(
                v(side * 0.72, FLOOR + 0.4, z),
                v(side * 1.04, FLOOR + 0.12, z),
                0.02,
                0.03,
            );
            on!(iron).beam(
                v(side * 1.03, FLOOR + 0.43, z),
                v(side * 0.99, FLOOR + 0.95, z),
                0.025,
                0.03,
            );
        }
        for end in [-1.0_f32, 1.0] {
            let z = end * (BULKHEAD - 0.12);
            on!(wood).bx(v(side * 0.85, FLOOR + 0.36, z), v(0.46, 0.72, 0.03));
            on!(wood).bxr(
                v(side * 0.8, FLOOR + 0.75, z),
                v(0.4, 0.06, 0.05),
                Quat::from_rotation_z(side * 0.12),
            );
            // A brass stanchion from the bench end to the cant rail.
            on!(brass).rod(
                v(side * 0.63, FLOOR + 0.46, z),
                v(side * 0.63, CANT + 0.06, z),
                0.014,
                8,
            );
            on!(brass).ball(v(side * 0.63, FLOOR + 0.46, z), 0.024, 8);
        }

        // Hand rail on brackets, with leather straps.
        let rail = v(side * 0.5, 2.6, 0.0);
        on!(brass).rod(
            rail - Vec3::Z * (BULKHEAD - 0.1),
            rail + Vec3::Z * (BULKHEAD - 0.1),
            0.014,
            8,
        );
        for i in 0..=6 {
            let z = (-BULKHEAD + 0.12 + (saloon - 0.24) * i as f32 / 6.0).clamp(-3.58, 3.58);
            on!(brass).pipe(
                &[
                    v(side * 0.5, 2.6, z),
                    v(side * 0.5, 2.72, z),
                    v(side * 0.74, 2.9, z),
                ],
                0.008,
                5,
            );
        }
        for k in 0..9 {
            if wreck && rng.chance(0.35) {
                continue;
            }
            let z = -3.2 + k as f32 * 0.8 + rng.jitter(0.04);
            let swing = rng.jitter(if wreck { 0.07 } else { 0.025 });
            let top = v(side * 0.5, 2.6, z);
            let grip = v(side * 0.5 + swing, 2.31, z + rng.jitter(0.015));
            on!(leather).torus(top, Vec3::Z, 0.022, 0.006, (8, 4));
            on!(leather).beam(top - Vec3::Y * 0.02, grip + Vec3::Y * 0.05, 0.026, 0.005);
            on!(leather).torus(grip, Vec3::X, 0.05, 0.009, (26, 6));
        }
    }

    // Ceiling ribs under the roof boards.
    for i in 0..=12 {
        let z = -BULKHEAD + saloon * i as f32 / 12.0;
        let arc = roof_section(z, 0.955, 0.065);
        for pair in arc.windows(2) {
            on!(wood).beam(pair[0], pair[1], 0.035, 0.03);
        }
    }
    // Lamps: opal globes on brass roses down the centre line.
    for k in 0..7 {
        let z = -4.5 + k as f32 * 1.5;
        let rose = v(0.0, CROWN - 0.11, z);
        on!(brass).tube(
            rose + Vec3::Y * 0.02,
            rose - Vec3::Y * 0.015,
            0.07,
            0.05,
            12,
            true,
        );
        on!(brass).tube(
            rose - Vec3::Y * 0.015,
            rose - Vec3::Y * 0.07,
            0.022,
            0.03,
            8,
            true,
        );
        if wreck && rng.chance(0.45) {
            continue;
        }
        on!(globe).ball(rose - Vec3::Y * 0.13, 0.068, 12);
    }

    // The bulkheads: glazed above the waist, cased door posts.
    for end in [-1.0_f32, 1.0] {
        let z = end * BULKHEAD;
        for side in [-1.0_f32, 1.0] {
            let w = HALF_WID - BULKHEAD_DOOR;
            let x = side * (BULKHEAD_DOOR + w * 0.5);
            if !(wreck && rng.chance(0.6)) {
                let q = [
                    v(x - w * 0.5 + 0.06, WAIST + 0.04, z),
                    v(x + w * 0.5 - 0.04, WAIST + 0.04, z),
                    v(x + w * 0.5 - 0.04, CANT - 0.04, z),
                    v(x - w * 0.5 + 0.06, CANT - 0.04, z),
                ];
                let uv = [Vec2::Y, Vec2::ONE, Vec2::X, Vec2::ZERO];
                if wreck {
                    on!(grimy).quad(q, uv);
                } else {
                    on!(glass).quad(q, uv);
                }
            }
            // Panelling: a raised field in a frame on the saloon face.
            for (dy, h) in [(0.3, 0.42), (0.74, 0.3)] {
                on!(wood).bx(v(x, FLOOR + dy, z - end * 0.03), v(w - 0.14, h, 0.016));
            }
            on!(wood).bx(v(x, CANT - 0.02, z), v(w, 0.05, 0.06));
        }
        on!(wood).bx(
            v(0.0, CANT + 0.05, z - end * 0.03),
            v(BULKHEAD_DOOR * 2.0 + 0.16, 0.09, 0.03),
        );

        // Driving position: brass-collared master controller with notched top quadrant & S-crank
        // throttle, tied by twin iron brackets to the 5-spoke brass handbrake column, plus pedal.
        let cz = end * 4.72;
        let c = v(-0.26, FLOOR, cz);
        // Flared cast-iron floor flange + cylindrical controller column + brass collar bands.
        on!(iron).tube(c, c + Vec3::Y * 0.055, 0.19, 0.165, 18, true);
        on!(iron).tube(
            c + Vec3::Y * 0.055,
            c + Vec3::Y * 0.78,
            0.132,
            0.128,
            18,
            true,
        );
        for y in [0.14_f32, 0.74] {
            on!(brass).tube(
                c + Vec3::Y * y,
                c + Vec3::Y * (y + 0.045),
                0.144,
                0.144,
                18,
                true,
            );
        }
        // D-shaped brass top quadrant plate with raised detent notches around the arc.
        on!(brass).tube(
            c + Vec3::Y * 0.785,
            c + Vec3::Y * 0.855,
            0.175,
            0.17,
            20,
            true,
        );
        on!(brass).bx(c + v(0.0, 0.82, -end * 0.065), v(0.32, 0.068, 0.17));
        for n in 0..9 {
            let a = -0.9 + n as f32 * 0.225;
            let p = c + v(a.sin() * 0.145, 0.86, end * a.cos() * 0.145);
            on!(brass).bx(p, v(0.012, 0.012, 0.018));
        }
        // Central brass spindle + S-curved throttle crank + turned hardwood vertical grip.
        on!(brass).tube(
            c + Vec3::Y * 0.855,
            c + Vec3::Y * 0.925,
            0.042,
            0.032,
            12,
            true,
        );
        let elbow = c + v(0.11, 0.92, -end * 0.06);
        let grip = c + v(0.22, 0.955, -end * 0.12);
        on!(brass).beam(c + Vec3::Y * 0.91, elbow, 0.028, 0.015);
        on!(brass).beam(elbow, grip, 0.024, 0.014);
        on!(wood).tube(grip, grip + Vec3::Y * 0.095, 0.022, 0.015, 10, true);
        // Twin cast-iron tie-brackets linking the controller pedestal to the handbrake column.
        let hb = v(0.22, FLOOR, cz + end * 0.06);
        for y in [0.24_f32, 0.62] {
            on!(iron).beam(c + Vec3::Y * y, hb + Vec3::Y * y, 0.028, 0.04);
        }
        // Handbrake column, vertical ratchet bar, and 5-spoke brass handbrake wheel.
        on!(iron).tube(hb, hb + Vec3::Y * 0.06, 0.075, 0.055, 12, true);
        on!(iron).rod(hb, hb + Vec3::Y * 0.88, 0.022, 10);
        on!(brass).bx(hb + v(-0.065, 0.43, 0.0), v(0.016, 0.36, 0.022));
        let wheel = hb + Vec3::Y * 0.89;
        on!(brass).torus(wheel, Vec3::Y, 0.175, 0.016, (22, 7));
        on!(brass).tube(
            wheel - Vec3::Y * 0.02,
            wheel + Vec3::Y * 0.03,
            0.036,
            0.028,
            12,
            true,
        );
        for k in 0..5 {
            let a = k as f32 * 2.0 * PI / 5.0;
            let r = v(a.cos() * 0.17, 0.0, a.sin() * 0.17);
            on!(brass).rod(wheel, wheel + r, 0.01, 6);
        }
        on!(iron).bxr(
            v(0.05, FLOOR + 0.03, cz - end * 0.05),
            v(0.09, 0.02, 0.14),
            Quat::from_rotation_x(end * 0.3),
        );
        // Dash rail and a bell cord across the platform ceiling.
        on!(brass).rod(
            v(-0.9, WAIST + 0.12, end * 4.9),
            v(0.9, WAIST + 0.12, end * 4.9),
            0.012,
            6,
        );
        on!(leather).rod(
            v(0.3, CANT - 0.03, end * 3.8),
            v(0.3, CANT - 0.09, end * 4.9),
            0.004,
            4,
        );
    }
    on!(leather).rod(
        v(0.3, CANT + 0.02, -3.7),
        v(0.3, CANT + 0.02, 3.7),
        0.004,
        4,
    );
}

/// The solid parts of a car the player can board: its floor first, then its other steps, walls with doorways,
/// benches and roof; and the step to the platform one gets in by.
pub(super) fn boardable(at: Vec3) -> [Vec<crate::zone::Collider>; 2] {
    let (mut car, mut step) = (Vec::new(), Vec::new());
    let mut solid = |a: Vec3, b: Vec3| car.push(crate::zone::Collider::aabb(at + a, at + b));
    let v = Vec3::new;
    // Everything under the floor, and the roof.
    solid(v(-HALF_WID, 0.0, -HALF_LEN), v(HALF_WID, FLOOR, HALF_LEN));
    for side in [-1.0_f32, 1.0] {
        let (x0, x1) = (side * (HALF_WID - 0.06), side * HALF_WID);
        solid(
            v(x0.min(x1), FLOOR, -BULKHEAD),
            v(x0.max(x1), EAVE, BULKHEAD),
        );
        // Benches.
        let (b0, b1) = (side * 0.62, side * HALF_WID);
        solid(
            v(b0.min(b1), FLOOR, -BULKHEAD + 0.12),
            v(b0.max(b1), FLOOR + 0.5, BULKHEAD - 0.12),
        );
        for end in [-1.0_f32, 1.0] {
            // Corner of the platform beyond the doorway, and the step board. Whoever stands on the platform is kept
            // a hand's breadth further from the posts of the doorway, or one of them is half of all they see.
            let (x0, x1) = (side * (HALF_WID - 0.18), x1);
            let (z0, z1) = (end * DOORWAY.1, end * HALF_LEN);
            solid(
                v(x0.min(x1), FLOOR, z0.min(z1)),
                v(x0.max(x1), EAVE, z0.max(z1)),
            );
            let (z0, z1) = (end * BULKHEAD, end * DOORWAY.0);
            solid(
                v(x0.min(x1), FLOOR, z0.min(z1)),
                v(x0.max(x1), EAVE, z0.max(z1)),
            );
            let (s0, s1) = (side * HALF_WID, side * (HALF_WID + 0.36));
            let (z0, z1) = (end * (DOORWAY.0 - 0.03), end * (DOORWAY.1 + 0.03));
            let board = (
                v(s0.min(s1), 0.0, z0.min(z1)),
                v(s0.max(s1), STEP, z0.max(z1)),
            );
            if side < 0.0 && end > 0.0 {
                step.push(crate::zone::Collider::aabb(at + board.0, at + board.1));
            } else {
                solid(board.0, board.1);
            }
            // Bulkhead either side of its door.
            let (p0, p1) = (side * BULKHEAD_DOOR, side * HALF_WID);
            let (z0, z1) = (end * (BULKHEAD - 0.04), end * (BULKHEAD + 0.04));
            solid(
                v(p0.min(p1), FLOOR, z0.min(z1)),
                v(p0.max(p1), EAVE, z0.max(z1)),
            );
        }
    }
    for end in [-1.0_f32, 1.0] {
        let (z0, z1) = (end * (HALF_LEN - 0.08), end * (HALF_LEN + 0.15));
        solid(
            v(-HALF_WID, FLOOR, z0.min(z1)),
            v(HALF_WID, EAVE, z0.max(z1)),
        );
        // Lintel over the bulkhead door and over the doorways.
        let (z0, z1) = (end * (BULKHEAD - 0.04), end * (BULKHEAD + 0.04));
        solid(
            v(-HALF_WID, CANT, z0.min(z1)),
            v(HALF_WID, EAVE, z0.max(z1)),
        );
    }
    solid(
        v(-HALF_WID, EAVE, -HALF_LEN),
        v(HALF_WID, CROWN + 0.3, HALF_LEN),
    );
    [car, step]
}
