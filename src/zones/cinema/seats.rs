//! The tip-up seats: four instanced parts (upholstered back, its wooden shell, the cushion and
//! the iron standard with its armrest), placed row by row with some broken, sagging or gone.

use relic::prelude::*;

use super::meshkit::{Kit, hash, shash, sheet};
use super::{FALL, Set, floor_y};
use crate::zone::Collider;

/// Distance between seat centres along a row.
const PITCH: f32 = 0.53;
/// Seats in each block of a row.
const PER_BLOCK: u32 = 9;
/// The inner edge of each block (the centre aisle is between them).
const BLOCK_X: f32 = 0.82;
/// Where the back hinges on the standards, relative to the seat's floor point.
const BACK_PIVOT: Vec3 = Vec3::new(0.0, 0.42, 0.19);
/// Where the cushion hinges.
const SEAT_PIVOT: Vec3 = Vec3::new(0.0, 0.43, 0.13);
/// Recline of an intact back, and the angle of a tipped-up cushion.
const RECLINE: f32 = 0.17;
const TIPPED: f32 = 1.36;

/// The rows of the stalls and the balcony as `(z, floor height)`.
fn rows() -> Vec<(f32, f32, bool)> {
    let mut rows: Vec<(f32, f32, bool)> = (0..13)
        .map(|r| {
            let z = -3.3 + r as f32 * 0.92;
            (z, floor_y(z), false)
        })
        .collect();
    rows.push((7.45, 4.5, true));
    rows.push((8.5, 4.9, true));
    rows
}

/// An upholstered cushion standing in the XY plane with its bottom edge on the origin: a
/// bulged face towards `-Z`, another towards `+Z` at `thick`, and a rim joining them. The top
/// corners are rounded over the upper `round` of the height.
fn pillow(half_width: f32, height: f32, round: f32, front: f32, back: f32, thick: f32) -> MeshData {
    let hw = move |v: f32| {
        let t = ((v - (1.0 - round)) / round).clamp(0.0, 1.0);
        half_width * (1.0 - 0.4 * t * t * t)
    };
    let dome = |a: f32, v: f32| (1.0 - a.powi(4)) * (1.0 - (v * 2.0 - 1.0).powi(4));
    let mut kit = Kit::new();
    kit.append(
        &sheet(10, 10, |u, v| {
            let a = u * 2.0 - 1.0;
            (
                Vec3::new(-a * hw(v), v * height, -front * dome(a, v)),
                [a * hw(v), (1.0 - v) * height],
            )
        }),
        Mat4::IDENTITY,
        false,
    );
    kit.append(
        &sheet(10, 10, |u, v| {
            let a = u * 2.0 - 1.0;
            (
                Vec3::new(a * hw(v), v * height, thick + back * dome(a, v)),
                [a * hw(v) + 0.31, (1.0 - v) * height],
            )
        }),
        Mat4::IDENTITY,
        false,
    );
    // The rim: up the right side, across the top, down the left side, back along the bottom.
    kit.append(
        &sheet(32, 1, |u, v| {
            let s = u * 4.0;
            let (x, y) = if s < 1.0 {
                (hw(s), s * height)
            } else if s < 2.0 {
                (hw(1.0) * (1.0 - 2.0 * (s - 1.0)), height)
            } else if s < 3.0 {
                let w = 3.0 - s;
                (-hw(w), w * height)
            } else {
                (-hw(0.0) * (1.0 - 2.0 * (s - 3.0)), 0.0)
            };
            (Vec3::new(x, y, v * thick), [s * 0.4, v * thick])
        }),
        Mat4::IDENTITY,
        false,
    );
    kit.into_meshes().remove(0)
}

fn back_mesh() -> MeshData {
    pillow(0.235, 0.58, 0.4, 0.05, 0.0, 0.032)
}

fn shell_mesh() -> MeshData {
    let mut kit = Kit::new();
    kit.append(
        &pillow(0.253, 0.615, 0.4, 0.0, 0.028, 0.03),
        Mat4::from_translation(Vec3::new(0.0, -0.018, 0.03)),
        false,
    );
    // The cross rail the back is bolted to.
    kit.cuboid(Vec3::new(0.0, 0.07, 0.085), Vec3::new(0.5, 0.05, 0.03));
    kit.into_meshes().remove(0)
}

fn cushion_mesh() -> MeshData {
    // Laid flat: hinge along the origin, rounded front towards -Z, the thicker side up.
    let mut kit = Kit::new();
    let lay = Mat4::from_translation(Vec3::new(0.0, -0.045, 0.0))
        * Mat4::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    kit.append(&pillow(0.225, 0.42, 0.3, 0.028, 0.055, 0.08), lay, false);
    kit.into_meshes().remove(0)
}

