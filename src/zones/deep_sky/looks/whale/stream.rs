//! The water that carries whoever goes through her: a stream with nothing under it, that keeps its own shape. It wells
//! up on her tongue, runs down her throat, goes round her heart, up with her breath, and away over the cloud.

use std::f32::consts::PI;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::hash;
use super::super::sky::{MOON, VEIL_WGSL};
use super::super::sparks::quads;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};

/// How far its surface is under the middle of the ride.
pub const UNDER: f32 = 0.84;

/// The stream at one place.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Bed {
    /// The middle of its surface: what it carries is over that.
    pub middle: Vec3,
    /// The ways across and up from it.
    pub right: Vec3,
    pub up: Vec3,
    /// How far it reaches to the left and to the right.
    pub half: [f32; 2],
    /// How thick it is in the middle.
    pub thick: f32,
    /// How far it has left what it lay on, `0.0..=1.0`: what lies is flat, what hangs in the air is round.
    pub free: f32,
}

/// Where something wanders to that no two places have the same, `-1.0..=1.0`, about one bend to every unit of `x`.
pub fn wander(x: f32, seed: u32) -> f32 {
    let one = |x: f32, seed: u32| {
        let i = x.floor();
        let at = |k: f32| hash((i + k + 4096.0) as u32, seed);
        let t = x - i;
        let t = t * t * (3.0 - 2.0 * t);
        at(0.0) + (at(1.0) - at(0.0)) * t
    };
    (one(x, seed) * 1.36 + one(x * 2.3 + 7.0, seed + 1) * 0.64) - 1.0
}

