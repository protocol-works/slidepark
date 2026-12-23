//! What stands about in the shed on the last evening of August 1988: a photo booth, a boombox on a
//! crate, and the lifeguard's high chair.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::queue::CHAIR;
use super::{Kit, sheet};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Nature, Pose3, Toy};

/// The middle of the boombox, on its crate.
pub const BOX: Vec3 = Vec3::new(2.06, 0.555, 3.2);
/// Its face to the queue, which comes from the door.
pub const BOX_YAW: f32 = -2.45;
/// The slot of the photo booth, and its button.
pub const SLOT: Vec3 = Vec3::new(5.745, 1.16, 11.46);
pub const BUTTON: Vec3 = Vec3::new(5.79, 1.36, 11.46);
/// The booth: its middle on the floor, and half its size.
const BOOTH: Vec3 = Vec3::new(6.38, 0.0, 10.95);
const HALF: Vec3 = Vec3::new(0.56, 1.0, 0.76);
/// How the strip hangs: its face to the shed, which is towards `-X`.
pub fn turned() -> Quat {
    Quat::from_rotation_y(-FRAC_PI_2)
}
/// Half the strip of pictures.
const STRIP: Vec3 = Vec3::new(0.040, 0.160, 0.002);

/// The solid parts of the chair, the booth and the crate.
pub fn solids() -> [(Vec3, Vec3); 3] {
    [
        (
            CHAIR + Vec3::new(-0.62, 0.0, -0.5),
            CHAIR + Vec3::new(0.55, 2.0, 0.5),
        ),
        (
            BOOTH - Vec3::new(HALF.x, 0.0, HALF.z),
            BOOTH + Vec3::new(HALF.x, HALF.y * 2.0, HALF.z),
        ),
        (
            Vec3::new(BOX.x - 0.2, 0.0, BOX.z - 0.28),
            Vec3::new(BOX.x + 0.2, 0.44, BOX.z + 0.28),
        ),
    ]
}

/// The card the pictures are on: the first column of the sheet, and a back that is white.
fn card() -> Parts {
    let mut paper = Parts::new();
    for side in [1.0_f32, -1.0] {
        paper.card(
            Vec3::Z * side * 0.0004,
            Vec3::X * side * STRIP.x * 2.0,
            Vec3::Y * STRIP.y * 2.0,
            if side > 0.0 {
                [0.0005, 0.0005, 0.1245, 0.4995]
            } else {
                [0.002, 0.10, 0.004, 0.11]
            },
        );
    }
    paper
}

/// Four pictures of the goggles, and of nobody.
pub fn strip(scene: &mut Scene, kit: &Kit, home: Pose3) -> Item {
    Item {
        name: "strip of photos",
        parts: vec![card().spawn(scene, kit.photos, "photo-strip", home)],
        half: STRIP.max(Vec3::splat(0.012)),
        home,
        mass: 0.05,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    }
}

/// The same strip once more, for when it is before the eye and not where a hand has it.
pub fn before_the_eye(scene: &mut Scene, kit: &Kit) -> NodeId {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    card().spawn(scene, kit.photos.with_roughness(0.7), "photo-eyed", still)
}

/// What can be pressed: the boombox and the booth.
pub fn toys(scene: &mut Scene, kit: &Kit, shown: &mut Vec<NodeId>) -> [Toy; 2] {
    let boombox = boombox(scene, kit);
    let (booth, button) = booth(scene, kit);
    let toy = |name, verb, focus, radius, parts| Toy {
        name,
        verb,
        focus,
        radius,
        parts,
        states: 1,
        start: 0,
        wheel: None,
    };
    shown.extend(boombox.iter().chain(&booth));
    shown.push(button);
    [
        toy(
            "play",
            "Press",
            BOX + Vec3::new(-0.1, 0.02, 0.0),
            0.26,
            boombox,
        ),
        toy("photo booth", "Press", BUTTON, 0.17, vec![button]),
    ]
}

