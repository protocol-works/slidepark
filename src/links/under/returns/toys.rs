//! A duck, a ring and a ball that are on their way down too. They keep just ahead of the rider
//! and do not mind which part of the bore is the floor.

use std::f32::consts::TAU;

use relic::core::{Vertex, torus_mesh};
use relic::prelude::*;

use super::bore::ROUND;
use super::stretch::{PLACE_WGSL, Stretch, WALL_LAMPS_WGSL};
use crate::interact::kit::Parts;
use crate::links::meshkit::Batch;
use crate::sea::COMMON_WGSL;

/// How one of them goes: metres ahead of the rider; where it waits and where it stays, in metres
/// from either end; where in between it starts and ends its way round the bore, and how many
/// times round that is, to the right when positive; and how high its middle is off the wall.
#[derive(Clone, Copy, Debug)]
pub(super) struct Way {
    lead: f32,
    waits: f32,
    stays: f32,
    round: (f32, f32),
    turns: f32,
    high: f32,
}

const DUCK: Way = Way {
    lead: 1.75,
    waits: 3.4,
    stays: 3.2,
    round: (7.0, 25.0),
    turns: 1.0,
    high: 0.115,
};
const RING: Way = Way {
    lead: 3.05,
    waits: 5.4,
    stays: 1.4,
    round: (6.0, 19.0),
    turns: 1.5,
    high: 0.085,
};
const BALL: Way = Way {
    lead: 2.35,
    waits: 4.4,
    stays: 2.35,
    round: (8.5, 24.4),
    turns: -1.0,
    high: 0.170,
};

impl Way {
    fn uniforms(&self, spin: f32) -> [[f32; 4]; 2] {
        [
            [self.lead, self.waits, self.stays, self.high],
            [self.round.0, self.round.1, self.turns, spin],
        ]
    }

    /// Where along the stretch it is when the rider is at `on`, as in the shader.
    #[cfg(test)]
    fn at(&self, on: f32, length: f32) -> f32 {
        let soft = |x: f32| {
            if x > 8.0 {
                x
            } else {
                (1.0 + (x * 2.5).exp()).ln() / 2.5
            }
        };
        let s = self.waits + soft(on + self.lead - self.waits);
        let end = length - self.stays;
        end - soft(end - s)
    }
}

/// Uniforms 6 and 7 = the [`Way`], `w` of 7 = what it does of itself: 0 sits, 1 spins flat on the
/// water, 2 rolls.
const WAY_WGSL: &str = r#"
fn soft(x: f32) -> f32 {
    return log(1.0 + exp(min(x, 12.0) * 2.5)) / 2.5 + max(x - 12.0, 0.0);
}
fn gone() -> f32 {
    let on = dot(scene.camera_pos.xyz - model.custom[1].xyz, model.custom[2].xyz);
    let w = model.custom[6];
    let s = w.y + soft(on + w.x - w.y);
    let end = model.custom[2].w - w.z;
    return end - soft(end - s);
}
fn round_at(s: f32) -> f32 {
    let w = model.custom[7];
    return 6.2831853 * w.z * smoothstep(w.x, w.y, s) + 0.10 * sin(s * 0.9 + w.x);
}
struct Pose { at: vec3<f32>, ahead: vec3<f32>, up: vec3<f32>, s: f32 };
fn pose() -> Pose {
    let t = scene.time.x;
    let s = gone() + 0.05 * sin(t * 1.3 + model.custom[7].x);
    let r = model.custom[3].w - model.custom[6].w;
    let phi = round_at(s);
    let at = spot(s, phi, r);
    let next = spot(s + 0.06, round_at(s + 0.06), r);
    let up = normalize(spot(s, phi, 0.0) - at);
    let way = normalize(next - at);
    return Pose(at, normalize(way - up * dot(way, up)), up, s);
}
"#;

