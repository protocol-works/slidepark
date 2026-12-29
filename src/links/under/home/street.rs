//! The street the last ride goes down: seaside lamps with strings of bulbs between them, all lit,
//! on a road at the bottom of the sea. The houses stop after a while. The lamps do not: they go
//! on out across the water once it has gone down, to where the tube goes under it.

mod afloat;
mod far_end;
mod gulls;
mod terrace;

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::Passage;
use super::evening::{SURFACE_WGSL, disc, put, told};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, hash1};
use crate::links::rail::Rail;
use crate::zone::{BuildCtx, BuildResult};

/// How far the street lies under the middle of the tube at the first window.
const UNDER: f32 = 4.7;
/// How far from the middle of the road the kerbs are, and how high.
const KERB: (f32, f32) = (4.8, 0.14);
/// The lamps: how far from the middle of the road, how far apart, and how high the globes hang.
const LAMPS: (f32, f32, f32) = (5.2, 9.0, 4.98);
/// The first and last lamp of a row.
const ROW: (i32, i32) = (-2, 21);
/// How far a globe hangs from its post.
const ARM: f32 = 0.62;
/// How far from the middle of the road the houses stand.
const FRONTS: f32 = 10.4;

/// The height of the road.
fn road(line: &Passage) -> f32 {
    line.origin.y - UNDER
}

/// Where the lamps of one side stand, as metres from the first window. The tube goes through
/// the left row where it turns away: there is none there.
fn row(side: f32) -> impl Iterator<Item = f32> {
    (ROW.0..=ROW.1)
        .map(|k| k as f32 * LAMPS.1 + 4.5)
        .filter(move |s| side > 0.0 || !(84.0..98.0).contains(s))
}

/// The light on things out there, whichever side of the surface they are. Uniform 4 = the unit way
/// right and the height of the road.
const LIGHT_WGSL: &str = r#"
fn coat_of(house: f32) -> vec3<f32> {
    let pick = i32(floor(hash22(vec2<f32>(house, 5.0)).x * 5.0));
    if (pick == 1) { return vec3<f32>(0.76, 0.46, 0.38); }
    if (pick == 2) { return vec3<f32>(0.42, 0.62, 0.64); }
    if (pick == 3) { return vec3<f32>(0.80, 0.62, 0.28); }
    if (pick == 4) { return vec3<f32>(0.66, 0.70, 0.52); }
    return vec3<f32>(0.80, 0.74, 0.62);
}
fn aside(at: vec3<f32>) -> f32 { return dot(at - model.custom[0].xyz, model.custom[4].xyz); }
// What the lamps throw on a surface at `at` facing `n`.
fn lamps(at: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let s = ridden(at);
    let k = round((s - 4.5) / LAMP_EVERY) * LAMP_EVERY + 4.5;
    var sum = 0.0;
    for (var j = -1.0; j < 1.5; j += 2.0) {
        let way = model.custom[1].xyz * (k - s) + model.custom[4].xyz * (j * LAMP_ASIDE - aside(at));
        let l = vec3<f32>(way.x, model.custom[4].w + LAMP_HIGH - at.y, way.z);
        let d = dot(l, l);
        sum += clamp(dot(n, l) / sqrt(d) + 0.12, 0.0, 1.0) / (0.6 + 0.30 * d);
    }
    return vec3<f32>(3.6, 2.2, 1.05) * sum;
}
fn light(at: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let s = model.custom[2].xyz;
    let deep = max(level() - at.y, 0.0);
    let t = scene.time.x;
    let q = (at.xz + vec2<f32>(0.4, -0.3) * at.y) / 1.9;
    let threads = net(q, t * 0.7);
    let down = clamp(n.y * 0.8 + 0.2, 0.0, 1.0);
    let wet = depths(n) * 1.5 + vec3<f32>(0.20, 0.46, 0.34) * down * (0.35 + 1.5 * threads) * exp(-deep * 0.075);
    let side = 0.5 + 0.5 * dot(normalize(n.xz + vec2<f32>(1e-4, 0.0)), normalize(s.xz));
    let over = mix(vec3<f32>(0.15, 0.12, 0.13), vec3<f32>(0.30, 0.32, 0.42), 0.5 + 0.5 * n.y) + vec3<f32>(0.30, 0.15, 0.07) * side * (1.0 - abs(n.y))
        + vec3<f32>(2.3, 1.15, 0.48) * max(dot(n, s), 0.0);
    return mix(wet, over, dry(at.y)) + lamps(at, n);
}
// Seen from where the rider is. What is in the water is seen through it, whichever side of it the
// rider is: it stands against the glass.
fn seen(color: vec3<f32>, at: vec3<f32>) -> vec3<f32> {
    let eye = scene.camera_pos.xyz;
    let way = at - eye;
    let far = length(way);
    let d = way / max(far, 0.01);
    if (at.y < level()) { return sunk(color, d, max(far - 0.8, 0.0)); }
    return mix(color, sky(normalize(vec3<f32>(d.x, 0.03, d.z)), 0.1), 1.0 - exp(-far / 330.0));
}
"#;

