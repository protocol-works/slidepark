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

/// Dust lying along the top of a back, where the light catches it.
fn dust_mesh() -> MeshData {
    sheet(14, 2, |u, v| {
        let x = (u * 2.0 - 1.0) * 0.215;
        let t = ((1.0 - x.abs() / 0.235) / 0.4).clamp(0.0, 1.0).cbrt();
        let y = 0.58 * (0.6 + 0.4 * t.min(1.0)) + 0.003;
        (Vec3::new(x, y, 0.055 - v * 0.08), [u * 0.4, v * 0.1])
    })
}

/// How much of the room's light reaches a seat: most by the screen and under the roof hole,
/// least under the balcony.
fn reach(at: Vec3) -> f32 {
    let depth = ((at.z + 3.3) / 11.0).clamp(0.0, 1.0);
    let (dx, dz) = (at.x - super::SUN_TARGET.x, at.z - super::SUN_TARGET.z);
    let pool = (-(dx * dx + dz * dz) / 7.0).exp();
    (1.0 - 0.5 * depth + 0.45 * pool).min(1.25)
}

/// Whole blocks that came off the floor together, as `(row, side, angle)`: positive angles
/// lie back on the row behind, negative ones pitched forward.
const TOPPLED: [(u32, f32, f32); 5] = [
    (6, 1.0, 1.25),
    (9, -1.0, -1.2),
    (2, -1.0, 0.6),
    (10, 1.0, 1.3),
    (4, 1.0, -0.95),
];
/// Blocks unbolted and carried off: their seats are on the piles.
const CLEARED: [(u32, f32); 5] = [(1, 1.0), (11, -1.0), (7, 1.0), (11, 1.0), (8, -1.0)];

