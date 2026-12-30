//! The rope with the sandbags on one end and the fire shutter on the other (that is in
//! `shutter.rs`), the dish under the bags, and the door that somebody painted on the wall behind
//! the shutter.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::shutter::{self, Shutter};
use super::state::House;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zones::cinema::sheet;

/// The middle of the painted door.
pub const DOOR: Vec3 = Vec3::new(-7.0, 1.1, -5.3);
/// Half its width, and its height.
pub const OPENING: (f32, f32) = (0.95, 2.15);
/// How the leaf on `side` of the way out stands, and how far its hinge has come along: they open
/// towards the room, since the end of the slide is right behind them, and the one next to the stage
/// keeps clear of the foot of the pilaster, which reaches into the opening.
pub fn swing(house: &House, side: f32) -> (Quat, Vec3) {
    let k = house.door * house.door * (3.0 - 2.0 * house.door);
    let (wide, along) = if side > 0.0 { (1.62, 0.0) } else { (1.12, 0.1) };
    let turn = Quat::from_rotation_y(-side * (wide * k + 0.012 * house.shake().abs()));
    (turn, Vec3::Z * (along * k))
}

/// The top of the light over the two leaves: with it a door has the proportions of one.
pub const TOP: f32 = 2.55;
/// Where the bags are, more or less.
pub const BAGS: Vec3 = Vec3::new(-2.4, 2.05, -5.78);
/// Where a ball lies in the dish.
pub const DISH: Vec3 = Vec3::new(-2.4, 0.945, -5.78);
/// The two pulleys, over the bags and over the shutter.
const PULLEYS: [Vec3; 2] = [Vec3::new(-2.4, 7.3, -5.78), Vec3::new(-6.72, 7.3, -5.0)];
/// Height of the hook while the bags weigh nothing, and how far it comes down.
const HOOK: (f32, f32) = (2.74, 0.78);
/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Rig {
    hook: NodeId,
    bags: [NodeId; 3],
    ropes: [NodeId; 2],
    shutter: Shutter,
    leaves: [NodeId; 2],
    light: NodeId,
    handles: [NodeId; 2],
    pulleys: [NodeId; 2],
    /// Everything there is only in the film, and the shutter, which there is in both years.
    pub film: Vec<NodeId>,
}

fn at(position: Vec3) -> Pose3 {
    Pose3::new(position, Quat::IDENTITY)
}

/// Sandbag number `index` as cloth: tied at the neck, slumped at the foot and lumpy in between.
fn sandbag(index: u32) -> MeshData {
    let fat = 0.122 + 0.012 * index as f32;
    let seed = index as f32 * 2.3;
    sheet(36, 28, move |u, v| {
        let angle = u * PI * 2.0;
        // From the middle of the foot, up the side, to the ruff over the cord.
        let (r, y) = if v < 0.12 {
            let k = v / 0.12;
            (fat * 0.93 * k.sqrt(), -0.565 + 0.03 * k * k)
        } else if v < 0.86 {
            let k = (v - 0.12) / 0.74;
            let belly = (1.0 - k).powf(0.42) * (1.0 - 0.1 * (1.0 - k).powi(6));
            (0.031 + (fat - 0.026) * belly, -0.535 + 0.335 * k)
        } else {
            let k = (v - 0.86) / 0.14;
            (0.031 + 0.034 * k, -0.2 + 0.065 * k)
        };
        let body = ((v - 0.05) * 4.0).clamp(0.0, 1.0) * ((0.9 - v) * 4.0).clamp(0.0, 1.0);
        let lumps = (angle * 2.0 + seed).sin() * 0.05
            + (angle * 3.0 - seed + v * 5.0).sin() * 0.035
            + (angle * 5.0 + v * 9.0).cos() * 0.014;
        // Folds that run into the cord.
        let folds = (angle * 13.0).sin() * 0.11 * ((v - 0.55) * 2.6).clamp(0.0, 1.0);
        let r = r * (1.0 + lumps * body + folds);
        let at = Vec3::new(r * angle.sin(), y, r * angle.cos());
        (at, [u * 0.78, -y])
    })
}

