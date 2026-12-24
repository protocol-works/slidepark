//! What lies on the river and is not water: the green and the gold that the palms of glass throw on it, the
//! colours of the rose, and the shadow of the whale. Sheets a hand over it from the greenhouse to the rose,
//! one for the light, which is added to what is there, and one for the shadow.

use relic::prelude::*;

use super::course::Way;
use super::rose::HUES;
use crate::links::meshkit::{Batch, smooth};
use crate::sea::COMMON_WGSL;

/// The net that light makes of itself on the ground of a brook.
pub const WEB_WGSL: &str = r#"
fn web(p: vec2<f32>, t: f32) -> f32 {
    let w = p + 0.55 * vec2<f32>(noise2(p * 1.3 + vec2<f32>(t * 0.22, 3.0)), noise2(p * 1.3 + vec2<f32>(9.0, -t * 0.19)));
    let a = 1.0 - abs(noise2(w * 1.1 + vec2<f32>(t * 0.12, 0.0)) * 2.0 - 1.0);
    let b = 1.0 - abs(noise2(w * 1.9 + vec2<f32>(5.0, -t * 0.10)) * 2.0 - 1.0);
    return pow(a, 6.0) * 0.7 + pow(b, 6.0) * 0.5;
}
"#;

/// The shadow. Uniforms: 0 = (where its middle is, how deep it is), 1 = the way she goes in plan.
const SHADOW_WGSL: &str = r#"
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
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let on = in.world_pos.xz;
    let dark = clamp(her(on) * (0.9 + 0.2 * noise2(on * 1.3)), 0.0, 1.0) * model.custom[0].z;
    return vec4<f32>(0.055, 0.030, 0.075, dark);
}
"#;

/// The light. Uniforms: 0 = (how much of the palms there is, how much of the rose, -, seconds), 2 to 7 =
/// the glass of the rose.
const LIGHT_WGSL: &str = r#"
fn hue(r: f32) -> vec3<f32> {
    let k = clamp(r, 0.0, 0.999) * 5.0;
    let i = u32(k);
    return mix(model.custom[2u + i].rgb, model.custom[3u + i].rgb, smoothstep(0.0, 1.0, fract(k)));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = model.custom[0].w;
    let on = in.world_pos.xz;
    // The ripples break it up, and what is left is the net that light makes in a brook.
    let wave = vec2<f32>(noise2(on * 2.3 + vec2<f32>(0.0, -t * 0.9)), noise2(on * 2.3 + vec2<f32>(7.0, -t * 0.8))) - 0.5;
    let at = on + wave * 1.1;
    let net = web(at * 0.9, t);
    var light = vec3<f32>(0.0);
    if (model.custom[0].x > 0.0) {
        let pool = noise2(at * 0.30 + vec2<f32>(t * 0.05, 2.0));
        let glass = mix(vec3<f32>(0.10, 0.46, 0.12), vec3<f32>(1.0, 0.60, 0.14), smoothstep(0.30, 0.70, pool));
        light += glass * (0.03 + 0.55 * net) * model.custom[0].x;
    }
    if (model.custom[0].y > 0.0) {
        // Its colours lie over each other in wide soft bands that go round as slowly as it turns.
        let a = noise2(at * 0.13 + vec2<f32>(t * 0.030, -t * 0.045));
        let b = noise2(at * 0.21 + vec2<f32>(-t * 0.026, -t * 0.060) + 11.0);
        let glass = mix(hue(0.15 + 0.7 * a), hue(0.1 + 0.8 * b), 0.4);
        light += glass * (0.02 + 0.42 * net * smoothstep(0.25, 0.75, b)) * model.custom[0].y;
    }
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let edge = smoothstep(0.0, 1.4, in.uv.y - abs(in.uv.x));
    return vec4<f32>(light * edge * smoothstep(120.0, 30.0, far), 1.0);
}
"#;

/// See the head of the file.
pub struct Sheen {
    lights: Vec<NodeId>,
    shadows: Vec<NodeId>,
}

/// The sheet. `uv` is metres to the right of the middle of the river, and half its width.
fn sheet(way: &Way) -> Vec<MeshData> {
    let mut batch = Batch::new();
    let (from, to) = (way.stops.nave.0 - 20.0, way.stops.rose - 2.0);
    let many = ((to - from) / 2.0) as u32;
    let row = |k: u32| {
        let s = from + (to - from) * k as f32 / many as f32;
        let (at, _, right) = way.water(s);
        let half = way.half(s) + 0.2;
        (at + Vec3::Y * 0.035, right, half)
    };
    for k in 0..many {
        let ((a, ra, wa), (b, rb, wb)) = (row(k), row(k + 1));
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
                [[wa * x, wa], [wa * y, wa], [wb * y, wb], [wb * x, wb]],
                Vec3::Y,
            );
        }
    }
    batch.finish()
}

impl Sheen {
    pub fn new(scene: &mut Scene, way: &Way) -> Self {
        let mut light =
            ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{WEB_WGSL}{LIGHT_WGSL}"))
                .with_uniform(0, [0.0; 4])
                .additive()
                .with_double_sided(true);
        for (k, hex) in HUES.into_iter().enumerate() {
            light = light.with_uniform_color_hex(2 + k, hex, 1.0);
        }
        let shadow = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{SHADOW_WGSL}"))
            .with_uniform(0, [0.0; 4])
            .with_uniform(1, [0.0, 1.0, 0.0, 0.0])
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true);
        let mut lay = |look: ShaderMaterial, name: &str| -> Vec<NodeId> {
            sheet(way)
                .into_iter()
                .map(|mesh| {
                    scene.add(
                        Mesh::from_shader(Geometry::custom(mesh), look.clone())
                            .with_name(name)
                            .with_pickable(false)
                            .with_cast_shadow(false)
                            .with_receive_shadow(false),
                    )
                })
                .collect()
        };
        Self {
            shadows: lay(shadow, "again-shadow"),
            lights: lay(light, "again-sheen"),
        }
    }

    /// For a rider at `s`, with the whale's shadow at `shadow` metres along the river, if it falls on it.
    pub fn show(&self, scene: &mut Scene, way: &Way, (s, time): (f32, f32), shadow: Option<f32>) {
        let stops = &way.stops;
        let palms = smooth(stops.nave.0 - 40.0, stops.nave.0 + 6.0, s)
            * smooth(stops.nave.1 + 14.0, stops.nave.1 - 4.0, s);
        let rose = smooth(stops.wide + 20.0, stops.lift + 70.0, s)
            * smooth(stops.rose - 6.0, stops.rose - 40.0, s);
        for node in &self.lights {
            scene.set_visible(*node, palms + rose > 0.0);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [palms, rose, 0.0, time];
            }
        }
        for node in &self.shadows {
            scene.set_visible(*node, shadow.is_some());
            if let (Some(shader), Some(at)) = (scene.shader_mut(*node), shadow) {
                let (middle, on, _) = way.water(at);
                shader.uniforms[0] = [middle.x, middle.z, 0.72, 0.0];
                shader.uniforms[1] = [on.x, on.z, 0.0, 0.0];
            }
        }
    }
}
