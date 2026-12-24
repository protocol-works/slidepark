//! Where the river ends: the sea of the last door (`zones/last_door/sea.rs`), under the same sky, and in it
//! the mouth of a tube. It lies there from the first look on, and is as still when one comes to it.

use relic::prelude::*;

use super::course::{UNDER, Way};
use super::river::dips;
use crate::links::meshkit::Batch;
use crate::zones::{DAWN_WGSL, SUN};

/// How wide it is, and how long.
const WIDE: Vec2 = Vec2::new(1900.0, 1500.0);
/// How far before the end of the river it begins, under the land.
const BEFORE: f32 = 260.0;
/// How far it is under the river where that ends in it.
const LOWER: f32 = 0.05;
/// Over how many metres the river goes over into it.
const VEIL: f32 = 46.0;
/// How far beyond the end of the river it reaches, and in how many rows of its mesh.
const BEYOND: f32 = 18.0;
const ROWS: u32 = 24;

/// The still water as it already lies over the last of the river, thicker and thicker. `uv.y` goes along it.
/// Uniforms: 0 = towards its sun, seconds; 1 = how pale everything is.
const VEIL_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    // Its waves are those of the sea.
    let far = distance(in.world_pos, scene.camera_pos.xyz);
    let on = in.world_pos.xz;
    let time = model.custom[0].w;
    let one = sin(dot(on, vec2<f32>(1.48, 1.11)) - time * 0.6 + 2.0 * noise(on * 0.5));
    let two = sin(dot(on, vec2<f32>(-2.35, 4.22)) - time * 1.1 + 3.0 * noise(on * 0.9 + 4.0));
    let wave = (one * vec2<f32>(0.8, 0.6) * 0.030 + two * vec2<f32>(-0.5, 0.9) * 0.022) * exp(-far * 0.05);
    let back = normalize(vec3<f32>(way.x + wave.x, max(-way.y + wave.y, 0.004), way.z + wave.y));
    let sky = sky_at_dawn(back, model.custom[0].xyz, model.custom[0].w);
    let shows = 0.35 + 0.65 * pow(1.0 - clamp(-way.y, 0.0, 1.0), 4.0);
    let color = mix(vec3<f32>(0.19, 0.19, 0.25), sky, shows);
    // From afar only the very end of the river is hidden, and near by all of the last stretch.
    let near = smoothstep(0.40, 0.85, model.custom[1].x);
    let thick = mix(smoothstep(0.42, 0.62, in.uv.y), smoothstep(0.0, 0.62, in.uv.y), near);
    // Beyond the end of the river there is only the sea under it, and it ends without an edge.
    let ends = 1.0 - smoothstep(0.72, 1.0, in.uv.y);
    let side = mix(1.0, smoothstep(0.0, 0.22, min(in.uv.x, 1.0 - in.uv.x)), smoothstep(0.55, 0.75, in.uv.y));
    return vec4<f32>(color, thick * ends * side);
}
";

/// Where the sun of the last door has just come up, a little to the right of the way one goes there.
pub fn dawn(way: &Way) -> Vec3 {
    let (_, on, _) = way.water(way.stops.sea);
    Quat::from_rotation_y((-on.x).atan2(-on.z)) * SUN.normalize()
}

/// See the head of the file.
pub struct Sea {
    veil: NodeId,
}

impl Sea {
    pub fn new(scene: &mut Scene, way: &Way) -> Self {
        let (at, on, _) = way.water(way.stops.sea);
        let surface = WaterSurface::lake()
            .with_layer(
                0,
                WaveLayer::new(Vec2::new(0.8, 0.6), 3.4, 0.035).with_strength(0.16),
            )
            .with_layer(
                1,
                WaveLayer::new(Vec2::new(-0.5, 0.9), 1.3, 0.03).with_strength(0.10),
            )
            .with_distortion(0.05)
            .with_colors_hex(0xe2e4dc, 0x7c8a8b)
            .with_clarity(0.8)
            .with_shore_softness(0.03)
            .with_reflectivity(0.2)
            .with_roughness(0.02)
            .with_planar_reflection(true)
            .with_resolution_scale(0.5);
        let middle = at + on * (0.5 * WIDE.y - BEFORE) - Vec3::Y * LOWER;
        let turn = Quat::from_rotation_y((-on.x).atan2(-on.z));
        scene.add_water(
            Water::new(WIDE.x, WIDE.y)
                .with_name("again-sea")
                .with_transform(Transform::from_translation(middle).with_rotation(turn))
                .with_surface(surface),
        );
        // Over the last of the river, right across it.
        let mut veil = Batch::new();
        let level = middle.y;
        let row = |k: u32| {
            let s = way.stops.sea + BEYOND - (VEIL + BEYOND) * (1.0 - k as f32 / ROWS as f32);
            let (mut at, _, right) = way.water(s);
            at.y = (at.y - dips(way, s)).max(level);
            let half = right * (way.half(s) + 0.3);
            let over = Vec3::Y * 0.03;
            (at - half + over, at + half + over, k as f32 / ROWS as f32)
        };
        for k in 0..ROWS {
            let ((a, b, u), (d, c, v)) = (row(k), row(k + 1));
            veil.quad(
                [a, b, c, d],
                [[0.0, u], [1.0, u], [1.0, v], [0.0, v]],
                Vec3::Y,
            );
        }
        let look = ShaderMaterial::from_fragment(format!("{DAWN_WGSL}{VEIL_WGSL}"))
            .with_uniform(0, dawn(way).extend(0.0).to_array())
            .with_uniform(1, [0.0; 4])
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true);
        let veil = scene.add(
            Mesh::from_shader(Geometry::custom(veil.finish().swap_remove(0)), look)
                .with_name("again-veil")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
        );
        Self { veil }
    }

    /// The sun is towards `sun`, and everything so far `pale`.
    pub fn show(&self, scene: &mut Scene, sun: Vec3, pale: f32, time: f32) {
        if let Some(shader) = scene.shader_mut(self.veil) {
            shader.uniforms[0] = sun.extend(time).to_array();
            shader.uniforms[1][0] = pale;
        }
    }
}

const _: () = assert!(UNDER > LOWER, "the rider is under the sea");