/// What it is made of.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    /// Sackcloth.
    pub sack: StandardMaterial,
    /// The slats of the shutter, and its hood.
    pub steel: StandardMaterial,
    /// Brass, dented and polished.
    pub brass: StandardMaterial,
    /// A door that somebody painted on canvas.
    pub paint: StandardMaterial,
}

/// Builds all of it.
pub fn build(scene: &mut Scene, stuff: &Stuff, looks: &Looks) -> Rig {
    let iron = stuff.metal(0x4a4642, 0.5);
    let enamel = stuff.paint(0xe6e2d6);
    let hemp = stuff.matt(0xa98d5e);
    let mut nodes = Vec::new();

    // The dish on its stand, worn to a ring by something round.
    let foot = Vec3::new(DISH.x, 0.0, DISH.z);
    let mut stand = Parts::new();
    stand
        .turned(
            &[
                (0.001, 0.0),
                (0.215, 0.0),
                (0.215, 0.016),
                (0.195, 0.032),
                (0.135, 0.052),
                (0.062, 0.085),
                (0.044, 0.14),
                (0.035, 0.2),
                (0.035, 0.49),
                (0.048, 0.52),
                (0.038, 0.545),
                (0.072, 0.595),
                (0.052, 0.635),
            ],
            24,
            foot,
            Quat::IDENTITY,
        )
        // Classic 1930s dark-rimmed rolled edge around the enamel basin.
        .ring(foot + Vec3::Y * 0.824, Vec3::Y, 0.258, 0.0085);
    stand.spawn(scene, iron, "dish-stand", at(Vec3::ZERO));
    let mut dish = Parts::new();
    dish.turned(
        &[
            (0.03, 0.63),
            (0.12, 0.655),
            (0.21, 0.73),
            (0.255, 0.82),
            (0.262, 0.825),
            (0.25, 0.82),
            (0.2, 0.745),
            (0.11, 0.685),
            (0.001, 0.67),
        ],
        40,
        foot,
        Quat::IDENTITY,
    );
    dish.spawn(scene, enamel, "dish", at(Vec3::ZERO));

    // Two pulleys on iron arms.
    let pulleys = PULLEYS.map(|pulley| {
        let mut wheel = Parts::new();
        wheel.turned(
            &[
                (0.001, -0.03),
                (0.15, -0.03),
                (0.15, -0.022),
                (0.125, -0.008),
                (0.125, 0.008),
                (0.15, 0.022),
                (0.15, 0.03),
                (0.001, 0.03),
            ],
            28,
            Vec3::ZERO,
            Quat::from_rotation_x(FRAC_PI_2),
        );
        for spoke in 0..5_u8 {
            let a = f32::from(spoke) / 5.0 * PI * 2.0;
            let way = Vec3::new(a.cos(), a.sin(), 0.0);
            wheel.rod(
                way * 0.02 + Vec3::Z * 0.034,
                way * 0.13 + Vec3::Z * 0.034,
                0.008,
                6,
            );
        }
        wheel.spawn(scene, iron, "pulley", at(pulley))
    });
    let mut arms = Parts::new();
    let near = PULLEYS[0];
    arms.rod(
        near + Vec3::Z * 0.05,
        near.with_z(-7.5) + Vec3::Y * 0.02,
        0.022,
        10,
    )
    .rod(
        near + Vec3::new(0.0, 0.0, -0.2),
        near.with_z(-7.5) + Vec3::Y * 0.8,
        0.014,
        8,
    );
    let far = PULLEYS[1];
    arms.rod(far + Vec3::Z * 0.06, far - Vec3::Z * 0.06, 0.02, 10)
        .rod(
            far - Vec3::Z * 0.06,
            far.with_x(-7.0) - Vec3::Z * 0.06,
            0.02,
            10,
        );
    arms.spawn(scene, iron, "pulley-arms", at(Vec3::ZERO));

    // The rope: the run between the pulleys never changes, the other two do.
    let mut across = Parts::new();
    across.rod(near + Vec3::Y * 0.135, far + Vec3::Y * 0.135, 0.013, 8);
    nodes.push(across.spawn(scene, hemp, "rope-across", at(Vec3::ZERO)));
    let ropes = [near - Vec3::X * 0.0, far - Vec3::X * 0.13].map(|top| {
        let mut rope = Parts::new();
        rope.rod(Vec3::ZERO, Vec3::NEG_Y, 0.013, 8);
        rope.spawn(scene, hemp, "rope", at(top))
    });
    nodes.extend(ropes);

    // The hook and the bags. One of them has a stain that never went grey.
    let mut hook = Parts::new();
    hook.ring(Vec3::Y * 0.03, Vec3::Z, 0.035, 0.009)
        .turned(
            &[
                (0.001, 0.06),
                (0.018, 0.06),
                (0.022, 0.075),
                (0.016, 0.095),
                (0.001, 0.098),
            ],
            14,
            Vec3::ZERO,
            Quat::IDENTITY,
        )
        .bent(
            &[
                Vec3::ZERO,
                Vec3::new(0.0, -0.07, 0.0),
                Vec3::new(0.05, -0.12, 0.0),
                Vec3::new(0.0, -0.17, 0.0),
                Vec3::new(-0.05, -0.12, 0.0),
            ],
            0.011,
            10,
        );
    let hook = hook.spawn(scene, iron, "hook", at(BAGS));
    nodes.push(hook);
    let bags = [0_u32, 1, 2].map(|index| {
        let mut bag = Parts::new();
        bag.add(&sandbag(index), Mat4::IDENTITY);
        // Cord round the neck, and a loop of it over the hook.
        bag.rod(Vec3::ZERO, Vec3::NEG_Y * 0.17, 0.007, 6)
            .ring(Vec3::NEG_Y * 0.186, Vec3::Y, 0.034, 0.008)
            .ring(Vec3::NEG_Y * 0.2, Vec3::Y, 0.036, 0.008);
        let cloth = if index == 0 {
            looks.sack.with_color_hex(0xc65a3e)
        } else {
            looks.sack
        };
        bag.spawn(scene, cloth, "sandbag", at(BAGS))
    });
    nodes.extend(bags);

    let shutter = shutter::build(scene, stuff, looks.steel, looks.steel);

    // The painted door: canvas on a frame, in two leaves hinged at the sides.
    let (half, high) = OPENING;
    let sill = 1.0 - high / TOP;
    let leaves = [-1.0_f32, 1.0].map(|side| {
        let mut leaf = Parts::new();
        // Seen from the room the left of the picture is towards +Z.
        let part = if side > 0.0 {
            [0.0, sill, 0.5, 1.0]
        } else {
            [0.5, sill, 1.0, 1.0]
        };
        let middle = Vec3::new(0.0, high * 0.5, -side * half * 0.5);
        for (x, out) in [(0.014, -1.0), (-0.014, 1.0)] {
            leaf.card(
                middle + Vec3::X * x,
                Vec3::Z * (out * half),
                Vec3::Y * high,
                part,
            );
        }
        let hinge = DOOR + Vec3::new(-0.06, -DOOR.y, side * half);
        leaf.spawn(scene, looks.paint, "painted-door", at(hinge))
    });
    nodes.extend(leaves);
    // The light over it stays where it is.
    let mut light = Parts::new();
    light.card(
        Vec3::new(DOOR.x + 0.014, (high + TOP) * 0.5, DOOR.z),
        Vec3::NEG_Z * (half * 2.0),
        Vec3::Y * (TOP - high),
        [0.0, 0.0, 1.0, sill],
    );
    let light = light.spawn(scene, looks.paint, "painted-light", at(Vec3::ZERO));
    nodes.push(light);
    let handles = [-1.0_f32, 1.0].map(|side| {
        // A stepped Art Deco escutcheon plate with mounting rivets, keyhole collar, and turned knob.
        let mut handle = Parts::new();
        handle
            .block(
                Vec3::new(0.012, 0.25, 0.066),
                0.004,
                Vec3::new(0.004, -0.045, side * 0.002),
                Quat::IDENTITY,
            )
            .block(
                Vec3::new(0.014, 0.276, 0.044),
                0.003,
                Vec3::new(0.003, -0.045, side * 0.002),
                Quat::IDENTITY,
            )
            .bead(0.0055, Vec3::new(0.011, 0.068, side * 0.002), Quat::IDENTITY)
            .bead(
                0.0055,
                Vec3::new(0.011, -0.158, side * 0.002),
                Quat::IDENTITY,
            )
            .ring(
                Vec3::new(0.011, -0.095, side * 0.002),
                Vec3::X,
                0.011,
                0.003,
            )
            .turned(
                &[
                    (0.001, 0.0),
                    (0.03, 0.006),
                    (0.024, 0.014),
                    (0.011, 0.02),
                    (0.011, 0.034),
                    (0.024, 0.042),
                    (0.031, 0.054),
                    (0.031, 0.062),
                    (0.022, 0.074),
                    (0.001, 0.078),
                ],
                26,
                Vec3::ZERO,
                Quat::from_rotation_z(-FRAC_PI_2),
            );
        handle.spawn(scene, looks.brass, "door-handle", at(DOOR))
    });
    nodes.extend(handles);
    Rig {
        hook,
        bags,
        ropes,
        shutter,
        leaves,
        light,
        handles,
        pulleys,
        film: nodes,
    }
}

