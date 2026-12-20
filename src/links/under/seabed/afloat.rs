//! What has air in it and hangs in the water over the beach: balls, life rings, and the buoy that
//! still has its chain.

use std::f32::consts::{PI, TAU};

use relic::core::{Vertex, tube_mesh};
use relic::prelude::*;

use super::sand::under;
use crate::interact::kit::Parts;
use crate::sea::{COMMON_WGSL, Sea};

/// The whole part of `uv.x` is what it is made of: 0 to 5 the gores of a ball, 6 its ends, 8 and 9
/// the canvas of a ring, 10 rope, 12 the buoy's steel, 14 chain.
const FLOAT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let day = model.custom[3].rgb;
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    var n = normalize(in.world_normal);
    n = normalize(n - view * min(dot(n, view), 0.0));
    let part = i32(floor(in.uv.x + 0.001));
    let k = fract(in.uv.x);
    let v = in.uv.y;
    let spots = noise2(vec2<f32>(in.uv.x * 5.0, v * 9.0)) * 0.6 + noise2(vec2<f32>(in.uv.x * 23.0, v * 41.0)) * 0.4;

    var albedo = vec3<f32>(0.66, 0.63, 0.54);
    var thin = 0.0;
    var gloss = 0.8;
    if (part < 7) {
        // Vinyl, bleached by the sun it lay in: red, white, yellow, white, blue, white.
        if (part == 0) { albedo = vec3<f32>(0.56, 0.075, 0.045); }
        if (part == 2) { albedo = vec3<f32>(0.66, 0.40, 0.055); }
        if (part == 4) { albedo = vec3<f32>(0.050, 0.17, 0.30); }
        thin = 0.75;
        if (part < 6) {
            // The welt between two gores stands up and has dirt along it.
            let seam = min(k, 1.0 - k) * sin(v * 3.14159);
            albedo *= 0.62 + 0.38 * smoothstep(0.008, 0.030, seam);
            // It has lost air: slack folds run down from the ends.
            let slack = sin(in.uv.x * 6.28318 * 3.0 + 2.0 * noise2(vec2<f32>(in.uv.x * 2.0, v * 4.0)));
            n = normalize(n + vec3<f32>(0.5, 0.2, -0.4) * slack * 0.13 * smoothstep(0.30, 0.0, min(v, 1.0 - v)));
        }
    } else if (part < 10) {
        albedo = select(vec3<f32>(0.60, 0.085, 0.045), vec3<f32>(0.64, 0.61, 0.52), part == 8);
        albedo *= 0.86 + 0.14 * sin(k * 900.0) * smoothstep(5.0, 2.0, far);
        gloss = 0.15;
    } else if (part < 12) {
        albedo = vec3<f32>(0.34, 0.29, 0.18) * (0.65 + 0.5 * abs(sin(v * 62.0)));
        gloss = 0.05;
    } else if (part < 14) {
        // Red lead over steel: scabs of rust, a white band, weed below the line it floated at.
        albedo = vec3<f32>(0.50, 0.090, 0.040);
        if (v > 0.60 && v < 0.74) { albedo = vec3<f32>(0.60, 0.57, 0.48); }
        let rust = smoothstep(0.50, 0.66, spots + 0.10 * smoothstep(0.4, 0.0, v));
        albedo = mix(albedo, vec3<f32>(0.15, 0.062, 0.026) * (0.6 + 0.9 * spots), rust);
        n = normalize(n + (noise2(in.uv * vec2<f32>(60.0, 44.0)) - 0.5) * vec3<f32>(0.5, 0.4, -0.5) * rust);
        gloss = 0.35 * (1.0 - rust);
    } else {
        albedo = mix(vec3<f32>(0.13, 0.060, 0.030), vec3<f32>(0.20, 0.20, 0.17), smoothstep(0.4, 0.7, spots));
        gloss = 0.1;
    }
    // Slime on top, where the light is, and a beard of it below on what has hung here longest.
    let slime = smoothstep(0.44, 0.74, spots + 0.16 * n.y) * select(0.45, 0.85, part > 7);
    albedo = mix(albedo, vec3<f32>(0.075, 0.105, 0.030), slime);
    gloss *= 1.0 - 0.7 * slime;

    let q = in.world_pos.xz - sun.xz / max(sun.y, 0.2) * in.world_pos.y;
    let threads = 0.45 + 1.25 * net(q / 0.55, t * 0.8);
    let up = 0.5 + 0.5 * n.y;
    let round = mix(deep * 0.75, haze, smoothstep(0.05, 0.95, up)) * (0.16 + 0.56 * up);
    let down = max(dot(n, sun), 0.0);
    var color = albedo * (round + day * vec3<f32>(1.0, 0.97, 0.86) * down * threads);
    // The light that has come in on the sunny side fills it, and shows through the other.
    color += albedo * albedo * day * thin * (0.16 + 0.55 * max(-dot(n, sun), 0.0)) * (1.0 - slime);
    let r = reflect(-view, n);
    let edge = pow(1.0 - max(dot(n, view), 0.0), 4.0);
    color += mix(deep * 0.5, haze * 1.2, smoothstep(-0.2, 0.9, r.y)) * (0.04 + 0.46 * edge) * gloss;
    color += day * gloss * (0.8 * pow(max(dot(r, sun), 0.0), 90.0) + 0.10 * pow(max(dot(r, sun), 0.0), 9.0));
    let left = exp(-vec3<f32>(2.1, 0.82, 0.62) * model.custom[1].w * far);
    let veil = mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, max(-view.y, 0.0)), 1.25));
    return vec4<f32>((color * left + (vec3<f32>(1.0) - left) * veil) * model.custom[3].w, 1.0);
}
"#;