/// `uv.x` = the part's number, `uv.y` = how much of the light gets into a fold of it.
pub(super) const TOY_WGSL: &str = r#"
struct ToyOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // Where on the toy, and which way it faces there.
    @location(3) spot: vec3<f32>,
    @location(4) faces: vec3<f32>,
};
"#;
/// Where it is and how it is turned.
const TURNED_WGSL: &str = r#"
// From the toy's own axes to its turned ones.
fn turned(v: vec3<f32>, me: Pose) -> vec3<f32> {
    let t = scene.time.x;
    let does = model.custom[7].w;
    var p = v;
    // The duck comes about as it goes, to see who is behind it, and looks ahead again at the end.
    var angle = me.s * 0.193 + 0.10 * sin(t * 2.1);
    if (does == 1.0) { angle = me.s * 0.55 + t * 0.25; }
    if (does == 2.0) {
        // Rolling forwards, by as much as it has come.
        let a = me.s / model.custom[6].w;
        let c = cos(a);
        let s = sin(a);
        p = vec3<f32>(p.x, p.y * c - p.z * s, p.y * s + p.z * c);
        angle = 0.5;
    }
    let c = cos(angle);
    let s = sin(angle);
    p = vec3<f32>(p.x * c + p.z * s, p.y, -p.x * s + p.z * c);
    // It nods over the ripples.
    let nod = 0.07 * sin(t * 5.3 + me.s * 2.0) * step(does, 1.5);
    return vec3<f32>(p.x, p.y - p.z * nod, p.z + p.y * nod);
}
@vertex
fn vs_main(v: VertIn) -> ToyOut {
    let me = pose();
    let faces = unpacked(v.normal_oct);
    let p = turned(v.pos, me);
    let n = turned(faces, me);
    let side = cross(me.ahead, me.up);
    let at = me.at + side * p.x + me.up * (p.y + 0.006 * sin(scene.time.x * 6.1)) + me.ahead * p.z;
    let flat = shown(at, side * n.x + me.up * n.y + me.ahead * n.z, v.uv);
    return ToyOut(flat.clip_pos, flat.world_pos, flat.world_normal, v.uv, v.pos, faces);
}
"#;
/// What it looks like.
pub(super) const PLASTIC_WGSL: &str = r#"
// A pattern laid on from the three sides and blended, `k` times to the metre.
fn around(p: vec3<f32>, faces: vec3<f32>, k: f32) -> f32 {
    var w = abs(faces);
    w = w * w * w;
    w /= w.x + w.y + w.z;
    return noise2(p.yz * k + 3.1) * w.x + noise2(p.xz * k + 7.7) * w.y + noise2(p.xy * k + 5.3) * w.z;
}
// How much of something `size` metres across is left at this distance.
fn kept(size: f32, pixel: f32) -> f32 { return smoothstep(1.6, 0.5, pixel / size); }
// The height of the plastic over its smooth shape, in metres, and how near a weld is.
fn relief(p: vec3<f32>, faces: vec3<f32>, does: f32, pixel: f32) -> vec2<f32> {
    var weld = 1.0;
    var h = 0.00022 * around(p, faces, 620.0) * kept(0.0016, pixel);
    // Blown up once and gone a little soft since.
    h += 0.0028 * around(p, faces, 21.0);
    if (does == 0.0) {
        // Two halves of a mould.
        weld = abs(p.x);
        h += 0.0011 * exp(-weld * weld / 0.0000035);
        // Feathers, pressed into the wing and the tail.
        let wing = smoothstep(0.094, 0.112, abs(p.x)) + smoothstep(-0.10, -0.15, p.z);
        h += 0.0007 * wing * sin(p.y * 150.0 + 700.0 * p.z * p.z) * kept(0.020, pixel);
    } else if (does == 1.0) {
        let turn = fract(atan2(p.z, p.x) / 6.2831853 + 1.0) * 8.0;
        let r = length(p.xz);
        weld = min(abs(fract(turn + 0.5) - 0.5) * 0.785 * r, abs(r - 0.142) + step(0.03, abs(p.y)));
        h += 0.0010 * exp(-weld * weld / 0.000006);
        // It puckers towards the weld round the inside, and at each seam.
        let pucker = smoothstep(0.235, 0.145, r);
        h += 0.0030 * pucker * sin(turn * 22.0 + 3.0 * noise2(vec2<f32>(turn * 3.0, 1.0))) * kept(0.02, pixel);
        h += 0.0011 * exp(-weld / 0.016) * sin(atan2(p.y, r - 0.225) * 21.0) * kept(0.012, pixel);
    } else {
        let turn = fract(atan2(p.z, p.y) / 6.2831853 + 1.0) * 6.0;
        let r = length(p.yz);
        weld = abs(fract(turn + 0.5) - 0.5) * 1.047 * r;
        h += 0.0013 * exp(-weld * weld / 0.000008);
        h += 0.0016 * exp(-weld / 0.013) * sin(p.x * 190.0 + floor(turn) * 2.0) * kept(0.016, pixel);
    }
    return vec2<f32>(h, weld);
}
@fragment
fn fs_main(in: ToyOut) -> @location(0) vec4<f32> {
    let part = i32(in.uv.x + 0.5);
    let does = model.custom[7].w;
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let pixel = length(fwidth(in.spot));
    let p = in.spot;
    let faces = normalize(in.faces);
    var albedo = vec3<f32>(0.80, 0.48, 0.012);
    if (part == 1) { albedo = vec3<f32>(0.66, 0.115, 0.022); }
    if (part == 2) { albedo = vec3<f32>(0.008); }
    if (part == 3) { albedo = vec3<f32>(0.70, 0.67, 0.57); }
    if (part == 4) { albedo = vec3<f32>(0.56, 0.040, 0.030); }
    if (part == 5) { albedo = vec3<f32>(0.020, 0.16, 0.36); }

    // The surface: its slope from the differences of its height across the pixel.
    let up = relief(p, faces, does, pixel);
    let sx = dpdx(in.world_pos);
    let sy = dpdy(in.world_pos);
    let smooth_n = normalize(in.world_normal);
    let a = cross(sy, smooth_n);
    let b = cross(smooth_n, sx);
    let area = dot(sx, a);
    let tilt = (a * dpdx(up.x) + b * dpdy(up.x)) * sign(area) / max(abs(area), 1e-9);
    let n = normalize(smooth_n - clamp(tilt, vec3<f32>(-0.7), vec3<f32>(0.7)));

    // Forty summers: bleached on top, scuffed, and dirt in every weld and fold.
    let cloud = around(p, faces, 13.0) * 0.6 + around(p, faces, 47.0) * 0.4;
    let pale = dot(albedo, vec3<f32>(0.35, 0.5, 0.15));
    albedo = mix(albedo, vec3<f32>(pale) * 0.6 + albedo * 0.75 + 0.03, 0.34 * smoothstep(0.35, 0.75, cloud) * smoothstep(-0.2, 0.7, faces.y));
    let scuff = smoothstep(0.66, 0.80, around(p * vec3<f32>(1.0, 4.0, 1.0), faces, 90.0)) * smoothstep(0.45, 0.65, around(p, faces, 17.0));
    albedo = mix(albedo, albedo * 0.6 + vec3<f32>(0.20, 0.19, 0.16), 0.45 * scuff * kept(0.008, pixel));
    let grime = smoothstep(0.38, 0.72, around(p, faces, 31.0) * 0.6 + around(p, faces, 140.0) * 0.4);
    let fold = 1.0 - in.uv.y;
    let dirt = clamp(exp(-up.y / 0.0045) * 0.42 + exp(-up.y / 0.02) * grime * 0.35 + fold * grime * 0.8 + 0.07 * grime, 0.0, 0.75) * step(0.5, abs(in.uv.x - 2.0));
    albedo = mix(albedo, vec3<f32>(0.075, 0.066, 0.030), dirt);

    // Water: a film up to where it last rocked, and drops over that.
    let line = -0.015 + 0.020 * (cloud - 0.5) + 0.05 * step(1.5, does);
    let film = select(smoothstep(line + 0.012, line - 0.004, p.y), 0.35 + 0.65 * smoothstep(0.4, 0.6, cloud), does > 1.5);
    let grid = vec2<f32>(p.x + p.z * 0.6, p.y + p.z * 0.35) * 105.0;
    let cell = floor(grid);
    let drop = length(fract(grid) - 0.5 - 0.4 * (hash22(cell) - 0.5)) / (0.16 + 0.22 * hash21(cell + 3.0));
    let bead = step(0.62, hash21(cell)) * smoothstep(1.0, 0.7, drop) * (1.0 - film) * kept(0.008, pixel);
    albedo *= 1.0 - 0.25 * film;
    let rough = clamp(0.40 + 0.22 * dirt + 0.12 * scuff + 0.10 * cloud - 0.30 * film - 0.28 * bead, 0.07, 0.8);

    // Thin plastic: light that falls on the far side comes through a little.
    let front = light_at(in.world_pos, n);
    let through = light_at(in.world_pos, -n);
    // The side to the wall is darker, wherever the wall is.
    let inward = place(in.world_pos).inward;
    let open = 0.40 + 0.72 * smoothstep(-0.95, 0.75, dot(n, inward));
    let shade = open * (0.25 + 0.75 * in.uv.y);
    let warm = albedo * albedo * 1.4;
    var color = (albedo * front * 1.12 + warm * through * 0.34) * shade;

    // The white bore stands in it, sharper the smoother it is, and each lamp as a spark.
    let r = reflect(-to_eye, n);
    let edge = pow(1.0 - max(dot(n, to_eye), 0.0), 5.0);
    let mirror = 0.04 + (1.0 - rough) * 0.75 * edge;
    let seen = light_at(in.world_pos, normalize(mix(r, n, rough * rough)));
    let clear = mix(0.35, 1.0, smoothstep(-0.8, 0.3, dot(r, inward))) * in.uv.y;
    color += seen * mirror * 1.5 * clear;
    let s = dot(in.world_pos - model.custom[1].xyz, model.custom[2].xyz);
    let near = floor((s - FIRST_LAMP) / model.custom[4].w + 0.5);
    let a2 = max(rough * rough * rough * rough, 0.00012);
    for (var i = -1; i <= 1; i++) {
        let k = near + f32(i);
        if (k < 0.0 || k >= lamp_count()) { continue; }
        let way = lamp(k) - in.world_pos;
        let l = normalize(way);
        let h = normalize(l + to_eye);
        let nh = max(dot(n, h), 0.0);
        let d = nh * nh * (a2 - 1.0) + 1.0;
        let spark = min(a2 / (d * d) * 0.030, 2.6) * step(0.0, dot(n, l));
        color += model.custom[4].rgb * spark * (0.4 + 0.6 * clear) / (0.5 + dot(way, way) * 0.30);
    }
    color += seen * bead * 0.22 * smoothstep(0.2, 0.9, drop);
    return vec4<f32>(color, 1.0);
}
"#;

