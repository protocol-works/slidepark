//! What is on the front of the tower: the lid over the way in, of planks and straps, and beside it a
//! crane that stands out from the wall. A rope goes from the lid over its two blocks to a holder for a
//! flower pot.

use relic::prelude::*;

use super::plan::HATCH;
use super::rig::{between, place, strands};
use super::set::{Set, Stick, still};
use super::state::{Leaf, Terminus};
use super::third::{self, ARM, POST, block, fast, holder};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// How high over the middle of the pot the hoop is it stands in, and how far over that the rope begins.
const HOOP: f32 = 0.068;
const HUNG: f32 = 0.50;
/// Out of the wall.
const OUT: Vec3 = Vec3::NEG_Z;

/// Its nodes.
pub struct Crane {
    /// The planks of the lid and the iron on it.
    lid: [NodeId; 2],
    rope: NodeId,
    holder: NodeId,
}

/// The planks, and their straps, hinges, bolts and the ring the rope is made fast to. The origin is the
/// hinge, at the top.
fn lid() -> [Parts; 2] {
    const PLANKS: i32 = 9;
    const ROUND: f32 = 0.985;
    let (mut wood, mut iron) = (Parts::new(), Parts::new());
    let middle = Vec3::NEG_Y;
    let wide = 2.0 * ROUND / PLANKS as f32;
    for k in 0..PLANKS {
        let x = (k as f32 + 0.5) * wide - ROUND;
        let far = x.abs() + wide * 0.5;
        let near = (x.abs() - wide * 0.5).max(0.0);
        let half = |x: f32| (ROUND * ROUND - x * x).max(0.0).sqrt();
        // Sawn to the round at either end, each its own shade of the same board.
        let (long, short) = (half(near), half(far));
        let (inner, outer) = if x > 0.0 {
            (long, short)
        } else {
            (short, long)
        };
        let (a, b) = (x - wide * 0.5 + 0.004, x + wide * 0.5 - 0.004);
        let at = |x: f32, y: f32, z: f32| middle + Vec3::new(x, y, z);
        let ring = |z: f32| {
            [
                at(a, -inner, z),
                at(b, -outer, z),
                at(b, outer, z),
                at(a, inner, z),
            ]
        };
        let lift = 0.003 * (k as f32 * 2.3).sin();
        super::set::hewn_at(&mut wood, ring(-0.045 + lift), ring(0.02), k as f32 * 0.37);
    }
    for y in [-0.42, 0.30, 0.78] {
        let half = (ROUND * ROUND - y * y).max(0.0).sqrt() - 0.03;
        super::set::block(
            &mut iron,
            Vec3::new(half * 2.0, 0.085, 0.012),
            0.004,
            middle + Vec3::new(0.0, y, -0.054),
            Quat::IDENTITY,
        );
        for k in 0..PLANKS {
            let x = (k as f32 + 0.5) * wide - ROUND;
            if x.abs() < half - 0.05 {
                iron.bead(0.017, middle + Vec3::new(x, y, -0.062), Quat::IDENTITY);
            }
        }
    }
    iron.ring(middle + Vec3::Z * -0.03, Vec3::Z, ROUND, 0.024);
    for x in [-0.42, 0.42] {
        super::set::block(
            &mut iron,
            Vec3::new(0.085, 0.86, 0.012),
            0.004,
            Vec3::new(x, -0.45, -0.060),
            Quat::IDENTITY,
        );
        iron.stick(
            Vec3::new(x - 0.11, 0.0, -0.03),
            Vec3::new(x + 0.11, 0.0, -0.03),
            0.030,
            12,
        );
    }
    // The ring, standing up from its plate.
    let foot = Vec3::new(0.0, -third::FAST, -0.055);
    super::set::block(
        &mut iron,
        Vec3::new(0.15, 0.15, 0.012),
        0.004,
        foot,
        Quat::IDENTITY,
    );
    iron.ring(foot - Vec3::Z * 0.05, Vec3::X, 0.045, 0.011);
    [wood, iron]
}

