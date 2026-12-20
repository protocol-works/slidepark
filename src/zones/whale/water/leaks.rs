//! What gets out at the joints as the pressure comes: threads of clear water that arc under their
//! own weight, neck, twist round each other and come apart into drops, and the splash they make.
//!
//! A thread is a ribbon whose every point left the joint at a moment of its own, with the pressure
//! there was then, so a knock in the pipe runs out along it. What is drawn on the ribbon goes by
//! that moment too: a neck or a drop, once made, stays what it is and falls as water does.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::kit::Rng;
use super::super::pipes::{self, RUN};
use super::super::{WALL_Z, lamps};
use super::{JOINTS, reaches};

/// Threads at every joint. The first are cords of several strands, which go on for longer.
const THREADS: usize = 9;
const CORDS: usize = 2;
/// Places along a thread.
const STEPS: usize = 56;

/// One thread: where it comes out and which way.
struct Thread {
    from: Vec3,
    way: Vec3,
    /// How fast at full pressure.
    speed: f32,
}

/// The speed of thread `id`, which the shader works out the same way.
fn speed(id: usize) -> f32 {
    let own = (id as f32 * 0.618_034).fract();
    if id % THREADS < CORDS {
        1.7 + 1.1 * own
    } else {
        1.5 + 2.3 * own
    }
}

/// All of them, joint by joint. Every joint has one place where the gasket gave.
fn threads() -> Vec<Thread> {
    let mut rng = Rng::new(404);
    let mut out = Vec::new();
    for (j, x) in JOINTS.into_iter().enumerate() {
        // Round the flange from straight out into the room: up is positive.
        let worst = rng.range(-0.45, 1.05);
        let lean = rng.jitter(0.45);
        for k in 0..THREADS {
            // Six from the worst place, the rest from anywhere on the near side.
            let (a, tilt) = if k < 6 {
                (worst + rng.jitter(0.34), lean + rng.jitter(0.20))
            } else {
                (rng.range(-0.9, 1.5), rng.jitter(0.65))
            };
            let round = Vec3::new(0.0, a.sin(), a.cos());
            out.push(Thread {
                from: pipes::on(x) + round * 0.186 + Vec3::X * rng.jitter(0.012),
                way: (round + Vec3::X * tilt).normalize(),
                speed: speed(j * THREADS + k),
            });
        }
    }
    out
}

/// How long a thread is in the air at full pressure before it is on the floor.
fn falls(t: &Thread) -> f32 {
    let up = t.way.y * t.speed;
    (up + (up * up + 19.6 * t.from.y).sqrt()) / 9.8
}

/// Where most of what joint `j` lets by comes down, on the floor.
pub(super) fn lands(j: usize) -> Vec3 {
    let all = threads();
    let own = &all[j * THREADS..j * THREADS + CORDS];
    let sum = own.iter().fold(Vec3::ZERO, |sum, t| {
        sum + t.from + t.way * (t.speed * falls(t) * 0.9)
    });
    let middle = sum / own.len() as f32;
    middle.with_y(0.0).max(Vec3::new(-20.0, 0.0, RUN.1))
}

/// The ribbons, and a card for the splash of every cord. The place is where a thread starts, the
/// normal its way; `u` says which thread and which edge of it, `v` how far along it is in time.
/// For a card `u` is a thousand and more.
pub(super) fn mesh() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (id, t) in threads().iter().enumerate() {
        ribbon(&mut mesh, (id, t.from, t.way), id % THREADS < CORDS);
    }
    mesh
}

/// Thread `id` from its start along its way, with a card for its splash or not.
fn ribbon(mesh: &mut MeshData, (id, from, way): (usize, Vec3, Vec3), splashes: bool) {
    let base = mesh.vertices.len() as u16;
    for k in 0..=STEPS {
        for side in 0..2 {
            mesh.vertices.push(Vertex::new(
                from.to_array(),
                way.to_array(),
                [(id * 2 + side) as f32, k as f32 / STEPS as f32],
            ));
        }
    }
    for k in 0..STEPS as u16 {
        let j = base + 2 * k;
        mesh.indices.extend([j, j + 1, j + 2, j + 2, j + 1, j + 3]);
    }
    if splashes {
        let base = mesh.vertices.len() as u16;
        for corner in 0..4 {
            mesh.vertices.push(Vertex::new(
                from.to_array(),
                way.to_array(),
                [1000.0 + (id * 4 + corner) as f32, 1.0],
            ));
        }
        mesh.indices.extend([0, 1, 2, 2, 1, 3].map(|i| base + i));
    }
}

