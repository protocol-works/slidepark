//! What lies on the river and is not water: the green and the gold that the palms of glass throw on it, the
//! shadow of the whale, and the colours of the rose. One sheet a hand over it, from the greenhouse to the
//! rose.

use relic::prelude::*;

use super::course::Way;
use super::rose::HUES;
use crate::links::meshkit::{Batch, smooth};
use crate::sea::COMMON_WGSL;

/// Uniforms: 0 = (where the middle of the shadow is, how deep it is, seconds), 1 = (the way she goes in
/// plan, how much of the palms there is, how much of the rose), 2 to 7 = the glass of the rose. `uv` is
/// metres to the right of the middle of the river, and metres along it.
const SHEEN_WGSL: &str = r#"
fn her(at: vec2<f32>) -> f32 {
    let off = at - model.custom[0].xy;
    let on = model.custom[1].xy;
    // From her nose, at -1, to her tail, in halves of her length.
    let p = vec2<f32>(-dot(off, on), dot(off, vec2<f32>(-on.y, on.x))) / 38.0;
    let k = clamp((p.x + 0.95) / 1.7, 0.0, 1.0);
    let thick = 0.19 * pow(sin(3.14159 * pow(k, 0.62)), 0.75) + 0.012;
    let body = smoothstep(0.09, -0.06, abs(p.y) - thick) * smoothstep(-1.05, -0.88, p.x) * smoothstep(0.95, 0.75, p.x);
    let q = vec2<f32>(p.x - 0.84, abs(p.y));
    let flukes = smoothstep(0.08, -0.05, abs(q.y - (q.x + 0.05) * 1.1) - 0.05) * smoothstep(-0.12, 0.0, q.x) * smoothstep(0.24, 0.12, q.x);
    let f = vec2<f32>(p.x + 0.34, abs(p.y) - 0.14);
    let fin = smoothstep(0.08, -0.05, abs(f.x - f.y * 0.75) - 0.06) * smoothstep(-0.06, 0.04, f.y) * smoothstep(0.42, 0.26, f.y);
    return max(body, max(flukes, fin));
}
// One fan of a palm: its fingers, seen from above.
fn frond(p: vec2<f32>, turn: f32) -> f32 {
    let r = length(p);
    let a = atan2(p.y, p.x) + turn;
    let fingers = abs(fract(a * 1.7507) - 0.5) * 2.0;
    return smoothstep(0.62, 0.30, fingers * (0.7 + 0.5 * r)) * smoothstep(1.0, 0.75, r) * smoothstep(0.06, 0.2, r);
}
fn hue(r: f32) -> vec3<f32> {
    let k = clamp(r, 0.0, 0.999) * 5.0;
    let i = u32(k);
    return mix(model.custom[2u + i].rgb, model.custom[3u + i].rgb, smoothstep(0.0, 1.0, fract(k)));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = model.custom[0].w;
    let wave = (vec2<f32>(noise2(in.uv * 1.7 + vec2<f32>(0.0, -t * 0.9)), noise2(in.uv * 1.7 + vec2<f32>(7.0, -t * 0.8))) - 0.5) * 0.7;
    let at = in.uv + wave;
    // Straight light is added, and a shadow is taken away: so much of either.
    var light = vec3<f32>(0.0);
    var there = 0.0;
    if (model.custom[1].z > 0.0) {
        let cell = floor(at / 3.4);
        for (var y = -1; y <= 1; y++) {
            for (var x = -1; x <= 1; x++) {
                let c = cell + vec2<f32>(f32(x), f32(y));
                let h = hash22(c);
                let leaf = frond((at / 3.4 - c - h) * 0.95, h.x * 6.28 + 0.05 * sin(t * 0.5 + h.y * 6.0));
                let glass = mix(vec3<f32>(0.10, 0.62, 0.22), vec3<f32>(1.0, 0.66, 0.12), smoothstep(0.35, 0.65, h.y));
                light += glass * leaf * 0.75 * model.custom[1].z;
                there = max(there, leaf * 0.62 * model.custom[1].z);
            }
        }
    }
    if (model.custom[1].w > 0.0) {
        // Petals of light, row upon row, and all of them in slow movement towards one.
        let q = vec2<f32>(at.x * 0.42, (at.y + t * 0.55) * 0.20);
        let row = floor(q.y);
        let p = vec2<f32>(q.x + 0.5 * (row - 2.0 * floor(row * 0.5)), q.y);
        let id = vec2<f32>(floor(p.x), row);
        let f = abs(fract(p) - 0.5) * 2.0;
        let petal = smoothstep(1.0, 0.45, f.x + f.y * f.y);
        let far = smoothstep(5.8, 3.0, abs(in.uv.x));
        light += hue(0.12 + 0.76 * hash21(id + 3.0)) * petal * 1.15 * model.custom[1].w;
        there = max(there, petal * 0.40 * far * model.custom[1].w);
    }
    let dark = clamp(her(in.world_pos.xz) * (0.9 + 0.2 * noise2(at * 1.3)), 0.0, 1.0) * model.custom[0].z;
    let all = clamp(there * (1.0 - dark) + dark, 0.0, 1.0);
    let color = (light * (1.0 - dark) * there + vec3<f32>(0.055, 0.030, 0.075) * dark) / max(all, 0.001);
    return vec4<f32>(color, all);
}
"#;

