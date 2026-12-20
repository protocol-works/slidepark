//! Ten empty paint tins that somebody has stacked on a board over two piles of blocks, for the
//! pleasure of it. In 1988 they are the cans of a stall, and it is what the stall is for.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, retouch, sheet};
use super::{Mats, Set};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::zone::Collider;

/// The middle of the board they stand on, its top, and how long it is.
pub const STALL: Vec3 = Vec3::new(2.35, 0.478, 7.10);
const LONG: f32 = 1.46;
const WIDE: f32 = 0.225;
/// Radius and half the height of a tin over its rims.
const RIM: f32 = 0.0885;
const HALF: f32 = 0.097;
/// How many stand in the lowest row.
const ROWS: usize = 4;
/// What they are called today.
pub const TIN: &str = "paint tin";

/// A corner of `tins.webp` in its own pixels.
fn cell(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    [x / 1024.0, y / 1024.0, (x + w) / 1024.0, (y + h) / 1024.0]
}

/// Where each stands: a pyramid, every one turned its own way.
fn homes() -> Vec<Pose3> {
    let mut homes = Vec::new();
    for row in 0..ROWS {
        let count = ROWS - row;
        for k in 0..count {
            let n = homes.len() as f32;
            let aside = (k as f32 - (count - 1) as f32 * 0.5) * (2.0 * RIM + 0.004);
            let at = STALL
                + Vec3::new(
                    0.004 * (n * 2.4).sin(),
                    HALF + 0.0005 + row as f32 * (2.0 * HALF + 0.0005),
                    aside,
                );
            homes.push(Pose3::new(at, Quat::IDENTITY));
        }
    }
    homes
}

/// A tin about its middle: the paper round it from `label`, the lid from `lid`. `turned` is which
/// side of it faces the hall.
pub fn tin(label: [f32; 4], lid: [f32; 4], turned: f32, handle: bool) -> MeshData {
    let mut all = Parts::new();
    let wall = RIM - 0.0045;
    let side = sheet(22, 1, |u, v| {
        let a = u * TAU + turned;
        (
            Vec3::new(a.cos() * wall, HALF * (0.86 - 1.72 * v), -a.sin() * wall),
            [
                label[0] + (label[2] - label[0]) * u,
                label[1] + (label[3] - label[1]) * v,
            ],
        )
    });
    let mut side = side;
    for v in &mut side.vertices {
        v.normal = Vec3::from(v.pos)
            .with_y(0.0)
            .normalize_or(Vec3::X)
            .to_array();
    }
    kit::fix_winding(&mut side);
    all.add(&side, Mat4::IDENTITY);
    // Bare tin: the rims, the bottom, and the groove that the lid sits in.
    let bare = |mut mesh: MeshData| {
        let grey = [0.875, 0.875];
        mesh.vertices.iter_mut().for_each(|v| v.uv = grey);
        mesh
    };
    let rim = |up: f32| {
        [
            (wall - 0.001, up * HALF * 0.85),
            (RIM - 0.001, up * HALF * 0.89),
            (RIM, up * HALF * 0.94),
            (RIM - 0.003, up * HALF),
            (RIM - 0.008, up * (HALF - 0.005)),
        ]
    };
    all.add(&bare(kit::lathe(&rim(1.0), 22)), Mat4::IDENTITY);
    all.add(&bare(kit::lathe(&rim(-1.0), 22)), Mat4::IDENTITY);
    for (up, part) in [(1.0_f32, lid), (-1.0, cell(512.0, 768.0, 256.0, 256.0))] {
        let face = sheet(22, 1, |u, v| {
            let (a, r) = (u * TAU, v * (RIM - 0.007));
            let d = Vec2::new(a.cos(), a.sin()) * v * 0.47;
            (
                Vec3::new(a.cos() * r, up * (HALF - 0.0045), a.sin() * r),
                [
                    part[0] + (part[2] - part[0]) * (0.5 + d.x),
                    part[1] + (part[3] - part[1]) * (0.5 + d.y),
                ],
            )
        });
        all.add(&super::shell::towards(face, Vec3::Y * up), Mat4::IDENTITY);
    }
    if handle {
        // Its wire hangs down on one side.
        let mut wire = Parts::new();
        let arc: Vec<Vec3> = (0..=8)
            .map(|k| {
                let a = k as f32 / 8.0 * PI + turned;
                let drop = 0.058 * (k as f32 / 8.0 * PI).sin();
                let r = RIM - 0.0015;
                Vec3::new(a.cos() * r, HALF * 0.62 - drop, -a.sin() * r)
            })
            .collect();
        wire.add(&kit::wire(&arc, 0.0017, 4), Mat4::IDENTITY);
        all.add(&bare(wire.mesh()), Mat4::IDENTITY);
    }
    all.mesh()
}

/// The label of paint `k`, and the lid that goes with it.
fn paint(k: usize) -> ([f32; 4], [f32; 4]) {
    // Five paints for ten tins, no two of a kind beside or on top of each other.
    const ORDER: [usize; 10] = [0, 2, 1, 3, 4, 0, 2, 3, 1, 0];
    let k = ORDER[k % ORDER.len()];
    let lid = [0.0, 256.0, 512.0][[0, 1, 2, 2, 2][k]];
    (
        cell(0.0, 122.0 * k as f32 + 1.0, 1024.0, 126.0),
        cell(lid, 768.0, 256.0, 256.0),
    )
}

/// The can in their place in 1988.
pub fn can(k: usize) -> MeshData {
    tin(
        cell(0.0, 641.0, 1024.0, 126.0),
        cell(512.0, 768.0, 256.0, 256.0),
        0.5 * k as f32,
        false,
    )
}

