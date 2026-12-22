//! The door as one takes it off the screen: no larger than a book, and it opens on the desert it
//! stood in. What runs out of it is sand, which weighs nothing here either.

use relic::prelude::*;

use super::props::Looks;
use super::rig::{OPENING, TOP};
use super::state::DOORLET;
use crate::interact::film::{Acts, Facts};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;
use crate::zones::cinema::{hash, shash};

/// Half its size, frame and all.
pub const SMALL: Vec3 = Vec3::new(0.114, 0.15, 0.014);
/// The picture of the door in it: half as wide, and as high.
const WIDE: f32 = 0.106;
const HIGH: f32 = WIDE * TOP / OPENING.0;
/// Height of the leaves, and of their foot.
const LEAF: f32 = HIGH * OPENING.1 / TOP;
const SILL: f32 = -HIGH * 0.5;
/// How far a leaf opens, and the seconds it takes.
const AJAR: f32 = 1.15;
const OPENS: f32 = 1.1;
/// The patch of the still that is behind it, and how far away that seems, in uv a unit of slope.
const VIEW: ([f32; 2], [f32; 2]) = ([0.075, 0.09], [0.20, 0.30]);
const DEEP: Vec2 = Vec2::new(0.10, 0.075);
/// Grains in the air, seconds they are out, and metres a second they come out at.
const GRAINS: usize = 90;
const LASTS: f32 = 3.6;

/// One grain of sand.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Grain {
    at: Vec3,
    speed: Vec3,
    /// Seconds since it came out; none before that.
    age: Option<f32>,
}

/// The small door in somebody's hand.
#[derive(Clone, Debug)]
pub struct Peep {
    /// How far open it is, `0.0..=1.0`.
    pub open: f32,
    /// How the view through it is shifted by where one looks from.
    shift: Vec2,
    grains: Vec<Grain>,
    /// Grains that have come out, with the part of the next one.
    out: f32,
}

impl Default for Peep {
    fn default() -> Self {
        Self {
            open: 0.0,
            shift: Vec2::ZERO,
            grains: vec![Grain::default(); GRAINS],
            out: 0.0,
        }
    }
}

impl Peep {
    /// Moves on by `dt`: it opens while somebody has it in their hand.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let held = facts.holds(DOORLET);
        let was = self.open;
        self.open = (self.open + if held { dt / OPENS } else { -dt * 3.0 }).clamp(0.0, 1.0);
        let pose = facts.items.get(DOORLET).map(|item| item.pose);
        if let Some(pose) = pose.filter(|_| was == 0.0 && self.open > 0.0) {
            acts.cue("sand-runs", pose.position, 0.5);
        }
        let heavy = facts.coloured(DOORLET);
        if let Some(pose) = pose.filter(|_| self.open > 0.3) {
            let eye = pose.rotation.inverse() * (facts.eye - pose.position);
            let slope = eye.truncate() / eye.z.max(0.12);
            self.shift = slope.clamp(Vec2::splat(-0.9), Vec2::splat(0.9)) * DEEP;
            let before = self.out as usize;
            self.out += dt * GRAINS as f32 / LASTS * 0.98;
            for n in before..self.out as usize {
                let k = n as u32;
                let across = shash(k, 411) * WIDE * 0.55;
                let grain = Vec3::new(across, SILL + 0.004 + 0.016 * hash(k, 412), 0.012);
                let way = Vec3::new(
                    shash(k, 413) * 0.03,
                    -0.075 + 0.03 * shash(k, 414),
                    0.045 + 0.05 * hash(k, 415),
                );
                self.grains[n % GRAINS] = Grain {
                    at: pose.position + pose.rotation * grain,
                    speed: pose.rotation * way,
                    age: Some(0.0),
                };
            }
        }
        for (index, grain) in self.grains.iter_mut().enumerate() {
            let Some(age) = grain.age.map(|age| age + dt).filter(|age| *age < LASTS) else {
                grain.age = None;
                continue;
            };
            grain.age = Some(age);
            if heavy {
                grain.speed.y -= 9.81 * dt;
            } else {
                // It pours out, and then has forgotten what for.
                let n = index as f32;
                let drift = Vec3::new(
                    (age * 0.9 + n).sin() * 0.03,
                    0.012 + (age * 0.7 + n * 1.7).sin() * 0.02,
                    (age * 0.8 + n * 2.3).cos() * 0.03,
                );
                grain.speed += (drift - grain.speed) * (1.5 * dt);
            }
            grain.at += grain.speed * dt;
        }
    }
}

/// Its nodes that move by themselves; they hang on the item.
#[derive(Clone, Copy, Debug)]
pub struct Toy {
    leaves: [NodeId; 2],
    view: NodeId,
    sand: NodeId,
}

fn hang(scene: &mut Scene, on: NodeId, parts: Parts, look: StandardMaterial, name: &str) -> NodeId {
    let mesh = Mesh::new(Geometry::custom(parts.mesh()), look)
        .with_name(name)
        .with_cast_shadow(false);
    scene.add_mesh_to(on, mesh)
}

