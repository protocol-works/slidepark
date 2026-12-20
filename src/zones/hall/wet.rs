//! Water: the stream that shows which slide is running, its spray and the light it throws into
//! the mouth, and what it leaves on the floor. What stands is in [`pools`](super::pools).

use relic::prelude::*;

use super::geo::{Point, Sheets};
use super::shell::GULLY;
use super::spray::{Crowd, Look, When};
use super::trough::{BORE, END, STEP_FRONT, STEP_TOP, section};
use super::{MOUTH_HEIGHT, level, mouth, panes};

/// Water and mist as the lamps over the slides show them.
const DROPS: [f32; 3] = [0.5, 0.6, 0.58];
const MIST: [f32; 3] = [0.4, 0.49, 0.48];
/// Half the width the stream's bed is laid out with.
const REACH: f32 = 0.62;

/// Shared by every shader here: noise that never repeats visibly, and what wet things in this
/// room mirror: the lamps over the slides, under a pale ceiling.
const COMMON: &str = r#"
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

// Sunlight on the wall at `q`, whose front looks along `n`, through the windows in the west. Uniform 14
// = (the way to the sun, how bright that makes a wall), uniform 15 = its colour.
fn sunlit(q: vec3<f32>, n: vec3<f32>, blur: f32) -> vec3<f32> {
    let sun = model.custom[14];
    let lies = dot(n, sun.xyz);
    if (sun.w <= 0.0 || lies <= 0.0) { return vec3<f32>(0.0); }
    let at = q + sun.xyz * ((q.x + 14.0) / max(-sun.x, 0.1));
    let k = clamp(round((at.z - GLAZED.x) / GLAZED.y), 0.0, GLAZED.w);
    let off = abs(at.z - GLAZED.x - k * GLAZED.y);
    let b = 0.05 + blur;
    return model.custom[15].rgb * sun.w * lies * smoothstep(GLAZED.z + b, GLAZED.z - b, off)
        * smoothstep(SILLS.x - b, SILLS.x + b, at.y) * smoothstep(SILLS.y + b, SILLS.y - b, at.y);
}

// The far wall with its lit mouths, and the two at the sides, as `r` meets them from `p`.
fn walls(p: vec3<f32>, r: vec3<f32>, blur: f32) -> vec3<f32> {
    var reach = 1e4;
    var n = vec3<f32>(0.0, 0.0, 1.0);
    if (r.z < -1e-3) { reach = (-8.9 - p.z) / r.z; }
    if (abs(r.x) > 1e-3) {
        let side = (sign(r.x) * 14.0 - p.x) / r.x;
        if (side < reach) { reach = side; n = vec3<f32>(-sign(r.x), 0.0, 0.0); }
    }
    let q = p + r * reach;
    let light = relic_probe_ambient(clamp(q, vec3<f32>(-13.4, 0.5, -7.6), vec3<f32>(13.4, 2.7, 7.4)));
    var colour = light * 0.34 + sunlit(q, n, blur);
    if (n.z > 0.5) {
        // Its mouths stand a little before it, and light comes out of them.
        let front = p + r * ((-8.0 - p.z) / min(r.z, -1e-3));
        let hole = length(vec2<f32>(front.x - round(front.x / 3.0) * 3.0, front.y - 1.25));
        let warm = (light * 0.6 + vec3<f32>(0.04)) * vec3<f32>(1.0, 0.72, 0.3);
        colour = mix(colour, warm, smoothstep(0.95 + blur, 0.8 - blur, hole) * step(abs(front.x), 13.4));
    }
    return colour;
}

