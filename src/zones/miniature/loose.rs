//! The loose things of the loft. Each is modelled once, and hung in the scene twice: as big as it
//! is, and again outside, twenty times as big.

mod made;

use relic::glam::EulerRot;
use relic::prelude::*;

pub use made::{SPOKES, tiny};
use made::{ball, bucket, can, duck, emptied, globe, jug, reel, wheel};

use super::ground;
use super::scale::TIMES;
use super::state::Stage;
use crate::interact::bearer::{Bearer, Bearing, Carrier, carried_by};
use crate::interact::film::Thing;
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;
use crate::shared::Shared;

/// The things, by index.
pub const BALL: usize = 0;
pub const WHEEL: usize = 4;
pub const REEL: usize = 5;
pub const CAN: usize = 6;
pub const JUG: usize = 7;
pub const GLOBE: usize = 8;
pub const DUCK: usize = 9;
pub const BUCKET: usize = 10;
/// The can once it has run out.
pub const EMPTY: usize = 11;
pub const COUNT: usize = 12;
/// The little tree across the track, which nobody can take: it is there to say why.
pub const TREE_ITEM: usize = COUNT;

/// Radius of the beach balls, and of the wheel and the reel.
pub const BALL_R: f32 = 0.13;
pub const WHEEL_R: f32 = 0.28;

/// What the model's rules have to know of a thing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Size {
    /// How far its skin is from its middle, as it lies.
    pub radius: f32,
    /// Whether it rolls.
    pub round: bool,
    /// How far its colour reaches.
    pub glow: f32,
}

const fn size(radius: f32, round: bool, glow: f32) -> Size {
    Size {
        radius,
        round,
        glow,
    }
}

/// By item.
pub const SIZES: [Size; COUNT] = [
    size(BALL_R, true, 0.62),
    size(BALL_R, true, 0.62),
    size(BALL_R, true, 0.62),
    size(BALL_R, true, 0.62),
    size(0.06, false, 0.9),
    size(0.05, false, 0.9),
    size(0.105, false, 0.9),
    size(0.125, false, 0.7),
    size(0.09, false, 0.6),
    size(0.05, false, 0.5),
    size(0.13, false, 0.8),
    size(0.1, false, 0.5),
];

/// The rack for the balls on the left wall: the middles of its rings.
pub const RINGS: [Vec3; 3] = [
    Vec3::new(-3.72, 1.10, 1.15),
    Vec3::new(-3.72, 1.10, 1.60),
    Vec3::new(-3.72, 1.10, 2.05),
];

/// The bench under the right eaves, where the jug and the globe stand: its middle and its size.
pub const BENCH: (Vec3, Vec3) = (Vec3::new(3.75, 0.42, 2.05), Vec3::new(0.62, 0.84, 1.5));

/// Where each of them starts.
pub fn homes() -> [Pose3; COUNT] {
    let at = |x: f32, y: f32, z: f32, yaw: f32| {
        Pose3::new(Vec3::new(x, y, z), Quat::from_rotation_y(yaw))
    };
    let bench = BENCH.0.y + BENCH.1.y * 0.5;
    // Between the hills, where the first turn of the handwheel rolls it over to the depot.
    let lean = Vec2::new(0.05, -0.08);
    // Just inside the open panes, where the conductor holds the wheel out.
    let window = Pose3::new(Vec3::new(0.10, 1.30, -2.60), Quat::from_rotation_y(-0.18));
    [
        at(-2.45, BALL_R, 1.75, 0.4),
        Pose3::new(RINGS[1] + Vec3::Y * 0.05, Quat::from_rotation_x(0.5)),
        Pose3::new(RINGS[2] + Vec3::Y * 0.05, Quat::from_rotation_z(0.8)),
        Pose3::new(
            ground::on(lean) + Vec3::Y * (BALL_R + 0.002),
            Quat::from_euler(EulerRot::XYZ, 0.7, 0.3, 1.2),
        ),
        window,
        window,
        Pose3::new(Vec3::new(0.82, 1.055, -2.765), Quat::IDENTITY),
        at(3.72, bench + 0.125, 1.62, 0.6),
        at(3.70, bench + 0.085, 2.25, 0.0),
        at(-1.35, 0.05, 2.75, 0.9),
        at(-1.75, 0.13, 3.2, 0.2),
        at(0.4, 0.1, 1.5, 0.0),
    ]
}

/// What the film knows of them.
pub fn things() -> Vec<Thing> {
    let glow = |i: usize| SIZES[i].glow;
    vec![
        Thing::today(glow(0)),
        Thing::prop(glow(1)),
        Thing::prop(glow(2)),
        Thing::prop(glow(3)),
        Thing::prop(glow(4)).waiting(),
        Thing::prop(glow(5)).waiting(),
        Thing::prop(glow(6)).waiting(),
        Thing::prop(glow(7)),
        Thing::prop(glow(8)),
        Thing::today(glow(9)),
        Thing::today(glow(10)),
        Thing::prop(glow(11)).waiting(),
        Thing::prop(0.0).unmarked(),
    ]
}

/// The nodes of one thing: what the game moves, what turns in it, and the same outside.
#[derive(Clone, Copy, Debug)]
pub struct Pair {
    /// The group the game moves.
    pub near: NodeId,
    spin: NodeId,
    /// The giant.
    pub far: NodeId,
}