impl Rig {
    /// Puts everything where `house` has it.
    pub fn draw(&self, scene: &mut Scene, house: &House) {
        let mut put = |node: NodeId, position: Vec3, turn: Quat, scale: Vec3| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_position(position);
                node.set_rotation(turn);
                node.set_scale(scale);
            }
        };
        let (weight, t) = (house.weight, house.time);
        let light = 1.0 - weight;
        // The hook comes down with the shutter going up: they share a rope.
        let sway = Vec3::new((t * 0.9).sin(), 0.0, (t * 0.7 + 1.0).cos()) * (0.03 * light);
        let hook = Vec3::new(BAGS.x, HOOK.0 - HOOK.1 * house.shutter, BAGS.z) + sway;
        put(self.hook, hook, Quat::IDENTITY, Vec3::ONE);
        for (index, bag) in self.bags.iter().enumerate() {
            let n = index as f32;
            // Without weight they float about over the hook like balloons on strings. The first
            // one is always a little heavy.
            let own = if index == 0 { weight.max(0.62) } else { weight };
            let up = 1.95 + 0.2 * (t * (0.6 + 0.13 * n) + n * 2.0).sin();
            let lean = up * (1.0 - own) + 0.34 * own;
            let round = Quat::from_rotation_y(n * 2.094 + 0.4 + 0.12 * light * (t * 0.3 + n).sin());
            let turn = round * Quat::from_rotation_z(lean);
            put(*bag, hook - Vec3::Y * 0.15, turn, Vec3::ONE);
        }
        let near = PULLEYS[0];
        let taut = near.y - hook.y - 0.05;
        put(
            self.ropes[0],
            near,
            Quat::IDENTITY,
            Vec3::new(1.0, taut, 1.0),
        );
        let far = PULLEYS[1] - Vec3::X * 0.13;
        let to = shutter::ROPE - far;
        let down = Quat::from_rotation_arc(Vec3::NEG_Y, to.normalize_or(Vec3::NEG_Y));
        put(self.ropes[1], far, down, Vec3::new(1.0, to.length(), 1.0));
        for pulley in self.pulleys.iter().zip(PULLEYS) {
            let turn = Quat::from_rotation_z(-house.shutter * HOOK.1 / 0.13);
            put(*pulley.0, pulley.1, turn, Vec3::ONE);
        }
        let (half, _) = OPENING;
        let shake = house.shake();
        // Somebody has papered over it since.
        let there = if house.reels == 0 {
            Vec3::ONE
        } else {
            Vec3::splat(1e-4)
        };
        put(self.light, Vec3::ZERO, Quat::IDENTITY, there);
        for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let (swing, along) = swing(house, side);
            let hinge = DOOR + Vec3::new(-0.06, -DOOR.y, side * half) + along;
            put(self.leaves[index], hinge, swing, there);
            let knob = Vec3::new(0.014, 0.91, -side * (half - 0.066));
            // Keep the bolted escutcheon plate vertical on the leaf so the two plates never cross.
            let turn = swing * Quat::from_rotation_x(side * 0.015 * shake);
            // Paint until there is colour, then brass.
            let solid = if house.real > 0.03 {
                Vec3::new(house.real, 1.0, 1.0)
            } else {
                Vec3::splat(1e-4)
            };
            put(
                self.handles[index],
                hinge + swing * knob,
                turn,
                solid * there,
            );
        }
        self.shutter.draw(scene, house.shutter);
    }
}
