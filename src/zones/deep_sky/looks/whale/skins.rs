//! The shaders of the whale: glass with a galaxy in it by day, and nothing but the galaxy by night.

/// Uniform 0 = (how far her eye has come round, how far her stroke has come, how far the galaxy has
/// run through her, how far her mouth is open).
pub const PLACE_WGSL: &str = r#"
fn seconds() -> f32 { return model.custom[0].y; }
fn placed(q: vec3<f32>) -> vec3<f32> { return (model.world * vec4<f32>(q, 1.0)).xyz; }
fn turned(d: vec3<f32>) -> vec3<f32> { return normalize((model.world * vec4<f32>(d, 0.0)).xyz); }
fn homeward(d: vec3<f32>) -> vec3<f32> { return normalize((transpose(model.world) * vec4<f32>(d, 0.0)).xyz); }
fn looks() -> f32 { return model.custom[0].x; }
"#;

/// What is in her: her body is glass. Uniform 4 = seconds of the room.
pub const WITHIN_WGSL: &str = r#"
fn hash31(p: vec3<f32>) -> f32 {
    var q = fract(p * 0.1031);
    q += dot(q, q.zyx + 31.32);
    return fract((q.x + q.y) * q.z);
}
fn noise3(p: vec3<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(mix(hash31(i), hash31(i + vec3<f32>(1.0, 0.0, 0.0)), u.x), mix(hash31(i + vec3<f32>(0.0, 1.0, 0.0)), hash31(i + vec3<f32>(1.0, 1.0, 0.0)), u.x), u.y);
    let b = mix(mix(hash31(i + vec3<f32>(0.0, 0.0, 1.0)), hash31(i + vec3<f32>(1.0, 0.0, 1.0)), u.x), mix(hash31(i + vec3<f32>(0.0, 1.0, 1.0)), hash31(i + vec3<f32>(1.0, 1.0, 1.0)), u.x), u.y);
    return mix(a, b, u.z);
}
// Clouds of light at three depths in her behind `p`, looking along `v`: blue at her head, violet in
// the middle, gold behind.
fn cosmos(p: vec3<f32>, v: vec3<f32>, t: f32) -> vec3<f32> {
    var c = vec3<f32>(0.0060, 0.0080, 0.0300);
    let drift = vec3<f32>(0.0, 0.0, t * 0.018);
    let k = clamp(p.z / 16.0 + 0.5, 0.0, 1.0);
    for (var layer = 0; layer < 3; layer++) {
        let deep = 0.15 + 0.75 * f32(layer);
        let q = p + v * deep + drift * (1.0 + f32(layer));
        let warp = noise3(q * 0.55 + f32(layer) * 9.0) - 0.5;
        let a = noise3(q * vec3<f32>(0.9, 0.9, 0.55) + warp * 2.6 + f32(layer) * 5.0);
        let b = noise3(q * 2.3 - warp * 2.0 + 11.0);
        let f = noise3(q * 5.6 + warp * 4.0);
        let cloud = smoothstep(0.42, 0.86, a * 0.62 + b * 0.27 + f * 0.13);
        let place = clamp(k + (b - 0.5) * 0.75 + (a - 0.5) * 0.4, 0.0, 1.0);
        var tint = mix(vec3<f32>(0.10, 0.36, 0.95), vec3<f32>(0.62, 0.16, 0.88), smoothstep(0.22, 0.55, place));
        tint = mix(tint, vec3<f32>(1.0, 0.44, 0.14), smoothstep(0.55, 0.92, place));
        let lane = smoothstep(0.50, 0.66, noise3(q * 1.7 + 31.0));
        c += tint * cloud * cloud * (1.0 - 0.7 * lane) * (1.05 - 0.26 * f32(layer));
    }
    return c;
}
"#;

