//! The clouds to bounce on: a heap of round heads of vapour each, thick enough to throw somebody back,
//! which give under the feet and close again.

use relic::prelude::*;

use super::super::plan::{HOOP, PUFFS, Puff};
use super::super::state::Sky;
use super::hers::{HERS_WGSL, Shine};
use super::sky::MOON;
use super::{hash, hoops, unseen};
use crate::interact::kit::Parts;
use crate::sea::COMMON_WGSL;

/// Heads to a cloud.
const HEADS: usize = 9;

/// Looks through the vapour in steps. Uniform 0 = (the middle of its top, how wide it is), 1 = (how far
/// it is pressed in, of its width, and by whom: across and along; seconds), 2 = (the way to the moon,
/// how much light there is), 3 = (a lamp: where, how strong), 4 = (its colour, how far it
/// has gone); from 5 on the heads:
/// (where, of its width, how large); 14 = (in how many steps, how much of the air of
/// the night lies before it, how thick it is if not as thick as it is wide,
/// how much finer its folds are); 15 = (the nearest of the whale, how much
/// light she gives).
const PUFF_WGSL: &str = r#"
fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash31(i), hash31(i + vec3<f32>(1.0, 0.0, 0.0)), u.x), mix(hash31(i + vec3<f32>(0.0, 1.0, 0.0)), hash31(i + vec3<f32>(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(hash31(i + vec3<f32>(0.0, 0.0, 1.0)), hash31(i + vec3<f32>(1.0, 0.0, 1.0)), u.x), mix(hash31(i + vec3<f32>(0.0, 1.0, 1.0)), hash31(i + vec3<f32>(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
fn body(p: vec3<f32>) -> f32 {
    let press = model.custom[1];
    let off = p.xz - press.yz;
    let q = p + vec3<f32>(0.0, press.x * exp(-dot(off, off) * 2.6), 0.0);
    var d = -1.0;
    for (var k = 5; k < 14; k++) {
        let head = model.custom[k];
        d = max(d, 1.0 - length((q - head.xyz) * vec3<f32>(1.0, 1.12, 1.0)) / head.w);
    }
    return d;
}
fn thick(p: vec3<f32>, fine: bool) -> f32 {
    let b = body(p);
    if (b < -0.30) { return 0.0; }
    let t = model.custom[1].w;
    let q = (p + model.custom[0].xyz) * (1.0 + model.custom[14].w);
    var n = noise3(q * 3.1 + vec3<f32>(0.0, -t * 0.05, t * 0.02)) * 0.62;
    if (fine) { n += noise3(q * 7.7 + vec3<f32>(t * 0.05, -t * 0.09, 0.0)) * 0.27 + noise3(q * 17.0) * 0.11; } else { n += 0.19; }
    // Thin at its edge, and torn there; its foot is lost in the air.
    return clamp((b + (n - 0.52) * 0.86) * 2.7, 0.0, 1.0) * smoothstep(-1.32, -0.92, p.y);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let eye = scene.camera_pos.xyz;
    let way = in.world_pos - eye;
    let far = length(way);
    let d = way / max(far, 0.001);
    // Only the far side of the shape round it is drawn, so that one can stand in it.
    if (dot(in.world_normal, d) < 0.0) { discard; }
    let wide = model.custom[0].w;
    let start = (eye - model.custom[0].xyz) / wide;
    // Where the look enters the round it lies in: `(x / 1.55)^2 + ((y + 0.42) / 0.95)^2 + (z / 1.55)^2 = 1`.
    let k = vec3<f32>(1.0 / 1.55, 1.0 / 0.95, 1.0 / 1.55);
    let o = (start + vec3<f32>(0.0, 0.42, 0.0)) * k;
    let v = d * k;
    let a = dot(v, v);
    let b = dot(o, v);
    let c = dot(o, o) - 1.0;
    let root = b * b - a * c;
    if (root <= 0.0) { discard; }
    let near = max((-b - sqrt(root)) / a, 0.0);
    let end = (-b + sqrt(root)) / a;
    if (end <= near) { discard; }
    let moon = normalize(model.custom[2].xyz);
    let lamp = (model.custom[3].xyz - model.custom[0].xyz) / wide;
    let steps = i32(model.custom[14].x);
    let dense = select(wide, model.custom[14].z, model.custom[14].z > 0.0) * 4.4;
    let step = (end - near) / f32(steps);
    let spot = fract(52.9829189 * fract(dot(in.clip_pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    var left = 1.0;
    let hers = model.custom[15];
    let her = hers.xyz - model.custom[0].xyz;
    let to_her = vec4<f32>(her / max(length(her), 0.01), 1.05 * hers.w / (1.0 + dot(her, her) / 620.0));
    var light = vec3<f32>(0.0);
    let toward = max(dot(d, moon), 0.0);
    for (var i = 0; i < steps; i++) {
        let s = near + (f32(i) + 0.375 + 0.25 * spot) * step;
        let p = start + d * s;
        // Nothing right before the eye.
        let there = thick(p, true) * smoothstep(0.10, 0.42, s * wide / 2.0);
        if (there > 0.004) {
            // How much is between here and the moon, and over it.
            let shade = exp(-(thick(p + moon * 0.13, false) * 1.9 + thick(p + moon * 0.36, false) * 2.6));
            let high = clamp(p.y + 1.05, 0.0, 1.0);
            var here = mix(vec3<f32>(0.018, 0.024, 0.062), vec3<f32>(0.090, 0.112, 0.215), high * high);
            here += vec3<f32>(0.50, 0.58, 0.78) * shade * (0.50 + 1.5 * pow(toward, 6.0)) * model.custom[2].w;
            let off = lamp - p;
            here += vec3<f32>(1.0, 0.56, 0.24) * model.custom[3].w / (1.0 + dot(off, off) * wide * wide * 0.10);
            if (hers.w > 0.0) { here += HERS * to_her.w * (0.30 + 0.70 * clamp(0.5 + 0.8 * dot(p + vec3<f32>(0.0, 0.45, 0.0), to_her.xyz), 0.0, 1.0)); }
            let taken = 1.0 - exp(-there * step * dense);
            light += left * taken * here;
            left *= 1.0 - taken;
            if (left < 0.02) { break; }
        }
    }
    let alpha = 1.0 - left;
    if (alpha < 0.004) { discard; }
    let seen = mix(light / alpha, vec3<f32>(0.066, 0.060, 0.128), model.custom[14].y);
    return vec4<f32>(seen * model.custom[4].rgb, alpha * (1.0 - model.custom[4].w));
}
"#;

/// The clouds, and who presses which of them in.
pub struct Puffs {
    nodes: Vec<NodeId>,
    /// What lies of one of them before a pole that goes down through it.
    sleeves: Vec<(usize, NodeId)>,
}

/// As far as a pole that stands in the vapour, and not to the far side of the round.
fn sleeve(puff: &Puff, index: u32, pole: Vec3, lamp: [f32; 4]) -> Mesh {
    const FAR_SIDE: &str = "if (dot(in.world_normal, d) < 0.0) { discard; }";
    const END: &str = "let end = (-b + sqrt(root)) / a;";
    let mut look = vapour(puff, index)
        .with_uniform(3, lamp)
        .with_double_sided(false);
    look.wgsl = (look.wgsl.replace(FAR_SIDE, ""))
        .replace(END, "let end = min((-b + sqrt(root)) / a, far / wide);")
        .into();
    let mut round = Parts::new();
    let [low, high] = [-1.45, 0.65].map(|up| pole.with_y(puff.at.y + up * puff.radius));
    round.rod(
        low,
        high.with_y(high.y.min(pole.y)),
        hoops::POLE + 0.012,
        10,
    );
    if high.y > pole.y {
        // Round the collar that holds the hoop.
        round.rod(pole - Vec3::Y * 0.44, pole + Vec3::Y * 0.05, 0.13, 10);
    }
    unseen(Geometry::custom(round.mesh()), look, "puff-sleeve")
}

/// The heads of cloud `index`: one broad one to land on and others round it, some lower.
fn heads(index: u32) -> [[f32; 4]; HEADS] {
    std::array::from_fn(|k| {
        let roll = |j: u32| hash(index * 17 + k as u32, 600 + j);
        if k == 0 {
            return [0.0, -0.46, 0.0, 0.56];
        }
        let a = k as f32 * 2.399 + index as f32;
        let out = 0.34 + 0.52 * (k as f32 / HEADS as f32) + 0.12 * roll(1);
        let size = 0.50 - 0.22 * (k as f32 / HEADS as f32) + 0.08 * roll(2);
        [
            a.cos() * out,
            -0.04 - size - 0.20 * roll(3) * out,
            a.sin() * out,
            size,
        ]
    })
}

/// The material of the vapour of `puff`, as number `index`.
pub fn vapour(puff: &Puff, index: u32) -> ShaderMaterial {
    let mut look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{HERS_WGSL}{PUFF_WGSL}"))
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(0, puff.at.extend(puff.radius).to_array())
        .with_uniform(2, MOON.extend(1.0).to_array())
        .with_uniform(4, [1.0, 1.0, 1.0, 0.0]);
    look.uniforms[5..5 + HEADS].copy_from_slice(&heads(index));
    look.uniforms[14][0] = 26.0;
    look
}

/// The round a cloud lies in, of width one.
pub fn round() -> Geometry {
    let mut round = Parts::new();
    round.egg(Vec3::new(1.60, 0.99, 1.60), Vec3::Y * -0.42, Quat::IDENTITY);
    Geometry::custom(round.mesh())
}

impl Puffs {
    /// `lamp` is a light that falls on them: where, and how strong.
    pub fn new(scene: &mut Scene, lamp: (Vec3, f32)) -> Self {
        let round = round();
        let nodes = (PUFFS.iter().enumerate())
            .map(|(k, puff)| {
                let look = vapour(puff, k as u32).with_uniform(3, lamp.0.extend(lamp.1).to_array());
                let mut mesh = unseen(round.clone(), look, "puff");
                mesh.transform =
                    Transform::from_translation(puff.at).with_scale(Vec3::splat(puff.radius));
                scene.add(mesh)
            })
            .collect();
        let poles = hoops::feet().map(|at| at - Vec3::Y * (HOOP + 0.17));
        let sleeves = (PUFFS.iter().enumerate())
            .flat_map(|(k, puff)| poles.map(|pole| (k, puff, pole)))
            .filter(|(_, puff, pole)| (*pole - puff.at).with_y(0.0).length() < puff.radius * 1.55)
            .map(|(k, puff, pole)| {
                let sleeve = sleeve(puff, k as u32, pole, lamp.0.extend(lamp.1).to_array());
                (k, scene.add(sleeve))
            })
            .collect();
        Self { nodes, sleeves }
    }

    pub fn show(&self, scene: &mut Scene, time: f32, sky: &Sky, shine: &Shine) {
        let all = (self.nodes.iter().copied().enumerate()).chain(self.sleeves.iter().copied());
        for (k, node) in all {
            let (puff, sag) = (&PUFFS[k], sky.sag[k]);
            scene.set_visible(node, !sky.wet);
            if let Some(shader) = scene.shader_mut(node) {
                let off = (sky.feet - puff.at) / puff.radius;
                let off = Vec2::new(off.x, off.z).clamp_length_max(0.9);
                shader.uniforms[1] = [sag / puff.radius, off.x, off.y, time];
                shader.uniforms[15] = shine.nearest(puff.at).extend(shine.glow).to_array();
            }
        }
    }
}
