//! The jellyfish over the setts, as large as parasols: a milky bell with another one in it, ruffled arms
//! at its heart and threads that hang from its rim. Each draws itself together at its own time, and once
//! more, slowly and with a note, for whoever comes near.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::plan::MIDDLE;
use super::state::ease;
use crate::interact::kit::Parts;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zones::cinema::hash;

/// How many there are.
pub const JELLIES: usize = 6;
/// Where they hang from the middle of the round, how large they are and their colour round the wheel. None
/// is in the way to the first mouth.
const HANG: [(Vec3, f32, f32); JELLIES] = [
    (Vec3::new(4.6, 7.4, -5.2), 1.15, 0.62),
    (Vec3::new(-2.6, 9.6, 2.4), 1.7, 0.90),
    (Vec3::new(7.4, 11.2, 5.6), 1.35, 0.02),
    (Vec3::new(-2.6, 13.4, -9.2), 2.2, 0.66),
    (Vec3::new(-2.0, 3.7, -1.5), 0.7, 0.94),
    (Vec3::new(17.5, 9.0, -13.0), 2.6, 0.05),
];
/// How near one has to come for an answer, beyond the bell itself, and seconds until there is another.
const NEAR: f32 = 1.5;
pub const AGAIN: f32 = 8.0;

/// What each of them says.
pub const SAYS: [&str; JELLIES] = [
    "terminus-jelly-low",
    "terminus-jelly-mid",
    "terminus-jelly-high",
    "terminus-jelly-low",
    "terminus-jelly-high",
    "terminus-jelly-mid",
];

/// Where one is in its own time.
fn phase(k: usize, time: f32) -> f32 {
    let (_, size, _) = HANG[k % JELLIES];
    time * TAU / (5.6 + size * 1.3) + k as f32 * 1.7
}

/// How far one has drawn itself together `since` seconds after somebody came near.
fn answers(since: f32) -> f32 {
    ease(since / 0.9) * (1.0 - ease((since - 1.2) / 2.8))
}

/// Where jellyfish `k` is at `time`: the middle of its rim, and its size.
pub fn at(k: usize, time: f32) -> (Vec3, f32) {
    let (off, size, _) = HANG[k % JELLIES];
    let own = phase(k, time);
    let drifts = Vec3::new(
        (own * 0.23).sin() * 0.9,
        0.35 * (own - 1.1).sin(),
        (own * 0.19).cos() * 0.9,
    );
    (MIDDLE + off + drifts, size)
}

/// Whether somebody whose eyes are at `eye` is near enough to jellyfish `k` for it to notice.
pub fn meets(k: usize, eye: Vec3, time: f32) -> bool {
    let (at, size) = at(k, time);
    eye.distance(at + Vec3::Y * size * 0.2) < NEAR + size
}

