//! The paper flags across the shed. When the car has let go of its rails they lift off their strings one after
//! the other, turn, and are petals ([`super::petals`]).

use relic::core::math::hash;
use relic::prelude::*;

use super::super::puzzle::strings;
use super::state::ease;
use crate::interact::kit::plain;

/// The colours they are printed in, as those of the first lap.
const COLOURS: [u32; 4] = [0xc4382c, 0xe8e0cc, 0x2f6f9a, 0xe0aa2e];
/// How large one is.
const SIZE: Vec2 = Vec2::new(0.19, 0.22);
/// Seconds one takes to come off.
const LIFTS: f32 = 1.9;

/// One of them.
#[derive(Clone, Copy, Debug)]
pub struct Flag {
    /// The middle of its upper edge, and the way that runs.
    pub at: Vec3,
    side: Vec3,
    down: Vec3,
    /// The way it looks.
    pub out: Vec3,
    colour: usize,
    /// Seconds after the car let go when it comes loose.
    pub from: f32,
}

/// All of them, where `crate::interact::things::buntings` hangs them.
pub fn flags() -> Vec<Flag> {
    let mut all = Vec::new();
    for (a, b, sag) in strings() {
        let hang = |t: f32| a.lerp(b, t) - Vec3::Y * (4.0 * sag * t * (1.0 - t));
        let count = ((b - a).length() / 0.27).floor().clamp(2.0, 120.0) as u32;
        for k in 0..count {
            let t = (k as f32 + 0.5) / count as f32;
            let step = 0.095 / (b - a).length();
            let side = (hang(t + step) - hang(t - step)).normalize_or(Vec3::X);
            let turn = (k as f32 * 2.399).sin() * 0.35;
            let down = Quat::from_axis_angle(side, turn) * Vec3::NEG_Y;
            let at = hang(t);
            all.push(Flag {
                at,
                side,
                down,
                out: side.cross(down).normalize_or(Vec3::Z),
                colour: k as usize % COLOURS.len(),
                // String after string, and each from one end to the other.
                from: 9.0 + (at.z + 20.0) * 0.34 + 6.5 * t + 0.5 * hash(k as i32, 90),
            });
        }
    }
    all
}

/// Them, for as long as they are flags.
pub struct Bunting {
    mesh: NodeId,
    all: Vec<Flag>,
}

impl Bunting {
    pub fn new(scene: &mut Scene) -> Self {
        let all = flags();
        let mut paper = MeshData::new(Vec::new(), Vec::new());
        const ROWS: u16 = 5;
        for row in 0..=ROWS {
            let v = f32::from(row) / f32::from(ROWS);
            let half = 0.5 * (1.0 - v).max(0.02);
            for (x, u) in [(-half, 0.0), (half, SIZE.x)] {
                let at = [x * SIZE.x, -v * SIZE.y, 0.05 * v * v];
                (paper.vertices).push(Vertex::new(at, [0.0, 0.0, 1.0], [u, v * SIZE.y]));
            }
        }
        for i in (0..ROWS).map(|row| row * 2) {
            paper.indices.extend([i, i + 2, i + 1, i + 1, i + 2, i + 3]);
        }
        let look = plain(0xffffff, 0.9, 0.0)
            .with_double_sided(true)
            .with_translucency(0.35, 0xffffff);
        let mut mesh = InstancedMesh::new(Geometry::custom(paper), look, all.len())
            .with_name("late-bunting")
            .with_cast_shadow(false)
            .with_pickable(false)
            .with_frustum_culled(false);
        for (i, flag) in all.iter().enumerate() {
            mesh.set_color_at(i, plain(COLOURS[flag.colour], 1.0, 0.0).color);
        }
        let mesh = scene.add_instanced_mesh(mesh);
        Self { mesh, all }
    }

    pub fn node(&self) -> NodeId {
        self.mesh
    }

    /// Draws them `t` seconds after the car let go.
    pub fn draw(&self, scene: &mut Scene, t: f32) {
        let Some(mesh) = scene.instanced_mesh_mut(self.mesh) else {
            return;
        };
        mesh.refit_matrices(|index, matrix| {
            let Some(flag) = self.all.get(index) else {
                return;
            };
            let k = ease((t - flag.from) / LIFTS);
            // Up it goes, round its own middle, and there is less and less of it.
            let turn = Quat::from_rotation_y(2.6 * k);
            let size = (1.0 - ease((k - 0.25) / 0.75)).max(1e-3);
            *matrix = Mat4::from_cols(
                (turn * flag.side * size).extend(0.0),
                (turn * -flag.down * size).extend(0.0),
                (turn * flag.out * size).extend(0.0),
                (flag.at + Vec3::Y * 0.24 * k).extend(1.0),
            );
        });
    }
}
