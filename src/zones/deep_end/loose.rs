//! What lies and floats about: two balls, what a swimming lesson needs, and ducks in a row.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::kit::Frame;
use super::pools::{PLUNGE, SPLASH, SPLASH_Y};
use super::surface::Outline;
use super::{HALL_Z, Mats, WATER_Y, aged, duck, gear, plumbing};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::{self, Stuff};

/// The shelf the ducks sit on: its wall, its span along it, height and depth.
pub(super) fn shelf_wall() -> Frame {
    Frame::wall_z(HALL_Z.1, -1.0)
}
pub(super) const SHELF: ((f32, f32), f32, f32) = ((-5.1, -3.1), 1.32, 0.2);
/// Places of some of them in the list, for the scripted visit.
pub(super) const POLO: usize = 0;
pub(super) const BUOY: usize = 4;
pub(super) const BOTTLE: usize = 5;
pub(super) const FLIPPER: usize = 7;
pub(super) const RING: usize = 8;
pub(super) const BALL: usize = 14;
/// The wheel of the sluice comes after all of them (see [`super::valves`]).
pub(super) const WHEEL: usize = 17;
/// The first of the ducks, and how many there are.
pub(super) const DUCKS: (usize, usize) = (9, 5);
/// How large the ducks are, against one that fits a hand.
const DUCK: f32 = 1.55;

/// Height of the middle of a thing of half height `half` afloat in a full pool.
fn afloat(half: f32, density: f32) -> f32 {
    WATER_Y + half * (1.0 - 2.0 * density)
}

/// Where to aim at the row of ducks: at the head of the middle one, so that a ball clears the edge
/// of the shelf.
pub(super) fn middle_duck() -> Vec3 {
    let ((from, to), high, deep) = SHELF;
    shelf_wall().at((from + to) * 0.5, high + 0.16, deep * 0.52)
}

/// Adds them all. The first eight are those that make the most noise.
pub(super) fn build(scene: &mut Scene, mats: &Mats, stuff: &Stuff) -> Vec<Item> {
    let at = |x: f32, y: f32, z: f32, turn: Quat| Pose3::new(Vec3::new(x, y, z), turn);
    let yaw = Quat::from_rotation_y;
    let mut items = vec![
        polo(scene, stuff, at(3.75, 0.111, 4.75, yaw(0.4))),
        gear::buoy_item(
            scene,
            stuff,
            at(SPLASH.x.0 + 1.0, afloat(0.048, 0.11), 9.7, yaw(0.7)),
        ),
        brick(scene, stuff, at(-3.2, 0.037, -14.3, yaw(0.5))),
        things::bucket(scene, stuff, at(3.5, 0.132, 12.95, yaw(1.2))),
    ];
    let (u, v, n) = plumbing::BUOY;
    let hook = plumbing::valve_wall().at(u, v, n);
    items.push(things::lifebuoy(
        scene,
        stuff,
        Pose3::new(hook, Quat::from_rotation_z(FRAC_PI_2)),
    ));
    items.push(things::bottle(
        scene,
        at(5.72, 0.468 + 0.121, 4.6, yaw(0.0)),
    ));
    items.push(gear::torpedo_item(
        scene,
        stuff,
        at(PLUNGE.x.1 - 0.9, afloat(0.09, 0.13), -17.3, yaw(0.5)),
    ));
    items.push(gear::flipper_item(
        scene,
        stuff,
        at(-3.85, 0.037, 1.5, yaw(0.35)),
    ));
    // By the rail, where the first of the pools begins, as if for the ducks across it.
    items.push(gear::ring_item(
        scene,
        stuff,
        0xf0c62a,
        at(0.62, 0.012, 9.35, yaw(0.2)),
    ));

    let wall = shelf_wall();
    let ((from, to), high, deep) = SHELF;
    for k in 0..DUCKS.1 {
        let u = from + 0.2 + (to - from - 0.4) * k as f32 / 4.0;
        let place = wall.at(u, high + 0.045 * DUCK + 0.001, deep * 0.52);
        // Each looks a little its own way.
        let turn = yaw(PI + 0.25 * (k as f32 * 2.1).sin());
        items.push(rubber_duck(scene, mats, (DUCK, k), Pose3::new(place, turn)));
    }
    items.push(playball(scene, stuff, at(4.35, 0.116, -6.35, yaw(0.9))));
    // And what nobody has dived for yet.
    let bottom = |x: f32, half: f32, z: f32, turn: f32| at(x, SPLASH_Y + half, z, yaw(turn));
    let ring = bottom(-1.75, 0.012, 8.05, 1.0);
    items.push(gear::ring_item(scene, stuff, 0xe8506a, ring));
    items.push(gear::stick_item(
        scene,
        stuff,
        bottom(-2.45, 0.015, 8.5, 0.9),
    ));
    items
}

