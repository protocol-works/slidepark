//! What is there to be played with: the wind machine, the sheet of thunder, the fish; and the reel.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::{at, v};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::{Stuff, unshadowed};
use crate::zone::Collider;
use crate::zones::pier::plan::{CRATE, SHEET, WIND};
use crate::zones::pier::shell::Set;

/// The lost reel, on its edge: two flanges with holes to look through, and the film between them.
pub fn reel(set: &mut Set<'_>, stuff: &Stuff, home: Pose3) -> NodeId {
    let mut parts = Parts::new();
    for x in [-0.024_f32, 0.024] {
        parts
            .ring(Vec3::X * x, Vec3::X, 0.19, 0.009)
            .ring(Vec3::X * x, Vec3::X, 0.055, 0.007);
        for k in 0..5_u8 {
            let turn = Quat::from_rotation_x(f32::from(k) * TAU / 5.0);
            parts.cuboid(
                v(0.004, 0.14, 0.036),
                Vec3::X * x + turn * v(0.0, 0.12, 0.0),
                turn,
            );
        }
    }
    let film = [(0.03, -0.019), (0.15, -0.019), (0.15, 0.019), (0.03, 0.019)];
    parts.turned(&film, 32, Vec3::ZERO, Quat::from_rotation_z(FRAC_PI_2));
    parts.spawn(set.scene, stuff.metal(0xb9bdc0, 0.3), "reel", home)
}

/// The wind machine: a drum of slats on a trestle, with a cloth over it that howls.
pub fn wind(set: &mut Set<'_>) -> NodeId {
    let mut frame = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let x = WIND.x + side * 0.62;
        for z in [-0.42_f32, 0.42] {
            let (a, b) = (v(x, 0.0, WIND.z + z), v(x, WIND.y, WIND.z + z * 0.12));
            frame.cuboid(
                v(0.07, (b - a).length(), 0.07),
                (a + b) * 0.5,
                Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y)),
            );
        }
        frame.cuboid(v(0.06, 0.07, 0.78), v(x, 0.28, WIND.z), Quat::IDENTITY);
        // Top axle pillow-block cap and diagonal foot gussets.
        frame.cuboid(v(0.09, 0.08, 0.16), v(x, WIND.y + 0.01, WIND.z), Quat::IDENTITY);
        for z in [-0.30_f32, 0.30] {
            frame.cuboid(v(0.085, 0.03, 0.12), v(x, 0.015, WIND.z + z * 1.4), Quat::IDENTITY);
        }
    }
    frame.cuboid(v(1.24, 0.06, 0.06), v(WIND.x, 0.28, WIND.z), Quat::IDENTITY);
    // Wooden anchor bar at the back of the trestle where the howling canvas is tacked.
    frame.cuboid(v(1.24, 0.05, 0.05), v(WIND.x, WIND.y - 0.36, WIND.z - 0.38), Quat::IDENTITY);
    set.trim(frame, set.skins.timber, "wind-frame");
    let mut drum = Parts::new();
    for k in 0..14_u8 {
        let a = f32::from(k) / 14.0 * TAU;
        let turn = Quat::from_rotation_x(-a);
        drum.cuboid(v(1.05, 0.035, 0.05), turn * v(0.0, 0.0, 0.38), turn);
    }
    for x in [-0.5_f32, 0.0, 0.5] {
        drum.ring(Vec3::X * x, Vec3::X, 0.35, 0.02);
        for k in 0..3_u8 {
            let turn = Quat::from_rotation_x(f32::from(k) * TAU / 6.0);
            drum.cuboid(v(0.03, 0.05, 0.7), Vec3::X * x, turn);
        }
    }
    // The crank, on the side of the room.
    drum.rod(v(-0.7, 0.0, 0.0), v(0.74, 0.0, 0.0), 0.022, 10)
        .cuboid(v(0.03, 0.05, 0.3), v(0.73, 0.0, 0.13), Quat::IDENTITY)
        .rod(v(0.73, 0.0, 0.26), v(0.9, 0.0, 0.26), 0.022, 10);
    let drum = drum.spawn(set.scene, set.skins.ply, "wind-drum", at(WIND));
    set.loose.push(drum);
    let mut cloth = Parts::new();
    cloth.sheet(6, 26, |a, b| {
        let turn = -1.35 + b * 3.9;
        let r = 0.432 + 0.008 * (a * 9.0 + b * 5.0).sin();
        let hang = (b - 0.82).max(0.0) * 1.6;
        let x = (a - 0.5) * 0.92;
        let turn = turn.min(1.85);
        (
            WIND + v(x, turn.cos() * r - hang, turn.sin() * r),
            [x, b * 1.7],
        )
    });
    // Weighted hem rod along the bottom of the hanging canvas tail.
    let end_turn = 1.85_f32;
    let end_y = end_turn.cos() * 0.432 - 0.18 * 1.6;
    let end_z = end_turn.sin() * 0.432;
    cloth.rod(
        WIND + v(-0.47, end_y, end_z),
        WIND + v(0.47, end_y, end_z),
        0.015,
        8,
    );
    set.trim(
        cloth,
        set.skins.canvas.with_double_sided(true),
        "wind-cloth",
    );
    set.colliders
        .push(Collider::cuboid(WIND.with_y(0.7), v(1.3, 1.4, 0.8)));
    drum
}