/// What stands in the street as the sea mirrors it: worked out, not looked up, which will do for
/// water that is never still. `a` = how much of it there is in the way.
const MIRRORED_WGSL: &str = r#"
fn facade(s: f32, side: f32, up: f32) -> vec3<f32> {
    let house = floor((s - FIRST_HOUSE) / HOUSE_WIDE);
    let x = fract((s - FIRST_HOUSE) / HOUSE_WIDE) * HOUSE_WIDE;
    let coat = coat_of(house + 20.0 * step(0.0, side));
    let n = model.custom[4].xyz * -side;
    let at = model.custom[0].xyz + model.custom[1].xyz * s + model.custom[4].xyz * (side * 10.4);
    var c = coat * 0.7 * light(vec3<f32>(at.x, model.custom[4].w + up, at.z), n);
    let floors = floor(up / 3.1);
    let tall = abs(up - floors * 3.1 - 1.6) - 0.85;
    for (var k = 0; k < 2; k++) {
        let o = x - select(1.3, 3.7, k == 1);
        let wide = abs(o) - select(0.5, 0.95, k == 1);
        let lit = step(hash21(vec2<f32>(house * 2.0 + f32(k), floors + 9.0 * side)), 0.5);
        // In its frame, with a bar across and one or two up, and curtains either side.
        let off = max(wide, tall);
        c = mix(c, vec3<f32>(0.50, 0.47, 0.42) * light(at, n), smoothstep(0.22, 0.12, off) * 0.8);
        let pane = smoothstep(0.08, -0.04, off);
        let bars = min(abs(abs(tall + 0.85) - 0.02), abs(abs(o) - select(0.02, 0.40, k == 1)));
        let drawn = smoothstep(-0.30, -0.16, wide) * (0.75 + 0.25 * sin(o * 46.0));
        var room = mix(vec3<f32>(0.05, 0.06, 0.07), vec3<f32>(1.15, 0.62, 0.25), lit);
        room = mix(room, vec3<f32>(0.42, 0.18, 0.10) * (0.35 + lit), drawn * 0.8);
        c = mix(c, room * (1.0 - 0.75 * smoothstep(0.06, 0.02, bars)), pane);
    }
    return c;
}
fn mirrored(p: vec3<f32>, r: vec3<f32>) -> vec4<f32> {
    let s = ridden(p);
    let x = aside(p);
    let ahead = dot(r, model.custom[1].xyz);
    let across = dot(r, model.custom[4].xyz);
    let side = select(-1.0, 1.0, across > 0.0);
    let flat_r = max(length(r.xz), 1e-3);
    let wet = r.y < 0.0;
    var c = vec4<f32>(0.0);
    // The houses, or under water the ground before them.
    let to = (side * 10.4 - x) / select(across, side * 1e-3, abs(across) < 1e-3);
    // The ripples tear it, crosswise more than lengthwise.
    let torn = noise2(p.xz * 2.6 + scene.time.x * 0.35) + 0.6 * noise2(p.xz * 6.1 - scene.time.x * 0.5) - 0.8;
    let hs = s + ahead * to + torn * 0.20;
    let up = p.y + r.y * to - model.custom[4].w + torn * 0.55 * smoothstep(0.0, 2.0, to);
    if (to > 0.0 && hs > FIRST_HOUSE && hs < LAST_HOUSE && up < 9.3 && up > 0.0) {
        let there = facade(hs, side, up);
        c = vec4<f32>(select(mix(there, vec3<f32>(0.6, 0.36, 0.22), 1.0 - exp(-to / 330.0)), sunk(there, r, to), wet), 1.0);
    } else if (wet) {
        let down = (p.y - model.custom[4].w) / max(-r.y, 1e-3);
        let g = p + r * down;
        let ground = vec3<f32>(0.34, 0.32, 0.25) * (0.7 + 0.5 * noise2(vec2<f32>(ridden(g), aside(g)) * vec2<f32>(0.5, 1.1))) * light(g, vec3<f32>(0.0, 1.0, 0.0));
        c = vec4<f32>(sunk(ground, r, down), 1.0);
    }
    // The lamps of the row on that side: the one before the place and the one after it.
    for (var j = -1.0; j < 1.5; j += 2.0) {
        let t = (j * LAMP_ASIDE - x) / select(across, 1e-3 * j, abs(across) < 1e-3);
        if (t < 0.0 || t > 220.0) { continue; }
        let ls = s + ahead * t;
        let high = p.y + r.y * t - model.custom[4].w;
        let off = (ls - 4.5) / LAMP_EVERY;
        let miss = (off - round(off)) * LAMP_EVERY * abs(across) / flat_r;
        let blur = 0.05 + 0.010 * t;
        let post = smoothstep(0.05 + blur, 0.05, abs(miss)) * smoothstep(5.8, 5.6, high) * step(0.0, high) * 0.8;
        c = mix(c, vec4<f32>(0.035, 0.050, 0.050, 1.0), post / (1.0 + 4.0 * blur));
        let o = vec2<f32>(max(abs(miss) - 0.35, 0.0), high - LAMP_HIGH);
        let bulb = exp(-dot(o, o) / (0.045 + blur * blur * 2.0)) * 0.09 / (0.09 + blur * blur * 2.0);
        // And the bulbs strung between them.
        let sag = 5.5 - 2.9 * abs(fract(off) * (1.0 - fract(off)));
        let string = exp(-pow((high - sag) / (0.06 + blur), 2.0)) * 0.05 / (0.06 + blur) * (0.4 + 0.6 * step(0.5, fract(off * 15.0)));
        let keep = select(vec3<f32>(1.0), exp(-vec3<f32>(0.170, 0.070, 0.062) * t), wet);
        c += vec4<f32>(vec3<f32>(5.0, 2.7, 1.05) * (bulb + string * 0.35) * keep, clamp(bulb, 0.0, 1.0) * (1.0 - c.a));
    }
    return c;
}
"#;