/// What it looks like under `sea`.
pub(super) fn material(sea: &Sea) -> ShaderMaterial {
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{FLOAT_WGSL}"));
    under(shader, sea).with_double_sided(true)
}

/// Every vertex of `mesh` made of `part`.
fn made(mut mesh: MeshData, part: f32) -> MeshData {
    for v in &mut mesh.vertices {
        v.uv = [part + 0.02 + 0.96 * v.uv[0].fract().abs(), v.uv[1]];
    }
    mesh
}

/// A beach ball of six gores that has lost some of its air, with its two end caps and its valve.
pub(super) fn ball() -> MeshData {
    const R: f32 = 0.23;
    const GORE: u16 = 5;
    const ROWS: u16 = 16;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let place = |a: f32, b: f32| {
        // Between two welts the vinyl stands out a little, and one side has sunk in.
        let puff = (a * 3.0).sin().abs().powf(0.6);
        let dent = 0.10 * (-((a - 1.3) / 0.8).powi(2) - ((b - 1.2) / 0.6).powi(2)).exp();
        let r = R * (0.965 + 0.035 * puff * b.sin() - dent);
        Vec3::new(b.sin() * a.cos(), b.cos() * 0.96, b.sin() * a.sin()) * r
    };
    for gore in 0..6_u16 {
        let base = mesh.vertices.len() as u16;
        for j in 0..=ROWS {
            for i in 0..=GORE {
                let k = f32::from(i) / f32::from(GORE);
                let (a, b) = (
                    (f32::from(gore) + k) / 6.0 * TAU,
                    f32::from(j) / f32::from(ROWS) * PI,
                );
                let p = place(a, b);
                let (da, db) = (
                    place(a + 0.02, b) - place(a - 0.02, b),
                    place(a, b + 0.02) - place(a, b - 0.02),
                );
                let n = da.cross(db).normalize_or(p.normalize_or(Vec3::Y));
                let n = if n.dot(p) < 0.0 { -n } else { n };
                mesh.vertices.push(Vertex::new(
                    p.to_array(),
                    n.to_array(),
                    [f32::from(gore) + 0.02 + 0.96 * k, b / PI],
                ));
            }
        }
        for j in 0..ROWS {
            for i in 0..GORE {
                let a = base + j * (GORE + 1) + i;
                let c = a + GORE + 1;
                mesh.indices.extend([a, a + 1, c, a + 1, c + 1, c]);
            }
        }
    }
    let mut all = Parts::new();
    all.add(&mesh, Mat4::IDENTITY);
    for up in [1.0_f32, -1.0] {
        let mut cap = Parts::new();
        cap.egg(
            Vec3::new(0.062, 0.012, 0.062),
            Vec3::Y * (R * 0.925 * up),
            Quat::IDENTITY,
        );
        all.add(&made(cap.mesh(), 6.0), Mat4::IDENTITY);
    }
    let mut valve = Parts::new();
    let out = place(0.52, 0.8);
    valve.cone(out, out * 1.16, 0.013, 0.009, 8);
    all.add(&made(valve.mesh(), 6.0), Mat4::IDENTITY);
    all.mesh()
}