/// A sheet of steel on two chains in a frame, with a handle along its foot. It has been shaken often.
pub fn thunder(set: &mut Set<'_>, steel: StandardMaterial) -> [NodeId; 2] {
    let mut frame = Parts::new();
    for side in [-1.0_f32, 1.0] {
        let x = SHEET.x + side * 0.68;
        // On its end, for the grain.
        let up = Quat::from_rotation_z(FRAC_PI_2);
        frame.cuboid(v(2.5, 0.09, 0.09), v(x, 1.25, SHEET.z), up);
        frame.cuboid(v(0.08, 0.08, 0.9), v(x, 0.04, SHEET.z), Quat::IDENTITY);
        for z in [-1.0_f32, 1.0] {
            let (a, b) = (v(x, 0.08, SHEET.z + z * 0.4), v(x, 0.62, SHEET.z));
            frame.rod(a, b, 0.025, 6);
        }
        // Top corner knee-brace into the header beam.
        frame.rod(
            v(x, 2.08, SHEET.z),
            v(x - side * 0.34, 2.42, SHEET.z),
            0.024,
            6,
        );
    }
    frame.cuboid(v(1.5, 0.1, 0.09), v(SHEET.x, 2.45, SHEET.z), Quat::IDENTITY);
    set.trim(frame, set.skins.timber, "thunder-frame");
    let mut sheet = Parts::new();
    for side in [-1.0_f32, 1.0] {
        sheet.sheet(28, 44, |a, b| {
            let x = (a - 0.5) * 1.0 * side;
            let y = -0.22 - 1.72 * b;
            let bend = 0.045 * (y * 3.1 + 0.6).sin() + 0.018 * (x * 7.0 + y * 2.0).sin();
            // Knees, elbows and one whole scene painter.
            let dent = |at: Vec2, r: f32, deep: f32| {
                deep * (-(Vec2::new(x, y) - at).length_squared() / (r * r)).exp()
            };
            let knocks = dent(Vec2::new(0.21, -1.32), 0.17, 0.035)
                + dent(Vec2::new(-0.27, -1.05), 0.12, -0.028)
                + dent(Vec2::new(0.05, -0.62), 0.10, 0.018)
                + dent(Vec2::new(-0.12, -1.62), 0.13, 0.024)
                + dent(Vec2::new(0.38, -0.86), 0.09, -0.02);
            // One corner has been trodden on.
            let bent = 0.13 * ((-x - 0.32).max(0.0) * (-y - 1.62).max(0.0) * 14.0).min(1.0);
            let at = v(x, y, bend + knocks + bent + side * -0.001);
            (at, [0.5 - x * side, b])
        });
        sheet
            .rod(v(side * 0.4, 0.0, 0.0), v(side * 0.4, -0.25, 0.0), 0.008, 6)
            .ring(v(side * 0.4, -0.02, 0.0), Vec3::Z, 0.022, 0.006)
            .ring(v(side * 0.4, -0.24, 0.0), Vec3::Z, 0.022, 0.006);
        // Grommet ring where each handle rope loop passes through the sheet.
        sheet.ring(v(side * 0.25, -1.29, 0.02), Vec3::Z, 0.018, 0.005);
    }
    let hangs = v(SHEET.x, 2.4, SHEET.z);
    let node = sheet.spawn(set.scene, steel, "thunder-sheet", at(hangs));
    // A broomstick on two loops of rope, to shake it by.
    let mut handle = Parts::new();
    let y = -1.36;
    handle.rod(v(-0.31, y, 0.13), v(0.31, y, 0.13), 0.019, 12);
    for x in [-0.25_f32, 0.25] {
        handle.bent(
            &[
                v(x, y + 0.07, 0.015),
                v(x, y + 0.04, 0.12),
                v(x, y - 0.025, 0.145),
                v(x, y - 0.02, 0.10),
                v(x, y + 0.05, 0.02),
            ],
            0.009,
            6,
        );
    }
    let handle = handle.spawn(set.scene, set.skins.timber, "thunder-sheet", at(hangs));
    set.loose.extend([node, handle]);
    set.colliders
        .push(Collider::cuboid(SHEET.with_y(1.2), v(1.5, 2.4, 0.25)));
    [node, handle]
}

