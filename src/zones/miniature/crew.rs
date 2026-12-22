//! The people who film the park in 1936: a camera on a crane, lamps on stands, and a crew without
//! heads, in the meadow between the greenhouse and the depot. They are part of the park, so there
//! are small ones on the table and life-sized ones outside.

use std::f32::consts::PI;

use relic::prelude::*;

use super::ground::on;
use super::park::{Kind, Pile};
use super::roll::Block;
use super::scale::TIMES;
use super::small::Small;

/// The middle of their place on the table, and half its size.
pub const PLACE: Vec2 = Vec2::new(0.50, -0.56);
pub const HALF: Vec2 = Vec2::new(0.19, 0.12);

/// A metre of the set on the table.
const M: f32 = 1.0 / TIMES;
const LEVEL: Quat = Quat::IDENTITY;

/// Where the lamps stand, what they point at, and how high they are.
const LAMPS: [(Vec2, f32, f32); 3] = [
    (Vec2::new(-3.3, 1.7), 1.15, 2.9),
    (Vec2::new(-2.4, -1.6), 1.45, 3.4),
    (Vec2::new(3.0, 1.9), 1.75, 2.6),
];
/// Where everybody stands, which way they face, and how they hold their arms.
const PEOPLE: [(Vec2, f32, Arms, Kind); 5] = [
    (Vec2::new(-1.9, 0.5), 1.4, Arms::Megaphone, Kind::Slate),
    (Vec2::new(-1.0, 1.3), 1.2, Arms::Folded, Kind::Teal),
    (Vec2::new(-2.7, 1.9), -1.5, Arms::Down, Kind::Plush),
    (Vec2::new(2.0, 0.5), 1.6, Arms::Up, Kind::Iron),
    (Vec2::new(1.4, 1.7), 0.4, Arms::Down, Kind::Slate),
];

#[derive(Clone, Copy)]
enum Arms {
    Down,
    Folded,
    /// Holding on to the arm of the crane.
    Up,
    Megaphone,
}

/// The place `(x, z)` metres off the middle, on the ground of the table.
fn spot(off: Vec2) -> Vec3 {
    on(PLACE + off * M)
}

/// What a ball runs up against here.
pub fn block() -> Block {
    Block::Box {
        at: on(PLACE) + Vec3::Y * 0.05,
        half: Vec3::new(HALF.x, 0.08, HALF.y),
    }
}

/// Everything but the light of the lamps.
pub fn build(pile: &mut Pile) {
    for (off, yaw, arms, coat) in PEOPLE {
        somebody(pile, spot(off), Quat::from_rotation_y(yaw), arms, coat, 1.0);
    }
    for lamp in LAMPS {
        stand(pile, lamp);
    }
    crane(pile);
    // Boxes for the reels, and a cable that nobody has tidied away.
    for (x, z, y) in [(0.2, 2.1, 0.0), (0.65, 2.2, 0.0), (0.4, 2.13, 0.30)] {
        let at = spot(Vec2::new(x, z)) + Vec3::Y * (y + 0.14) * M;
        let turn = Quat::from_rotation_y(x * 1.3);
        pile.of(Kind::Dark)
            .block(Vec3::new(0.42, 0.28, 0.42) * M, 0.0006, at, turn);
    }
    let cable = [
        (-3.3, 1.7),
        (-2.2, 2.3),
        (-0.6, 2.0),
        (0.8, 2.6),
        (2.2, 2.2),
        (3.0, 1.9),
    ]
    .map(|(x, z)| spot(Vec2::new(x, z)) + Vec3::Y * 0.02 * M);
    pile.of(Kind::Dark).bent(&cable, 0.03 * M, 4);
}

