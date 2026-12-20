//! How the whale swims and what her skin looks like, for the shaders of the places she is in.
//!
//! A place puts these together: `crate::sea::MODULE_WGSL` (or the same bindings), its own
//! functions that say where she is, [`stroke`], [`SPINE_WGSL`], [`SWIM_WGSL`], [`SKIN_WGSL`], and
//! its own fragment stage, which asks [`SKIN_WGSL`] for a `Hide` and lights it with its own water.
//! The place has:
//!
//! - `fn seconds() -> f32`: the time her stroke goes by;
//! - `fn placed(q: vec3<f32>) -> vec3<f32>`: where the point `q` of her own space is in the world;
//! - `fn turned(d: vec3<f32>) -> vec3<f32>`, `fn homeward(d: vec3<f32>) -> vec3<f32>`: a direction
//!   of her own space in the world, and the other way round;
//! - `fn looks() -> f32`: how far her eye has come round to the camera.
//!
//! Uniforms 10 to 13 are hers, set by [`dressed`].

use relic::prelude::*;

use crate::zones::whale::body::{self, GROWN, LENGTH, SHOULDER, STUMP};

/// The uniform that holds (radians a second of her stroke, how far it swings, how much she bends
/// to her right, `-1.0` if she is mirrored).
pub(crate) const STROKE: usize = 10;
/// The uniform whose last part is how far her eye is shut; under nought she blinks by herself.
pub(crate) const GAZE: usize = 12;

/// How the wave of her stroke runs: radians of it from jaw to tail, and how much longer she takes
/// over the upstroke than over the downstroke.
const WAVE: f32 = 5.0;
const HEAVY: f32 = 0.26;
/// Where her tail turns, metres behind her middle.
pub(crate) const TAIL: f32 = 6.5;
/// How far the flukes turn, radians, and how far behind the stroke.
const FLIP: (f32, f32) = (0.46, 0.95);
/// How fast, how far and how late after one another her flippers scull.
const SCULL: (f32, f32, f32) = (0.47, 0.13, 1.2);

/// How far her stroke lifts her spine at `s` when it has come to `phase`, as in [`stroke`].
pub(crate) fn lifted(s: f32, phase: f32, size: f32) -> f32 {
    let k = ((s - 0.20) / 0.80).max(0.0);
    let nod = ((0.20 - s) / 0.20).max(0.0);
    let at = phase - WAVE * s;
    size * (0.04 + 1.06 * k * k * (0.30 + 0.70 * k) + 0.09 * nod) * (at + HEAVY * at.sin()).sin()
}

/// How her flukes are turned half way out when her stroke has come to `phase`.
pub(crate) fn flipped(phase: f32, size: f32) -> f32 {
    FLIP.0 * size * (phase - WAVE - FLIP.1 * 0.7).cos()
}

/// How far the flipper on `side` is sculled up two thirds along it, as in [`SPINE_WGSL`].
pub(crate) fn sculled(phase: f32, side: f32) -> f32 {
    0.99 * SCULL.1 * (phase * SCULL.0 + side * 0.7 - 0.84).sin()
}

/// How far it is twisted there.
pub(crate) fn twisted(phase: f32, side: f32) -> f32 {
    0.11 * (phase * SCULL.0 + side * 0.7 - 0.84 + 0.4).cos() - 0.03
}