/// The crane itself.
fn stands() -> Parts {
    let mut iron = Parts::new();
    let foot = super::plan::TOWER + Vec3::new(POST.x, POST.y, 0.0);
    let up = |out: f32| foot + OUT * out;
    let turn = Quat::from_rotation_arc(Vec3::Y, OUT);
    iron.turned(
        &[
            (0.0, 0.0),
            (0.13, 0.0),
            (0.13, 0.03),
            (0.06, 0.06),
            (0.045, 0.14),
            (0.040, ARM + 0.10),
            (0.055, ARM + 0.12),
            (0.055, ARM + 0.16),
            (0.0, ARM + 0.24),
        ],
        16,
        foot,
        turn,
    );
    for k in 0..4 {
        let a = std::f32::consts::FRAC_PI_4 + k as f32 * std::f32::consts::FRAC_PI_2;
        let at = up(0.03) + Vec3::new(a.cos(), a.sin(), 0.0) * 0.10;
        iron.bead(0.016, at, Quat::IDENTITY);
    }
    // The arm, and a strut that curls under it.
    let over = OUT * 0.075;
    iron.stick(up(ARM) + over, block(0) + over - Vec3::X * 0.16, 0.028, 12);
    let strut: Vec<Vec3> = (0..=10)
        .map(|k| {
            let t = k as f32 / 10.0 * std::f32::consts::FRAC_PI_2;
            up(ARM - 0.72 + 0.74 * t.sin()) - Vec3::X * 0.72 * (1.0 - t.cos())
        })
        .collect();
    iron.bent(&strut, 0.017, 8);
    iron.ring(up(ARM - 0.22) - Vec3::X * 0.20, Vec3::Y, 0.13, 0.012);
    for k in 0..2 {
        // A sheave between two cheeks.
        let at = block(k);
        for side in [-0.026, 0.026] {
            super::set::block(
                &mut iron,
                Vec3::new(0.085, 0.010, 0.17),
                0.004,
                at + Vec3::Y * side + OUT * 0.02,
                Quat::IDENTITY,
            );
        }
        iron.turned(
            &[
                (0.0, -0.016),
                (0.058, -0.016),
                (0.044, 0.0),
                (0.058, 0.016),
                (0.0, 0.016),
            ],
            20,
            at,
            Quat::IDENTITY,
        );
    }
    iron
}

/// The holder: a hoop, a cross under it and three chains that meet over it. The origin is where the middle
/// of a pot is, and out of the wall is up.
fn hoop() -> Parts {
    let mut iron = Parts::new();
    let ring = OUT * HOOP;
    iron.ring(ring, Vec3::Z, 0.150, 0.010);
    for k in 0..3 {
        let a = k as f32 / 3.0 * std::f32::consts::TAU + 0.4;
        let side = Vec3::new(a.cos(), a.sin(), 0.0);
        let (low, high) = (ring + side * 0.150, OUT * (HOOP + HUNG - 0.06));
        // A chain drawn tight: links one way and the other in turn.
        for j in 0..14 {
            let (a, b) = (j as f32 / 14.0 - 0.012, (j + 1) as f32 / 14.0 + 0.012);
            let across = if j % 2 == 0 { Vec3::Y } else { side };
            let off = across.cross((high - low).normalize()).normalize_or(Vec3::Y) * 0.0065;
            for way in [-1.0, 1.0] {
                iron.stick(
                    low.lerp(high, a) + off * way,
                    low.lerp(high, b) + off * way,
                    0.0032,
                    4,
                );
            }
        }
        // And what keeps the pot from slipping through.
        let under: Vec<Vec3> = [(0.150, 0.0), (0.122, -0.10), (0.092, -0.205), (0.0, -0.215)]
            .map(|(r, h)| ring + side * r + OUT * h)
            .to_vec();
        iron.bent(&under, 0.006, 6);
    }
    iron.ring(OUT * (HOOP + HUNG - 0.035), Vec3::Y, 0.026, 0.007);
    iron
}

