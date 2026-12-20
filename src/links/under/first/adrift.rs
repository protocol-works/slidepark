//! What hangs in the water outside the windows: dust, close enough to go by; beams of light,
//! further off; and a shoal that opens to let the rider through.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::Gallery;
use super::water::{put, sunken};
use crate::links::meshkit::{Batch, hash1, smooth};

/// Specks, in a box of water that goes with the rider, and the size of it in metres.
const SPECKS: u32 = 2600;

/// `pos` is the speck's place in the box from 0 to 1, `uv` the corner of its quad and `normal.x`
/// its size. The box is repeated through the sea, so that a speck stays where it is while the
/// rider passes it.
const DUST_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let eye = scene.camera_pos.xyz;
    let box = vec3<f32>(13.0, 8.0, 13.0);
    let drift = vec3<f32>(0.05, -0.035, 0.03) * t + 0.12 * sin(v.pos.zxy * 40.0 + t * 0.5);
    let at = eye + (fract(v.pos + (drift - eye) / box) - 0.5) * box;
    let way = normalize(at - eye);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, way);
    // None of it is inside the tube.
    let off = at - model.custom[0].xyz;
    let s = dot(off, model.custom[1].xyz);
    let out = length(off - model.custom[1].xyz * s);
    let there = step(1.25, out) * smoothstep(-6.0, 0.0, s) * (1.0 - smoothstep(model.custom[0].w, model.custom[0].w + 12.0, s));
    let size = (0.0016 + 0.0085 * pow(fract(v.pos.x * 91.7 + v.pos.y * 37.3), 5.0)) * there;
    return shown(at + (right * v.uv.x + up * v.uv.y) * size, vec3<f32>(v.pos.x, v.pos.y, v.pos.z) + 0.1, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let body = smoothstep(1.0, 0.25, length(in.uv));
    let fade = smoothstep(0.9, 1.6, far) * smoothstep(6.4, 3.0, far);
    let lit = 0.55 + 0.45 * sin(scene.time.x * 0.9 + in.world_normal.x * 60.0);
    return vec4<f32>(vec3<f32>(0.22, 0.46, 0.40) * lit, body * fade * 0.75);
}
"#;

/// A beam stands on the line it was given and turns its flat side to the rider. `pos` is the
/// foot of it, `normal` unused, `uv.x` -1 to 1 across and `uv.y` metres up it.
const BEAM_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let foot = v.pos + SUN * v.uv.y;
    let side = normalize(cross(SUN, foot - scene.camera_pos.xyz));
    let wide = 0.55 + 1.5 * fract(v.pos.x * 7.31 + v.pos.z * 3.17);
    return shown(foot + side * v.uv.x * wide, side, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let foot = in.world_pos - SUN * in.uv.y;
    let own = floor(dot(foot, model.custom[1].xyz) * 0.25);
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let threads = 0.35 + 1.1 * pow(noise2(vec2<f32>(in.uv.x * 2.6 + own * 5.0, t * 0.25 + own)), 2.0)
        + 0.5 * pow(noise2(vec2<f32>(in.uv.x * 9.0 - own, t * 0.5)), 2.0);
    let edge = smoothstep(1.0, 0.0, abs(in.uv.x));
    let comes = 0.45 + 0.55 * sin(t * 0.21 + own * 2.3);
    let fade = smoothstep(2.0, 6.0, far) * exp(-far * 0.045);
    let high = smoothstep(-13.0, 7.0, in.uv.y) ;
    return vec4<f32>(vec3<f32>(0.15, 0.38, 0.32) * (threads * edge * comes * fade * high * 0.42), 1.0);
}
"#;

