//! The three doors and the levers for them: a folding bed with somebody in it, a hatch in the roof,
//! and a bandstand in two halves.

use relic::prelude::*;

use super::bed::{self, Sleeper};
use super::board;
use super::fall::smooth;
use super::kit::{Kind, Set, Skin, Skins, When};
use super::plan::{
    DOOR_1, DOOR_2, DOOR_3, EDGE, FLOORS, FRONT, GALLERY, HOLE_BACK, LEVERS, PLATE, PLATE_UP, RAIL,
    THICK, WALLS, WIDE,
};
use super::signals::{self, Signals};
use super::slab::Slab;
use super::state::Hotel;
use crate::interact::kit::Parts;
use crate::interact::spec::{Pose3, Toy};
use crate::interact::things::Stuff;

/// How deep the holes are.
const DEEP: f32 = FRONT - HOLE_BACK;

/// One leaf: its meshes, its hinge, the axis it turns about and how far.
#[derive(Clone, Debug)]
pub struct Leaf {
    pub nodes: Vec<NodeId>,
    pub door: usize,
    pub hinge: Pose3,
    pub axis: Vec3,
    /// How far it has turned when the door is open.
    pub open: f32,
}

/// All leaves and levers.
#[derive(Clone, Debug)]
pub struct Doors {
    leaves: Vec<Leaf>,
    levers: [NodeId; 3],
    signals: Signals,
    pub sleeper: Sleeper,
}

/// A leaf that is let go swings hard and settles.
fn ease(k: f32) -> f32 {
    let s = smooth(k);
    s + 0.05 * (k * std::f32::consts::PI * 3.0).sin() * (1.0 - k) * k * 4.0
}