/// Builds it at `home`. Returns the item, and what is to be drawn of it.
pub fn build(scene: &mut Scene, stuff: &Stuff, looks: &Looks, home: Pose3) -> (Item, Toy) {
    let none = Quat::IDENTITY;
    // The frame, and a back to it with the same door on that, shut for good.
    let mut frame = Parts::new();
    let (x, y) = (SMALL.x - 0.004, SMALL.y - 0.0045);
    for side in [-1.0_f32, 1.0] {
        frame
            .block(
                Vec3::new(0.008, SMALL.y * 2.0, SMALL.z * 2.0),
                0.0025,
                Vec3::X * (side * x),
                none,
            )
            .block(
                Vec3::new(SMALL.x * 2.0, 0.009, SMALL.z * 2.0),
                0.0025,
                Vec3::Y * (side * y),
                none,
            );
    }
    frame.cuboid(
        Vec3::new(WIDE * 2.0, HIGH, 0.004),
        Vec3::NEG_Z * (SMALL.z - 0.004),
        none,
    );
    let frame = frame.spawn(scene, looks.brass, "doorlet-frame", home);
    let sill = 1.0 - OPENING.1 / TOP;
    let mut faces = Parts::new();
    faces.card(
        Vec3::NEG_Z * (SMALL.z - 0.0015),
        Vec3::NEG_X * (WIDE * 2.0),
        Vec3::Y * HIGH,
        [0.0, 0.0, 1.0, 1.0],
    );
    // The light over the leaves.
    faces.card(
        Vec3::new(0.0, SILL + (LEAF + HIGH) * 0.5, 0.010),
        Vec3::X * (WIDE * 2.0),
        Vec3::Y * (HIGH - LEAF),
        [0.0, 0.0, 1.0, sill],
    );
    hang(scene, frame, faces, looks.sun, "doorlet");
    let mut view = Parts::new();
    view.card(
        Vec3::new(0.0, SILL + LEAF * 0.5, -0.006),
        Vec3::X * (WIDE * 2.0),
        Vec3::Y * LEAF,
        [0.0, 0.0, 1.0, 1.0],
    );
    let ([u, v], [w, h]) = VIEW;
    let mut far = looks.desert;
    (far.uv_offset, far.uv_scale) = ([u, v], [w, h]);
    let view = hang(scene, frame, view, far, "doorlet-view");
    let leaves = [-1.0_f32, 1.0].map(|side| {
        let mut leaf = Parts::new();
        let part = if side < 0.0 {
            [0.0, sill, 0.5, 1.0]
        } else {
            [0.5, sill, 1.0, 1.0]
        };
        for (z, out) in [(0.0012, 1.0_f32), (-0.0012, -1.0)] {
            leaf.card(
                Vec3::new(-side * WIDE * 0.5, SILL + LEAF * 0.5, z),
                Vec3::X * (out * WIDE),
                Vec3::Y * LEAF,
                part,
            );
        }
        let leaf = hang(scene, frame, leaf, looks.sun, "doorlet-leaf");
        if let Some(mut node) = scene.node_mut_by_id(leaf) {
            node.set_position(Vec3::new(side * WIDE, 0.0, 0.0105));
        }
        let mut pull = Parts::new();
        let grip = Vec3::new(-side * (WIDE - 0.0075), SILL + 1.06 / TOP * HIGH, 0.0055);
        pull.rod(grip - Vec3::Y * 0.022, grip + Vec3::Y * 0.022, 0.0016, 8);
        for y in [-0.017_f32, 0.017] {
            let foot = grip + Vec3::Y * y;
            pull.rod(foot, foot.with_z(0.0), 0.0011, 6);
        }
        hang(scene, leaf, pull, looks.brass, "doorlet-pull");
        leaf
    });
    let mut grain = Parts::new();
    grain.add(&relic::core::sphere_mesh(0.0011, 4, 5), Mat4::IDENTITY);
    let sand = scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(grain.mesh()),
            stuff.matt(0xf0dcb0),
            vec![Mat4::from_scale(Vec3::ZERO); GRAINS],
        )
        .with_name("doorlet-sand")
        .with_cast_shadow(false)
        .with_frustum_culled(false),
    );
    let item = Item {
        name: "small door",
        parts: vec![frame],
        half: SMALL,
        home,
        mass: 0.6,
        hold: Quat::from_rotation_y(0.12),
        nature: Nature::PLAIN,
    };
    (item, Toy { leaves, view, sand })
}

impl Toy {
    /// The node that is not part of the item.
    pub fn loose(self) -> NodeId {
        self.sand
    }

    /// Draws it as `peep` has it.
    pub fn draw(self, scene: &mut Scene, peep: &Peep) {
        let k = peep.open * peep.open * (3.0 - 2.0 * peep.open);
        for (leaf, side) in self.leaves.into_iter().zip([-1.0_f32, 1.0]) {
            if let Some(mut leaf) = scene.node_mut_by_id(leaf) {
                leaf.set_rotation(Quat::from_rotation_y(side * AJAR * k));
            }
        }
        let ([u, v], _) = VIEW;
        if let Some(view) = scene.material_mut(self.view) {
            view.uv_offset = [u - peep.shift.x, v + peep.shift.y];
        }
        if let Some(sand) = scene.instanced_mesh_mut(self.sand) {
            sand.refit_matrices(|index, matrix| {
                let grain = peep.grains.get(index).copied().unwrap_or_default();
                // They come out of nothing and go back to it.
                let size = grain.age.map_or(0.0, |age| {
                    (age * 8.0).min(1.0) * ((LASTS - age) * 1.5).clamp(0.0, 1.0)
                });
                let size = size * (0.7 + 0.8 * hash(index as u32, 416));
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat(size),
                    Quat::IDENTITY,
                    grain.at,
                );
            });
        }
    }
}