pub const ALIVE_WGSL: &str = r#"
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let hide = hide_of(in, view);
    // Her mouth is shut in the sea, and through her glass the plates in it would hang there as loose wedges.
    if (in.uv.x > 3.5 && in.uv.x < 5.5) { discard; }
    // As large as this, the folds of the lids are too coarse to shade: round the eye the light falls
    // as on the head they lie on.
    let lids = (1.0 - hide.eye) * smoothstep(EYE_WIDE, EYE_WIDE * 0.72, length(in.own - EYE_AT));
    let n = normalize(mix(hide.n, turned(EYE_OUT), lids * 0.75));
    let skin = min(hide.albedo, vec3<f32>(mix(1.0, 0.10, lids)));
    // Her own body keeps the light from above off her belly.
    let hollow = 0.42 + 0.58 * smoothstep(-1.0, 0.25, n.y);
    let r = reflect(-view, n);
    let edge = pow(1.0 - max(dot(n, view), 0.0), 4.0) * (1.0 - lids);
    var color = skin * daylight(in.world_pos, n) * hollow * 1.25;
    // What the water below her throws back shows the pale of her throat.
    color += skin * vec3<f32>(0.045, 0.170, 0.185) * smoothstep(0.35, -0.6, n.y);
    color += skin * vec3<f32>(0.30, 0.62, 0.50) * hide.thin * max(-dot(n, SUN), 0.0) * 0.8;
    color += water_colour(r) * (0.035 + 0.32 * edge) * hide.wet;
    color += vec3<f32>(0.5, 0.85, 0.75) * pow(max(dot(r, SUN), 0.0), 60.0) * hide.wet * 0.8;
    if (hide.eye > 0.5) {
        // A wet ball, with the light from above standing in it.
        let gleam = smoothstep(0.955, 0.985, dot(r, normalize(view * 0.9 + vec3<f32>(0.0, 1.0, 0.0))));
        color = color * 1.7 + vec3<f32>(0.6, 1.0, 0.95) * gleam * (1.0 - hide.lid);
        // The galaxy behind it shines through the amber.
        color += hide.albedo * vec3<f32>(1.0, 0.86, 0.62) * 0.75 * (1.0 - hide.lid);
    }
    // Her body is glass: seen straight on one looks into her, at her outline only at her skin.
    let body = select(0.0, 1.0, in.uv.x < 1.5) * (1.0 - lids);
    let square = max(dot(n, view), 0.0);
    let clear = body * mix(0.10, 0.80, smoothstep(0.10, 0.85, square)) * (1.0 - 0.35 * dot(skin, vec3<f32>(0.33)));
    let v = homeward(-view);
    var inside = cosmos(in.own, v, model.custom[4].x) * 1.9 + water_colour(-view) * 0.12;
    color = mix(color, inside + color * 0.30, clear);
    let cloud = clamp(dot(inside, vec3<f32>(0.7)), 0.0, 1.0);
    let alpha = mix(1.0, 0.42 + 0.40 * cloud, clear);
    // She has a light of her own: the water takes less of her than of what only throws it back.
    let nearer = scene.camera_pos.xyz - to_eye * mix(1.0, 0.40, max(clear, hide.eye));
    return vec4<f32>(drowned(color, nearer), alpha);
}
"#;

