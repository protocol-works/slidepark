//! Terminus under water, as whoever has the diamond on sees it the first time: the same setts at the
//! bottom of a sea at night. Far over the arches is its surface, with the moon in it, and broad soft
//! shafts come down from there. What is further off than the railing is lost in teal.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::plan::MIDDLE;
use super::set::Set;
use super::{plan, shelter};
use crate::interact::kit::Parts;
use crate::sea::COMMON_WGSL;

/// How high over the setts the surface is, and how far the water is drawn.
const DEEP: f32 = 23.0;
const FAR: f32 = 78.0;
/// Where the moon is, as one sees it from down here.
const MOON: Vec3 = Vec3::new(-0.40, 0.88, -0.26);
/// The colour of the water far off, linear light, and from where to where things are lost in it.
const HAZE: [f32; 3] = [0.0042, 0.034, 0.046];
const LOST: (f32, f32) = (1.5, 40.0);
/// The shafts: where they come down on the setts, from the middle, and how wide they are there. They lean
/// towards the arches, and none of them gets as far as those.
const SHAFTS: [(f32, f32, f32); 6] = [
    (-2.6, -1.8, 1.7),
    (-1.0, 4.6, 1.2),
    (3.6, -5.4, 2.1),
    (-3.9, 6.3, 1.0),
    (6.4, 2.6, 1.4),
    (2.4, 1.2, 0.9),
];
/// How much of their light the lamps keep.
const DIMMED: f32 = 0.42;

/// What is all round and overhead. Uniform 0 = (towards the moon, how high the surface is), 1 = (the
/// colour far off, seconds), 2 = (how much of it there is, 0, 0, 0).
const WATER_WGSL: &str = r#"
fn swell(p: vec2<f32>, t: f32) -> f32 {
    return noise2(p * 0.16 + vec2<f32>(t * 0.05, t * 0.03)) * 1.1
        + noise2(p * 0.43 + vec2<f32>(-t * 0.08, t * 0.06)) * 0.46
        + noise2(p * 1.15 + vec2<f32>(t * 0.13, -t * 0.11)) * 0.17;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let eye = scene.camera_pos.xyz;
    let dir = normalize(in.world_pos - eye);
    let moon = normalize(model.custom[0].xyz);
    let haze = model.custom[1].rgb;
    let t = model.custom[1].w;
    // Down there it is darker, and nothing stands on the ground.
    let below = mix(haze, haze * vec3<f32>(0.10, 0.20, 0.32), smoothstep(0.03, -0.55, dir.y));
    var color = below;
    if (dir.y > 0.012) {
        let far = (model.custom[0].w - eye.y) / dir.y;
        let at = eye.xz + dir.xz * far;
        // Ripples too small to be seen from here are left out.
        let e = max(0.18, far * 0.012);
        let h = swell(at, t);
        let slope = vec2<f32>(swell(at + vec2<f32>(e, 0.0), t) - h, swell(at + vec2<f32>(0.0, e), t) - h) / e;
        let n = normalize(vec3<f32>(-slope.x * 0.42, 1.0, -slope.y * 0.42));
        // Within the window one sees the night, beyond it only the sea once more.
        let up = dot(dir, n);
        let window = smoothstep(0.60, 0.76, up);
        let bent = normalize(dir + (n - vec3<f32>(0.0, 1.0, 0.0)) * 0.62);
        let off = max(dot(bent, moon), 0.0);
        let disc = pow(smoothstep(0.9800, 0.9975, off), 2.2);
        let glow = pow(off, 34.0) * 0.55 + pow(off, 7.0) * 0.13;
        let night = vec3<f32>(0.012, 0.085, 0.115) * (0.55 + 0.9 * up) + vec3<f32>(0.50, 0.86, 0.92) * glow;
        let mirror = haze * (1.25 + 1.7 * clamp(slope.x + slope.y, -0.5, 1.0));
        // Bright threads where a swell gathers the light.
        let crest = pow(clamp(1.0 - abs(noise2(at * 0.62 + slope * 1.4 + t * 0.07) * 2.0 - 1.0), 0.0, 1.0), 4.0) * smoothstep(0.62, 1.12, h);
        var top = mix(mirror, night, window);
        top += vec3<f32>(0.22, 0.60, 0.64) * crest * (0.06 + 0.42 * glow + 0.10 * window);
        top += vec3<f32>(1.0, 1.02, 0.94) * disc * 0.80;
        color = mix(below, top, exp(-max(far - 14.0, 0.0) / 24.0));
    }
    return vec4<f32>(color, 1.0);
}
"#;

