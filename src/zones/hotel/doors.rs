//! The three doors and the levers for them: a folding bed with somebody in it, a hatch in the roof,
//! and a bandstand in two halves.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::fall::smooth;
use super::kit::{Kind, Set, Skin, Skins, When};
use super::plan::{Cell, DOOR_1, DOOR_2, DOOR_3, FLOORS, FRONT, HOLE_BACK, LEVERS, THICK, WALLS};
use super::slab::Slab;
use super::state::Hotel;
use crate::interact::kit::Parts;
use crate::interact::spec::{Pose3, Toy};
use crate::interact::things::Stuff;

/// How deep the holes are.
const DEEP: f32 = FRONT - HOLE_BACK;

/// One leaf: its meshes, its hinge, the axis it turns about and how far.
#[derive(Clone, Debug)]
struct Leaf {
    nodes: Vec<NodeId>,
    door: usize,
    hinge: Pose3,
    axis: Vec3,
    /// How far it has turned when the door is open.
    open: f32,
}

/// All leaves and levers.
#[derive(Clone, Debug)]
pub struct Doors {
    leaves: Vec<Leaf>,
    levers: [NodeId; 3],
}

/// The bed's own space: the middle of its hinge edge, on the floor of its room, `+Y` up from that
/// floor and `+Z` towards the front of the house.
pub fn bed_hinge() -> Pose3 {
    let y = (DOOR_1.0 + DOOR_1.1) * 0.5;
    let at = Vec3::new(WALLS[1] - THICK * 0.5, y, HOLE_BACK);
    Pose3::new(at, Cell::Bed.turn())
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
    let ticking = skins.of(Skin::Ticking).1;
    let linen = skins.of(Skin::Linen).1;
    let velvet = skins.of(Skin::Velvet).1;
    let brass = stuff.metal(0xc79a4b, 0.25);
    let flat = Quat::IDENTITY;
    let mut leaves = Vec::new();

    // 1: the bed. In its own space the hinge is behind its head.
    let hinge = bed_hinge();
    let wide = DOOR_1.1 - DOOR_1.0 - 0.04;
    let long = DEEP - 0.04;
    let mut frame = Parts::new();
    frame
        .slab(
            Vec3::new(wide, 0.12, long),
            0.02,
            Vec3::new(0.0, 0.06, long * 0.5),
            flat,
        )
        .slab(
            Vec3::new(wide, 0.62, 0.06),
            0.03,
            Vec3::new(0.0, 0.4, 0.05),
            flat,
        );
    for side in [-1.0_f32, 1.0] {
        let x = side * (wide * 0.5 - 0.05);
        frame.turned(
            &[
                (0.035, 0.0),
                (0.035, 0.12),
                (0.028, 0.2),
                (0.04, 0.32),
                (0.028, 0.44),
                (0.05, 0.5),
                (0.001, 0.56),
            ],
            14,
            Vec3::new(x, 0.0, long - 0.06),
            flat,
        );
    }
    let mut mattress = Parts::new();
    mattress.slab(
        Vec3::new(wide - 0.14, 0.26, long - 0.16),
        0.07,
        Vec3::new(0.0, 0.25, long * 0.5),
        flat,
    );
    let mut sheets = Parts::new();
    for x in [-0.44_f32, 0.44] {
        sheets.slab(
            Vec3::new(0.78, 0.16, 0.42),
            0.075,
            Vec3::new(x, 0.43, 0.32),
            Quat::from_rotation_x(0.18),
        );
    }
    // Whoever sleeps here is as empty as everybody else, and keeps the hat on.
    let tilt = Quat::from_rotation_x(-1.15) * Quat::from_rotation_y(0.3);
    let mut hat = Parts::new();
    hat.turned(
        &[
            (0.165, 0.0),
            (0.162, 0.012),
            (0.106, 0.006),
            (0.104, 0.07),
            (0.09, 0.115),
            (0.05, 0.135),
            (0.001, 0.138),
        ],
        30,
        Vec3::new(-0.42, 0.56, 0.36),
        tilt,
    );
    sheets.slab(
        Vec3::new(wide - 0.1, 0.035, 0.3),
        0.012,
        Vec3::new(0.0, 0.41, 0.72),
        flat,
    );
    // A blanket with somebody under it.
    let mut blanket = Parts::new();
    blanket.sheet(40, 30, |u, v| {
        let x = (u - 0.5) * (wide - 0.06);
        let z = 0.82 + v * (long - 0.95);
        let body = (-((x + 0.42) / 0.26).powi(2)).exp() * (1.0 - 0.35 * v) * 0.2;
        let feet = (-((x + 0.42) / 0.2).powi(2) - ((v - 0.86) / 0.07).powi(2)).exp() * 0.12;
        let edge = (1.0 - (2.0 * u - 1.0).abs().powi(10)).max(0.0);
        let crease = 0.008 * (x * 31.0 + z * 9.0).sin();
        let y = 0.31 + (0.085 + body + feet + crease) * edge;
        // Facing up: across first, then towards the head.
        (Vec3::new(x, y, long + 0.82 - 0.13 - z), [x, z])
    });
    let mut sign = Parts::new();
    number(
        &mut sign,
        0,
        Vec3::new(0.0, -0.012, long * 0.5),
        Vec3::X,
        Vec3::Z,
        0.42,
    );
    let nodes = vec![
        frame.spawn(scene, wood, "door-bed", hinge),
        mattress.spawn(scene, ticking, "door-bed-mattress", hinge),
        hat.spawn(scene, stuff.matt(0x2a2023), "door-bed-hat", hinge),
        sheets.spawn(scene, linen, "door-bed-sheets", hinge),
        blanket.spawn(scene, velvet, "door-bed-blanket", hinge),
        sign.spawn(scene, signs, "door-sign", hinge),
    ];
    leaves.push(Leaf {
        nodes,
        door: 0,
        hinge,
        axis: Vec3::X,
        open: -FRAC_PI_2 * 0.97,
    });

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
    let mut sign = Parts::new();
    let middle = Vec3::new(wide * 0.5 + 0.01, 0.0, 0.0);
    number(
        &mut sign,
        1,
        middle - Vec3::Y * 0.124,
        Vec3::NEG_X,
        Vec3::Z,
        0.42,
    );
    number(
        &mut sign,
        1,
        middle + Vec3::new(0.0, 0.114, 0.0),
        Vec3::X,
        Vec3::NEG_Z,
        0.42,
    );
    let nodes = vec![
        hatch.spawn(scene, wood, "door-hatch", hinge),
        face.spawn(scene, parquet, "door-hatch-parquet", hinge),
        sign.spawn(scene, signs, "door-sign", hinge),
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
            leaf.cuboid(
                Vec3::new(0.006, high - low, r * 2.0),
                Vec3::new(-side * (half - 0.004), (low + high) * 0.5, 0.0),
                flat,
            );
            step.sheet(30, 1, |u, v| {
                let a = (u - 0.5) * std::f32::consts::PI * side;
                let at = point(a, r * v.max(0.01)) + Vec3::Y * (high + 0.002);
                (at, [at.x, at.z])
            });
        }
        let mut sign = Parts::new();
        // Its number is on the underside, over the safe.
        if side < 0.0 {
            number(
                &mut sign,
                2,
                Vec3::new(half * 0.5, -0.1, 0.0),
                Vec3::X,
                Vec3::Z,
                0.36,
            );
        } else {
            number(
                &mut sign,
                2,
                Vec3::new(-half * 0.5, -0.1, 0.0),
                Vec3::X,
                Vec3::Z,
                0.36,
            );
        }
        let nodes = vec![
            leaf.spawn(scene, wood, "door-stage", hinge),
            step.spawn(scene, carpet, "door-stage-carpet", hinge),
            sign.spawn(scene, signs, "door-sign", hinge),
        ];
        leaves.push(Leaf {
            nodes,
            door: 2,
            hinge,
            axis: Vec3::Z,
            open: side * 1.5,
        });
    }

    let levers = [0_usize, 1, 2].map(|index| {
        let mut lever = Parts::new();
        lever
            .cone(Vec3::ZERO, Vec3::Y * 0.36, 0.013, 0.010, 12)
            .knob(Vec3::new(0.034, 0.04, 0.034), Vec3::Y * 0.38, flat)
            .rod(Vec3::X * -0.035, Vec3::X * 0.035, 0.022, 14);
        lever.spawn(
            scene,
            brass,
            "lever",
            Pose3::new(LEVERS[index] - Vec3::Y * 0.1, flat),
        )
    });
    Doors { leaves, levers }
}

