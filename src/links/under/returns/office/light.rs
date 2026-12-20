//! The light of the office. It is traced once, off line, and kept beside the textures: for each
//! time round one lightmap of everything big (`assets/links/office_light_*.webp`) and, for small
//! things, the light at a grid of places (`assets/links/office_light.bin`). So a ride, which has
//! no bake of its own, is lit the same however the park is baked.
//!
//! After any change to what stands in the office, or to its lamps:
//!
//! ```text
//! cargo test --release trace_the_light -- --ignored --nocapture
//! python3 assets/links/tools/office_light.py
//! ```

use relic::core::{AmbientCube, LightmapFilter, UnwrapOptions, unwrap_lightmap_uvs};
use relic::prelude::*;

use super::shell::lightmap_uv;
use super::stock::Stuff;
use crate::assets::{TexKind, register};
use crate::links::meshkit::smooth;
use crate::zone::{BuildCtx, BuildResult};

/// Texels to a metre of the lightmap, and free ones round every piece.
const DENSITY: f32 = 30.0;
const PADDING: u32 = 2;
/// The grid: how many places each way, and its corners in the room.
const GRID: [usize; 3] = [15, 5, 11];
const FROM: Vec3 = Vec3::new(-4.9, 0.12, -7.45);
const TO: Vec3 = Vec3::new(7.35, 2.5, 1.2);
/// Stuffs with a place in the lightmap.
const MAPPED: usize = 11;
/// Bytes of one time round: how bright the map and the grid get, the places, the grid.
const CELLS: usize = GRID[0] * GRID[1] * GRID[2];
const ROUND: usize = 8 + MAPPED * 20 + CELLS * 18;
/// The ramp small things read their light from, in texels: how bright, and how warm.
const RAMP: (u32, u32) = (128, 16);
/// Its cold and its warm end.
const COLD: [f32; 3] = [0.82, 1.0, 0.86];
const WARM: [f32; 3] = [1.0, 0.68, 0.34];

/// The light of the room for something that has a shader of its own: what falls on a surface facing
/// `d`. Uniforms 6 to 11 = the light in the middle of it from either way along each axis of the
/// park; 12 = how that grows over its height, and 13 = where its middle is.
pub(super) const ROUND_IT_WGSL: &str = r#"
fn light_at(at: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    let w = d * d;
    let sum = w.x * select(model.custom[7].rgb, model.custom[6].rgb, d.x >= 0.0)
        + w.y * select(model.custom[9].rgb, model.custom[8].rgb, d.y >= 0.0)
        + w.z * select(model.custom[11].rgb, model.custom[10].rgb, d.z >= 0.0);
    let up = dot(at - model.custom[13].xyz, model.custom[12].xyz);
    return sum * clamp(1.0 + up, 0.2, 2.5);
}
"#;

/// The share of the light at the nearest places of the grid that gets to what is told by it, and
/// how much of its colour is left: the slide and the wall over it stand in the way of more than
/// places so far apart can know, and what comes off them is not as yellow as the lamps.
const SHADED: f32 = 0.5;
const COLOUR: f32 = 0.5;

/// The light of one time round.
pub(super) struct Light {
    map: TextureId,
    ramp: TextureId,
    /// How bright the lightmap's white is, and the ramp's.
    bright: (f32, f32),
    /// Where each stuff is in the lightmap, and how many corners it had when it was traced.
    places: [([f32; 4], u32); MAPPED],
    grid: Vec<AmbientCube>,
}

/// The place of a stuff among those that are mapped.
fn slot(stuff: Stuff) -> Option<usize> {
    (Stuff::ALL.into_iter())
        .filter(|s| s.mapped())
        .position(|s| s == stuff)
}

/// `mesh` with the coordinates its stuff reads the lightmap by.
pub(super) fn mapped(stuff: Stuff, mesh: MeshData) -> BuildResult<MeshData> {
    let flat: Option<Vec<[f32; 2]>> = (mesh.vertices.iter())
        .map(|v| lightmap_uv(stuff, Vec3::from(v.pos), v.uv))
        .collect();
    if let Some(uvs) = flat {
        return Ok(mesh.with_lightmap_uvs(uvs));
    }
    let options = UnwrapOptions::default()
        .with_texels_per_unit(DENSITY)
        .with_padding(PADDING)
        .with_max_resolution(1000);
    unwrap_lightmap_uvs(&mesh, &options)
        .map(|unwrapped| unwrapped.mesh)
        .ok_or_else(|| format!("office: {stuff:?} cannot be laid out flat").into())
}