/// Uniform 0 = (its colour, how much of it glows), 1 = (seconds, where it is in its own time, how far it
/// has drawn itself together for somebody, how much of it is there). The second coordinate says what a
/// point belongs to: the bell from `0`, the one within from `1`, the arms from `2`, the threads from `3`.
const JELLY_WGSL: &str = r#"
fn squeeze(at: f32) -> f32 {
    let own = 0.5 + 0.5 * sin(model.custom[1].y - at * 1.1);
    return own * own * 0.75 + model.custom[1].z * 0.9;
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let part = floor(v.uv.y);
    let k = fract(v.uv.y);
    let t = model.custom[1].x;
    var p = v.pos;
    if (part < 1.5) {
        let low = 1.0 - k;
        let c = squeeze(low);
        p = vec3<f32>(p.x * (1.0 - 0.20 * c * low * low - 0.05 * c), p.y * (1.0 + 0.13 * c), p.z * (1.0 - 0.20 * c * low * low - 0.05 * c));
    } else {
        // What hangs follows, the end of it last.
        let c = squeeze(0.8 + k * 1.6);
        let own = floor(v.uv.x) * 2.399;
        let far = pow(k, 1.35);
        let wave = sin(t * 0.62 + own - k * 4.2) * 0.17 + sin(t * 0.37 + own * 1.7 - k * 2.1) * 0.13;
        let side = vec3<f32>(cos(own), 0.0, sin(own));
        p = vec3<f32>(p.x * (1.0 - 0.16 * c), p.y * (1.0 - 0.10 * c), p.z * (1.0 - 0.16 * c)) + side * wave * far * (1.0 + 0.5 * (part - 2.0));
    }
    let at = (model.world * vec4<f32>(p, 1.0)).xyz;
    return shown(at, (model.normal_mat * vec4<f32>(unpacked(v.normal_oct), 0.0)).xyz, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let part = floor(in.uv.y);
    let k = fract(in.uv.y);
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let n = normalize(in.world_normal);
    let faces = abs(dot(n, view));
    let hue = model.custom[0].rgb;
    let milk = mix(hue, vec3<f32>(0.80, 0.95, 1.0), 0.55);
    let glow = model.custom[0].w * (1.0 + 0.9 * model.custom[1].z);
    // The moon stands over it all.
    let lit = 0.35 + 0.65 * clamp(n.y * sign(dot(n, view) + 1e-4) * 0.5 + 0.5, 0.0, 1.0);
    var color = milk * lit * 0.34;
    var alpha = 0.0;
    if (part < 0.5) {
        let skin = pow(1.0 - faces, 2.3);
        // Canals from its crown to its rim, soft as everything here.
        let turn = abs(fract(in.uv.x * 16.0) - 0.5) * 2.0;
        let rib = pow(turn, 9.0) * smoothstep(0.02, 0.20, k) * (1.0 - smoothstep(0.55, 0.92, k));
        let spots = smoothstep(0.62, 0.80, noise2(vec2<f32>(in.uv.x * 34.0, k * 11.0))) * smoothstep(0.1, 0.5, k);
        let hem = 1.0 - smoothstep(0.0, 0.055, k);
        color += hue * glow * (rib * 0.55 + hem * 0.75 + skin * 0.34) + milk * spots * 0.05;
        alpha = 0.09 + 0.60 * skin + rib * 0.26 + hem * 0.34 + spots * 0.05;
    } else if (part < 1.5) {
        let skin = pow(1.0 - faces, 1.6);
        color += hue * glow * (0.10 + 0.40 * skin);
        alpha = 0.10 + 0.26 * skin;
    } else if (part < 2.5) {
        let across = abs(fract(in.uv.x) - 0.5) * 2.0;
        let frill = smoothstep(0.55, 1.0, across);
        color = milk * (0.20 + 0.22 * lit) + hue * glow * (0.12 + 0.40 * frill);
        alpha = (0.30 + 0.34 * frill) * (1.0 - smoothstep(0.70, 1.0, k)) * smoothstep(0.0, 0.05, k);
    } else {
        let beads = 0.65 + 0.35 * smoothstep(0.3, 0.9, noise2(vec2<f32>(k * 46.0, floor(in.uv.x) * 7.0)));
        color = (milk * 0.16 + hue * glow * 0.62) * beads;
        alpha = 0.66 * (1.0 - 0.85 * k) * (1.0 - smoothstep(0.86, 1.0, k));
    }
    let lost = clamp((far - scene.fog_params.x) / max(scene.fog_params.y - scene.fog_params.x, 0.1), 0.0, 1.0);
    color = mix(color, scene.fog_color.rgb, lost * 0.85);
    alpha *= model.custom[1].w * smoothstep(0.25, 1.1, far);
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0));
}
"#;

/// The most the second coordinate gets within a part.
const WHOLE: f32 = 0.998;

/// One of them, a metre in radius, its rim at the origin.
fn body() -> Parts {
    let mut parts = Parts::new();
    // The bell within, first: it is behind the other from everywhere.
    parts.sheet(36, 9, |u, v| {
        let (a, up) = (u * TAU, v * FRAC_PI_2);
        let r = up.cos().max(0.0).powf(0.7) * 0.66;
        let y = 0.08 + up.sin() * 0.46;
        (Vec3::new(a.cos() * r, y, a.sin() * r), [u, 1.0 + v * WHOLE])
    });
    for k in 0..4_u32 {
        let turn = k as f32 / 4.0 * TAU + 0.5;
        let (out, side) = (
            Vec3::new(turn.cos(), 0.0, turn.sin()),
            Vec3::new(-turn.sin(), 0.0, turn.cos()),
        );
        let long = 1.55 + 0.5 * hash(k, 51);
        parts.sheet(6, 34, |u, v| {
            let wide = 0.17 * (1.0 - 0.75 * v) * (v * 9.0).min(1.0);
            let x = (u - 0.5) * 2.0;
            // Its edges are far longer than its middle.
            let frill = x * x * (v * 46.0 + x.signum() * 1.3).sin() * 0.075 * (1.0 - 0.5 * v);
            let at = out * (0.13 + 0.05 * (v * 7.0).sin() + frill) + side * (x * wide)
                - Vec3::Y * (v * long - 0.34);
            (at, [k as f32 + 0.001 + u * WHOLE, 2.0 + v * WHOLE])
        });
    }
    for k in 0..26_u32 {
        let turn = (k as f32 + 0.6 * hash(k, 52)) / 26.0 * TAU;
        let long = 1.7 + 2.0 * hash(k, 53);
        let foot = Vec3::new(turn.cos(), 0.0, turn.sin());
        parts.sheet(4, 20, |u, v| {
            let a = -u * TAU;
            let thick = 0.0085 * (1.0 - 0.6 * v);
            let at = foot * (0.96 - 0.22 * v) - Vec3::Y * (0.09 + long * v)
                + Vec3::new(a.cos(), 0.0, a.sin()) * thick;
            (at, [k as f32 + 0.5, 3.0 + v * WHOLE])
        });
    }
    parts.sheet(64, 16, |u, v| {
        let a = u * TAU;
        let low = 1.0 - v;
        // Lappets at the rim, turned in a little.
        let lobes = 1.0 + 0.045 * low.powi(4) * (a * 16.0).cos();
        let up = v * FRAC_PI_2;
        let r = up.cos().max(0.0).powf(0.72) * lobes * (1.0 - 0.09 * low.powi(5));
        let y = up.sin() * 0.70 - 0.12 * low.powi(4) - 0.03 * low.powi(6) * (a * 16.0).cos();
        (Vec3::new(a.cos() * r, y, a.sin() * r), [u, v * WHOLE])
    });
    parts
}