/// A plate with the number of a door.
pub fn number(p: &mut Parts, index: usize, at: Vec3, right: Vec3, up: Vec3, size: f32) {
    let x = index as f32 * 0.25;
    p.card(at, right * size, up * size, [x, 0.0, x + 0.25, 0.5]);
}

/// The stands of the levers with their numbers, and the ropes from them to the doors.
pub fn fittings(set: &mut Set, scene: &mut Scene, signs: StandardMaterial) -> NodeId {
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
            );
        }
    });
    // Over pulleys on the front of the house to the door each of them works.
    let to = [
        Vec3::new(WALLS[1] + 0.02, DOOR_1.1 + 0.25, FRONT + 0.12),
        Vec3::new(DOOR_2.0 - 0.2, FLOORS[3] + 0.02, FRONT + 0.12),
        Vec3::new(DOOR_3.1 + 0.16, FLOORS[1] + 0.02, FRONT + 0.12),
    ];
    let mut wheels = set.at(Mat4::IDENTITY, Kind::Fine, When::Both);
    wheels.of(Skin::Brass, |p| {
        for at in to {
            p.turned(
                &[
                    (0.001, -0.02),
                    (0.07, -0.02),
                    (0.055, 0.0),
                    (0.07, 0.02),
                    (0.001, 0.02),
                ],
                18,
                at,
                Quat::from_rotation_z(FRAC_PI_2),
            );
        }
    });
    wheels.of(Skin::Red, |p| {
        for (lever, at) in LEVERS.into_iter().zip(to) {
            let from = lever + Vec3::new(0.0, -0.12, -0.1);
            let points: Vec<Vec3> = (0..=10)
                .map(|k| {
                    let t = k as f32 / 10.0;
                    from.lerp(at + Vec3::Y * 0.06, t) - Vec3::Y * (0.5 * t * (1.0 - t))
                })
                .collect();
            p.bent(&points, 0.007, 5);
        }
    });
    let mut plates = Parts::new();
    for (index, lever) in LEVERS.into_iter().enumerate() {
        // Tilted up at whoever stands at the rail.
        let at = lever + Vec3::new(0.0, -0.155, 0.125);
        let up = Vec3::new(0.0, 0.75, -0.66);
        number(&mut plates, index, at, Vec3::X, up, 0.15);
    }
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
            let turn = Quat::from_axis_angle(leaf.axis, leaf.open * ease(hotel.doors[leaf.door]));
            for node in &leaf.nodes {
                if let Some(mut node) = scene.node_mut_by_id(*node) {
                    node.set_rotation(leaf.hinge.rotation * turn);
                }
            }
        }
        for (lever, open) in self.levers.iter().zip(hotel.doors) {
            if let Some(mut node) = scene.node_mut_by_id(*lever) {
                node.set_rotation(Quat::from_rotation_x(0.55 - 1.1 * smooth(open)));
            }
        }
    }

    /// The levers as things to use.
    pub fn toys(&self) -> Vec<Toy> {
        ["lever 1", "lever 2", "lever 3"]
            .into_iter()
            .enumerate()
            .map(|(index, name)| Toy {
                name,
                verb: "Pull",
                focus: LEVERS[index] + Vec3::Y * 0.06,
                radius: 0.2,
                parts: vec![self.levers[index]],
                states: 2,
                start: u8::from(super::state::START[index]),
                wheel: None,
            })
            .collect()
    }
}
