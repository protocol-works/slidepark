//! What goes round in the mixer.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::kit::{self, Rng, sheet, smooth};
use super::super::shell::towards;
use super::super::{Set, site};
use super::{LEVEL, inside};
use crate::zone::Animator;

/// How many stones go round in it.
const STONES: usize = 11;

/// What is still in there: grey slurry that the blades drag up on one side and that falls back
/// over itself, and stones that go up with it and come down. All of it lies still again when the
/// drum does.
pub(super) fn build(set: &mut Set<'_, '_>, drum: NodeId, tip: Quat, at: Vec3) {
    let up = tip.inverse() * Vec3::Y;
    // Down the slope and along it, in the surface of the slurry.
    let low = (Vec3::Y - up * up.y).normalize_or(Vec3::X);
    let along = low.cross(up);
    let from = Vec3::Y * (LEVEL / up.y);
    let edge = |a: f32| {
        let way = low * a.cos() + along * a.sin();
        // Out from the axis until the wall is there.
        (1..200)
            .map(|k| k as f32 * 0.003)
            .find(|d| {
                let p = from + way * *d;
                p.x.hypot(p.z) > inside(p.y) - 0.002
            })
            .unwrap_or(0.3)
    };
    let pool = |u: f32, v: f32| {
        let a = u * TAU;
        let way = low * a.cos() + along * a.sin();
        // The plane's own coordinates: how far down the slope, how far along, and how near the wall.
        let r = edge(a) * v;
        (from + way * r, [a, v])
    };
    let look = ShaderMaterial::from_fragment(SLURRY_WGSL)
        .with_uniform(0, [0.0; 4])
        .with_uniform(1, up.extend(0.0).to_array())
        .with_uniform(2, low.extend(0.0).to_array())
        .with_uniform(3, site::bulb().extend(6.0).to_array());
    let slurry = set.scene.add(
        Mesh::from_shader(
            Geometry::custom(towards(sheet(56, 18, pool), up)),
            look.with_double_sided(true),
        )
        .with_name("mixer-slurry")
        .with_position(at)
        .with_rotation(tip)
        .with_cast_shadow(false),
    );
    set.probe_lit.push(slurry);
    let mut rng = Rng::new(7);
    let stones = [(); STONES].map(|()| (rng.range(0.014, 0.030), rng.unit(), rng.jitter(0.10)));
    // All of one shape, each with a size, a grey and a way to lie of its own.
    let lump = |u: f32, v: f32| {
        let (a, b) = (u * TAU, v * PI);
        let r = 1.0 + 0.16 * (a * 2.0 + 0.7).sin() * b.sin() + 0.10 * (b * 3.0).cos();
        (
            Vec3::new(
                a.cos() * b.sin() * r * 1.25,
                b.cos() * r * 0.8,
                a.sin() * b.sin() * r,
            ),
            [u * 0.1, v * 0.06],
        )
    };
    let mut pile = InstancedMesh::from_matrices(
        Geometry::custom(outwards(sheet(12, 8, lump))),
        set.mats.formed.with_roughness(0.55),
        stones.map(|(size, ..)| Mat4::from_scale_rotation_translation(Vec3::splat(size), tip, at)),
    )
    .with_name("mixer-stones")
    .with_cast_shadow(false);
    for k in 0..STONES {
        let grey = [0x9c968a, 0x7f7b74, 0xb0a996][k % 3];
        pile.set_color_at(k, StandardMaterial::from_hex(grey).color);
    }
    let pile = set.scene.add_instanced_mesh(pile);
    set.probe_lit.push(pile);
    let frame = Frame { tip, at, up, low };
    set.animators
        .push(tumble(drum, slurry, pile, stones, frame));
}

/// Turns the faces of a closed lump outwards.
fn outwards(mut mesh: MeshData) -> MeshData {
    for v in &mut mesh.vertices {
        if Vec3::from(v.normal).dot(Vec3::from(v.pos)) < 0.0 {
            v.normal = (-Vec3::from(v.normal)).to_array();
        }
    }
    kit::fix_winding(&mut mesh);
    mesh
}

