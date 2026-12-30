//! What is fixed to the near half of the hall, and its lamps: the staff door, the standpipe, the
//! board that names today's slide, and the work lamp somebody left burning at the tenth slide.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::geo::{Cut, hash};
use super::junk::Piles;
use super::paint::Paint;
use super::{HALF_X, NEAR, lost};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zone::Collider;

/// Middle of the board on the near wall, and its size.
pub(super) const BOARD: Vec3 = Vec3::new(-3.2, 1.86, NEAR - 0.03);
pub(super) const BOARD_SIZE: Vec2 = Vec2::new(1.76, 0.9);
/// The standpipe's spout.
pub(super) const SPOUT: Vec3 = Vec3::new(2.55, 0.86, NEAR - 0.3);
/// The tube of the picture lamp over the board.
pub(super) const BOARD_LAMP: Vec3 = Vec3::new(BOARD.x, BOARD.y + 0.62, BOARD.z - 0.2);
/// The bulkhead lamp over the staff door.
pub(super) const DOOR_LAMP: Vec3 = Vec3::new(-HALF_X + 0.1, 2.72, 4.9);
/// The sign over a way out that was bricked up before the hall was opened.
pub(super) const EXIT: Vec3 = Vec3::new(HALF_X - 0.06, 2.48, 0.9);
/// The glass of the work lamp, and what it is pointed at.
pub(super) const WORK_LAMP: Vec3 = Vec3::new(13.2, 1.72, 7.12);
pub(super) const WORK_TARGET: Vec3 = Vec3::new(7.9, 2.25, 2.9);

/// The door that staff came in by: steel, painted, chained.
pub(super) fn door(piles: &mut Piles) {
    let at = Vec3::new(-HALF_X, 0.0, 4.9);
    let face = |z: f32, y: f32, off: f32| at + Vec3::new(off, y, z);
    for z in [-1.0, 1.0] {
        let leaf = Vec3::new(0.045, 2.06, 0.9);
        piles
            .blue
            .block(leaf, 0.006, face(z * 0.455, 1.04, 0.03), Quat::IDENTITY);
        piles.steel.block(
            Vec3::new(0.004, 0.24, 0.84),
            0.001,
            face(z * 0.455, 0.15, 0.055),
            Quat::IDENTITY,
        );
        piles.steel.rod(
            face(z * 0.84, 1.02, 0.11),
            face(z * 0.08, 1.02, 0.11),
            0.016,
            10,
        );
        for end in [0.84, 0.1] {
            piles.steel.block(
                Vec3::new(0.08, 0.1, 0.04),
                0.008,
                face(z * end, 1.02, 0.08),
                Quat::IDENTITY,
            );
        }
        let jamb = Vec3::new(0.1, 2.16, 0.07);
        piles
            .rust
            .block(jamb, 0.008, face(z * 0.945, 1.08, 0.035), Quat::IDENTITY);
        // Three stainless butt hinges per door leaf.
        for hy in [0.32, 1.06, 1.82] {
            piles.steel.rod(
                face(z * 0.905, hy - 0.045, 0.062),
                face(z * 0.905, hy + 0.045, 0.062),
                0.009,
                8,
            );
        }
        // Narrow wired-glass vision panel frame in the upper half of each leaf.
        piles.rubber.cuboid(
            Vec3::new(0.008, 0.56, 0.2),
            face(z * 0.26, 1.56, 0.054),
            Quat::IDENTITY,
        );
        for (dy, dz, h, w) in [
            (0.285, 0.0, 0.022, 0.23),
            (-0.285, 0.0, 0.022, 0.23),
            (0.0, -0.105, 0.56, 0.022),
            (0.0, 0.105, 0.56, 0.022),
        ] {
            piles.steel.cuboid(
                Vec3::new(0.014, h, w),
                face(z * 0.26 + dz, 1.56 + dy, 0.057),
                Quat::IDENTITY,
            );
        }
    }
    // Overhead hydraulic door closer on the right leaf.
    piles.steel.cuboid(
        Vec3::new(0.05, 0.062, 0.24),
        face(0.68, 1.98, 0.075),
        Quat::IDENTITY,
    );
    piles.steel.bent(
        &[
            face(0.58, 2.0, 0.095),
            face(0.48, 2.05, 0.16),
            face(0.54, 2.1, 0.07),
        ],
        0.007,
        6,
    );
    let head = Vec3::new(0.1, 0.07, 1.96);
    piles
        .rust
        .block(head, 0.008, face(0.0, 2.12, 0.035), Quat::IDENTITY);
    let loop_ = |k: i32| {
        let t = k as f32 / 12.0;
        face(-0.24 + 0.48 * t, 1.0 - 0.16 * (t * PI).sin(), 0.145)
    };
    for k in 0..12 {
        let axis = if k % 2 == 0 { Vec3::X } else { Vec3::Y };
        piles.steel.ring(loop_(k), axis, 0.02, 0.005);
    }
    let sign = Cut::new(0.0, 1566.0, 600.0, 150.0);
    piles
        .signs
        .picture(sign, face(0.0, 2.36, 0.012), Vec3::X, Vec2::new(0.96, 0.24));
}

