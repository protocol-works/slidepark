//! What the film of 1936 is made with: a camera on its tripod, and two lamps on stands.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::stage::{BOARD, CAMERA, LAMPS};
use crate::interact::kit::Parts;

/// A round thing from its outline, about `Y`.
type Outline<'a> = &'a [(f32, f32)];

/// The camera, that looks at the board: its body in `black`, what is bare metal on it in `bright` and its legs in
/// `timber`.
pub fn camera(black: &mut Parts, bright: &mut Parts, timber: &mut Parts) {
    let aim = Quat::from_rotation_arc(Vec3::NEG_Z, (BOARD - CAMERA).normalize());
    let part = |x: f32, y: f32, z: f32| CAMERA + aim * Vec3::new(x, y, z);
    let mut bar = |size: Vec3, x: f32, y: f32, z: f32| {
        black.block(size, (size.min_element() * 0.3).min(0.008), part(x, y, z), aim);
    };
    // The body is a box with a door on either side, a plate in front that carries the lens, and a base.
    bar(Vec3::new(0.150, 0.250, 0.340), 0.0, 0.0, 0.0);
    bar(Vec3::new(0.172, 0.024, 0.362), 0.0, -0.128, 0.0);
    bar(Vec3::new(0.166, 0.018, 0.356), 0.0, 0.126, 0.0);
    bar(Vec3::new(0.128, 0.190, 0.026), 0.0, 0.0, -0.182);
    for side in [-1.0_f32, 1.0] {
        bar(Vec3::new(0.012, 0.196, 0.286), side * 0.079, -0.002, 0.004);
        bar(Vec3::new(0.010, 0.150, 0.236), side * 0.086, -0.002, 0.004);
    }
    // The hood before the lens, open in front.
    for side in [-1.0_f32, 1.0] {
        bar(Vec3::new(0.005, 0.104, 0.100), side * 0.068, 0.02, -0.320);
        bar(Vec3::new(0.138, 0.005, 0.100), 0.0, 0.02 + side * 0.052, -0.320);
    }
    // The finder along the left side, with a cup for the eye, and what counts the feet of film at the back.
    bar(Vec3::new(0.034, 0.044, 0.250), -0.112, 0.062, -0.030);
    bar(Vec3::new(0.050, 0.060, 0.016), -0.112, 0.062, -0.160);
    // The bridge the two drums stand on.
    bar(Vec3::new(0.070, 0.026, 0.300), 0.0, 0.142, 0.010);
    let lens = aim * Quat::from_rotation_x(-FRAC_PI_2);
    let across = aim * Quat::from_rotation_z(-FRAC_PI_2);
    let barrel: Outline = &[
        (0.0, 0.0),
        (0.046, 0.0),
        (0.046, 0.022),
        (0.036, 0.024),
        (0.036, 0.040),
        (0.041, 0.042),
        (0.041, 0.060),
        (0.034, 0.062),
        (0.030, 0.040),
        (0.0, 0.036),
    ];
    black.turned(barrel, 30, part(0.0, 0.02, -0.194), lens);
    for (r, z) in [(0.0465, -0.205), (0.0415, -0.246), (0.035, -0.2575)] {
        bright.ring(part(0.0, 0.02, z), aim * Vec3::Z, r, 0.0016);
    }
    black.turned(
        &[(0.0, 0.0), (0.019, 0.0), (0.026, 0.020), (0.024, 0.030), (0.0, 0.022)],
        20,
        part(-0.112, 0.062, 0.095),
        aim * Quat::from_rotation_x(FRAC_PI_2),
    );
    // The two drums of film: a rim, ribs that run in to the middle, and a nut.
    let side: Outline = &[
        (0.0, -0.027),
        (0.108, -0.027),
        (0.111, -0.031),
        (0.122, -0.031),
        (0.125, -0.026),
        (0.125, 0.026),
        (0.122, 0.031),
        (0.111, 0.031),
        (0.108, 0.027),
        (0.034, 0.027),
        (0.031, 0.034),
        (0.0, 0.034),
    ];
    for (k, z) in [-0.118_f32, 0.138].into_iter().enumerate() {
        let hub = Vec3::new(0.0, 0.278, z);
        black.turned(side, 40, part(0.0, hub.y, hub.z), across);
        for face in [-1.0_f32, 1.0] {
            for rib in 0..6 {
                let a = (rib as f32 + 0.3 * k as f32) * TAU / 6.0;
                let out = Vec3::new(0.0, a.sin(), a.cos());
                let at = hub + out * 0.071 + Vec3::X * face * 0.0275;
                let turn = aim * Quat::from_rotation_arc(Vec3::Y, out);
                black.block(Vec3::new(0.006, 0.074, 0.009), 0.002, CAMERA + aim * at, turn);
                let screw = hub + out * 0.1165 + Vec3::X * face * 0.031;
                bright.bead(0.0034, CAMERA + aim * screw, aim);
            }
            bright.rod(part(face * 0.030, hub.y, z), part(face * 0.044, hub.y, z), 0.011, 6);
        }
    }
    // The belt that turns the one behind.
    black.bent(&[part(0.048, 0.302, 0.138), part(0.052, 0.18, 0.10), part(0.052, 0.10, 0.07)], 0.0035, 6);
    // Its crank, with a wooden grip, and the two dials over it.
    bright
        .rod(part(0.088, -0.03, 0.06), part(0.118, -0.03, 0.06), 0.012, 14)
        .bent(&[part(0.112, -0.03, 0.06), part(0.116, -0.065, 0.066), part(0.116, -0.115, 0.075)], 0.006, 8);
    timber.rod(part(0.118, -0.115, 0.075), part(0.176, -0.115, 0.075), 0.011, 12);
    for (y, z, r) in [(0.055, 0.075, 0.026), (0.055, 0.005, 0.018)] {
        bright.ring(part(0.094, y, z), aim * Vec3::X, r, 0.0028);
        bright.rod(part(0.092, y, z), part(0.094, y + r * 0.7, z), 0.0016, 5);
    }
    // Hinges below the doors, a catch on each, and the screws of the front plate.
    for x in [-0.092_f32, 0.092] {
        for z in [-0.09_f32, 0.10] {
            bright.rod(part(x, -0.104, z - 0.018), part(x, -0.104, z + 0.018), 0.0045, 8);
        }
        bright.block(Vec3::new(0.006, 0.026, 0.012), 0.002, part(x, 0.070, 0.115), aim);
    }
    for (x, y) in [(-0.055, -0.085), (0.055, -0.085), (-0.055, 0.085), (0.055, 0.085)] {
        bright.bead(0.0045, part(x, y, -0.195), aim);
    }
    // A handle to carry it by, over the drums' bridge.
    let hub = CAMERA - Vec3::Y * 0.225;
    black
        .turned(&[(0.0, 0.0), (0.034, 0.0), (0.034, 0.05), (0.066, 0.056), (0.066, 0.086), (0.0, 0.086)], 24, hub, Quat::IDENTITY);
    // The arm that pans it.
    black.rod(hub + Vec3::Y * 0.03, hub + aim * Vec3::new(0.16, -0.11, 0.42), 0.008, 8);
    timber.rod(
        hub + aim * Vec3::new(0.16, -0.11, 0.42),
        hub + aim * Vec3::new(0.196, -0.136, 0.52),
        0.015,
        12,
    );
    for k in 0..3 {
        let a = 0.5 + k as f32 * TAU / 3.0;
        let foot = Vec3::new(CAMERA.x + a.sin() * 0.55, 0.0, CAMERA.z + a.cos() * 0.55);
        let knee = hub.lerp(foot, 0.52);
        for off in [-0.028_f32, 0.028] {
            let across = Vec3::new(a.cos(), 0.0, -a.sin()) * off;
            timber.rod(hub + across, knee + across * 0.75, 0.013, 8);
        }
        // The lower half slides in the upper, and is held by a clamp; a spike stands on the floor.
        timber.rod(hub.lerp(foot, 0.36), foot + Vec3::Y * 0.05, 0.014, 8);
        let along = (foot - hub).normalize();
        bright
            .ring(knee, along, 0.031, 0.006)
            .rod(knee, knee + Vec3::new(a.sin(), 0.0, a.cos()) * 0.055, 0.005, 6)
            .cone(foot + Vec3::Y * 0.055, foot, 0.013, 0.003, 10);
    }
}

