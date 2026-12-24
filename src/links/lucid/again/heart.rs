//! What is behind the rose: nothing. It is the sea of the last door (`zones/last_door/sea.rs`), with the
//! same sky and the same horizon, pale and still, and in it stands the mouth of a tube.

use relic::prelude::*;

use super::course::Way;
use crate::interact::kit::Parts;
use crate::links::meshkit::Batch;
use crate::zones::{DAWN_WGSL, SUN};

/// Half as wide, as high and as long as it is. Its wall is the sky, which goes by where one looks and not by
/// where that is, so that nobody sees how near it is.
const HALF: Vec3 = Vec3::new(62.0, 50.0, 74.0);
/// Over how many metres the river goes over into it.
const VEIL: f32 = 26.0;
/// How far its middle is past the middle of the still water.
const PAST: f32 = 50.0;

/// Uniforms: 0 = towards its sun, seconds.
const SKY_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    // Under the horizon it is as it is just over it: there the water ends.
    let over = normalize(vec3<f32>(way.x, max(way.y, 0.006), way.z));
    return vec4<f32>(sky_at_dawn(over, model.custom[0].xyz, model.custom[0].w), 1.0);
}
";

/// The still water as it already lies over the last of the river, thicker and thicker. `uv.y` is how much.
const VEIL_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let way = normalize(in.world_pos - scene.camera_pos.xyz);
    let back = normalize(vec3<f32>(way.x, max(-way.y, 0.004), way.z));
    let sky = sky_at_dawn(back, model.custom[0].xyz, model.custom[0].w);
    let shows = 0.35 + 0.65 * pow(1.0 - clamp(-way.y, 0.0, 1.0), 4.0);
    let color = mix(vec3<f32>(0.42, 0.48, 0.48), sky, shows);
    return vec4<f32>(color, smoothstep(0.0, 1.0, in.uv.y));
}
";

/// See the head of the file.
pub struct Heart {
    veil: NodeId,
    sky: NodeId,
    water: NodeId,
}

impl Heart {
    pub fn new(scene: &mut Scene, way: &Way) -> Self {
        let stops = &way.stops;
        let (at, on, _) = way.water(0.5 * (stops.rose + stops.tail));
        let mut room = Parts::new();
        room.egg(HALF, Vec3::ZERO, Quat::IDENTITY);
        // Only its inside is drawn: from the river one sees through the near wall.
        let mut room = room.mesh();
        for tri in room.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
        // Its sun has just come up as well, a little to the right of the way one goes.
        let turn = Quat::from_rotation_y((-on.x).atan2(-on.z));
        let sun = turn * SUN.normalize();
        let look = ShaderMaterial::from_fragment(format!("{DAWN_WGSL}{SKY_WGSL}"))
            .with_uniform(0, sun.extend(0.0).to_array());
        let sky = scene.add(
            Mesh::from_shader(Geometry::custom(room), look)
                .with_name("again-heart")
                .with_position(at + on * PAST)
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false),
        );
        // As its water is.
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
        let half = 0.5 * (stops.tail - stops.rose);
        let water = scene.add_water(
            Water::new(2.0 * HALF.x, 2.0 * HALF.z - 24.0)
                .with_name("again-still")
                .with_transform(
                    Transform::from_translation(at + on * (HALF.z - 12.0 - half))
                        .with_rotation(turn),
                )
                .with_surface(surface),
        );
        // Over the last of the river, right across it and its banks.
        let mut veil = Batch::new();
        let row = |k: u32| {
            let s = stops.rose - VEIL * (1.0 - k as f32 / 12.0);
            let (at, _, right) = way.water(s);
            let half = right * (way.half(s) + 1.0);
            let over = Vec3::Y * 0.06;
            (at - half + over, at + half + over, k as f32 / 12.0)
        };
        for k in 0..12 {
            let ((a, b, u), (d, c, v)) = (row(k), row(k + 1));
            veil.quad(
                [a, b, c, d],
                [[0.0, u], [1.0, u], [1.0, v], [0.0, v]],
                Vec3::Y,
            );
        }
        let look = ShaderMaterial::from_fragment(format!("{DAWN_WGSL}{VEIL_WGSL}"))
            .with_uniform(0, sun.extend(0.0).to_array())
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
        for node in [veil, sky, water] {
            scene.set_visible(node, false);
        }
        Self { veil, sky, water }
    }

    /// It is there once the rose begins to open for a rider at `s`.
    pub fn show(&self, scene: &mut Scene, way: &Way, s: f32, time: f32) {
        let left = way.stops.rose - s;
        scene.set_visible(self.sky, left < 172.0);
        scene.set_visible(self.water, left < 90.0);
        scene.set_visible(self.veil, left < 90.0);
        for node in [self.sky, self.veil] {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][3] = time;
            }
        }
    }
}