/// Fish `index` of plywood: flat, sawn out and painted on both sides.
pub fn fish(scene: &mut Scene, stuff: &Stuff, index: usize) -> Item {
    let hue = [0xe07a2c_u32, 0x3f86b5, 0xd8b23a][index % 3];
    let mut body = Parts::new();
    let outline = |a: f32| {
        // Along the back or the belly from nose to tail, and the fork.
        let k = a;
        let girth = 0.085 * (k * 3.6).min(1.0).sqrt() * (1.0 - ease_to(k, 0.62)) + 0.012;
        let tail = if k > 0.74 { (k - 0.74) * 0.36 } else { 0.0 };
        girth + tail
    };
    for side in [-1.0_f32, 1.0] {
        body.sheet(26, 4, |a, b| {
            let a = if side > 0.0 { a } else { 1.0 - a };
            let y = (b - 0.5) * 2.0 * outline(a);
            let notch = if a > 0.92 {
                (1.0 - (b - 0.5).abs() * 2.0) * (a - 0.92) * 0.9
            } else {
                0.0
            };
            (
                v(side * 0.007, y, (a - 0.42) * 0.42 - notch),
                [a * 0.4, b * 0.2],
            )
        });
    }
    let fin = Quat::from_rotation_x(0.5);
    body.cuboid(v(0.013, 0.07, 0.09), v(0.0, 0.085, -0.02), fin);
    let mut marks = Parts::new();
    for side in [-1.0_f32, 1.0] {
        marks.egg(
            v(0.003, 0.016, 0.016),
            v(side * 0.0085, 0.018, -0.12),
            Quat::IDENTITY,
        );
        for k in 0..3_u8 {
            let z = -0.055 + 0.05 * f32::from(k);
            marks.cuboid(
                v(0.002, 0.11 - 0.024 * f32::from(k), 0.012),
                v(side * 0.0085, 0.0, z),
                Quat::from_rotation_x(0.12),
            );
        }
    }
    let home = Pose3::new(
        CRATE
            + v(
                -0.34 + 0.34 * index as f32,
                1.02 + 0.13 * (index % 2) as f32,
                0.1 - 0.1 * index as f32,
            ),
        Quat::from_rotation_y(1.3 + 0.25 * index as f32),
    );
    let body = body.spawn(
        scene,
        stuff.paint(hue).with_double_sided(false),
        "fish",
        home,
    );
    let marks = marks.spawn(scene, stuff.matt(0xf3efe2), "fish-marks", home);
    let marks = unshadowed(scene, marks);
    Item {
        name: "plywood fish",
        parts: vec![body, marks],
        half: v(0.03, 0.09, 0.2),
        home,
        mass: 0.4,
        hold: Quat::from_rotation_y(FRAC_PI_2),
        nature: Nature::PLAIN.with_density(0.5),
    }
}

/// From nothing at `from` to one at the end.
fn ease_to(k: f32, from: f32) -> f32 {
    let k = ((k - from) / (1.0 - from)).clamp(0.0, 1.0);
    k * (2.0 - k) * 0.92 + 0.35 * ((k * 5.0).min(1.0)) * (1.0 - k)
}