/// Her by night. Uniforms 1 to 3 = where a star is missing on her, and how much of its light there is.
pub const GALAXY_WGSL: &str = r#"
// A star in each cell of space that has one, `size` of a cell wide.
fn star3(p: vec3<f32>, size: f32, few: f32) -> f32 {
    let i = floor(p);
    let h = vec3<f32>(hash31(i + 3.1), hash31(i + 17.7), hash31(i + 41.3));
    let r = length(fract(p) - 0.25 - 0.5 * h);
    let b = hash31(i + 71.9);
    return smoothstep(size, 0.0, r) * smoothstep(few, 1.0, b);
}
@fragment
fn fs_main(in: Swum) -> @location(0) vec4<f32> {
    // A drawing has no barnacles, and what hangs in her mouth is not seen while it is shut.
    if (in.uv.x > 3.5 && in.uv.x < 5.5 && model.custom[0].w < 0.02) { discard; }
    if (in.uv.y > 0.885 && in.uv.x > 0.815 && in.uv.x < 1.0) { discard; }
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    var n = normalize(in.world_normal);
    let within = dot(n, view) < 0.0;
    if (within) { n = -n; }
    let t = model.custom[4].x;
    let v = homeward(-view);
    let p = in.own;
    let g = model.custom[0].z;
    // It runs through her from her eye to her flukes.
    let front = mix(-8.6, 11.5, g);
    let rough = (noise3(p * 1.3 + 2.0) - 0.5) * 2.4;
    let fill = smoothstep(front + 1.1, front - 1.1, p.z + rough * step(0.001, g) * step(g, 0.999)) * step(0.001, g);
    let brink = exp(-pow((p.z + rough - front) / 0.55, 2.0)) * step(0.001, g) * step(g, 0.999);

    var c = cosmos(p, v, t);
    let k = clamp(p.z / 16.0 + 0.5, 0.0, 1.0);
    let away = clamp(far / 26.0, 0.35, 3.0);
    let twinkle = 0.75 + 0.25 * sin(t * 1.1 + p.x * 5.0 + p.z * 3.0);
    var glitter = star3((p + v * 0.10) * 7.0, 0.10 * away, 0.74) * 2.6;
    glitter += star3((p + v * 0.55) * 4.3 + 5.0, 0.085 * away, 0.70) * 5.0 * twinkle;
    glitter += star3((p + v * 1.30) * 2.4 + 9.0, 0.070 * away, 0.66) * 9.0;
    // Whoever stands on her or before her sees that she has a skin: indigo, folded and pored, wet, with
    // dust of stars in it as fine as salt.
    let flesh = hide_of(in, view);
    let near = smoothstep(30.0, 8.0, far) * fill * select(0.0, 1.0, in.uv.x < 1.5);
    if (near > 0.0) {
        // The pleats of her throat run along her, from behind her lips to her belly.
        let turn = in.uv.y / 0.75 * 6.2831853;
        let low = min(turn, 6.2831853 - turn);
        let along = p.z / LONG + 0.5;
        let pleated = smoothstep(1.62, 1.95, low) * smoothstep(0.60, 0.44, along) * select(0.0, 1.0, in.uv.y < 0.7505);
        let wave = low * 66.0 + 0.7 * noise2(vec2<f32>(low * 5.0, p.z * 0.9));
        let groove = pow(0.5 + 0.5 * cos(wave), 5.0) * pleated;
        let aside = normalize(cross(in.back, n));
        n = normalize(mix(n, flesh.n, near) + aside * sin(wave) * 0.55 * pleated * near);
        // By night the pale of her throat is hardly paler than the rest.
        let hue = dot(flesh.albedo, vec3<f32>(0.33));
        let grain = (0.06 + 0.34 * smoothstep(0.01, 0.75, hue)) * (1.0 - 0.80 * groove);
        let lit = 0.35 + 0.65 * max(n.y, 0.0) + 0.9 * max(dot(n, MOON), 0.0);
        var skin = vec3<f32>(0.0050, 0.0070, 0.0240) + vec3<f32>(0.085, 0.115, 0.330) * grain * lit;
        let gleam = max(dot(reflect(-view, n), MOON), 0.0);
        skin += vec3<f32>(0.34, 0.42, 0.62) * (pow(gleam, 14.0) * 0.16 + pow(gleam, 90.0) * 0.55) * flesh.wet;
        c = mix(c, skin + c * mix(0.34, 0.16, model.custom[4].y), near * 0.92);
        let salt = star3(p * 13.0 + 7.0, 0.10, 0.62) * 3.2 + star3(p * 23.0, 0.13, 0.70) * 2.2 + star3(p * 51.0 + 3.0, 0.17, 0.80) * 1.1 * smoothstep(12.0, 4.0, far);
        glitter = glitter * mix(1.0, 0.7, near) + salt * near * (0.7 + 0.3 * twinkle);
    }
    c += mix(vec3<f32>(0.75, 0.86, 1.0), vec3<f32>(1.0, 0.84, 0.62), k) * glitter;

    // She keeps her shape: light gathers along her outline, and she is darker below.
    let facing = max(dot(n, view), 0.0);
    let rim = pow(1.0 - facing, mix(2.6, 4.4, near));
    c *= 0.62 + 0.38 * n.y * select(1.0, -0.4, within) + 0.25;
    c += mix(vec3<f32>(0.30, 0.55, 1.25), vec3<f32>(1.10, 0.62, 0.85), k) * rim * (0.95 - 0.78 * near);
    if (in.uv.x > 1.5 && in.uv.x < 3.5) {
        // Her eye is the brightest of them.
        let q = vec2<f32>((in.uv.x - 2.25) * 6.2831853, (in.uv.y - 0.5) * 3.14159265);
        let r = length(q);
        // A dark pupil, broad and low as theirs are, in an iris of amber threads with a black rim.
        let spoke = atan2(q.y, q.x);
        let threads = 0.45 + 0.75 * noise2(vec2<f32>(spoke * 9.0, r * 3.0)) + 0.35 * noise2(vec2<f32>(spoke * 27.0, r * 5.0 + 4.0));
        let pupil = smoothstep(0.20, 0.30, length(q * vec2<f32>(0.62, 1.25)));
        let iris = smoothstep(0.66, 0.54, r);
        c = mix(vec3<f32>(0.010, 0.012, 0.030), mix(vec3<f32>(0.62, 0.34, 0.060), vec3<f32>(0.30, 0.105, 0.012), smoothstep(0.24, 0.62, r)) * threads * 1.10, iris) * (0.02 + 0.98 * pupil);
        let spark = q - vec2<f32>(0.16, 0.20);
        c += vec3<f32>(0.9, 0.95, 1.0) * smoothstep(0.085, 0.045, length(spark)) * 1.6;
        // The moon stands in it as in a wet stone, and the lids are of her skin.
        c += vec3<f32>(0.55, 0.64, 0.85) * pow(max(dot(reflect(-view, n), MOON), 0.0), 60.0) * 1.2;
        c += vec3<f32>(0.25, 0.40, 0.95) * rim * 0.35;
        c = mix(c, vec3<f32>(0.016, 0.021, 0.062) * (0.6 + 0.8 * max(n.y, 0.0)), flesh.lid);
    } else if (in.uv.x > 3.5 && in.uv.x < 5.5) {
        // What hangs in her mouth is spun light.
        let plate = fract(p.z * 23.0);
        c = mix(vec3<f32>(0.30, 0.45, 1.0), vec3<f32>(1.0, 0.75, 0.55), in.uv.y) * (0.10 + 0.75 * smoothstep(0.55, 0.95, plate)) * (0.4 + 0.6 * in.uv.y);
    }
    if (within) {
        // Down her throat it gets lighter; her lips are dark.
        c = c * 0.75 + vec3<f32>(0.55, 0.40, 0.95) * 0.085 * smoothstep(-5.8, -2.6, p.z);
    }

    // As a drawing she is hardly more than an outline of haze.
    let haze = noise3(p * 0.8 + t * 0.03);
    var pale = vec3<f32>(0.20, 0.34, 0.85) * (rim * 0.55 + 0.022 + 0.05 * haze * haze) * select(1.0, 0.5, within);
    pale += vec3<f32>(0.75, 0.86, 1.0) * star3((p + v * 0.4) * 3.6, 0.075 * away, 0.86) * 2.0;
    var ghost = clamp(rim * 0.42 + 0.030 + star3((p + v * 0.4) * 3.6, 0.075 * away, 0.86), 0.0, 1.0);
    for (var h = 1; h < 4; h++) {
        // Where a star is missing there is not even that.
        let hole = model.custom[h];
        let gap = length(p - hole.xyz);
        let empty = smoothstep(0.40, 0.52, gap);
        ghost *= mix(empty, 1.0, min(hole.w, 1.0));
        // Where one is again, all of her round it has its light, seen from whichever side.
        let shines = exp(-gap * 3.4) * 0.70 + exp(-gap * 0.85) * 0.28;
        pale += vec3<f32>(1.0, 0.62, 0.26) * hole.w * shines;
        ghost = min(ghost + hole.w * shines * 0.62, 1.0);
    }
    // With every star there is more light in her.
    let has = min((model.custom[1].w + model.custom[2].w + model.custom[3].w) / 3.0, 1.0);
    pale += vec3<f32>(0.24, 0.26, 0.85) * has * has * (0.10 + 0.30 * haze * haze + 0.55 * rim) * select(1.0, 0.5, within);
    ghost = min(ghost + 0.16 * has * (0.5 + haze), 1.0);
    // Whoever stands under her sees her outline from close by: there it is a breath, and no cut edge.
    let soft = mix(1.0, smoothstep(0.0, 0.34, facing), smoothstep(0.55, 0.85, -view.y));
    pale = pale * soft;
    ghost = ghost * soft;
    pale = pale / max(ghost, 0.08);
    // The brink is sparks, not fog: from close by it would be a wall of white.
    let sparks = 0.16 + 0.84 * smoothstep(0.45, 0.80, noise3(p * 6.0 + t * 0.2)) * smoothstep(0.35, 0.7, noise3(p * 17.0));
    c = mix(pale, c, fill) + vec3<f32>(0.42, 0.58, 1.0) * brink * sparks * 1.2;
    // Uniform 4.y: how solid she is, for whoever stands before her.
    // Where the galaxy fills her only the side that faces one is there: seen through each other the two
    // would lie over one another in no order, like broken glass.
    let there = select(1.0, 1.0 - smoothstep(0.1, 0.7, fill) * (1.0 - model.custom[4].y), within);
    let alpha = there * clamp(mix(ghost, mix(mix(0.72 + 0.16 * near, 1.0, model.custom[4].y), 1.0, rim), fill) + brink * sparks * 0.5, 0.0, 1.0);
    // The moon is far behind her, and would shine through a mere outline as if it hung before her: she veils it, but for
    // a breath of its light.
    let veiled = smoothstep(0.99912, 0.99942, dot(-view, MOON)) * select(0.90, 0.0, in.uv.x > 1.5 && in.uv.x < 3.5);
    let whole = max(alpha, veiled);
    c = mix(vec3<f32>(0.215, 0.232, 0.345), c, alpha / max(whole, 0.001));
    return vec4<f32>(c, whole);
}
"#;