/// Its outside from `from` to `to` metres. `uv.x` = metres from `from`, `uv.y` = the share of its half width across,
/// on top; and below three more than that.
pub fn ribbon(from: f32, to: f32, bed: impl Fn(f32) -> Bed) -> MeshData {
    const STEP: f32 = 0.22;
    const TOP: u16 = 22;
    const BELOW: u16 = 14;
    let rows = ((to - from) / STEP).ceil().max(2.0) as u16;
    let point = |bed: &Bed, s: f32, j: u16| {
        let Bed {
            middle,
            right,
            up,
            half,
            thick,
            free,
        } = *bed;
        let (y, x, more);
        // What hangs is round on top as well, and thin where it ends.
        let round = |x: f32| -0.30 * free * x * x;
        if j <= TOP {
            // Closer together at its edges.
            let t = f32::from(j) / f32::from(TOP) * 2.0 - 1.0;
            x = (t * PI * 0.5).sin() * 0.35 + t * 0.65;
            y = round(x);
            more = 0.0;
        } else {
            let t = 1.0 - f32::from(j - TOP - 1) / f32::from(BELOW) * 2.0;
            x = (t * PI * 0.5).sin();
            let lumps = 0.80 + 0.20 * wander(s * 0.7 + 1.3 * t, 940);
            y = round(x) - thick * (1.0 - x * x).max(0.0).powf(1.15) * lumps;
            more = 3.0;
        }
        let far = if x < 0.0 { half[0] } else { half[1] };
        (middle + right * (x * far) + up * y, x + more)
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let across = TOP + BELOW + 2;
    for i in 0..=rows {
        let s = from + (to - from) * f32::from(i) / f32::from(rows);
        let [before, here, after] = [s - 0.05, s, s + 0.05].map(|s| (bed(s), s));
        for j in 0..across {
            let at = |(bed, s): &(Bed, f32), j: u16| point(bed, *s, j);
            let (p, uv) = at(&here, j);
            let along = at(&after, j).0 - at(&before, j).0;
            let (first, last) = if j <= TOP {
                (0, TOP)
            } else {
                (TOP + 1, across - 1)
            };
            let round =
                at(&here, (j + 1).min(last)).0 - at(&here, j.saturating_sub(1).max(first)).0;
            // Across, on, up: on top the points go to the right, below back to the left.
            let n = round.cross(along).normalize_or(Vec3::Y);
            (mesh.vertices).push(Vertex::new(p.to_array(), n.to_array(), [s - from, uv]));
        }
    }
    for i in 0..rows {
        for j in (0..across - 1).filter(|j| *j != TOP) {
            let a = i * across + j;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// Uniform 0 = (seconds, metres at which this piece begins, how brightly her heart shines, how much of it there is),
/// 1 = her heart, 2 = whoever rides, and how far on they are, 3 = (from where on it hangs in the air, where it leaves
/// her, where it ends, where it begins), 4 = the hole it is seen through from within her, and how wide that is, or nothing.
const STREAM_WGSL: &str = r#"
const MOON = MOON_WAY;
struct Wet {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
// Where the room goes over into the ride the water stands in a ripple, as over a stone: the two do not know of each
// other how far it has flowed.
fn flows(s: f32) -> f32 { return smoothstep(0.1, 1.5, abs(s)); }
// How far it has left her tongue.
fn hangs(s: f32) -> f32 { return smoothstep(model.custom[3].x - 7.0, model.custom[3].x, s); }
fn waves(s: f32, x: f32, t: f32) -> f32 {
    let q = s - t * 3.0;
    return ((noise2(vec2<f32>(q * 0.8, x * 1.3 + 4.0)) - 0.5) * 0.10 + 0.022 * sin(q * 2.9 + x * 2.0)) * flows(s);
}
// The water parts before whoever sits in it, and stands up beside them.
fn parted(s: f32, x: f32) -> f32 {
    let ahead = s - model.custom[2].w;
    let bow = exp(-pow((abs(x) - 0.60 - 0.14 * max(-ahead, 0.0)) / 0.20, 2.0)) * smoothstep(1.5, 0.2, ahead) * exp(min(ahead, 0.0) * 0.55);
    let hollow = exp(-x * x * 5.0) * exp(-pow(ahead / 0.9, 2.0));
    return 0.15 * bow - 0.13 * hollow;
}
@vertex
fn vs_main(v: VertIn) -> Wet {
    let s = v.uv.x + model.custom[0].y;
    let t = model.custom[0].x;
    let n = unpacked(v.normal_oct);
    var lift = waves(s, v.uv.y, t);
    if (v.uv.y < 1.5) { lift += parted(s, v.uv.y); }
    // In the air nothing holds it: it swells and shrinks as it goes.
    let free = hangs(s);
    let q = s - t * 3.0;
    lift += free * (noise2(vec2<f32>(q * 0.42, 40.0 + sign(v.uv.y) * 5.0)) - 0.5) * 0.30 * smoothstep(0.25, 0.9, abs(select(v.uv.y, v.uv.y - 3.0, v.uv.y > 1.5)));
    var out: Wet;
    out.world_pos = v.pos + n * lift;
    out.world_normal = n;
    out.uv = v.uv;
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
// Its skin: long smooth tongues of current with small quick ones over them.
fn skin(q: vec2<f32>, fine: f32) -> f32 {
    let bend = noise2(q * vec2<f32>(0.5, 1.1)) * 1.4;
    let a = noise2(vec2<f32>(q.x * 0.75, q.y * 2.4 + bend));
    let b = noise2(vec2<f32>(q.x * 1.9 + 7.0, q.y * 5.5 + bend * 2.0));
    var c = 0.5;
    if (fine > 0.0) { c = noise2(vec2<f32>(q.x * 6.0, q.y * 11.0 + bend * 3.0)); }
    return 0.090 * a + 0.034 * b + 0.011 * c * fine;
}
fn slopes(q: vec2<f32>, fine: f32) -> vec2<f32> {
    let e = 0.035;
    let h = skin(q, fine);
    return vec2<f32>(skin(q + vec2<f32>(e, 0.0), fine) - h, skin(q + vec2<f32>(0.0, e), fine) - h) / e;
}
// Broken water: rags of it, drawn out along the current, each turned against the last so that they have no grain.
fn foams(q: vec2<f32>) -> f32 {
    let a = mat2x2<f32>(0.80, 0.60, -0.60, 0.80);
    let p = q * vec2<f32>(1.5, 3.4);
    let r = a * p * 2.7 + 3.0;
    let t = a * r * 2.3 + 9.0;
    return noise2(p) * 0.34 + noise2(r) * 0.30 + noise2(t) * 0.22 + noise2(a * t * 2.1) * 0.14;
}
// And the lace of bubbles between them, for whoever is close by.
fn bubbles(q: vec2<f32>, t: f32) -> f32 {
    let p = q * vec2<f32>(8.0, 15.0);
    let bent = p + (vec2<f32>(noise2(p * 0.7), noise2(p * 0.7 + 8.0)) - 0.5) * 1.6;
    return clamp(net(bent, t * 0.5) * 1.1 + net(bent * 2.3 + 4.0, t * 0.5) * 0.5, 0.0, 1.0);
}
fn sky_of(r: vec3<f32>) -> vec3<f32> {
    let up = max(r.y, 0.0);
    return mix(vec3<f32>(0.060, 0.062, 0.140), vec3<f32>(0.010, 0.016, 0.052), smoothstep(0.0, 0.7, up)) + vec3<f32>(0.75, 0.82, 1.0) * (pow(max(dot(r, MOON), 0.0), 300.0) * 2.6 + pow(max(dot(r, MOON), 0.0), 24.0) * 0.13);
}
@fragment
fn fs_main(in: Wet) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let t = how.x;
    let s = in.uv.x + how.y;
    let below = in.uv.y > 1.5;
    let x = select(in.uv.y, in.uv.y - 3.0, below);
    let bounds = model.custom[3];
    let away = in.world_pos - scene.camera_pos.xyz;
    let far = length(away);
    let v = away / max(far, 0.01);
    // From within her one sees what runs outside through the hole only, and not in her throat, which is wider than her brow.
    let gap = model.custom[4];
    if (gap.w > 0.0 && length(cross(gap.xyz - scene.camera_pos.xyz, v)) > gap.w) { discard; }
    let air = hangs(s);
    if (below && air < 0.02) { discard; }
    let side = select(0.0, 57.0, x > 0.0);
    let runs = s - t * 3.0;
    // Where it ends to either side: on her tongue where her flank stops it; in the air nowhere for long, for it runs out in
    // tongues and thins to a film, and those go along with it.
    let reach = 1.02 - 0.46 * noise2(vec2<f32>(runs * 0.42 + 3.0, side)) - 0.20 * noise2(vec2<f32>(runs * 1.35, side + 7.0 + x * 1.5)) - 0.10 * noise2(vec2<f32>(runs * 4.1, side + 15.0 + x * 5.0));
    let within = mix(1.0, reach, air) - abs(x);
    // Beyond that there is none, whatever its foam does.
    if (within < -0.08) { discard; }
    var n = normalize(in.world_normal);
    // The ways along it and across it, from how it lies in the picture.
    let px = dpdx(in.world_pos);
    let py = dpdy(in.world_pos);
    let ux = dpdx(in.uv);
    let uy = dpdy(in.uv);
    let turn = sign(ux.x * uy.y - ux.y * uy.x);
    let on = normalize((px * uy.y - py * ux.y) * turn + 1e-6);
    let aside = normalize((py * ux.x - px * uy.x) * turn + 1e-6);
    let fine = smoothstep(16.0, 4.0, far);
    // In the middle it is quickest.
    let q = vec2<f32>(s - t * 3.0, x * 1.25 + select(0.0, 9.0, below));
    let goes = flows(s);
    let still = vec2<f32>(s * 1.6, q.y);
    // Away from the ripple there is only what flows: the other costs as much again, and would not be seen.
    var slope = vec2<f32>(0.0);
    if (goes > 0.0) { slope = slopes(q, fine) * goes; }
    if (goes < 1.0) { slope += slopes(still, fine) * (1.0 - goes); }
    let calm = smoothstep(34.0, 7.0, far) * 0.85 + 0.15;
    n = normalize(n - (on * slope.x + aside * slope.y) * calm);
    if (dot(n, v) > 0.0) { n = normalize(n - v * dot(n, v) * 1.05); }
    let r = reflect(v, n);
    let out = smoothstep(bounds.y - 7.0, bounds.y + 1.0, s);

    let to = model.custom[1].xyz - in.world_pos;
    let d2 = dot(to, to);
    let way = to / sqrt(d2);
    let glow = (0.35 + 0.80 * mix(0.5, how.z, smoothstep(1.0, 7.0, s)) + 0.8 * model.custom[1].w) * (1.0 - out);
    let near_heart = 42.0 / (30.0 + d2) + 0.10;

    // It is clear, and as dark as what is under it. It has a light of its own that runs in long threads with the
    // current, and small stars go with it.
    let film = smoothstep(0.0, mix(0.30, 0.34, air), within);
    let thick = sqrt(max(1.0 - x * x, 0.0)) * (0.25 + 0.75 * film);
    let cosi = clamp(-dot(n, v), 0.0, 1.0);
    let bend = (noise2(q * vec2<f32>(0.45, 1.3) + 30.0) - 0.5) * 2.2;
    let strand = 1.0 - abs(noise2(vec2<f32>(q.x * 0.55, q.y * 3.6 + bend)) * 2.0 - 1.0);
    let hair = 1.0 - abs(noise2(vec2<f32>(q.x * 1.3 + 5.0, q.y * 9.0 + bend * 2.4)) * 2.0 - 1.0);
    let strands = (smoothstep(0.62, 1.0, strand) * 0.55 + smoothstep(0.72, 1.0, hair) * 0.45 * fine) * goes;
    var threads = 0.0;
    if (goes > 0.0) { threads = net(q * vec2<f32>(1.3, 2.2), t * 0.8) * goes; }
    if (goes < 1.0) { threads += net(still * vec2<f32>(1.3, 2.2), 0.0) * (1.0 - goes); }
    let teal = mix(vec3<f32>(0.10, 0.50, 0.52), vec3<f32>(0.07, 0.30, 0.42), out);
    var body = vec3<f32>(0.003, 0.018, 0.026) + teal * (0.045 * thick + 0.30 * strands * strands + 0.16 * min(threads, 0.9));
    body += vec3<f32>(0.40, 0.085, 0.030) * glow * near_heart * 0.10 * (0.3 + strands);
    let cell = q * vec2<f32>(2.6, 4.2);
    let i = floor(cell);
    let star = hash22(i);
    let off = length((fract(cell) - 0.2 - 0.6 * star) / vec2<f32>(1.0, 1.6));
    let lit = smoothstep(0.70, 0.95, hash21(i + 3.3));
    body += mix(vec3<f32>(0.75, 0.92, 1.0), vec3<f32>(1.0, 0.80, 0.50), star.x) * lit * (exp(-off * off * 900.0) * 1.1 + exp(-off * 16.0) * 0.05) * smoothstep(14.0, 5.0, far) * goes;

    // What stands in it: the red of her and her heart, or the night.
    var stands = mix(vec3<f32>(0.060, 0.014, 0.022), vec3<f32>(0.040, 0.022, 0.075), smoothstep(-0.3, 0.8, r.y)) * (0.5 + 0.7 * glow);
    let toward = max(dot(r, way), 0.0);
    stands += vec3<f32>(1.0, 0.42, 0.16) * (pow(toward, 9.0) * 0.14 + pow(toward, 70.0) * 1.2) * glow * near_heart * 1.4;
    stands = mix(stands, sky_of(r), out);
    let edge = 0.03 + 0.97 * pow(1.0 - cosi, 5.0);

    // White where it breaks: along its edges, beside whoever parts it, and where her breath takes it up.
    let ahead = s - model.custom[2].w;
    // There is next to none on its underside.
    var lace = 0.45;
    if (!below) {
        lace = 0.0;
        if (goes > 0.0) { lace = foams(q) * goes; }
        if (goes < 1.0) { lace += foams(still) * (1.0 - goes); }
    }
    let breath = smoothstep(bounds.y - 11.0, bounds.y - 1.0, s) * smoothstep(bounds.y + 22.0, bounds.y + 4.0, s);
    let wake = exp(-pow((abs(x) - 0.62 - 0.14 * max(-ahead, 0.0)) / 0.17, 2.0)) * smoothstep(1.6, 0.2, ahead) * exp(min(ahead, 0.0) * 0.40);
    // Here and there along its edges, not all along them.
    let broken = smoothstep(0.36, 0.72, noise2(vec2<f32>(q.x * 0.33 * goes + s * 0.4 * (1.0 - goes), side + 31.0)));
    let rim = smoothstep(mix(0.20, 0.30, air), 0.0, within) * (0.35 + 0.65 * broken);
    let much = min(rim * mix(0.44, 0.52, air) + 0.34 * wake + 0.24 * breath, 0.62) + 0.12 * (1.0 - goes);
    let near = smoothstep(9.0, 3.0, far);
    var foam = smoothstep(0.80 - much, 1.20 - much, lace) * select(1.0, 0.35, below);
    var fizz = 0.5;
    if (near > 0.0 && much > 0.16 && !below) {
        fizz = mix(0.5, bubbles(mix(still, q, goes), t), near);
        // Thick in the middle of a rag, and lace round it.
        let round = smoothstep(0.62 - much, 1.10 - much, lace);
        foam = mix(foam, max(foam * (0.30 + 0.55 * fizz), round * smoothstep(0.10, 0.95, fizz) * 0.42), near);
    }
    let white = mix(vec3<f32>(0.13, 0.26, 0.31) + vec3<f32>(0.42, 0.15, 0.07) * glow * near_heart, vec3<f32>(0.24, 0.29, 0.42) * (0.55 + 0.45 * max(n.y, 0.0)), out);

    // How much of what is behind it one does not see: little straight on, all of it at a glance.
    let clear = (mix(0.22, 0.34, max(air, out)) + 0.14 * out + 0.16 * thick * air + 0.30 * strands) * (mix(0.12, 0.30, air) + mix(0.88, 0.70, air) * film);
    let deep = clamp(clear / max(cosi, 0.30), 0.0, 0.90);
    var there = max(deep, edge);
    var c = mix(body * 1.7, stands, edge) + stands * 0.10;
    c = mix(c, white * (0.62 + 0.55 * lace + 0.65 * fizz), foam);
    there = max(there, foam * 0.88);
    // In the air its rim frays, and what is left of it there is drops.
    let frays = smoothstep(0.0, 0.07, within + (lace - 0.5) * 0.16 * air);
    there *= mix(1.0, frays, air) * smoothstep(0.0, 1.6, s - bounds.w) * smoothstep(0.0, 5.0, bounds.z - s);
    // In the bank of cloud it is lost in the white of that, first what is broken of it.
    let deep_in = smoothstep(38.0, 12.0, scene.fog_params.y) * step(0.01, scene.fog_params.y);
    let pale = smoothstep(0.0, 1.0, deep_in * 1.7 - 0.55 * (1.0 - lace) - 0.35 * (1.0 - rim));
    c = mix(c, scene.fog_color.rgb * (0.90 + 0.14 * lace), 0.92 * pale * mix(0.30 + 0.45 * deep_in, 1.0, veil(far)));
    // Its edge is the first of it to go.
    there = mix(there, there * smoothstep(0.0, 1.0, within * 1.1 + 0.25 * (lace - 0.5)), deep_in);
    there *= 1.0 - smoothstep(0.55, 0.78, veil(far) + 0.12 * (lace - 0.5));
    if (there < 0.02) { discard; }
    return vec4<f32>(veiled(c, far), there * how.w);
}
"#;

/// The water that begins `from` metres on; her heart is at `heart`, and `bounds` as in the shader's uniform 3.
pub fn look(from: f32, heart: Vec3, bounds: [f32; 4]) -> ShaderMaterial {
    let moon = MOON.normalize();
    let moon = format!("vec3<f32>({:.4}, {:.4}, {:.4})", moon.x, moon.y, moon.z);
    let wgsl = STREAM_WGSL.replace("MOON_WAY", &moon);
    ShaderMaterial::new([MODULE_WGSL, COMMON_WGSL, VEIL_WGSL, &wgsl].concat())
        .transparent()
        .with_depth_write(true)
        .with_uniform(0, [0.0, from, 0.5, 1.0])
        .with_uniform(1, heart.extend(0.0).to_array())
        .with_uniform(2, [0.0, 0.0, 0.0, -100.0])
        .with_uniform(3, bounds)
}

/// What flies off its edges, and what runs off it in strings of drops: `pos` = where from, the normal the way out, `uv` = the
/// corner, twice as large on its left, and four times as large again for what runs off.
/// Uniform 0 = (seconds, how brightly her heart shines, how far outside her this is, ..), 1 = her heart, 2 = whoever rides, 3 = the
/// blowhole.
const SPRAY_WGSL: &str = r#"
struct Speck {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) tint: vec3<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Speck {
    let how = model.custom[0];
    let one = hash22(v.pos.xz * 13.7 + v.pos.y * 5.1);
    let two = hash22(v.pos.zx * 9.1 + v.pos.y * 3.3 + 20.0);
    let kind = abs(v.uv.x);
    let falls = kind > 3.5;
    let side = select(1.0, -1.0, (kind > 1.5 && kind < 3.0) || kind > 6.0);
    let aside = unpacked(v.normal_oct);
    let on = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), aside)) * side;
    let near = exp(-dot(v.pos - model.custom[2].xyz, v.pos - model.custom[2].xyz) * 0.22);
    let hole = distance(v.pos, model.custom[3].xyz);
    let breath = smoothstep(9.0, 2.0, hole);
    let takes = select(1.1 + 0.9 * one.x, 1.25 + 0.25 * one.x, falls);
    let life = fract(how.x / takes + one.y);
    let u = life * takes;
    let there = select(step(two.x, 0.42 + 0.58 * max(near, breath)), 1.0, falls);
    // Up and out in a low bow, along with the stream, and down past it.
    var p = v.pos + on * u * 3.0 + aside * (u * (0.18 + 0.55 * two.y + 0.7 * near) - 0.12) + vec3<f32>(0.0, u * (0.75 + 1.1 * one.x + 0.9 * near + 3.2 * breath) - 2.2 * u * u, 0.0);
    // What runs off goes all one way and comes apart as it falls.
    if (falls) {
        let apart = (vec3<f32>(two.x, one.x, two.y) - 0.5) * (0.05 + 0.34 * u * u);
        p = v.pos + on * u * 1.7 + aside * u * 0.85 + vec3<f32>(0.0, 0.25 * u - 1.55 * u * u, 0.0) + apart;
    }
    let way = p - scene.camera_pos.xyz;
    let far = length(way);
    var right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    var top = normalize(cross(right, way));
    if (falls) {
        // Drawn out the way it falls, the more the less it has come apart.
        let goes = on * 1.7 + aside * 0.85 + vec3<f32>(0.0, 0.25 - 3.1 * u, 0.0);
        right = normalize(cross(way, goes));
        top = normalize(cross(right, way)) * (1.4 + 2.6 * exp(-u * 2.2));
    }
    let own = select(0.012 + 0.030 * two.x * two.x, 0.008 + 0.013 * two.x * two.x, falls);
    let size = max(own, far * 0.0016);
    let corner = sign(v.uv);
    var out: Speck;
    out.clip_pos = scene.view_proj * vec4<f32>(p + (right * corner.x + top * corner.y) * size, 1.0);
    out.at = corner;
    let to = model.custom[1].xyz - p;
    let warm = vec3<f32>(1.0, 0.46, 0.20) * (0.4 + how.y) * 40.0 / (30.0 + dot(to, to)) * (1.0 - how.z);
    out.tint = (vec3<f32>(0.30, 0.52, 0.62) + warm) * there * select(1.0, 0.42, falls) * smoothstep(0.0, select(0.08, 0.30, falls), life) * smoothstep(1.0, 0.6, life) * min(own * own / (size * size) * 1.6, 1.0) * smoothstep(0.25, 0.9, far) * (1.0 - veil(far));
    return out;
}
@fragment
fn fs_main(in: Speck) -> @location(0) vec4<f32> {
    let r = length(in.at);
    return vec4<f32>(in.tint * (exp(-r * r * 9.0) * 1.1 + exp(-r * 4.0) * 0.15 * max(1.0 - r, 0.0)), 1.0);
}
"#;

/// How many metres apart it runs off, about.
const RUNS_OFF: f32 = 3.4;

/// The drops along `from` to `to` metres of a stream, `many` to a metre.
pub fn spray(from: f32, to: f32, many: f32, bed: impl Fn(f32) -> Bed) -> MeshData {
    let count = ((to - from) * many) as usize;
    quads(count, |k, corner| {
        let k = k as u32;
        // A third run off in strings, each from its own place on the one side or the other.
        let falls = hash(k, 925) < 0.35;
        let count = ((to - from) / RUNS_OFF).ceil().max(1.0);
        let string = (hash(k, 926) * count) as u32;
        let s = if falls {
            let at = (string as f32 + 0.15 + 0.7 * hash(string, 927)) / count;
            from + (to - from) * at + 0.9 * (hash(k, 928) - 0.5).powi(3) * 4.0
        } else {
            from + (to - from) * hash(k, 921)
        };
        let Bed {
            middle,
            right,
            up,
            half,
            free,
            ..
        } = bed(s);
        let left = if falls {
            hash(string, 929) >= 0.5
        } else {
            hash(k, 922) >= 0.5
        };
        let side = if left { -1.0 } else { 1.0 };
        let far = half[usize::from(!left)];
        let out = if falls {
            1.0 - 0.40 * free - 0.04 * hash(k, 923)
        } else {
            (1.0 - 0.45 * free) + 0.35 * free * hash(k, 923) - 0.15 * hash(k, 924)
        };
        let at = middle + right * (side * far * out) + up * (0.06 - 0.16 * free);
        // Not on her tongue: there is nowhere to run to.
        let kind = if falls && free > 0.9 { 4.0 } else { 1.0 };
        let much = if side < 0.0 { 2.0 * kind } else { kind };
        Vertex::new(
            at.to_array(),
            (right * side).to_array(),
            corner.map(|c| c.signum() * much),
        )
    })
}

/// Their look.
pub fn drops(heart: Vec3, hole: Vec3) -> ShaderMaterial {
    ShaderMaterial::new([MODULE_WGSL, COMMON_WGSL, VEIL_WGSL, SPRAY_WGSL].concat())
        .additive()
        .with_depth_write(false)
        .with_double_sided(true)
        .with_uniform(1, heart.extend(0.0).to_array())
        .with_uniform(3, hole.extend(0.0).to_array())
}