fn room(p: vec3<f32>, r: vec3<f32>, blur: f32) -> vec3<f32> {
    let here = relic_probe_ambient(p);
    let around = here * 0.5;
    if (r.y < 0.01) { return around; }
    let q = p + r * ((3.2 - p.y) / r.y);
    if (abs(q.x) > 14.0 || q.z < -8.9 || q.z > 8.0) { return walls(p, r, blur); }
    var ceiling = vec3<f32>(0.5, 0.62, 0.68) * relic_probe_ambient(vec3<f32>(q.x, 2.7, q.z)) * 0.7;
    let soft = 0.03 + blur;
    let dx = abs(q.x - round(q.x / 3.0) * 3.0);
    let line = smoothstep(0.07 + soft, 0.03, dx) * smoothstep(0.76 + soft, 0.74 - soft, abs(q.z + 5.35));
    // Of the nine over the slides one still burns.
    let lit = step(abs(q.x - 9.0), 1.0);
    ceiling += vec3<f32>(0.62, 1.0, 0.74) * line * lit * 4.5 * 0.1 / (0.1 + blur);
    return ceiling;
}
"#;

/// Running water: `uv` is metres across from its middle and metres along it.
///
/// Uniform 0 = (half width of the stream, half width of the wet, speed, strength); uniform 1 =
/// (metres along it where it reaches the floor, how far it goes on there, 0 or the metres along it
/// that its node's height times 1000 lets it run, where its lamp is along X).
const STREAM: &str = r#"
fn turned(p: vec2<f32>, by: vec2<f32>) -> vec2<f32> {
    return vec2<f32>(p.x * by.x - p.y * by.y, p.x * by.y + p.y * by.x);
}

// The surface: crescents that overtake the water they run on, and the ripples between them.
fn surface(p: vec2<f32>, t: f32, speed: f32) -> vec2<f32> {
    let lane = p.y + p.x * p.x * 2.4 + (noise(vec2<f32>(p.x * 5.0 + 3.1, p.y * 0.9 - t * 0.7)) - 0.5) * 0.34;
    let phase = lane / 0.5 - t * speed * 2.5;
    let turn = floor(phase);
    let f = phase - turn;
    let big = 0.3 + 0.7 * hash(vec2<f32>(turn % 91.0, 3.7));
    let crest = pow(f, 5.0) * smoothstep(1.0, 0.95, f) * big;
    // They run with it, but never in straight lines.
    let sway = p.x + 0.05 * (noise(vec2<f32>(p.x * 8.0 + 1.9, p.y * 7.0 - t * speed * 5.0)) - 0.5);
    let ripples = noise(vec2<f32>(sway * 24.0, p.y * 6.5 - t * speed * 9.0)) * 0.6
        + noise(turned(vec2<f32>(sway * 57.0 + 7.3, p.y * 26.0 - t * speed * 37.0), vec2<f32>(0.88, 0.47))) * 0.3;
    return vec2<f32>(crest, ripples);
}

// Water beaten white, `0..1`: blotches, the bubbles they are made of and the grain of those, each
// turned against the last and pushed about by it, so that no row of the noise lines up with a step.
fn beaten(p: vec2<f32>, t: f32) -> f32 {
    let stir = vec2<f32>(noise(turned(p, vec2<f32>(0.8, 0.6)) * 17.0 - t * 1.1), noise(turned(p, vec2<f32>(0.6, -0.8)) * 19.0 + t * 0.9));
    let q = p + (stir - 0.5) * 0.045;
    let blots = noise(turned(q, vec2<f32>(0.82, 0.57)) * 33.0 + vec2<f32>(-t * 1.6, -t * 2.9));
    let foam = noise(turned(q, vec2<f32>(-0.39, 0.92)) * 71.0 + vec2<f32>(-t * 3.7, t * 2.2) + blots * 1.4);
    let grain = noise(turned(q, vec2<f32>(0.95, -0.31)) * 149.0 + vec2<f32>(t * 2.4, -t * 5.3) + foam * 1.2);
    return blots * 0.46 + foam * 0.33 + grain * 0.21;
}

// Threads of a falling sheet, `0..1`: they sway, part and run together again.
fn strung(p: vec2<f32>, t: f32, speed: f32) -> f32 {
    let x = p.x + 0.03 * (noise(vec2<f32>(p.x * 16.0, p.y * 11.0 - t * speed * 6.0)) - 0.5);
    let thick = noise(vec2<f32>(x * 41.0, p.y * 6.0 - t * speed * 10.0));
    let thin = noise(vec2<f32>(x * 97.0 + thick * 1.3, p.y * 15.0 - t * speed * 23.0));
    return thick * 0.58 + thin * 0.42;
}