/// The ramp: brighter to the right, warmer downwards.
fn ramp() -> Option<Texture2D> {
    let mut rgba = Vec::with_capacity((RAMP.0 * RAMP.1 * 4) as usize);
    for row in 0..RAMP.1 {
        let warm = row as f32 / (RAMP.1 - 1) as f32;
        for column in 0..RAMP.0 {
            let bright = column as f32 / (RAMP.0 - 1) as f32;
            for c in 0..3 {
                let value = bright * (COLD[c] + (WARM[c] - COLD[c]) * warm);
                let encoded = relic::core::color::linear_channel_to_srgb(value);
                rgba.push((encoded * 255.0).round() as u8);
            }
            rgba.push(255);
        }
    }
    Texture2D::try_from_rgba8(RAMP.0, RAMP.1, rgba).map(|t| {
        t.with_wrap(TextureWrap::ClampToEdge)
            .with_generate_mipmaps(false)
    })
}

impl Light {
    /// The light of the `k`th time round.
    pub(super) fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene, k: usize) -> BuildResult<Self> {
        let bytes = ctx.assets.files().read("links/office_light.bin")?;
        let short = || format!("links/office_light.bin has no light for round {k}");
        let bytes = bytes.get(k * ROUND..(k + 1) * ROUND).ok_or_else(short)?;
        let word = |at: usize| [0, 1, 2, 3].map(|i| bytes[at + i]);
        let number = |at: usize| f32::from_le_bytes(word(at));
        let bright = (number(0), number(4));
        let places = std::array::from_fn(|i| {
            let at = 8 + i * 20;
            let place = [0, 4, 8, 12].map(|o| number(at + o));
            (place, u32::from_le_bytes(word(at + 16)))
        });
        let grid = (bytes[8 + MAPPED * 20..].as_chunks::<18>().0.iter())
            .map(|cell| {
                let value = |i: usize| (f32::from(cell[i]) / 255.0).powi(2) * bright.1;
                AmbientCube::new(std::array::from_fn(|face| {
                    [0, 1, 2].map(|c| value(face * 3 + c))
                }))
            })
            .collect();
        let map = format!("links/office_light_{}.webp", ["a", "b", "c"][k.min(2)]);
        let map = (ctx.assets.texture(&map, TexKind::Color)?)
            .with_wrap(TextureWrap::ClampToEdge)
            .with_generate_mipmaps(false);
        Ok(Self {
            map: register(scene, &map),
            ramp: register(scene, &ramp().ok_or("office: no ramp")?),
            bright,
            places,
            grid,
        })
    }

    /// The light at `p` on something facing `n`, between the places of the grid.
    fn at(&self, p: Vec3, n: Vec3) -> [f32; 3] {
        let cells = Vec3::from(GRID.map(|n| (n - 1) as f32));
        let spot = ((p - FROM) / (TO - FROM) * cells).clamp(Vec3::ZERO, cells - 0.001);
        let (low, k) = (spot.floor(), spot - spot.floor());
        let mut sum = [0.0; 3];
        for corner in 0..8_usize {
            let up = [corner & 1, corner >> 1 & 1, corner >> 2 & 1];
            let share: f32 = (0..3)
                .map(|axis| {
                    if up[axis] == 1 {
                        k[axis]
                    } else {
                        1.0 - k[axis]
                    }
                })
                .product();
            let cell = [0, 1, 2].map(|axis| low[axis] as usize + up[axis]);
            let index = (cell[2] * GRID[1] + cell[1]) * GRID[0] + cell[0];
            let Some(cube) = self.grid.get(index) else {
                continue;
            };
            for (sum, value) in sum.iter_mut().zip(cube.evaluate(n)) {
                *sum += share * value;
            }
        }
        sum
    }

    /// `material`, which reads [`ROUND_IT_WGSL`], told the light on what stands between `low` and
    /// `high` in the room that `world` places in the park.
    pub(super) fn tell(
        &self,
        material: ShaderMaterial,
        world: Mat4,
        (low, high): (Vec3, Vec3),
    ) -> ShaderMaterial {
        let into = world.inverse();
        let middle = (low + high) * 0.5;
        let mut told = material;
        for (axis, way) in [Vec3::X, Vec3::Y, Vec3::Z].into_iter().enumerate() {
            for (k, way) in [way, -way].into_iter().enumerate() {
                let light = self.at(middle, into.transform_vector3(way));
                let grey = light.iter().sum::<f32>() / 3.0;
                let [r, g, b] = light.map(|c| (grey + (c - grey) * COLOUR) * SHADED);
                told = told.with_uniform(6 + axis * 2 + k, [r, g, b, 0.0]);
            }
        }
        // Brighter towards its head, under the lamps, or towards its foot.
        let tall = (high.y - low.y).max(1e-3);
        let level = |y: f32| {
            let at = |n: Vec3| self.at(middle.with_y(y), n).iter().sum::<f32>();
            at(Vec3::X) + at(Vec3::NEG_X) + at(Vec3::Z) + at(Vec3::NEG_Z)
        };
        let (foot, head) = (level(low.y), level(high.y));
        let grows = (head - foot) / (level(middle.y).max(1e-4) * tall);
        let up = world.y_axis.truncate() * grows;
        let at = world.transform_point3(middle);
        told.with_uniform(12, [up.x, up.y, up.z, 0.0])
            .with_uniform(13, [at.x, at.y, at.z, 0.0])
    }

    /// Where on the ramp a corner of something small reads its light.
    fn on_the_ramp(&self, p: Vec3, n: Vec3) -> [f32; 2] {
        let [r, g, b] = self.at(p, n);
        let bright = r.max(g).max(b) / self.bright.1.max(1e-4);
        let share = |c: [f32; 3]| c[0] / (c[0] + c[2]);
        let warm = (share([r, g, b.max(1e-5)]) - share(COLD)) / (share(WARM) - share(COLD));
        let texel = |k: f32, n: u32| (0.5 + k.clamp(0.0, 1.0) * (n - 1) as f32) / n as f32;
        [texel(bright, RAMP.0), texel(warm, RAMP.1)]
    }

    /// `mesh` with the coordinates it reads its light by, and the light: a place of the lightmap
    /// for what is big, of the ramp for what is small.
    pub(super) fn lay(&self, stuff: Stuff, mesh: MeshData) -> BuildResult<(MeshData, Lightmap)> {
        let Some(slot) = slot(stuff) else {
            return Ok(self.small(mesh));
        };
        let ([su, sv, u, v], _) = self.places[slot];
        let light = Lightmap::new(self.map)
            .with_uv_transform([su, sv], [u, v])
            .with_intensity(self.bright.0)
            .with_filter(LightmapFilter::Bicubic);
        Ok((mapped(stuff, mesh)?, light))
    }

    /// The same for something small of any stuff.
    pub(super) fn small(&self, mesh: MeshData) -> (MeshData, Lightmap) {
        let uvs = (mesh.vertices.iter())
            .map(|v| self.on_the_ramp(Vec3::from(v.pos), Vec3::from(v.normal)))
            .collect();
        let light = Lightmap::new(self.ramp).with_intensity(self.bright.1);
        (mesh.with_lightmap_uvs(uvs), light)
    }
}

