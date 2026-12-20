//! The sea and the evening over it. The sea stands high over the windows when the ride comes to
//! them and goes down as the rider goes on: how high it stands is a matter of how far one has come,
//! so nothing moves it but the ride itself.

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::super::first::{BINDINGS_WGSL, glass};
use super::super::style;
use super::{LAST_BEND, OPEN, Passage};
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;

/// How far the sea reaches, in metres.
const REACHES: f32 = 420.0;
/// Metres from the first window by which the sea has gone down, and how far under the middle of the
/// tube it stands there.
const DOWN: (f32, f32) = (47.0, 1.42);
/// How high the sun stands and how far left of the way on, in radians.
const SUN: (f32, f32) = (0.135, 0.40);

/// The way to the sun.
pub(super) fn sun(line: &Passage) -> Vec3 {
    let (sin, cos) = SUN.1.sin_cos();
    let ahead = line.along.with_y(0.0).normalize_or(Vec3::X);
    ((ahead * cos - line.right * sin) * SUN.0.cos() + Vec3::Y * SUN.0.sin()).normalize()
}

/// What everything out there knows. Uniform 0 = the middle of the tube at the first window, `w` =
/// metres to where the last bend starts; 1 = the unit way on; 2 = the way to the sun; 3 = the middle
/// of the last bend in plan, the height of the tube where it starts, and its radius.
pub(super) const EVENING_WGSL: &str = r#"
fn ridden(at: vec3<f32>) -> f32 {
    return dot(at - model.custom[0].xyz, model.custom[1].xyz);
}
// How high the sea stands now.
fn level() -> f32 {
    let on = clamp(ridden(scene.camera_pos.xyz), -30.0, DOWN_BY);
    var h = mix(6.2, 0.78, smoothstep(-4.0, 16.0, on));
    h = mix(h, -0.42, smoothstep(13.0, 34.0, on));
    h = mix(h, -DOWN_UNDER, smoothstep(31.0, DOWN_BY, on));
    return model.custom[0].y + model.custom[1].y * on + h;
}
// Whether `p` is inside the tube of the last bend, or of the straight before it.
fn in_the_tube(p: vec3<f32>) -> bool {
    let o = model.custom[0];
    let a = model.custom[1].xyz;
    let s = ridden(p);
    // From where the tube has closed again nothing on this side of its mouth can be seen.
    if (s > CLOSES && ridden(scene.camera_pos.xyz) > CLOSES + 1.0) { return true; }
    if (s < o.w + 0.5) {
        return s > -26.0 && length(p - o.xyz - a * s) < TUBE;
    }
    let bend = model.custom[3];
    let q = p.xz - bend.xy;
    let flat_a = normalize(a.xz);
    let start = vec2<f32>(-flat_a.y, flat_a.x);
    // Round from where the bend starts, to the left.
    let turned = atan2(dot(q, flat_a), dot(q, start));
    let part = clamp(turned / BEND_TURNS, 0.0, 1.0);
    let y = bend.z - BEND_FALLS * part;
    return turned > -0.1 && turned < BEND_TURNS + 0.3 && length(vec2<f32>(length(q) - bend.w, p.y - y)) < TUBE;
}
// How much of a place `y` high is out of the water.
fn dry(y: f32) -> f32 { return smoothstep(-0.05, 0.05, y - level()); }

const GOLD = vec3<f32>(1.0, 0.60, 0.30);