/// `uv.x` runs from nose to tail and `uv.y` from back to belly, plus the number of the fish.
/// Uniform 2 = the middle of the shoal: metres along the windows, to the right and up.
const SHOAL_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = scene.time.x;
    let a = model.custom[1].xyz;
    let side = normalize(cross(a, vec3<f32>(0.0, 1.0, 0.0)));
    let id = floor(v.uv.y);
    let h = hash22(vec2<f32>(id, 3.0));
    var p = v.pos;
    var n = unpacked(v.normal_oct);
    // Each swims in its own time: the tail goes furthest.
    let wag = v.uv.x * v.uv.x * 0.034 * sin(t * (11.0 + 4.0 * h.x) + h.y * 6.28 - v.uv.x * 3.6);
    p += side * wag;
    n = normalize(n + a * wag * 9.0 * sign(dot(n, side)));
    // They come towards the rider all the while, and as he comes by they give way.
    let on = ridden();
    let middle = model.custom[2].x;
    p -= a * (on * 0.34 - 6.0);
    p += 0.10 * vec3<f32>(sin(t * 0.7 + h.x * 6.28), sin(t * 0.9 + h.y * 6.28), cos(t * 0.6 + h.x * 9.0));
    let s = dot(p - model.custom[0].xyz, a) - on;
    let give = exp(-s * s / 22.0);
    p += side * give * (1.0 + 1.6 * h.x) + vec3<f32>(0.0, give * (h.y - 0.45) * 2.2, 0.0);
    n = normalize(n + a * give * 0.7);
    return shown(p, n, vec2<f32>(v.uv.x, fract(v.uv.y)));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    let v = in.uv.y;
    let back = vec3<f32>(0.05, 0.13, 0.15);
    let scales = 0.8 + 0.4 * noise2(vec2<f32>(in.uv.x * 60.0, v * 40.0));
    let band = smoothstep(0.025, 0.0, abs(v - 0.43)) * 0.6;
    let flank = mix(vec3<f32>(0.46, 0.52, 0.50), vec3<f32>(0.62, 0.50, 0.14), band) * scales;
    var albedo = mix(back, flank, smoothstep(0.22, 0.46, v));
    // Silver: it shows whatever is where it happens to point.
    let r = reflect(-to_eye, n);
    let mirror = water_colour(r) * 1.5 + vec3<f32>(0.5, 0.8, 0.7) * pow(max(dot(r, SUN), 0.0), 6.0);
    let eye = smoothstep(0.028, 0.018, length(vec2<f32>(in.uv.x - 0.105, (v - 0.40) * 0.30)));
    albedo = mix(albedo, vec3<f32>(0.004), eye);
    let silver = smoothstep(0.25, 0.5, v) * 0.55 * (1.0 - eye);
    let color = albedo * daylight(in.world_pos, n) * 0.9 + mirror * silver;
    return vec4<f32>(drowned(color, in.world_pos), 1.0);
}
"#;