/// What the vertex stage of [`SWIM_WGSL`] makes of a point of her skin, for the tests: where it is
/// in her own space when her stroke has come to `phase`.
#[cfg(test)]
pub(crate) fn swum(
    v: &relic::core::Vertex,
    phase: f32,
    (size, bend, raised): (f32, f32, f32),
) -> Vec3 {
    use crate::links::meshkit::smooth;

    let mut p = Vec3::from(v.pos);
    let side = p.x.signum();
    if v.uv[0] < 0.505 && v.uv[1] > 0.7505 {
        let span = v.uv[0] * 2.0;
        let free = smooth(0.10, 0.36, span);
        let root = body::skin(SHOULDER.0, SHOULDER.1);
        let root = root.with_x(root.x * side);
        let beat = phase * SCULL.0 + side * 0.7 - SCULL.2 * span;
        let up = side * SCULL.1 * beat.sin() * (0.35 + 1.3 * span * span);
        let up = (up + if side > 0.0 { raised } else { 0.0 }) * free;
        let twist = (0.11 * (beat + 0.4).cos() - 0.03) * free;
        p = root + Quat::from_rotation_z(up) * Quat::from_rotation_x(twist) * (p - root);
    }
    if p.z > TAIL - 1.5 {
        let late = phase - WAVE - FLIP.1 * (0.2 + (p.x.abs() / 2.7).min(1.0));
        let turn = -FLIP.0 * size * smooth(TAIL - 1.5, TAIL + 0.7, p.z) * late.cos();
        let hinge = Vec3::Z * TAIL;
        p = hinge + Quat::from_rotation_x(turn) * (p - hinge);
    }
    let s = p.z / LENGTH + 0.5;
    let slope = (lifted(s + 0.01, phase, size) - lifted(s - 0.01, phase, size)) / (0.02 * LENGTH);
    Vec3::new(bend * p.z * p.z, lifted(s, phase, size), p.z)
        + Vec3::new(1.0, 0.0, -2.0 * bend * p.z).normalize() * p.x
        + Vec3::new(0.0, 1.0, -slope).normalize() * p.y
}

/// The numbers above for the shader.
pub(crate) fn stroke() -> String {
    let shoulder = body::skin(SHOULDER.0, SHOULDER.1);
    format!(
        "const LONG: f32 = {LENGTH:.4};
const STUMP: f32 = {STUMP:.4};
const WAVE: f32 = {WAVE:.4};
const HEAVY: f32 = {HEAVY:.4};
const TAIL: f32 = {TAIL:.4};
const FLIP = vec2<f32>({:.4}, {:.4});
const SCULL = vec3<f32>({:.4}, {:.4}, {:.4});
const SHOULDER = vec3<f32>({:.4}, {:.4}, {:.4});
",
        FLIP.0, FLIP.1, SCULL.0, SCULL.1, SCULL.2, shoulder.x, shoulder.y, shoulder.z,
    )
}

/// The wave of her stroke, for her own vertex stage and that of whatever hangs on her. Needs
/// [`stroke`] and uniforms 10 and 11.
pub(crate) const SPINE_WGSL: &str = r#"
fn lifted(s: f32, phase: f32) -> f32 {
    let k = max((s - 0.20) / 0.80, 0.0);
    let nod = max((0.20 - s) / 0.20, 0.0);
    let at = phase - WAVE * s;
    return model.custom[10].y * (0.04 + 1.06 * k * k * (0.30 + 0.70 * k) + 0.09 * nod) * sin(at + HEAVY * sin(at));
}
fn spun(p: vec3<f32>, angle: f32) -> vec3<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec3<f32>(p.x * c - p.y * s, p.x * s + p.y * c, p.z);
}
fn pitched(p: vec3<f32>, angle: f32) -> vec3<f32> {
    let c = cos(angle);
    let s = sin(angle);
    return vec3<f32>(p.x, p.y * c - p.z * s, p.y * s + p.z * c);
}
// The wave of the stroke runs down the spine, and the body bends to a side: `w` is nought for a
// direction at `z` along her and one for a point there.
fn bowed(p: vec4<f32>, z: f32, phase: f32) -> vec3<f32> {
    let s = z / LONG + 0.5;
    let slope = -(lifted(s + 0.01, phase) - lifted(s - 0.01, phase)) / (0.02 * LONG);
    let high = normalize(vec3<f32>(0.0, 1.0, slope));
    let bend = model.custom[10].z;
    let side = normalize(vec3<f32>(1.0, 0.0, -2.0 * bend * z));
    let back = normalize(vec3<f32>(2.0 * bend * z, -slope, 1.0));
    return vec3<f32>(bend * z * z, lifted(s, phase), z) * p.w + side * p.x + high * p.y + back * (p.z - z * p.w);
}
// How far the flipper on `side` is sculled up `span` along it; its tip comes after its wrist, and
// its root stays in the flank. Her right one can be raised further than it was made.
fn sculled(side: f32, span: f32, phase: f32) -> f32 {
    let beat = phase * SCULL.x + side * 0.7 - SCULL.z * span;
    let up = side * SCULL.y * sin(beat) * (0.35 + 1.3 * span * span);
    return (up + select(0.0, model.custom[11].w, side > 0.0)) * smoothstep(0.10, 0.36, span);
}
"#;

