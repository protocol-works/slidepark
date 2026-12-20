//! The daylight that comes down the shaft: the grated eye as it shows through the water, and the
//! dust that rises in the beam.

use relic::prelude::*;

use super::fx::{HEAD_WGSL, add, in_the_water, quad, reach};
use super::geo::{self, hash};
use super::{SPRING, Set, hall};

/// How high the light stands over the floor, and how far it spreads per metre.
pub(super) const HIGH_UP: f32 = SPRING + super::SPAN * 0.5 + 3.0;
const SPREAD: f32 = 0.165;

/// The grated eye as it shows through the moving water, and nothing more: the light under it is
/// the beam's. Uniforms: 1 = light. The node lies in the water.
const EYE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let corner = vec2<f32>(select(-1.0, 1.0, fract(v.uv.x) > 0.25), select(-1.0, 1.0, v.uv.x > 1.0));
    var out: VertOut;
    out.at = corner;
    out.world_pos = model.world[3].xyz + vec3<f32>(corner.x, -0.014, corner.y) * model.custom[0].x;
    out.look = vec4<f32>(model.custom[1].rgb, 1.0);
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let light = in.look.rgb;
    let time = scene.time.x;
    let a = atan2(in.at.y, in.at.x);
    // Bars and weed against the daylight, bent by the ripples.
    let bend = 0.022 * vec2<f32>(
        sin(in.at.y * 11.0 + time * 1.9) + 0.6 * sin(in.at.x * 23.0 - time * 2.7),
        sin(in.at.x * 13.0 - time * 1.6) + 0.6 * sin(in.at.y * 19.0 + time * 2.3));
    let p = in.at + bend;
    let bar = smoothstep(0.16, 0.4, abs(fract(p.x * 3.6 + 0.5) - 0.5) * 2.0);
    let cross_bar = smoothstep(0.02, 0.07, abs(abs(p.y) - 0.48));
    let leaf = smoothstep(0.35, 0.65, noise1(p.x * 7.0 + 3.0) * 0.6 + noise1(p.y * 6.0 + p.x * 4.0) * 0.6 + 0.35 * (1.0 - p.x));
    let round = 1.0 - smoothstep(0.66, 0.96, length(p) + 0.03 * sin(a * 7.0 + time * 2.0));
    let flicker = 0.75 + 0.25 * sin(p.x * 17.0 + p.y * 9.0 + time * 3.1) * sin(p.y * 21.0 - time * 2.2);
    return vec4<f32>(light * round * (0.12 + 0.88 * bar * cross_bar * mix(0.25, 1.0, leaf)) * flicker, 1.0);
}
"#;

/// Dust in the daylight. It goes up, like everything else. Uniforms: 0 = (level of the water,
/// how high the light stands, how wide the beam is per metre, 0); 1 = light.
const DUST_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let corner = vec2<f32>(select(-1.0, 1.0, fract(v.uv.x) > 0.25), select(-1.0, 1.0, v.uv.x > 1.0));
    let level = model.custom[0].x;
    let time = scene.time.x;
    let seed = v.uv.y;
    let y = fract(seed * 7.3 + time * (0.008 + 0.016 * fract(seed * 3.1))) * level;
    let a = v.pos.x + 0.25 * sin(time * 0.21 + seed * 40.0);
    let wide = (model.custom[0].y - y) * model.custom[0].z;
    let sway = vec2<f32>(sin(time * 0.33 + seed * 63.0), cos(time * 0.27 + seed * 51.0)) * 0.09;
    let c = model.world[3].xyz + vec3<f32>(cos(a) * v.pos.z * wide + sway.x, y, sin(a) * v.pos.z * wide + sway.y);
    var out: VertOut;
    out.world_pos = drop(c, vec3<f32>(0.0, 1e-4, 0.0), 0.0022 + 0.003 * fract(seed * 17.0), corner);
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.at = corner;
    let twinkle = 0.55 + 0.45 * sin(time * (0.8 + 2.0 * fract(seed * 9.0)) + seed * 90.0);
    let ends = smoothstep(0.0, 0.5, y) * smoothstep(level, level - 0.3, y);
    out.look = vec4<f32>(model.custom[1].rgb * twinkle * ends, 1.0);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let soft = exp(-3.5 * dot(in.at, in.at)) * step(length(in.at), 1.0);
    return vec4<f32>(in.look.rgb * soft, 1.0);
}
"#;

fn shader(body: &str) -> ShaderMaterial {
    ShaderMaterial::new(format!("{HEAD_WGSL}{body}"))
        .additive()
        .with_double_sided(true)
}

/// The eye in the vault as it shows through the water.
pub(super) fn eye(set: &mut Set<'_, '_>) -> NodeId {
    let mut mesh = geo::empty();
    quad(&mut mesh, [Vec3::ZERO; 2], 0.0);
    in_the_water(
        set,
        mesh,
        shader(EYE_WGSL),
        hall::OCULUS,
        hall::EYE,
        [1.05, 1.36, 1.4],
        "eye",
    )
}

/// Dust in the beam.
pub(super) fn dust(set: &mut Set<'_, '_>) -> NodeId {
    let mut mesh = geo::empty();
    for k in 0..190 {
        let way = Vec3::new(
            hash(k * 2 + 6100) * std::f32::consts::TAU,
            0.0,
            0.92 * hash(k * 2 + 6101).sqrt(),
        );
        quad(&mut mesh, [way; 2], hash(k + 6600));
    }
    reach(&mut mesh, Vec3::new(1.6, 5.2, 1.6));
    let shader = shader(DUST_WGSL).with_uniform(0, [4.0, HIGH_UP, SPREAD, 0.0]);
    let node = add(set, mesh, shader, [0.75, 0.95, 0.95], "dust");
    if let Some(t) = set.scene.transform_mut(node) {
        t.position = Vec3::new(hall::OCULUS.x, 0.0, hall::OCULUS.y);
    }
    node
}