/// The water it pushes aside. `pos` = across and behind it in metres.
const WAKE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let me = pose();
    let s = me.s - v.pos.z;
    let phi = round_at(s) + v.pos.x / model.custom[3].w;
    let at = spot(s, phi, model.custom[3].w - 0.016);
    return shown(at, normalize(spot(s, phi, 0.0) - at), vec2<f32>(v.pos.x, v.pos.z));
}
"#;
pub(super) const FOAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let behind = in.uv.y;
    let x = abs(in.uv.x);
    let wide = model.custom[0].x + max(behind, 0.0) * 0.16;
    // A bow wave that runs back as two lines, ripples between them, and wet wall.
    let line = exp(-pow((x - wide) / (0.012 + 0.012 * max(behind, 0.0)), 2.0));
    let chop = noise2(vec2<f32>(in.uv.x * 30.0, behind * 13.0 - t * 4.0)) * 0.6 + noise2(vec2<f32>(in.uv.x * 90.0, behind * 41.0 - t * 9.0)) * 0.4;
    let inner = smoothstep(wide, wide - 0.06, x) * smoothstep(0.62, 0.72, chop);
    let fade = smoothstep(-0.16, -0.08, behind) * smoothstep(1.3, 0.1, behind);
    let foam = (line * smoothstep(0.30, 0.62, chop) * 0.8 + inner * 0.7) * fade;
    let wet = smoothstep(wide + 0.02, wide - 0.03, x) * fade * 0.20;
    // It sits in its own shade.
    let shade = smoothstep(1.25, 0.45, length(in.uv / vec2<f32>(model.custom[0].x + 0.05, model.custom[0].x * 0.8 + 0.09)));
    let light = light_at(in.world_pos, in.world_normal);
    let dark = max(wet, shade * 0.62);
    let alpha = clamp(foam + dark, 0.0, 0.9);
    return vec4<f32>(light * mix(0.08, 0.80, foam / max(foam + dark, 0.001)), alpha);
}
"#;