fn high(p: vec2<f32>, t: f32, speed: f32, whole: f32) -> f32 {
    let s = surface(p, t, speed);
    return s.x * 0.013 * whole + s.y * 0.0052;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let size = model.custom[0];
    let place = model.custom[1];
    let x = in.uv.x;
    let s = in.uv.y;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let up = normalize(in.world_normal);
    let away = max(s - place.x, 0.0) / max(place.y, 0.01);
    let ground = step(0.0001, away);
    // Its banks wander, and on the floor it spreads, thins and is gone into the puddle.
    let off = x + (noise(vec2<f32>(s * 0.9, 8.0)) - 0.5) * 0.1 * size.x / 0.3;
    let bank = size.x * (0.8 + 0.3 * noise(vec2<f32>(s * 1.7, 1.7 + t * 0.15)) + 0.16 * noise(vec2<f32>(s * 7.0 - t * 2.0, 5.1)));
    let thin = 1.0 - smoothstep(0.25, 1.0, away);
    let core = smoothstep(bank + 0.015, bank - 0.045, abs(off) - ground * away * 0.12) * thin;
    let reach = size.y * (0.92 + 0.16 * noise(vec2<f32>(s * 1.3 + 3.0, sign(x) * 4.0)));
    let damp = smoothstep(reach, reach - size.y * 0.3, abs(x));

    let speed = size.z;
    let p = vec2<f32>(off, s);
    // Below the lip the crescents are broken up.
    let whole = smoothstep(0.17, 0.23, in.world_pos.y);
    var wave = surface(p, t, speed);
    wave.x *= whole;
    let e = 0.005;
    let h = high(p, t, speed, whole);
    var tilt = vec2<f32>(high(p + vec2<f32>(e, 0.0), t, speed, whole) - h, high(p + vec2<f32>(0.0, e), t, speed, whole) - h) / e;
    tilt = clamp(tilt, vec2<f32>(-0.9), vec2<f32>(0.9)) * core * smoothstep(0.5, 0.95, up.y);
    let side = normalize(cross(up, vec3<f32>(0.0, 0.0, 1.0)) + vec3<f32>(1e-4, 0.0, 0.0));
    let along = cross(side, up);
    let n = normalize(up - side * tilt.x - along * tilt.y);
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let fresnel = 0.035 + 0.965 * pow(1.0 - ndv, 4.5);
    let mirror = room(in.world_pos, reflect(-view, n), 0.05 + 0.08 * (1.0 - core));
    let light = relic_probe_light(in.world_pos, up);
    // The batten over the slide, as a run of sparks on the ripples.
    let lamp = normalize(vec3<f32>(place.w, 3.05, clamp(in.world_pos.z, -6.0, -4.7)) - in.world_pos);
    let spark = pow(clamp(dot(reflect(-view, n), lamp), 0.0, 1.0), 70.0) * core * mix(0.17, 1.0, whole);

    // Foam: on the front of every crescent, along the banks, where it drops and where it lands.
    let drop = (1.0 - smoothstep(0.15, 0.75, up.y)) * (1.0 - ground);
    let flat = (1.0 - ground) * (1.0 - drop);
    let lace = noise(vec2<f32>(off * 72.0, s * 34.0 - t * speed * 48.0));
    let fine = noise(vec2<f32>(off * 190.0, s * 90.0 - t * speed * 120.0));
    let front = smoothstep(0.2, 0.62, wave.x + 0.22 * (lace - 0.5)) * smoothstep(0.2, 0.55, lace * 0.6 + fine * 0.5);
    let edge = smoothstep(bank * 0.72, bank * 0.98, abs(off)) * smoothstep(0.42, 0.7, lace);
    let white_water = beaten(p, t);
    let threads = smoothstep(0.3, 0.82, strung(p, t, speed) * 0.8 + white_water * 0.2);
    // Whitest where it lands; further out only the thickest of it has not burst yet.
    let landed = smoothstep(0.46, 0.0, away + 0.22 * (white_water - 0.5)) * ground;
    let froth = smoothstep(0.66 - 0.34 * landed, 0.92 - 0.26 * landed, white_water) * smoothstep(0.0, 0.3, landed);
    let foam = clamp((front * 0.4 + edge * 0.16) * flat + drop * (0.14 + 0.66 * threads) + froth * 0.9, 0.0, 1.0) * core;

    // Light the crescents gather on the bed under them.
    let q = vec2<f32>(off * 11.0 + s * 3.1, s * 5.2 - off * 4.0 - t * speed * 5.0);
    let bent = q + 1.1 * vec2<f32>(noise(q * 1.3 + vec2<f32>(t * 0.9, 4.0)), noise(q * 1.1 + vec2<f32>(9.0, -t * 0.7)));
    let net = 1.0 - abs(noise(bent * 1.7) - 0.5) * 2.0;
    let gathered = pow(net, 9.0) * core * flat * 0.3;

    let body = vec3<f32>(0.45, 0.66, 0.68) * light;
    let wet = damp * 0.36;
    let cover = max(core * (0.26 + 0.12 * wave.y), wet);
    let tone = mix(vec3<f32>(0.0), body, core * 0.75);
    let white = light * vec3<f32>(1.15, 1.24, 1.24) + vec3<f32>(0.05, 0.06, 0.06);
    let shine = mirror * fresnel * damp * mix(0.6, 1.0, core) + vec3<f32>(0.86, 1.0, 0.92) * spark * 1.6 * (0.3 + light.g);
    var a = clamp(cover + foam * 0.9 + fresnel * damp * 0.7 + spark * 0.6, 0.0, 1.0);
    let colour = (tone * cover + shine + white * foam * 0.9 + light * vec3<f32>(0.8, 1.0, 0.95) * gathered) / max(a, 1e-3);
    if (place.z > 0.0) {
        let come = model.world[3].y * 1000.0 * place.z;
        a *= smoothstep(come, come - 0.06, s + 0.1 * noise(vec2<f32>(x * 30.0, 2.0))) * step(0.001, come);
    }
    return vec4<f32>(colour, a * size.w);
}
"#;