/// Basement electrical conduit runs, junction boxes, and east-wall breaker cabinet.
pub(super) fn infrastructure(piles: &mut Piles) {
    let wall = HALF_X - 0.024;
    // High horizontal galvanized conduit along the east wall feeding the EXIT sign and pump box.
    piles
        .steel
        .rod(Vec3::new(wall, 2.74, -8.4), Vec3::new(wall, 2.74, 7.6), 0.013, 8)
        .rod(Vec3::new(wall, 2.66, -8.4), Vec3::new(wall, 2.66, 7.6), 0.01, 8);
    for z in [-7.0, -4.0, -1.0, 0.9, 2.8, 4.6, 6.4] {
        // Saddle clips holding the paired conduits to the concrete.
        piles.steel.cuboid(
            Vec3::new(0.034, 0.13, 0.022),
            Vec3::new(HALF_X - 0.018, 2.7, z),
            Quat::IDENTITY,
        );
    }
    // Junction boxes & vertical feeder drops into the EXIT sign and electrical cabinet.
    for z in [0.9, 4.6] {
        piles.steel.cuboid(
            Vec3::new(0.05, 0.11, 0.11),
            Vec3::new(HALF_X - 0.026, 2.74, z),
            Quat::IDENTITY,
        );
    }
    piles
        .steel
        .rod(Vec3::new(wall, 2.74, 0.9), Vec3::new(wall, 2.58, 0.9), 0.01, 8)
        .rod(Vec3::new(wall, 2.74, 4.6), Vec3::new(wall, 1.88, 4.6), 0.013, 8)
        .rod(Vec3::new(wall, 2.66, 4.74), Vec3::new(wall, 1.88, 4.74), 0.01, 8);
    // Wall-mounted painted steel pool-pump / electrical breaker cabinet on the east wall.
    let box_at = Vec3::new(HALF_X - 0.075, 1.54, 4.67);
    piles
        .white
        .cuboid(Vec3::new(0.15, 0.68, 0.52), box_at, Quat::IDENTITY);
    piles.steel.cuboid(
        Vec3::new(0.016, 0.62, 0.46),
        box_at - Vec3::X * 0.072,
        Quat::IDENTITY,
    );
    // Rotary disconnect handle & status indicator bezel.
    piles.rubber.cuboid(
        Vec3::new(0.035, 0.12, 0.045),
        box_at + Vec3::new(-0.088, 0.06, -0.15),
        Quat::IDENTITY,
    );
    piles.orange.cuboid(
        Vec3::new(0.024, 0.06, 0.11),
        box_at + Vec3::new(-0.084, 0.22, 0.0),
        Quat::IDENTITY,
    );
}

