//! The only warm light there is: it stands in the doorway like an evening, and falls through the gap over the
//! water as a line that leads to the door. The wider the leaf stands, the wider the line.

use relic::prelude::*;

use super::OPENING;
use super::state::{LastDoor, smooth};
use crate::interact::spec::Pose3;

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
    let at = to_door(in.world_pos);
    let z = at.z;
    // Small waves lead it a little astray.
    let wave = (noise(vec2<f32>(at.x * 3.0, z * 5.0 - time * 0.35)) - 0.5) * (0.010 + 0.022 * z);
    let x = at.x - 0.006 * z + wave;
    let soft = 0.008 + 0.03 * z;
    let beam = smoothstep(gap.x - soft, gap.x + soft, x) * (1.0 - smoothstep(gap.y - soft, gap.y + soft, x));
    let halo = exp(-abs(x - (gap.x + gap.y) * 0.5) / (0.10 + 0.05 * z + (gap.y - gap.x) * 0.5));
    let crest = noise(vec2<f32>(at.x * 9.0 + time * 0.12, z * 23.0 - time * 0.6)) * 0.6
        + noise(vec2<f32>(at.x * 21.0 - time * 0.2, z * 51.0 - time * 0.9)) * 0.4;
    let glint = 0.25 + 1.3 * smoothstep(0.40, 0.80, crest);
    // At night it reaches the player's feet.
    let fall = exp(-z / mix(8.5, 15.0, model.custom[1].x)) * smoothstep(0.08, 0.2, z) * (1.0 - smoothstep(20.0, 26.0, z));
    let light = (beam * glint + halo * 0.10) * fall * gap.z * mix(0.7, 1.0, model.custom[1].x);
    return vec4<f32>(vec3<f32>(1.0, 0.44, 0.11) * light, 1.0);
}
";

/// Uniforms: 0 = how much of it there is, and of the night; 1 = half the opening's width, and its height.
const GLARE_WGSL: &str = r"
fn hash(p: vec2<f32>) -> f32 {
    let q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}
const DEPTH: f32 = 2.0;
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let bright = model.custom[0].x;
    let night = model.custom[0].y;
    let time = model.custom[0].z;
    // Whoever is near sees that it is no sheet of light but a passage full of it, two metres deep: what they see there is
    // where their look comes to its end, or to one of its sides.
    let eye = to_door(scene.camera_pos.xyz);
    let p = to_door(in.world_pos);
    let ahead = max(eye.z - p.z, 0.05);
    let along = (p - eye) / ahead;
    let half = model.custom[1].xy;
    let slope = max(abs(along), vec3<f32>(1e-4));
    let to_side = (half.x - p.x * sign(along.x)) / slope.x;
    let to_end = select(p.y, half.y - p.y, along.y > 0.0) / slope.y;
    // Its corners are lost in the light.
    let round = exp(-to_side * 3.0) + exp(-to_end * 3.0) + exp(-DEPTH * 3.0);
    let deep = clamp(-log(round) / 3.0, 0.0, DEPTH);
    let near = 1.0 - smoothstep(2.4, 5.5, ahead);
    let at = mix(p, p + along * deep, near);
    // The more lit air one looks through the brighter it is.
    let t = mix(1.0, (1.0 - exp(-deep / 0.7)) / (1.0 - exp(-DEPTH / 0.7)), near);
    // Brightest where the sun of the other room is low.
    let heart = exp(-pow((mix(at.y, 1.0, 0.65 * near) - 1.0) / 0.68, 2.0));
    let day = mix(vec3<f32>(0.80, 0.33, 0.09), vec3<f32>(1.40, 0.83, 0.34), heart);
    let dark = mix(mix(vec3<f32>(1.7, 0.45, 0.07), vec3<f32>(4.2, 1.55, 0.30), heart),
        mix(vec3<f32>(1.5, 0.52, 0.12), vec3<f32>(3.0, 1.35, 0.36), heart), near);
    // It is deepest next to the posts.
    let side = clamp(abs(at.x) / half.x, 0.0, 1.0);
    // The light itself hangs in the air in there, so that it is before one's eyes from wherever one looks in.
    let look = normalize(p - eye);
    let to = vec3<f32>(0.0, 1.2, p.z - 1.3) - eye;
    let off = length(to - look * dot(to, look));
    let glow = exp(-off * off / 0.42) + 0.15 * exp(-off * off / 1.4);
    let calm = mix(day * (1.0 + 0.9 * near), dark, night) * (1.0 - mix(0.6, 0.2, near) * side * side * side)
        * (0.42 + 0.58 * t) + vec3<f32>(2.5, 1.8, 0.98) * glow * near;
    // Dust that hangs in it, at three depths, and hardly moves.
    var motes = 0.0;
    for (var i = 0; i < 3; i++) {
        let far = 0.35 + 0.55 * f32(i);
        let on = (p + along * far).xy * (13.0 - 2.0 * f32(i)) + vec2<f32>(0.11, -0.17) * time * (1.0 + 0.4 * f32(i)) + 7.0 * f32(i);
        let cell = floor(on);
        let spot = vec2<f32>(hash(cell + 1.7), hash(cell + 5.1)) * 0.7 + 0.15;
        let off = length(fract(on) - spot);
        motes += step(0.93, hash(cell)) * pow(smoothstep(0.24, 0.0, off), 2.0) * smoothstep(far - 0.1, far + 0.1, deep);
    }
    let dusty = calm + vec3<f32>(1.5, 1.15, 0.75) * motes * near * mix(0.25, 0.7, night);
    // As it goes it is a flood of light, white at last, and not a veil.
    let c = mix(dusty, vec3<f32>(3.0, 2.3, 1.45), 1.0 - bright);
    let there = pow(bright, 1.7);
    return vec4<f32>(c, there);
}
";