/// Standing water with a ragged edge: `uv` is `-1..1` both ways.
///
/// Uniform 0 = (how ragged, seed, how much the surface trembles, strength).
pub(super) const PUDDLE: &str = r#"
fn skin(p: vec2<f32>, t: f32) -> f32 {
    return noise(p * 5.0 + vec2<f32>(t * 0.35, -t * 0.2)) * 0.6
        + noise(p * 13.0 + vec2<f32>(-t * 0.6, t * 0.45)) * 0.3;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let how = model.custom[0];
    let p = in.world_pos.xz;
    let seed = vec2<f32>(how.y, how.y * 1.7);
    let rough = (noise(p * 1.9 + seed) - 0.5) * 0.9 + (noise(p * 5.3 + seed) - 0.5) * 0.4 + (noise(p * 17.0) - 0.5) * 0.12;
    // It ends before the patch it is drawn on does.
    let edge = max(abs(in.uv.x), abs(in.uv.y));
    let field = 1.0 - length(in.uv) + rough * how.x - 0.75 * smoothstep(0.7, 1.0, edge);
    let pool = smoothstep(0.1, 0.16, field);
    let damp = smoothstep(-0.06, 0.1, field);
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let e = 0.02;
    let h = skin(p, t);
    let tilt = vec2<f32>(skin(p + vec2<f32>(e, 0.0), t) - h, skin(p + vec2<f32>(0.0, e), t) - h) / e * 0.012 * how.z;
    let n = normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y));
    let ndv = clamp(dot(n, view), 0.0, 1.0);
    let fresnel = 0.03 + 0.97 * pow(1.0 - ndv, 4.5);
    let mirror = room(in.world_pos, reflect(-view, n), 0.02 + 0.05 * how.z);
    let a = clamp(max(pool * 0.42, damp * 0.34) + fresnel * pool, 0.0, 1.0);
    let colour = mirror * fresnel * pool / max(a, 1e-3);
    return vec4<f32>(colour, a * how.w);
}
"#;

