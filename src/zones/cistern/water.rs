//! The water on the ceiling: the surface itself, the light it throws on the brick, and all that
//! moves with it.

use relic::core::{Water, WaterSurface, WaveLayer};
use relic::prelude::*;

use super::{BEYOND_X, BEYOND_Z, BOND, HIGH, LOW, SOUTH, Set, WEST};

/// Uniforms: 0 = (level of the water, strength, size of the net, how fast it fades downwards);
/// 1 = colour; 2 = (where the daylight comes down x, z, its
/// spread, how much there is elsewhere); 3 = (fog near, far, repeats
/// of the brick per metre along and up).
const DAPPLE_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
// How far `p` is from a border between cells that drift about: the lines light gathers along.
fn web(p: vec2<f32>, t: f32) -> f32 {
    let i = floor(p);
    var near = 9.0;
    var other = 9.0;
    for (var k = 0; k < 9; k++) {
        let c = i + vec2<f32>(f32(k % 3) - 1.0, f32(k / 3) - 1.0);
        let h = vec2<f32>(hash21(c), hash21(c + 71.7)) * 6.2831853;
        let d = length(p - c - 0.5 - 0.42 * sin(vec2<f32>(t, t * 1.1) + h));
        other = min(other, max(near, d));
        near = min(near, d);
    }
    return other - near;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let below = model.custom[0].x - p.y;
    let away = max(below, 0.0);
    let far = length(p - scene.camera_pos.xyz);
    // Measured along the face itself, in metres, so that no face stretches it.
    let g = in.uv / model.custom[0].z;
    let q = g + 0.22 * sin(g.yx * vec2<f32>(1.9, 2.1) + vec2<f32>(t * 0.7, -t * 0.6))
        + 0.1 * sin(g.yx * vec2<f32>(4.3, 3.7) + vec2<f32>(-t, t * 1.2));
    let wide = web(q, t * 0.8);
    let thin = web(q * 1.7 + vec2<f32>(5.2, -3.1), t * 1.05 + 2.0);
    // Sharp close under the water, loose and soft further off; a line never thins below a pixel.
    let edge = mix(12.0, 6.0, smoothstep(0.0, 2.5, away)) / (1.0 + 0.16 * far);
    let a = exp(-wide * edge);
    let b = exp(-thin * edge * 0.8);
    var net = a * (0.35 + 0.65 * b) + 0.45 * a * b + 0.25 * b * b + 0.06 * exp(-wide * 3.0);
    let swell = 0.5 + 0.5 * sin(g.x * 0.9 + t * 0.35 + 1.3 * sin(g.y * 0.7 - t * 0.25));
    net = mix(net * (0.25 + 0.75 * swell), 0.12, smoothstep(9.0, 24.0, far));
    let day = model.custom[2];
    let r = length(p.xz - day.xy);
    let lit = day.w + exp(-r * r / (day.z * day.z));
    let fall = exp(-away / model.custom[0].w) * mix(0.1, 1.0, smoothstep(-0.12, 0.05, below)) * smoothstep(-1.6, -0.2, below);
    let fog = model.custom[3];
    let haze = clamp((far - fog.x) / max(fog.y - fog.x, 0.1), 0.0, 1.0);
    let albedo = textureSample(tex0, tex_sampler, in.uv * fog.zw).rgb;
    // What gathers in lines is missing between them, but some is scattered everywhere.
    let k = model.custom[0].y * (net + 0.1) * lit * fall * (1.0 - haze);
    return vec4<f32>(model.custom[1].rgb * albedo * k, 1.0);
}
"#;

/// The fog's reach, shared by everything drawn by its own shader.
pub(super) const FOG: (f32, f32) = (5.0, 35.0);

/// The light off the water on brickwork with the albedo map `map`.
pub(super) fn dapple(map: TextureId, strength: f32, reach: f32) -> ShaderMaterial {
    ShaderMaterial::from_fragment(DAPPLE_WGSL)
        .with_uniform(0, [HIGH, strength, 0.3, reach])
        .with_uniform_color_hex(1, 0x9fdcd8, 1.0)
        .with_uniform(2, [super::hall::OCULUS.x, super::hall::OCULUS.y, 6.5, 0.42])
        .with_uniform(3, [FOG.0, FOG.1, 1.0 / BOND.x, 1.0 / BOND.y])
        .with_texture(0, map)
        .additive()
}

/// A copy of `mesh` standing `off` proud of it.
pub(super) fn skin(mesh: &MeshData, off: f32) -> MeshData {
    let mut out = mesh.clone();
    for v in &mut out.vertices {
        for k in 0..3 {
            v.pos[k] += v.normal[k] * off;
        }
    }
    out
}

/// The surface as it is today: still, dark, a little green.
pub(super) fn still() -> WaterSurface {
    WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(0.8, 0.6), 1.9, 0.06).with_strength(0.75),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.5, 0.9), 0.8, 0.05).with_strength(0.5),
        )
        .with_distortion(0.2)
        .with_colors_hex(0x2f6a60, 0x0b2622)
        .with_clarity(0.5)
        .with_shore_softness(0.05)
        .with_reflectivity(0.3)
        .with_roughness(0.02)
        .with_planar_reflection(true)
        .with_resolution_scale(0.5)
        .with_redraw_interval(2)
        .with_max_draw_distance(22.0)
        .with_caustics(0.0)
        .with_shoreline_foam(0.0)
        .with_ripples_sim(true)
}

/// The same water when it was changed every week and lit for the boats.
pub(super) fn clean() -> WaterSurface {
    still()
        .with_colors_hex(0x6fd0c4, 0x1f7f86)
        .with_clarity(1.6)
}

/// Adds the water and returns its node; what it carries hangs on `animate` in the zone.
pub(super) fn build(set: &mut Set<'_, '_>) -> NodeId {
    let (x0, x1) = (WEST - 0.25, BEYOND_X);
    let (z0, z1) = (BEYOND_Z, SOUTH + 0.25);
    const { assert!(LOW < HIGH) };
    let water = set.scene.add_water(
        Water::new(x1 - x0, z1 - z0)
            .with_name("water")
            .with_transform(
                Transform::from_translation(Vec3::new((x0 + x1) * 0.5, HIGH, (z0 + z1) * 0.5))
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
            )
            .with_surface(still()),
    );
    set.scene.set_caustics(Some(
        CausticConfig::new()
            .with_focus(Vec3::new((x0 + x1) * 0.5, LOW, (z0 + z1) * 0.5))
            .with_extent(22.0)
            .with_intensity(0.55)
            .with_dispersion(0.7)
            .with_water_wave_amplitude(0.65)
            .with_absorption_depth_scale(0.45),
    ));
    water
}