/// The standpipe over its sink, and the hose on the wall beside it.
pub(super) fn standpipe(
    piles: &mut Piles,
    paint: &Paint,
    scene: &mut Scene,
    solid: &mut Vec<Collider>,
) {
    let x = SPOUT.x;
    let mut sink = Parts::new();
    let (w, d, h, t) = (0.62, 0.5, 0.34, 0.07);
    let at = Vec3::new(x, 0.0, NEAR - d * 0.5);
    for s in [-1.0, 1.0] {
        sink.block(
            Vec3::new(t, h, d),
            0.02,
            at + Vec3::new(s * (w - t) * 0.5, h * 0.5, 0.0),
            Quat::IDENTITY,
        );
        sink.block(
            Vec3::new(w, h, t),
            0.02,
            at + Vec3::new(0.0, h * 0.5, s * (d - t) * 0.5),
            Quat::IDENTITY,
        );
    }
    sink.cuboid(
        Vec3::new(w - t, 0.1, d - t),
        at + Vec3::Y * 0.05,
        Quat::IDENTITY,
    );
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    sink.spawn(
        scene,
        paint.tile.with_color_hex(0xd6dcd6),
        "hall-sink",
        still,
    );
    solid.push(Collider::aabb(
        at + Vec3::new(-w * 0.5, 0.0, -d * 0.5),
        at + Vec3::new(w * 0.5, 0.1, d * 0.5),
    ));
    for s in [-1.0, 1.0] {
        solid.push(Collider::cuboid(
            at + Vec3::new(s * (w - t) * 0.5, h * 0.5, 0.0),
            Vec3::new(t, h, d),
        ));
        solid.push(Collider::cuboid(
            at + Vec3::new(0.0, h * 0.5, s * (d - t) * 0.5),
            Vec3::new(w, h, t),
        ));
    }
    let pipe = NEAR - 0.05;
    piles.rust.bent(
        &[
            Vec3::new(x, 3.2, pipe),
            Vec3::new(x, 1.7, pipe),
            Vec3::new(x, 1.02, pipe),
            Vec3::new(x, 0.95, pipe - 0.05),
            SPOUT + Vec3::new(0.0, 0.09, 0.03),
            SPOUT + Vec3::new(0.0, 0.055, 0.0),
            SPOUT,
        ],
        0.015,
        12,
    );
    for y in [1.35, 2.3] {
        piles
            .steel
            .ring(Vec3::new(x, y, pipe), Vec3::Y, 0.018, 0.006);
        piles.steel.cuboid(
            Vec3::new(0.02, 0.02, 0.05),
            Vec3::new(x, y, NEAR - 0.02),
            Quat::IDENTITY,
        );
    }
    piles.steel.turned(
        &[(0.017, 0.0), (0.021, 0.004), (0.021, 0.024), (0.017, 0.028)],
        6,
        SPOUT + Vec3::Y * 0.002,
        Quat::IDENTITY,
    );
    // The hose: a few turns over a bracket, its end on the floor.
    let hook = Vec3::new(3.6, 1.35, NEAR - 0.09);
    piles
        .steel
        .block(Vec3::new(0.16, 0.05, 0.18), 0.012, hook, Quat::IDENTITY);
    let mut line = Vec::new();
    for k in 0..=72 {
        let a = k as f32 / 12.0 * TAU;
        let wobble = hash(k / 12, 4, 62) * 0.03;
        let r = 0.27 + wobble;
        line.push(Vec3::new(
            hook.x + r * a.sin(),
            hook.y - 0.23 + r * 1.12 * a.cos() - 0.02,
            NEAR - 0.06 - 0.02 * (k as f32 / 72.0) * 4.0,
        ));
    }
    for half in line.chunks(20) {
        piles.orange.bent(half, 0.0125, 7);
    }
    for pair in [19_usize, 39, 59] {
        if let (Some(a), Some(b)) = (line.get(pair), line.get(pair + 1)) {
            piles.orange.rod(*a, *b, 0.0125, 7);
        }
    }
    let last = line[line.len() - 1];
    piles.orange.bent(
        &[
            last,
            last + Vec3::new(0.2, -0.5, -0.06),
            Vec3::new(3.95, 0.05, 7.6),
            Vec3::new(4.1, 0.014, 7.1),
            Vec3::new(3.7, 0.014, 6.75),
            Vec3::new(3.45, 0.014, 6.95),
        ],
        0.0125,
        8,
    );
}

