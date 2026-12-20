//! What the keeper of the plant room has left: the chair before the window with a mug beside it, the
//! bench with the wireless, a coat, the calendar, and the hook of the sluice's wheel. Nobody has
//! been in since.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::Frame;
use super::marks::card;
use super::plant::ROOM;
use super::works::{FLOOR, Set};
use super::{porthole, signs};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// The chair before the window, and the crate beside it.
pub(super) const CHAIR: Vec3 = Vec3::new(4.72, FLOOR, -1.02);
const CRATE: Vec3 = Vec3::new(4.28, FLOOR, -2.02);
/// Where the mug stands on it.
pub(super) const MUG: Vec3 = Vec3::new(4.33, FLOOR + 0.452, -1.93);
/// The bench by the foot of the steps, along the pool's side: its middle.
const BENCH: Vec3 = Vec3::new(3.66, FLOOR, 3.75);

/// The wall across from the window, where the sluice's wheel hangs.
pub(super) fn hook_wall() -> Frame {
    Frame::wall_x(ROOM.0.1, -1.0)
}
/// Where on it: along it, up it, and how far out the wheel hangs.
pub(super) const HOOK: (f32, f32, f32) = (-1.22, -1.16, 0.062);

/// Adds it all.
pub(super) fn build(set: &mut Set<'_, '_, '_>) {
    seat(set);
    bench(set);
    hung(set);
}

