//! The light that the water throws back on the walls of the bore: a net of bright lines that never lies still,
//! strongest beside the streams.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::super::rail::Rail;
use super::streams::{MANY, angle};
use super::{MOUTH, RIM, WIDE, on_wall};
use crate::interact::kit::Parts;

/// `uv` = (metres to the nearest stream, -). Uniform 0 = (seconds, how much sky there is).
const DAPPLE_WGSL: &str = r"
fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let e = vec2<f32>(0.0, 1.0);
    let low = mix(mix(hash31(i), hash31(i + e.yxx), u.x), mix(hash31(i + e.xyx), hash31(i + e.yyx), u.x), u.y);
    let high = mix(mix(hash31(i + e.xxy), hash31(i + e.yxy), u.x), mix(hash31(i + e.xyy), hash31(i + e.yyy), u.x), u.y);
    return mix(low, high, u.z);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let time = model.custom[0].x;
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let p = in.world_pos * 1.5;
    let bent = noise3(p * 0.6 + vec3<f32>(0.0, time * 0.22, 0.0));
    let a = noise3(p + bent * 1.6 + vec3<f32>(time * 0.30, 0.0, -time * 0.18));
    let b = noise3(p * 1.7 - bent * 1.3 - vec3<f32>(0.0, time * 0.24, time * 0.20));
    let net = pow(1.0 - abs(a - b), 9.0);
    let near = exp(-1.5 * max(in.uv.x - 0.5, 0.0));
    let shown = net * near * smoothstep(32.0, 8.0, far) * (1.0 - model.custom[0].y);
    return vec4<f32>(vec3<f32>(0.80, 1.0, 0.97), 0.46 * shown);
}
";

/// The skin of light on the walls.
pub struct Dapple(Vec<NodeId>);

impl Dapple {
    pub fn new(scene: &mut Scene, rail: &Rail) -> Self {
        const PIECES: u32 = 8;
        let look = ShaderMaterial::from_fragment(DAPPLE_WGSL).additive();
        let long = (RIM - MOUTH) / PIECES as f32;
        let all = (0..PIECES).map(|k| {
            let from = MOUTH + long * k as f32;
            let mut skin = Parts::new();
            skin.sheet(64, (long / 0.5).ceil() as u32, |u, v| {
                let (s, a) = (from + long * v, (1.0 - u) * TAU);
                let off = (0..MANY).map(|n| {
                    let off = (angle(n, s) - a).rem_euclid(TAU);
                    off.min(TAU - off) * WIDE
                });
                let at = on_wall(rail, s, a, 0.012).0;
                (at, [off.fold(9.0, f32::min), 0.0])
            });
            scene.add(
                Mesh::from_shader(Geometry::custom(skin.mesh()), look.clone())
                    .with_name("spiral-dapple")
                    .with_cast_shadow(false)
                    .with_receive_shadow(false)
                    .with_pickable(false),
            )
        });
        Self(all.collect())
    }

    /// At `time`, where one sees so much of the `sky`.
    pub fn show(&self, scene: &mut Scene, sky: f32, time: f32) {
        for node in &self.0 {
            scene.set_visible(*node, sky < 0.99);
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[0] = [time % 512.0, sky, 0.0, 0.0];
            }
        }
    }
}