/// A radio with two loudspeakers, on an upturned crate.
fn boombox(scene: &mut Scene, kit: &Kit) -> Vec<NodeId> {
    let at = Pose3::new(BOX, Quat::from_rotation_y(BOX_YAW));
    let (w, h, d) = (0.46, 0.23, 0.13);
    let mut body = Parts::new();
    body.block(Vec3::new(w, h, d), 0.014, Vec3::ZERO, Quat::IDENTITY);
    body.bent(
        &[
            Vec3::new(-w * 0.44, h * 0.42, 0.0),
            Vec3::new(-w * 0.44, h * 0.5 + 0.055, 0.0),
            Vec3::new(-w * 0.38, h * 0.5 + 0.072, 0.0),
            Vec3::new(w * 0.38, h * 0.5 + 0.072, 0.0),
            Vec3::new(w * 0.44, h * 0.5 + 0.055, 0.0),
            Vec3::new(w * 0.44, h * 0.42, 0.0),
        ],
        0.010,
        9,
    );
    body.rod(
        Vec3::new(w * 0.36, h * 0.5, -0.045),
        Vec3::new(w * 0.62, h * 0.5 + 0.42, -0.06),
        0.0025,
        6,
    );
    // The rims of the loudspeakers stand proud of the face, and so do two knobs.
    let on = |x: f32, y: f32| Vec3::new(x, y, d * 0.5 + 0.002);
    for side in [-1.0_f32, 1.0] {
        body.ring(on(side * 0.1355, -0.026), Vec3::Z, 0.064, 0.0045)
            .ring(on(side * 0.1355, -0.026), Vec3::Z, 0.026, 0.0025)
            .rod(
                Vec3::new(side * w * 0.40, h * 0.5 - 0.002, 0.02),
                Vec3::new(side * w * 0.40, h * 0.5 + 0.014, 0.02),
                0.013,
                20,
            );
    }
    let mut face = Parts::new();
    face.card(
        Vec3::Z * (d * 0.5 + 0.0012),
        Vec3::X * (w - 0.02),
        Vec3::Y * (h - 0.016),
        sheet::BOOMBOX,
    );
    let mut crate_ = Parts::new();
    let middle = Vec3::new(BOX.x, 0.0, BOX.z);
    let turn = Quat::from_rotation_y(0.16);
    let mut slat = |size: Vec3, at: Vec3| {
        crate_.block(size, 0.004, middle + turn * at, turn);
    };
    for z in [-0.2_f32, -0.1, 0.0, 0.1, 0.2] {
        slat(Vec3::new(0.36, 0.014, 0.085), Vec3::new(0.0, 0.433, z));
    }
    for y in [0.06_f32, 0.17, 0.28, 0.385] {
        for x in [-0.173_f32, 0.173] {
            slat(Vec3::new(0.013, 0.082, 0.5), Vec3::new(x, y, 0.0));
        }
        for z in [-0.243_f32, 0.243] {
            slat(Vec3::new(0.334, 0.082, 0.013), Vec3::new(0.0, y, z));
        }
    }
    for (x, z) in [(-1.0_f32, -1.0_f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
        slat(
            Vec3::new(0.03, 0.42, 0.03),
            Vec3::new(x * 0.150, 0.212, z * 0.220),
        );
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    vec![
        body.spawn(scene, kit.stuff.plastic(0xb4b6ba), "boombox", at),
        face.spawn(scene, kit.sheet, "boombox-face", at),
        crate_.spawn(scene, kit.wood, "boombox-crate", still),
    ]
}

/// A booth with a curtain, a sign, a slot and one button.
fn booth(scene: &mut Scene, kit: &Kit) -> (Vec<NodeId>, NodeId) {
    // Local axes: the front looks along `+Z`, so right is towards the office.
    let turn = turned();
    let at = Pose3::new(BOOTH, turn);
    let (w, h, d) = (HALF.z, HALF.y * 2.0, HALF.x);
    let mut shell = Parts::new();
    let mut slab = |size: Vec3, at: Vec3| {
        shell.block(size, 0.012, at, Quat::IDENTITY);
    };
    // Back, roof, floor and the far side; then the front, which is only half shut.
    slab(
        Vec3::new(w * 2.0, h, 0.04),
        Vec3::new(0.0, h * 0.5, -d + 0.02),
    );
    slab(
        Vec3::new(w * 2.0, 0.05, d * 2.0),
        Vec3::new(0.0, h - 0.025, 0.0),
    );
    slab(
        Vec3::new(w * 2.0, 0.07, d * 2.0),
        Vec3::new(0.0, 0.035, 0.0),
    );
    slab(
        Vec3::new(0.04, h - 0.1, d * 2.0),
        Vec3::new(-w + 0.02, h * 0.5, 0.0),
    );
    slab(
        Vec3::new(w * 0.72, h - 0.1, d * 2.0 - 0.02),
        Vec3::new(w * 0.64, h * 0.5, 0.0),
    );
    slab(
        Vec3::new(w * 1.3, 0.3, 0.05),
        Vec3::new(-w * 0.36, h - 0.18, d - 0.03),
    );
    // A stool to turn up and down.
    let mut iron = Parts::new();
    let seat = Vec3::new(-w * 0.70, 0.0, 0.16);
    iron.rod(seat + Vec3::Y * 0.06, seat + Vec3::Y * 0.5, 0.022, 12)
        .turned(
            &[
                (0.0, 0.48),
                (0.13, 0.48),
                (0.165, 0.495),
                (0.168, 0.525),
                (0.150, 0.54),
                (0.0, 0.545),
            ],
            28,
            seat,
            Quat::IDENTITY,
        )
        .rod(
            Vec3::new(-w + 0.03, h - 0.36, d - 0.05),
            Vec3::new(w * 0.3, h - 0.36, d - 0.05),
            0.010,
            8,
        );
    // Chrome along the edges, and a frame round the sign.
    for (x, z) in [(-w, d), (w, d), (w * 0.28, d), (-w, -d), (w, -d)] {
        iron.block(
            Vec3::new(0.026, h - 0.02, 0.026),
            0.009,
            Vec3::new(x, h * 0.5, z - 0.004 * z.signum()),
            Quat::IDENTITY,
        );
    }
    // Along the floor, under the button, over the curtain and under the roof.
    for (y, from, w) in [
        (0.075, -w, w),
        (0.70, w * 0.28, w),
        (h - 0.33, -w, w * 0.28),
        (h, -w, w),
    ] {
        iron.block(
            Vec3::new(w - from, 0.018, 0.018),
            0.006,
            Vec3::new((w + from) * 0.5, y, d + 0.001),
            Quat::IDENTITY,
        );
    }
    iron.block(
        Vec3::new(1.06, 0.36, 0.09),
        0.02,
        Vec3::new(0.0, h + 0.14, d - 0.07),
        Quat::IDENTITY,
    );
    // The coins go in beside the button.
    let coins = Vec3::new(0.655, 1.36, d);
    iron.block(Vec3::new(0.10, 0.15, 0.008), 0.003, coins, Quat::IDENTITY)
        .block(
            Vec3::new(0.012, 0.050, 0.012),
            0.003,
            coins + Vec3::new(-0.010, 0.030, 0.004),
            Quat::IDENTITY,
        );
    for k in 0..7 {
        let at = Vec3::new(-w * 0.42 + w * 0.70 * (k as f32 + 0.5) / 7.0, h - 0.362, d - 0.05);
        iron.ring(at, Vec3::X, 0.019, 0.0028);
    }
    // The slot, with a tray under it that catches nothing.
    let local = |world: Vec3| turn.inverse() * (world - BOOTH);
    let slot = local(SLOT);
    iron.block(
        Vec3::new(0.115, 0.03, 0.02),
        0.005,
        Vec3::new(slot.x, slot.y + 0.075, d + 0.004),
        Quat::IDENTITY,
    )
    .block(
        Vec3::new(0.115, 0.012, 0.05),
        0.004,
        Vec3::new(slot.x, slot.y - 0.375, d + 0.02),
        Quat::IDENTITY,
    );
    // What is lit from behind: the sign on the roof, and four who were here before.
    let mut signs = Parts::new();
    signs
        .card(
            Vec3::new(0.0, h + 0.14, d - 0.022),
            Vec3::X * 1.0,
            Vec3::Y * 0.30,
            sheet::PHOTOS,
        )
        .card(
            Vec3::new(slot.x - 0.01, 1.67, d + 0.002),
            Vec3::X * 0.46,
            Vec3::Y * 0.138,
            sheet::FACES,
        );
    let mut print = Parts::new();
    print.card(
        coins + Vec3::new(0.022, 0.030, 0.0052),
        Vec3::X * 0.005,
        Vec3::Y * 0.036,
        sheet::DARK,
    );
    // Panels in the colour of the curtain, round the way in and under the button.
    let mut panels = Parts::new();
    panels
        .block(
            Vec3::new(w * 0.72 - 0.05, 0.59, 0.012),
            0.005,
            Vec3::new(w * 0.64, 0.387, d - 0.007),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(w * 1.3 - 0.05, 0.25, 0.012),
            0.005,
            Vec3::new(-w * 0.36, h - 0.17, d - 0.004),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.012, h - 0.24, d * 2.0 - 0.10),
            0.005,
            Vec3::new(w + 0.002, h * 0.5, 0.0),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.012, h - 0.24, d * 2.0 - 0.10),
            0.005,
            Vec3::new(-w - 0.002, h * 0.5, 0.0),
            Quat::IDENTITY,
        );
    // The curtain is pulled half way, in pleats, and ends at the knee.
    let [x0, y0, x1, y1] = sheet::CURTAIN;
    for side in [1.0_f32, -1.0] {
        print.sheet(96, 5, |u, v| {
            let across = if side > 0.0 { u } else { 1.0 - u };
            // Deep folds that wander a little on the way down and are gathered at the rings.
                let wave = across * 14.0 * PI + 0.5 * (1.0 - v) * (across * 9.0).sin();
                let deep = 0.040 * (1.0 - 0.45 * v) * (0.8 + 0.2 * (across * 23.0).sin());
                let pleat = deep * (wave.sin() + 0.22 * (wave * 2.0 + 0.6).sin());
            let at = Vec3::new(
                -w * 0.42 + across * w * 0.70,
                0.66 + (h - 0.36 - 0.66) * v,
                d - 0.05 + pleat + side * 0.001,
            );
            (at, [x0 + (x1 - x0) * across, y1 + (y0 - y1) * v])
        });
    }
    let mut button = Parts::new();
    button
        .turned(
            &[
                (0.0, 0.0),
                (0.034, 0.0),
                (0.036, 0.004),
                (0.030, 0.008),
                (0.0, 0.009),
            ],
            24,
            Vec3::ZERO,
            Quat::from_rotation_x(FRAC_PI_2),
        )
        .turned(
            &[
                (0.0, 0.008),
                (0.022, 0.008),
                (0.023, 0.018),
                (0.017, 0.023),
                (0.0, 0.025),
            ],
            24,
            Vec3::ZERO,
            Quat::from_rotation_x(FRAC_PI_2),
        );
    let push = Pose3::new(BOOTH + turn * (local(BUTTON).with_z(d - 0.008)), turn);
    let nodes = vec![
        shell.spawn(scene, kit.stuff.paint(0xe4d8bc), "photo-booth", at),
        iron.spawn(scene, plain(0xd9d9d4, 0.24, 0.55).with_clearcoat(0.6, 0.08), "photo-stool", at),
        print.spawn(scene, kit.sheet, "photo-curtain", at),
        panels.spawn(scene, kit.stuff.paint(0x2c7f88), "photo-panels", at),
        signs.spawn(scene, lit(kit.sheet, 0.32), "photo-signs", at),
    ];
    let button = button.spawn(scene, kit.stuff.plastic(0xd8402c), "photo-button", push);
    (nodes, button)
}

