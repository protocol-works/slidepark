//! The mist: how far one sees in it where, and what shines through it: a sun that has just come up, and the
//! sea below.

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use crate::links::late::along;
use crate::zone::BuildCtx;

/// Where the sun is.
pub const SUN: Vec3 = Vec3::new(0.80, 0.28, 0.53);
/// What everything far away goes over into, sRGB.
const WHITE: u32 = 0xe2_ea_ec;

/// How far one sees `s` metres along the ride.
pub fn far(s: f32) -> f32 {
    along(
        &[
            (30.0, 12.0),
            (46.0, 13.0),
            (60.0, 24.0),
            (92.0, 34.0),
            (150.0, 36.0),
            (166.0, 32.0),
            (184.0, 26.0),
            (196.0, 20.0),
        ],
        s,
    )
}

/// Where the mist comes in again for the end, and how far the sea and the sky are to be seen through it all the same:
/// one goes ashore in it, and not out of the world.
const ASHORE: f32 = 150.0;
const SEA: f32 = 31.0;

/// Uniform 0 = (towards the sun, how far one sees), 1 = (what is far away, seconds).
const DOME_WGSL: &str = r"
fn hash21(p: vec2<f32>) -> f32 {
    let q = fract(vec3<f32>(p.xyx) * 0.1031);
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
        mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    let sun = normalize(model.custom[0].xyz);
    let clear = smoothstep(13.0, 34.0, model.custom[0].w);
    let white = model.custom[1].rgb;
    let time = model.custom[1].w;
    let to = max(dot(dir, sun), 0.0);
    // Warm towards the sun and cool away from it; above, the thinner it is the bluer.
    let flat_to = dot(normalize(vec2<f32>(dir.x, dir.z) + 1e-4), normalize(sun.xz));
    let warm = smoothstep(-0.7, 1.0, flat_to);
    var c = white * mix(vec3<f32>(0.74, 0.96, 1.10), vec3<f32>(1.26, 1.08, 0.84), warm);
    // Banks of it that drift by.
    let bank = noise2(vec2<f32>(atan2(dir.z, dir.x) * 2.2 + time * 0.012, dir.y * 7.0 - time * 0.02)) * 0.65
        + noise2(vec2<f32>(atan2(dir.z, dir.x) * 5.1 - time * 0.02, dir.y * 15.0)) * 0.35;
    c *= 0.90 + 0.18 * bank;
    let above = smoothstep(-0.02, 0.48, dir.y + (bank - 0.5) * 0.30);
    c = mix(c, mix(vec3<f32>(0.20, 0.42, 0.66), vec3<f32>(0.46, 0.60, 0.72), warm), clear * 0.80 * above);
    let down = max(-dir.y, 0.0);
    let on = scene.camera_pos.xz + dir.xz / max(down, 0.03) * 34.0;
    let away = 34.0 / max(down, 0.03);
    let swell = noise2(on * 0.09 + time * 0.10) * 0.6 + noise2(on * 0.31 - time * 0.16) * 0.4;
    var sea = mix(vec3<f32>(0.06, 0.21, 0.27), vec3<f32>(0.17, 0.37, 0.41), swell);
    // The sun on it: a road of light, fine near and one sheen far away.
    let road = pow(max(flat_to, 0.0), 26.0);
    let sparks = pow(noise2(on * 0.8 + time * 0.45) * 0.55 + noise2(on * 1.9 - time * 0.6) * 0.45, 5.0);
    sea += vec3<f32>(2.2, 1.42, 0.70) * road * mix(sparks * 3.6, 0.42, smoothstep(60.0, 240.0, away));
    c = mix(c, sea, clear * smoothstep(0.015, 0.30, down) * 0.92);
    c += vec3<f32>(1.15, 0.62, 0.20) * pow(to, 7.0) + vec3<f32>(2.4, 1.35, 0.45) * pow(to, 60.0);
    let disc = smoothstep(0.9978, 0.9988, dot(dir, sun)) * (0.55 + 0.45 * clear);
    c = mix(c, vec3<f32>(8.0, 5.6, 2.9), disc);
    return vec4<f32>(c, 1.0);
}
";

pub struct Mist {
    dome: NodeId,
    white: [f32; 3],
}

impl Mist {
    pub fn new(scene: &mut Scene, _: &mut BuildCtx<'_>) -> Self {
        let white = srgb_to_linear(hex_rgb(WHITE));
        let sun = SUN.normalize();
        let look = ShaderMaterial::from_fragment(DOME_WGSL)
            .with_uniform(0, sun.extend(12.0).to_array())
            .with_uniform(1, [white[0], white[1], white[2], 0.0])
            .with_depth_write(false)
            .with_double_sided(true);
        let dome = scene.add(
            Mesh::from_shader(SphereGeometry::new(400.0, 24), look)
                .with_name("rope-mist")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        scene.background = white;
        scene.directional_light = DirectionalLight::new(sun, 0.0).with_color_hex(0xfff0dc);
        scene.hemisphere_light = Some(HemisphereLight::new(0xe4eef4, 0x9fb4ba, 0.0));
        scene.set_environment(Some(
            EnvironmentConfig::new(EnvironmentMap::sunset_sky(128, 64, sun))
                .with_intensity(0.75)
                .with_skybox(false),
        ));
        Self { dome, white }
    }

    /// For a rider `at` a place `s` metres along.
    pub fn show(&self, scene: &mut Scene, at: Vec3, s: f32, time: f32) {
        let far = far(s);
        if let Some(transform) = scene.transform_mut(self.dome) {
            transform.position = at;
        }
        if let Some(shader) = scene.shader_mut(self.dome) {
            shader.uniforms[0][3] = if s > ASHORE { far.max(SEA) } else { far };
            shader.uniforms[1][3] = time % 1024.0;
        }
        let mut fog = Fog::new(WHITE, 0.30 * far, 1.15 * far);
        fog.color = self.white;
        scene.fog = Some(fog);
        // In the closed tubes at both ends it is as dark as they are.
        let out = crate::links::meshkit::smooth(super::MOUTH - 6.0, super::MOUTH + 1.0, s)
            * crate::links::meshkit::smooth(super::SHUT + 5.0, super::SHUT - 1.0, s);
        scene.directional_light.intensity = 3.0 * out;
        if let Some(sky) = &mut scene.hemisphere_light {
            sky.intensity = 0.42 + 0.33 * out;
        }
    }
}