fn standard_mesh() -> MeshData {
    // The iron end between two seats, at the seat's left edge: a stepped panel on a foot,
    // a stay up the back and a rounded armrest.
    let x = -PITCH * 0.5;
    let mut kit = Kit::new();
    kit.cuboid(Vec3::new(x, 0.3, 0.08), Vec3::new(0.028, 0.6, 0.22));
    kit.cuboid(Vec3::new(x, 0.42, -0.02), Vec3::new(0.022, 0.36, 0.16));
    kit.cuboid(Vec3::new(x, 0.5, -0.1), Vec3::new(0.018, 0.2, 0.1));
    // Deepened cast-iron floor plinth (`-0.028..0.032`) with front/rear anchor pads so the
    // front toe never floats above the 7 deg raked stalls floor.
    kit.cuboid(Vec3::new(x, 0.002, 0.03), Vec3::new(0.075, 0.06, 0.46));
    for dz in [-0.17_f32, 0.21] {
        kit.cuboid(Vec3::new(x, -0.005, dz), Vec3::new(0.11, 0.046, 0.08));
    }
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
    let mut back_tints = Vec::new();
    let mut iron_tints = Vec::new();
    let mut dust = Vec::new();
    let mut occluders = Kit::new();

    let place =
        |base: Vec3, pivot: Vec3, rot: Quat| Mat4::from_rotation_translation(rot, base + pivot);
    for (r, (z, y, upstairs)) in rows().into_iter().enumerate() {
        let r = r as u32;
        for side in [-1.0_f32, 1.0] {
            let block = r * 2 + u32::from(side > 0.0);
            let x_of = |i: u32| side * (BLOCK_X + PITCH * (i as f32 + 0.5));
            let mut present = [false; PER_BLOCK as usize];
            if !upstairs && CLEARED.contains(&(r, side)) {
                // Only a few standards were left standing.
                for i in [0, 3, 4, 9] {
                    let edge = side * (BLOCK_X + PITCH * i as f32);
                    standards.push(Mat4::from_translation(Vec3::new(edge + PITCH * 0.5, y, z)));
                    iron_tints.push(reach(Vec3::new(edge, y, z)));
                }
                continue;
            }
            let angle = TOPPLED
                .iter()
                .find(|t| !upstairs && t.0 == r && t.1 == side)
                .map_or(0.0, |t| t.2);
            let foot = Vec3::new(side * 3.2, y, z + if angle > 0.0 { 0.26 } else { -0.2 });
            let fell = Mat4::from_translation(foot)
                * Mat4::from_quat(
                    Quat::from_rotation_y(angle * 0.07) * Quat::from_rotation_x(angle),
                )
                * Mat4::from_translation(-foot);
            let toppled = angle != 0.0;
            for i in 0..PER_BLOCK {
                let id = block * 16 + i;
                let base = Vec3::new(x_of(i), y, z + shash(id, 1) * 0.012);
                // Under the hole the ceiling came down on the seats.
                let hit =
                    !upstairs && (base.x - FALL.x).abs() < 1.5 && (base.z - FALL.y).abs() < 1.4;
                // Seats went missing a few at a time, and whole runs have been ripped out.
                let stripped = !upstairs && !toppled && hash(block * 16 + i / 3, 30) < 0.13;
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
                let felled = !upstairs && !toppled && hash(block * 16 + (i + 1) / 4, 31) < 0.1;
                let wreck = felled || hash(id, 3) < if hit { 0.5 } else { 0.07 };
                let lean = if felled {
                    RECLINE + 0.62 + hash(id, 4) * 0.12
                } else if wreck {
                    RECLINE + 0.3 + hash(id, 4) * 0.9
                } else {
                    RECLINE + shash(id, 4) * 0.13
                };
                let twist = if wreck {
                    shash(id, 5) * 0.12
                } else {
                    shash(id, 5) * 0.08
                };
                // Some backs were unbolted and carried off; some upholstery has split and
                // let its horsehair out.
                let light = reach(base);
                let back = fell
                    * place(
                        base,
                        BACK_PIVOT,
                        Quat::from_rotation_x(lean) * Quat::from_rotation_z(twist),
                    );
                let back_gone = !wreck && hash(id, 40) < 0.11;
                if !back_gone {
                    backs.push(back);
                    back_tints.push(light);
                    if hash(id, 47) < 0.85 {
                        dust.push((back, light));
                    }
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
                cushions.push(
                    fell * place(
                        base,
                        SEAT_PIVOT,
                        Quat::from_rotation_x(tip) * Quat::from_rotation_z(shash(id, 8) * 0.02),
                    ),
                );
                // Sun-bleached, dusty or still dark, seat by seat.
                let fade = (0.42 + 0.7 * hash(id, 9)) * light;
                let dust = hash(id, 10).powf(1.5);
                tints.push([fade, fade * (0.9 + 0.75 * dust), fade * (0.9 + 0.6 * dust)]);
                if !wreck && !toppled {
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
                    let at = fell * Mat4::from_translation(Vec3::new(edge + PITCH * 0.5, y, z));
                    standards.push(at);
                    iron_tints.push(reach(Vec3::new(edge, y, z)));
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
    back_tints.push(0.9);
    // The seats from the cleared blocks, stacked where the strippers left them.
    for (p, (centre, count)) in [
        (Vec3::new(6.3, floor_y(-0.6), -0.6), 13_u32),
        (Vec3::new(5.7, super::RISE, 9.7), 6),
    ]
    .into_iter()
    .enumerate()
    {
        for k in 0..count {
            let id = 900 + p as u32 * 40 + k;
            let at = centre
                + Vec3::new(
                    shash(id, 70) * 0.5,
                    0.1 + 0.11 * (k / 2) as f32 + hash(id, 72) * 0.05,
                    shash(id, 71) * 0.4,
                );
            let flat = Quat::from_rotation_y(shash(id, 73) * 0.9)
                * Quat::from_rotation_x(-1.45 + shash(id, 74) * 0.35)
                * Quat::from_rotation_z(shash(id, 75) * 0.2);
            let light = reach(at) * 0.9;
            let m = Mat4::from_rotation_translation(flat, at);
            backs.push(m);
            back_tints.push(light);
            if k % 2 == 0 {
                cushions.push(Mat4::from_rotation_translation(
                    Quat::from_rotation_y(hash(id, 76) * 6.0)
                        * Quat::from_rotation_x(shash(id, 77) * 0.5),
                    at + Vec3::new(shash(id, 78) * 0.5, 0.12, 0.45 + shash(id, 79) * 0.2),
                ));
                tints.push([light * 0.8, light * 0.72, light * 0.7]);
            }
            if k % 3 == 0 {
                standards.push(Mat4::from_rotation_translation(
                    Quat::from_rotation_y(shash(id, 80) * 2.0)
                        * Quat::from_rotation_z(1.45 + shash(id, 81) * 0.2),
                    at + Vec3::new(shash(id, 82) * 0.6, 0.25, -0.5),
                ));
                iron_tints.push(light);
            }
        }
        set.colliders.push(Collider::aabb(
            centre + Vec3::new(-0.7, -0.3, -0.75),
            centre + Vec3::new(0.7, 0.9, 0.85),
        ));
    }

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
    for (i, light) in back_tints.iter().enumerate() {
        let fade = (0.42 + 0.7 * hash(i as u32, 12)) * light;
        let dust = hash(i as u32, 13).powf(1.5);
        back_mesh_i.set_color_at(
            i,
            [fade, fade * (0.9 + 0.75 * dust), fade * (0.9 + 0.6 * dust)],
        );
    }
    set.scene.add_instanced_mesh(back_mesh_i);
    set.scene.add_instanced_mesh(cushion_i);
    let mut shells =
        InstancedMesh::from_matrices(Geometry::custom(shell_mesh()), shell, backs.iter().copied())
            .with_name("seat-shells");
    for (i, light) in back_tints.iter().enumerate() {
        shells.set_color_at(i, [*light; 3]);
    }
    set.scene.add_instanced_mesh(shells);
    let mut irons =
        InstancedMesh::from_matrices(Geometry::custom(standard_mesh()), iron, standards)
            .with_name("seat-standards");
    for (i, light) in iron_tints.iter().enumerate() {
        irons.set_color_at(i, [*light; 3]);
    }
    set.scene.add_instanced_mesh(irons);
    set.scene.add_instanced_mesh({
        let mut caps = InstancedMesh::from_matrices(
            Geometry::custom(dust_mesh()),
            super::plain(0x4e4840, 1.0).with_double_sided(true),
            dust.iter().map(|d| d.0),
        )
        .with_name("seat-dust");
        for (i, d) in dust.iter().enumerate() {
            caps.set_color_at(i, [d.1; 3]);
        }
        caps
    });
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

/// The nodes of the seats as they are, broken and all.
pub const WORN: [&str; 5] = [
    "seat-backs",
    "seat-cushions",
    "seat-shells",
    "seat-standards",
    "seat-armrests",
];

/// The middle of each stretch of floor that lost its seats, and half its size.
pub fn cleared() -> [(Vec3, Vec2); CLEARED.len()] {
    CLEARED.map(|(row, side)| {
        let z = -3.3 + row as f32 * 0.92;
        let half = PITCH * PER_BLOCK as f32 * 0.5;
        let x = side * (BLOCK_X + half);
        (Vec3::new(x, floor_y(z), z + 0.03), Vec2::new(half, 0.36))
    })
}

/// Where somebody sits in seat `index` of the block on `side` in `row`: the floor under them.
pub fn place(row: u32, side: f32, index: u32) -> Vec3 {
    let z = -3.3 + row as f32 * 0.92;
    let x = side * (BLOCK_X + PITCH * (index as f32 + 0.5));
    Vec3::new(x, floor_y(z), z - 0.1)
}

/// Every seat of the stalls that still has its place, as `(row, side, index)`.
pub fn all() -> impl Iterator<Item = (u32, f32, u32)> {
    (0..13).flat_map(|row| {
        [-1.0_f32, 1.0]
            .into_iter()
            .filter(move |side| !CLEARED.contains(&(row, *side)))
            .flat_map(move |side| (0..PER_BLOCK).map(move |index| (row, side, index)))
    })
}

/// Folds the cushions of [`whole`] down as far as `down` says for each seat, `0.0..=1.0`. The
/// balcony keeps its own up.
pub fn sit(scene: &mut Scene, cushions: NodeId, down: impl Fn((u32, f32, u32)) -> f32) {
    let mut seats = rows()
        .into_iter()
        .enumerate()
        .flat_map(|(r, (z, y, upstairs))| {
            let r = r as u32;
            [-1.0_f32, 1.0]
                .into_iter()
                .filter(move |side| upstairs || !CLEARED.contains(&(r, *side)))
                .flat_map(move |side| (0..PER_BLOCK).map(move |i| (r, side, i, z, y, upstairs)))
        });
    let Some(mesh) = scene.instanced_mesh_mut(cushions) else {
        return;
    };
    mesh.refit_matrices(|_, matrix| {
        let Some((r, side, i, z, y, upstairs)) = seats.next() else {
            return;
        };
        let id = r * 64 + i + if side > 0.0 { 32 } else { 0 };
        let down = if upstairs { 0.0 } else { down((r, side, i)) };
        let up = TIPPED + shash(id, 81) * 0.02;
        let base = Vec3::new(side * (BLOCK_X + PITCH * (i as f32 + 0.5)), y, z);
        *matrix = Mat4::from_rotation_translation(
            Quat::from_rotation_x(up + (0.04 - up) * down),
            base + SEAT_PIVOT,
        );
    });
}

/// The house on its first night: every row that still has its place, whole, with the cushions up but
/// for those in `taken`, as `(row, side, index)`. Returns the nodes.
pub fn whole(scene: &mut Scene, taken: &[(u32, f32, u32)]) -> Vec<NodeId> {
    let looks = ["seat-backs", "seat-shells", "seat-standards"].map(|name| {
        (scene.instanced_meshes().iter())
            .find(|entry| entry.mesh.name == name)
            .map(|entry| entry.mesh.material)
            .unwrap_or_default()
    });
    let [velvet, wood, iron] = looks;
    let velvet = StandardMaterial {
        albedo_map: None,
        ..velvet.with_color_hex(0x7c2320)
    };
    let (mut backs, mut cushions, mut ends) = (Vec::new(), Vec::new(), Vec::new());
    for (r, (z, y, upstairs)) in rows().into_iter().enumerate() {
        let r = r as u32;
        for side in [-1.0_f32, 1.0] {
            if !upstairs && CLEARED.contains(&(r, side)) {
                continue;
            }
            for i in 0..=PER_BLOCK {
                let x = side * (BLOCK_X + PITCH * i as f32);
                ends.push(Mat4::from_translation(Vec3::new(x + PITCH * 0.5, y, z)));
            }
            for i in 0..PER_BLOCK {
                let id = r * 64 + i + if side > 0.0 { 32 } else { 0 };
                let base = Vec3::new(side * (BLOCK_X + PITCH * (i as f32 + 0.5)), y, z);
                let lean = Quat::from_rotation_x(RECLINE + shash(id, 80) * 0.012);
                backs.push(Mat4::from_rotation_translation(lean, base + BACK_PIVOT));
                let sat = !upstairs && taken.contains(&(r, side, i));
                let tip = if sat {
                    0.04
                } else {
                    TIPPED + shash(id, 81) * 0.02
                };
                let tip = Quat::from_rotation_x(tip);
                cushions.push(Mat4::from_rotation_translation(tip, base + SEAT_PIVOT));
            }
        }
    }
    let mut add = |mesh: MeshData, look: StandardMaterial, at: &[Mat4], name: &str| {
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(Geometry::custom(mesh), look, at.iter().copied())
                .with_name(name)
                // Dark seats on a dark floor, and nearly always somebody in them.
                .with_cast_shadow(false),
        )
    };
    vec![
        add(back_mesh(), velvet, &backs, "new-backs"),
        add(shell_mesh(), wood, &backs, "new-shells"),
        add(cushion_mesh(), velvet, &cushions, "new-cushions"),
        add(standard_mesh(), iron, &ends, "new-standards"),
        add(armrest_mesh(), wood, &ends, "new-armrests"),
    ]
}