/// Builds them.
pub fn build(scene: &mut Scene, skins: &Skins, stuff: &Stuff, signs: StandardMaterial) -> Doors {
    let wood = skins.of(Skin::Wood).1;
    let carpet = skins.of(Skin::Carpet).1;
    let parquet = skins.of(Skin::Parquet).1;
    let brass = stuff.metal(0xc79a4b, 0.25);
    let flat = Quat::IDENTITY;
    let mut leaves = Vec::new();

    // 1: the bed.
    leaves.push(bed::leaf(scene, skins));

    // 2: a hatch in the roof, hinged at its left edge, parquet below and boards above.
    let wide = DOOR_2.1 - DOOR_2.0 - 0.04;
    let at = Vec3::new(DOOR_2.0 + 0.01, FLOORS[3], FRONT - DEEP * 0.5);
    let hinge = Pose3::new(at, flat);
    let mut hatch = Parts::new();
    hatch.slab(
        Vec3::new(wide, THICK - 0.06, DEEP - 0.04),
        0.015,
        Vec3::new(wide * 0.5 + 0.01, 0.02, 0.0),
        flat,
    );
    let mut face = Parts::new();
    face.slab(
        Vec3::new(wide, 0.03, DEEP - 0.04),
        0.006,
        Vec3::new(wide * 0.5 + 0.01, -0.105, 0.0),
        flat,
    );
    let nodes = vec![
        hatch.spawn(scene, wood, "door-hatch", hinge),
        face.spawn(scene, parquet, "door-hatch-parquet", hinge),
    ];
    leaves.push(Leaf {
        nodes,
        door: 1,
        hinge,
        axis: Vec3::Z,
        open: 1.9,
    });

    // 3: the bandstand, a round stage in two halves that drop.
    for side in [-1.0_f32, 1.0] {
        let edge = if side < 0.0 { DOOR_3.0 } else { DOOR_3.1 };
        let half = DOOR_3.1;
        let hinge = Pose3::new(Vec3::new(edge, FLOORS[1], FRONT - DEEP * 0.5), flat);
        let mut leaf = Parts::new();
        let inwards = -side * (half * 0.5);
        leaf.slab(
            Vec3::new(half - 0.02, THICK - 0.06, DEEP - 0.04),
            0.012,
            Vec3::new(inwards, 0.0, 0.0),
            flat,
        );
        // Half a round step on top of it, its straight edge at the middle.
        let mut step = Parts::new();
        let radius = half - 0.05;
        for (r, low, high) in [(radius, 0.09, 0.2), (radius - 0.09, 0.2, 0.31)] {
            let point = |a: f32, r: f32| Vec3::new(-side * (half - r * a.cos()), 0.0, r * a.sin());
            leaf.sheet(30, 1, |u, v| {
                let a = (0.5 - u) * std::f32::consts::PI * side;
                let y = low + (high - low) * v;
                (point(a, r) + Vec3::Y * y, [a * r, y])
            });
            // The cut through the middle: a riser with a rounded nosing over it, and round the front
            // the same nosing once more.
            let cut = -side * (half - 0.006);
            leaf.cuboid(
                Vec3::new(0.012, high - low, r * 2.0),
                Vec3::new(cut, (low + high) * 0.5, 0.0),
                flat,
            );
            let nose = Vec3::new(cut, high - 0.006, 0.0);
            leaf.rod(nose - Vec3::Z * r, nose + Vec3::Z * r, 0.013, 8);
            let round: Vec<Vec3> = (0..=16_u8)
                .map(|k| {
                    let a = (f32::from(k) / 16.0 - 0.5) * std::f32::consts::PI;
                    point(a, r) + Vec3::Y * (high - 0.006)
                })
                .collect();
            leaf.bent(&round, 0.013, 6);
            // The carpet comes over the cut in a fringe.
            for k in 0..34_u8 {
                let z = (f32::from(k) / 33.0 * 2.0 - 1.0) * (r - 0.03);
                let root = Vec3::new(-side * (half + 0.002), high + 0.001, z);
                step.cone(root, root - Vec3::Y * 0.055, 0.006, 0.003, 4);
            }
            step.sheet(30, 1, |u, v| {
                let a = (u - 0.5) * std::f32::consts::PI * side;
                let at = point(a, r * v.max(0.01)) + Vec3::Y * (high + 0.002);
                (at, [at.x, at.z])
            });
        }
        // Its number is on the front of both halves, half on either: it comes apart with them.
        let (front, across) = (DEEP * 0.5 - 0.02, -side * (half - LARGE * 0.25));
        leaf.slab(
            Vec3::new(LARGE * 0.5, LARGE + 0.03, 0.026),
            0.006,
            Vec3::new(across, 0.0, front + 0.013),
            flat,
        );
        let mut number = Parts::new();
        let from = if side < 0.0 { 0.502 } else { 0.625 };
        number.card(
            Vec3::new(across, 0.0, front + 0.03),
            Vec3::X * (LARGE * 0.5 - 0.004),
            Vec3::Y * LARGE,
            [from, 0.752, from + 0.123, 0.998],
        );
        let nodes = vec![
            leaf.spawn(scene, wood, "door-stage", hinge),
            step.spawn(scene, carpet, "door-stage-carpet", hinge),
            number.spawn(scene, signs, "door-stage-number", hinge),
        ];
        leaves.push(Leaf {
            nodes,
            door: 2,
            hinge,
            axis: Vec3::Z,
            // Past the plumb, out of the way of what lies on the safe.
            open: side * 2.15,
        });
    }

    let levers = [0_usize, 1, 2].map(|index| {
        let mut lever = Parts::new();
        lever
            .cone(Vec3::ZERO, Vec3::Y * 0.60, 0.015, 0.011, 12)
            .egg(Vec3::new(0.038, 0.045, 0.038), Vec3::Y * 0.62, flat)
            .rod(Vec3::X * -0.035, Vec3::X * 0.035, 0.022, 14);
        lever.spawn(
            scene,
            brass,
            "lever",
            Pose3::new(LEVERS[index] - Vec3::Y * 0.1, flat),
        )
    });
    Doors {
        leaves,
        levers,
        signals: signals::build(scene, signs),
        sleeper: bed::sleeper(scene),
    }
}

/// The number of a door, big enough for whoever stands across the well.
fn number(p: &mut Parts, index: usize, at: Vec3, size: f32) {
    let x = index as f32 * 0.25;
    let part = [x + 0.002, 0.752, x + 0.248, 0.998];
    p.card(at, Vec3::X * size, Vec3::Y * size, part);
}

