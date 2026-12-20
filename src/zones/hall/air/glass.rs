//! What the surface does to the sight of what is behind it: the rings and the wake as clear
//! sheets that bend the picture of the room, and are nowhere to be seen where they lie flat.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::{RINGS, WIDE, across};
use crate::assets;

/// The rings' sheet begins and ends so many widths from its crest.
const INNER: f32 = -4.2;
const OUTER: f32 = 2.4;
/// How far behind the surface is what it bends, as the engine has it, and how strongly. A level
/// sheet moves the picture behind it too, so it must not be much.
const THICK: f32 = 0.24;
const BENDS: f32 = 1.16;
/// So many times as steep as they are, the rings and the wake bend the light as much as water would.
const STEEP: f32 = 2.2;
const SOFT: f32 = 1.3;

/// What somebody who wades leaves behind them: where they are, which way they go, and how high it
/// stands, in metres.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(in crate::zones::hall) struct Wake {
    pub at: Vec2,
    pub way: Vec2,
    pub high: f32,
}

/// The sheets.
pub(super) struct Glass {
    rings: [NodeId; RINGS],
    wake: NodeId,
}

/// The height of a wake `s` metres behind and `t` metres beside whoever makes it: two soft arms
/// that run apart, with a hollow between them, and the two small dints in front of the shins.
fn wake(s: f32, t: f32) -> f32 {
    let along = super::smooth(-0.16, 0.06, s) * (-s.max(0.0) / 0.95).exp();
    let arm = 0.13 + 0.42 * s.max(0.0);
    let wide = 0.15 + 0.13 * s.max(0.0);
    let arms = (-((t.abs() - arm) / wide).powi(2)).exp();
    let hollow = 0.7 * (-(t / (arm * 0.8)).powi(2)).exp();
    let shins = (-(((t.abs() - 0.09) / 0.1).powi(2) + (s / 0.12).powi(2))).exp();
    along * (arms - hollow) - 0.3 * shins
}

/// A sheet through `rows` of points, with how high it is at each of them and how clear; `steep`
/// times as steep as it looks.
fn sheet(rows: &[Vec<(Vec3, f32)>], steep: f32) -> Geometry {
    let across = rows.first().map_or(0, Vec::len);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let at = |r: usize, c: usize| rows[r][c].0;
    // Its upper side is its front.
    let over = (at(0, 1) - at(0, 0)).cross(at(1, 0) - at(0, 0)).y > 0.0;
    for (r, row) in rows.iter().enumerate() {
        for (c, (p, clear)) in row.iter().enumerate() {
            let along = at(r, (c + 1).min(across - 1)) - at(r, c.saturating_sub(1));
            let up = at((r + 1).min(rows.len() - 1), c) - at(r.saturating_sub(1), c);
            let n = along.cross(up);
            let n = if n.y < 0.0 { -n } else { n };
            let n = Vec3::new(n.x * steep, n.y, n.z * steep).normalize_or(Vec3::Y);
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [*clear, 0.5]));
        }
    }
    for r in 0..rows.len() - 1 {
        for c in 0..across - 1 {
            let a = (r * across + c) as u16;
            let (b, d) = (a + 1, a + across as u16);
            let [b, d] = if over { [b, d] } else { [d, b] };
            mesh.indices
                .extend([a, b, d, b, (r * across + across + c + 1) as u16, d]);
        }
    }
    Geometry::custom(mesh)
}

/// A ring of radius and height `1`.
fn ring() -> Geometry {
    const OUT: usize = 44;
    const ROUND: usize = 96;
    let rows: Vec<Vec<(Vec3, f32)>> = (0..=OUT)
        .map(|r| {
            let u = INNER + (OUTER - INNER) * r as f32 / OUT as f32;
            let clear = super::smooth(INNER, -2.4, u) * super::smooth(OUTER, 1.1, u);
            let k = 1.0 + u * WIDE;
            (0..=ROUND)
                .map(|c| {
                    let a = c as f32 / ROUND as f32 * TAU;
                    // Nothing in here is drawn with a compass.
                    let off = 1.0 + 0.02 * (2.0 * a + 0.7).sin() + 0.013 * (5.0 * a).sin();
                    let (high, _) = across(u);
                    let p = Vec3::new(a.cos() * k * off, high, a.sin() * k * off);
                    (p, clear)
                })
                .collect()
        })
        .collect();
    sheet(&rows, STEEP)
}