/// The same print with a lamp behind it.
fn lit(mut print: StandardMaterial, bright: f32) -> StandardMaterial {
    print.emissive_map = print.albedo_map;
    print.with_emissive(bright)
}

/// The glass the light of the booth comes through: a node whose glow [`super::scene`] sets.
pub fn lamp(scene: &mut Scene) -> NodeId {
    let mut glass = Parts::new();
    glass.block(
        Vec3::new(0.02, 0.34, 0.24),
        0.006,
        Vec3::new(HALF.z * 0.27, 1.32, 0.05),
        Quat::IDENTITY,
    );
    let look = StandardMaterial::from_hex(0xf4ead2)
        .with_roughness(0.5)
        .with_rim(0.0)
        .with_emissive(0.0);
    glass.spawn(scene, look, "photo-lamp", Pose3::new(BOOTH, turned()))
}

/// The high chair of the lifeguard, in white paint, with a ladder in front.
pub fn high_chair(scene: &mut Scene, kit: &Kit) -> Vec<NodeId> {
    // Local axes: whoever sits in it looks along `-Z`.
    let at = Pose3::new(CHAIR, Quat::from_rotation_y(FRAC_PI_2));
    let mut wood = Parts::new();
    let mut beam = |a: Vec3, b: Vec3, wide: f32, thick: f32| {
        let along = (b - a).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, along);
        wood.block(
            Vec3::new(wide, a.distance(b), thick),
            0.006,
            (a + b) * 0.5,
            turn,
        );
    };
    let (deck, seat) = (1.58, 2.04);
    for side in [-1.0_f32, 1.0] {
        let x = |y: f32| side * (0.44 - 0.055 * y);
        let post = |y: f32, z: f32| Vec3::new(x(y), y, z);
        // Legs that lean in, front and back.
        beam(post(0.0, -0.58), post(2.32, -0.26), 0.05, 0.085);
        beam(post(0.0, 0.52), post(2.95, 0.27), 0.05, 0.085);
        beam(post(0.55, -0.50), post(0.55, 0.47), 0.03, 0.075);
        beam(
            post(deck - 0.05, -0.62),
            post(deck - 0.05, 0.38),
            0.035,
            0.09,
        );
        beam(
            post(seat - 0.06, -0.31),
            post(seat - 0.06, 0.34),
            0.03,
            0.08,
        );
        beam(post(2.31, -0.34), post(2.31, 0.33), 0.075, 0.03);
        beam(post(0.60, 0.44), post(deck - 0.08, -0.32), 0.026, 0.06);
    }
    // Rungs, the deck the feet stand on, the seat, and the back.
    for k in 0..4 {
        let y = 0.28 + 0.33 * k as f32;
        let (half, z) = (0.44 - 0.055 * y, -0.58 + 0.138 * y);
        beam(
            Vec3::new(-half, y, z - 0.03),
            Vec3::new(half, y, z - 0.03),
            0.034,
            0.07,
        );
    }
    for (y, z, n, wide) in [(deck, -0.56, 4, 0.098), (seat, -0.26, 5, 0.098)] {
        for k in 0..n {
            let z = z + 0.112 * k as f32;
            let half = 0.44 - 0.055 * y + 0.03;
            beam(Vec3::new(-half, y, z), Vec3::new(half, y, z), 0.022, wide);
        }
    }
    // A board in front under the seat.
    let half = 0.44 - 0.055 * 1.95 + 0.02;
    beam(
        Vec3::new(-half, 1.94, -0.325),
        Vec3::new(half, 1.94, -0.325),
        0.19,
        0.022,
    );
    for k in 0..4 {
        let y = 2.28 + 0.17 * k as f32;
        let (half, z) = (0.44 - 0.055 * y, 0.52 - 0.0847 * y - 0.05);
        beam(Vec3::new(-half, y, z), Vec3::new(half, y, z), 0.115, 0.02);
    }
    let mut buoy = Parts::new();
    // A towel over the arm.
    buoy.sheet(6, 14, |u, v| {
        let (over, x) = (0.36, 0.44 - 0.055 * 2.31);
        let s = (v - 0.5) * 2.0;
        let y = 2.342 - (s.abs() - 0.12).max(0.0) * over * 1.6;
        let out = 0.045 * s.clamp(-1.0, 1.0) * (1.0 - (-8.0 * s.abs()).exp());
        let at = Vec3::new(-x - out, y, -0.12 + 0.34 * u + 0.012 * (s * 6.0).sin());
        let [x0, y0, x1, y1] = sheet::CURTAIN;
        (at, [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v])
    });
    let towel = kit.sheet.with_double_sided(true);
    vec![
        wood.spawn(scene, kit.stuff.paint(0xe9e4d6), "high-chair", at),
        buoy.spawn(scene, towel, "high-chair-towel", at),
    ]
}

