//! The trees and the lawn as they are seen from a slow tram: closer, and for longer, than from a slide.
//!
//! On the first laps a crown is a few dozen pictures of a whole bough, metres wide each. Here every
//! one of those that comes near the line falls into many smaller ones, turned every way, so that a leaf
//! is as large as a leaf and no picture is ever seen from its edge as one long splinter. And the
//! ground, seen from above without the tall grass over it, has tufts of its own.

use relic::core::Vertex;
use relic::prelude::*;

use super::line;
use crate::assets::register;
use crate::links::meshkit::{hash1, noise, smooth};

/// How near the line a crown has to come to be broken up, metres, and up to where along the line.
const CLOSE: f32 = 40.0;
const UNTIL: f32 = 260.0;
/// How many boughs one picture falls into, and their share of its size; and the twigs that stick out.
const BOUGHS: u32 = 8;
const BOUGH: f32 = 0.37;
const TWIGS: u32 = 2;
const TWIG: f32 = 0.21;
/// The atlas of leaves: columns and rows, and the column of whole boughs. Those before it are twigs.
const CELLS: (f32, f32) = (5.0, 4.0);
const WHOLE: f32 = 3.0;
/// Most corners of one mesh.
const MOST: usize = 60_000;

/// Whether these eight corners, a picture seen from both sides, show a whole bough.
fn whole_bough(card: &[Vertex]) -> bool {
    let middle = card.iter().map(|v| v.uv[0]).sum::<f32>() / card.len() as f32;
    (WHOLE..WHOLE + 1.0).contains(&(middle * CELLS.0))
}

/// Breaks up the whole boughs of `crown`, a mesh of pictures that `veg::card` made, and keeps the rest.
fn broken_up(crown: &MeshData) -> Vec<MeshData> {
    let empty = || MeshData::new(Vec::new(), Vec::new());
    let mut out = vec![empty()];
    for (nth, faces) in crown.indices.as_chunks::<12>().0.iter().enumerate() {
        // Equal corners of two pictures may be one, but the triangles of each are as they were made.
        let card: [Vertex; 8] = std::array::from_fn(|k| {
            crown.vertices[usize::from(faces[[0, 1, 2, 5, 6, 8, 7, 10][k]])]
        });
        let card = &card[..];
        if out.last().is_some_and(|mesh| mesh.vertices.len() > MOST) {
            out.push(empty());
        }
        let Some(mesh) = out.last_mut() else {
            continue;
        };
        if whole_bough(card) {
            break_up(mesh, card, nth as u32);
        } else {
            let normals = std::array::from_fn(|k| Vec3::from(card[k].normal));
            let corners = std::array::from_fn(|k| Vec3::from(card[k].pos));
            let uvs = std::array::from_fn(|k| card[k].uv);
            push(mesh, corners, normals, uvs);
        }
    }
    out
}

/// Adds a picture: its eight corners, first seen from the front and then the same from behind.
fn push(mesh: &mut MeshData, corners: [Vec3; 8], normals: [Vec3; 8], uvs: [[f32; 2]; 8]) {
    let first = mesh.vertices.len() as u16;
    for ((p, n), uv) in corners.into_iter().zip(normals).zip(uvs) {
        mesh.vertices
            .push(Vertex::new(p.to_array(), n.to_array(), uv));
    }
    mesh.indices
        .extend([0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6].map(|i| first + i));
}