// The hill over the sea, far off to the right: how high its back is at `x` radians from its middle.
fn ridge(x: f32) -> f32 {
    let back = 0.118 * exp(-x * x / 0.135) + 0.060 * exp(-(x - 0.62) * (x - 0.62) / 0.10) + 0.030 * exp(-(x + 0.60) * (x + 0.60) / 0.06);
    return back + 0.006 * (noise2(vec2<f32>(x * 23.0, 1.0)) - 0.5) + 0.0035 * noise2(vec2<f32>(x * 120.0, 7.0)) * smoothstep(0.01, 0.05, back) - 0.010;
}
// The sky, looking along `d`, with the sun in it, `soft` radians out of focus.
fn sky(d: vec3<f32>, soft: f32) -> vec3<f32> {
    let s = model.custom[2].xyz;
    let up = max(d.y, 0.0);
    let flat_d = normalize(vec2<f32>(d.x, d.z) + vec2<f32>(1e-5, 0.0));
    let flat_s = normalize(vec2<f32>(s.x, s.z));
    let by = dot(flat_d, flat_s);
    let side = 0.5 + 0.5 * by;
    let low = mix(vec3<f32>(0.34, 0.22, 0.28), vec3<f32>(1.25, 0.50, 0.135), pow(side, 3.5));
    let middle = mix(vec3<f32>(0.160, 0.190, 0.320), vec3<f32>(0.62, 0.36, 0.22), pow(side, 3.0));
    let high = vec3<f32>(0.050, 0.105, 0.215);
    var c = mix(low, middle, smoothstep(0.0, 0.20, up));
    c = mix(c, high, smoothstep(0.10, 0.85, up));
    // Long thin cloud, lit from under.
    let q = d.xz / (up + 0.10);
    let t = scene.time.x;
    let drawn = vec2<f32>(dot(q, flat_s), dot(q, vec2<f32>(-flat_s.y, flat_s.x)));
    let cloud = noise2(drawn * vec2<f32>(0.9, 0.34) + t * 0.004) * 0.55 + noise2(drawn * vec2<f32>(2.7, 0.8) + 4.0) * 0.30 + noise2(drawn * vec2<f32>(8.1, 2.1) + 9.0) * 0.15;
    let there = smoothstep(0.47, 0.74, cloud) * smoothstep(0.015, 0.09, up);
    c = mix(c, mix(vec3<f32>(0.40, 0.27, 0.32), vec3<f32>(1.85, 0.72, 0.24), pow(side, 2.5)) * mix(1.0, 0.62, smoothstep(0.1, 0.7, up)), there * 0.72);
    let near = max(dot(d, s), 0.0);
    c += vec3<f32>(1.0, 0.52, 0.18) * (0.40 * pow(near, 9.0) + 0.9 * pow(near, 70.0) + 3.0 * pow(near, 900.0));
    let off = acos(clamp(dot(d, s), -1.0, 1.0));
    c += vec3<f32>(34.0, 18.0, 6.5) * smoothstep(0.0205 + soft, 0.0175 - min(soft, 0.0170), off) * (0.019 * 0.019) / ((0.019 + soft) * (0.019 + soft));
    // The hill, with the observatory on it and the lamps lit on the way up.
    let a = atan2(flat_d.x * model.custom[1].z - flat_d.y * model.custom[1].x, flat_d.x * model.custom[1].x + flat_d.y * model.custom[1].z);
    let x = -a - 0.74;
    if (abs(x) < 1.5) {
        let y = asin(clamp(d.y, -1.0, 1.0));
        let blur = 0.0011 + soft;
        let back = ridge(x);
        var body = smoothstep(back + blur, back - blur, y);
        let o = vec2<f32>(x - 0.012, y - ridge(0.012));
        let drum = smoothstep(blur, -blur, max(abs(o.x) - 0.0125, o.y - 0.012)) * step(-0.02, o.y);
        let dome = smoothstep(blur, -blur, length(o - vec2<f32>(0.0, 0.012)) - 0.0135);
        body = max(body, max(drum, dome));
        let haze = mix(low, vec3<f32>(0.30, 0.24, 0.30), 0.45);
        let woods = noise2(vec2<f32>(x * 90.0, y * 260.0)) * 0.6 + noise2(vec2<f32>(x * 260.0, y * 700.0)) * 0.4;
        var dark = mix(mix(vec3<f32>(0.030, 0.034, 0.052), vec3<f32>(0.058, 0.050, 0.062), woods), haze, 0.16 + 0.46 * smoothstep(0.045, 0.0, y));
        // The sun catches the slopes that face it.
        dark += vec3<f32>(0.17, 0.065, 0.022) * (0.4 + 0.9 * woods) * smoothstep(0.42, 0.75, noise2(vec2<f32>(x * 17.0 - y * 30.0, y * 34.0 + x * 5.0))) * smoothstep(0.0, 0.5, side) * smoothstep(0.0, 0.05, y);
        c = mix(c, dark, body);
        for (var k = 0; k < 9; k++) {
            let f = f32(k);
            let lx = 0.25 - 0.030 * f + 0.02 * sin(f * 2.3);
            let at = vec2<f32>(lx, ridge(lx) * (0.16 + 0.085 * f));
            let r = length(vec2<f32>(x, y) - at);
            c += vec3<f32>(2.6, 1.5, 0.62) * (exp(-r * r / (blur * blur * 1.3)) * 0.0011 / blur + 0.035 * exp(-r * 260.0));
        }
        let slit = length(o - vec2<f32>(0.002, 0.017));
        c += vec3<f32>(2.4, 1.5, 0.7) * exp(-slit * slit / (blur * blur * 1.6)) * 0.0011 / blur;
    }
    return c;
}
// The sea itself, looking along `d` in it.
fn depths(d: vec3<f32>) -> vec3<f32> {
    var c = mix(vec3<f32>(0.0018, 0.0120, 0.0200), vec3<f32>(0.0110, 0.0760, 0.0920), smoothstep(-0.95, 0.12, d.y));
    c = mix(c, vec3<f32>(0.150, 0.330, 0.270), pow(smoothstep(0.02, 1.0, d.y), 1.2));
    let s = model.custom[2].xyz;
    let bent = normalize(vec3<f32>(s.x * 0.75, 0.68, s.z * 0.75));
    return c + vec3<f32>(0.46, 0.33, 0.14) * pow(max(dot(d, bent), 0.0), 7.0);
}
// What is left of `color`, at `at`, by the time it has come through `far` metres of it.
fn sunk(color: vec3<f32>, way: vec3<f32>, far: f32) -> vec3<f32> {
    let keep = exp(-vec3<f32>(0.170, 0.070, 0.062) * far);
    return color * keep + depths(way) * (1.0 - keep);
}
// The swell: how the surface leans at `p`, the finest of it gone where a pixel is wider than it.
fn lean(p: vec2<f32>, far: f32) -> vec2<f32> {
    let t = scene.time.x;
    var g = vec2<f32>(0.0);
    let turn = mat2x2<f32>(0.80, 0.60, -0.60, 0.80);
    var q = p * 0.42;
    var size = 1.0;
    for (var k = 0; k < 4; k++) {
        let wide = 1.0 / (0.42 * size);
        let fine = smoothstep(wide * 260.0, wide * 60.0, far);
        if (fine > 0.0) {
            let o = q + vec2<f32>(t * 0.21, -t * 0.13) * sqrt(size) * select(1.0, -1.0, (k & 1) == 1);
            let h = noise2(o);
            g += turn_back(k, vec2<f32>(noise2(o + vec2<f32>(0.09, 0.0)) - h, noise2(o + vec2<f32>(0.0, 0.09)) - h) / 0.09) * fine * 0.026;
        }
        q = turn * q * 2.3;
        size *= 2.3;
    }
    return g;
}
fn turn_back(k: i32, v: vec2<f32>) -> vec2<f32> {
    let a = 0.6435 * f32(k);
    return vec2<f32>(cos(a) * v.x + sin(a) * v.y, -sin(a) * v.x + cos(a) * v.y);
}
// The ripple along the glass, metres.
fn lap(s: f32) -> f32 {
    let t = scene.time.x;
    return 0.005 * sin(s * 5.1 - t * 2.3) + 0.003 * sin(s * 11.7 + t * 3.1) + 0.012 * (noise2(vec2<f32>(s * 2.3 + t * 0.5, t * 0.4)) - 0.5);
}
"#;