/// A pocket cassette player with its lead: one that ends in the air, and one that is plugged into
/// what sits over the collar. Its origin is on the floor under whoever wears it.
pub fn walkman(scene: &mut Scene, kit: &Kit) -> [NodeId; 3] {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let hip = Vec3::new(-0.205, 0.955, -0.045);
    let mut body = Parts::new();
    let turn = Quat::from_rotation_y(0.1);
    body.block(Vec3::new(0.034, 0.115, 0.086), 0.006, hip, turn)
        .block(
            Vec3::new(0.004, 0.05, 0.062),
            0.0015,
            hip + turn * Vec3::new(-0.018, 0.012, 0.0),
            turn,
        );
    for k in 0..4 {
        body.block(
            Vec3::new(0.008, 0.007, 0.013),
            0.002,
            hip + turn * Vec3::new(-0.004, 0.060, -0.027 + 0.018 * k as f32),
            turn,
        );
    }
    let body = body.spawn(scene, kit.stuff.plastic(0xf0c22c), "walkman", still);
    let socket = hip + Vec3::new(0.0, 0.058, 0.035);
    let up = [
        socket,
        socket + Vec3::new(-0.012, 0.07, -0.02),
        Vec3::new(-0.200, 1.21, -0.125),
        Vec3::new(-0.120, 1.40, -0.150),
    ];
    let mut loose = Parts::new();
    let mut points = up.to_vec();
    // Up past the collar, and there it stops: a plug that has nothing to be plugged into.
    points.extend([
        Vec3::new(-0.100, 1.52, -0.150),
        Vec3::new(-0.125, 1.60, -0.140),
        Vec3::new(-0.110, 1.655, -0.120),
    ]);
    loose.bent(&points, 0.0034, 8);
    loose.rod(
        Vec3::new(-0.110, 1.655, -0.120),
        Vec3::new(-0.102, 1.685, -0.112),
        0.0062,
        10,
    );
    let mut plugged = Parts::new();
    let mut points = up.to_vec();
    points.extend([
        // Over the collar, and to where the leads of the two pads meet.
        Vec3::new(-0.075, 1.50, -0.120),
        PLUG + Vec3::new(-0.035, -0.06, -0.035),
        PLUG,
    ]);
    plugged.bent(&points, 0.0024, 6);
    let black = kit.stuff.plastic(0x202024);
    [
        body,
        loose.spawn(scene, black, "walkman-lead", still),
        plugged.spawn(scene, black, "walkman-plugged", still),
    ]
}

/// Where the leads of the headphones meet over the collar of whoever has them on.
const PLUG: Vec3 = Vec3::new(0.0, 1.562, -0.052);

/// The conductor's watch, face up in the palm, with its chain. Its origin is the middle of it.
pub fn watch(scene: &mut Scene, kit: &Kit) -> NodeId {
    let mut brass = Parts::new();
    brass
        .turned(
            &[
                (0.0, -0.006),
                (0.019, -0.006),
                (0.0245, -0.002),
                (0.0245, 0.003),
                (0.022, 0.006),
                (0.0, 0.0055),
            ],
            26,
            Vec3::ZERO,
            Quat::IDENTITY,
        )
        .ring(Vec3::new(0.0, 0.0, 0.031), Vec3::Y, 0.006, 0.0014)
        .bent(
            &[
                Vec3::new(0.0, 0.0, 0.037),
                Vec3::new(0.012, -0.05, 0.055),
                Vec3::new(0.03, -0.085, 0.085),
                Vec3::new(0.05, -0.06, 0.13),
            ],
            0.0016,
            5,
        );
    brass.spawn(
        scene,
        kit.brass,
        "conductor-watch",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    )
}
