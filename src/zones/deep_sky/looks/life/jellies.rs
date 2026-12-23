//! Jellyfish: one where every cloud is, to be bounced off, and two swarms further off.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::super::plan::PUFFS;
use super::super::water::sunken;
use super::super::{hash, unseen};
use crate::interact::kit::Parts;

/// Jellyfish. In the mesh `uv.y` runs from the crown (0) to the hem (1) of the bell, on to 2 along the
/// frilled arms (`uv.x` over 1) and the threads (`uv.x` over 2); `uv.x` is how far round. One
/// of a swarm stands eight metres below the last in the mesh, which is its number. Uniform 0 = (a number of its own, how bright, how
/// far it is pressed in, its pace), 1 = its colour, 2 = the colour in it, 3 = (the middle of the swarm,
/// how wide it is).
const JELLY_WGSL: &str = r#"
struct Jelly {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    @location(3) beat: f32,
};
@vertex
fn vs_main(v: VertIn) -> Jelly {
    let t = scene.time.x;
    let how = model.custom[0];
    let id = floor(-v.pos.y / 8.0 + 0.01);
    let uv = v.uv;
    let h = hash22(vec2<f32>(id, how.x + 2.0));
    let phase = t * how.w * (0.8 + 0.4 * h.x) + how.x * 1.9 + h.y * 6.28;
    // Shut in a third of the beat, open again in the rest of it.
    let beat = pow(0.5 + 0.5 * sin(phase + 0.6 * sin(phase)), 1.6);
    var p = v.pos + vec3<f32>(0.0, id * 8.0, 0.0);
    var n = unpacked(v.normal_oct);
    let hem = min(uv.y, 1.0);
    let late = pow(0.5 + 0.5 * sin(phase + 0.6 * sin(phase) - hem * 0.9), 1.6);
    p.x *= 1.0 - 0.20 * late * hem * hem;
    p.z *= 1.0 - 0.20 * late * hem * hem;
    p.y *= 1.0 + 0.16 * late;
    if (uv.y > 1.0) {
        let k = uv.y - 1.0;
        let own = floor(uv.x) * 3.0 + v.pos.x * 4.0 + v.pos.z * 3.0;
        p.x += 0.30 * k * k * sin(t * 0.7 + own - k * 4.0);
        p.z += 0.30 * k * k * cos(t * 0.6 + own * 1.3 - k * 4.6);
        p.y += 0.22 * k * beat;
    }
    p.y -= how.z * exp(-dot(p.xz, p.xz) * 1.8);
    var at = (model.world * vec4<f32>(p, 1.0)).xyz;
    var facing = (model.world * vec4<f32>(n / vec3<f32>(1.0, 1.0, 1.0), 0.0)).xyz;
    if (id > 0.5) {
        // One of a swarm: it drifts up with every beat and sinks between them.
        let g = hash22(vec2<f32>(id, how.x + 7.0));
        let size = 0.16 + 0.55 * g.x * g.x;
        let round = id * 2.399;
        let wide = model.custom[3].w * sqrt(h.x);
        let middle = model.custom[3].xyz + vec3<f32>(cos(round + t * 0.012) * wide, (g.y - 0.5) * 30.0 + 0.5 * size * sin(phase - 1.0), sin(round + t * 0.012) * wide);
        let lean = vec3<f32>(0.30 * sin(id * 1.7 + t * 0.1), 0.0, 0.30 * cos(id * 2.3 + t * 0.08));
        at = middle + (p + lean * p.y) * size;
        facing = n;
    }
    var out: Jelly;
    out.clip_pos = scene.view_proj * vec4<f32>(at, 1.0);
    out.world_pos = at;
    out.world_normal = normalize(facing);
    out.uv = uv;
    out.beat = beat;
    return out;
}
@fragment
fn fs_main(in: Jelly) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let view = normalize(to_eye);
    let n = normalize(in.world_normal);
    let facing = abs(dot(n, view));
    let rim = pow(1.0 - facing, 2.2);
    let own = model.custom[1].rgb;
    let within = model.custom[2].rgb;
    let light = daylight(in.world_pos, n) * 0.35 + 0.18;
    var c = own * (0.10 + 0.95 * rim) * light * 1.6;
    var alpha = 0.10 + 0.62 * rim;
    if (in.uv.y <= 1.0) {
        let turn = in.uv.x * 6.2831853;
        // Four rings in the crown, veins out to the hem, and spots along it.
        let q = vec2<f32>(cos(turn), sin(turn)) * in.uv.y;
        let quarter = abs(fract(in.uv.x * 4.0) - 0.5) * 2.0;
        let ring = smoothstep(0.075, 0.0, abs(length(vec2<f32>((quarter) * 0.24, in.uv.y - 0.34)) - 0.13));
        let vein = smoothstep(0.10, 0.0, abs(sin(in.uv.x * 6.2831853 * 12.0))) * smoothstep(0.42, 0.75, in.uv.y);
        let hem = smoothstep(0.90, 0.99, in.uv.y) * (0.6 + 0.4 * sin(in.uv.x * 6.2831853 * 32.0));
        let speck = smoothstep(0.62, 0.85, noise2(q * 17.0 + 4.0));
        c += within * (ring * 1.05 + vein * 0.16 + hem * 0.55 + speck * 0.10) * (0.75 + 0.45 * in.beat);
        alpha += ring * 0.45 + vein * 0.07 + hem * 0.35;
    } else {
        let k = in.uv.y - 1.0;
        let thread = step(2.0, in.uv.x);
        c = mix(mix(own, within, 0.5) * light * 1.5, within * 0.85, thread) * (1.0 - 0.6 * k);
        alpha = mix(0.30, 0.42, thread) * (1.0 - k) * (0.55 + 0.45 * rim);
    }
    return vec4<f32>(drowned(c * model.custom[0].y, in.world_pos), clamp(alpha, 0.0, 0.9));
}
"#;