/// Something solid, `uv` in metres. Uniform 5 = its colour, `w` = how much it shines; 6 = how many
/// times its texture goes into a metre.
const SOLID_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = in.world_pos;
    let to_eye = normalize(scene.camera_pos.xyz - at);
    var n = normalize(in.world_normal);
    if (dot(n, to_eye) < 0.0) { n = -n; }
    var albedo = textureSample(tex0, tex_sampler, in.uv * model.custom[6].x).rgb * model.custom[5].rgb;
    // It has stood in the sea: green from the foot up, and still running.
    let up = at.y - model.custom[4].w;
    let s = ridden(at);
    let weed = noise2(vec2<f32>(s * 5.0, up * 2.0)) * 0.45 + noise2(vec2<f32>(s * 19.0, up * 7.0)) * 0.35 + noise2(vec2<f32>(s * 60.0, up * 43.0)) * 0.20;
    albedo = mix(albedo, vec3<f32>(0.034, 0.047, 0.016), smoothstep(0.45, 0.95, weed + 0.42 - up * 0.16) * 0.75);
    albedo *= 1.0 - 0.35 * smoothstep(0.50, 0.85, noise2(vec2<f32>(s * 13.0, up * 0.8)));
    let over = dry(at.y);
    albedo *= 1.0 - 0.40 * over * exp(-max(at.y - level(), 0.0) * 0.7);
    let r = reflect(-to_eye, n);
    let edge = 0.04 + 0.96 * pow(1.0 - max(dot(n, to_eye), 0.0), 5.0);
    let shone = mix(depths(r), min(sky(vec3<f32>(r.x, abs(r.y), r.z), 0.12), vec3<f32>(3.0)), over);
    return vec4<f32>(seen(albedo * light(at, n) + shone * edge * model.custom[5].w, at), 1.0);
}
"#;