/// The tins, to be thrown at. They are empty and the air is thick: they go over slowly.
pub fn items(scene: &mut Scene, look: StandardMaterial) -> Vec<Item> {
    homes()
        .into_iter()
        .enumerate()
        .map(|(k, home)| {
            let (label, lid) = paint(k);
            // The name on most of them looks at whoever comes in.
            let turned = PI * 0.80 + 0.55 * (k as f32 * 2.1).sin();
            let mesh = Mesh::new(Geometry::custom(tin(label, lid, turned, true)), look)
                .with_name("paint-tin")
                .with_position(home.position)
                .with_rotation(home.rotation);
            Item {
                name: TIN,
                parts: vec![scene.add(mesh)],
                half: Vec3::new(RIM, HALF, RIM),
                home,
                mass: 0.3,
                hold: Quat::from_rotation_y(0.3),
                nature: Nature::PLAIN
                    .with_gravity(0.42)
                    .with_bounce(0.46)
                    .with_density(0.2)
                    .kicked(),
            }
        })
        .collect()
}

/// The piles of blocks under the board.
fn piles() -> [Vec3; 2] {
    [-1.0_f32, 1.0].map(|side| (STALL + Vec3::Z * (side * (LONG * 0.5 - 0.24))).with_y(0.0))
}

/// What the blocks are made of, as the bake has it.
fn cast(mats: &Mats) -> StandardMaterial {
    mats.formed.with_color_hex(0xcfcdc6)
}

/// Smooths the blocks and the boards. The sun only just misses the sides one sees, and on a steep
/// relief every pit that leans towards it would light up white. Runs after the bake.
pub fn smooth(scene: &mut Scene, mats: &Mats) {
    for (look, relief, grain) in [(cast(mats), 0.06, 0.06), (mats.plank, 0.45, 0.10)] {
        retouch(scene, &look, |look| {
            look.normal_scale = relief;
            if let Some(detail) = &mut look.detail_map {
                detail.normal_strength = grain;
            }
        });
    }
}

/// Builds what they stand on.
pub fn build(set: &mut Set<'_, '_>) {
    let mut blocks = Batch::new();
    let high = STALL.y - 0.038;
    for (n, foot) in piles().into_iter().enumerate() {
        for k in 0..2 {
            let yaw = 0.05 * ((n * 2 + k) as f32 * 1.9).sin();
            blocks.block(
                Vec3::new(0.215, high * 0.5 - 0.001, 0.44),
                0.006,
                foot + Vec3::Y * (high * (0.25 + 0.5 * k as f32)),
                Quat::from_rotation_y(yaw),
            );
        }
        set.colliders.push(Collider::cuboid(
            foot + Vec3::Y * (high * 0.5),
            Vec3::new(0.215, high, 0.44),
        ));
    }
    set.detail(blocks, cast(&set.mats), "stall-blocks");
    let mut board = Batch::new();
    board.block(
        Vec3::new(LONG, 0.038, WIDE),
        0.004,
        STALL - Vec3::Y * 0.019,
        Quat::from_rotation_y(PI * 0.5),
    );
    set.detail(board, set.mats.plank, "stall-board");
    set.colliders.push(Collider::cuboid(
        STALL - Vec3::Y * 0.019,
        Vec3::new(WIDE, 0.038, LONG),
    ));
}

/// The stall of 1988: a counter with a valance. Returns its body, its white and its top.
pub fn counter() -> [Batch; 3] {
    let (mut body, mut white, mut top) = (Batch::new(), Batch::new(), Batch::new());
    let foot = STALL.with_y(0.0);
    let high = STALL.y - 0.030;
    body.block(
        Vec3::new(WIDE - 0.03, high, LONG - 0.02),
        0.012,
        foot + Vec3::Y * (high * 0.5),
        Quat::IDENTITY,
    );
    top.block(
        Vec3::new(WIDE + 0.03, 0.030, LONG + 0.04),
        0.010,
        foot + Vec3::Y * (high + 0.015),
        Quat::IDENTITY,
    );
    let count = 12;
    for k in 0..count {
        let z = (k as f32 + 0.5) / count as f32 - 0.5;
        for side in [-1.0_f32, 1.0] {
            // Scallops under the edge of the top, every other one white.
            let at = foot + Vec3::new(side * (WIDE * 0.5 - 0.012), high - 0.045, z * LONG);
            let size = Vec3::new(0.012, 0.11, LONG / count as f32 - 0.004);
            if k % 2 == 0 {
                white.block(size, 0.005, at, Quat::IDENTITY);
            }
            white.block(
                Vec3::new(0.008, 0.035, LONG / count as f32 + 0.001),
                0.003,
                at.with_y(0.035),
                Quat::IDENTITY,
            );
        }
    }
    [body, white, top]
}

#[cfg(test)]
mod check {
    use super::*;

    /// A pyramid: every tin stands on the board or on two others, and none is in another.
    #[test]
    fn the_tins_stand_on_each_other() {
        let homes = homes();
        assert_eq!(homes.len(), 10);
        for (k, a) in homes.iter().enumerate() {
            let a = a.position;
            let under = homes.iter().filter(|b| {
                let gap = a - b.position;
                (gap.y - 2.0 * HALF).abs() < 0.002 && gap.z.abs() < 1.2 * RIM
            });
            let stands = (a.y - HALF - STALL.y).abs() < 0.002;
            assert!(stands || under.count() == 2, "tin {k} hangs in the air");
            for b in &homes[k + 1..] {
                let gap = (a - b.position).abs();
                assert!(
                    gap.y > 2.0 * HALF || gap.z > 2.0 * RIM,
                    "tin {k} is in another"
                );
            }
            assert!(a.z.abs() - STALL.z.abs() < LONG * 0.5 - RIM);
        }
    }
}