/// A jellyfish of radius one, its crown at the origin, as number `id` of a swarm (nought is alone).
pub fn jelly(id: u32, rows: u32, round: u32) -> MeshData {
    let mut parts = Parts::new();
    let own = Vec3::Y * id as f32 * 8.0;
    let coded = move |p: Vec3, uv: [f32; 2]| (p - own, uv);
    // The bell from the crown over the hem and a little way in again.
    let bell = |v: f32| {
        let a = v * 1.88;
        Vec2::new(a.sin().max(0.0).powf(0.92), 0.62 * (a.cos() - 1.0))
    };
    parts.sheet(round, rows, |u, v| {
        let p = bell(v);
        let frill = 1.0 + 0.018 * v.powi(6) * (u * TAU * 16.0).cos();
        let (sin, cos) = (u * TAU).sin_cos();
        coded(Vec3::new(cos * p.x * frill, p.y, sin * p.x * frill), [u, v])
    });
    let (arms, threads, along) = if id == 0 { (4, 40, 14) } else { (3, 9, 5) };
    for arm in 0..arms {
        let a = arm as f32 / arms as f32 * TAU + 0.4;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let side = Vec3::new(-a.sin(), 0.0, a.cos());
        parts.sheet(4, along, |u, k| {
            let x = u * 2.0 - 1.0;
            let wide = 0.17 * (1.0 - k).powf(0.6) + 0.015;
            let ruffle = 0.055 * (k * 31.0 + x * 2.0 + arm as f32).sin() * x.abs();
            let p =
                out * (0.16 + 0.10 * k + ruffle) + side * (x * wide) - Vec3::Y * (0.30 + 1.9 * k);
            coded(p, [1.0 + 0.9 * u, 1.0 + k.max(0.001)])
        });
    }
    let hem = bell(1.0);
    for thread in 0..threads {
        let a = thread as f32 / threads as f32 * TAU;
        let long = 1.3 + 1.6 * hash(thread + id * 57, 420);
        let side = Vec3::new(-a.sin(), 0.0, a.cos()) * if id == 0 { 0.0055 } else { 0.012 };
        parts.sheet(1, along, |u, k| {
            let p = Vec3::new(a.cos() * hem.x, hem.y - long * k, a.sin() * hem.x);
            coded(
                p + side * (u - 0.5) * 2.0,
                [2.1 + 0.5 * u, 1.0 + k.max(0.001)],
            )
        });
    }
    parts.mesh()
}

/// Adds them: those to bounce off, and the swarms.
pub fn add(scene: &mut Scene) -> (Vec<NodeId>, Vec<NodeId>) {
    let look = sunken(true, &[JELLY_WGSL])
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true);
    let hues = [
        ([0.62, 0.80, 1.0], [1.0, 0.36, 0.72]),
        ([0.72, 0.70, 1.0], [0.62, 0.40, 1.0]),
        ([0.60, 0.92, 0.95], [1.0, 0.62, 0.30]),
    ];
    let of = |k: usize, how: [f32; 4]| {
        let (own, within) = hues[k % hues.len()];
        (look.clone())
            .with_uniform(0, how)
            .with_uniform(1, [own[0], own[1], own[2], 0.0])
            .with_uniform(2, [within[0], within[1], within[2], 0.0])
    };
    let alone = Geometry::custom(jelly(0, 22, 64));
    let mut single = Vec::new();
    for (k, puff) in PUFFS.iter().enumerate() {
        let mut mesh = unseen(
            alone.clone(),
            of(k, [k as f32, 1.25, 0.0, 0.75]),
            "jellyfish",
        );
        mesh.transform =
            Transform::from_translation(puff.at).with_scale(Vec3::splat(puff.radius * 0.92));
        single.push(scene.add(mesh));
    }
    let mut swarm = Parts::new();
    for id in 1..=120 {
        swarm.add(&jelly(id, 6, 14), Mat4::IDENTITY);
    }
    let swarm = Geometry::custom(swarm.mesh());
    let places = [
        (Vec3::new(10.0, 2.0, 4.0), 44.0),
        (Vec3::new(-14.0, 6.0, -10.0), 40.0),
    ];
    let mut swarms = Vec::new();
    for (k, (middle, wide)) in places.into_iter().enumerate() {
        let look = of(k, [20.0 + k as f32, 1.1, 0.0, 1.15])
            .with_uniform(3, middle.extend(wide).to_array());
        swarms.push(scene.add(unseen(swarm.clone(), look, "jellyfish-swarm")));
    }
    (single, swarms)
}
