//! What she looks like at the window: the same animal as in the sea below, but old, wet, and so large
//! that the picture of her skin is too coarse. Everything one sees from a few metres off is worked out
//! here: creases, the marks of teeth and ropes, barnacles, and an eye.
//!
//! Uniform 0 = (towards the last light, how much of the night there is), 1 = (where the lamps of the
//! car are, how bright), 2 = (how far her eye has come round, how much of the stars in her can be seen,
//! 0, 0), 3 = (the way the car goes, how much of the last sun comes past her).

use super::eye::{ACROSS, BALL, DEEP, MIDDLE, round};
use crate::links::late::train::WINDOWS;
use crate::links::tram::car::HALF_WIDTH;
use crate::zones::whale::body::{self, EYE, GROOVES};

/// The numbers of her body for the shader.
pub(super) fn measures() -> String {
    let (at, out) = body::eye(1.0);
    let middle = at - out * DEEP;
    format!(
        "const EYE_MID = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_OUT = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_AT = vec2<f32>({:.4}, {:.4});
const BALL: f32 = {BALL:.4};
const ROUND: f32 = {:.4};
const PAINT = vec3<f32>({MIDDLE:.3}, {:.3}, {:.3});
const GROOVES: f32 = {GROOVES:.3};
const SILL: f32 = {:.3};
const HEAD: f32 = {:.3};
const GLASS: f32 = {HALF_WIDTH:.3};
",
        middle.x,
        middle.y,
        middle.z,
        out.x,
        out.y,
        out.z,
        EYE.0 * body::LENGTH,
        EYE.1,
        round(),
        ACROSS.0,
        ACROSS.1,
        WINDOWS.0,
        WINDOWS.1,
    )
}

pub(super) const PLACE_WGSL: &str = r#"
fn seconds() -> f32 { return scene.time.x; }
fn placed(q: vec3<f32>) -> vec3<f32> { return (model.world * vec4<f32>(q, 1.0)).xyz; }
fn turned(d: vec3<f32>) -> vec3<f32> { return normalize((model.world * vec4<f32>(d, 0.0)).xyz); }
fn homeward(d: vec3<f32>) -> vec3<f32> { return normalize((transpose(model.world) * vec4<f32>(d, 0.0)).xyz); }
fn looks() -> f32 { return model.custom[2].x; }
"#;