pub(crate) const SWIM_WGSL: &str = r#"
struct Swum {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
    // Where this is on her when she lies still, and the ways back along her and up from her.
    @location(3) own: vec3<f32>,
    @location(4) back: vec3<f32>,
    @location(5) high: vec3<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Swum {
    let phase = seconds() * model.custom[10].x;
    let size = model.custom[10].y;
    var p = v.pos;
    var n = unpacked(v.normal_oct);
    var own = p;
    let side = select(-1.0, 1.0, p.x > 0.0);
    if (v.uv.x > 1.5 && v.uv.x < 3.5) {
        // Her eye goes ahead with her, and comes round to whoever is there to look at.
        let at = model.custom[11].xyz;
        let rest = normalize(model.custom[12].xyz);
        let seen = normalize(homeward(scene.camera_pos.xyz - placed(bowed(vec4<f32>(at, 1.0), at.z, phase))));
        var lean = seen - rest * dot(seen, rest);
        lean *= min(1.0, 0.64 / max(length(lean), 0.01));
        let idle = vec3<f32>(0.0, 0.0, -0.45) + 0.05 * vec3<f32>(0.0, sin(phase * 0.4), cos(phase * 0.3));
        let z = normalize(rest + mix(idle - rest * dot(idle, rest), lean, looks()));
        let level = normalize(vec3<f32>(0.0, 0.0, 1.0) - z * z.z);
        let y = cross(z, level);
        let x = cross(y, z);
        p = at + x * p.x + y * p.y + z * p.z;
        n = x * n.x + y * n.y + z * n.z;
        own = p;
    } else if (v.uv.x < 0.505 && v.uv.y > 0.7505) {
        let span = v.uv.x * 2.0;
        let root = vec3<f32>(SHOULDER.x * side, SHOULDER.yz);
        let up = sculled(side, span, phase);
        let beat = phase * SCULL.x + side * 0.7 - SCULL.z * span;
        let twist = (0.11 * cos(beat + 0.4) - 0.03) * smoothstep(0.10, 0.36, span);
        p = root + spun(pitched(p - root, twist), up);
        n = spun(pitched(n, twist), up);
    }
    if (v.uv.x > 6.95 && v.uv.x < 7.5) {
        // The loose end of a strap snakes in the water that goes by.
        let off = v.uv.y * 4.0;
        p += vec3<f32>(side * 0.10, 0.16, 0.0) * off * sin(phase * 2.3 - off * 4.2 + p.z);
    }
    // The flukes turn against the stroke, their tips last, and take the end of the tail with them.
    let reach = clamp(abs(p.x) / 2.7, 0.0, 1.0);
    let turn = -FLIP.x * size * smoothstep(TAIL - 1.5, TAIL + 0.7, p.z) * cos(phase - WAVE - FLIP.y * (0.2 + reach));
    let hinge = vec3<f32>(0.0, 0.0, TAIL);
    if (p.z > TAIL - 1.5) {
        p = hinge + pitched(p - hinge, turn);
        n = pitched(n, turn);
    }
    var out: Swum;
    out.world_pos = placed(bowed(vec4<f32>(p, 1.0), p.z, phase));
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.world_normal = turned(bowed(vec4<f32>(n, 0.0), p.z, phase));
    out.uv = v.uv;
    out.own = own;
    out.back = turned(bowed(vec4<f32>(0.0, 0.0, 1.0, 0.0), p.z, phase));
    out.high = turned(bowed(vec4<f32>(0.0, 1.0, 0.0, 0.0), p.z, phase));
    return out;
}
"#;

/// Needs `crate::sea::COMMON_WGSL`. Texture 0 is her colours, 1 the three grey pictures (pores,
/// the relief of all of her, flakes), 2 the weave of what she wears.
pub(crate) const SKIN_WGSL: &str = r#"
struct Hide {
    albedo: vec3<f32>,
    n: vec3<f32>,
    // How much of it is a film of water.
    wet: f32,
    // One on the ball of her eye, and how much of that is behind a lid.
    eye: f32,
    lid: f32,
    // How thin she is here: light comes through the edge of a fin.
    thin: f32,
};
// Height, its two slopes and the flakes of the picture that tiles.
fn pores(p: vec2<f32>) -> vec4<f32> {
    let e = 0.0016;
    let a = textureSample(tex1, tex_sampler, p).rgb;
    let x = textureSample(tex1, tex_sampler, p + vec2<f32>(e, 0.0)).r;
    let y = textureSample(tex1, tex_sampler, p + vec2<f32>(0.0, e)).r;
    return vec4<f32>(a.r, x - a.r, y - a.r, a.b);
}
fn hide_of(in: Swum, view: vec3<f32>) -> Hide {
    let look = model.custom[13];
    let uv = in.uv;
    // A normal that leans away from the eye at an outline is brought round to it, not turned.
    var n = normalize(in.world_normal);
    n = normalize(n - view * min(dot(n, view), 0.0));
    let back = normalize(in.back);
    let high = normalize(in.high);
    let mirror = model.custom[10].w;
    let right = cross(high, back) * mirror;

    // Her pores, seen from the side and from above, whichever she faces more, in two sizes.
    let flat = abs(dot(n, right));
    let flank = smoothstep(0.50, 0.80, flat / max(length(vec2<f32>(flat, dot(n, high))), 0.01));
    let a1 = pores(in.own.zy * 0.62);
    let b1 = pores(in.own.zx * 0.62 + 0.37);
    let a2 = pores(in.own.yz * 2.3 + 0.21);
    let b2 = pores(in.own.xz * 2.3 + 0.71);
    let big = mix(b1, a1, flank);
    let small = mix(b2, a2, flank);
    let along = big.y + small.z * 1.2;
    let aside = big.z + small.y * 1.2;
    var slope = back * along + mix(right, high, flank) * aside;
    let skin = select(0.0, 1.0, uv.x < 1.5);
    // Folds, scars and crusts, from the picture of all of her.
    var map = min(uv, vec2<f32>(1.0));
    // On a fin, how far across it is from its leading edge; `rim` is one where its two sheets meet.
    // At an outline a pixel's middle can lie beside the sheet, hence the clamp.
    var across = 0.0;
    var rim = 0.0;
    var under = map;
    if (uv.y > 0.752 && uv.x < 0.81) {
        let sheet = select(0.757, 0.882, uv.y > 0.8755);
        across = clamp((uv.y - sheet) / 0.112, 0.0, 1.0);
        rim = smoothstep(0.13, 0.0, min(across, 1.0 - across));
        // Never so near the end of its part of the picture that what is beside that shows.
        map.y = sheet + 0.112 * clamp(across, 0.035, 0.965);
        under = vec2<f32>(map.x, map.y + select(0.125, -0.125, sheet > 0.8));
    }
    let e = 0.0011;
    let h0 = textureSample(tex1, tex_sampler, map).g;
    let hu = textureSample(tex1, tex_sampler, map + vec2<f32>(e, 0.0)).g;
    let hv = textureSample(tex1, tex_sampler, map + vec2<f32>(0.0, e)).g;
    let body = skin * select(0.0, 1.0, uv.y < 0.748);
    // Its slope along the surface, whichever way the picture lies on it there.
    let px = dpdx(in.world_pos);
    let py = dpdy(in.world_pos);
    let rx = cross(py, n);
    let ry = cross(n, px);
    let area = dot(px, rx);
    let ux = dpdx(in.uv);
    let uy = dpdy(in.uv);
    let rises = vec2<f32>(hu - h0, hv - h0) / e * 0.075 * length(model.world[0].xyz);
    let folds = (rx * dot(rises, ux) + ry * dot(rises, uy)) * sign(area) / max(abs(area), 1e-9);
    slope = (slope * 1.7 + folds) * look.x * skin;
    n = normalize(n - (slope - n * dot(slope, n)));

    let weave = textureSample(tex2, tex_sampler, vec2<f32>(uv.y * 6.0, (uv.x - 6.0) * select(1.111, 2.222, uv.x > 6.95) - select(0.0, 2.222, uv.x > 6.95))).rgb;

    var out: Hide;
    out.eye = 0.0;
    out.lid = 0.0;
    out.thin = 0.0;
    let grain = (big.x - 0.5) * 1.1 + (small.x - 0.5) * 0.9;
    // Both sheets of a fin come to the same colour at its edge.
    var albedo = mix(textureSample(tex0, tex_sampler, map).rgb, textureSample(tex0, tex_sampler, under).rgb, 0.5 * rim);
    albedo *= clamp(1.0 + grain * 1.5 + (h0 - 0.5) * 0.9, 0.35, 1.9);
    // Old skin comes off in flakes, paler where it has.
    albedo = mix(albedo, albedo * 1.25 + 0.012, big.w * 0.45 * smoothstep(0.35, 0.7, noise2(in.own.zy * 0.8 + in.own.x)));
    out.wet = look.y * clamp(1.0 - 1.4 * grain, 0.3, 1.6);
    if (uv.y > 0.752 && uv.x < 0.81) {
        // The trailing edges of flippers and flukes.
        out.thin = smoothstep(0.55, 1.0, across);
    }
    // Where a strap goes round her: dark beside it, and rubbed along its edges.
    let z = in.own.z / LONG + 0.5;
    let off = min(abs(z - look.z), abs(z - look.w)) * LONG;
    if (look.z > 0.0 && body > 0.5) {
        albedo *= 1.0 - 0.72 * exp(-pow(max(off - 0.07, 0.0) / 0.085, 2.0));
        albedo = mix(albedo, vec3<f32>(0.34, 0.30, 0.28), 0.40 * exp(-pow((off - 0.23) / 0.05, 2.0)) * smoothstep(0.3, 0.7, noise2(vec2<f32>(uv.y * 60.0, z * 90.0))));
    }

    if (uv.x > 7.5) {
        // A ratchet, galvanised once.
        let rust = smoothstep(0.35, 0.7, noise2(in.own.zy * 19.0) * 0.6 + noise2(in.own.zy * 53.0) * 0.4);
        albedo = mix(vec3<f32>(0.34, 0.36, 0.36), vec3<f32>(0.20, 0.085, 0.035), rust);
        out.wet = 1.2 - rust;
    } else if (uv.x > 5.5) {
        let across = fract(uv.x) / select(0.9, 0.45, uv.x > 6.95);
        let slime = smoothstep(0.40, 0.75, noise2(in.own.zy * 3.1) * 0.6 + noise2(vec2<f32>(uv.y * 44.0, across * 5.0)) * 0.4);
        albedo = mix(weave, vec3<f32>(0.060, 0.075, 0.035), slime * 0.62);
        albedo *= 0.55 + 0.45 * smoothstep(0.0, 0.14, across) * smoothstep(1.0, 0.86, across);
        out.wet = 0.15;
    } else if (uv.x > 3.5) {
        // The plates hang side by side, dark at the gum and frayed to straw at the fringe.
        let plate = fract(in.own.z * 23.0 + 0.5 * noise2(vec2<f32>(in.own.z * 7.0, uv.y * 4.0)));
        let gap = smoothstep(0.0, 0.16, plate) * smoothstep(1.0, 0.70, plate);
        let hair = noise2(vec2<f32>(in.own.z * 260.0, uv.y * 5.0));
        albedo = mix(vec3<f32>(0.050, 0.050, 0.045), vec3<f32>(0.26, 0.215, 0.13) * (0.55 + 0.7 * hair), smoothstep(0.35, 1.0, uv.y));
        albedo *= 0.25 + 0.75 * gap;
        out.wet = 0.25;
    } else if (uv.x > 1.5) {
        // Painted by how far round the ball from its pole: pupil, iris, the dark ring, the white.
        let q = vec2<f32>((uv.x - 2.25) * 6.2831853, (uv.y - 0.5) * 3.14159265);
        let r = length(q);
        let fibres = noise2(vec2<f32>(atan2(q.y, q.x) * 14.0, r * 5.0));
        albedo = mix(vec3<f32>(0.13, 0.12, 0.105), vec3<f32>(0.66, 0.36, 0.11) * (0.45 + 0.8 * fibres), smoothstep(0.74, 0.66, r));
        albedo *= 1.0 - 0.8 * smoothstep(0.16, 0.03, abs(r - 0.72));
        albedo = mix(albedo, vec3<f32>(0.003), smoothstep(0.33, 0.27, length(q * vec2<f32>(0.74, 1.12))));
        // Heavy lids.
        var shut = model.custom[12].w;
        if (shut < 0.0) { shut = smoothstep(0.984, 1.0, sin(scene.time.x * 0.83 + 1.2)); }
        let upper = mix(-0.46, 0.50, shut) + 0.20 * q.x * q.x;
        let lower = 0.56 - 0.22 * q.x * q.x;
        out.lid = max(smoothstep(upper + 0.03, upper - 0.03, q.y), smoothstep(lower - 0.03, lower + 0.03, q.y));
        albedo = mix(albedo * smoothstep(upper - 0.05, upper + 0.32, q.y), vec3<f32>(0.022, 0.031, 0.034), out.lid);
        out.eye = 1.0;
        out.wet = 0.6;
    } else if (body > 0.5) {
        // The wet rim of her eye and the shadow of the fold it lies in.
        let from_eye = length(vec2<f32>((uv.x * STUMP - 0.213) * LONG, (min(uv.y, 0.75 - uv.y) * 8.3776 - 1.62) * 1.25));
        albedo *= 1.0 - 0.45 * exp(-pow((from_eye - 0.40) / 0.11, 2.0));
        out.wet += 1.3 * exp(-pow((from_eye - 0.255) / 0.05, 2.0));
    }
    out.albedo = albedo;
    out.n = n;
    return out;
}
"#;

/// How her skin looks in one of the places.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Look<'a> {
    /// Radians a second of her stroke, and how far it swings.
    pub stroke: (f32, f32),
    /// How much she bends to her right: metres aside per metre squared along her.
    pub bend: f32,
    /// How deep her pores and scars are, and how wet she shines.
    pub relief: f32,
    pub wet: f32,
    /// The straps of her [`super::Make`].
    pub straps: &'a [f32],
}