/// Its look, for a room whose light at the run is `room`.
pub(super) fn look(room: Vec3) -> ShaderMaterial {
    let lamp = lamps::BY_THE_RUN.extend(lamps::BY_THE_RUN_POWER);
    let mut look = ShaderMaterial::new(format!("{THREAD_WGSL}{LEAK_WGSL}"))
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(0, [0.0, CORDS as f32, 0.0, -WALL_Z])
        .with_uniform(1, lamp.to_array())
        .with_uniform(2, room.extend(THREADS as f32).to_array());
    for (slot, x) in look.uniforms[4..].iter_mut().zip(JOINTS) {
        *slot = [reaches(x), x, 0.0, 0.0];
    }
    look
}

/// Uniforms: 0 = (seconds since the valve, how many of a joint's threads are cords, -, the wall);
/// 1 = the lamp and its power; 2 = the light of the room and how many threads a joint has; 4.. = when
/// the water gets to each joint.
const LEAK_WGSL: &str = r#"
fn cord(id: f32) -> f32 { return step(id % model.custom[2].w, model.custom[0].y - 0.5); }
// How hard thread `id` is pressed out `age` after the water got there: a burst, knocks from the
// air in the pipe, then the rubber swells and it dies down, each in its own time.
fn press(age: f32, id: f32) -> f32 {
    if (age <= 0.0) { return 0.0; }
    let own = hash11(id * 3.1);
    let late = 0.35 * own * own;
    let a = age - late;
    let burst = smoothstep(0.0, 0.12, a) * (0.60 + 0.40 * exp(-max(a - 0.7, 0.0) * 1.1));
    let knock = 1.0 + 0.11 * sin(a * 17.0 + own * 6.0) * exp(-a * 1.1) + 0.06 * (noise1(age * 5.0 + id * 5.0) - 0.5);
    let lasts = mix(1.5 + 2.2 * own, 4.6 + 1.6 * own, cord(id));
    return burst * knock * (1.0 - smoothstep(lasts, lasts + 1.4 + 0.9 * own, a));
}
fn quick(id: f32) -> f32 {
    let own = fract(id * 0.618034);
    return mix(1.5 + 2.3 * own, 1.7 + 1.1 * own, cord(id));
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let now = model.custom[0].x;
    let way = unfold(v.normal_oct);
    var out: VertOut;
    let card = v.uv.x > 999.0;
    let n = round(select(v.uv.x, v.uv.x - 1000.0, card));
    let id = floor(n / select(2.0, 4.0, card));
    let age = now - model.custom[4 + i32(floor(id / model.custom[2].w))].x;
    let speed = quick(id);
    let up = way.y * speed;
    let fall = (up + sqrt(up * up + 19.6 * v.pos.y)) / 9.8;
    if (card) {
        let pressed = press(age - v.uv.y * fall, id);
        let lift = up * pressed;
        let t = (lift + sqrt(lift * lift + 19.6 * v.pos.y)) / 9.8;
        let at = (v.pos + way * speed * pressed * t) * vec3<f32>(1.0, 0.0, 1.0) + vec3<f32>(0.0, 0.014, 0.0);
        // It stands a little nearer than the place, or the floor would hide its foot.
        let to = scene.camera_pos.xyz - at;
        let far = length(to);
        let near = min(0.35, far * 0.3);
        let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), to));
        let y = normalize(cross(to, x));
        let corner = n - id * 4.0;
        let q = vec2<f32>((corner % 2.0) * 2.0 - 1.0, floor(corner / 2.0) * 2.0 - 1.0) * vec2<f32>(0.34, 0.26);
        out.world_pos = at + to * (near / far) + (x * q.x + y * q.y) * (1.0 - near / far);
        out.at = vec4<f32>(q, 0.0, pressed);
        out.who = vec4<f32>(id, now, 1.0, 1.0);
        out.side = at;
        out.goes = way;
    } else {
        let side = (n - id * 2.0) * 2.0 - 1.0;
        let t = v.uv.y * fall;
        let pressed = press(age - t, id);
        // Where what left later is much faster or slower the thread is pulled apart: no line of
        // water runs from one to the other.
        let jump = abs(press(age - t + 0.015, id) - press(age - t - 0.015, id)) / 0.03;
        // It sways a little at the mouth, and so does all that has left it since.
        let left = now - t;
        let off = vec3<f32>(noise1(left * 3.0 + id) - 0.5, noise1(left * 2.6 + id * 2.0) - 0.5, 0.0) * 0.10;
        let fast = normalize(way + off) * speed * max(pressed, 0.05);
        let p = v.pos + fast * t - vec3<f32>(0.0, 4.9 * t * t, 0.0);
        let goes = fast - vec3<f32>(0.0, 9.8 * t, 0.0);
        let see = normalize(p - scene.camera_pos.xyz);
        let across = normalize(cross(goes, see) + vec3<f32>(1e-5, 0.0, 0.0));
        let wide = 0.012 + 0.065 * smoothstep(0.02, 0.60, t);
        out.world_pos = p + across * side * wide;
        out.at = vec4<f32>(side * wide, t, length(goes), pressed);
        out.who = vec4<f32>(id, left, 0.0, 1.0 - smoothstep(0.5, 1.5, t * jump));
        out.side = across;
        out.goes = goes / max(length(goes), 1e-3);
    }
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let px = max(length(fwidth(p)) * 0.72, 1e-5);
    let pressed = in.at.w;
    if (pressed < 0.03) { discard; }
    let to = model.custom[1].xyz - p;
    let d2 = dot(to, to);
    let lamp = to / sqrt(d2);
    let power = vec3<f32>(1.0, 0.62, 0.34) * model.custom[1].w / (d2 * 3.14);
    let view = normalize(p - scene.camera_pos.xyz);
    var sum = vec4<f32>(0.0);
    let id = in.who.x;
    if (in.who.z > 0.5) {
        // Drops thrown up where a cord comes down, each on an arc of its own.
        let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), -view));
        let y = normalize(cross(-view, x));
        for (var i = 0; i < 18; i++) {
            let k = f32(i) + id * 18.0;
            let every = 0.20 + 0.26 * hash11(k * 1.3);
            let beat = in.who.y / every + hash11(k * 2.9);
            let turn = floor(beat);
            let h = hash11(k * 7.1 + turn * 1.37);
            let h2 = hash11(k * 3.7 + turn * 2.11);
            let t = fract(beat) * every;
            let a = 6.2832 * h + 0.4;
            let out_fast = (0.15 + 0.95 * h2 * h2) * pressed;
            let start = vec3<f32>(cos(a), 0.0, sin(a) * 0.8) * out_fast + in.goes * vec3<f32>(0.35, 0.0, 0.35);
            let rise = (0.45 + 1.15 * hash11(k + turn * 3.3)) * pressed;
            let high = rise * t - 4.9 * t * t;
            if (high < 0.0) { continue; }
            let o = start * t + vec3<f32>(0.0, high, 0.0);
            let move3 = start + vec3<f32>(0.0, rise - 9.8 * t, 0.0);
            let at = vec2<f32>(dot(o, x), dot(o, y));
            let goes = vec2<f32>(dot(move3, x), dot(move3, y));
            let fast = length(goes);
            let dir = goes / max(fast, 1e-3);
            let r = mix(0.0007, 0.0026, h * h * h2);
            let d = in.at.xy - at;
            let along = dot(d, dir) / (r + 0.0021 * fast);
            if (abs(along) >= 1.0) { continue; }
            let wide = r * sqrt(1.0 - along * along);
            let seen = max(wide, 0.42 * px);
            let across = dot(d, vec2<f32>(-dir.y, dir.x));
            let cover = clamp((seen - abs(across)) / px + 0.5, 0.0, 1.0) * sqrt(wide / seen);
            if (cover < 0.01) { continue; }
            let c = clamp(across / seen, -1.0, 1.0);
            let skin = vec2<f32>(-dir.y, dir.x) * c + dir * along * 0.6;
            let n = normalize(x * skin.x + y * skin.y - view * sqrt(max(1.0 - dot(skin, skin), 0.02)));
            sum = over(sum, water(n, view, cover, lamp, power));
        }
    } else {
        if (p.y < 0.012 || p.z < model.custom[0].w + 0.006) { discard; }
        let x = in.at.x;
        let t = in.at.y;
        let left = in.who.y;
        let seed = id * 7.31;
        let goes = normalize(in.goes);
        let side = normalize(in.side);
        let thick = cord(id);
        for (var i = 0; i < 3; i++) {
            let k = f32(i);
            // The strands of a cord go round each other and drift apart; a fine one has a lesser
            // one by it and the dust that comes off both.
            let turn = (0.0028 + 0.010 * smoothstep(0.05, 0.40, t)) * sin(left * (19.0 + 7.0 * k) + k * 2.1 + seed) * thick;
            let r0 = mix(0.0017 / (1.0 + 0.9 * k), 0.0036 / (1.0 + 0.45 * k), thick) * (0.6 + 0.4 * pressed);
            let rate = mix(120.0 + 75.0 * k, 60.0 + 31.0 * k, thick);
            let whole = mix(0.09, 0.24, thick) / (1.0 + 0.6 * k);
            let loose = mix(0.10, 0.07, thick) * (1.0 + 1.1 * k);
            let s = strand(x - turn, left, t, in.at.z, seed + k * 7.7, r0, rate, whole, loose, px);
            if (s.x < 0.01) { continue; }
            let skin = side * s.y + goes * s.z * 0.65;
            let n = normalize(skin - view * sqrt(max(1.0 - dot(skin, skin), 0.02)));
            sum = over(sum, water(n, view, s.x, lamp, power));
        }
        sum.a *= in.who.w;
    }
    let alpha = sum.a * smoothstep(0.03, 0.12, pressed);
    if (alpha < 0.01) { discard; }
    return vec4<f32>(sum.rgb, alpha);
}
"#;

