//! The guests as they are drawn: the shared figures, made again with four meshes each and one
//! material for all of them.

use std::collections::BTreeMap;

use relic::core::Vertex;
use relic::prelude::*;

use super::cast::{DRESS, Guest, MANY};
use crate::interact::things::Stuff;
use crate::zones::guests::Figure;

/// Pixels of a patch of the palette, and patches in a row: the meshes a figure is made of.
const PATCH: u32 = 8;
const ROW: u32 = 8;
/// Which of a figure's meshes move together: coat, gloves and shoes; hat and band; sleeve; sleeve
/// and glove.
const GROUPS: [std::ops::Range<usize>; 4] = [0..3, 3..5, 5..6, 6..8];

/// Everybody's meshes.
#[derive(Clone, Debug)]
pub struct Figures(Vec<[NodeId; 4]>);

/// Builds them posed as `guests` are.
pub fn build(scene: &mut Scene, stuff: &Stuff, guests: &[Guest; MANY]) -> Figures {
    let mut pixels = vec![255_u8; (PATCH * ROW * PATCH * MANY as u32 * 4) as usize];
    let mut made: Vec<[MeshData; 4]> = Vec::with_capacity(MANY);
    for (index, guest) in guests.iter().enumerate() {
        // The shared module builds into a scene; this one is only for taking them apart again.
        let mut bench = Scene::new();
        let figure = Figure::new(&mut bench, stuff, DRESS[index], &guest.manner);
        let nodes: Vec<NodeId> = figure.nodes().collect();
        let far = if guest.head().y > 4.5 { 1.6 } else { 1.0 };
        made.push(GROUPS.map(|group| {
            let mut whole = MeshData::new(Vec::new(), Vec::new());
            for part in group {
                let entry = (nodes.get(part))
                    .and_then(|node| bench.meshes().iter().find(|mesh| mesh.node == *node));
                let Some(entry) = entry else {
                    continue;
                };
                let (x, y) = (part as u32 * PATCH, index as u32 * PATCH);
                // White cotton would burn under the lamps of a stage.
                let white = if matches!(part, 1 | 7) { 0.55 } else { 1.0 };
                paint(&mut pixels, (x, y), entry.material.color.map(|c| c * white));
                let uv = [
                    (part as f32 + 0.5) / ROW as f32,
                    (index as f32 + 0.5) / MANY as f32,
                ];
                // Cloth hangs in wide folds; hands and hats need theirs. Those upstairs are never
                // nearer than across the well.
                let cell = match part {
                    0 => 0.026,
                    5 | 6 => 0.022,
                    _ => 0.011,
                };
                // One stands before those down here: their cloth keeps every corner.
                let mut mesh = entry.geometry.to_mesh_data();
                if far > 1.0 || !matches!(part, 0 | 5 | 6) {
                    mesh = coarser(&mesh, far * cell);
                }
                let base = whole.vertices.len() as u16;
                (whole.vertices).extend(
                    mesh.vertices
                        .iter()
                        .map(|v| Vertex::new(v.pos, v.normal, uv)),
                );
                whole.indices.extend(mesh.indices.iter().map(|i| base + i));
            }
            whole
        }));
    }
    let palette = Texture2D::from_rgba8(PATCH * ROW, PATCH * MANY as u32, pixels);
    let palette = scene.add_texture(palette);
    let cloth = StandardMaterial::new([1.0; 3], 0.0, 0.78)
        .with_albedo_map(palette)
        .with_double_sided(true)
        .with_rim(0.0);
    let figures = made.into_iter().map(|parts| {
        // The coat has nearly all of the shadow.
        let mut coat = true;
        parts.map(|mesh| {
            let mesh = Mesh::new(Geometry::custom(mesh), cloth).with_name("hotel-guest");
            scene.add(mesh.with_cast_shadow(std::mem::take(&mut coat)))
        })
    });
    Figures(figures.collect())
}

fn paint(pixels: &mut [u8], (x, y): (u32, u32), linear: [f32; 3]) {
    let code = |c: f32| {
        let c = c.clamp(0.0, 1.0);
        let s = if c <= 0.003_130_8 {
            c * 12.92
        } else {
            1.055 * c.powf(1.0 / 2.4) - 0.055
        };
        (s * 255.0).round() as u8
    };
    let colour = linear.map(code);
    for py in y..y + PATCH {
        for px in x..x + PATCH {
            let at = ((py * PATCH * ROW + px) * 4) as usize;
            if let Some(pixel) = pixels.get_mut(at..at + 3) {
                pixel.copy_from_slice(&colour);
            }
        }
    }
}

impl Figures {
    /// Every node.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.0.iter().flatten().copied()
    }

    /// Puts everybody where they are.
    pub fn draw(&self, scene: &mut Scene, guests: &[Guest; MANY]) {
        for (nodes, guest) in self.0.iter().zip(guests) {
            let now = guest.posture();
            for (node, (at, turn)) in nodes.iter().zip([now.body, now.hat, now.upper, now.fore]) {
                if let Some(mut node) = scene.node_mut_by_id(*node) {
                    node.set_position(at);
                    node.set_rotation(turn);
                }
            }
        }
    }
}

/// `mesh` with everything in one box of `size` and facing the same side made one corner.
fn coarser(mesh: &MeshData, size: f32) -> MeshData {
    let mut boxes: BTreeMap<[i32; 4], usize> = BTreeMap::new();
    let mut sums: Vec<(Vec3, Vec3, f32)> = Vec::new();
    let to: Vec<usize> = (mesh.vertices.iter())
        .map(|vertex| {
            let (at, normal) = (Vec3::from(vertex.pos), Vec3::from(vertex.normal));
            let cell = (at / size).floor();
            // Both sides of a hem stay apart.
            let side = normal.abs();
            let axis = if side.x > side.y && side.x > side.z {
                normal.x.signum() as i32
            } else if side.y > side.z {
                2 * normal.y.signum() as i32
            } else {
                3 * normal.z.signum() as i32
            };
            // Neighbours over an edge share their corner unless they face apart.
            let key = [cell.x as i32, cell.y as i32, cell.z as i32, axis];
            let index = *boxes.entry(key).or_insert_with(|| {
                sums.push((Vec3::ZERO, Vec3::ZERO, 0.0));
                sums.len() - 1
            });
            let sum = &mut sums[index];
            *sum = (sum.0 + at, sum.1 + normal, sum.2 + 1.0);
            index
        })
        .collect();
    // One place for all sides of a box, so that no seam opens between them.
    let mut places: BTreeMap<[i32; 3], (Vec3, f32)> = BTreeMap::new();
    for (key, index) in &boxes {
        let place = places.entry([key[0], key[1], key[2]]).or_default();
        *place = (place.0 + sums[*index].0, place.1 + sums[*index].2);
    }
    let mut vertices = vec![Vertex::new([0.0; 3], [0.0, 1.0, 0.0], [0.0; 2]); sums.len()];
    for (key, index) in &boxes {
        let (sum, count) = places[&[key[0], key[1], key[2]]];
        let normal = sums[*index].1.normalize_or(Vec3::Y);
        vertices[*index] = Vertex::new((sum / count).to_array(), normal.to_array(), [0.0; 2]);
    }
    let place = |index: usize| Vec3::from(vertices[index].pos);
    let mut indices = Vec::new();
    for corner in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = [0, 1, 2].map(|k| to[usize::from(corner[k])]);
        let area = (place(b) - place(a)).cross(place(c) - place(a));
        if area.length_squared() > 1e-14 {
            indices.extend([a as u16, b as u16, c as u16]);
        }
    }
    MeshData::new(vertices, indices)
}