/// Behind everything: sky over the sea and the deep under it.
const BACKDROP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let eye = scene.camera_pos.xyz;
    let d = normalize(in.world_pos - eye);
    let over = eye.y - level();
    // The surface stops short of it: past its edge the sea goes on up to the level it has.
    if (d.y > select(max(-over, 0.0) / SEA_REACHES + 0.004, -0.012, over > 0.0)) { return vec4<f32>(sky(vec3<f32>(d.x, max(d.y, 0.0008), d.z), 0.0), 1.0); }
    return vec4<f32>(depths(d), 1.0);
}
"#;

/// The surface, from above and from below. It is not drawn inside the tube.
///
/// What it mirrors is `mirrored`, which `home/street.rs` has.
pub(super) const SURFACE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let eye = scene.camera_pos.xyz;
    let at = vec3<f32>(eye.x + v.pos.x, level(), eye.z + v.pos.z);
    return shown(at, vec3<f32>(0.0, 1.0, 0.0), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let eye = scene.camera_pos.xyz;
    let p = in.world_pos;
    if (in_the_tube(p)) { discard; }
    // From inside the last of the tube there is nothing to be seen of it.
    if (ridden(eye) > model.custom[0].w + 1.0) { discard; }
    let way = p - eye;
    let far = length(way);
    let d = way / far;
    let tilt = lean(p.xz, far);
    if (eye.y < p.y) {
        // From below: the evening, through a round window overhead, and past its edge the sea
        // again, mirrored.
        let n = normalize(vec3<f32>(tilt.x * 2.3, -1.0, tilt.y * 2.3));
        let out = refract(d, n, 1.333);
        let back = reflect(d, n);
        let under = normalize(vec3<f32>(back.x, -abs(back.y), back.z));
        let there = mirrored(p, under);
        var c = mix(depths(under) * 1.15, there.rgb, there.a);
        if (dot(out, out) > 0.5) {
            let edge = clamp(1.0 - dot(d, -n), 0.0, 1.0);
            let thin = 1.0 - pow(clamp((edge - 0.10) / 0.24, 0.0, 1.0), 3.0);
            c = mix(c, sky(normalize(vec3<f32>(out.x, max(out.y, 0.01), out.z)), 0.02) * vec3<f32>(0.86, 0.95, 0.88), thin);
        }
        return vec4<f32>(sunk(c, d, far), 1.0);
    }
    let n = normalize(vec3<f32>(-tilt.x, 1.0, -tilt.y));
    var r = reflect(d, n);
    r = normalize(vec3<f32>(r.x, abs(r.y) + 0.0015, r.z));
    let facing = clamp(dot(-d, n), 0.0, 1.0);
    let shine = 0.02 + 0.98 * pow(1.0 - facing, 5.0);
    let there = mirrored(p, r);
    let shown_in_it = mix(min(sky(r, 0.004 + 0.018 * smoothstep(20.0, 160.0, far)), vec3<f32>(9.0)), there.rgb, there.a);
    // Into it: green, with the sun in it where it is looked at across the light.
    let down = refract(d, n, 0.75);
    let inside = depths(down) * 0.80 + vec3<f32>(0.030, 0.046, 0.030) * (0.4 + 0.6 * max(dot(d.xz, model.custom[2].xz), 0.0));
    var c = mix(inside, shown_in_it, shine);
    let edge = sky(normalize(vec3<f32>(d.x, 0.004, d.z)), 0.0);
    c = mix(c, edge, 1.0 - exp(-max(far - 60.0, 0.0) / 210.0));
    return vec4<f32>(c, 1.0);
}
"#;