/// A life ring in canvas, four quarters red and four white, with its rope.
pub(super) fn ring() -> MeshData {
    const R: f32 = 0.36;
    const TUBE: f32 = 0.085;
    let mut all = Parts::new();
    for k in 0..8_u16 {
        let white = k % 2 == 0;
        let mut quarter = MeshData::new(Vec::new(), Vec::new());
        const ALONG: u16 = 6;
        const ROUND: u16 = 14;
        for j in 0..=ALONG {
            let a = (f32::from(k) + f32::from(j) / f32::from(ALONG)) / 8.0 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            for i in 0..=ROUND {
                let b = f32::from(i) / f32::from(ROUND) * TAU;
                // The bands are sewn on over the red.
                let r = if white { TUBE * 1.03 } else { TUBE };
                let n = out * b.cos() + Vec3::Y * b.sin();
                quarter.vertices.push(Vertex::new(
                    (out * R + n * r).to_array(),
                    n.to_array(),
                    [
                        if white { 8.02 } else { 9.02 } + 0.96 * f32::from(j) / f32::from(ALONG),
                        f32::from(i) / f32::from(ROUND),
                    ],
                ));
            }
        }
        for j in 0..ALONG {
            for i in 0..ROUND {
                let a = j * (ROUND + 1) + i;
                let c = a + ROUND + 1;
                quarter.indices.extend([a, a + 1, c, a + 1, c + 1, c]);
            }
        }
        all.add(&quarter, Mat4::IDENTITY);
    }
    // The rope is caught under the bands and hangs slack between them.
    let mut rope = Parts::new();
    for k in 0..4 {
        let points: Vec<Vec3> = (0..=6)
            .map(|i| {
                let t = i as f32 / 6.0;
                let a = (0.25 + (k as f32 + t) * 2.0) / 8.0 * TAU;
                let r = R + TUBE * 1.08 + 0.055 * (t * PI).sin();
                Vec3::new(a.cos() * r, -0.02 * (t * PI).sin(), a.sin() * r)
            })
            .collect();
        rope.bent(&points, 0.011, 5);
    }
    all.add(&made(rope.mesh(), 10.0), Mat4::IDENTITY);
    all.mesh()
}

/// The mooring buoy, its middle at the origin, and `chain` metres of chain down to what holds it.
/// `slack` is how far off that is to the side.
pub(super) fn buoy(chain: f32, slack: Vec3) -> MeshData {
    const R: f32 = 0.46;
    let mut steel = Parts::new();
    let mut shape: Vec<(f32, f32)> = vec![(0.0, -1.02), (0.10, -0.98), (0.20, -0.84)];
    // A drum that tapers below, with a rolled rim and a hatch on top.
    shape.extend([
        (0.62, -0.28),
        (0.95, 0.04),
        (1.0, 0.10),
        (1.045, 0.12),
        (1.045, 0.17),
        (1.0, 0.19),
        (1.0, 0.56),
        (1.045, 0.58),
        (1.045, 0.63),
        (1.0, 0.65),
        (0.86, 0.80),
        (0.40, 0.92),
        (0.36, 0.98),
        (0.30, 1.0),
        (0.0, 1.01),
    ]);
    let points: Vec<(f32, f32)> = shape.iter().map(|(r, y)| (r * R, y * R)).collect();
    steel.turned(&points, 28, Vec3::ZERO, Quat::IDENTITY);
    let mut drum = steel.mesh();
    for v in &mut drum.vertices {
        let a = v.pos[2].atan2(v.pos[0]) / TAU + 0.5;
        v.uv = [12.02 + 0.96 * a, (v.pos[1] / R + 1.0) * 0.5];
    }
    let mut all = Parts::new();
    all.add(&drum, Mat4::IDENTITY);
    let mut iron = Parts::new();
    iron.ring(Vec3::Y * (R * 1.13), Vec3::X, 0.075, 0.014);
    iron.ring(Vec3::Y * (-R * 1.12), Vec3::Z, 0.06, 0.016);
    // Links, each turned a quarter against the last, along a chain that hangs in a curve.
    const LINK: f32 = 0.115;
    let from = Vec3::Y * (-R * 1.2);
    let to = slack - Vec3::Y * chain;
    let count = ((to - from).length() / LINK) as u32;
    let oval: Vec<Vec3> = (0..=10)
        .map(|i| {
            let (sin, cos) = (i as f32 / 10.0 * TAU).sin_cos();
            Vec3::new(0.036 * cos, 0.070 * sin, 0.0)
        })
        .collect();
    let options = TubeOptions::new(0.012)
        .with_radial_segments(4)
        .with_tubular_segments(10);
    let link = tube_mesh(&CatmullRomCurve::new(oval), &options);
    for k in 0..=count {
        let t = k as f32 / count as f32;
        let sag = |t: f32| from.lerp(to, t) + slack * (0.25 * (t * t - t));
        let way = (sag(t + 0.02) - sag(t - 0.02)).normalize_or(Vec3::Y);
        let turn = Quat::from_rotation_arc(Vec3::Y, way)
            * Quat::from_rotation_y(if k % 2 == 0 { 0.2 } else { 0.2 + PI * 0.5 });
        iron.add(&link, Mat4::from_rotation_translation(turn, sag(t)));
    }
    all.add(&made(iron.mesh(), 14.0), Mat4::IDENTITY);
    all.mesh()
}