/// Puts `mesh` into `parts` as part `number`; `dim` darkens it towards the bottom, where it sits
/// in its own shade.
fn dyed(parts: &mut Parts, mut mesh: MeshData, number: f32, dim: f32) {
    let low = mesh.vertices.iter().fold(f32::MAX, |m, v| m.min(v.pos[1]));
    let high = mesh.vertices.iter().fold(f32::MIN, |m, v| m.max(v.pos[1]));
    for v in &mut mesh.vertices {
        let up = (v.pos[1] - low) / (high - low).max(1e-4);
        v.uv = [number, 1.0 - dim * (1.0 - up)];
    }
    parts.add(&mesh, Mat4::IDENTITY);
}

/// A rubber duck, a foot and a bit long, facing `+Z`, its waterline a third of the way up.
pub(in crate::links::under) fn duck() -> MeshData {
    let mut all = Parts::new();
    let egg = |half: [f32; 3], at: [f32; 3], turn: Quat| {
        let mut part = Parts::new();
        part.egg(Vec3::from(half), Vec3::from(at), turn);
        part.mesh()
    };
    let tilt = Quat::from_rotation_x;
    for (half, at, turn) in [
        ([0.115, 0.088, 0.160], [0.0, -0.020, 0.0], Quat::IDENTITY),
        ([0.080, 0.078, 0.080], [0.0, 0.126, 0.078], Quat::IDENTITY),
        ([0.074, 0.060, 0.084], [0.0, 0.036, -0.128], tilt(-0.75)),
        ([0.058, 0.060, 0.058], [0.0, 0.052, 0.066], Quat::IDENTITY),
        ([0.022, 0.016, 0.040], [0.0, 0.200, 0.060], tilt(0.5)),
    ] {
        dyed(&mut all, egg(half, at, turn), 0.0, 0.35);
    }
    for side in [-1.0_f32, 1.0] {
        let turn = Quat::from_rotation_y(side * 0.2) * tilt(0.25);
        let wing = egg([0.028, 0.050, 0.094], [side * 0.102, 0.006, -0.024], turn);
        dyed(&mut all, wing, 0.0, 0.3);
        let turn = Quat::from_rotation_y(side * 0.45);
        let eye = egg([0.0135, 0.018, 0.009], [side * 0.041, 0.150, 0.142], turn);
        dyed(&mut all, eye, 2.0, 0.0);
    }
    for (half, at, lean) in [
        ([0.038, 0.013, 0.046], [0.0, 0.117, 0.158], 0.10),
        ([0.033, 0.010, 0.036], [0.0, 0.102, 0.152], 0.30),
    ] {
        dyed(&mut all, egg(half, at, tilt(lean)), 1.0, 0.25);
    }
    all.mesh()
}