fn break_up(mesh: &mut MeshData, card: &[Vertex], nth: u32) {
    let at = |k: usize| Vec3::from(card[k].pos);
    let normal = |k: usize| Vec3::from(card[k].normal);
    let (half, up) = ((at(1) - at(0)) * 0.5, at(3) - at(0));
    let middle = (at(0) + at(2)) * 0.5;
    let size = up.length();
    let face = half.cross(up).normalize_or(Vec3::Z);
    let (aside, high) = (half.normalize_or(Vec3::X), up.normalize_or(Vec3::Y));
    // Where the two sides of the picture are lit alike, those of its parts are as well.
    let leans = if normal(0).distance(normal(4)) > 0.01 {
        1.2
    } else {
        0.0
    };
    let row = (card.iter().map(|v| v.uv[1]).sum::<f32>() / 8.0 * CELLS.1).floor();
    for k in 0..BOUGHS + TWIGS {
        let roll = |salt: u32| hash1(nth * 31 + k, 7100 + salt);
        let twig = k >= BOUGHS;
        // All over the round of the old picture, and some way before and behind it.
        let turn = k as f32 * 2.4 + roll(0) * 0.9;
        let far = if twig {
            0.36 + 0.10 * roll(1)
        } else {
            0.40 * ((k as f32 + 0.4) / BOUGHS as f32).sqrt()
        };
        let (s, c) = turn.sin_cos();
        let out = aside * c + high * s;
        let place = middle + out * (far * size) + face * ((roll(2) - 0.5) * 0.40 * size);
        let share = if twig { TWIG } else { BOUGH };
        let long = size * share * (0.80 + 0.45 * roll(3));
        let loose = Vec3::new(roll(4) - 0.5, roll(5) - 0.5, roll(6) - 0.5);
        let grows = if twig {
            (out + Vec3::Y * 0.3 + loose * 0.8).normalize_or(Vec3::Y)
        } else {
            (Vec3::Y + out * 0.5 + loose * 1.5).normalize_or(Vec3::Y)
        };
        let side = grows.cross(face + loose).normalize_or(aside);
        let side = Quat::from_axis_angle(grows, roll(7) * std::f32::consts::TAU) * side;
        let (across, along) = (side * long * 0.5, grows * long);
        let foot = place - along * if twig { 0.1 } else { 0.5 };
        // The crown it stands in is shaded as one.
        let (u, v) = (0.5 + far * c, 0.5 + far * s);
        let crown = |k: usize| (normal(k) + normal(k + 4)).normalize_or(Vec3::Y);
        let given = (crown(0).lerp(crown(1), u))
            .lerp(crown(3).lerp(crown(2), u), v)
            .normalize_or(Vec3::Y);
        let own = across.cross(along).normalize_or(Vec3::Z) * leans;
        let (front, back) = (
            (given + own).normalize_or(given),
            (given - own).normalize_or(given),
        );
        let column = if twig {
            (roll(8) * 2.999).floor()
        } else {
            WHOLE
        };
        let (u0, v0) = ((column + 0.02) / CELLS.0, (row + 0.02) / CELLS.1);
        let (u1, v1) = ((column + 0.98) / CELLS.0, (row + 0.98) / CELLS.1);
        // One picture is not to be known again: every other one is the other way round.
        let (u0, u1) = if roll(9) < 0.5 { (u0, u1) } else { (u1, u0) };
        let corner = |k: usize| match k % 4 {
            0 => (foot - across, [u0, v1]),
            1 => (foot + across, [u1, v1]),
            2 => (foot + across + along, [u1, v0]),
            _ => (foot - across + along, [u0, v0]),
        };
        push(
            mesh,
            std::array::from_fn(|k| corner(k).0),
            std::array::from_fn(|k| if k < 4 { front } else { back }),
            std::array::from_fn(|k| corner(k).1),
        );
    }
}

/// Tufts, blades and bare places on a few metres of lawn, grey round the middle: it is laid over what
/// colour the ground has. It repeats without a seam.
fn tufts() -> Texture2D {
    const SIDE: usize = 512;
    // Noise on a lattice of `n` cells that meets itself at the far edge.
    let around = |x: f32, y: f32, n: f32, salt: u32| {
        let (u, v) = (x * n, y * n);
        let (a, b) = (smooth(0.75, 1.0, x), smooth(0.75, 1.0, y));
        let at = |du: f32, dv: f32| noise(u - du * n, v - dv * n, salt);
        let near = at(0.0, 0.0) * (1.0 - a) + at(1.0, 0.0) * a;
        let far = at(0.0, 1.0) * (1.0 - a) + at(1.0, 1.0) * a;
        near * (1.0 - b) + far * b
    };
    let high: Vec<f32> = (0..SIDE * SIDE)
        .map(|k| {
            let x = ((k % SIDE) as f32 + 0.5) / SIDE as f32;
            let y = ((k / SIDE) as f32 + 0.5) / SIDE as f32;
            let tuft = around(x, y, 26.0, 21);
            let clump = around(x, y, 9.0, 22);
            let blade = around(x, y, 118.0, 23);
            let patch = around(x, y, 4.0, 24);
            let ridge = 1.0 - (tuft * 2.0 - 1.0).abs();
            ridge * 0.42 + clump * 0.26 + blade * 0.20 + patch * 0.12
        })
        .collect();
    let mean = high.iter().sum::<f32>() / high.len() as f32;
    let mut texels = Vec::with_capacity(SIDE * SIDE * 4);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let at = |dx: usize, dy: usize| high[(y + dy) % SIDE * SIDE + (x + dx) % SIDE];
            let here = at(0, 0);
            let slope = |other: f32| ((here - other) * 420.0 + 128.0).clamp(20.0, 236.0) as u8;
            let grey = 128.0 + (here - mean) * 330.0;
            texels.extend([
                grey.clamp(24.0, 235.0) as u8,
                slope(at(1, 0)),
                slope(at(0, 1)),
                255,
            ]);
        }
    }
    Texture2D::from_linear_rgba8(SIDE as u32, SIDE as u32, texels).with_wrap(TextureWrap::Repeat)
}