/// The outline of `item` where it floats, if it does.
pub(super) fn outline(item: &Item) -> Option<Outline> {
    let half = item.half;
    if item.nature.density >= 1.0 {
        return None;
    }
    let wide = half.x.max(half.z);
    Some(match item.name {
        "lifebuoy" => {
            let middle = wide - half.y;
            // The tube is cut above or below its middle.
            let low = 1.0 - 2.0 * item.nature.density;
            let cut = half.y * (1.0 - low * low).max(0.0).sqrt();
            Outline::Round(middle + cut, middle - cut)
        }
        "flipper" => Outline::Board(wide),
        // It is four times as long as it is wide, which the surface has no outline for.
        "torpedo buoy" => return None,
        _ if item.nature.ball => {
            let low = 1.0 - 2.0 * item.nature.density;
            Outline::Round(half.x * (1.0 - low * low).max(0.0).sqrt(), 0.0)
        }
        _ => Outline::Round((half.x + half.z) * 0.45, 0.0),
    })
}

/// A bath duck as it was bought.
pub(super) fn rubber_duck(
    scene: &mut Scene,
    mats: &Mats,
    (scale, k): (f32, usize),
    home: Pose3,
) -> Item {
    let skin = aged::vinyl(mats.things).with_roughness(0.30);
    let body = duck::duck(scale, k, aged::DUCK_THEN);
    Item {
        name: "rubber duck",
        parts: vec![body.spawn(scene, skin, "duck", home)],
        half: duck::HALF * scale,
        home,
        mass: 0.08 * scale.powi(3),
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN
            .with_bounce(0.45)
            .with_density(0.22)
            .with_keel()
            .kicked(),
    }
}

/// A water polo ball: yellow rubber with black seams.
fn polo(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    const R: f32 = 0.109;
    let mut ball = Parts::new();
    ball.egg(Vec3::splat(R), Vec3::ZERO, Quat::IDENTITY);
    let mut seams = Parts::new();
    for axis in [Vec3::X, Vec3::Y, Vec3::Z] {
        seams.ring(Vec3::ZERO, axis, R - 0.0006, 0.0019);
        for s in [-1.0_f32, 1.0] {
            let off = 0.062;
            seams.ring(
                axis * (s * off),
                axis,
                (R * R - off * off).sqrt() - 0.0005,
                0.0016,
            );
        }
    }
    seams.turned(
        &[(0.006, 0.0), (0.004, 0.0012), (0.0, 0.0012)],
        10,
        Vec3::Y * (R - 0.0006),
        Quat::IDENTITY,
    );
    Item {
        name: "water polo ball",
        parts: vec![
            ball.spawn(scene, stuff.plastic(0xd8a92c), "polo-ball", home),
            seams.spawn(scene, stuff.matt(0x24221c), "polo-seams", home),
        ],
        half: Vec3::splat(R),
        home,
        mass: 0.43,
        hold: Quat::IDENTITY,
        nature: Nature::BALL.with_density(0.15).with_bounce(0.66),
    }
}

/// A hard rubber playball, red with a white band: it comes back from whatever it hits.
fn playball(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    const R: f32 = 0.115;
    let mut ball = Parts::new();
    ball.egg(Vec3::splat(R), Vec3::ZERO, Quat::IDENTITY);
    Item {
        name: "playball",
        parts: vec![ball.spawn(scene, stuff.matt(0xb04a35), "playball", home)],
        half: Vec3::splat(R),
        home,
        mass: 0.5,
        hold: Quat::IDENTITY,
        nature: Nature::BALL.with_density(0.3).with_bounce(0.84),
    }
}

/// The rubber brick children dive for.
fn brick(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> Item {
    let size = Vec3::new(0.215, 0.072, 0.105);
    let mut body = Parts::new();
    body.block(size, 0.012, Vec3::ZERO, Quat::IDENTITY);
    // The frog moulded in its top, and the ribs along its sides.
    for s in [-1.0_f32, 1.0] {
        body.block(
            Vec3::new(0.16, 0.004, 0.012),
            0.0018,
            Vec3::new(0.0, size.y * 0.5, s * 0.03),
            Quat::IDENTITY,
        );
        body.block(
            Vec3::new(0.012, 0.004, 0.048),
            0.0018,
            Vec3::new(s * 0.074, size.y * 0.5, 0.0),
            Quat::IDENTITY,
        );
        for k in 0..3 {
            let y = -0.016 + 0.016 * k as f32;
            body.block(
                Vec3::new(0.18, 0.005, 0.004),
                0.0015,
                Vec3::new(0.0, y, s * size.z * 0.5),
                Quat::IDENTITY,
            );
        }
    }
    Item {
        name: "diving brick",
        parts: vec![body.spawn(scene, stuff.matt(0xa6402c), "diving-brick", home)],
        half: size * 0.5,
        home,
        mass: 2.3,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN.with_density(1.5).with_bounce(0.16),
    }
}
