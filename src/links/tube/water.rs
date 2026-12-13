//! The water in the bottom of the tube: a shallow stream that mirrors the wall above it and the
//! bright tube ahead, wakes standing behind every joint, and a wet film a little way up both
//! walls.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::rail::Rail;
use super::parts::{frame, outward};

/// Half the arc of the bottom the stream covers, and the arc the wet film reaches, in radians.
const STREAM: f32 = 0.52;
const FILM: f32 = 0.95;

/// `uv` is metres across the tube from the bottom line and metres along it.
///
/// Uniforms: 0 = direction to the sun; 1 = sunlight colour; 2 = wall colour, `a` = how open
/// the tube is to the sky; 3 = (section length, stream half width, 0, 0).
const WATER_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let x = in.uv.x;
    let s = in.uv.y;
    let step = model.custom[3].x;
    let half = model.custom[3].y;
    let open = model.custom[2].a;
    let t = scene.time.x;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let dist = length(scene.camera_pos.xyz - in.world_pos);

    // The stream's banks wander a little, and it is deepest down the middle.
    let bank = half * (1.0 + 0.07 * sin(s * 1.9) + 0.05 * sin(s * 4.7 + 1.3));
    let stream = smoothstep(bank, bank - 0.035, abs(x));
    let depth = clamp(1.0 - abs(x) / bank, 0.0, 1.0);

    // Ripples carried along by the flow, calmer far away where they would only shimmer. The
    // whole stream moves at one speed: a faster middle would shear the pattern into streaks.
    let run = t * 1.6;
    let a = textureSample(tex0, tex_sampler, vec2<f32>(x * 0.8, s * 1.3 - run * 0.5)).xy;
    let b = textureSample(tex0, tex_sampler, vec2<f32>(x * 1.7 + 0.37, s * 2.9 - run * 0.83)).xy;
    var tilt = (a + b - vec2<f32>(1.0)) * 0.36;
    // A wake stands behind every joint: chevrons that fade downstream.
    let past = fract(s / step) * step;
    let wake = exp(-past * 2.2) * smoothstep(0.0, 0.1, past) * (0.5 + 0.5 * a.x);
    let phase = past * 11.0 - abs(x) * 9.0 + b.y * 2.5;
    tilt += vec2<f32>(-sign(x) * 0.2, 0.3) * cos(phase) * wake;
    tilt = tilt / (1.0 + dist * 0.06);

    let up = normalize(in.world_normal);
    let along = normalize(cross(up, cross(view, up)));
    let across = cross(up, along);
    let n = normalize(up + across * tilt.x + along * tilt.y);
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    let r = reflect(-view, n);

    // What the water mirrors. In a closed tube: the wall overhead, glowing on its sunward side,
    // and at a glancing angle the bright length of tube ahead. In a flume: the evening sky.
    let sun = normalize(model.custom[0].xyz);
    let warm = model.custom[1].rgb;
    let wall = model.custom[2].rgb;
    let toward = max(dot(r, sun), 0.0);
    let side = clamp(dot(normalize(vec3<f32>(r.x, max(r.y, 0.0), r.z) + vec3<f32>(0.0, 1e-3, 0.0)), sun) * 0.5 + 0.5, 0.0, 1.0);
    let glancing = pow(clamp(1.0 - r.y, 0.0, 1.0), 5.0);
    let far = smoothstep(2.0, 9.0, dist);
    let tube = wall * (0.04 + 0.34 * side * side) + (wall * 0.5 + warm * 0.3) * glancing * (0.35 + 0.65 * far);
    // The sky: deep overhead, peach at the horizon, broken by cloud; and the flume's own walls
    // wherever the mirrored ray leaves sideways rather than upwards.
    let cloud = textureSample(tex0, tex_sampler, r.xz / (0.45 + max(r.y, 0.0)) * 0.35 + vec2<f32>(0.3, 0.7)).x;
    let horizon = clamp(1.0 - r.y * 1.6, 0.0, 1.0);
    var sky = mix(vec3<f32>(0.26, 0.33, 0.56), vec3<f32>(1.0, 0.66, 0.5), horizon * horizon);
    sky = sky * (0.78 + 0.4 * smoothstep(0.35, 0.75, cloud)) * (0.85 + 0.8 * pow(toward, 3.0))
        + warm * (pow(toward, 600.0) * 18.0 + pow(toward, 60.0) * 0.7);
    let sideways = abs(dot(r, across)) / max(r.y, 0.03);
    let banks = smoothstep(0.55, 1.1, sideways + abs(x) * 0.5);
    let flume = mix(sky, wall * (0.12 + 0.5 * side), banks);
    // Ripples tip the mirror towards and away from the eye, which reads as moving light.
    let env = mix(tube, flume, open) * clamp(1.0 + tilt.y * 2.2, 0.5, 1.6);

    // The body of the water darkens what lies under it; the film on the walls only wets it.
    let body = wall * mix(0.05, 0.015, depth);
    // A little froth where the water tumbles over a joint.
    let froth = textureSample(tex0, tex_sampler, vec2<f32>(x * 3.1, s * 2.3 - run * 0.9)).x;
    let foam = smoothstep(0.7, 0.95, froth) * wake * 0.35 * stream;
    let water_alpha = mix(0.72 + 0.23 * depth, 1.0, fresnel);
    let water = body * (1.0 - fresnel) + env * fresnel + vec3<f32>(0.75, 0.78, 0.74) * foam;

    let reach = model.custom[3].z;
    let streak = textureSample(tex0, tex_sampler, vec2<f32>(s * 0.31, x * 0.4)).x;
    let wet = smoothstep(reach, reach * 0.62, abs(x) + (streak - 0.5) * 0.16);
    let film_alpha = wet * (0.34 + fresnel * 0.2);
    let film = wall * 0.04 + env * fresnel * 0.25;

    let color = mix(film, water, stream);
    let alpha = mix(film_alpha, water_alpha, stream);
    return vec4<f32>(color, clamp(alpha, 0.0, 1.0));
}
"#;