/// A swimming ring in white and red, flat on the water.
pub(in crate::links::under) fn ring() -> MeshData {
    let mut mesh = torus_mesh(0.225, 0.085, 18, 80);
    for v in &mut mesh.vertices {
        let [x, y, z] = v.pos;
        let turn = (y.atan2(x) / TAU + 1.0).fract() * 8.0;
        let red = (turn as u32) % 2 == 1;
        // The plastic puckers at the weld round the inside.
        let inner = ((0.225 - x.hypot(y)) / 0.085).max(0.0);
        let pucker = 1.0 - 0.05 * inner * (turn * TAU * 4.0).sin();
        v.pos = [x / pucker, z, -y / pucker];
        let [a, b, c] = v.normal;
        v.normal = [a, c, -b];
        v.uv = [
            if red { 4.0 } else { 3.0 },
            0.72 + 0.28 * (0.5 + 0.5 * v.normal[1]),
        ];
    }
    mesh
}

/// A beach ball in six panels with a button at either end, its axis across the way it rolls.
pub(in crate::links::under) fn ball(radius: f32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    // Each panel has its own vertices, so that its edges are crisp.
    for panel in 0..6_u16 {
        let base = mesh.vertices.len() as u16;
        for j in 0..=20_u16 {
            for i in 0..=5_u16 {
                let a = (f32::from(panel) + f32::from(i) / 5.0) / 6.0 * TAU;
                let b = (f32::from(j) / 20.0 - 0.5) * std::f32::consts::PI;
                let n = Vec3::new(b.sin(), b.cos() * a.cos(), b.cos() * a.sin());
                // Drawn in a little along the welds.
                let weld = (f32::from(i) / 5.0 - 0.5).abs() * 2.0;
                let r = radius * (1.0 - 0.018 * weld.powi(4) * b.cos());
                let button = b.abs() > 1.36;
                let colour = [4.0, 3.0, 5.0, 3.0, 0.0, 3.0][usize::from(panel)];
                mesh.vertices.push(Vertex::new(
                    (n * r).to_array(),
                    n.to_array(),
                    [if button { 3.0 } else { colour }, 1.0 - 0.22 * weld.powi(6)],
                ));
            }
        }
        for j in 0..20 {
            for i in 0..5 {
                let a = base + j * 6 + i;
                mesh.indices.extend([a, a + 6, a + 1, a + 1, a + 6, a + 7]);
            }
        }
    }
    mesh
}