/// How often the tufts repeat over the map of the ground's colours, which is hundreds of metres wide:
/// every nine metres or so.
const REPEATS: (f32, f32) = (34.0, 40.0);

/// Changes them, once the hill is planted.
pub(super) fn closer(scene: &mut Scene) {
    let boughs: Vec<(NodeId, Vec<MeshData>, StandardMaterial, bool)> = (scene.meshes().iter())
        .filter(|mesh| {
            (scene.graph().node(mesh.node)).is_some_and(|node| node.name == "near-boughs")
        })
        .map(|mesh| {
            let parts = broken_up(&mesh.geometry.to_mesh_data());
            (mesh.node, parts, mesh.material, mesh.cast_shadow)
        })
        .collect();
    for (node, parts, look, shade) in boughs {
        scene.remove_node(node);
        for part in parts {
            scene.add(
                Mesh::new(Geometry::custom(part), look)
                    .with_name("late-boughs")
                    .with_cast_shadow(shade),
            );
        }
    }

    let rail = line::seat();
    let way: Vec<Vec3> = (0..(UNTIL / 5.0) as u32)
        .map(|k| rail.position(k as f32 * 5.0))
        .collect();
    let close = |at: Vec3| {
        (way.iter()).any(|p| (*p - at).with_y(0.0).length() < CLOSE && (p.y - at.y) < CLOSE)
    };
    let rows: Vec<NodeId> = (scene.instanced_meshes().iter())
        .filter(|row| row.mesh.name == "mid-trees")
        .map(|row| row.node)
        .collect();
    for node in rows {
        let Some(row) = scene.instanced_mesh_mut(node) else {
            continue;
        };
        let all: Vec<(Mat4, [f32; 3])> = (row.matrices().iter().enumerate())
            .map(|(k, matrix)| (*matrix, row.color_at(k).unwrap_or([1.0; 3])))
            .collect();
        let (near, far): (Vec<_>, Vec<_>) =
            (all.into_iter()).partition(|(matrix, _)| close(matrix.w_axis.truncate()));
        if near.is_empty() {
            continue;
        }
        let (look, crown) = (row.material, row.geometry().to_mesh_data());
        row.set_instance_count(far.len());
        for (k, (matrix, tint)) in far.iter().enumerate() {
            row.set_matrix_at(k, *matrix);
            row.set_color_at(k, *tint);
        }
        for part in broken_up(&crown) {
            let mut row = InstancedMesh::from_matrices(
                Geometry::custom(part),
                look,
                near.iter().map(|(matrix, _)| *matrix),
            )
            .with_name("late-trees")
            .with_pickable(false)
            .with_cast_shadow(false);
            for (k, (_, tint)) in near.iter().enumerate() {
                row.set_color_at(k, *tint);
            }
            scene.add_instanced_mesh(row);
        }
        if far.is_empty() {
            scene.remove_node(node);
        }
    }

    let tufts = register(scene, &tufts());
    let ground: Vec<NodeId> = (scene.meshes().iter())
        .filter(|mesh| {
            (scene.graph().node(mesh.node)).is_some_and(|node| node.name == "ground-cover")
        })
        .map(|mesh| mesh.node)
        .collect();
    for node in ground {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.material.detail_map =
                Some(DetailMap::new(tufts).with_uv_scale(REPEATS.0, REPEATS.1));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A picture of a bough falls into smaller ones about where it was; a twig stays as it is.
    #[test]
    fn a_bough_falls_into_smaller_ones_in_its_place() {
        let picture = |column: f32| {
            let mut mesh = MeshData::new(Vec::new(), Vec::new());
            let corners = [
                Vec3::new(-2.0, 0.0, 0.0),
                Vec3::new(2.0, 0.0, 0.0),
                Vec3::new(2.0, 4.0, 0.0),
                Vec3::new(-2.0, 4.0, 0.0),
            ];
            let u = (column + 0.5) / CELLS.0;
            push(
                &mut mesh,
                std::array::from_fn(|k| corners[k % 4]),
                std::array::from_fn(|k| if k < 4 { Vec3::Z } else { Vec3::NEG_Z }),
                [[u, 0.1]; 8],
            );
            mesh
        };
        let twig = broken_up(&picture(1.0));
        assert_eq!(twig[0].vertices.len(), 8);
        let bough = &broken_up(&picture(3.0))[0];
        assert_eq!(bough.vertices.len() as u32, 8 * (BOUGHS + TWIGS));
        assert_eq!(bough.indices.len() as u32, 12 * (BOUGHS + TWIGS));
        for v in &bough.vertices {
            let from = Vec3::from(v.pos) - Vec3::Y * 2.0;
            assert!(from.length() < 3.8, "{from}");
            assert!(Vec3::from(v.normal).is_normalized());
        }
    }
}