/// Light thrown up by the moving surface of the basin.
///
/// `uv` fades it out towards `0` and `1`. Uniform 0 = its colour and strength; uniform 1 = how much
/// finer than usual it is along X and Z.
pub(super) const CAUSTIC: &str = r#"
fn web(p: vec2<f32>, t: f32) -> f32 {
    var q = p;
    var sum = 0.0;
    for (var i = 0; i < 3; i = i + 1) {
        let k = f32(i);
        q = q + vec2<f32>(sin(q.y * 1.7 + t * 0.5 + k), cos(q.x * 1.5 - t * 0.42 + k * 2.1)) * 0.42;
        let v = abs(noise(q * (1.6 + k * 0.7) + vec2<f32>(t * 0.1, k * 7.0)) - 0.5) * 2.0;
        sum += pow(clamp(1.0 - v, 0.0, 1.0), 4.0);
    }
    return sum / 3.0;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz + in.world_pos.yy * vec2<f32>(0.6, 0.4);
    let edge = smoothstep(0.0, 0.35, in.uv.x) * smoothstep(1.0, 0.65, in.uv.x)
        * smoothstep(0.0, 0.35, in.uv.y) * smoothstep(1.0, 0.65, in.uv.y);
    let glow = web(p * 1.15 * model.custom[1].xy, scene.time.x) * edge;
    return vec4<f32>(model.custom[0].rgb * glow * model.custom[0].w, 1.0);
}
"#;

/// A shader of this room: `body` after [`COMMON`].
pub(super) fn shader(body: &str) -> ShaderMaterial {
    let (from, to) = panes::span(0);
    let (first, half) = ((from + to) * 0.5, (to - from) * 0.5);
    let (pitch, last) = (panes::PITCH, panes::COUNT - 1);
    let (sill, head) = (panes::SILL + 0.06, panes::HEAD);
    ShaderMaterial::from_fragment(format!(
        "const GLAZED = vec4<f32>({first:?}, {pitch:?}, {half:?}, {last}.0);\n\
         const SILLS = vec2<f32>({sill:?}, {head:?});\n{COMMON}{body}"
    ))
}

/// The bottom of the slide at `z`, `s` metres from its middle along the skin.
fn bed(z: f32, s: f32) -> Vec3 {
    let mouth_z = mouth(0).z;
    if z < mouth_z + 0.05 {
        let a = s / BORE;
        let sunk = (mouth_z - z).max(0.0) * 0.1;
        return Vec3::new(BORE * a.sin(), MOUTH_HEIGHT - sunk - BORE * a.cos(), z);
    }
    let shape = section(z);
    let flat = shape.half - shape.round;
    let (x, y) = if s.abs() <= flat {
        (s, shape.floor)
    } else {
        let a = (s.abs() - flat) / shape.round.max(1e-3);
        let x = flat + shape.round * a.sin();
        (x * s.signum(), shape.floor + shape.round * (1.0 - a.cos()))
    };
    Vec3::new(x, y, z)
}

/// Rows of points across a run of water as a sheet: `uv` is metres across from its middle, up to
/// `half` either way, and metres along it. Also how far along each row lies.
pub(super) fn ribbon(rows: &[Vec<Vec3>], half: f32) -> (Vec<Vec<Point>>, Vec<f32>) {
    let mut run = 0.0;
    let mut runs = Vec::with_capacity(rows.len());
    let sheet = rows
        .iter()
        .enumerate()
        .map(|(r, row)| {
            let middle = row.len() / 2;
            if r > 0 {
                run += (row[middle] - rows[r - 1][middle]).length();
            }
            runs.push(run);
            let across = |i: usize| (i as f32 / (row.len() - 1) as f32 * 2.0 - 1.0) * half;
            row.iter()
                .enumerate()
                .map(|(i, p)| (*p, Vec2::new(across(i), run)))
                .collect()
        })
        .collect();
    (sheet, runs)
}