/// What carries a place of the scene into the room of the last door, whose door stands at `door` there; `way_to_door`
/// does the same for a direction.
pub(super) fn to_door(door: &Pose3) -> String {
    let (x, z, at) = (
        door.rotation * Vec3::X,
        door.rotation * Vec3::Z,
        door.position,
    );
    format!(
        "fn way_to_door(way: vec3<f32>) -> vec3<f32> {{
    return vec3<f32>({:?} * way.x + {:?} * way.z, way.y, {:?} * way.x + {:?} * way.z);
}}
fn to_door(at: vec3<f32>) -> vec3<f32> {{ return way_to_door(at - vec3<f32>({:?}, {:?}, {:?})); }}
",
        x.x, x.z, z.x, z.z, at.x, at.y, at.z
    )
}

/// The light in the doorway and the light on the water.
#[derive(Clone, Copy, Debug)]
pub(super) struct Path {
    line: NodeId,
    glare: NodeId,
}

impl Path {
    /// Lays it before the door, which stands at `door` in this scene.
    pub fn new(scene: &mut Scene, door: &Pose3) -> Self {
        let (place, there) = (to_door(door), |off: Vec3| {
            door.position + door.rotation * off
        });
        let line = ShaderMaterial::from_fragment(format!("{place}{PATH_WGSL}"))
            .with_blend_mode(BlendMode::Additive)
            .with_depth_write(false);
        let line = scene.add(
            Mesh::from_shader(PlaneGeometry::new(SIDE * 2.0, REACH), line)
                .with_name("light-path")
                .with_position(there(Vec3::new(0.0, 0.006, REACH * 0.5)))
                .with_rotation(door.rotation)
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false),
        );
        let glare = ShaderMaterial::from_fragment(format!("{place}{GLARE_WGSL}"))
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false);
        // The plane faces its own Y.
        let glare = scene.add(
            Mesh::from_shader(PlaneGeometry::new(OPENING.x, OPENING.y), glare)
                .with_name("door-glare")
                .with_position(there(Vec3::new(0.0, OPENING.y * 0.5, 0.014)))
                .with_rotation(door.rotation * Quat::from_rotation_x(std::f32::consts::FRAC_PI_2))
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
            let bright = 0.55 + 0.75 * smooth(glare) + 1.0 * door.stirs() + 0.8 * door.flood();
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
            sheet.uniforms[0] = [glare, door.night(), time, 0.0];
            sheet.uniforms[1] = [half, OPENING.y, 0.0, 0.0];
        }
    }
}
