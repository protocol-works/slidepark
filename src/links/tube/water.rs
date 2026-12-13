//! The water in the bottom of the tube: a thin sheet streaming down the flume, drawn out into
//! long streaks by its own speed, mirroring the sky or the glowing wall above it, breaking
//! white behind every joint and along its banks, with a wet margin a little way up both walls.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::rail::Rail;
use super::parts::{frame, outward};

/// Half the arc of the bottom the stream covers, and the arc the wet margin reaches, in radians.
const STREAM: f32 = 0.4;
const FILM: f32 = 0.95;

/// `uv` is metres across the tube from the bottom line and metres along it.
///
/// Uniforms: 0 = direction to the sun; 1 = sunlight colour; 2 = wall colour, `a` = how open
/// the tube is to the sky; 3 = (section length, stream half width, margin reach, how steeply
/// this stretch falls); 4 = the light the foam stands in.
///
/// Nothing here is read from a texture: the ripples are sums of noise at unrelated scales and
/// speeds, so the pattern never repeats.
const WATER_WGSL: &str = r#"
fn hash(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.x, p.y, p.x) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}

fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
    return mix(mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}

// The height of the sheet: everything is long in the direction of flow and slides downstream,
// each layer at its own speed, and the whole is pushed about sideways by a slow meander.
fn sheet(x: f32, s: f32, t: f32) -> f32 {
    let wander = noise(vec2<f32>(x * 1.3 + 9.2, s * 0.31 - t * 0.8)) - 0.5;
    let xs = x + wander * 0.16;
    var h = noise(vec2<f32>(xs * 4.3, s * 0.42 - t * 1.9)) * 0.42;
    h += noise(vec2<f32>(xs * 11.7 + 7.3, s * 0.93 - t * 3.3 + wander)) * 0.3;
    h += noise(vec2<f32>(xs * 29.0 - 2.1, s * 2.3 - t * 5.9)) * 0.16;
    h += noise(vec2<f32>(xs * 8.1 + s * 1.7, s * 3.7 - t * 4.7)) * 0.12;
    h += noise(vec2<f32>(xs * 15.0 - s * 2.3, s * 6.1 - t * 7.9)) * 0.1;
    return h;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let x = in.uv.x;
    let s = in.uv.y;
    let step = model.custom[3].x;
    let half = model.custom[3].y;
    let steep = model.custom[3].w;
    let open = model.custom[2].a;
    let t = scene.time.x;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let dist = length(scene.camera_pos.xyz - in.world_pos);

    // The stream's banks wander, and it is deepest down the middle.
    let bank = half * (0.9 + 0.2 * noise(vec2<f32>(s * 0.37, 1.7)) + 0.08 * noise(vec2<f32>(s * 1.9, 5.1)));
    let stream = smoothstep(bank, bank - 0.05, abs(x));
    let depth = clamp(1.0 - abs(x) / bank, 0.0, 1.0);

    let h = sheet(x, s, t);
    var tilt = vec2<f32>(sheet(x + 0.012, s, t) - h, (sheet(x, s + 0.05, t) - h) * 0.24) * (4.2 + 3.0 * steep);
    // A wake stands behind every joint: chevrons that fade downstream.
    let past = fract(s / step) * step;
    let wake = exp(-past * 1.7) * smoothstep(0.0, 0.08, past);
    let phase = past * 13.0 - abs(x) * 10.0 + h * 9.0;
    tilt += vec2<f32>(-sign(x) * 0.12, 0.14) * cos(phase) * wake;
    // Far off, ripples smaller than a pixel would only shimmer.
    tilt = tilt / (1.0 + dist * 0.07);

    let up = normalize(in.world_normal);
    let along = normalize(cross(up, cross(view, up)));
    let across = cross(up, along);
    let n = normalize(up + across * tilt.x + along * tilt.y);
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let fresnel = 0.04 + 0.96 * pow(1.0 - ndv, 4.0);
    let r = reflect(-view, n);

    // What the water mirrors. In a closed tube: the wall overhead, glowing on its sunward side,
    // and at a glancing angle the bright length of tube ahead. In a flume: the evening sky.
    let sun = normalize(model.custom[0].xyz);
    let warm = model.custom[1].rgb;
    let wall = model.custom[2].rgb;
    let lit = model.custom[4].rgb;
    let toward = max(dot(r, sun), 0.0);
    let side = clamp(dot(normalize(vec3<f32>(r.x, max(r.y, 0.0), r.z) + vec3<f32>(0.0, 1e-3, 0.0)), sun) * 0.5 + 0.5, 0.0, 1.0);
    let glancing = pow(clamp(1.0 - r.y, 0.0, 1.0), 4.0);
    let tube = (wall * 0.6 + vec3<f32>(0.12)) * lit * (0.25 + 1.3 * side * side) + lit * (wall * 0.4 + warm * 0.35) * glancing;
    let cloud = noise(r.xz / (0.4 + max(r.y, 0.0)) * 1.3 + vec2<f32>(0.3, 0.7));
    let horizon = clamp(1.0 - r.y * 1.6, 0.0, 1.0);
    var sky = mix(vec3<f32>(0.3, 0.38, 0.6), vec3<f32>(1.0, 0.68, 0.5), horizon * horizon);
    sky = sky * (0.8 + 0.35 * smoothstep(0.4, 0.75, cloud)) * (0.85 + 0.8 * pow(toward, 3.0))
        + warm * (pow(toward, 500.0) * 14.0 + pow(toward, 50.0) * 0.6);
    // Near its banks a flume's water mirrors its own walls instead.
    let banks = smoothstep(0.45, 1.0, abs(x) / bank + (r.y - 0.5) * -0.3) * 0.7;
    // Ripples tip the mirror towards and away from the light, which reads as moving water.
    let env = mix(tube, mix(sky, wall * lit * (0.25 + 0.5 * side), banks), open) * (0.75 + 0.5 * h);

    // White water: drawn-out threads where the sheet breaks, behind joints, along the banks,
    // and everywhere on a steep fall.
    let ridge = 1.0 - abs(noise(vec2<f32>(x * 17.0 + h * 5.0 + s * 0.6, s * 1.05 - t * 4.6)) * 2.0 - 1.0);
    let fine = 1.0 - abs(noise(vec2<f32>(x * 36.0 - s * 1.3 + h * 4.0, s * 2.4 - t * 8.0)) * 2.0 - 1.0);
    let broken = noise(vec2<f32>(x * 7.0 + 2.0, s * 3.3 - t * 6.5));
    let thread = (pow(ridge, 3.0) * 0.6 + pow(fine, 4.0) * 0.5) * (0.35 + 0.65 * broken);
    let patches = noise(vec2<f32>(x * 3.1 + 4.0, s * 0.7 - t * 2.6)) * 0.6 + noise(vec2<f32>(x * 9.0, s * 2.1 - t * 4.4)) * 0.4;
    let churn = clamp(wake * 0.8 + smoothstep(0.6, 1.0, abs(x) / bank) * 0.3 + steep * 0.45 + 0.1, 0.0, 1.0);
    let foam = smoothstep(0.6 - 0.3 * churn, 0.9, patches) * smoothstep(0.1, 0.75, thread) * stream * (0.25 + 0.75 * churn);

    // The water is clear and shallow: it darkens and greens the bed a little, more in the
    // deep middle, and what shows of itself is mostly reflection.
    let body = vec3<f32>(0.035, 0.05, 0.03) * lit;
    let body_alpha = (0.22 + 0.4 * depth) * (1.0 - fresnel);
    var color = body * body_alpha + env * fresnel;
    var alpha = body_alpha + fresnel;
    color = mix(color, lit * vec3<f32>(0.82, 0.84, 0.8), foam * 0.7);
    alpha = mix(alpha, 1.0, foam * 0.7);

    // The wet margin: the wall darkened, in tongues, with a sheen.
    let reach = model.custom[3].z * (0.72 + 0.4 * noise(vec2<f32>(s * 0.9, 3.3)) + 0.12 * noise(vec2<f32>(s * 7.0, 8.1)));
    let wet = smoothstep(reach, reach * 0.35, abs(x));
    let film = vec3<f32>(0.02, 0.025, 0.018) * lit * 0.2 + env * fresnel * 0.5;
    let film_alpha = wet * (0.2 + fresnel * 0.5);
    let out_alpha = mix(film_alpha, alpha, stream);
    let out_color = mix(film, color, stream) / max(out_alpha, 1e-3);
    return vec4<f32>(out_color, clamp(out_alpha, 0.0, 1.0));
}
"#;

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
    let sun = look.sun_dir.normalize_or(Vec3::Y);
    for &(from, to, wall, open) in runs {
        // The light foam stands in: daylight in a flume, the wall's glow in a closed tube.
        let lit = if open {
            [1.0, 0.9, 0.78]
        } else {
            [
                0.3 + wall[0] * 0.45,
                0.3 + wall[1] * 0.45,
                0.28 + wall[2] * 0.45,
            ]
        };
        // Long runs are cut up so each mesh stays small and sorts well, and so each can be as
        // rough as the fall it is on.
        let pieces = ((to - from) / 9.0).ceil().max(1.0) as u32;
        for i in 0..pieces {
            let (a, b) = (
                from + (to - from) * i as f32 / pieces as f32,
                from + (to - from) * (i + 1) as f32 / pieces as f32,
            );
            let fall = (frame(rail, a).0.y - frame(rail, b).0.y) / (b - a).max(0.1);
            let steep = ((fall - 0.12) / 0.4).clamp(0.0, 1.0);
            let shader = ShaderMaterial::from_fragment(WATER_WGSL)
                .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
                .with_uniform(1, [look.warm[0], look.warm[1], look.warm[2], 0.0])
                .with_uniform(2, [wall[0], wall[1], wall[2], f32::from(open)])
                .with_uniform(
                    3,
                    [
                        look.section_len,
                        STREAM * look.radius * 0.97,
                        FILM * look.radius,
                        steep,
                    ],
                )
                .with_uniform(4, [lit[0], lit[1], lit[2], 0.0])
                .with_double_sided(true)
                .with_depth_write(false)
                .transparent();
            scene.add(
                Mesh::new(
                    Geometry::custom(surface(rail, a, b, look.radius)),
                    StandardMaterial::default(),
                )
                .with_shader(shader)
                .with_name("tube-water")
                .with_cast_shadow(false),
            );
        }
    }
}