/// A board that lies along X with the grain of its wood running its length.
pub(super) fn plank(wood: &mut Parts, size: Vec3, radius: f32, at: Vec3) {
    let upright = Vec3::new(size.y, size.x, size.z);
    wood.block(upright, radius, at, Quat::from_rotation_z(FRAC_PI_2));
}

/// The back and the four rails of a sign on the near wall, whose face is `size` about `middle`.
pub(super) fn framed(wood: &mut Parts, middle: Vec3, size: Vec2, rail: f32) {
    let back = Vec3::new(size.x + 0.01, size.y + 0.01, 0.02);
    wood.block(back, 0.003, middle + Vec3::Z * 0.01, Quat::IDENTITY);
    // The rails stand a little proud of the face.
    let rails = middle + Vec3::Z * 0.006;
    for s in [-0.5, 0.5] {
        let long = Vec3::new(size.x + 2.0 * rail, rail, 0.04);
        plank(wood, long, 0.005, rails + Vec3::Y * s * (size.y + rail));
        let side = rails + Vec3::X * s * (size.x + rail);
        wood.block(Vec3::new(rail, size.y, 0.038), 0.005, side, Quat::IDENTITY);
    }
}

/// The board, its lamp, and the other notices.
pub(super) fn notices(piles: &mut Piles) {
    let board = Cut::new(0.0, 1104.0, 900.0, 460.0);
    framed(&mut piles.wood, BOARD, BOARD_SIZE, 0.035);
    piles
        .signs
        .picture(board, BOARD - Vec3::Z * 0.006, Vec3::NEG_Z, BOARD_SIZE);
    picture_lamp(piles, BOARD_LAMP + Vec3::Y * 0.03, 0.42);
    let wait = Cut::new(904.0, 1408.0, 560.0, 300.0);
    for x in [-4.5, 4.5] {
        let at = Vec3::new(x, 1.78, -1.2 + 0.222);
        piles.steel.block(
            Vec3::new(0.4, 0.22, 0.008),
            0.003,
            at - Vec3::Z * 0.005,
            Quat::IDENTITY,
        );
        piles
            .signs
            .picture(wait, at, Vec3::Z, Vec2::new(0.39, 0.21));
    }
}

/// A picture lamp on two arms: the middle of its shade, and half the length of that.
pub(super) fn picture_lamp(piles: &mut Piles, lamp: Vec3, half: f32) {
    for s in [-0.7, 0.7] {
        let arm = |y: f32, z: f32| lamp + Vec3::new(s * half, y, z);
        let line = [
            arm(-0.1, 0.22),
            arm(0.02, 0.16),
            arm(0.03, 0.06),
            arm(0.0, 0.0),
        ];
        piles.steel.bent(&line, 0.008, 8);
    }
    let (end, edge) = (half, half - 0.005);
    piles.steel.turned(
        &[
            (0.0, -end),
            (0.03, -end),
            (0.034, -edge),
            (0.034, edge),
            (0.03, end),
            (0.0, end),
        ],
        18,
        lamp,
        Quat::from_rotation_z(FRAC_PI_2),
    );
}