/// The road and the pavements, with the sand the sea has left on them.
const GROUND_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = in.world_pos;
    // The last bend goes down through it.
    if (in_the_tube(at)) { discard; }
    let n = normalize(in.world_normal);
    let s = in.uv.x;
    let x = in.uv.y;
    let stone = textureSample(tex0, tex_sampler, in.uv * 0.36).rgb;
    let paved = step(KERB_AT, abs(x));
    // Flags, laid in courses; on the road, tar with lines along the gutters and down the middle.
    let course = floor(abs(x) / 0.6);
    let flag = vec2<f32>(fract(s / 0.9 + 0.5 * fract(course * 0.5)), fract(abs(x) / 0.6));
    let joint = min(min(flag.x, 1.0 - flag.x) * 0.9, min(flag.y, 1.0 - flag.y) * 0.6);
    let id = hash21(vec2<f32>(floor(s / 0.9 + 0.5 * fract(course * 0.5)), course + 40.0 * sign(x)));
    let flags = stone * (0.75 + 0.5 * id) * vec3<f32>(0.98, 0.93, 0.84) * mix(0.35, 1.0, smoothstep(0.004, 0.020, joint));
    var tar = vec3<f32>(0.060, 0.062, 0.066) * (0.6 + 1.3 * dot(stone, vec3<f32>(0.33)) + 0.5 * noise2(in.uv * 60.0));
    let gutter = abs(abs(x) - KERB_AT + 0.45);
    let paint = max(step(abs(gutter - 0.09), 0.045) * 0.75, step(abs(x), 0.055) * step(fract(s / 4.0), 0.5)) * smoothstep(0.25, 0.5, noise2(in.uv * 11.0));
    tar = mix(tar, mix(vec3<f32>(0.62, 0.42, 0.05), vec3<f32>(0.62), step(abs(x), 1.0)), paint);
    var albedo = mix(tar, flags, paved);
    let drift = noise2(in.uv * vec2<f32>(0.22, 0.50)) * 0.62 + noise2(in.uv * vec2<f32>(0.8, 1.4) + 7.0) * 0.28 + noise2(in.uv * 6.0) * 0.10 + 0.14 * exp(-pow((abs(x) - KERB_AT) / 0.5, 2.0));
    let ripple = 0.5 + 0.5 * sin(s * 34.0 + 5.0 * noise2(in.uv * 1.7) + 2.0 * noise2(in.uv * 7.0));
    albedo = mix(albedo, vec3<f32>(0.46, 0.39, 0.27) * (0.72 + 0.35 * ripple) * (0.8 + 0.4 * noise2(in.uv * 90.0)), smoothstep(0.50, 0.60, drift));
    return vec4<f32>(seen(albedo * light(at, n), at), 1.0);
}
"#;

/// A globe or a bulb: milk glass, lit from inside.
const GLOBE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let facing = max(dot(normalize(in.world_normal), to_eye), 0.0);
    let lit = vec3<f32>(3.0, 1.65, 0.66) * (0.40 + 0.70 * facing);
    return vec4<f32>(seen(lit, in.world_pos), 1.0);
}
"#;

/// The glow round it: wide in the sea, close in the air. `pos` is its middle, `normal.x` its size
/// and `uv` the corner of its quad.
const GLOW_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let eye = scene.camera_pos.xyz;
    let way = normalize(v.pos - eye);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, way);
    let wide = unpacked(v.normal_oct).x * mix(2.6, 0.95, dry(v.pos.y));
    return shown(v.pos + (right * v.uv.x + up * v.uv.y) * wide - way * 0.25, v.pos - eye, v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let over = dry(in.world_pos.y);
    let soft = mix(exp(-r * 2.6) * 0.55 + exp(-r * 9.0) * 0.9, exp(-r * 5.0) * 0.60, over) * smoothstep(1.0, 0.55, r);
    let wet = step(scene.camera_pos.y, level());
    let keep = exp(-vec3<f32>(0.120, 0.055, 0.060) * far * wet);
    return vec4<f32>(mix(vec3<f32>(0.62, 0.62, 0.36), vec3<f32>(1.0, 0.62, 0.28), over) * soft * keep * smoothstep(0.3, 1.5, far), 1.0);
}
"#;