/// What has settled on her and what has happened to her. All of it goes by metres along her and round
/// her, and says how steeply it rises along the two.
pub(super) const OLD_WGSL: &str = r#"
struct Crust {
    slope: vec2<f32>,
    // How much of it is shell, how deep it lies in its own shade, and its colour.
    shell: f32,
    shade: f32,
    hue: f32,
};
// How thick they sit at `p`: on her brow, her lips and her chin, and never by her eye.
fn settled(p: vec2<f32>) -> f32 {
    let e = p - vec2<f32>(EYE_AT.x, EYE_AT.y * ROUND);
    let patch_ = noise2(p * 0.95 + 2.0) * 0.6 + noise2(p * 2.7 + 5.0) * 0.4;
    let likes = 0.10 * smoothstep(4.6, 0.8, p.x) + 0.10 * exp(-pow((e.y + 0.62) / 0.26, 2.0)) * smoothstep(0.9, 0.2, abs(e.x));
    return smoothstep(0.56, 0.86, patch_ + likes) * smoothstep(0.42, 0.62, length(e * vec2<f32>(1.0, 1.2)));
}
// Barnacles in cells `size` wide, `many` of a hundredth of the cells where they sit thickest.
fn barnacles(p: vec2<f32>, size: f32, many: f32, detail: f32) -> Crust {
    var out = Crust(vec2<f32>(0.0), 0.0, 1.0, 0.5);
    let q = p / size;
    let i = floor(q);
    var top = 0.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let g = i + vec2<f32>(f32(x), f32(y));
            let h = hash22(g + size * 91.0);
            let c = g + 0.5 + (h - 0.5) * 0.62;
            // Whether one is there goes by where its middle is, so that none is cut in half.
            if (hash21(g * 1.31 + size * 37.0) > settled(c * size) * many) { continue; }
            let off = q - c;
            let a = atan2(off.y, off.x);
            // None is quite round.
            let wide = (0.27 + 0.25 * h.x) * (1.0 + 0.09 * sin(a * 2.0 + h.y * 6.0) + 0.05 * sin(a * 5.0 + h.x * 9.0));
            let d = length(off) / wide;
            // The skin round its foot is in its shade.
            out.shade = min(out.shade, mix(0.42, 1.0, smoothstep(0.90, 1.40, d)));
            if (d > 1.0) { continue; }
            let high = (1.0 - d) * (0.6 + h.x);
            if (high < top && out.shell > 0.5) { continue; }
            top = high;
            let way = off / max(length(off), 1e-4);
            let round_ = vec2<f32>(-way.y, way.x);
            // Six plates that overlap, each ribbed from its foot to its lip.
            let six = fract(a / 6.2831853 * 6.0 + h.y);
            let seam = smoothstep(0.0, 0.10, six) * smoothstep(1.0, 0.93, six);
            let ribs = 0.5 + 0.5 * cos(a * 30.0 + h.x * 5.0);
            let mouth = 0.34 + 0.06 * h.y;
            let flank = smoothstep(mouth, mouth + 0.10, d);
            let within_ = smoothstep(mouth, mouth - 0.06, d);
            // Down in the mouth two small plates are shut.
            let beak = abs(dot(off / wide, vec2<f32>(cos(h.y * 6.0), sin(h.y * 6.0))));
            out.slope = way * (-1.05 * flank * (0.55 + 0.6 * d) + 0.9 * within_ * smoothstep(0.10, 0.24, d))
                + round_ * flank * ((six - 0.5) * 0.45 + 0.30 * detail * sin(a * 30.0 + h.x * 5.0));
            out.shell = smoothstep(1.0, 0.95, d);
            let foot = mix(0.38, 1.0, smoothstep(1.0, 0.62, d));
            out.shade = mix(foot * (0.42 + 0.58 * seam) * (1.0 - 0.25 * ribs * detail), 0.10 + 0.22 * smoothstep(0.10, 0.02, beak) + 0.10 * smoothstep(0.24, 0.10, d), within_);
            out.shade = mix(1.0, out.shade, out.shell);
            out.hue = h.y;
        }
    }
    return out;
}
// Fine cracks: the borders where two halves of a noise meet.
fn crack(p: vec2<f32>) -> f32 {
    let v = abs(noise2(p) - 0.5) * 2.0;
    return smoothstep(0.16, 0.0, v);
}
// Height of the creases of old skin, metres of hers.
fn creased(p: vec2<f32>, eye: vec2<f32>) -> f32 {
    let warp = vec2<f32>(noise2(p * 2.3), noise2(p * 2.3 + 9.0)) * 0.5;
    var h = -0.0042 * crack((p + warp * 0.5) * vec2<f32>(3.4, 9.5));
    h -= 0.0020 * crack((p + warp * 0.2) * vec2<f32>(13.0, 19.0) + 4.0);
    h += 0.0016 * noise2(p * 46.0) + 0.0007 * noise2(p * 121.0) + 0.00026 * noise2(p * 330.0);
    // Round her eye they run round it, and out from its corners.
    let e = eye * vec2<f32>(1.0, 1.28);
    let r = length(e);
    let near = smoothstep(0.72, 0.30, r) * smoothstep(0.10, 0.22, r);
    // Her lids are wrinkled across.
    let fan = noise2(vec2<f32>(atan2(e.y, e.x) * 17.0 + 1.5 * noise2(p * 9.0), r * 9.0));
    h -= 0.0024 * smoothstep(0.26, 0.0, abs(fan - 0.5)) * smoothstep(0.30, 0.18, r) * smoothstep(0.085, 0.115, r);
    let ring = noise2(vec2<f32>(r * 21.0 + 1.6 * noise2(p * 5.0), atan2(e.y, abs(e.x)) * 1.6 + step(0.0, e.x) * 7.0));
    h -= 0.0075 * smoothstep(0.24, 0.0, abs(ring - 0.5)) * near;
    let foot = noise2(vec2<f32>(atan2(e.y, abs(e.x)) * 9.0 + 2.0 * noise2(p * 4.0), r * 3.0 + step(0.0, e.x) * 5.0));
    h -= 0.0060 * smoothstep(0.20, 0.0, abs(foot - 0.5)) * smoothstep(0.80, 0.25, r) * smoothstep(0.13, 0.22, r) * smoothstep(0.75, 0.2, abs(atan2(e.y, abs(e.x))));
    return h;
}
// Pale lines: single scratches, and rakes of four where something once had her in its teeth.
fn scars(p: vec2<f32>, size: f32, much: f32) -> f32 {
    let i = floor(p / size);
    let h = hash22(i + size * 7.0);
    if (hash21(i * 1.7 + 3.0) > much) { return 0.0; }
    let c = (i + 0.3 + 0.4 * h) * size;
    let a = h.x * 6.28;
    let d = p - c;
    let along = (d.x * cos(a) + d.y * sin(a)) / size;
    var aside = d.y * cos(a) - d.x * sin(a) + 0.10 * size * along * along * (h.y - 0.5) * 8.0;
    let long = smoothstep(0.30, 0.16, abs(along));
    if (h.y > 0.45) {
        let row = clamp(round(aside / 0.045), -1.0, 2.0);
        aside -= row * 0.045;
    }
    return long * smoothstep(0.0095, 0.003, abs(aside)) * (0.5 + 0.5 * noise2(p * 31.0));
}
// The light in her: far in, further in, and stars.
fn within(p: vec2<f32>, lean: vec2<f32>, s: f32) -> vec3<f32> {
    var out = vec3<f32>(0.0);
    let head = vec3<f32>(0.10, 0.24, 0.62);
    let heart = vec3<f32>(0.40, 0.12, 0.62);
    let gold = vec3<f32>(0.85, 0.42, 0.14);
    let hue = mix(mix(head, heart, smoothstep(0.12, 0.45, s)), gold, smoothstep(0.55, 0.95, s));
    for (var k = 0; k < 3; k++) {
        let depth = 0.35 + 0.55 * f32(k);
        let q = p - lean * depth;
        let mist = noise2(q * 0.55 + f32(k) * 3.1) * 0.6 + noise2(q * 1.4 + f32(k) * 7.7) * 0.4;
        out += hue * pow(max(mist - 0.36, 0.0) * 2.0, 2.0) * 0.16;
        let cell = q * (3.2 + 2.1 * f32(k));
        let i = floor(cell);
        let h = hash22(i + 13.0 * f32(k));
        let r = length(fract(cell) - 0.25 - 0.5 * h);
        let named = step(0.90, hash21(i + 5.0));
        let star = smoothstep(0.050 + 0.035 * named, 0.0, r) + 0.18 * named * smoothstep(0.22, 0.0, r);
        out += mix(vec3<f32>(0.70, 0.84, 1.1), vec3<f32>(1.15, 0.80, 0.48), h.y) * star * step(0.42, hash21(i + 41.0)) * (0.7 + 1.6 * named);
    }
    return out;
}
"#;