/// See the head of the file.
pub struct Sheen {
    sheets: Vec<NodeId>,
}

fn sheet(way: &Way) -> Vec<MeshData> {
    let mut batch = Batch::new();
    let (from, to) = (way.stops.nave.0 - 20.0, way.stops.rose - 2.0);
    let many = ((to - from) / 2.0) as u32;
    let row = |k: u32| {
        let s = from + (to - from) * k as f32 / many as f32;
        let (at, _, right) = way.water(s);
        let half = way.half(s) + 0.2;
        (at + Vec3::Y * 0.035, right, half, s)
    };
    for k in 0..many {
        let ((a, ra, wa, u), (b, rb, wb, v)) = (row(k), row(k + 1));
        // In four, so that nothing is skewed where it bends.
        for part in 0..4 {
            let (x, y) = (part as f32 * 0.5 - 1.0, part as f32 * 0.5 - 0.5);
            batch.quad(
                [
                    a + ra * (wa * x),
                    a + ra * (wa * y),
                    b + rb * (wb * y),
                    b + rb * (wb * x),
                ],
                [[wa * x, u], [wa * y, u], [wb * y, v], [wb * x, v]],
                Vec3::Y,
            );
        }
    }
    batch.finish()
}

impl Sheen {
    pub fn new(scene: &mut Scene, way: &Way) -> Self {
        let mut look = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHEEN_WGSL}"))
            .with_uniform(0, [0.0; 4])
            .with_uniform(1, [0.0, 1.0, 0.0, 0.0])
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true);
        for (k, hex) in HUES.into_iter().enumerate() {
            look = look.with_uniform_color_hex(2 + k, hex, 1.0);
        }
        let sheets = sheet(way)
            .into_iter()
            .map(|mesh| {
                scene.add(
                    Mesh::from_shader(Geometry::custom(mesh), look.clone())
                        .with_name("again-sheen")
                        .with_pickable(false)
                        .with_cast_shadow(false)
                        .with_receive_shadow(false),
                )
            })
            .collect();
        Self { sheets }
    }

    /// For a rider at `s`, with the whale's shadow at `shadow` metres along the river, if it falls on it.
    pub fn show(&self, scene: &mut Scene, way: &Way, (s, time): (f32, f32), shadow: Option<f32>) {
        let stops = &way.stops;
        let palms = smooth(stops.nave.0 - 40.0, stops.nave.0 + 6.0, s)
            * smooth(stops.nave.1 + 14.0, stops.nave.1 - 4.0, s);
        let rose = smooth(stops.wide + 40.0, stops.lift + 70.0, s);
        for node in &self.sheets {
            let Some(shader) = scene.shader_mut(*node) else {
                continue;
            };
            let (middle, on, _) = way.water(shadow.unwrap_or(s));
            let deep = if shadow.is_some() { 0.72 } else { 0.0 };
            shader.uniforms[0] = [middle.x, middle.z, deep, time];
            shader.uniforms[1] = [on.x, on.z, palms, rose];
        }
    }
}