/// A tiling ripple normal map.
fn ripples() -> Texture2D {
    const SIZE: usize = 256;
    let mut rgba = Vec::with_capacity(SIZE * SIZE * 4);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (u, v) = (x as f32 / SIZE as f32 * TAU, y as f32 / SIZE as f32 * TAU);
            // Sums of whole-period waves tile exactly.
            let h = (u * 3.0 + (v * 2.0).sin() * 1.3).sin() * 0.3
                + (v * 5.0 + (u * 2.0).cos() * 1.7).sin() * 0.25
                + (u * 7.0 - v * 4.0 + (v * 3.0).sin()).sin() * 0.2
                + (u * 13.0 + v * 9.0).sin() * 0.13
                + (u * 21.0 - v * 17.0 + (u * 5.0).sin() * 2.0).sin() * 0.12;
            let g = ((h * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0) as u8;
            rgba.extend_from_slice(&[g, g, g, 255]);
        }
    }
    let height = Texture2D::from_linear_rgba8(SIZE as u32, SIZE as u32, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear);
    crate::assets::normal::normal_from_height(&height, 2.0)
}

/// The surface between `from` and `to`: flat across the stream, then up the wall as a film.
fn surface(rail: &Rail, from: f32, to: f32, radius: f32) -> MeshData {
    const ACROSS: u32 = 14;
    let rings = (((to - from) / 0.3).ceil() as u32).clamp(1, 400);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=rings {
        let s = from + (to - from) * (i as f32 / rings as f32);
        let (center, right, up) = frame(rail, s);
        for k in 0..=ACROSS {
            let phi = (k as f32 / ACROSS as f32 * 2.0 - 1.0) * FILM;
            let out = outward(right, up, phi);
            // Level across the stream, a few millimetres off the wall above it.
            let lift = 0.005 + (phi.cos() - STREAM.cos()).max(0.0) * radius * 0.8;
            let p = center + out * (radius - lift);
            let n = if phi.abs() < STREAM { up } else { -out };
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [phi * radius, s]));
        }
    }
    let stride = (ACROSS + 1) as u16;
    for i in 0..rings as u16 {
        for k in 0..ACROSS as u16 {
            let (a, b) = (i * stride + k, i * stride + k + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// What the shader needs to know about the tube.
pub(super) struct WaterLook {
    pub radius: f32,
    pub section_len: f32,
    pub sun_dir: Vec3,
    /// Sunlight, linear.
    pub warm: [f32; 3],
}

/// Adds the water along `rail`. `runs` lists stretches `(from, to, wall colour, open)` that
/// look alike; each becomes a mesh or two.
pub(super) fn add_water(
    scene: &mut Scene,
    rail: &Rail,
    look: &WaterLook,
    runs: &[(f32, f32, [f32; 3], bool)],
) {
    let ripple = scene.add_texture(ripples());
    let sun = look.sun_dir.normalize_or(Vec3::Y);
    for &(from, to, wall, open) in runs {
        let shader = ShaderMaterial::from_fragment(WATER_WGSL)
            .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
            .with_uniform(1, [look.warm[0], look.warm[1], look.warm[2], 0.0])
            .with_uniform(2, [wall[0], wall[1], wall[2], if open { 1.0 } else { 0.0 }])
            .with_uniform(
                3,
                [
                    look.section_len,
                    STREAM * look.radius * 0.97,
                    FILM * look.radius,
                    0.0,
                ],
            )
            .with_texture(0, ripple)
            .with_double_sided(true)
            .with_depth_write(false)
            .transparent();
        // Long runs are cut up so each mesh stays small and sorts well.
        let pieces = ((to - from) / 14.0).ceil().max(1.0) as u32;
        for i in 0..pieces {
            let (a, b) = (
                from + (to - from) * i as f32 / pieces as f32,
                from + (to - from) * (i + 1) as f32 / pieces as f32,
            );
            scene.add(
                Mesh::new(
                    Geometry::custom(surface(rail, a, b, look.radius)),
                    StandardMaterial::default(),
                )
                .with_shader(shader.clone())
                .with_name("tube-water")
                .with_cast_shadow(false),
            );
        }
    }
}