/// The bed of the stream from deep in the bore to the gully, for a slide at `x = 0`, and how far
/// along it the floor begins.
fn course() -> (Vec<Vec<Point>>, f32) {
    const ACROSS: i32 = 10;
    let wide = |k: i32, half: f32| k as f32 / ACROSS as f32 * half;
    let mut rows: Vec<Vec<Vec3>> = Vec::new();
    for k in 0..=48 {
        let z = -11.1 + (END + 11.1) * k as f32 / 48.0;
        rows.push(
            (-ACROSS..=ACROSS)
                .map(|i| bed(z, wide(i, REACH)) + Vec3::Y * 0.007)
                .collect(),
        );
    }
    // Over the rolled lip, across the step, down its front and to the grating.
    let lip = section(END).floor;
    let over = [
        (END + 0.03, lip + 0.005, 0.56),
        (END + 0.056, lip - 0.03, 0.53),
        (END + 0.068, STEP_TOP + 0.03, 0.52),
        (END + 0.09, STEP_TOP + 0.014, 0.54),
        (END + 0.14, STEP_TOP + 0.013, 0.56),
        (END + 0.2, STEP_TOP + 0.013, 0.58),
        (STEP_FRONT - 0.08, STEP_TOP + 0.013, 0.6),
        (STEP_FRONT - 0.03, STEP_TOP + 0.013, 0.6),
        (STEP_FRONT + 0.0, STEP_TOP + 0.007, 0.6),
        (STEP_FRONT + 0.026, STEP_TOP - 0.04, 0.6),
        (STEP_FRONT + 0.032, 0.04, 0.6),
        (STEP_FRONT + 0.06, 0.008, 0.64),
        (GULLY - 0.1, 0.0075, 0.8),
    ];
    let floor = rows.len() + over.len() - 2;
    for (z, y, half) in over {
        rows.push(
            (-ACROSS..=ACROSS)
                .map(|i| Vec3::new(wide(i, half), y, z))
                .collect(),
        );
    }
    let (sheet, runs) = ribbon(&rows, REACH);
    (sheet, runs[floor])
}

/// The upper half of the bore behind a mouth at `x = 0`, for the light the water throws on it.
fn vault() -> Vec<Vec<Point>> {
    (0..=10)
        .map(|r| {
            let t = r as f32 / 10.0;
            let z = -11.0 + (-7.97 + 11.0) * t;
            let y = MOUTH_HEIGHT - (mouth(0).z - z).max(0.0) * 0.1;
            (0..=18)
                .map(|c| {
                    let s = c as f32 / 18.0;
                    let a = (s - 0.5) * 3.9;
                    let r = BORE - 0.006;
                    (
                        Vec3::new(r * a.sin(), y + r * a.cos(), z),
                        Vec2::new(s, t * 0.8),
                    )
                })
                .collect()
        })
        .collect()
}

/// A flat patch `size` metres across for a puddle, with `uv` from `-1` to `1`.
pub(super) fn pool(at: Vec3, size: Vec2) -> MeshData {
    let mut sheet = Sheets::new();
    let row = |t: f32| -> Vec<Point> {
        [-1.0, 1.0]
            .map(|s: f32| {
                let p = at + Vec3::new(s * size.x * 0.5, 0.0, t * size.y * 0.5);
                (p, Vec2::new(s, t))
            })
            .to_vec()
    };
    sheet.whole(&[row(1.0), row(-1.0)], false);
    sheet.finish().remove(0)
}

/// Adds the first mesh of `sheets` with `look` at `at`.
pub(super) fn lay(
    scene: &mut Scene,
    sheets: Sheets,
    look: ShaderMaterial,
    name: &str,
    at: Vec3,
) -> NodeId {
    let mesh = sheets.finish().into_iter().next();
    let mesh = mesh.unwrap_or(MeshData::new(Vec::new(), Vec::new()));
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), look)
            .with_name(name)
            .with_position(at)
            .with_cast_shadow(false),
    )
}

/// The look of water that runs: see [`STREAM`] for its uniforms.
pub(super) fn running(size: [f32; 4], place: [f32; 4]) -> ShaderMaterial {
    shader(STREAM)
        .with_uniform(0, size)
        .with_uniform(1, place)
        .transparent()
}

/// The look of standing water: how ragged, its seed, how much it trembles, its strength.
pub(super) fn standing(how: [f32; 4]) -> ShaderMaterial {
    shader(PUDDLE).with_uniform(0, how).transparent()
}