/// A shader of `parts` for something in the street.
fn street(line: &Passage, rail: &Rail, whole: bool, parts: &[&str]) -> ShaderMaterial {
    let known = format!(
        "const LAMP_EVERY = {:.2};\nconst LAMP_ASIDE = {:.2};\nconst LAMP_HIGH = {:.2};\nconst KERB_AT = {:.3};\nconst FIRST_HOUSE = {:.2};\nconst HOUSE_WIDE = {:.2};\nconst LAST_HOUSE = {:.2};\n",
        LAMPS.1,
        LAMPS.0,
        LAMPS.2,
        KERB.0,
        terrace::FIRST,
        terrace::HOUSE.0,
        terrace::FIRST + terrace::HOUSE.0 * terrace::HOUSES as f32,
    );
    let parts: Vec<&str> = [known.as_str(), LIGHT_WGSL]
        .into_iter()
        .chain(parts.iter().copied())
        .collect();
    let r = line.right;
    told(line, rail, whole, &parts).with_uniform(4, [r.x, r.y, r.z, road(line)])
}

/// Something solid of `color` with `texture` on it.
fn solid(line: &Passage, rail: &Rail, texture: TextureId, look: (u32, f32, f32)) -> ShaderMaterial {
    let (color, shine, repeat) = look;
    street(line, rail, false, &[SOLID_WGSL])
        .with_uniform_color_hex(5, color, shine)
        .with_uniform(6, [repeat, 0.0, 0.0, 0.0])
        .with_texture(0, texture)
        .with_double_sided(true)
}