/// The chair, turned to the window, and the crate with a mug on it.
fn seat(set: &mut Set<'_, '_, '_>) {
    let toward = porthole::MIDDLE - CHAIR;
    let yaw = toward.x.atan2(toward.z);
    let turn = Quat::from_rotation_y(yaw);
    let at = |x: f32, y: f32, z: f32| CHAIR + turn * Vec3::new(x, y, z);
    let mut wood = Parts::new();
    let seat = 0.45;
    // Back legs that run on up into the back, leaning; front legs; rungs.
    for s in [-1.0_f32, 1.0] {
        wood.bent(
            &[
                at(s * 0.185, 0.0, -0.215),
                at(s * 0.183, 0.25, -0.19),
                at(s * 0.18, seat, -0.185),
                at(s * 0.178, 0.68, -0.215),
                at(s * 0.172, 0.92, -0.275),
            ],
            0.0165,
            10,
        );
        wood.cone(
            at(s * 0.20, 0.0, 0.195),
            at(s * 0.185, seat, 0.18),
            0.0135,
            0.0185,
            12,
        );
        wood.rod(
            at(s * 0.193, 0.19, 0.188),
            at(s * 0.184, 0.19, -0.195),
            0.0095,
            8,
        );
    }
    wood.rod(at(-0.193, 0.15, 0.19), at(0.193, 0.15, 0.19), 0.0095, 8);
    wood.rod(at(-0.183, 0.24, -0.19), at(0.183, 0.24, -0.19), 0.0095, 8);
    wood.block(
        Vec3::new(0.43, 0.026, 0.41),
        0.011,
        at(0.0, seat + 0.008, 0.0),
        turn,
    );
    for (y, z, high) in [
        (0.63_f32, -0.208_f32, 0.055_f32),
        (0.75, -0.232, 0.055),
        (0.875, -0.262, 0.085),
    ] {
        let slat: Vec<Vec3> = (0..=8)
            .map(|k| {
                let s = k as f32 / 4.0 - 1.0;
                at(s * 0.17, y, z - 0.028 * (1.0 - s * s))
            })
            .collect();
        wood.strap(&slat, turn * Vec3::Y, high, 0.011);
    }
    // A folded blanket on the seat.
    let mut wool = Parts::new();
    for k in 0..3 {
        wool.block(
            Vec3::new(0.36 - 0.008 * k as f32, 0.020, 0.33),
            0.0095,
            at(
                0.004 * k as f32,
                seat + 0.033 + 0.019 * k as f32,
                0.006 * k as f32,
            ),
            turn * Quat::from_rotation_y(0.02 * k as f32),
        );
    }
    // The crate stands on its side.
    let mut crate_ = Parts::new();
    let spin = Quat::from_rotation_y(0.35);
    let put = |x: f32, y: f32, z: f32| CRATE + spin * Vec3::new(x, y, z);
    for y in [0.011_f32, 0.439] {
        for k in 0..3 {
            crate_.block(
                Vec3::new(0.50, 0.018, 0.108),
                0.003,
                put(0.0, y, -0.115 + 0.115 * k as f32),
                spin,
            );
        }
    }
    for s in [-1.0_f32, 1.0] {
        for k in 0..3 {
            crate_.block(
                Vec3::new(0.016, 0.41, 0.108),
                0.003,
                put(s * 0.242, 0.225, -0.115 + 0.115 * k as f32),
                spin,
            );
        }
    }
    for y in [0.10_f32, 0.225, 0.35] {
        crate_.block(
            Vec3::new(0.47, 0.105, 0.012),
            0.003,
            put(0.0, y, -0.165),
            spin,
        );
    }
    let mut paper = Parts::new();
    paper
        .block(
            Vec3::new(0.15, 0.022, 0.21),
            0.003,
            put(-0.11, 0.462, 0.03),
            spin * Quat::from_rotation_y(0.3),
        )
        .block(
            Vec3::new(0.11, 0.016, 0.175),
            0.002,
            put(-0.12, 0.482, 0.03),
            spin * Quat::from_rotation_y(-0.1),
        );
    // An enamel mug: a thin wall with a dark lip, the handle turned to the chair.
    let mut mug = Parts::new();
    mug.turned(
        &[
            (0.0, 0.004),
            (0.036, 0.004),
            (0.039, 0.0),
            (0.042, 0.006),
            (0.042, 0.080),
            (0.0435, 0.083),
            (0.0405, 0.083),
            (0.0395, 0.079),
            (0.0395, 0.010),
            (0.0, 0.010),
        ],
        36,
        MUG,
        Quat::IDENTITY,
    );
    let grip = Vec3::new(0.78, 0.0, 0.62);
    mug.bent(
        &[
            MUG + grip * 0.040 + Vec3::Y * 0.066,
            MUG + grip * 0.064 + Vec3::Y * 0.066,
            MUG + grip * 0.070 + Vec3::Y * 0.044,
            MUG + grip * 0.060 + Vec3::Y * 0.022,
            MUG + grip * 0.040 + Vec3::Y * 0.020,
        ],
        0.0045,
        8,
    );
    let mut tea = Parts::new();
    tea.turned(
        &[(0.0396, 0.0), (0.0, 0.0)],
        30,
        MUG + Vec3::Y * 0.068,
        Quat::IDENTITY,
    );
    let mut lip = Parts::new();
    lip.ring(MUG + Vec3::Y * 0.083, Vec3::Y, 0.042, 0.0021);
    set.shade
        .cuboid(Vec3::new(0.40, 0.04, 0.38), at(0.0, seat + 0.01, 0.0), turn)
        .cuboid(Vec3::new(0.48, 0.008, 0.32), put(0.0, 0.439, 0.0), spin)
        .cuboid(Vec3::new(0.45, 0.38, 0.004), put(0.0, 0.225, -0.165), spin)
        .rod(MUG + Vec3::Y * 0.01, MUG + Vec3::Y * 0.06, 0.036, 10);
    for s in [-1.0_f32, 1.0] {
        set.shade.cuboid(
            Vec3::new(0.006, 0.40, 0.31),
            put(s * 0.242, 0.225, 0.0),
            spin,
        );
        let post = [
            at(s * 0.185, 0.0, -0.215),
            at(s * 0.18, seat, -0.185),
            at(s * 0.172, 0.90, -0.271),
        ];
        set.shade.bent(&post, 0.013, 5);
        set.shade.rod(
            at(s * 0.20, 0.0, 0.195),
            at(s * 0.185, seat, 0.18),
            0.011,
            5,
        );
    }
    for (y, z) in [(0.63_f32, -0.216_f32), (0.75, -0.240), (0.875, -0.270)] {
        set.shade
            .cuboid(Vec3::new(0.32, 0.05, 0.006), at(0.0, y, z - 0.012), turn);
    }
    let stuff = set.baths.stuff;
    set.add("plant-chair", wood, stuff.timber(0x7a5232));
    set.add("plant-blanket", wool, stuff.matt(0x8d5a45));
    set.add("plant-crate", crate_, stuff.timber(0xa07c50));
    set.small("plant-books", paper.mesh(), stuff.matt(0x9c4637));
    set.small("plant-mug", mug.mesh(), stuff.paint(0xe6e2d2));
    set.small("plant-mug-lip", lip.mesh(), stuff.paint(0x27407e));
    let brown = StandardMaterial::from_hex(0x3b1d0c)
        .with_roughness(0.05)
        .with_rim(0.0);
    set.baths.works("plant-tea", tea.mesh(), brown);
    set.baths.colliders.push(Collider::cuboid_yaw(
        CHAIR + Vec3::Y * 0.23,
        Vec3::new(0.42, 0.46, 0.42),
        yaw,
    ));
    set.baths.colliders.push(Collider::cuboid_yaw(
        CRATE + Vec3::Y * 0.225,
        Vec3::new(0.50, 0.45, 0.35),
        0.35,
    ));
}