/// Where the numbers of the first two doors are on the front of the house, and how big all are.
const NUMBERS: [Vec3; 2] = [
    Vec3::new(WALLS[1], DOOR_1.1 + 0.5, FRONT + 0.125),
    Vec3::new(DOOR_2.1 + 0.52, FLOORS[3], FRONT + 0.125),
];
const LARGE: f32 = 0.64;

/// The stands of the levers with their numbers, and the ropes from them to the doors.
pub fn fittings(set: &mut Set, scene: &mut Scene, signs: StandardMaterial) -> NodeId {
    // A plate under each lever, tilted up at whoever stands behind the rail: up is open, down is shut.
    let plate = |lever: Vec3| lever + PLATE;
    let up = PLATE_UP;
    let turn = Quat::from_rotation_arc(Vec3::Y, up.normalize_or(Vec3::Y));
    let mut place = set.at(Mat4::IDENTITY, Kind::Prop, When::Both);
    place.of(Skin::Iron, |p| {
        for lever in LEVERS {
            let at = lever - Vec3::Y * 0.13;
            for x in [-0.045_f32, 0.045] {
                p.slab(
                    Vec3::new(0.014, 0.1, 0.16),
                    0.005,
                    at + Vec3::new(x, 0.0, 0.0),
                    Quat::IDENTITY,
                );
            }
            p.slab(
                Vec3::new(0.2, 0.016, 0.2),
                0.006,
                at - Vec3::Y * 0.048,
                Quat::IDENTITY,
            )
            .slab(
                Vec3::new(0.605, 0.31, 0.014),
                0.006,
                plate(lever) + Vec3::X * 0.032 - turn * Vec3::Z * 0.009,
                turn,
            );
        }
        // Posts that hold them up behind the rail.
        for x in [
            LEVERS[0].x - 0.85,
            LEVERS[0].x - 0.29,
            LEVERS[1].x * 0.5,
            LEVERS[1].x * 1.5,
            LEVERS[2].x + 0.29,
        ] {
            let top = Vec3::new(x, RAIL - 0.17, EDGE + 0.2);
            p.rod(top.with_y(super::plan::GALLERY), top, 0.018, 10);
        }
        let (a, b) = (LEVERS[0].x - 0.85, LEVERS[2].x + 0.29);
        p.rod(
            Vec3::new(a, RAIL - 0.24, EDGE + 0.2),
            Vec3::new(b, RAIL - 0.24, EDGE + 0.2),
            0.018,
            10,
        );
        for at in NUMBERS {
            p.slab(
                Vec3::new(LARGE + 0.03, LARGE + 0.03, 0.03),
                0.01,
                at - Vec3::Z * 0.017,
                Quat::IDENTITY,
            );
        }
    });
    // Along the rail, up the walls at the side and along the front of the house to the door each of
    // them works, so that nothing hangs across the well.
    let rail = EDGE - 0.13;
    let side = WIDE - 0.09;
    let front = FRONT + 0.16;
    let ways: [&[Vec3]; 3] = [
        &[
            Vec3::new(0.0, RAIL - 0.16, rail),
            Vec3::new(-side, RAIL - 0.16, rail),
            Vec3::new(-side, 7.45, rail),
            Vec3::new(-side, 7.45, front),
            Vec3::new(-side, 10.62, front),
            Vec3::new(WALLS[1] - 0.42, 10.62, front),
            Vec3::new(WALLS[1] - 0.42, DOOR_1.1 + 0.05, front),
        ],
        &[
            Vec3::new(0.62, RAIL - 0.16, rail),
            Vec3::new(0.62, GALLERY - 0.13, rail),
            Vec3::new(side, GALLERY - 0.13, rail),
            Vec3::new(side, 7.45, rail),
            Vec3::new(side, 7.45, front),
            Vec3::new(side, 10.62, front),
            Vec3::new(DOOR_2.1 + 0.05, 10.62, front),
            Vec3::new(DOOR_2.1 + 0.05, FLOORS[3] + 0.1, front),
        ],
        &[
            Vec3::new(1.24, RAIL - 0.22, rail),
            Vec3::new(1.24, GALLERY - 0.17, rail),
            Vec3::new(side, GALLERY - 0.17, rail),
            Vec3::new(side, 4.74, rail),
            Vec3::new(side, 4.74, front),
            Vec3::new(DOOR_3.1 + 0.05, 4.62, front),
            Vec3::new(DOOR_3.1 + 0.05, FLOORS[1], front),
        ],
    ];
    let mut wheels = set.at(Mat4::IDENTITY, Kind::Fine, When::Both);
    wheels.of(Skin::Brass, |p| {
        for (n, way) in ways.iter().enumerate() {
            for corner in way.windows(3) {
                // A pulley in every corner, in the plane of it.
                let (a, b) = (corner[1] - corner[0], corner[2] - corner[1]);
                let axis = a.cross(b).normalize_or(Vec3::X);
                p.turned(
                    &[
                        (0.001, -0.014),
                        (0.05, -0.014),
                        (0.04, 0.0),
                        (0.05, 0.014),
                        (0.001, 0.014),
                    ],
                    16,
                    corner[1] + Vec3::Y * (0.004 * n as f32),
                    Quat::from_rotation_arc(Vec3::Y, axis),
                );
            }
        }
    });
    wheels.of(Skin::Red, |p| {
        for (lever, way) in LEVERS.into_iter().zip(ways) {
            p.rod(lever + Vec3::new(0.0, -0.14, -0.1), way[0], 0.007, 5);
            for pair in way.windows(2) {
                p.rod(pair[0], pair[1], 0.007, 5);
            }
        }
    });
    board::back(&mut set.at(Mat4::IDENTITY, Kind::Prop, When::Both));
    signals::cases(&mut set.at(Mat4::IDENTITY, Kind::Prop, When::Both));
    let mut plates = Parts::new();
    for (index, lever) in LEVERS.into_iter().enumerate() {
        let x = index as f32 * 0.25;
        plates
            .card(
                plate(lever) + Vec3::X * 0.115,
                Vec3::X * 0.28,
                up * 0.28,
                [x + 0.004, 0.504, x + 0.246, 0.746],
            )
            .card(
                // The same sign as at the door itself.
                plate(lever) - Vec3::X * 0.145,
                Vec3::X * 0.22,
                up * 0.22,
                [x + 0.002, 0.752, x + 0.248, 0.998],
            );
    }
    for (index, at) in NUMBERS.into_iter().enumerate() {
        number(&mut plates, index, at, LARGE);
    }
    board::plan(&mut plates);
    plates.spawn(
        scene,
        signs,
        "lever-plates",
        Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    )
}