/// The road, its kerbs and both pavements, from behind the rider to where the sea hides it.
fn ground(line: &Passage) -> MeshData {
    const LONG: (f32, f32, u16) = (-34.0, 150.0, 92);
    // How far from the middle, how high over the road, and which way it faces across.
    let half = [
        (0.0, 0.06, 0.0),
        (2.4, 0.045, 0.02),
        (KERB.0, 0.0, 0.02),
        (KERB.0 + 0.001, 0.0, -1.0),
        (KERB.0 + 0.001, KERB.1, -1.0),
        (KERB.0 + 0.002, KERB.1, 0.0),
        (FRONTS + 2.0, KERB.1 + 0.05, 0.0),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for side in [-1.0_f32, 1.0] {
        let base = mesh.vertices.len() as u16;
        let across = half.len() as u16;
        for i in 0..=LONG.2 {
            let s = LONG.0 + (LONG.1 - LONG.0) * f32::from(i) / f32::from(LONG.2);
            for (x, y, lean) in half {
                let n = if lean < 0.0 {
                    line.right * -side
                } else {
                    (Vec3::Y + line.right * (side * lean)).normalize()
                };
                mesh.vertices.push(Vertex::new(
                    line.at(s, side * x, road(line) + y).to_array(),
                    n.to_array(),
                    [s, side * x],
                ));
            }
        }
        for i in 0..LONG.2 {
            for k in 0..across - 1 {
                let a = base + i * across + k;
                let b = a + across;
                mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }
    mesh
}

/// A lamp post of the front, its foot in the middle and its two arms along `Z`.
fn post() -> MeshData {
    let mut all = Parts::new();
    let turned: [(f32, f32); 24] = [
        (0.27, 0.0),
        (0.27, 0.10),
        (0.21, 0.15),
        (0.195, 0.20),
        (0.185, 0.78),
        (0.225, 0.82),
        (0.225, 0.88),
        (0.16, 0.95),
        (0.105, 1.10),
        (0.085, 1.34),
        (0.115, 1.38),
        (0.115, 1.43),
        (0.078, 1.48),
        (0.058, 4.46),
        (0.092, 4.52),
        (0.100, 4.60),
        (0.070, 4.68),
        (0.050, 4.74),
        (0.043, 5.42),
        (0.075, 5.47),
        (0.078, 5.52),
        (0.035, 5.58),
        (0.028, 5.78),
        (0.0, 5.86),
    ];
    all.turned(&turned, 20, Vec3::ZERO, Quat::IDENTITY);
    // Flutes up the foot of it.
    for k in 0..10 {
        let (z, x) = (k as f32 / 10.0 * std::f32::consts::TAU).sin_cos();
        let out = Vec3::new(x, 0.0, z);
        all.rod(
            out * 0.196 + Vec3::Y * 0.22,
            out * 0.188 + Vec3::Y * 0.76,
            0.014,
            6,
        );
    }
    for side in [-1.0_f32, 1.0] {
        let p = |z: f32, y: f32| Vec3::new(0.0, y, side * z);
        // The arm, the scroll under it, and what the globe hangs from.
        all.bent(
            &[
                p(0.03, 5.0),
                p(0.20, 5.28),
                p(0.44, 5.42),
                p(0.60, 5.38),
                p(ARM, 5.24),
            ],
            0.021,
            10,
        );
        all.bent(
            &[
                p(0.05, 4.72),
                p(0.22, 4.80),
                p(0.36, 4.98),
                p(0.34, 5.14),
                p(0.24, 5.12),
                p(0.23, 5.03),
            ],
            0.013,
            8,
        );
        all.turned(
            &[
                (0.0, 0.0),
                (0.105, 0.0),
                (0.112, 0.03),
                (0.06, 0.08),
                (0.028, 0.10),
                (0.0, 0.12),
            ],
            18,
            p(ARM, LAMPS.2 + 0.135),
            Quat::IDENTITY,
        );
        all.turned(
            &[(0.0, 0.0), (0.034, 0.012), (0.04, 0.03), (0.0, 0.05)],
            12,
            p(ARM, LAMPS.2 - 0.205),
            Quat::IDENTITY,
        );
    }
    all.mesh()
}

/// A bench with cast ends, facing `+Z`.
fn bench() -> MeshData {
    let mut all = Parts::new();
    for x in [-0.78_f32, 0.78] {
        let p = |y: f32, z: f32| Vec3::new(x, y, z);
        all.bent(&[p(0.0, 0.25), p(0.22, 0.20), p(0.43, 0.24)], 0.024, 8);
        all.bent(
            &[
                p(0.0, -0.27),
                p(0.24, -0.16),
                p(0.43, -0.18),
                p(0.88, -0.33),
            ],
            0.024,
            8,
        );
        all.bent(&[p(0.43, 0.24), p(0.45, 0.0), p(0.43, -0.18)], 0.02, 8);
        all.bent(
            &[p(0.43, 0.24), p(0.60, 0.26), p(0.65, 0.12), p(0.64, -0.24)],
            0.018,
            8,
        );
    }
    for k in 0..5 {
        let z = 0.20 - 0.092 * k as f32;
        all.block(
            Vec3::new(1.8, 0.028, 0.072),
            0.006,
            Vec3::new(0.0, 0.468, z),
            Quat::IDENTITY,
        );
    }
    for k in 0..4 {
        let t = k as f32 / 3.0;
        all.block(
            Vec3::new(1.8, 0.075, 0.024),
            0.006,
            Vec3::new(0.0, 0.56 + 0.28 * t, -0.205 - 0.095 * t),
            Quat::from_rotation_x(-0.32),
        );
    }
    all.mesh()
}

/// Quads to be turned to the rider, `size` metres across.
fn glow(batch: &mut Batch, at: Vec3, size: f32) {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0_f32]];
    let n = Vec3::new(size, 0.0, (1.0 - size * size).max(0.0).sqrt());
    batch.quad_n([at; 4], corners, [n; 4], Vec3::Z);
}

/// Puts `batch` at `at`. What is the same in several places is built round nothing and put there: it
/// is then held in memory only once.
fn stand(scene: &mut Scene, batch: Batch, at: Vec3, material: &ShaderMaterial, name: &str) {
    for mesh in batch.finish() {
        let mut mesh = Mesh::from_shader(Geometry::custom(mesh), material.clone())
            .with_name(name)
            .with_pickable(false)
            .with_cast_shadow(false);
        mesh.transform = Transform::from_translation(at);
        scene.add(mesh);
    }
}

/// Lays the street.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    line: &Passage,
) -> BuildResult<()> {
    let mut map = |file: &str| -> BuildResult<TextureId> {
        Ok(register(scene, &ctx.assets.texture(file, TexKind::Color)?))
    };
    let stone = map("links/concrete_albedo.jpg")?;
    let paint = map("links/tube_paint_albedo.jpg")?;
    let stucco = map("links/stucco_albedo.jpg")?;

    let ahead = Quat::from_rotation_arc(Vec3::X, line.along.with_y(0.0).normalize_or(Vec3::X));
    let (post, bench) = (post(), bench());
    let (mut globes, mut glows, mut wire) = (Batch::new(), Batch::new(), Batch::new());
    let lamp_look = solid(line, rail, paint, (0x5f9c92, 0.8, 1.6));
    let bench_look = solid(line, rail, paint, (0x2c3a38, 0.4, 1.6));
    let globe_look = street(line, rail, false, &[GLOBE_WGSL]);
    let globe = |radius: f32, fine: u32| sphere_mesh(radius, fine, fine * 2);
    let (large, bulb) = (globe(0.185, 10), globe(0.040, 4));
    for side in [-1.0_f32, 1.0] {
        let lamps: Vec<f32> = row(side).collect();
        // Four at a time are one shape.
        for four in (lamps.chunk_by(|a, b| b - a < LAMPS.1 + 0.1)).flat_map(|run| run.chunks(4)) {
            let (mut iron, mut milk) = (Batch::new(), Batch::new());
            for k in 0..four.len() {
                let on = line.along.with_y(0.0) * (LAMPS.1 * k as f32);
                iron.append(&post, Mat4::from_rotation_translation(ahead, on));
                for arm in [-1.0_f32, 1.0] {
                    milk.append(
                        &large,
                        Mat4::from_translation(on + line.right * (arm * ARM)),
                    );
                }
            }
            let at = |y: f32| line.at(four[0], side * LAMPS.0, road(line) + y);
            let foot = at(KERB.1 - 0.02);
            stand(scene, iron, foot, &lamp_look, "street-lamps");
            stand(scene, milk, at(LAMPS.2), &globe_look, "street-globes");
        }
        for (k, s) in lamps.iter().copied().enumerate() {
            for arm in [-1.0_f32, 1.0] {
                let at = line.at(s, side * LAMPS.0 + arm * ARM, road(line) + LAMPS.2);
                glow(&mut glows, at, 0.95);
            }
            // The bulbs on to the next one.
            let Some(next) = lamps.get(k + 1).copied().filter(|n| n - s < LAMPS.1 + 0.1) else {
                continue;
            };
            let sag = 0.62 + 0.25 * hash1(k as u32, 301 + u32::from(side > 0.0));
            let hang = |t: f32| {
                let y = 5.46 - 4.0 * sag * t * (1.0 - t);
                line.at(s + (next - s) * t, side * LAMPS.0, road(line) + KERB.1 + y)
            };
            const BULBS: u32 = 15;
            for j in 0..BULBS {
                let t = (j as f32 + 0.5) / BULBS as f32;
                let at = hang(t) - Vec3::Y * 0.075;
                // One in a dozen is out.
                if hash1(j + k as u32 * 31, 303) < 0.08 {
                    continue;
                }
                globes.append(&bulb, Mat4::from_translation(at));
                glow(&mut glows, at, 0.16);
            }
            for j in 0..18 {
                wire.rod(hang(j as f32 / 18.0), hang((j + 1) as f32 / 18.0), 0.009, 5);
            }
        }
        // Benches on the kerb, their backs to the houses.
        for k in 0..6 {
            let s = -8.0 + 18.0 * k as f32 + if side > 0.0 { 9.0 } else { 0.0 };
            let away = Quat::from_rotation_y(if side > 0.0 {
                std::f32::consts::PI
            } else {
                0.0
            });
            let at = line.at(s, side * 6.1, road(line) + KERB.1);
            let mut one = Batch::new();
            one.append(&bench, Mat4::from_quat(ahead * away));
            stand(scene, one, at, &bench_look, "street-benches");
        }
    }

    let tar = street(line, rail, false, &[GROUND_WGSL])
        .with_texture(0, stone)
        .with_double_sided(true);
    put(scene, ground(line), tar, "street-ground");
    let halo = street(line, rail, true, &[GLOW_WGSL])
        .additive()
        .with_double_sided(true);
    for (batch, material, name) in [
        (wire, bench_look, "street-benches"),
        (globes, globe_look, "street-globes"),
        (glows, halo, "street-glow"),
    ] {
        for mesh in batch.finish() {
            put(scene, mesh, material.clone(), name);
        }
    }
    terrace::add(scene, rail, line, (stucco, paint));
    afloat::add(scene, rail, line, paint);
    gulls::add(scene, rail, line);
    // The sea itself, with all of it standing on its head in it.
    let surface = street(line, rail, true, &[MIRRORED_WGSL, SURFACE_WGSL]).with_double_sided(true);
    put(scene, disc(), surface, "sea-surface");
    far_end::sink(scene, rail, line, paint);
    Ok(())
}