/// How the drum lies, and which way is up, down the slope and along it in its own terms.
#[derive(Clone, Copy)]
struct Frame {
    tip: Quat,
    at: Vec3,
    up: Vec3,
    low: Vec3,
}

/// Moves what is in the drum by how fast that goes round.
fn tumble(
    drum: NodeId,
    slurry: NodeId,
    pile: NodeId,
    stones: [(f32, f32, f32); STONES],
    frame: Frame,
) -> Animator {
    let (mut turned, mut gone, mut pace, mut last) = (0.0_f32, 0.0_f32, 0.0_f32, 0.0_f32);
    Box::new(move |scene: &mut Scene, time: f32| {
        let dt = (time - last).clamp(0.0, 0.25);
        last = time;
        let Some(now) = scene.graph().node(drum).map(|n| n.transform.rotation) else {
            return;
        };
        // How far round it is, about its own axis.
        let own = frame.tip.inverse() * now;
        let angle = 2.0 * own.y.atan2(own.w);
        let step = (angle - turned + PI).rem_euclid(TAU) - PI;
        turned = angle;
        gone += step;
        if dt > 0.0 {
            // What is in it takes a moment to be dragged along, and one to come to rest.
            let speed = (step / dt).abs().min(8.0);
            pace += (speed - pace) * (1.0 - (-dt * 3.2).exp());
        }
        let drag = smooth(0.0, 4.5, pace);
        let sway = 0.05 * (time * 7.0).sin() * drag;
        // It climbs the rising side: the whole surface leans about the axis of the drum.
        let lean = Quat::from_rotation_y(0.52 * drag + sway);
        if let Some(t) = scene.transform_mut(slurry) {
            t.rotation = frame.tip * lean;
        }
        if let Some(look) = scene.shader_mut(slurry) {
            look.uniforms[0] = [gone, drag, 0.0, 0.0];
        }
        // Down the surface as it leans now, and across that.
        let up = lean * frame.up;
        let rest = lean * frame.low;
        let runs = (up * Vec3::dot(up, frame.up) - frame.up).normalize_or(rest);
        let runs = rest.lerp(runs, smooth(0.05, 0.4, drag)).normalize_or(rest);
        let across = runs.cross(up);
        let middle = lean * (Vec3::Y * (LEVEL / frame.up.y));
        let Some(pile) = scene.instanced_mesh_mut(pile) else {
            return;
        };
        for (n, (size, start, aside)) in stones.iter().enumerate() {
            let k = n as f32;
            // Dragged up under the surface, out of it at the top, and down over it in hops.
            let round = (start + gone * (0.16 + 0.012 * k) + k * 0.31).rem_euclid(1.0);
            let (down, high) = if round < 0.30 {
                (1.0 - 2.0 * round / 0.30, -0.07)
            } else {
                let s = (round - 0.30) / 0.70;
                let hop = (s * PI * 3.0).sin().abs() * (1.0 - s) * 0.050;
                let out = smooth(0.0, 0.08, s) * smooth(1.0, 0.94, s);
                (
                    -1.0 + 2.0 * s * s.sqrt(),
                    hop - 0.07 * (1.0 - out) + size * 0.35,
                )
            };
            let tumbling = middle + runs * (down * 0.155) + across * (aside * 1.1) + up * high;
            // At rest they lie at the low side, half out of it.
            let lies = middle
                + rest * (0.12 + 0.035 * (k * 2.4).sin())
                + rest.cross(up) * (0.030 * (k - 5.0) * 0.9)
                + up * (size * 0.25);
            let p = lies.lerp(tumbling, smooth(0.0, 0.5, drag));
            let turn = frame.tip
                * Quat::from_rotation_y(gone * 0.9 + k)
                * Quat::from_rotation_x(gone * 2.6 * (k % 2.0 + 0.6) + FRAC_PI_2 * start);
            pile.set_matrix_at(
                n,
                Mat4::from_scale_rotation_translation(
                    Vec3::splat(*size),
                    turn,
                    frame.at + frame.tip * p,
                ),
            );
        }
    })
}

