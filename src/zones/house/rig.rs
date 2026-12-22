//! The rope with the sandbags on one end and the fire shutter on the other, the dish under the
//! bags, and the door that somebody painted on the wall behind the shutter.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::state::House;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zones::cinema::{hash, sheet};

/// The middle of the painted door.
pub const DOOR: Vec3 = Vec3::new(-7.0, 1.1, -5.3);
/// Half its width, and its height.
pub const OPENING: (f32, f32) = (0.95, 2.15);
/// Where the bags are, more or less.
pub const BAGS: Vec3 = Vec3::new(-2.4, 2.05, -5.78);
/// Where a ball lies in the dish.
pub const DISH: Vec3 = Vec3::new(-2.4, 0.945, -5.78);
/// The two pulleys, over the bags and over the shutter.
const PULLEYS: [Vec3; 2] = [Vec3::new(-2.4, 7.3, -5.78), Vec3::new(-6.72, 7.3, -5.98)];
/// The drum the rope runs onto, at the end of the shutter's roll.
const DRUM: Vec3 = Vec3::new(-6.86, 2.26, -6.4);
/// Height of the hook while the bags weigh nothing, and how far it comes down.
const HOOK: (f32, f32) = (2.74, 0.78);
/// The slats of the shutter, and the box over the door they roll up into.
const SLATS: u8 = 19;
const BOX: (f32, f32) = (2.15, 2.44);

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Rig {
    hook: NodeId,
    bags: [NodeId; 3],
    ropes: [NodeId; 2],
    slats: NodeId,
    foot: NodeId,
    leaves: [NodeId; 2],
    handles: [NodeId; 2],
    pulleys: [NodeId; 2],
    /// Everything there is only in the film, and the shutter, which there is in both years.
    pub film: Vec<NodeId>,
}

fn at(position: Vec3) -> Pose3 {
    Pose3::new(position, Quat::IDENTITY)
}

/// Height of one slat.
fn slat_pitch() -> f32 {
    OPENING.1 / f32::from(SLATS)
}