/// `shader` with her uniforms and her skin: `hide` is her colours and her relief.
pub(crate) fn dressed(
    shader: ShaderMaterial,
    hide: (TextureId, TextureId),
    look: Look<'_>,
) -> ShaderMaterial {
    let (eye, out) = body::eye(1.0);
    let eye = eye - out * (0.012 * GROWN);
    let strap = |k: usize| look.straps.get(k).copied().unwrap_or(-9.0);
    shader
        .with_uniform(STROKE, [look.stroke.0, look.stroke.1, look.bend, 1.0])
        .with_uniform(11, [eye.x, eye.y, eye.z, 0.0])
        .with_uniform(GAZE, [out.x, out.y, out.z, -1.0])
        .with_uniform(13, [look.relief, look.wet, strap(0), strap(1)])
        .with_texture(0, hide.0)
        .with_texture(1, hide.1)
        .with_double_sided(true)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Her skin and the pieces that throw her shadow swim by the same sum, written twice.
    #[test]
    fn the_shader_swims_as_the_pieces_do() {
        assert!(SPINE_WGSL.contains("(0.04 + 1.06 * k * k * (0.30 + 0.70 * k) + 0.09 * nod)"));
        assert!(stroke().contains(&format!("WAVE: f32 = {WAVE:.4}")));
        // She is heavy: what is before her flippers hardly moves, and her tail goes far.
        let most = |s: f32| {
            (0..100)
                .map(|k| lifted(s, k as f32 * 0.063, 1.0).abs())
                .fold(0.0, f32::max)
        };
        assert!(most(0.25) < 0.08 && most(0.95) > 0.8, "{}", most(0.95));
    }
}
