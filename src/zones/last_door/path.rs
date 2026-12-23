//! The only warm light there is: it stands in the doorway like an evening, and falls through the gap over the
//! water as a line that leads to the door. The wider the leaf stands, the wider the line.

use relic::prelude::*;

use super::state::{LastDoor, smooth};
use super::{DOOR, OPENING};

/// How far it reaches, and how far to either side its sheet does.
const REACH: f32 = 26.0;
const SIDE: f32 = 3.4;

/// Uniforms: 0 = the edges of the gap, how bright, and the time.
const PATH_WGSL: &str = r"
fn hash(p: vec2<f32>) -> f32 {
    let q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x);
    let b = mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x);
    return mix(a, b, u.y);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let gap = model.custom[0];
    let time = gap.w;
    let z = in.world_pos.z;
    // Small waves lead it a little astray.
    let wave = (noise(vec2<f32>(in.world_pos.x * 3.0, z * 5.0 - time * 0.35)) - 0.5) * (0.010 + 0.022 * z);
    let x = in.world_pos.x - 0.006 * z + wave;
    let soft = 0.008 + 0.016 * z;
    let beam = smoothstep(gap.x - soft, gap.x + soft, x) * (1.0 - smoothstep(gap.y - soft, gap.y + soft, x));
    let halo = exp(-abs(x - (gap.x + gap.y) * 0.5) / (0.10 + 0.05 * z + (gap.y - gap.x) * 0.5));
    let crest = noise(vec2<f32>(in.world_pos.x * 9.0 + time * 0.12, z * 23.0 - time * 0.6)) * 0.6
        + noise(vec2<f32>(in.world_pos.x * 21.0 - time * 0.2, z * 51.0 - time * 0.9)) * 0.4;
    let glint = 0.45 + 1.1 * smoothstep(0.40, 0.80, crest);
    // At night it reaches the player's feet.
    let fall = exp(-z / mix(8.5, 15.0, model.custom[1].x)) * smoothstep(0.08, 0.2, z) * (1.0 - smoothstep(20.0, 26.0, z));
    let light = (beam * glint + halo * 0.10) * fall * gap.z;
    return vec4<f32>(vec3<f32>(1.0, 0.44, 0.11) * light, 1.0);
}
";

const GLARE_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let bright = model.custom[0].x;
    // Brightest where the sun of the other room is low.
    let up = in.world_pos.y;
    let night = model.custom[0].y;
    let heart = exp(-pow((up - 1.0) / 0.68, 2.0));
    let day = mix(vec3<f32>(0.80, 0.33, 0.09), vec3<f32>(1.40, 0.83, 0.34), heart);
    let dark = mix(vec3<f32>(1.7, 0.45, 0.07), vec3<f32>(4.2, 1.55, 0.30), heart);
    // It is deepest next to the posts.
    let side = clamp(abs(in.world_pos.x) / 0.44, 0.0, 1.0);
    let calm = mix(day, dark, night) * (1.0 - 0.6 * side * side * side);
    // As it goes it is a flood of light, white at last, and not a veil.
    let c = mix(calm, vec3<f32>(3.0, 2.3, 1.45), 1.0 - bright);
    let there = pow(bright, 1.7);
    return vec4<f32>(c, there);
}
";

/// The light in the doorway and the light on the water.
#[derive(Clone, Copy, Debug)]
pub(super) struct Path {
    line: NodeId,
    glare: NodeId,
}

impl Path {
    /// Lays it.
    pub fn new(scene: &mut Scene) -> Self {
        let line = ShaderMaterial::from_fragment(PATH_WGSL)
            .with_blend_mode(BlendMode::Additive)
            .with_depth_write(false);
        let line = scene.add(
            Mesh::from_shader(PlaneGeometry::new(SIDE * 2.0, REACH), line)
                .with_name("light-path")
                .with_position(DOOR + Vec3::new(0.0, 0.006, REACH * 0.5))
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false),
        );
        let glare = ShaderMaterial::from_fragment(GLARE_WGSL)
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false);
        // The plane faces its own Y.
        let glare = scene.add(
            Mesh::from_shader(PlaneGeometry::new(OPENING.x, OPENING.y), glare)
                .with_name("door-glare")
                .with_position(DOOR + Vec3::new(0.0, OPENING.y * 0.5, 0.014))
                .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
                .with_cast_shadow(false)
                .with_pickable(false),
        );
        Self { line, glare }
    }

    /// Draws it as `door` has it at `time`.
    pub fn draw(&self, scene: &mut Scene, door: &LastDoor, time: f32) {
        let half = OPENING.x * 0.5;
        let glare = door.glare();
        // What the leaf leaves free of the opening, seen along the light.
        let edge = (-half + OPENING.x * door.leaf().cos()).clamp(-half, half);
        if let Some(line) = scene.shader_mut(self.line) {
            let bright = 0.55 + 0.75 * smooth(glare) + 0.35 * door.stirs() + 0.8 * door.flood();
            let night = door.night();
            line.uniforms[0] = [
                edge,
                half,
                bright * (1.0 + 0.4 * night) * door.lights(),
                time,
            ];
            line.uniforms[1][0] = night;
        }
        scene.set_visible(self.glare, glare > 0.004);
        if let Some(sheet) = scene.shader_mut(self.glare) {
            // Until the other room is there, nothing behind the door is to be seen through it.
            sheet.depth_write = !door.shows();
            sheet.uniforms[0] = [glare, door.night(), 0.0, 0.0];
        }
    }
}