/// A wake of height `1` of somebody at the origin on their way along `-Z`.
fn trail() -> Geometry {
    const LONG: usize = 60;
    const BESIDE: usize = 48;
    let rows: Vec<Vec<(Vec3, f32)>> = (0..=LONG)
        .map(|r| {
            let s = -0.35 + 2.7 * (r as f32 / LONG as f32).powf(1.35);
            (0..=BESIDE)
                .map(|c| {
                    let k = c as f32 / BESIDE as f32 * 2.0 - 1.0;
                    let t = k * (0.5 + 0.62 * s.max(0.0));
                    let clear = super::smooth(1.0, 0.72, k.abs())
                        * super::smooth(-0.35, -0.12, s)
                        * super::smooth(2.35, 1.3, s);
                    (Vec3::new(t, wake(s, t), s), clear)
                })
                .collect()
        })
        .collect();
    sheet(&rows, SOFT)
}

impl Glass {
    /// Adds the sheets, none of which shows yet.
    pub fn build(scene: &mut Scene) -> Self {
        let ramp: Vec<u8> = (0..64_u32)
            .flat_map(|x| [255, 255, 255, (x * 255 / 63) as u8])
            .collect();
        let ramp = Texture2D::from_rgba8(64, 1, ramp)
            .with_wrap(TextureWrap::ClampToEdge)
            .with_generate_mipmaps(false);
        let clear = StandardMaterial::dielectric([1.0; 3], 0.07)
            .with_rim(0.0)
            .with_albedo_map(assets::register(scene, &ramp))
            .with_transmission(1.0, BENDS)
            .with_thickness(THICK)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_double_sided(true);
        let mut add = |shape: Geometry, name: &str| {
            let mesh = Mesh::new(shape, clear).with_name(name);
            let node = scene.add(mesh.with_cast_shadow(false));
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.reflect_in_mirrors = false;
            }
            scene.set_visible(node, false);
            node
        };
        let shape = ring();
        Self {
            rings: std::array::from_fn(|_| add(shape.clone(), "air-ring")),
            wake: add(trail(), "air-wake"),
        }
    }

    /// Every sheet.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + use<> {
        self.rings.into_iter().chain([self.wake])
    }

    /// Lays them on the surface at `level`: each ring's middle, radius and height, and the wake.
    pub fn show(
        &self,
        scene: &mut Scene,
        level: f32,
        rings: &[(Vec2, f32, f32); RINGS],
        wake: Option<Wake>,
        eye: Option<Vec3>,
    ) {
        for (node, (at, radius, high)) in self.rings.iter().zip(rings) {
            // What is at the very edge of the picture has nothing beside it to bend.
            let near = eye.map_or(1.0, |eye| {
                let off = Vec2::new(eye.x, eye.z).distance(*at);
                let far =
                    (radius * (1.0 + INNER * WIDE) - off).max(off - radius * (1.0 + OUTER * WIDE));
                let down = (eye.y - level).abs() * 1.8;
                super::smooth(down, down + 1.1, far)
            });
            let there = *high > 4e-4 && near > 0.0 && !super::inside_basin(*at);
            turn_on(scene, *node, there);
            if !there {
                continue;
            }
            if let Some(t) = scene.transform_mut(*node) {
                t.position = Vec3::new(at.x, level, at.y);
                t.scale = Vec3::new(*radius, *high, *radius);
            }
            if let Some(material) = scene.material_mut(*node) {
                material.opacity = ((high / 0.004).min(1.0) * near).clamp(0.0, 0.999);
            }
        }
        turn_on(scene, self.wake, wake.is_some());
        if let Some(wake) = wake {
            if let Some(t) = scene.transform_mut(self.wake) {
                t.position = Vec3::new(wake.at.x, level, wake.at.y);
                t.rotation = Quat::from_rotation_y((-wake.way.x).atan2(-wake.way.y));
                t.scale = Vec3::new(1.0, wake.high.max(1e-4), 1.0);
            }
            if let Some(material) = scene.material_mut(self.wake) {
                let far = eye.map_or(9.0, |eye| Vec2::new(eye.x, eye.z).distance(wake.at));
                let near = super::smooth(1.2, 2.4, far);
                material.opacity = ((wake.high / 0.006).min(1.0) * near).clamp(0.0, 0.999);
            }
        }
    }
}

/// Shows or hides `node`, if it is not so already.
fn turn_on(scene: &mut Scene, node: NodeId, on: bool) {
    if scene.graph().world_visible(node) != on {
        scene.set_visible(node, on);
    }
}