impl Pair {
    /// Draws item `index` of `stage`, and its twin outside.
    pub fn draw(&self, scene: &mut Scene, stage: &Stage, index: usize) {
        let (pose, there) = stage.items[index];
        if let Some(spin) = scene.transform_mut(self.spin) {
            spin.rotation = stage.spins[index];
        }
        let far = super::scale::outside(pose.position);
        // The reel is as big as the wheel only in here; over the set it would be a hole in the sky.
        let shown = there
            && stage.film
            && (index != REEL || stage.bodies[REEL].is_some())
            && far.length() < 150.0
            && super::scale::has_twin(pose.position, SIZES[index].radius);
        scene.set_visible(self.far, shown);
        if let Some(giant) = scene.transform_mut(self.far) {
            giant.position = far;
            giant.rotation = pose.rotation * stage.spins[index];
        }
    }
}

type Made = Vec<(Parts, StandardMaterial)>;

/// Hangs `made` in the scene at both sizes.
fn hang(scene: &mut Scene, name: &str, made: Made, home: Pose3) -> Pair {
    let pose = |p: Pose3| Transform {
        position: p.position,
        rotation: p.rotation,
        ..Transform::IDENTITY
    };
    let near = scene.add_group(name, pose(home));
    let spin = scene.add_group_to(near, "spin", Transform::IDENTITY);
    let far = scene.add_group(
        "twin",
        Transform::IDENTITY
            .with_uniform_scale(TIMES)
            .with_visible(false),
    );
    for (index, (parts, material)) in made.into_iter().enumerate() {
        let geometry = Geometry::custom(parts.mesh());
        for group in [spin, far] {
            let mesh = Mesh::new(geometry.clone(), material)
                .with_name(name)
                .with_cast_shadow(index == 0);
            scene.add_mesh_to(group, mesh);
        }
    }
    Pair { near, spin, far }
}

/// Models everything and hangs it up.
pub fn build(scene: &mut Scene, stuff: &Stuff) -> (Vec<Item>, Vec<Pair>) {
    let homes = homes();
    let mut items = Vec::with_capacity(COUNT);
    let mut pairs = Vec::with_capacity(COUNT);
    let mut add = |scene: &mut Scene,
                   name: &'static str,
                   made: Made,
                   half: Vec3,
                   mass: f32,
                   nature: Nature,
                   hold: Quat| {
        let pair = hang(scene, name, made, homes[items.len()]);
        items.push(Item {
            name,
            parts: vec![pair.near],
            half,
            home: homes[items.len()],
            mass,
            hold,
            nature,
        });
        pairs.push(pair);
    };
    let level = Quat::IDENTITY;
    let light = Nature::BALL;
    for colours in [
        [0xc8321f, 0x1f6fa8],
        [0xc8321f, 0xd8a530],
        [0x2f8f5a, 0xd8a530],
        [0xc8321f, 0xc8321f],
    ] {
        add(
            scene,
            "beach ball",
            ball(stuff, colours),
            Vec3::splat(BALL_R),
            0.2,
            light,
            level,
        );
    }
    let edge = Vec3::new(WHEEL_R, WHEEL_R, 0.052);
    let shown = Quat::from_rotation_y(-0.35);
    let slow = Nature::PLAIN.with_bounce(0.2);
    add(scene, "cartwheel", wheel(stuff), edge, 6.0, slow, shown);
    add(scene, "reel", reel(stuff, WHEEL_R), edge, 2.5, slow, shown);
    let keel = Nature::PLAIN.with_bounce(0.15).with_keel();
    add(
        scene,
        "can of colour",
        can(stuff),
        Vec3::new(0.085, 0.1, 0.085),
        1.6,
        keel,
        level,
    );
    add(
        scene,
        "jug",
        jug(stuff),
        Vec3::new(0.08, 0.12, 0.09),
        1.1,
        keel,
        Quat::from_rotation_y(0.7),
    );
    add(
        scene,
        "snow globe",
        globe(stuff),
        Vec3::new(0.062, 0.0855, 0.062),
        0.9,
        keel,
        level,
    );
    let duck = duck(stuff);
    let bobs = Nature::PLAIN
        .with_bounce(0.45)
        .with_density(0.22)
        .with_keel()
        .kicked();
    add(
        scene,
        "rubber duck",
        duck,
        Vec3::new(0.037, 0.045, 0.055),
        0.08,
        bobs,
        level,
    );
    add(
        scene,
        "bucket",
        bucket(stuff),
        Vec3::new(0.142, 0.13, 0.142),
        1.3,
        keel,
        level,
    );
    add(
        scene,
        "empty can",
        emptied(stuff),
        Vec3::new(0.085, 0.1, 0.085),
        0.4,
        Nature::PLAIN.with_bounce(0.35),
        level,
    );
    // It has no picture of its own: that is the model's.
    items.push(Item {
        name: "little tree",
        parts: Vec::new(),
        half: Vec3::splat(0.05),
        home: tree_seat(),
        mass: 1.0,
        hold: level,
        nature: slow,
    });
    (items, pairs)
}

/// Where the little tree is looked at.
fn tree_seat() -> Pose3 {
    let at = ground::on(super::state::TREE) + Vec3::Y * 0.03;
    Pose3::new(at, Quat::IDENTITY)
}

/// The track under the little tree: it holds it fast.
struct Wedged;

impl Bearer for Wedged {
    fn reset(&mut self) {}

    fn step(&mut self, _dt: f32, _called: bool, _laden: bool) {}

    fn seat(&self) -> Pose3 {
        tree_seat()
    }

    fn bearing(&self) -> Bearing {
        Bearing::Away
    }
}

/// Why the little tree cannot be taken.
pub fn wedged() -> Carrier {
    Carrier {
        item: TREE_ITEM,
        calls: Vec::new(),
        passing: "Wedged fast across the track. Something that rolls could knock it away",
        by: carried_by(&Shared::new(Wedged)),
    }
}