/// All of them.
pub struct Jellies {
    nodes: [(NodeId, usize); JELLIES],
}

impl Jellies {
    /// Hangs them up in `group`.
    pub fn new(scene: &mut Scene, group: NodeId) -> Self {
        let mesh = Geometry::custom(body().mesh());
        let module = format!("{MODULE_WGSL}{COMMON_WGSL}{JELLY_WGSL}");
        let nodes = std::array::from_fn(|k| {
            let (_, size, hue) = HANG[k];
            let mut colour = crate::neon::hue(hue);
            colour[3] = 0.0;
            let skin = ShaderMaterial::new(module.clone())
                .transparent()
                .with_depth_write(false)
                .with_double_sided(true)
                .with_uniform(0, colour);
            let node = scene.add(
                Mesh::from_shader(mesh.clone(), skin)
                    .with_name("water-jelly")
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false)
                    .with_frustum_culled(false),
            );
            scene.graph_mut().set_parent(node, Some(group));
            let mut light = PointLight::new(Vec3::ZERO, 0xffffff, 0.0, 6.0 + 4.0 * size);
            let [r, g, b, _] = colour;
            light.color = [r, g, b].map(|c| 0.25 + 0.75 * c);
            (node, scene.add_point_light(light))
        });
        Self { nodes }
    }

    /// `there` is how much of the water there is, and `touched` how long ago somebody came near each.
    pub fn show(&self, scene: &mut Scene, there: f32, touched: &[f32; JELLIES], time: f32) {
        for (k, (node, light)) in self.nodes.into_iter().enumerate() {
            let (place, size) = at(k, time);
            let own = phase(k, time);
            let shy = answers(touched[k]);
            // It draws back a little, upwards.
            let place = place + Vec3::Y * 0.45 * shy;
            if let Some(light) = scene.point_lights_mut().get_mut(light) {
                light.position = place + Vec3::Y * 0.2 * size;
                light.intensity = there * size * 5.0 * (1.0 + 0.8 * shy);
            }
            if there <= 0.0 {
                continue;
            }
            if let Some(node) = scene.transform_mut(node) {
                node.position = place;
                node.scale = Vec3::splat(size);
                node.rotation = Quat::from_rotation_z(0.12 * (own * 0.31).sin())
                    * Quat::from_rotation_y(own * 0.05 + k as f32 * PI * 0.3);
            }
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][3] = 0.85;
                shader.uniforms[1] = [time, own, shy, there];
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::plan::{HIGH, THROUGH, arch};
    use super::*;

    /// They leave the way to the first mouth free, and there is one to be met beside it.
    #[test]
    fn nobody_swims_through_a_jellyfish_on_the_way_out() {
        let mouth = arch(0) + Vec3::Y * HIGH;
        for k in 0..JELLIES {
            for step in 0..200 {
                let (at, size) = at(k, step as f32 * 1.7);
                let off = at - mouth;
                let on = off.dot(THROUGH[0]).clamp(-5.0, 1.0);
                let far = (off - THROUGH[0] * on).length();
                assert!(far > size + 1.8, "{k} is {far} m from the way out");
            }
        }
    }
}