/// Two lamps on stands that look at the board, dark, with their doors open: a housing with ribs to cool it and a
/// chimney in `iron`, and the bare metal and the glass of them in `bright`.
pub fn lamps(iron: &mut Parts, bright: &mut Parts) {
    for (at, height) in LAMPS {
        let head = at + Vec3::Y * height;
        let turn = Quat::from_rotation_arc(Vec3::Y, (BOARD - head).normalize());
        let along = turn * Vec3::Y;
        iron.turned(
            &[
                (0.0, -0.250),
                (0.085, -0.246),
                (0.150, -0.205),
                (0.172, -0.150),
                (0.172, 0.120),
                (0.196, 0.124),
                (0.200, 0.132),
                (0.200, 0.158),
                (0.184, 0.160),
                (0.180, 0.140),
            ],
            36,
            head,
            turn,
        );
        // Ribs round the back of it, and the lens in rings like a lighthouse's.
        for k in 0..6 {
            iron.ring(head + along * (-0.145 + 0.040 * k as f32), along, 0.178, 0.0052);
        }
        bright.turned(
            &[
                (0.182, 0.140),
                (0.150, 0.150),
                (0.148, 0.143),
                (0.112, 0.157),
                (0.110, 0.149),
                (0.070, 0.165),
                (0.068, 0.158),
                (0.030, 0.170),
                (0.0, 0.172),
            ],
            36,
            head,
            turn,
        );
        bright.ring(head + along * 0.160, along, 0.192, 0.0055);
        // A chimney on top, with a lid that keeps the light in.
        let up = (Vec3::Y - along * along.y).normalize_or(Vec3::X);
        let stack = head + up * 0.165 - along * 0.05;
        iron.cone(stack, stack + up * 0.075, 0.062, 0.056, 20)
            .cone(stack + up * 0.088, stack + up * 0.108, 0.080, 0.066, 20);
        for k in 0..4 {
            let a = k as f32 * FRAC_PI_2;
            let out = turn * Vec3::new(a.cos(), 0.0, a.sin());
            let side = out.cross(along);
            let hinge = head + along * 0.166 + out * 0.200;
            let far = hinge + (along * 0.8 + out * 0.6) * 0.2;
            iron.strap(&[hinge, far], side, 0.26, 0.004)
                .rod(hinge - side * 0.10, hinge + side * 0.10, 0.0065, 8);
            // The door is stiffened along its edges, and has two rivets at the hinge.
            for edge in [-0.126_f32, 0.126] {
                iron.rod(hinge + side * edge, far + side * edge, 0.0042, 6);
            }
            bright.rod(far - side * 0.13, far + side * 0.13, 0.0035, 6);
            for rivet in [-0.07_f32, 0.07] {
                bright.bead(0.005, hinge.lerp(far, 0.14) + side * rivet, turn);
            }
        }
        // The yoke it tilts in, with a knob at either end.
        iron.bent(
            &[
                head + Vec3::X * 0.215,
                head + Vec3::new(0.21, -0.17, 0.0),
                head - Vec3::Y * 0.265,
                head + Vec3::new(-0.21, -0.17, 0.0),
                head - Vec3::X * 0.215,
            ],
            0.0105,
            8,
        );
        for side in [-1.0_f32, 1.0] {
            let end = head + Vec3::X * side * 0.215;
            bright.rod(head + Vec3::X * side * 0.165, end, 0.010, 10);
            iron.cone(end, end + Vec3::X * side * 0.032, 0.026, 0.022, 8);
        }
        // A stand that pulls out, with a collar where it does.
        let collar = at + Vec3::Y * (height * 0.52);
        iron.rod(at + Vec3::Y * 0.30, collar, 0.019, 12)
            .rod(collar, collar + Vec3::Y * 0.05, 0.028, 12)
            .rod(collar + Vec3::new(0.02, 0.025, 0.0), collar + Vec3::new(0.065, 0.025, 0.0), 0.007, 6);
        bright.rod(collar, head - Vec3::Y * 0.265, 0.0125, 12);
        for k in 0..3 {
            let a = 0.3 + k as f32 * TAU / 3.0;
            let out = Vec3::new(a.sin(), 0.0, a.cos());
            let foot = at + out * 0.5 + Vec3::Y * 0.014;
            iron.rod(at + Vec3::Y * 0.62, foot, 0.011, 8)
                .rod(at + Vec3::Y * 0.34, (at + Vec3::Y * 0.62).lerp(foot, 0.5), 0.006, 6);
        }
        // Its flex hangs from the back, and runs away over the floor.
        let back = head - along * 0.245;
        let down = at + (back - at).with_y(0.0);
        iron.bent(
            &[
                back,
                back - along * 0.07 - Vec3::Y * 0.05,
                down.lerp(at, 0.55) + Vec3::Y * (height * 0.55),
                at + Vec3::new(0.05, 0.40, 0.04),
                at + Vec3::new(0.16, 0.012, 0.22),
                at + Vec3::new(0.55, 0.012, 0.50),
                at + Vec3::new(0.45, 0.012, 1.10),
            ],
            0.0065,
            7,
        );
    }
}