/// A builder's lamp on a tripod in the corner, turned on the tenth slide.
pub(super) fn work_lamp(piles: &mut Piles, solid: &mut Vec<Collider>) {
    let way = (WORK_TARGET - WORK_LAMP).normalize_or(Vec3::NEG_X);
    let aim = Quat::from_rotation_arc(Vec3::Z, way);
    let at = |x: f32, y: f32, z: f32| WORK_LAMP + aim * Vec3::new(x, y, z);
    // The head: a cast case with fins, a rim round the glass and a wire guard.
    piles
        .orange
        .block(Vec3::new(0.3, 0.21, 0.07), 0.02, at(0.0, 0.0, -0.06), aim);
    for k in 0..9 {
        let x = -0.12 + k as f32 * 0.03;
        piles
            .rubber
            .block(Vec3::new(0.006, 0.17, 0.045), 0.002, at(x, 0.0, -0.11), aim);
    }
    for (size, x, y) in [
        (Vec3::new(0.32, 0.018, 0.03), 0.0, 0.103),
        (Vec3::new(0.32, 0.018, 0.03), 0.0, -0.103),
        (Vec3::new(0.018, 0.2, 0.03), 0.151, 0.0),
        (Vec3::new(0.018, 0.2, 0.03), -0.151, 0.0),
    ] {
        piles.rubber.block(size, 0.005, at(x, y, -0.012), aim);
    }
    for x in [-0.075, 0.0, 0.075] {
        piles.steel.bent(
            &[
                at(x, 0.105, 0.0),
                at(x, 0.09, 0.03),
                at(x, -0.09, 0.03),
                at(x, -0.105, 0.0),
            ],
            0.0028,
            6,
        );
    }
    // Its bracket, the stand and three splayed legs.
    let hub = WORK_LAMP + Vec3::new(0.05, -0.2, 0.05);
    for s in [-1.0, 1.0] {
        piles.steel.bent(
            &[at(0.172 * s, 0.0, -0.05), at(0.176 * s, -0.12, -0.06), hub],
            0.008,
            8,
        );
    }
    let foot = Vec3::new(hub.x, 0.0, hub.z);
    piles.steel.rod(foot + Vec3::Y * 0.24, hub, 0.013, 12);
    piles
        .steel
        .rod(foot + Vec3::Y * 0.5, foot + Vec3::Y * 0.98, 0.018, 12);
    piles.rubber.block(
        Vec3::new(0.05, 0.05, 0.05),
        0.012,
        foot + Vec3::Y * 0.98,
        Quat::IDENTITY,
    );
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU + 0.5;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        piles.steel.rod(
            foot + Vec3::Y * 0.62 + out * 0.02,
            foot + out * 0.42 + Vec3::Y * 0.02,
            0.01,
            8,
        );
        piles.steel.rod(
            foot + Vec3::Y * 0.26 + out * 0.012,
            foot + out * 0.25 + Vec3::Y * 0.27,
            0.006,
            6,
        );
        piles.rubber.egg(
            Vec3::splat(0.018),
            foot + out * 0.42 + Vec3::Y * 0.018,
            Quat::IDENTITY,
        );
    }
    // The flex runs along the wall to a reel.
    let reel = Vec3::new(10.35, 0.0, NEAR - 0.42);
    piles.rubber.bent(
        &[
            at(0.0, -0.06, -0.1),
            foot + Vec3::new(0.06, 0.95, 0.06),
            foot + Vec3::new(0.05, 0.2, 0.1),
            foot + Vec3::new(-0.1, 0.008, 0.3),
            foot + Vec3::new(-0.9, 0.008, 0.02),
            foot + Vec3::new(-1.6, 0.008, -0.25),
            reel + Vec3::new(0.5, 0.008, -0.2),
            reel + Vec3::new(0.16, 0.06, -0.04),
        ],
        0.005,
        7,
    );
    for s in [-1.0, 1.0] {
        let side = [
            (0.0, 0.0),
            (0.14, 0.0),
            (0.145, 0.004),
            (0.14, 0.008),
            (0.0, 0.008),
        ];
        let lie = Quat::from_rotation_x(FRAC_PI_2);
        piles
            .orange
            .turned(&side, 28, reel + Vec3::new(0.0, 0.17, 0.06 * s), lie);
    }
    for k in 0..7 {
        let z = -0.048 + k as f32 * 0.016;
        let r = 0.085 + 0.012 * hash(k, 9, 63);
        piles
            .rubber
            .ring(reel + Vec3::new(0.0, 0.17, z), Vec3::Z, r, 0.008);
    }
    piles.steel.bent(
        &[
            reel + Vec3::new(-0.12, 0.012, -0.09),
            reel + Vec3::new(0.0, 0.36, -0.09),
            reel + Vec3::new(0.0, 0.36, 0.09),
            reel + Vec3::new(-0.12, 0.012, 0.09),
        ],
        0.008,
        8,
    );
    solid.push(Collider::cuboid(
        foot + Vec3::Y * 0.95,
        Vec3::new(0.5, 1.9, 0.5),
    ));
}