/// Where slat `row`, counted from the floor, is with the shutter `up` so far: on its way to the
/// roll, or wound onto that.
fn slat_at(row: u8, up: f32) -> Mat4 {
    const ROLL: f32 = 0.085;
    let y = (f32::from(row) + 0.5) * slat_pitch() + up * OPENING.1;
    let axle = Vec3::new(DOOR.x + 0.012 + ROLL, BOX.0 + 0.13, DOOR.z);
    let over = y - axle.y;
    if over <= 0.0 {
        return Mat4::from_translation(Vec3::new(DOOR.x + 0.012, y, DOOR.z));
    }
    let turn = Quat::from_rotation_z(-over / ROLL);
    // Every turn lies inside the last one.
    let radius = (ROLL - 0.004 * over / ROLL).max(0.02);
    Mat4::from_rotation_translation(turn, axle + turn * (Vec3::NEG_X * radius))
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

/// A door painted on canvas: panels, and the light and shade that were never there. The left leaf
/// is the left half.
fn paint() -> Texture2D {
    const W: u32 = 512;
    const H: u32 = 580;
    let mut pixels = Vec::with_capacity((W * H * 4) as usize);
    for y in 0..H {
        for x in 0..W {
            let leaf = (x % (W / 2)) as f32 / (W / 2) as f32;
            let v = y as f32 / H as f32;
            let mut tone = 1.0_f32;
            for (top, bottom) in [(0.07_f32, 0.36_f32), (0.42, 0.56), (0.62, 0.93)] {
                let (left, right) = (0.16, 0.84);
                let inside = leaf > left && leaf < right && v > top && v < bottom;
                if inside {
                    let (dx0, dx1) = (leaf - left, right - leaf);
                    let (dy0, dy1) = ((v - top) * 2.2, (bottom - v) * 2.2);
                    let edge = dx0.min(dx1).min(dy0).min(dy1);
                    tone = if edge < 0.035 {
                        // Lit from the upper left, by whoever held the brush.
                        if edge == dx0 || edge == dy0 {
                            0.52
                        } else {
                            1.38
                        }
                    } else {
                        0.88
                    };
                }
            }
            // Brush strokes along the grain, and thin paint at the edges.
            let stroke = hash(x / 3, y / 90 + 700) * 0.12 + hash(x, y) * 0.05;
            let seam = if !(0.015..=0.985).contains(&leaf) {
                0.35
            } else {
                1.0
            };
            let tone = tone * (0.88 + stroke) * seam;
            for channel in [176.0_f32, 70.0, 48.0] {
                pixels.push((channel * tone).clamp(0.0, 255.0) as u8);
            }
            pixels.push(255);
        }
    }
    Texture2D::from_rgba8(W, H, pixels)
}

/// Builds all of it.
pub fn build(
    scene: &mut Scene,
    stuff: &Stuff,
    rust: StandardMaterial,
    sack: StandardMaterial,
) -> Rig {
    let iron = stuff.metal(0x4a4642, 0.5);
    let brass = stuff.metal(0xc79a4b, 0.28);
    let enamel = stuff.paint(0xe6e2d6);
    let hemp = stuff.matt(0xa98d5e);
    let mut nodes = Vec::new();

    // The dish on its stand, worn to a ring by something round.
    let foot = Vec3::new(DISH.x, 0.0, DISH.z);
    let mut stand = Parts::new();
    stand.turned(
        &[
            (0.001, 0.0),
            (0.2, 0.0),
            (0.2, 0.03),
            (0.06, 0.08),
            (0.035, 0.2),
            (0.035, 0.51),
            (0.07, 0.59),
            (0.05, 0.63),
        ],
        24,
        foot,
        Quat::IDENTITY,
    );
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
    hook.ring(Vec3::Y * 0.03, Vec3::Z, 0.035, 0.009).bent(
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
            sack.with_color_hex(0xc65a3e)
        } else {
            sack
        };
        bag.spawn(scene, cloth, "sandbag", at(BAGS))
    });
    nodes.extend(bags);

    // The shutter: slats that hang from a roll in the box over the door.
    let (half, high) = OPENING;
    let pitch = slat_pitch();
    let mut slat = Parts::new();
    // Each is a shallow trough with a rolled edge that the next one hooks into.
    slat.cuboid(
        Vec3::new(0.006, pitch * 0.8, half * 2.0 - 0.01),
        Vec3::new(0.007, 0.0, 0.0),
        Quat::from_rotation_z(0.06),
    )
    .rod(
        Vec3::new(0.0, pitch * 0.44, 0.005 - half),
        Vec3::new(0.0, pitch * 0.44, half - 0.005),
        0.0125,
        8,
    );
    let slats = scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(slat.mesh()),
            rust,
            (0..SLATS)
                .map(|row| slat_at(row, 0.0))
                .collect::<Vec<Mat4>>(),
        )
        .with_name("house-shutter")
        .with_frustum_culled(false),
    );
    let mut foot = Parts::new();
    foot.block(
        Vec3::new(0.05, 0.07, half * 2.0 - 0.02),
        0.012,
        Vec3::Y * 0.035,
        Quat::IDENTITY,
    )
    .bent(
        &[
            Vec3::new(0.02, 0.05, -0.07),
            Vec3::new(0.06, 0.055, -0.06),
            Vec3::new(0.06, 0.055, 0.06),
            Vec3::new(0.02, 0.05, 0.07),
        ],
        0.008,
        8,
    );
    let foot = foot.spawn(scene, iron, "shutter-foot", at(DOOR.with_y(0.0)));
    let mut housing = Parts::new();
    let middle = (BOX.0 + BOX.1) * 0.5;
    housing
        .block(
            Vec3::new(0.3, BOX.1 - BOX.0, half * 2.0 + 0.16),
            0.025,
            Vec3::new(DOOR.x + 0.12, middle, DOOR.z),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.05, BOX.0, 0.07),
            0.01,
            Vec3::new(DOOR.x + 0.012, BOX.0 * 0.5, DOOR.z - half - 0.03),
            Quat::IDENTITY,
        )
        .block(
            Vec3::new(0.05, BOX.0, 0.07),
            0.01,
            Vec3::new(DOOR.x + 0.012, BOX.0 * 0.5, DOOR.z + half + 0.03),
            Quat::IDENTITY,
        );
    for k in 0..7_u8 {
        let z = DOOR.z - half + 0.05 + f32::from(k) * (half * 2.0 - 0.1) / 6.0;
        housing.egg(
            Vec3::splat(0.011),
            Vec3::new(DOOR.x + 0.27, BOX.1 - 0.05, z),
            Quat::IDENTITY,
        );
    }
    housing.spawn(scene, iron, "shutter-box", at(Vec3::ZERO));
    let mut drum = Parts::new();
    drum.rod(DRUM - Vec3::Z * 0.09, DRUM + Vec3::Z * 0.09, 0.07, 18)
        .rod(DRUM, DRUM.with_x(-7.0), 0.02, 8);
    drum.spawn(scene, iron, "shutter-drum", at(Vec3::ZERO));

    // The painted door: canvas on a frame, in two leaves hinged at the sides.
    let picture = scene.add_texture(paint());
    let flat = plain(0xffffff, 0.85, 0.0).with_albedo_map(picture);
    let leaves = [-1.0_f32, 1.0].map(|side| {
        let mut leaf = Parts::new();
        // Seen from the room the left of the picture is towards +Z.
        let part = if side > 0.0 {
            [0.0, 0.0, 0.5, 1.0]
        } else {
            [0.5, 0.0, 1.0, 1.0]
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
        leaf.spawn(scene, flat, "painted-door", at(hinge))
    });
    nodes.extend(leaves);
    let handles = [-1.0_f32, 1.0].map(|side| {
        let mut handle = Parts::new();
        handle
            .turned(
                &[
                    (0.001, 0.0),
                    (0.03, 0.0),
                    (0.028, 0.008),
                    (0.011, 0.012),
                    (0.011, 0.05),
                ],
                18,
                Vec3::ZERO,
                Quat::from_rotation_z(-FRAC_PI_2),
            )
            .bent(
                &[
                    Vec3::new(0.05, 0.0, 0.0),
                    Vec3::new(0.055, 0.0, side * 0.05),
                    Vec3::new(0.05, 0.004, side * 0.12),
                ],
                0.011,
                10,
            );
        handle.spawn(scene, brass, "door-handle", at(DOOR))
    });
    nodes.extend(handles);
    Rig {
        hook,
        bags,
        ropes,
        slats,
        foot,
        leaves,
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
        let to = DRUM + Vec3::X * 0.06 - far;
        let down = Quat::from_rotation_arc(Vec3::NEG_Y, to.normalize_or(Vec3::NEG_Y));
        put(self.ropes[1], far, down, Vec3::new(1.0, to.length(), 1.0));
        for pulley in self.pulleys.iter().zip(PULLEYS) {
            let turn = Quat::from_rotation_z(-house.shutter * HOOK.1 / 0.13);
            put(*pulley.0, pulley.1, turn, Vec3::ONE);
        }
        let (half, high) = OPENING;
        put(
            self.foot,
            DOOR.with_y(high * house.shutter),
            Quat::IDENTITY,
            Vec3::ONE,
        );
        let k = house.door * house.door * (3.0 - 2.0 * house.door);
        let shake = house.shake();
        // Somebody has papered over it since.
        let there = if house.reels == 0 {
            Vec3::ONE
        } else {
            Vec3::splat(1e-4)
        };
        for (index, side) in [-1.0_f32, 1.0].into_iter().enumerate() {
            let hinge = DOOR + Vec3::new(-0.06, -DOOR.y, side * half);
            let swing = Quat::from_rotation_y(side * (1.72 * k + 0.012 * shake.abs()));
            put(self.leaves[index], hinge, swing, there);
            let knob = Vec3::new(0.014, 1.04, -side * (half - 0.09));
            let turn = swing * Quat::from_rotation_x(side * 0.42 * shake.max(0.0));
            // Paint until there is colour, then brass.
            let solid = Vec3::new(house.real.max(0.02), 1.0, 1.0);
            put(
                self.handles[index],
                hinge + swing * knob,
                turn,
                solid * there,
            );
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.slats) {
            mesh.refit_matrices(|index, matrix| *matrix = slat_at(index as u8, house.shutter));
        }
    }
}