impl Crane {
    pub fn new(set: &mut Set<'_>) -> Self {
        let [wood, iron] = lid();
        let (boards, green, black) = (set.skins.slats, set.skins.iron, set.skins.black);
        let lid = [
            set.put(wood, boards, "terminus-hatch", 2),
            set.put(iron, black, "terminus-hatch-iron", 2),
        ];
        set.put(stands(), green, "terminus-hatch-crane", 2);
        let mut length = Parts::new();
        strands(&mut length, 1.0, 5.0);
        let hemp = StandardMaterial::from_hex(0x9c8560)
            .with_roughness(0.95)
            .with_rim(0.0);
        let rope = set.scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(length.mesh()), hemp, 3)
                .with_name("terminus-hatch-rope")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        set.join(rope, 2);
        let node = hoop().spawn(
            set.scene,
            set.skins.brass,
            "terminus-hatch-holder",
            still(Vec3::ZERO),
        );
        let holder = set.join(node, 2);
        // A saucer of the same clay as the pot: one sees what is missing.
        let mut saucer = Parts::new();
        saucer.turned(
            &[
                (0.0, 0.0),
                (0.096, 0.0),
                (0.128, 0.030),
                (0.134, 0.034),
                (0.128, 0.038),
                (0.094, 0.012),
                (0.0, 0.012),
            ],
            28,
            OUT * (HOOP - 0.205),
            Quat::from_rotation_arc(Vec3::Y, OUT),
        );
        let saucer = saucer.spawn(
            set.scene,
            set.skins.clay,
            "terminus-hatch-saucer",
            still(Vec3::ZERO),
        );
        set.scene.graph_mut().set_parent(saucer, Some(holder));
        Self { lid, rope, holder }
    }

    /// Moves it to where it is.
    pub fn show(&self, scene: &mut Scene, now: &Terminus) {
        let open = now.lid();
        for node in self.lid {
            place(
                scene,
                node,
                third::hinge(),
                Quat::from_rotation_x(open),
                Vec3::ONE,
            );
        }
        let at = hangs(now);
        place(scene, self.holder, at.position, at.rotation, Vec3::ONE);
        let end = at.position + at.rotation * OUT * (HOOP + HUNG);
        let top = OUT * 0.058;
        let ends = [
            (fast(open) - Vec3::Z * 0.05, block(0) + Vec3::X * -0.03),
            (block(0) + top, block(1) + top),
            (block(1) + Vec3::X * -0.05, end),
        ];
        if let Some(rope) = scene.instanced_mesh_mut(self.rope) {
            rope.refit_matrices(|k, matrix| {
                let (a, b) = ends[k.min(2)];
                *matrix = between(a, b);
            });
        }
    }
}

/// Where a pot is in the holder, and how it is turned: it swings on its rope.
pub fn hangs(now: &Terminus) -> Pose3 {
    let since = match now.hatch {
        Leaf::Shut => 99.0,
        Leaf::Opens(t) => t,
        Leaf::Open => 99.0,
    };
    // Empty it swings to and fro and asks for something.
    let empty = now.hatch == Leaf::Shut && now.strains <= 0.0;
    let wide = if empty { 0.085 } else { 0.020 };
    let sway = wide * (now.time * 1.3).sin() + third::swings(since);
    let top = block(1);
    let hung = holder(now.lid()) - top;
    let turn = Quat::from_rotation_y(sway);
    Pose3::new(top + turn * hung, turn)
}

/// How the pot is put into it: with its foot to the wall.
pub fn pot(now: &Terminus) -> Pose3 {
    let at = hangs(now);
    Pose3::new(
        at.position,
        at.rotation * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
    )
}

const _: () = assert!(POST.y > HATCH);