/// Whether `p` would be in her: from outside whatever is seen down through her blowhole, and from in there all that is not
/// seen out through it. There is no cloud in her.
pub const INTO_WGSL: &str = r#"
fn is_within(p: vec3<f32>) -> bool {
    let mine = dot(scene.camera_pos.xyz - BLOWS.xyz, BLOWS_UP.xyz);
    let its = dot(p - BLOWS.xyz, BLOWS_UP.xyz);
    let at = mix(scene.camera_pos.xyz, p, clamp(mine / (mine - its), 0.0, 1.0)) - BLOWS.xyz;
    let by = vec2<f32>(length(at.xy) / BLOWS.w, at.z / BLOWS_UP.w);
    let through = dot(by, by) < 1.15;
    // Whoever is under the level of the hole is in her only close by it: further off they are beside her.
    let inside = distance(scene.camera_pos.xyz, BLOWS.xyz) < 5.0;
    return select(inside && (its < 0.0 || !through), its < 0.0 && through, mine > 0.0);
}
"#;

/// The great cloud on something that is not its top ([`Heavens::lay`](super::super::sky::Heavens::lay)). `uv` = how far from
/// the middle of a hole in it, that is one wide. `BLOWS` = where that is, and half its length; `BLOWS_UP` = the way out of
/// it, and half its width ([`INTO_WGSL`]).
pub const LAID_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut { return shown((model.world * vec4<f32>(v.pos, 1.0)).xyz, unpacked(v.normal_oct), v.uv); }
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    if (dot(in.uv, in.uv) < 1.18 || is_within(in.world_pos)) { discard; return vec4<f32>(0.0); }
    // What it lies on gives it its broad shape; its grain is as fine as somebody sees who is right over it.
    let p = in.world_pos.xz;
    let grain = noise2(slanted(p) * 2.9) * 0.5 + noise2(p * 6.7 + 3.0) * 0.3 + noise2(slanted(p) * 15.0) * 0.2;
    let turns = clamp(dot(normalize(in.world_normal), normalize(model.custom[1].xyz)) * 0.72 + 0.28, 0.0, 1.0);
    return vec4<f32>(cloud_at(in.world_pos) * (0.50 + 0.62 * turns) * (0.80 + 0.40 * grain), 1.0);
}
"#;

