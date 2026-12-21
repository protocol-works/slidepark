//! The guests as they are drawn: the shared figures, made again with four meshes each and one
//! material for all of them.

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
        made.push(GROUPS.map(|group| {
            let mut whole = MeshData::new(Vec::new(), Vec::new());
            for part in group {
                let entry = (nodes.get(part))
                    .and_then(|node| bench.meshes().iter().find(|mesh| mesh.node == *node));
                let Some(entry) = entry else {
                    continue;
                };
                let (x, y) = (part as u32 * PATCH, index as u32 * PATCH);
                paint(&mut pixels, (x, y), entry.material.color);
                let uv = [
                    (part as f32 + 0.5) / ROW as f32,
                    (index as f32 + 0.5) / MANY as f32,
                ];
                let mesh = entry.geometry.to_mesh_data();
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
        parts.map(|mesh| {
            scene.add(Mesh::new(Geometry::custom(mesh), cloth).with_name("hotel-guest"))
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