/// The running water of slide `index`: the stream, the pool it makes before the gully, its spray
/// where it drops off the lip and off the step, the mist over both and in the mouth, and the
/// light it throws on the inside of the bore.
pub(super) fn stream(scene: &mut Scene, index: usize) -> [NodeId; 6] {
    let x = mouth(index).x;
    let at = Vec3::new(x, 0.0, 0.0);
    let (course, floor) = course();
    let mut bed = Sheets::new();
    bed.whole(&course, true);
    let run = running([0.36, 0.56, 1.0, 1.0], [floor, 0.55, 0.0, x]);
    let flow = lay(scene, bed, run, "hall-stream", at);
    let mut spill = Sheets::new();
    spill.mesh(
        &pool(Vec3::new(0.05, 0.0065, GULLY - 0.02), Vec2::new(3.0, 1.9)),
        Mat4::IDENTITY,
    );
    let wet = standing([0.7, index as f32 * 3.7, 2.2, 1.0]);
    let spill = lay(scene, spill, wet, "hall-spill", at);
    let spray = Crowd {
        look: Look::Drop,
        when: When::Always,
        count: 340,
        from: Vec3::new(x, STEP_TOP + 0.015, END + 0.1),
        spread: Vec3::new(0.34, 0.0, 0.06),
        other: Vec3::new(0.0, -STEP_TOP, STEP_FRONT - END - 0.03),
        way: Vec3::new(0.0, 1.0, 0.35),
        wild: Vec3::new(0.6, 0.95, 0.5),
        pull: -9.81,
        floor: 0.004,
        life: 0.34,
        size: [0.0056, 0.0034],
        light: DROPS,
        solid: 0.55,
    }
    .spawn(scene, "hall-spray");
    let foot = Crowd {
        look: Look::Puff,
        count: 18,
        from: Vec3::new(x, 0.24, STEP_FRONT - 0.05),
        spread: Vec3::new(0.5, 0.05, 0.2),
        other: Vec3::new(0.0, 0.1, -0.35),
        way: Vec3::new(0.0, 0.1, 0.1),
        wild: Vec3::new(0.12, 0.06, 0.1),
        pull: 0.0,
        floor: -1.0,
        life: 2.6,
        size: [0.16, 0.42],
        light: MIST,
        solid: 0.06,
        ..Crowd::EMPTY
    }
    .spawn(scene, "hall-mist");
    let breath = Crowd {
        look: Look::Puff,
        count: 26,
        from: Vec3::new(x, 1.1, -8.3),
        spread: Vec3::new(0.45, 0.35, 0.4),
        way: Vec3::new(0.0, 0.13, 0.42),
        wild: Vec3::new(0.1, 0.08, 0.16),
        life: 4.6,
        size: [0.16, 0.62],
        light: MIST,
        solid: 0.045,
        ..Crowd::EMPTY
    }
    .spawn(scene, "hall-breath");
    let mut above = Sheets::new();
    above.whole(&vault(), false);
    let glimmer = shader(CAUSTIC)
        .with_uniform(0, [0.8, 1.0, 0.94, 0.15])
        // One looks along it: drawn out that way, it keeps its shape.
        .with_uniform(1, [1.5, 0.34, 0.0, 0.0])
        .with_double_sided(true)
        .additive();
    let glimmer = lay(scene, above, glimmer, "hall-glimmer", at);
    [flow, spill, spray, foot, breath, glimmer]
}

/// Drops that let go of the ceiling all over the hall and fall as far as the surface.
pub(super) fn drips(scene: &mut Scene) -> NodeId {
    Crowd {
        look: Look::Drop,
        count: 16,
        from: Vec3::new(0.0, 3.0, -1.0),
        spread: Vec3::new(11.5, 0.05, 6.6),
        pull: -9.81,
        floor: level::of_visit(level::LOW),
        life: 1.15,
        size: [0.0065, 0.005],
        light: DROPS,
        solid: 0.85,
        ..Crowd::EMPTY
    }
    .spawn(scene, "hall-drips")
}