impl Doors {
    /// Moves everything to where `hotel` has it.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        for leaf in &self.leaves {
            let turn = Quat::from_axis_angle(leaf.axis, leaf.open * ease(hotel.leaf(leaf.door)));
            for node in &leaf.nodes {
                if let Some(mut node) = scene.node_mut_by_id(*node) {
                    node.set_rotation(leaf.hinge.rotation * turn);
                }
            }
            if leaf.door == 0 {
                self.sleeper.draw(scene, hotel, turn);
            }
        }
        self.signals.draw(scene, hotel);
        for (index, lever) in self.levers.iter().enumerate() {
            if let Some(mut node) = scene.node_mut_by_id(*lever) {
                // Up is open, down towards whoever pulls it is shut.
                let over = smooth(hotel.lever(index));
                let (shut, less) = super::plan::LEANS;
                node.set_rotation(Quat::from_rotation_x(shut - less * over));
            }
        }
    }

    /// The third lever, which is pulled once.
    pub const fn last(&self) -> NodeId {
        self.levers[2]
    }

    /// The first two levers as things to use: a toy for every part of them that one can point at. The
    /// first of each come first, and [`super::state::lever_of`] knows the rest.
    pub fn toys(&self) -> [Vec<Toy>; 2] {
        let toys = |lever: usize| {
            super::plan::grips(lever).map(|(focus, radius)| Toy {
                name: ["lever 1", "lever 2"][lever],
                verb: "Pull",
                focus,
                radius,
                parts: vec![self.levers[lever]],
                states: 1,
                start: 0,
                wheel: None,
            })
        };
        let [one, two] = [0, 1].map(toys);
        let first = vec![one[0].clone(), two[0].clone()];
        let rest = one.into_iter().skip(1).chain(two.into_iter().skip(1));
        [first, rest.collect()]
    }
}