fn standard_mesh() -> MeshData {
    // The iron end between two seats, at the seat's left edge: a stepped panel on a foot,
    // a stay up the back and a rounded armrest.
    let x = -PITCH * 0.5;
    let mut kit = Kit::new();
    kit.cuboid(Vec3::new(x, 0.3, 0.08), Vec3::new(0.028, 0.6, 0.22));
    kit.cuboid(Vec3::new(x, 0.42, -0.02), Vec3::new(0.022, 0.36, 0.16));
    kit.cuboid(Vec3::new(x, 0.5, -0.1), Vec3::new(0.018, 0.2, 0.1));
    kit.cuboid(Vec3::new(x, 0.015, 0.03), Vec3::new(0.075, 0.03, 0.46));
    kit.cuboid_rot(
        Vec3::new(x, 0.7, 0.215),
        Vec3::new(0.026, 0.5, 0.06),
        Quat::from_rotation_x(RECLINE),
    );
    kit.into_meshes().remove(0)
}

fn armrest_mesh() -> MeshData {
    let x = -PITCH * 0.5;
    let mut kit = Kit::new();
    kit.rod(Vec3::new(x, 0.63, -0.2), Vec3::new(x, 0.63, 0.16), 0.03, 10);
    kit.cuboid(Vec3::new(x, 0.615, -0.02), Vec3::new(0.05, 0.03, 0.34));
    kit.into_meshes().remove(0)
}