/// Somebody at `foot` who faces along `-Z` turned by `turn`: shoes, trousers, a coat, white gloves
/// and a hat, and nothing between collar and hat. `up` is how much of them there is: `0.6` sits.
fn somebody(pile: &mut Pile, foot: Vec3, turn: Quat, arms: Arms, coat: Kind, up: f32) {
    let at = |x: f32, y: f32, z: f32| foot + turn * (Vec3::new(x, y, z) * M);
    let hip = 0.86 * up;
    for side in [-1.0, 1.0] {
        let dark = pile.of(Kind::Dark);
        if up < 1.0 {
            dark.through(
                &[
                    at(side * 0.10, hip, 0.05),
                    at(side * 0.11, hip, -0.40),
                    at(side * 0.11, hip - 0.42, -0.42),
                ],
                0.075 * M,
                7,
            );
        } else {
            dark.cone(
                at(side * 0.10, 0.05, 0.0),
                at(side * 0.09, hip, 0.0),
                0.065 * M,
                0.095 * M,
                7,
            );
            dark.egg(
                Vec3::new(0.055, 0.05, 0.13) * M,
                at(side * 0.11, 0.045, -0.05),
                turn,
            );
        }
    }
    pile.of(coat).turned(
        &[
            (0.245, hip - 0.12),
            (0.235, hip - 0.12),
            (0.185, hip + 0.22),
            (0.215, hip + 0.48),
            (0.19, hip + 0.58),
            (0.075, hip + 0.65),
            (0.07, hip + 0.67),
        ]
        .map(|(r, y)| (r * M, y * M)),
        10,
        foot,
        turn,
    );
    pile.of(Kind::White).turned(
        &[(0.068 * M, (hip + 0.64) * M), (0.062 * M, (hip + 0.70) * M)],
        8,
        foot,
        LEVEL,
    );
    // The hat keeps its height without anybody in it.
    pile.of(Kind::Dark).turned(
        &[
            (0.001, hip + 0.915),
            (0.17, hip + 0.90),
            (0.172, hip + 0.915),
            (0.10, hip + 0.925),
            (0.095, hip + 1.02),
            (0.06, hip + 1.045),
            (0.001, hip + 1.04),
        ]
        .map(|(r, y)| (r * M, y * M)),
        12,
        foot,
        turn,
    );
    for side in [-1.0_f32, 1.0] {
        let shoulder = (side * 0.20, hip + 0.52, 0.0);
        let (elbow, hand) = match arms {
            Arms::Down => (
                (side * 0.28, hip + 0.22, 0.04),
                (side * 0.25, hip - 0.06, -0.06),
            ),
            Arms::Folded => (
                (side * 0.27, hip + 0.24, -0.06),
                (side * -0.06, hip + 0.30, -0.24),
            ),
            Arms::Up => (
                (side * 0.27, hip + 0.42, -0.22),
                (side * 0.16, hip + 0.62, -0.44),
            ),
            Arms::Megaphone if side > 0.0 => (
                (side * 0.30, hip + 0.44, -0.22),
                (side * 0.10, hip + 0.72, -0.30),
            ),
            Arms::Megaphone => (
                (side * 0.40, hip + 0.44, -0.24),
                (side * 0.46, hip + 0.60, -0.56),
            ),
        };
        let place = |(x, y, z): (f32, f32, f32)| at(x, y, z);
        pile.of(coat)
            .through(&[place(shoulder), place(elbow), place(hand)], 0.058 * M, 6);
        pile.of(Kind::White)
            .egg(Vec3::splat(0.058 * M), place(hand), LEVEL);
    }
    if matches!(arms, Arms::Megaphone) {
        pile.of(Kind::White).cone(
            at(0.05, hip + 0.78, -0.24),
            at(0.02, hip + 0.86, -0.78),
            0.035 * M,
            0.15 * M,
            12,
        );
    }
}

/// How a lamp's head is turned: along `-Z`, and a little down.
fn aim(yaw: f32) -> Quat {
    Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.22)
}

/// A lamp on its stand.
fn stand(pile: &mut Pile, (off, yaw, high): (Vec2, f32, f32)) {
    let foot = spot(off);
    let head = foot + Vec3::Y * high * M;
    let iron = pile.of(Kind::Iron);
    iron.rod(foot + Vec3::Y * 0.5 * M, head, 0.028 * M, 6);
    for k in 0..3 {
        let out = Quat::from_rotation_y(k as f32 / 3.0 * PI * 2.0 + 0.4) * Vec3::X * 0.62 * M;
        iron.rod(
            foot + Vec3::Y * 0.95 * M,
            on(Vec2::new(foot.x + out.x, foot.z + out.z)),
            0.02 * M,
            5,
        );
    }
    let turn = aim(yaw) * Quat::from_rotation_x(-PI * 0.5);
    // A drum with a rim, vents on top and two doors to shade it.
    pile.of(Kind::Dark).turned(
        &[
            (0.001, -0.30),
            (0.17, -0.30),
            (0.25, -0.16),
            (0.27, 0.22),
            (0.30, 0.225),
            (0.30, 0.27),
            (0.26, 0.27),
            (0.25, 0.20),
        ]
        .map(|(r, y)| (r * M, y * M)),
        16,
        head,
        turn,
    );
    for side in [-1.0, 1.0] {
        let at = head + aim(yaw) * (Vec3::new(side * 0.40, 0.0, -0.40) * M);
        let door = aim(yaw) * Quat::from_rotation_y(side * -0.65);
        pile.of(Kind::Dark)
            .cuboid(Vec3::new(0.30, 0.46, 0.012) * M, at, door);
    }
}

/// The glass of the lamps, that glows by itself.
pub fn light() -> MeshData {
    let mut glass = Small::new();
    for (off, yaw, high) in LAMPS {
        let head = spot(off) + Vec3::Y * high * M;
        let ahead = aim(yaw) * Vec3::NEG_Z;
        glass.rod(
            head + ahead * 0.18 * M,
            head + ahead * 0.245 * M,
            0.25 * M,
            16,
        );
    }
    glass.mesh()
}