/// A shaft of light, soft at its sides and at both ends. Uniform 0 = (its colour, how bright), 1 =
/// (seconds, 0, 0, 0).
const SHAFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let edge = abs(dot(normalize(in.world_normal), to_eye / max(far, 0.01)));
    let t = model.custom[1].x;
    let own = floor(in.uv.x);
    let up = in.uv.y;
    // It comes and goes with the swell, each at its own time.
    let slow = 0.55 + 0.45 * sin(t * (0.16 + own * 0.021) + own * 2.3);
    let motes = 0.8 + 0.4 * noise2(vec2<f32>(fract(in.uv.x) * 9.0, up * 5.0 - t * 0.05 + own));
    let soft = pow(edge, 2.6) * smoothstep(0.0, 0.34, up) * (0.30 + 0.70 * up) * (1.0 - smoothstep(0.86, 1.0, up));
    let near = smoothstep(1.0, 5.0, far) * exp(-far * 0.026);
    return vec4<f32>(model.custom[0].rgb * model.custom[0].w * soft * slow * motes * near, 1.0);
}
"#;

/// The bloom of a lamp in murky water. Uniform 0 = how bright.
const HALO_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let faces = max(dot(normalize(in.world_normal), to_eye / max(far, 0.01)), 0.0);
    // How far from the flame one looks past it: it is brightest there, and gone well before the edge.
    let past = sqrt(max(1.0 - faces * faces, 0.0));
    let glow = (0.55 * exp(-past * 9.0) + 0.20 * exp(-past * 3.2)) * (1.0 - smoothstep(0.45, 1.0, past));
    return vec4<f32>(vec3<f32>(1.0, 0.62, 0.30) * glow * model.custom[0].x * exp(-far * 0.035), 1.0);
}
"#;

/// The water, and the light of the place as it was before.
pub struct Depths {
    group: NodeId,
    dome: NodeId,
    shafts: NodeId,
    halos: NodeId,
    fog: Option<Fog>,
}

/// A shaft from the surface down to `foot`, the `k`th.
fn shaft(parts: &mut Parts, k: usize, foot: Vec3, wide: f32) {
    let up = MOON.normalize();
    let long = (DEEP + 1.0) / up.y;
    let right = up.cross(Vec3::X).normalize_or(Vec3::Z);
    let ahead = right.cross(up);
    parts.sheet(28, 10, |u, v| {
        let a = u * TAU;
        let r = wide * (1.0 - 0.38 * v);
        let at = foot + up * (long * v - 0.5) + (right * a.cos() + ahead * a.sin()) * r;
        (at, [k as f32 + u * 0.999, v])
    });
}