/// A fish swimming along `-Z`, `size` metres long, number `id`.
fn fish(size: f32, id: f32) -> MeshData {
    const ROUND: u16 = 8;
    // Where along it, half its height and half its width, as shares of its length.
    const BODY: [(f32, f32, f32); 9] = [
        (0.00, 0.006, 0.006),
        (0.05, 0.050, 0.030),
        (0.14, 0.088, 0.048),
        (0.28, 0.114, 0.056),
        (0.44, 0.108, 0.050),
        (0.60, 0.078, 0.036),
        (0.74, 0.044, 0.020),
        (0.84, 0.026, 0.011),
        (0.88, 0.026, 0.005),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut push = |p: Vec3, n: Vec3, u: f32, v: f32| {
        mesh.vertices.push(Vertex::new(
            (p * size).to_array(),
            n.normalize_or(Vec3::Y).to_array(),
            [u, id + v.clamp(0.01, 0.99)],
        ));
    };
    for (z, tall, wide) in BODY {
        for k in 0..=ROUND {
            let a = f32::from(k) / f32::from(ROUND) * TAU;
            let (sin, cos) = a.sin_cos();
            let p = Vec3::new(sin * wide, cos * tall, z - 0.45);
            let n = Vec3::new(sin / wide.max(0.01), cos / tall.max(0.01), 0.0) * 0.02;
            push(p, n, z, a.min(TAU - a) / PI);
        }
    }
    // The tail, the fins on the back and the belly: flat, seen from both sides.
    let flat: [[(f32, f32); 3]; 4] = [
        [(0.86, 0.02), (1.02, 0.135), (0.955, 0.0)],
        [(0.86, -0.02), (0.955, 0.0), (1.02, -0.135)],
        [(0.34, 0.105), (0.50, 0.165), (0.62, 0.07)],
        [(0.42, -0.10), (0.56, -0.15), (0.62, -0.07)],
    ];
    for tri in flat {
        for (z, y) in tri {
            push(Vec3::new(0.0, y, z - 0.45), Vec3::X, z.min(1.0), 0.18);
        }
    }
    let stride = ROUND + 1;
    for j in 0..BODY.len() as u16 - 1 {
        for k in 0..ROUND {
            let a = j * stride + k;
            mesh.indices
                .extend([a, a + 1, a + stride, a + 1, a + stride + 1, a + stride]);
        }
    }
    let base = BODY.len() as u16 * stride;
    for k in 0..flat.len() as u16 * 3 {
        mesh.indices.push(base + k);
    }
    mesh
}

/// Adds all of it.
pub(super) fn add(scene: &mut Scene, line: &Gallery) {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0_f32]];
    let mut dust = Batch::new();
    for k in 0..SPECKS {
        let at = Vec3::new(hash1(k, 201), hash1(k, 202), hash1(k, 203));
        dust.quad([at; 4], corners, Vec3::Y);
    }

    let mut beams = Batch::new();
    for k in 0..30_u32 {
        let roll = |n: u32| hash1(k, 210 + n);
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let s = -4.0 + (line.length + 24.0) * (k as f32 + roll(1)) / 30.0;
        let foot = line.at(s, side * (5.5 + 13.0 * roll(2)), 0.0);
        for j in 0..7 {
            let (low, high) = (-15.0 + 4.5 * j as f32, -10.5 + 4.5 * j as f32);
            beams.quad(
                [foot; 4],
                [[-1.0, low], [1.0, low], [1.0, high], [-1.0, high]],
                Vec3::Y,
            );
        }
    }

    let mut shoal = Batch::new();
    let turn = Quat::from_rotation_arc(Vec3::Z, line.along);
    let middle = Vec3::new(25.0, 4.9, 0.5);
    for k in 0..230_u32 {
        let roll = |n: u32| hash1(k, 230 + n);
        // Close in the middle, strung out behind.
        let (r, a, z) = (roll(1).sqrt(), roll(2) * TAU, roll(3) * 2.0 - 1.0);
        let thin = smooth(1.0, 0.1, z.abs());
        let at = line.at(
            middle.x + z * 8.5,
            middle.y + r * a.cos() * 1.9 * (0.45 + thin),
            middle.z + r * a.sin() * 1.7 * (0.45 + thin),
        );
        let yaw = Quat::from_rotation_y((roll(4) - 0.5) * 0.4);
        shoal.append(
            &fish(0.23 + 0.13 * roll(5), k as f32),
            Mat4::from_rotation_translation(turn * yaw, at),
        );
    }

    for (batch, material, name) in [
        (
            shoal,
            sunken(line, true, &[SHOAL_WGSL])
                .with_uniform(2, [middle.x, middle.y, middle.z, 0.0])
                .with_double_sided(true),
            "sea-shoal",
        ),
        (
            beams,
            sunken(line, true, &[BEAM_WGSL])
                .additive()
                .with_double_sided(true),
            "sea-beams",
        ),
        (
            dust,
            sunken(line, true, &[DUST_WGSL])
                .transparent()
                .with_double_sided(true),
            "sea-dust",
        ),
    ] {
        for mesh in batch.finish() {
            put(scene, mesh, material.clone(), name);
        }
    }
}