/// The crane: a truck, a mast, a lattice arm with a weight at one end, and at the other a platform
/// with the camera and whoever looks through it.
fn crane(pile: &mut Pile) {
    let foot = spot(Vec2::new(1.6, -0.5));
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z) * M;
    let iron = pile.of(Kind::Iron);
    iron.block(
        Vec3::new(2.3, 0.22, 1.3) * M,
        0.002,
        at(0.0, 0.52, 0.0),
        LEVEL,
    );
    iron.cone(
        at(0.0, 0.6, 0.0),
        at(0.0, 2.45, 0.0),
        0.24 * M,
        0.13 * M,
        10,
    );
    for x in [-0.85, 0.85] {
        for z in [-0.68, 0.68] {
            let hub = at(x, 0.34, z);
            let wide = Vec3::Z * 0.10 * M;
            pile.of(Kind::Dark)
                .rod(hub - wide, hub + wide, 0.34 * M, 14);
            pile.of(Kind::Iron)
                .rod(hub - wide * 1.1, hub + wide * 1.1, 0.16 * M, 10);
        }
    }
    // The arm leans up to the left, towards the cinema.
    let (tail, head) = (Vec3::new(1.9, 1.75, 0.0), Vec3::new(-4.6, 4.55, 0.0));
    let place = |p: Vec3| at(p.x, p.y, p.z);
    let steps = 9;
    for (y, z) in [(0.0, -0.17), (0.0, 0.17), (0.34, 0.0)] {
        let off = |k: f32| Vec3::new(0.0, y * k, z * k);
        pile.of(Kind::Iron).rod(
            place(tail + off(1.0)),
            place(head + off(0.45)),
            0.035 * M,
            5,
        );
    }
    let rung = |k: usize, y: f32, z: f32| {
        let f = k as f32 / steps as f32;
        let k = 1.0 - 0.55 * f;
        place(tail.lerp(head, f) + Vec3::new(0.0, y * k, z * k))
    };
    for k in 0..steps {
        let iron = pile.of(Kind::Iron);
        let top = rung(k, 0.34, 0.0);
        for z in [-0.17, 0.17] {
            iron.rod(rung(k, 0.0, z), top, 0.018 * M, 4);
            iron.rod(top, rung(k + 1, 0.0, z), 0.018 * M, 4);
        }
        iron.rod(rung(k, 0.0, -0.17), rung(k, 0.0, 0.17), 0.018 * M, 4);
    }
    pile.of(Kind::Dark).block(
        Vec3::new(0.62, 0.62, 0.62) * M,
        0.002,
        place(tail + Vec3::new(0.1, -0.1, 0.0)),
        LEVEL,
    );
    // The platform hangs level.
    let deck = head + Vec3::new(-0.35, -0.10, 0.0);
    pile.of(Kind::Timber)
        .block(Vec3::new(1.5, 0.07, 1.0) * M, 0.0008, place(deck), LEVEL);
    let rail = [
        Vec3::new(0.7, 0.62, -0.46),
        Vec3::new(-0.7, 0.62, -0.46),
        Vec3::new(-0.7, 0.62, 0.46),
        Vec3::new(0.7, 0.62, 0.46),
    ];
    let round = rail.map(|p| place(deck + p));
    pile.of(Kind::Iron).through(&round, 0.02 * M, 4);
    for p in rail {
        pile.of(Kind::Iron)
            .rod(place(deck + p.with_y(0.0)), place(deck + p), 0.02 * M, 4);
    }
    let left = Quat::from_rotation_y(PI * 0.5);
    somebody(
        pile,
        place(deck + Vec3::new(0.38, 0.06, 0.0)),
        left,
        Arms::Up,
        Kind::Slate,
        0.6,
    );
    pile.of(Kind::Dark).block(
        Vec3::new(0.34, 0.42, 0.34) * M,
        0.0008,
        place(deck + Vec3::new(0.40, 0.25, 0.0)),
        LEVEL,
    );
    // The camera: a box on a post, a long lens, and the two drums of film on top.
    let camera = deck + Vec3::new(-0.34, 1.12, 0.0);
    let look = Quat::from_rotation_z(0.30);
    let on_it = |x: f32, y: f32, z: f32| place(camera) + look * (Vec3::new(x, y, z) * M);
    pile.of(Kind::Iron).rod(
        place(deck + Vec3::new(-0.34, 0.0, 0.0)),
        place(camera),
        0.05 * M,
        7,
    );
    let dark = pile.of(Kind::Dark);
    dark.block(
        Vec3::new(0.52, 0.36, 0.28) * M,
        0.0015,
        on_it(0.0, 0.0, 0.0),
        look,
    );
    dark.cone(
        on_it(-0.25, 0.02, 0.0),
        on_it(-0.62, 0.02, 0.0),
        0.075 * M,
        0.11 * M,
        12,
    );
    let thick = Vec3::Z * M;
    for x in [-0.13, 0.17] {
        let hub = on_it(x, 0.33, 0.0);
        (pile.of(Kind::Dark)).rod(hub - thick * 0.07, hub + thick * 0.07, 0.185 * M, 16);
        (pile.of(Kind::White)).rod(hub - thick * 0.075, hub + thick * 0.075, 0.045 * M, 8);
    }
}