/// The keeper's bench: a wireless, the log, a lamp, tins; the calendar and a coat over it.
fn bench(set: &mut Set<'_, '_, '_>) {
    let mut top = Parts::new();
    let (long, deep, high) = (1.55_f32, 0.52_f32, 0.84_f32);
    for k in 0..3 {
        top.block(
            Vec3::new(0.168, 0.036, long),
            0.004,
            BENCH + Vec3::new(-0.172 + 0.172 * k as f32, high - 0.018, 0.0),
            Quat::IDENTITY,
        );
    }
    let mut legs = Parts::new();
    for z in [-0.66_f32, 0.66] {
        for x in [-0.20_f32, 0.20] {
            legs.block(
                Vec3::new(0.06, high - 0.036, 0.06),
                0.004,
                BENCH + Vec3::new(x, (high - 0.036) * 0.5, z),
                Quat::IDENTITY,
            );
        }
        legs.block(
            Vec3::new(0.40, 0.07, 0.03),
            0.004,
            BENCH + Vec3::new(0.0, high - 0.075, z),
            Quat::IDENTITY,
        );
        legs.block(
            Vec3::new(0.40, 0.05, 0.03),
            0.004,
            BENCH + Vec3::new(0.0, 0.16, z),
            Quat::IDENTITY,
        );
    }
    legs.block(
        Vec3::new(0.40, 0.02, 1.30),
        0.004,
        BENCH + Vec3::new(0.0, 0.195, 0.0),
        Quat::IDENTITY,
    );
    let y = FLOOR + high;
    // The wireless: a wooden case with a cloth front and a lit scale.
    let radio = Vec3::new(BENCH.x - 0.10, y, 4.12);
    let mut case = Parts::new();
    case.block(
        Vec3::new(0.17, 0.235, 0.40),
        0.022,
        radio + Vec3::Y * 0.1175,
        Quat::IDENTITY,
    );
    let mut cloth = Parts::new();
    cloth.block(
        Vec3::new(0.006, 0.125, 0.33),
        0.002,
        radio + Vec3::new(0.085, 0.148, 0.0),
        Quat::IDENTITY,
    );
    let mut knobs = Parts::new();
    for z in [-0.14_f32, 0.14] {
        knobs.turned(
            &[
                (0.0, 0.0),
                (0.019, 0.0),
                (0.017, 0.016),
                (0.012, 0.020),
                (0.0, 0.020),
            ],
            20,
            radio + Vec3::new(0.084, 0.045, z),
            Quat::from_rotation_z(-FRAC_PI_2),
        );
    }
    // Tins in a row, the log lying open, a torch.
    let mut tins = [Parts::new(), Parts::new()];
    for (k, (z, r, h)) in [
        (3.22_f32, 0.048_f32, 0.125_f32),
        (3.335, 0.042, 0.105),
        (3.18, 0.037, 0.09),
    ]
    .into_iter()
    .enumerate()
    {
        let at = Vec3::new(BENCH.x - 0.15 + 0.10 * (k / 2) as f32, y, z);
        tins[k % 2].turned(
            &[
                (0.0, 0.0),
                (r, 0.0),
                (r + 0.001, 0.003),
                (r, 0.006),
                (r, h - 0.02),
                (r + 0.002, h - 0.018),
                (r + 0.002, h),
                (0.0, h),
            ],
            28,
            at,
            Quat::IDENTITY,
        );
    }
    let mut pages = Parts::new();
    let log = Vec3::new(BENCH.x + 0.07, y, 3.62);
    for s in [-1.0_f32, 1.0] {
        pages.sheet(10, 1, |u, v| {
            let x = u * 0.15;
            let lift = 0.012 + 0.010 * (u * PI).sin() * (1.0 - u * 0.4) - 0.010 * u;
            let p = log + Vec3::new((v - 0.5) * 0.21 * s, lift, x * s);
            (p, [x, v * 0.21])
        });
    }
    let mut cover = Parts::new();
    cover.block(
        Vec3::new(0.225, 0.005, 0.315),
        0.002,
        log + Vec3::Y * 0.003,
        Quat::IDENTITY,
    );
    let stuff = set.baths.stuff;
    set.shade
        .cuboid(
            Vec3::new(deep - 0.03, 0.024, long - 0.03),
            BENCH + Vec3::Y * (high - 0.018),
            Quat::IDENTITY,
        )
        .cuboid(
            Vec3::new(0.14, 0.20, 0.37),
            radio + Vec3::Y * 0.115,
            Quat::IDENTITY,
        );
    for (x, z) in [
        (-0.20_f32, -0.66_f32),
        (0.20, -0.66),
        (-0.20, 0.66),
        (0.20, 0.66),
    ] {
        set.shade.cuboid(
            Vec3::new(0.045, high - 0.05, 0.045),
            BENCH + Vec3::new(x, (high - 0.036) * 0.5, z),
            Quat::IDENTITY,
        );
    }
    set.small("plant-bench", top.mesh(), stuff.timber(0x8a6238));
    set.small("plant-bench-legs", legs.mesh(), stuff.paint(0x4d5d55));
    set.small("plant-wireless", case.mesh(), stuff.timber(0x5d3820));
    set.small("plant-cloth", cloth.mesh(), stuff.matt(0xa08a5f));
    set.small("plant-knobs", knobs.mesh(), stuff.plastic(0xd9cdb0));
    let [one, two] = tins;
    set.small("plant-tins", one.mesh(), stuff.paint(0xb0432f));
    set.small("plant-tins", two.mesh(), stuff.paint(0xd2b04a));
    let leaves = stuff.matt(0xd9cfb4).with_double_sided(true);
    set.small("plant-log", pages.mesh(), leaves);
    set.small("plant-books", cover.mesh(), stuff.matt(0x35506b));
    let (at, size) = SCALE;
    let mut scale = Parts::new();
    scale.add(
        &card(size, signs::WIRELESS, 2048.0),
        signs::on(&Frame::wall_x(at.x, 1.0), -at.z, at.y, 0.0),
    );
    // Somebody has left it on.
    let warm = signs::glowing(set.baths.mats.boards, 0.55);
    set.baths.works("plant-scale", scale.mesh(), warm);
    set.baths.solid(
        BENCH + Vec3::new(-0.27, 0.0, -long * 0.5),
        BENCH + Vec3::new(deep * 0.5, high, long * 0.5),
    );
}