/// The glass of the windows, with the sea against it as far up as it stands. `uv` is metres from
/// the middle of the pane along the tube and up round it, `uv.x` spread out over 10 m steps from
/// pane to pane; uniform 5 = half its size and the radius of its corners.
const PANE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let pane = floor(in.uv.x / 10.0 + 0.5);
    let p = vec2<f32>(in.uv.x - pane * 10.0, in.uv.y);
    let half = model.custom[5].xy;
    let c = abs(p) - half + model.custom[5].z;
    let edge = -(length(max(c, vec2<f32>(0.0))) + min(max(c.x, c.y), 0.0) - model.custom[5].z);
    let own = p + pane * vec2<f32>(3.7, 1.9);
    let n = normalize(in.world_normal);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let facing = abs(dot(n, to_eye));
    let s = ridden(in.world_pos);
    let over = in.world_pos.y - level() - lap(s);
    let out = smoothstep(-0.004, 0.004, over);
    let light = mix(vec3<f32>(0.14, 0.42, 0.38), vec3<f32>(0.95, 0.62, 0.36), out);

    let low = smoothstep(half.y * 0.2, -half.y, p.y);
    let blot = noise2(own * 9.0) * 0.5 + noise2(own * 27.0) * 0.3 + noise2(own * 83.0) * 0.2;
    let creep = smoothstep(0.12 + 0.16 * low, 0.0, edge + (blot - 0.5) * 0.26);
    let haze = 0.020 + 0.035 * noise2(own * vec2<f32>(2.2, 1.3));
    // Where the sea has just been the glass is still wet: it runs down in ropes and leaves drops.
    let wet = exp(-max(over, 0.0) / 0.42) * out;
    let lane = own.x * 23.0 + (noise2(vec2<f32>(own.y * 4.0, own.x * 3.0)) - 0.5) * 1.6;
    let id = floor(lane);
    let h = hash22(vec2<f32>(id, pane + 3.0));
    let rope = abs(fract(lane) - 0.5);
    let running = step(0.45, h.x) * smoothstep(0.30, 0.10, rope) * smoothstep(0.35, 0.75, noise2(vec2<f32>(id * 3.1, own.y * 5.0 + scene.time.x * (1.2 + h.y))));
    let grid = own * 46.0;
    let g = hash22(floor(grid) + 5.0);
    let q = fract(grid) - 0.28 - 0.44 * g;
    let size = 0.08 + 0.17 * g.x * g.y;
    let drop = smoothstep(size, size * 0.72, length(q)) * step(0.72, hash21(floor(grid) + 7.0)) * step(0.02, over);
    let lit = clamp(0.5 - (q.y - q.x * 0.4) / size * 0.9, 0.0, 1.0);

    let dirt = clamp(creep * (0.35 + 0.75 * blot) + haze, 0.0, 0.92);
    let grime = mix(vec3<f32>(0.46, 0.50, 0.42), vec3<f32>(0.16, 0.17, 0.07), creep) * light * (0.40 + 0.5 * low + 0.5 * blot);
    let fresnel = 0.02 + 0.45 * pow(1.0 - facing, 4.0);
    let inside = light * (0.05 + 0.14 * noise2(vec2<f32>(s * 0.7, p.y * 1.4)));
    var color = mix(inside, grime, dirt / (dirt + fresnel));
    var alpha = clamp(dirt + fresnel, 0.0, 0.95);
    color = mix(color, light * 0.10, smoothstep(0.05, 0.0, edge) * 0.7);
    alpha = max(alpha, smoothstep(0.05, 0.0, edge) * 0.75);
    let rope_alpha = running * wet * 0.5;
    color = mix(color, light * (0.35 + 1.1 * smoothstep(0.02, 0.22, rope)), rope_alpha);
    alpha = max(alpha, rope_alpha);
    color = mix(color, light * (0.12 + 1.5 * lit * lit), drop * out);
    alpha = mix(alpha, 0.55, drop * out);
    // Where it stands against the glass it climbs it a little: a dark line with a bright one under.
    let line = exp(-pow((over - 0.002) / 0.0034, 2.0));
    let under = exp(-pow((over + 0.0075) / 0.0038, 2.0));
    color = mix(color, vec3<f32>(0.012, 0.035, 0.034), line * 0.85);
    alpha = max(alpha, line * 0.85);
    color = mix(color, vec3<f32>(1.25, 0.95, 0.60), under * 0.55);
    alpha = max(alpha, under * 0.55);
    return vec4<f32>(color, alpha);
}
"#;