/// What glows, added once the light is baked: the bake has their light already, and would
/// count them twice.
pub(super) fn glows(scene: &mut Scene, steel: StandardMaterial) {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let warm = |strength: f32| StandardMaterial::emissive_hex(0xffd9a0, strength).with_rim(0.0);
    let mut tube = Parts::new();
    for (lamp, half) in [(BOARD_LAMP, Vec3::X * 0.39), (lost::LAMP, Vec3::X * 0.24)] {
        let at = lamp - Vec3::Y * 0.006;
        tube.rod(at - half, at + half, 0.012, 10);
    }
    tube.spawn(scene, warm(4.0), "board-tube", still);

    let mut glass = Parts::new();
    let way = (WORK_TARGET - WORK_LAMP).normalize_or(Vec3::NEG_X);
    let aim = Quat::from_rotation_arc(Vec3::Z, way);
    glass.block(
        Vec3::new(0.28, 0.19, 0.006),
        0.002,
        WORK_LAMP - way * 0.004,
        aim,
    );
    glass.spawn(scene, warm(7.0), "work-glass", still);

    // EXIT, in white on green, read from the hall.
    let (mut pane, mut words, mut shell) = (Parts::new(), Parts::new(), Parts::new());
    let face = EXIT - Vec3::X * 0.048;
    shell.block(Vec3::new(0.085, 0.3, 0.66), 0.012, EXIT, Quat::IDENTITY);
    pane.block(Vec3::new(0.006, 0.25, 0.61), 0.002, face, Quat::IDENTITY);
    let (tall, thick) = (0.15, 0.03);
    let mut stroke = |along: f32, up: f32, long: f32, turn: f32| {
        // Its letters run towards +Z, to the right of whoever looks at the wall.
        let at = face + Vec3::new(-0.004, up, along);
        let size = Vec3::new(0.004, long, thick);
        words.block(size, 0.001, at, Quat::from_rotation_x(turn));
    };
    let half = tall * 0.5 - thick * 0.5;
    for (letter, strokes) in [
        (
            -0.21_f32,
            &[
                (-0.04, 0.0, tall, 0.0),
                (0.005, half, 0.09, FRAC_PI_2),
                (0.0, 0.0, 0.08, FRAC_PI_2),
                (0.005, -half, 0.09, FRAC_PI_2),
            ][..],
        ),
        (
            -0.06,
            &[(0.0, 0.0, 0.175, 0.62), (0.0, 0.0, 0.175, -0.62)][..],
        ),
        (0.07, &[(0.0, 0.0, tall, 0.0)][..]),
        (
            0.19,
            &[(0.0, 0.0, tall, 0.0), (0.0, half, 0.12, FRAC_PI_2)][..],
        ),
    ] {
        for (along, up, long, turn) in strokes {
            stroke(letter + along, *up, *long, *turn);
        }
    }
    shell.spawn(scene, steel, "exit-case", still);
    let green = StandardMaterial::emissive_hex(0x1f9a5c, 1.5).with_rim(0.0);
    pane.spawn(scene, green, "exit-pane", still);
    let white = StandardMaterial::emissive_hex(0xe8fff0, 2.6).with_rim(0.0);
    words.spawn(scene, white, "exit-words", still);

    let mut lens = Parts::new();
    lens.egg(Vec3::new(0.07, 0.075, 0.13), DOOR_LAMP, Quat::IDENTITY);
    lens.spawn(scene, warm(2.6), "door-glass", still);
    let mut cage = Parts::new();
    let back = DOOR_LAMP - Vec3::X * 0.075;
    cage.block(Vec3::new(0.05, 0.21, 0.32), 0.02, back, Quat::IDENTITY);
    for z in [-0.06, 0.0, 0.06] {
        let hoop: Vec<Vec3> = (0..=10)
            .map(|k| {
                let a = PI * k as f32 / 10.0;
                DOOR_LAMP + Vec3::new(a.sin() * 0.09 - 0.03, a.cos() * 0.092, z)
            })
            .collect();
        cage.bent(&hoop, 0.0035, 6);
    }
    cage.spawn(scene, steel, "door-lamp", still);
}