/// The lit scale of the wireless: where it is, and its size.
pub(super) const SCALE: (Vec3, Vec2) = (
    Vec3::new(BENCH.x - 0.10 + 0.0865, FLOOR + 0.84 + 0.045, 4.12),
    Vec2::new(0.19, 0.030),
);

/// What hangs on the walls: the calendar, the keeper's coat, the hook of the sluice's wheel with its
/// plate and the wheel's outline on the paint.
fn hung(set: &mut Set<'_, '_, '_>) {
    let side = Frame::wall_x(ROOM.0.0, 1.0);
    let mut paper = Parts::new();
    paper.add(
        &card(Vec2::new(0.34, 0.476), signs::CALENDAR, 2048.0),
        signs::on(&side, -3.62, FLOOR + 1.62, 0.006),
    );
    let (u, v, n) = HOOK;
    let wall = hook_wall();
    paper.add(
        &signs::plate(Vec2::new(0.40, 0.12), signs::SLUICE, false),
        signs::on(&wall, u, v + 0.33, 0.001),
    );
    // Two hooks that the rim lies in.
    let mut iron = Parts::new();
    for s in [-1.0_f32, 1.0] {
        let (pu, pv) = (u + s * 0.10, v - 0.156);
        iron.bent(
            &[
                wall.at(pu, pv + 0.05, 0.004),
                wall.at(pu, pv + 0.01, 0.005),
                wall.at(pu, pv - 0.012, 0.018),
                wall.at(pu, pv - 0.020, n),
                wall.at(pu, pv - 0.010, n + 0.030),
                wall.at(pu, pv + 0.022, n + 0.036),
            ],
            0.0065,
            10,
        )
        .block(
            Vec3::new(0.028, 0.075, 0.006),
            0.002,
            wall.at(pu, pv + 0.055, 0.003),
            wall.rotation(),
        );
    }
    let (a, b) = (
        wall.at(u - 0.13, v - 0.235, 0.0),
        wall.at(u + 0.13, v - 0.1955, n + 0.05),
    );
    set.baths.solid(a.min(b), a.max(b));
    // Its outline, painted on the wall for whoever puts it back.
    let mut outline = Parts::new();
    outline.ring(wall.at(u, v, 0.0005), wall.n, 0.185, 0.0022);
    outline.ring(wall.at(u, v, 0.0005), wall.n, 0.034, 0.0022);

    // The coat: gathered over a peg, hanging in deep folds.
    let mut coat = super::play::towel(
        side.at(-2.62, FLOOR + 1.74, 0.055),
        side.u,
        side.n,
        0.50,
        1.02,
    );
    let sleeve = |s: f32| {
        let at = |x: f32, y: f32, z: f32| side.at(-2.62 + x, FLOOR + 1.74 - y, z);
        [
            at(s * 0.10, 0.06, 0.07),
            at(s * 0.19, 0.16, 0.095),
            at(s * 0.235, 0.36, 0.10),
            at(s * 0.245, 0.58, 0.115),
            at(s * 0.235, 0.74, 0.12),
        ]
    };
    for s in [-1.0_f32, 1.0] {
        coat.bent(&sleeve(s), 0.052, 12);
    }
    let mut peg = Parts::new();
    for k in 0..3 {
        let at = -2.62 + 0.24 * (k as f32 - 1.0);
        peg.bent(
            &[
                side.at(at, FLOOR + 1.745, 0.0),
                side.at(at, FLOOR + 1.745, 0.06),
                side.at(at, FLOOR + 1.775, 0.085),
            ],
            0.008,
            10,
        );
    }
    peg.block(
        Vec3::new(0.78, 0.08, 0.02),
        0.005,
        side.at(-2.62, FLOOR + 1.745, 0.01),
        side.rotation(),
    );
    let stuff = set.baths.stuff;
    let enamel = set.baths.mats.boards;
    set.shade.cuboid(
        Vec3::new(0.36, 0.86, 0.012),
        side.at(-2.62, FLOOR + 1.26, 0.018),
        side.rotation(),
    );
    set.iron(iron);
    set.small("plant-outline", outline.mesh(), stuff.matt(0x9c3527));
    let cloth = stuff.matt(0x4d5a66).with_double_sided(true);
    set.small("plant-coat", coat.mesh(), cloth);
    set.small("plant-pegs", peg.mesh(), stuff.timber(0x6a4a2c));
    set.small("plant-papers", paper.mesh(), enamel);
}