/// What every shader of thrown water starts with. Uniform 1 is the lamp it catches and its power, 2
/// the light of the room.
pub(super) const THREAD_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertIn { @location(0) pos: vec3<f32>, @location(1) normal_oct: vec2<f32>, @location(2) uv: vec2<f32> };
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    // Metres across, seconds in the air, how fast, how hard it was pressed out.
    @location(1) at: vec4<f32>,
    // Which thread, when it left, 1 for a splash, how sure it is to be one piece.
    @location(2) who: vec4<f32>,
    // Across the ribbon; for a splash, the place it comes from.
    @location(3) side: vec3<f32>,
    // The way it goes.
    @location(4) goes: vec3<f32>,
};
fn hash11(n: f32) -> f32 { return fract(sin(n * 91.3458 + 1.7) * 47453.5453); }
fn noise1(x: f32) -> f32 {
    let i = floor(x);
    let f = fract(x);
    return mix(hash11(i), hash11(i + 1.0), f * f * (3.0 - 2.0 * f));
}
fn unfold(e: vec2<f32>) -> vec3<f32> {
    var n = vec3<f32>(e.x, e.y, 1.0 - abs(e.x) - abs(e.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}
// What one sees in the direction `d`: the bright roof, dark walls, the wet floor, and the lamp.
fn around(d: vec3<f32>, lamp: vec3<f32>, power: vec3<f32>) -> vec3<f32> {
    let room = model.custom[2].rgb;
    let sky = smoothstep(0.30, 0.85, d.y);
    let wall = 0.42 + 0.30 * smoothstep(-0.5, 0.3, d.y);
    return room * (wall + 2.3 * sky) + power * (0.18 + 3.0 * pow(max(dot(d, lamp), 0.0), 24.0));
}
// Clear water whose skin there has the normal `n`: light comes through it bent, its edges are
// dark, and a lamp or the sky stands in it as a point. `cover` is how much of the pixel it fills.
fn water(n: vec3<f32>, view: vec3<f32>, cover: f32, lamp: vec3<f32>, power: vec3<f32>) -> vec4<f32> {
    let facing = clamp(-dot(n, view), 0.0, 1.0);
    let skim = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
    let mirror = reflect(view, n);
    let bent = normalize(view - (n + view * facing) * 1.25);
    let edge = smoothstep(0.90, 0.35, facing);
    let spark = pow(max(dot(mirror, lamp), 0.0), 70.0);
    let sky = pow(max(mirror.y, 0.0), 30.0) * 0.5;
    let seen = around(bent, lamp, power) * (1.0 - skim) * (1.0 - 0.62 * edge) + around(mirror, lamp, power) * skim
        + power * spark * 9.0 + model.custom[2].rgb * sky * 5.0;
    return vec4<f32>(seen, cover * clamp(0.30 + 0.52 * edge + spark + sky, 0.0, 0.96));
}
// How long a shutter draws a drop out, and the share of them that are lost to spray.
var<private> SHUTTER: f32 = 0.0021;
var<private> LOST: f32 = 0.12;
// One strand: `r` thick as it leaves, waves on it `rate` to the second, whole for about `whole`
// seconds. Gives how much it covers, where across it (-1..1) and where along a drop.
fn strand(x: f32, left: f32, t: f32, speed: f32, seed: f32, r0: f32, rate: f32, whole: f32, loose: f32, px: f32) -> vec3<f32> {
    let c = left * rate;
    let ph = c + 0.67 * (noise1(c * 0.61 + seed) - 0.5);
    let bead = floor(ph);
    let w = ph - bead - 0.5;
    let q = hash11(bead + seed * 3.3);
    let q2 = hash11(bead * 1.7 + seed);
    let q3 = hash11(bead * 2.3 + seed * 1.9);
    let own = whole * (0.75 + 0.6 * noise1(c * 0.23 + seed * 2.1));
    let apart = smoothstep(own * 0.92, own * 1.5, t);
    if (apart > 0.5 && q < LOST) { return vec3<f32>(0.0); }
    // Still joined: the waves on it grow, and it turns, for what comes out is not round.
    let grow = pow(clamp(t / own, 0.0, 1.0), 2.2) * 0.97;
    let joined = r0 / sqrt(1.0 + 2.2 * t) * (1.0 + grow * cos(w * 6.2832) * (0.75 + 0.5 * q))
        * (1.0 + 0.28 * cos(c * 1.7 + seed) * exp(-t * 9.0));
    // Come apart: drops of many sizes, drawn out along their way as a shutter sees them.
    let big = r0 * (0.70 + 1.15 * q * q);
    let along = (w - (q2 - 0.5) * 0.35) / rate * speed / ((big + SHUTTER * speed) * (2.2 - 1.2 * apart));
    let r = mix(joined, big * sqrt(max(1.0 - along * along, 0.0)), apart);
    let aside = (q3 - 0.5) * 2.0 * loose * max(t - own, 0.0) + (noise1(left * 13.0 + seed * 5.0) - 0.5) * 0.030 * smoothstep(0.02, 0.35, t);
    let d = x - aside;
    // Thinner than a pixel it still catches the light.
    let seen = max(r, 0.42 * px);
    let cover = clamp((seen - abs(d)) / px + 0.5, 0.0, 1.0) * sqrt(clamp(r / seen, 0.0, 1.0)) * step(1e-5, r);
    return vec3<f32>(cover, clamp(d / max(seen, 1e-5), -1.0, 1.0), along * step(0.5, apart));
}
fn over(below: vec4<f32>, top: vec4<f32>) -> vec4<f32> {
    let a = top.a + below.a * (1.0 - top.a);
    return vec4<f32>((top.rgb * top.a + below.rgb * below.a * (1.0 - top.a)) / max(a, 1e-4), a);
}
"#;

#[cfg(test)]
mod check {
    use super::*;

    /// Every thread leaves the pipe towards the room and comes down in front of the wall.
    #[test]
    fn they_spray_into_the_room() {
        let all = threads();
        assert_eq!(all.len(), JOINTS.len() * THREADS);
        for t in &all {
            assert!(t.way.z > 0.0 || t.way.y > 0.9, "{}", t.way);
            let end = t.from + t.way * (t.speed * falls(t));
            assert!(end.z > -WALL_Z + 0.2 && end.z < -WALL_Z + 5.0, "{end}");
        }
        for (j, x) in JOINTS.iter().enumerate() {
            assert!((lands(j).x - x).abs() < 1.1, "{}", lands(j));
        }
    }
}