/// The surface a wake is drawn on, as places across and behind.
pub(super) fn wake() -> MeshData {
    let mut batch = Batch::new();
    for j in 0..26 {
        for i in 0..10 {
            let x = |i: i32| (i as f32 / 10.0 - 0.5) * 1.3;
            let z = |j: i32| -0.2 + 2.2 * j as f32 / 26.0;
            let p = [(i, j), (i + 1, j), (i + 1, j + 1), (i, j + 1)]
                .map(|(i, j)| Vec3::new(x(i), 0.0, z(j)));
            batch.quad(p, [[0.0; 2]; 4], Vec3::Y);
        }
    }
    batch.finish().pop().unwrap_or_default()
}

/// Sets them going in `stretch`.
pub(super) fn set_off(scene: &mut Scene, stretch: &Stretch) {
    let common = format!(
        "{}{COMMON_WGSL}{PLACE_WGSL}{WALL_LAMPS_WGSL}{WAY_WGSL}",
        super::super::first::BINDINGS_WGSL
    );
    let toy = ShaderMaterial::new(format!("{common}{TOY_WGSL}{TURNED_WGSL}{PLASTIC_WGSL}"))
        .with_double_sided(true);
    let water = ShaderMaterial::new(format!("{common}{WAKE_WGSL}{FOAM_WGSL}"))
        .with_double_sided(true)
        .with_depth_write(false)
        .transparent();
    for (mesh, way, does, wide, name) in [
        (duck(), DUCK, 0.0, 0.10, "toy-duck"),
        (ring(), RING, 1.0, 0.27, "toy-ring"),
        (ball(BALL.high), BALL, 2.0, 0.08, "toy-ball"),
    ] {
        let [a, b] = way.uniforms(does);
        let told = |material: &ShaderMaterial| {
            stretch
                .tell(material.clone())
                .with_uniform(0, [wide, 0.0, 0.0, 0.0])
                .with_uniform(4, ROUND)
                .with_uniform(6, a)
                .with_uniform(7, b)
        };
        for (mesh, material) in [(wake(), told(&water)), (mesh, told(&toy))] {
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_pickable(false)
                    .with_frustum_culled(false)
                    .with_cast_shadow(false),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One goes behind the other all the way, so they pass each other on the wall and never meet.
    #[test]
    fn the_toys_do_not_touch() {
        let length = 30.0;
        let long = |mesh: MeshData| {
            let reach = |v: &Vertex| Vec3::from(v.pos).with_y(0.0).length();
            mesh.vertices.iter().map(reach).fold(0.0, f32::max)
        };
        let row = [
            (DUCK, long(duck())),
            (BALL, long(ball(BALL.high))),
            (RING, long(ring())),
        ];
        for pair in row.windows(2) {
            let ((behind, a), (ahead, b)) = (pair[0], pair[1]);
            for on in (-200..600).map(|k| k as f32 * 0.1) {
                let gap = ahead.at(on, length) - behind.at(on, length);
                assert!(
                    gap > a + b,
                    "{behind:?} {ahead:?} at {on}: {gap} of {}",
                    a + b
                );
            }
        }
    }

    /// They stay inside the tiled stretch, go along with the rider in the middle of it, and never
    /// come closer to him than an arm's length while they are on their way.
    #[test]
    fn the_toys_keep_ahead_of_the_rider() {
        let length = 30.0;
        for way in [DUCK, RING, BALL] {
            for on in (-20..60).map(|k| k as f32) {
                let s = way.at(on, length);
                assert!(s >= way.waits - 0.01 && s <= length - way.stays + 0.01);
                if (way.waits..way.round.1 - way.lead).contains(&on) {
                    assert!(s - on > way.lead - 0.3, "{way:?} {on} {s}");
                }
            }
            // Upright on the floor or straight overhead at the end, not half way up a wall.
            assert!((way.turns * 2.0).fract().abs() < 1e-6);
        }
    }
}