/// Before the end of [`GALAXY_WGSL`], for her abroad: whoever has just come out over her brow sees the cloud that lies on it, as
/// much as `custom[4].z` tells, and her skin only once that has sunk. From there it is too smooth and too near to be anybody's. `HOLE_IS` = how far along her the
/// blowhole is, and half its length and width in lengths of her and in turns: as long as
/// that lies there one looks into it, and then it is dark in there.
pub const BREATH_WGSL: &str = r#"var ends = 1.0;
    if (far < 17.0) {
        let deep = 0.6 * noise3(in.world_pos * 0.55 + vec3<f32>(0.0, 0.0, t * 0.05)) + 0.4 * noise3(in.world_pos * 1.7 - vec3<f32>(t * 0.07, 0.0, 0.0));
        let low = smoothstep(0.9, -0.9, in.world_pos.y + 1.6 * (deep - 0.5));
        let lies = smoothstep(17.0, 7.0, far) * low;
        let fine = 0.6 * deep + 0.4 * noise3(in.world_pos * vec3<f32>(3.1, 6.0, 3.1));
        let vapour = mix(vec3<f32>(0.085, 0.080, 0.155), vec3<f32>(0.36, 0.36, 0.45), clamp(0.25 + 0.45 * max(dot(n, MOON), 0.0) + 1.1 * (fine - 0.42), 0.0, 1.0));
        c = mix(c, vapour, lies);
        // And where it ends against the night it has no edge.
        ends = mix(1.0, smoothstep(0.02, 0.34, facing + 0.20 * (deep - 0.5)), smoothstep(12.0, 5.0, far));
    }
    let hole = HOLE_IS;
    let turned = in.uv.y / 0.75;
    let down = length(vec2<f32>((p.z / LONG + 0.5 - hole.x) / hole.y, min(turned, 1.0 - turned) / hole.z));
    let gapes = smoothstep(1.20, 1.05, down) * select(0.0, 1.0, in.uv.y < 0.7505 && in.uv.x < 1.5);
    c = mix(c, vec3<f32>(0.045, 0.015, 0.032), gapes * 0.94);
    let lies_there = model.custom[4].z;
    let torn = 0.6 * noise3(in.world_pos * 0.8) + 0.4 * noise3(in.world_pos * 2.6);
    let clouded = smoothstep(0.0, 0.5, lies_there * 1.5 - torn);
    let brow = smoothstep(0.200, 0.180, p.z / LONG + 0.5 + 0.06 * (torn - 0.5));
    ends *= 1.0 - brow * clouded * (1.0 - gapes);
    ends *= 1.0 - smoothstep(1.25, 1.15, down) * lies_there;
    // Through the hole one sees her throat, and nothing of her skin.
    ends *= 1.0 - smoothstep(0.0, 0.3, lies_there) * select(0.0, 1.0, in.uv.x > 1.5 || is_within(in.world_pos));