impl Depths {
    /// `lantern` is where the flame of the landing's lantern is.
    pub fn new(set: &mut Set<'_>, lantern: Vec3) -> Self {
        let scene = &mut *set.scene;
        let fog = scene.fog;
        let group = scene.add_group("water-place", Transform::default());
        let mut put = |parts: Parts, shader: ShaderMaterial, name: &str| {
            let node = scene.add(
                Mesh::from_shader(Geometry::custom(parts.mesh()), shader)
                    .with_name(name)
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            );
            scene.graph_mut().set_parent(node, Some(group));
            node
        };
        let mut ball = Parts::new();
        ball.sheet(36, 18, |u, v| {
            let (a, b) = (u * TAU, (v * 2.0 - 1.0) * FRAC_PI_2);
            let way = Vec3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
            (MIDDLE + way * FAR, [u, v])
        });
        let water = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WATER_WGSL}"))
            .with_uniform(0, MOON.extend(DEEP).to_array())
            .with_double_sided(true);
        let dome = put(ball, water, "water-dome");
        let mut beams = Parts::new();
        for (k, (x, z, wide)) in SHAFTS.into_iter().enumerate() {
            shaft(&mut beams, k, MIDDLE + Vec3::new(x, 0.0, z), wide);
        }
        let light = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHAFT_WGSL}"))
            .with_uniform(0, [0.20, 0.62, 0.66, 0.0])
            .additive()
            .with_depth_write(false)
            .with_double_sided(true);
        let shafts = put(beams, light, "water-shafts");
        let mut blooms = Parts::new();
        for (at, size) in [(shelter::LAMP - Vec3::Y * 0.09, 1.0), (lantern, 1.25)] {
            blooms.sheet(24, 14, |u, v| {
                let (a, b) = (-u * TAU, (v * 2.0 - 1.0) * FRAC_PI_2);
                let way = Vec3::new(a.cos() * b.cos(), b.sin(), a.sin() * b.cos());
                (at + way * size, [u, v])
            });
        }
        let bloom = ShaderMaterial::from_fragment(HALO_WGSL)
            .additive()
            .with_depth_write(false);
        let halos = put(blooms, bloom, "water-halos");
        scene.set_visible(group, false);
        Self {
            group,
            dome,
            shafts,
            halos,
            fog,
        }
    }

    /// How much of their light the lamps have, where `there` is how much of the water there is.
    pub fn dims(there: f32) -> f32 {
        1.0 - (1.0 - DIMMED) * there
    }

    /// Lets it be there, or not, after everything else has been lit.
    pub fn show(&self, scene: &mut Scene, there: f32, time: f32) {
        scene.set_visible(self.group, there > 0.0);
        if there <= 0.0 {
            if let (Some(fog), Some(was)) = (&mut scene.fog, &self.fog) {
                (fog.near, fog.far) = (was.near, was.far);
            }
            return;
        }
        if let Some(shader) = scene.shader_mut(self.dome) {
            shader.uniforms[1] = [HAZE[0], HAZE[1], HAZE[2], time];
        }
        if let Some(shader) = scene.shader_mut(self.shafts) {
            shader.uniforms[0][3] = 0.36 * there;
            shader.uniforms[1][0] = time;
        }
        if let Some(shader) = scene.shader_mut(self.halos) {
            shader.uniforms[0][0] = 0.85 * there;
        }
        if let Some(fog) = &mut scene.fog {
            (fog.color, fog.near, fog.far) = (HAZE, LOST.0, LOST.1);
        }
        let moon = &mut scene.directional_light;
        moon.color = [0.42, 0.90, 1.0];
        moon.intensity = 0.42;
        moon.direction = MOON.normalize();
        if let Some(sky) = &mut scene.hemisphere_light {
            sky.sky_color = [0.10, 0.42, 0.50];
            sky.ground_color = [0.02, 0.10, 0.13];
            sky.intensity *= 0.85;
        }
        scene.environment_intensity *= 0.5;
    }
}

/// How far a swimmer at `eye` is from what the sea carries through the first mouth: things that part
/// round them close again where the way is narrow.
pub fn parts(at: Vec3, eye: Vec3, share: f32) -> Vec3 {
    let off = at - eye;
    let far = off.length();
    let near = (1.0 - far / 2.6).clamp(0.0, 1.0);
    let mouth = (at.distance(plan::arch(0) + Vec3::Y * plan::HIGH) / 2.2).clamp(0.0, 1.0);
    off.normalize_or(Vec3::Y) * (near * near * (3.0 - 2.0 * near) * 1.35 * share * mouth)
}