/// What polished things see round them in the office: a lamp or two overhead, and a warm window
/// low down in most directions.
pub(super) fn reflections() -> EnvironmentConfig {
    const W: u32 = 96;
    const H: u32 = 48;
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for row in 0..H {
        let polar = (row as f32 + 0.5) / H as f32 * std::f32::consts::PI;
        for column in 0..W {
            let angle = (column as f32 + 0.5) / W as f32 * std::f32::consts::TAU;
            let up = polar.cos();
            let lamp = smooth(0.80, 0.87, up) * smooth(0.0, 0.25, (angle * 2.0).sin().abs());
            let pane = smooth(0.02, 0.06, up)
                * smooth(0.24, 0.18, up)
                * smooth(0.55, 0.75, (angle * 2.5 + 0.4).sin());
            let dim = 0.020 + 0.018 * smooth(-0.2, 0.6, up);
            pixels.push([
                dim + 2.6 * lamp + 1.7 * pane,
                dim * 1.05 + 3.0 * lamp + 1.05 * pane,
                dim * 0.8 + 2.6 * lamp + 0.5 * pane,
            ]);
        }
    }
    EnvironmentConfig::new(EnvironmentMap::from_rgb_f32(W, H, pixels))
        .with_intensity(0.8)
        .with_skybox(false)
}

#[cfg(test)]
mod tests;