"#;

/// The stars that fill her, points in the space within her that swim as she does. `pos` is a place in
/// her, `normal.y` how warm, `uv` the corner times its size. Uniform 5.x = how bright.
pub const STARS_WGSL: &str = r#"
struct Lit {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) tint: vec4<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Lit {
    let phase = seconds() * model.custom[10].x;
    let middle = placed(bowed(vec4<f32>(v.pos, 1.0), v.pos.z, phase));
    let away = middle - scene.camera_pos.xyz;
    let far = length(away);
    let right = normalize(cross(away, vec3<f32>(0.0, 1.0, 0.0)));
    let over = normalize(cross(right, away));
    let own = abs(v.uv.x);
    let size = max(own, far * 0.0030);
    let g = model.custom[0].z;
    let front = mix(-8.6, 11.5, g);
    let there = smoothstep(front + 0.8, front - 0.4, v.pos.z);
    let h = hash22(v.pos.xy * 7.1 + v.pos.z * 3.3);
    let twinkle = 0.78 + 0.22 * sin(model.custom[4].x * (0.5 + 0.9 * h.x) + h.y * 6.28);
    let warm = unpacked(v.normal_oct).y;
    var out: Lit;
    out.clip_pos = scene.view_proj * vec4<f32>(middle + (right * sign(v.uv.x) + over * sign(v.uv.y)) * size, 1.0);
    out.at = sign(v.uv);
    let much = mix(there, 1.0, model.custom[5].y) * model.custom[5].x;
    // They come up out of the brink of the light that runs through her.
    let burst = 1.0 + 1.6 * exp(-pow((v.pos.z - front) / 0.7, 2.0)) * step(0.001, g) * step(g, 0.999);
    out.tint = vec4<f32>(mix(vec3<f32>(0.52, 0.72, 1.0), vec3<f32>(1.0, 0.66, 0.28), warm), much * burst * twinkle * own / size);
    return out;
}
@fragment
fn fs_main(in: Lit) -> @location(0) vec4<f32> {
    let r = length(in.at);
    let heart = exp(-r * r * 90.0) * 5.0;
    let halo = exp(-r * 5.5) * 0.40 * max(1.0 - r, 0.0);
    return vec4<f32>((in.tint.rgb * halo + mix(in.tint.rgb, vec3<f32>(1.0), 0.55) * heart) * in.tint.a, 1.0);
}
"#;

/// Lets the jaw down in her own vertex stage: put before she swims.
pub const JAW_WGSL: &str = r#"var own = p;
    let droop = model.custom[0].w * JAW;
    if (droop > 0.001 && v.uv.x < 1.5) {
        let along = p.z / LONG + 0.5;
        let t = clamp(along / CORNER, 0.0, 1.0);
        let lips = 1.62 - 0.30 * sin(t * 3.14159265 * 0.80) + 0.50 * smoothstep(0.62, 1.0, t);
        let a = v.uv.y / 0.75 * 6.2831853;
        // Behind the corner of her mouth her cheek is drawn out between the two.
        let under = min(a, 6.2831853 - a) - lips;
        let cheek = max(along - CORNER, 0.0) * 9.0;
        let drawn = select(step(0.004, under), smoothstep(0.0, cheek, under), cheek > 0.0);
        let low = select(0.0, drawn, v.uv.y < 0.7505);
        // Her throat gives behind the corner of her mouth.
        let angle = -droop * low * smoothstep(CORNER + 0.115, CORNER - 0.040, along);
        p = HINGE + pitched(p - HINGE, angle);
        n = pitched(n, angle);
    }"#;