/// The steel round the windows and its rubber, in whichever light falls on them. `uv.x` is metres
/// round the frame, `uv.y` metres across it, plus 1 for the bead and 2 for a bolt.
const FRAME_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let part = floor(in.uv.y + 0.5);
    let across = in.uv.y - part;
    let n = normalize(in.world_normal);
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let r = reflect(-to_eye, n);
    let grain = noise2(in.uv * vec2<f32>(160.0, 900.0));
    let worn = noise2(vec2<f32>(in.uv.x * 30.0, across * 75.0 + part * 9.0)) * 0.55 + noise2(vec2<f32>(in.uv.x * 110.0, across * 230.0)) * 0.45;
    let chips = smoothstep(0.69, 0.73, worn + noise2(vec2<f32>(in.uv.x * 3.1, part * 5.0)) * 0.22);
    var albedo = mix(vec3<f32>(0.105, 0.205, 0.195) * (0.75 + 0.4 * grain), vec3<f32>(0.175, 0.066, 0.026) * (0.5 + grain), chips);
    var gloss = 0.30 * (1.0 - 0.8 * chips);
    if (part == 1.0) { albedo = vec3<f32>(0.016, 0.018, 0.017) * (0.7 + 0.6 * grain); gloss = 0.10; }
    if (part == 2.0) { albedo = vec3<f32>(0.20, 0.20, 0.19) * (0.7 + 0.5 * grain); gloss = 0.45; }
    let out = dry(in.world_pos.y);
    let sun = model.custom[2].xyz;
    let light = mix(vec3<f32>(0.20, 0.60, 0.54), vec3<f32>(0.95, 0.60, 0.36), out);
    let above = 0.5 + 0.5 * n.y;
    let lit = light * (0.10 + 0.75 * above * above + 0.16 * (1.0 - abs(n.y)) + out * 1.3 * max(dot(n, sun), 0.0));
    let bright = smoothstep(-0.15, 0.65, r.y) * (0.45 + 0.55 * smoothstep(0.35, 0.85, length(r.xz))) + out * 2.0 * pow(max(dot(r, sun), 0.0), 12.0);
    let fresnel = pow(1.0 - max(dot(n, to_eye), 0.0), 4.0);
    return vec4<f32>(albedo * lit + light * (0.05 + 1.1 * bright) * (gloss * 0.35 + 0.5 * gloss * fresnel), 1.0);
}
"#;