/// Wet cement: folds that go round with the drum and break where it falls back over itself.
/// `u` is the angle round the middle of its surface, `v` how near to the wall. Uniforms: 0 = (how far
/// the drum has turned, how hard it drags); 1, 2 = up and down the slope as the drum lies; 3 = the
/// lamp over the table and how bright it is here.
const SLURRY_WGSL: &str = r#"
fn hash21(p: vec2<f32>) -> f32 {
    var q = fract(vec3<f32>(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash21(i), hash21(i + vec2<f32>(1.0, 0.0)), u.x),
               mix(hash21(i + vec2<f32>(0.0, 1.0)), hash21(i + vec2<f32>(1.0, 1.0)), u.x), u.y);
}
// The height of it, in centimetres or so: long folds across the way it is dragged, curdled edges.
fn folds(q: vec2<f32>, turned: f32, drag: f32) -> f32 {
    let warp = noise2(q * 7.0 + vec2<f32>(turned * 0.35, 3.0)) * 2.0 - 1.0;
    let wave = sin(q.y * 44.0 - turned * 3.1 + warp * 3.4 + q.x * 6.0);
    // Folds are round on top and sharp where two meet.
    let long = 1.0 - 2.0 * pow(0.5 - 0.5 * wave, 2.2);
    let curd = 1.0 - abs(noise2(q * vec2<f32>(38.0, 62.0) + vec2<f32>(warp * 1.6, -turned * 2.6)) * 2.0 - 1.0);
    let fine = noise2(q * 170.0 + vec2<f32>(0.0, -turned * 5.0));
    return long * mix(0.20, 0.55, drag) + curd * mix(0.40, 0.95, drag) + fine * mix(0.06, 0.15, drag);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let turned = model.custom[0].x;
    let drag = model.custom[0].y;
    let up = normalize((model.normal_mat * vec4<f32>(model.custom[1].xyz, 0.0)).xyz);
    let low = normalize((model.normal_mat * vec4<f32>(model.custom[2].xyz, 0.0)).xyz);
    let side = cross(low, up);
    let q = vec2<f32>(cos(in.uv.x), sin(in.uv.x)) * in.uv.y * 0.30;
    let e = 0.0025;
    let h = folds(q, turned, drag);
    let dx = folds(q + vec2<f32>(e, 0.0), turned, drag) - h;
    let dy = folds(q + vec2<f32>(0.0, e), turned, drag) - h;
    let n = normalize(up - (low * dx + side * dy) * 0.0062 / e);
    let p = in.world_pos;
    let view = normalize(p - scene.camera_pos.xyz);
    let to = model.custom[3].xyz - p;
    let l = normalize(to);
    let lamp = vec3<f32>(1.0, 0.52, 0.20) * model.custom[3].w / (dot(to, to) * 3.14);
    // Hollows are darker; what has just broken over is paler with air.
    let deep = smoothstep(-0.4, 1.3, h);
    let pale = smoothstep(0.75, 1.35, h) * drag;
    let body = mix(vec3<f32>(0.10, 0.098, 0.092), vec3<f32>(0.46, 0.45, 0.42), 0.15 + 0.85 * deep) * (1.0 + 0.45 * pale);
    let room = relic_probe_light(p, n);
    let half = normalize(l - view);
    let shine = pow(max(dot(n, half), 0.0), 46.0) * 1.6;
    let sky = pow(1.0 - clamp(-dot(view, n), 0.0, 1.0), 3.0);
    let glint = smoothstep(0.80, 0.97, dot(reflect(view, n), normalize(vec3<f32>(0.2, 1.0, -0.15))));
    let wall = smoothstep(1.0, 0.90, in.uv.y) * 0.4 + 0.6;
    let seen = body * (room * 0.85 + lamp * max(dot(n, l), 0.0)) * wall
        + lamp * shine * 0.22 + relic_probe_light(p, up) * (0.10 * sky + 0.65 * glint);
    return vec4<f32>(seen, 1.0);
}
"#;