pub(super) const LIT_WGSL: &str = r#"
// Where the ray from `p` along `r` meets the side of the car: a row of lit windows, `soft` metres
// out of focus.
fn windows(p: vec3<f32>, r: vec3<f32>, soft: f32) -> f32 {
    let way = model.custom[3].xyz;
    let right = cross(way, vec3<f32>(0.0, 1.0, 0.0));
    let rel = p - model.custom[1].xyz;
    let toward = dot(r, right);
    if (toward < 0.02) { return 0.0; }
    let far = (-GLASS - dot(rel, right)) / toward;
    if (far < 0.0) { return 0.0; }
    let y = rel.y + 2.0 + r.y * far;
    let z = dot(rel, way) + dot(r, way) * far;
    let s = soft * (1.0 + 0.10 * far);
    return smoothstep(SILL - s, SILL + s, y) * smoothstep(HEAD + s, HEAD - s, y) * smoothstep(4.6 + s, 4.6 - s, abs(z)) * smoothstep(60.0, 20.0, far);
}
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let hide = hide_of(in, view);
    let near = smoothstep(46.0, 22.0, far);
    let ball = in.uv.x > 1.5 && in.uv.x < 3.5;
    let fin = in.uv.y > 0.752 && in.uv.x < 0.81;
    let trunk = in.uv.x < 1.5 && !fin;
    let plate = in.uv.x > 3.5;

    // Metres along her and round her, and which way those two run.
    let back = normalize(in.back);
    let high = normalize(in.high);
    var p = vec2<f32>(in.uv.x * STUMP * LONG, in.uv.y * 8.3776 * ROUND);
    if (ball) { p = vec2<f32>(in.own.z - EYE_MID.z + EYE_AT.x, (EYE_MID.y - in.own.y) + EYE_AT.y * ROUND); }
    if (fin) { p = in.own.zx; }
    let e = p - vec2<f32>(EYE_AT.x, EYE_AT.y * ROUND);
    var n = hide.n;
    var albedo = hide.albedo;
    // Beside the ball its picture is one of an eye much smaller: only the colour of her head is left.
    let by_eye = select(0.0, smoothstep(0.62, 0.34, length(e * vec2<f32>(1.0, 1.25))), !fin && !plate);
    let head = vec3<f32>(0.050, 0.058, 0.072) * (0.75 + 0.5 * noise2(p * 3.0));
    if (ball) { albedo = head; }
    albedo = mix(albedo, head, by_eye * 0.85);
    let smooth_n = normalize(in.world_normal);
    let facing = normalize(smooth_n - view * min(dot(smooth_n, view), 0.0));
    n = normalize(mix(n, facing, by_eye * 0.9));
    let down = normalize(cross(facing, back) + vec3<f32>(1e-4));

    var wet = hide.wet;
    var shade = 1.0;
    var shell = 0.0;
    let s = in.own.z / LONG + 0.5;
    if (!plate && near > 0.0) {
        let k = 0.0035 + far * 0.00022;
        let h = creased(p, e);
        var slope = vec2<f32>(creased(p + vec2<f32>(k, 0.0), e + vec2<f32>(k, 0.0)) - h, creased(p + vec2<f32>(0.0, k), e + vec2<f32>(0.0, k)) - h) / k;
        let detail = smoothstep(9.0, 3.0, far);
        let great = barnacles(p, 0.088, 0.62, detail);
        let small = barnacles(p, 0.037, 0.50, detail);
        shell = max(great.shell, small.shell);
        slope = mix(slope, mix(small.slope, great.slope, great.shell), shell);
        n = normalize(n - (back * slope.x + down * slope.y) * near * select(1.0, 0.6, ball));
        // Lime, grey and brown, with weed in its grooves.
        let hue = mix(small.hue, great.hue, great.shell);
        var bone = mix(vec3<f32>(0.215, 0.195, 0.165), vec3<f32>(0.120, 0.112, 0.092), hue) * (0.45 + 0.9 * noise2(p * 95.0));
        bone = mix(bone, vec3<f32>(0.060, 0.066, 0.034), 0.6 * smoothstep(0.45, 0.8, noise2(p * 21.0 + 3.0)));
        // Her own skin has a grain down to the finger's width.
        let grain = noise2(p * 26.0) * 0.40 + noise2(p * 71.0) * 0.34 + noise2(p * 190.0) * 0.26 * detail;
        albedo *= 0.52 + 0.96 * grain;
        albedo = mix(albedo, bone, shell * near) * mix(1.0, min(great.shade, small.shade), near);
        // The dark she has in her creases, and the pale of what healed.
        shade = 1.0 - 0.45 * near * smoothstep(-0.001, -0.007, h) * (1.0 - shell);
        let healed = max(scars(p + 0.37, 1.55, 0.55), scars(p, 0.85, 0.30)) * (1.0 - shell) * (1.0 - by_eye);
        albedo = mix(albedo, vec3<f32>(0.26, 0.25, 0.26), healed * 0.55 * near);
        // Blotches, as large as a hand of hers.
        albedo *= 0.70 + 0.65 * smoothstep(0.30, 0.72, noise2(p * 1.7 + 11.0) * 0.6 + noise2(p * 4.9) * 0.4);
        // Water runs down her still.
        let runs = noise2(vec2<f32>(p.x * 17.0 + 0.8 * noise2(p * 2.0), p.y * 1.3 - scene.time.x * 0.10));
        wet *= mix(1.0, 0.45 + 1.9 * smoothstep(0.55, 0.80, runs), near) * (1.0 - 0.75 * shell) * mix(1.0, 0.42, by_eye);
    }
    if (trunk) {
        // The pleats of her throat, dark and a little rosy down in them.
        let side = min(in.uv.y, 0.75 - in.uv.y) * 8.3776;
        let t = clamp(s / 0.218, 0.0, 1.0);
        let lip = 1.62 - 0.30 * sin(t * 2.513) + 0.50 * smoothstep(0.62, 1.0, t) + 0.17 + 0.28 * smoothstep(0.2, 0.5, s);
        let there = smoothstep(lip, lip + 0.12, side) * smoothstep(0.018, 0.07, s) * smoothstep(0.585, 0.50, s + 0.028 * sin(side * 11.0));
        let wave = 0.5 + 0.5 * cos(side * GROOVES);
        let deep = pow(wave, 5.0) * there;
        shade *= 1.0 - 0.80 * deep;
        albedo = mix(albedo, vec3<f32>(0.11, 0.055, 0.065), deep * 0.6);
        n = normalize(n + down * sin(side * GROOVES) * wave * there * 0.55 * select(-1.0, 1.0, in.uv.y < 0.375));
    }

    // Her lips and her throat are paler, but not white: she is old, and it is getting dark.
    if (!ball) { albedo /= 1.0 + 3.4 * dot(albedo, vec3<f32>(0.3, 0.5, 0.2)); }
    let last = normalize(model.custom[0].xyz);
    let left = 1.0 - model.custom[0].w;
    // The cloud below throws the dusk back up at her, and there is little of it between her and the car.
    let above = vec3<f32>(0.11, 0.11, 0.27);
    let below = vec3<f32>(0.26, 0.145, 0.21);
    let open = smoothstep(7.0, 34.0, far) * 0.66 + 0.24;
    var light = mix(below, above, n.y * 0.5 + 0.5) * (0.22 + 0.90 * left) * open;
    let sun = vec3<f32>(1.30, 0.50, 0.25);
    light += sun * max(dot(n, last) * 0.85 + 0.15, 0.0) * 1.7 * left * smoothstep(-0.25, 0.25, dot(smooth_n, last));
    // The lit car beside her: as large a lamp as it is.
    let lamp = model.custom[1];
    let way = model.custom[3].xyz;
    let rel = in.world_pos - lamp.xyz;
    let z = dot(rel, way);
    let near_lamp = lamp.xyz + way * clamp(z, -4.2, 4.2) - in.world_pos + vec3<f32>(0.0, -0.3, 0.0);
    let d2 = dot(near_lamp, near_lamp);
    let warm = vec3<f32>(1.0, 0.60, 0.30) * lamp.w;
    light += warm * max(dot(n, near_lamp / sqrt(max(d2, 0.01))) * 0.88 + 0.12, 0.0) * 3.4 / (1.0 + d2 * 0.045);

    let ndv = max(dot(n, view), 0.0);
    let r = reflect(-view, n);
    var color = vec3<f32>(0.0);
    if (ball) {
        let u = (in.uv - vec2<f32>(PAINT.x, 0.5)) / PAINT.yz;
        // Where on the opening between the lids this is, which does not turn with the ball.
        let rest = (in.own - EYE_MID) / BALL;
        let f = vec2<f32>(rest.z, -rest.y);
        let wide = max(1.0 - pow(f.x / 0.80, 2.0), 0.0);
        let shut = max(model.custom[12].w, 0.0);
        let lower = 0.44 * wide - 0.08 * f.x;
        let upper = mix(-0.47 * wide - 0.08 * f.x, lower - 0.02, shut);
        let edge = 0.012 + far * 0.0011;
        let lid = max(smoothstep(upper + edge, upper - edge, f.y), smoothstep(lower - edge, lower + edge, f.y));
        // It is a lens over a dish: what is painted lies under the wet of it.
        let clear = facing;
        let cv = max(dot(clear, view), 0.25);
        let lean = -vec2<f32>(dot(view, back), -dot(view, high)) / cv;
        let q = (u + (lean + u * 0.35) * 0.13) * 0.80;
        let rr = length(q);
        let turn = atan2(q.y, q.x);
        let threads = noise2(vec2<f32>(turn * 13.0, rr * 3.0)) * 0.55 + noise2(vec2<f32>(turn * 31.0 + 4.0, rr * 7.0)) * 0.45;
        let pupil = smoothstep(0.015 + edge, -edge, length(q * vec2<f32>(0.74, 1.18) + vec2<f32>(0.0, 0.05 * q.x * q.x)) - 0.205);
        var iris = mix(vec3<f32>(0.30, 0.125, 0.030), vec3<f32>(0.060, 0.026, 0.010), smoothstep(0.18, 0.50, rr)) * (0.35 + 1.25 * threads * threads);
        // Light goes in on one side and gathers on the other.
        iris *= 0.55 + 1.0 * smoothstep(-0.35, 0.45, q.y);
        var white = vec3<f32>(0.040, 0.028, 0.024) * (0.7 + 0.5 * noise2(q * 9.0));
        white = mix(white, vec3<f32>(0.090, 0.022, 0.018), crack(q * vec2<f32>(5.0, 7.0) + 3.0) * 0.5);
        var dish = mix(iris, white, smoothstep(0.50, 0.60, rr));
        dish *= 1.0 - 0.85 * exp(-pow((rr - 0.53) / 0.055, 2.0));
        // The ring that old eyes have.
        dish += vec3<f32>(0.030, 0.038, 0.050) * exp(-pow((rr - 0.45) / 0.045, 2.0)) * (0.5 + 0.5 * threads);
        dish = mix(dish, vec3<f32>(0.0025, 0.002, 0.003), pupil);
        // The lids stand out over it and shade it.
        let under = smoothstep(0.0, 0.26, f.y - upper) * smoothstep(-0.01, 0.10, lower - f.y);
        let seen = dish * (light * 1.6 + warm * 0.12 + 0.012) * (0.25 + 0.75 * under);
        // And over it all a film of water, with the tram in it: one small warm strip.
        let mirrored = reflect(-view, clear);
        let bend = 0.035 + 0.965 * pow(1.0 - cv, 5.0);
        let sky = mix(below, above, mirrored.y * 0.5 + 0.5) * (0.35 + 0.9 * left) * open;
        let strip = windows(in.world_pos, mirrored, 0.30);
        var wetness = sky * bend * 1.6 + vec3<f32>(1.0, 0.58, 0.26) * strip * (0.16 + 0.5 * bend) * (0.5 + lamp.w);
        wetness *= smoothstep(0.0, 0.05, f.y - upper);
        // A line of tears along the lower lid.
        let brim = exp(-pow((lower - f.y - 0.030) / 0.018, 2.0)) * wide;
        wetness += (warm * 0.16 + vec3<f32>(0.05, 0.04, 0.065) * (0.3 + left)) * brim;
        // The lid itself is skin, thick at its edge.
        let lip = exp(-pow((f.y - upper) / 0.045, 2.0)) + exp(-pow((f.y - lower) / 0.045, 2.0));
        let hood = albedo * light * shade * 1.35 * (0.62 + 0.4 * min(lip, 1.0)) + warm * 0.018 * min(lip, 1.0);
        color = mix(seen + wetness, hood, lid);
    } else {
        color = albedo * light * shade * 1.45;
        let edge = pow(1.0 - ndv, 4.0) * (1.0 - 0.8 * by_eye);
        // Wet: the sky, the windows and the last of the sun stand in it, broken by every crease.
        color += mix(below, above, r.y * 0.5 + 0.5) * (0.025 + 0.50 * edge) * wet * (0.25 + left) * open;
        color += vec3<f32>(1.0, 0.58, 0.28) * lamp.w * windows(in.world_pos, r, 0.55) * (0.085 + 0.6 * edge) * wet * shade;
        color += sun * pow(max(dot(r, last), 0.0), 22.0) * wet * 0.55 * left;
        // Round her outline the last sun comes past her.
        let grazes = pow(1.0 - max(dot(smooth_n, view), 0.0), mix(6.0, 3.0, smoothstep(12.0, 30.0, far))) * smoothstep(-0.1, 0.8, dot(-view, last)) * (1.0 - by_eye);
        color += sun * grazes * 1.5 * left * model.custom[3].w;
        // Lilac, as she has it in the deep.
        color += vec3<f32>(0.16, 0.12, 0.26) * pow(1.0 - max(dot(smooth_n, view), 0.0), 4.0) * 0.4 * (0.35 + 0.65 * left) * (1.0 - by_eye) * shade;
        if (hide.thin > 0.0) { color += sun * 0.10 * hide.thin * left; }
    }
    // As the night comes, one sees into her.
    let inside = model.custom[2].y;
    if (inside > 0.0 && !plate && !ball) {
        let lean = vec2<f32>(dot(view, back), dot(view, down)) / max(dot(facing, view), 0.3);
        var glow = within(p, lean, s);
        let rib = exp(-pow((fract(s * 44.0 + 0.10 * lean.x) - 0.5) / 0.055, 2.0)) * smoothstep(0.30, 0.36, s) * smoothstep(0.64, 0.56, s);
        glow += vec3<f32>(0.80, 0.46, 0.16) * rib * 0.16 * select(0.0, 1.0, trunk);
        color = mix(color, color * 0.35, inside * 0.8) + glow * inside * (0.35 + 0.65 * max(dot(facing, view), 0.0));
        color += vec3<f32>(0.42, 0.34, 0.70) * pow(1.0 - max(dot(facing, view), 0.0), 3.0) * inside * 0.42;
    }
    // Far off she is as blue as everything is.
    let haze = mix(scene.fog_color.rgb, vec3<f32>(0.21, 0.12, 0.23), 0.4) * (0.4 + 0.6 * left);
    color = mix(color, haze, clamp(1.0 - exp(-max(far - 14.0, 0.0) / 210.0), 0.0, 0.85) * (1.0 - 0.75 * inside));
    return vec4<f32>(color, 1.0);
}
"#;