pub(super) fn build(set: &mut Set) {
    let mut backs = Vec::new();
    let mut cushions = Vec::new();
    let mut standards = Vec::new();
    let mut arms = Vec::new();
    let mut rips = Vec::new();
    let mut stuffing = Vec::new();
    let mut tints = Vec::new();
    let mut occluders = Kit::new();

    let place =
        |base: Vec3, pivot: Vec3, rot: Quat| Mat4::from_rotation_translation(rot, base + pivot);
    for (r, (z, y, upstairs)) in rows().into_iter().enumerate() {
        let r = r as u32;
        for side in [-1.0_f32, 1.0] {
            let block = r * 2 + u32::from(side > 0.0);
            let x_of = |i: u32| side * (BLOCK_X + PITCH * (i as f32 + 0.5));
            let mut present = [false; PER_BLOCK as usize];
            for i in 0..PER_BLOCK {
                let id = block * 16 + i;
                let base = Vec3::new(x_of(i), y, z + shash(id, 1) * 0.012);
                // Under the hole the ceiling came down on the seats.
                let hit =
                    !upstairs && (base.x - FALL.x).abs() < 1.5 && (base.z - FALL.y).abs() < 1.4;
                // Seats went missing a few at a time, and whole runs have been ripped out.
                let stripped = !upstairs && hash(block * 16 + i / 3, 30) < 0.13;
                let gone = hash(id, 2)
                    < if hit {
                        0.45
                    } else if stripped {
                        0.8
                    } else {
                        0.05
                    };
                if gone {
                    continue;
                }
                present[i as usize] = true;
                // A run whose floor bolts let go lies back against the row behind.
                let felled = !upstairs && hash(block * 16 + (i + 1) / 4, 31) < 0.1;
                let wreck = felled || hash(id, 3) < if hit { 0.5 } else { 0.07 };
                let lean = if felled {
                    RECLINE + 0.62 + hash(id, 4) * 0.12
                } else if wreck {
                    RECLINE + 0.3 + hash(id, 4) * 0.9
                } else {
                    RECLINE + shash(id, 4) * 0.07
                };
                let twist = if wreck {
                    shash(id, 5) * 0.12
                } else {
                    shash(id, 5) * 0.045
                };
                // Some backs were unbolted and carried off; some upholstery has split and
                // let its horsehair out.
                let back = place(
                    base,
                    BACK_PIVOT,
                    Quat::from_rotation_x(lean) * Quat::from_rotation_z(twist),
                );
                let back_gone = !wreck && hash(id, 40) < 0.11;
                if !back_gone {
                    backs.push(back);
                    if hash(id, 42) < 0.1 {
                        let at = Vec3::new(shash(id, 43) * 0.1, 0.14 + hash(id, 44) * 0.2, -0.047);
                        let turn = Quat::from_rotation_z(shash(id, 45) * 0.6);
                        rips.push(back * Mat4::from_rotation_translation(turn, at));
                        stuffing.push(
                            back * Mat4::from_rotation_translation(
                                turn,
                                at + Vec3::new(0.01, 0.03, -0.004),
                            ),
                        );
                    }
                }
                let tip = match hash(id, 6) {
                    h if h < 0.2 => 0.02 + hash(id, 7) * 0.25,
                    h if h < 0.26 => -0.5 - hash(id, 7) * 0.5,
                    h if h < 0.4 => TIPPED - 0.1 - hash(id, 7) * 0.5,
                    _ => TIPPED + shash(id, 7) * 0.05,
                };
                if hash(id, 41) < 0.09 {
                    continue;
                }
                cushions.push(place(
                    base,
                    SEAT_PIVOT,
                    Quat::from_rotation_x(tip) * Quat::from_rotation_z(shash(id, 8) * 0.02),
                ));
                // Sun-bleached, dusty or still dark, seat by seat.
                let fade = 0.5 + 0.62 * hash(id, 9);
                let dust = hash(id, 10).powi(2) * 0.8;
                tints.push([fade, fade * (0.9 + 0.75 * dust), fade * (0.9 + 0.6 * dust)]);
                if !wreck {
                    occluders.cuboid_rot(
                        base + BACK_PIVOT
                            + Quat::from_rotation_x(lean) * Vec3::new(0.0, 0.29, 0.045),
                        Vec3::new(0.46, 0.56, 0.02),
                        Quat::from_rotation_x(lean),
                    );
                    occluders.cuboid(base + Vec3::new(0.0, 0.3, 0.05), Vec3::new(0.44, 0.2, 0.05));
                }
            }
            // A standard on each side of every seat that is still there.
            for i in 0..=PER_BLOCK {
                let left = i > 0 && present[(i - 1) as usize];
                let right = i < PER_BLOCK && present[i as usize];
                if left || right || hash(block * 16 + i, 11) < 0.6 {
                    let edge = side * (BLOCK_X + PITCH * i as f32);
                    let at = Mat4::from_translation(Vec3::new(edge + PITCH * 0.5, y, z));
                    standards.push(at);
                    if hash(block * 16 + i, 46) < 0.76 {
                        arms.push(at);
                    }
                }
            }
            if !upstairs {
                let x0 = side * BLOCK_X;
                let x1 = side * (BLOCK_X + PITCH * PER_BLOCK as f32);
                set.colliders.push(Collider::aabb(
                    Vec3::new(x0.min(x1), y - 0.3, z - 0.24),
                    Vec3::new(x0.max(x1), y + 1.0, z + 0.3),
                ));
            }
        }
    }

    // Cushions and a back torn off and left in the aisles.
    for (k, (x, z)) in [(-0.35_f32, 0.9_f32), (0.5, 4.3), (6.1, -1.2), (1.3, -4.6)]
        .into_iter()
        .enumerate()
    {
        let k = k as u32;
        cushions.push(Mat4::from_rotation_translation(
            Quat::from_rotation_y(hash(k, 60) * 6.0) * Quat::from_rotation_x(shash(k, 61) * 0.2),
            Vec3::new(x, floor_y(z) + 0.07, z),
        ));
        tints.push([0.7, 0.65, 0.65]);
    }
    backs.push(Mat4::from_rotation_translation(
        Quat::from_rotation_y(0.7) * Quat::from_rotation_x(-1.52),
        Vec3::new(-0.3, floor_y(-0.4) + 0.06, -0.4),
    ));

    let velvet = set.mats.velvet;
    let shell = set.mats.wood.with_color_hex(0xa8947e);
    let iron = set.mats.leather.with_color_hex(0x5a5048);
    let mut back_mesh_i =
        InstancedMesh::from_matrices(Geometry::custom(back_mesh()), velvet, backs.iter().copied())
            .with_name("seat-backs");
    let mut cushion_i = InstancedMesh::from_matrices(
        Geometry::custom(cushion_mesh()),
        velvet,
        cushions.iter().copied(),
    )
    .with_name("seat-cushions");
    for (i, tint) in tints.iter().enumerate() {
        cushion_i.set_color_at(i, *tint);
    }
    for i in 0..backs.len() {
        let fade = 0.52 + 0.6 * hash(i as u32, 12);
        let dust = hash(i as u32, 13).powi(2) * 0.8;
        back_mesh_i.set_color_at(
            i,
            [fade, fade * (0.9 + 0.75 * dust), fade * (0.9 + 0.6 * dust)],
        );
    }
    set.scene.add_instanced_mesh(back_mesh_i);
    set.scene.add_instanced_mesh(cushion_i);
    set.scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(shell_mesh()), shell, backs.iter().copied())
            .with_name("seat-shells"),
    );
    set.scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(standard_mesh()), iron, standards)
            .with_name("seat-standards"),
    );
    set.scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(armrest_mesh()), shell, arms)
            .with_name("seat-armrests"),
    );
    set.scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(pillow(0.1, 0.24, 0.5, 0.012, 0.0, 0.004)),
            super::plain(0x1c0c0a, 1.0),
            rips,
        )
        .with_name("seat-rips"),
    );
    set.scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(pillow(0.04, 0.11, 0.7, 0.04, 0.0, 0.006)),
            super::plain(0x7c6c50, 1.0),
            stuffing,
        )
        .with_name("seat-stuffing"),
    );
    // Instanced meshes take no part in the bake, so plain slabs hidden inside the seat backs
    // stand in for them: they shadow the floor and stop light passing through the rows.
    for node in occluders.add(
        &mut set.scene,
        super::plain(0x1a0c0c, 1.0),
        "seat-occluders",
    ) {
        set.probe_lit.push(node);
    }
}