/// A shader of `parts` that knows the evening; `whole` if it moves its own vertices.
pub(super) fn told(line: &Passage, rail: &Rail, whole: bool, parts: &[&str]) -> ShaderMaterial {
    let (turns, radius) = (LAST_BEND.0.to_radians(), LAST_BEND.1);
    let start = line.from + line.bend;
    let length = radius * turns;
    let falls = rail.position(start).y - rail.position((start + length).min(rail.length())).y;
    let known = format!(
        "const SEA_REACHES = {REACHES:.1};\nconst DOWN_BY = {:.3};\nconst DOWN_UNDER = {:.3};\nconst BEND_TURNS = {turns:.4};\nconst BEND_FALLS = {falls:.4};\nconst TUBE = {:.3};\nconst CLOSES = {:.3};\n",
        DOWN.0,
        DOWN.1,
        style().radius + 0.02,
        rail.length() * OPEN.1 - line.from,
    );
    let text: String = [known.as_str(), COMMON_WGSL, EVENING_WGSL]
        .into_iter()
        .chain(parts.iter().copied())
        .collect();
    let material = if whole {
        ShaderMaterial::new(format!("{}{text}", BINDINGS_WGSL))
    } else {
        ShaderMaterial::from_fragment(text)
    };
    let (o, a, s) = (line.origin, line.along, sun(line));
    let from = rail.position(start);
    let middle = from - line.right * radius;
    material
        .with_uniform(0, [o.x, o.y, o.z, line.bend])
        .with_uniform(1, [a.x, a.y, a.z, 0.0])
        .with_uniform(2, [s.x, s.y, s.z, 0.0])
        .with_uniform(3, [middle.x, middle.z, from.y, radius])
}

/// Adds a mesh that is drawn wherever the rider is.
pub(super) fn put(scene: &mut Scene, mesh: MeshData, material: ShaderMaterial, name: &str) {
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), material)
            .with_name(name)
            .with_pickable(false)
            .with_frustum_culled(false)
            .with_cast_shadow(false),
    );
}

/// Puts the sea and the sky round the ride, and lets the evening fall on the trough.
pub(super) fn add(scene: &mut Scene, rail: &Rail, line: &Passage) {
    let middle = line.at(line.bend * 0.5, 0.0, line.origin.y);
    let mut ball = sphere_mesh(REACHES * 1.2, 24, 48);
    for v in &mut ball.vertices {
        v.pos = (Vec3::from(v.pos) + middle).to_array();
    }
    let backdrop = told(line, rail, false, &[BACKDROP_WGSL]).with_double_sided(true);
    put(scene, ball, backdrop, "outside-evening");

    scene.directional_light = DirectionalLight::new(sun(line), 3.1)
        .with_color_hex(0xffb066)
        .with_csm(2, 60.0)
        .with_shadow_bias(0.0025);
    scene.hemisphere_light = Some(HemisphereLight::new(0xa9a6c0, 0x8a6a58, 0.85));
}

/// A flat disc about the rider, its rings closer together the nearer they are.
pub(super) fn disc() -> MeshData {
    const ROUND: u16 = 72;
    const RINGS: u16 = 26;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let r = REACHES * (f32::from(ring) / f32::from(RINGS)).powi(4);
        for k in 0..=ROUND {
            let (sin, cos) = (f32::from(k) / f32::from(ROUND) * std::f32::consts::TAU).sin_cos();
            mesh.vertices.push(Vertex::new(
                [cos * r, 0.0, sin * r],
                [0.0, 1.0, 0.0],
                [r, 0.0],
            ));
        }
    }
    let round = ROUND + 1;
    for ring in 0..RINGS {
        for k in 0..ROUND {
            let a = ring * round + k;
            mesh.indices
                .extend([a, a + 1, a + round, a + 1, a + round + 1, a + round]);
        }
    }
    mesh
}

/// Puts the windows in.
pub(super) fn glaze(scene: &mut Scene, rail: &Rail, line: &Passage, starts: &[f32], step: f32) {
    let window = style().window(step);
    let frame = told(line, rail, false, &[FRAME_WGSL]).with_double_sided(true);
    let pane = told(line, rail, false, &[PANE_WGSL])
        .with_uniform(
            5,
            [
                window.half,
                window.reach * style().radius,
                window.corner,
                0.0,
            ],
        )
        .with_double_sided(true)
        .transparent();
    glass::fit(scene, rail, &style(), (starts, step), (frame, pane));
}
