//! How the running water looks: inside the pipe, on the wall and on the floor. What it does over the
//! slide is in [`super::mouth`].

pub(super) const COMMON_WGSL: &str = r#"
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
// The light that falls on water at p: what the room gives back and the flood lamp by the run.
fn lit(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let flood = model.custom[1];
    let to = flood.xyz - p;
    let d2 = dot(to, to);
    let facing = 0.4 + 0.6 * max(dot(n, to) / sqrt(d2), 0.0);
    return relic_probe_light(p, n) + vec3<f32>(1.0, 0.445, 0.138) * flood.w * facing / (d2 * 3.14);
}
"#;

/// Inside a length, traced through the round of it: where a look goes in above the water it may
/// come down on the surface, where it goes in below, the water has depth. Behind the front it is
/// white; then the air gathers into bubbles, and pockets of it slide along the top.
///
/// Uniforms: 0 = (seconds since the valve, where the front is, when the length was reached, the
/// wall); 2 = (the upstream end, seconds to fill it, the radius, the axis' height); 3 = its depth.
pub(super) const INSIDE_WGSL: &str = r#"
// Seconds the water has been at `x`.
fn been(x: f32) -> f32 {
    return model.custom[0].x - model.custom[0].z - model.custom[2].y * (model.custom[2].x - x) / 1.2;
}
// The height of the surface over the axis, as a share of the radius.
fn level(x: f32, age: f32) -> f32 {
    let t = scene.time.x;
    let roll = smoothstep(0.0, 0.16, age);
    let full = -0.95 + 1.30 * roll + 0.52 * smoothstep(0.15, 1.5, age);
    // Long pockets of air on their way along the top, steep in front and drawn out behind.
    let s = x * 0.95 + t * 0.62;
    let cell = floor(s);
    let f = fract(s);
    let size = 0.25 + 0.75 * hash21(vec2<f32>(cell, 4.0));
    let pocket = smoothstep(0.05, 0.11, f) * smoothstep(0.18 + 0.55 * size, 0.10, f) * smoothstep(0.5, 1.4, age);
    let chop = 0.16 * exp(-age * 1.6) + 0.018;
    let waves = sin(x * 47.0 + t * 25.0) + 0.7 * sin(x * 83.0 + t * 41.0 + 1.0) + 1.4 * (noise2(vec2<f32>(x * 19.0 + t * 12.0, t * 2.0)) - 0.5);
    return full - pocket * (0.22 + 0.30 * size) + waves * chop * 0.5;
}
// Bubbles round `q` (along, up): how much of a bright rim is there, at one size.
fn bubbles(q: vec2<f32>, grid: f32, share: f32, seed: f32) -> f32 {
    let c = q * grid;
    let cell = floor(c);
    var sum = 0.0;
    let h = hash21(cell + seed);
    if (h < share) {
        let at = vec2<f32>(hash21(cell + seed + 7.0), hash21(cell + seed + 19.0)) * 0.5 + 0.25;
        let r = 0.08 + 0.16 * hash21(cell + seed + 31.0);
        let d = length((fract(c) - at) * vec2<f32>(0.75, 1.0)) / r;
        sum = smoothstep(1.0, 0.82, d) * (0.25 + 0.75 * smoothstep(0.35, 0.85, d));
        sum += 1.6 * smoothstep(0.35, 0.10, length((fract(c) - at) / r - vec2<f32>(-0.3, 0.4)));
    }
    return sum;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let radius = model.custom[2].z;
    let axis = vec2<f32>(model.custom[2].w, model.custom[3].x);
    let n = normalize(in.world_normal);
    let view = normalize(p - scene.camera_pos.xyz);
    if (dot(view, n) > 0.0) { discard; }
    let age = been(p.x);
    // The front is ragged: its foot runs ahead.
    let foot = p.y - axis.x;
    let ragged = 0.05 * (noise2(vec2<f32>(foot * 60.0, t * 9.0)) - 0.2) + 0.05 * foot / radius;
    if (age < ragged) { discard; }
    let top = level(p.x, age) * radius;
    var q = p;
    var alpha = 0.0;
    var colour = vec3<f32>(0.0);
    let room = lit(p, n);
    let young = exp(-age * 2.1);
    if (foot > top) {
        // In above the water: on to its surface, or out on the other side.
        if (view.y > -0.02) { discard; }
        let s = (top - foot) / view.y;
        q = p + view * s;
        let across = length(q.yz - axis);
        if (across > radius) { discard; }
        let e = 0.004;
        let older = been(q.x);
        let slope = (level(q.x + e, older) - level(q.x - e, older)) * radius / (2.0 * e);
        let side = (noise2(vec2<f32>(q.x * 60.0 + t * 30.0, q.z * 90.0)) - 0.5) * (0.25 + 0.9 * young);
        let m = normalize(vec3<f32>(-slope, 1.0, side));
        let skim = pow(1.0 - clamp(-dot(view, m), 0.0, 1.0), 4.0);
        let foam = smoothstep(0.52, 0.80, noise2(vec2<f32>(q.x * 42.0 + t * 26.0, q.z * 120.0)) + 0.75 * young);
        let mirror = reflect(view, m);
        let glint = smoothstep(0.86, 0.985, dot(mirror, normalize(model.custom[1].xyz - q)));
        colour = mix(vec3<f32>(0.10, 0.27, 0.29), vec3<f32>(0.95, 0.99, 1.0), foam) * lit(q, vec3<f32>(0.0, 1.0, 0.0))
            + room * (0.55 * skim + 1.6 * glint);
        alpha = clamp(0.50 + 0.5 * foam + skim, 0.0, 1.0);
    } else {
        // In below it: how far the look goes through the water, bent as by glass and water.
        let d = refract(view, n, 0.75);
        let across = d.yz;
        let off = p.yz - axis;
        var way = max(-2.0 * dot(off, across) / max(dot(across, across), 1e-4), 0.0);
        if (d.y > 0.001) { way = min(way, (top - foot) / d.y); }
        var air = 0.0;
        for (var i = 0; i < 3; i++) {
            let at = p + d * way * (0.12 + 0.36 * f32(i));
            let run = vec2<f32>(at.x + t * (0.72 + 0.10 * f32(i)), at.y - t * 0.018);
            let k = f32(i) * 13.0;
            // Thick where the water is young and under the surface later on.
            let near_top = smoothstep(0.05, 0.0, top - (at.y - axis.x));
            let share = clamp(0.16 + 0.75 * young + 0.30 * near_top, 0.0, 0.92);
            air += bubbles(run, 34.0, share * 0.55, k) * 0.8 + bubbles(run + 3.0, 78.0, share * 0.8, k + 5.0) * 0.7;
        }
        let mid = p + d * way * 0.35;
        let cloud = noise2(vec2<f32>(mid.x * 13.0 + t * 12.0, mid.y * 34.0)) * 0.6
            + noise2(vec2<f32>(mid.x * 37.0 + t * 33.0, mid.y * 75.0)) * 0.4;
        let white = clamp(young * 1.5 * (0.35 + 0.95 * cloud) + exp(-age * 9.0), 0.0, 1.0);
        let tint = exp(-way * vec3<f32>(6.5, 1.9, 1.6));
        let edge = pow(1.0 - clamp(-dot(view, n), 0.0, 1.0), 3.0);
        // The line where the surface meets the glass.
        let line = smoothstep(0.0055, 0.0015, top - foot);
        colour = vec3<f32>(0.16, 0.40, 0.42) * tint * room * 1.1;
        colour = mix(colour, vec3<f32>(0.95, 0.99, 1.0) * room * 1.35, white);
        colour += room * (clamp(air, 0.0, 1.6) * 0.75 * (1.0 - 0.6 * white) + edge * 0.30 + line * 0.9);
        alpha = clamp(0.34 + 0.22 * edge + white + 0.5 * air + 0.6 * line, 0.0, 1.0);
    }
    return vec4<f32>(colour, alpha);
}
"#;

/// Under the joints: the wall gets wet where it is spattered, the floor where the cords come down
/// and where it drips. It stands there in a pool, runs off into the room, where the floor falls,
/// and when nothing more comes it dries from the edge and leaves the concrete dark for a while.
///
/// Uniforms: 0 = (seconds since the valve, -, -, the wall); 1 = the flood lamp; 2 = (the height of
/// the pipe, how far out it is, how thick, -); 4.. = (when the water gets to the joint, where that
/// is, where most of it comes down).
pub(super) const WET_WGSL: &str = r#"
// Two pools that meet become one.
fn meet(a: f32, b: f32) -> f32 {
    let h = max(0.09 - abs(a - b), 0.0) / 0.09;
    return max(a, b) + h * h * 0.0225;
}
// A run of water from `start` down the floor, `far` along by now: how deep in it `p` is.
fn run_off(p: vec2<f32>, start: vec2<f32>, far: f32, wide: f32, seed: f32) -> f32 {
    let d = p - start;
    let bend = 0.13 * (sin(d.y * 2.3 + seed) - sin(seed)) + 0.05 * (sin(d.y * 6.1 + seed * 1.7) - sin(seed * 1.7)) + d.y * 0.16 * sin(seed * 2.3);
    let over = max(max(d.y - far, -d.y), 0.0);
    // It narrows as it goes and carries a fat head.
    let head = exp(-pow((d.y - far + 0.05) * 9.0, 2.0));
    return wide * (1.0 - 0.35 * d.y / max(far, 0.4)) + 0.030 * head - length(vec2<f32>(d.x - bend, over));
}
fn on_the_wall(in: VertOut) -> vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let joint = i32(floor(in.uv.x));
    let slot = model.custom[4 + joint];
    let age = model.custom[0].x - slot.x;
    if (age <= 0.05) { return vec4<f32>(0.0); }
    let seed = f32(joint) * 3.7;
    // Runs down the blocks, finger by finger, from where the spray has hit them.
    let dx = p.x - slot.y + 0.10 * sin(seed * 2.0);
    let finger = noise2(vec2<f32>(p.x * 13.0, 3.0 + seed)) * 0.55 + noise2(vec2<f32>(p.x * 41.0, p.y * 1.3)) * 0.25;
    let low = 1.10 - (age - 0.05) * (0.12 + 0.75 * finger * finger);
    let width = 0.16 + 0.26 * noise2(vec2<f32>(seed, p.y * 3.0)) - 0.16 * smoothstep(20.0, 80.0, age);
    var wet = smoothstep(width, width - 0.20, abs(dx) + (finger - 0.4) * 0.5) * smoothstep(low - 0.02, low + 0.10, p.y) * smoothstep(1.16, 0.95, p.y);
    let speck = p.xy * 46.0;
    let dot_here = step(hash21(floor(speck) + seed), 0.20 * smoothstep(0.55, 0.0, length(vec2<f32>(dx, p.y - 1.05)))) * smoothstep(0.5, 0.2, length(fract(speck) - 0.5));
    wet = max(wet, dot_here * smoothstep(0.1, 0.4, age) * (1.0 - smoothstep(12.0, 40.0, age)));
    if (wet < 0.01) { return vec4<f32>(0.0); }
    let view = normalize(p - scene.camera_pos.xyz);
    let m = normalize(n + vec3<f32>(noise2(vec2<f32>(p.x * 90.0, p.y * 7.0 + t * 1.5)) - 0.5, 0.0, 0.0) * 0.5);
    let mirror = reflect(view, m);
    let skim = 0.04 + 0.96 * pow(1.0 - clamp(-dot(view, m), 0.0, 1.0), 5.0);
    let lamp = pow(max(dot(mirror, normalize(model.custom[1].xyz - p)), 0.0), 70.0) * 5.0;
    let seen = vec3<f32>(1.0, 0.62, 0.34) * lamp * (0.06 + skim) + relic_probe_light(p, mirror) * skim;
    return vec4<f32>(lit(p, n) * 0.035 + seen, wet * clamp(0.58 + skim * 0.5 + lamp * 0.2, 0.0, 0.95));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    if (in.uv.x >= 0.0) {
        let wall = on_the_wall(in);
        if (wall.a < 0.01) { discard; }
        return wall;
    }
    let t = scene.time.x;
    let now = model.custom[0].x;
    let p = in.world_pos;
    let wall = model.custom[0].w;
    // How far inside the water this is: as it spread, and as it has dried since.
    var most = -9.0;
    var left = -9.0;
    var age = 0.0;
    var spots = 0.0;
    var rings = vec2<f32>(0.0);
    var out_way = vec2<f32>(0.0);
    for (var j = 0; j < 10; j++) {
        let slot = model.custom[4 + j];
        let a = now - slot.x;
        let d = p.xz - slot.zw;
        if (a <= 0.3 || abs(p.x - slot.y) > 1.75 || d.y > 3.4) { continue; }
        let seed = f32(j) * 3.7 + 0.6;
        let dries = smoothstep(9.0, 80.0, a);
        let under = vec2<f32>(slot.y, wall + 0.52);
        let pool = 0.46 * (1.0 - exp(-max(a - 0.55, 0.0) * 0.55));
        let drip = 0.25 * (1.0 - exp(-max(a - 0.7, 0.0) * 0.14));
        let far = (1.3 + 1.5 * hash21(vec2<f32>(seed, 2.0))) * (1.0 - exp(-max(a - 1.8, 0.0) * 0.13));
        var s = meet(pool - length(d * vec2<f32>(1.0, 0.82)), drip - length((p.xz - under) * vec2<f32>(1.0, 1.2)));
        // From under the pipe it finds its way to the pool.
        if (a > 2.4) { s = meet(s, run_off(p.xz, under, min((a - 2.4) * 0.25, max(slot.w - under.y, 0.1)), 0.060, seed * 2.9)); }
        if (far > 0.02) {
            let start = slot.zw + vec2<f32>(0.12 * sin(seed), 0.1);
            s = meet(s, run_off(p.xz, start, pool * 0.8 + far, 0.085, seed));
            s = meet(s, run_off(p.xz, start + vec2<f32>(0.2 * cos(seed * 3.0), 0.0), pool * 0.8 + far * 0.45, 0.055, seed + 4.0));
        }
        if (s > most) {
            age = a;
            out_way = d / max(length(d), 0.05);
        }
        most = max(most, s);
        left = max(left, s - 0.30 * dries * smoothstep(0.1, 0.6, length(p.xz - under)));
        // Single drops all round it, more the nearer, that are dry again first.
        let near = exp(-dot(d, d) * 3.2) * smoothstep(0.35, 1.8, a) * (1.0 - smoothstep(8.0, 34.0, a));
        spots = max(spots, near);
        // Rings run out from where cords and drops go on falling into it.
        for (var i = 0; i < 4; i++) {
            let k = f32(i) + seed;
            let dripping = i == 3;
            let beat = t * select(2.3, 0.8, dripping) + k * 0.37;
            let turn = floor(beat);
            let jump = (vec2<f32>(hash21(vec2<f32>(turn, k)), hash21(vec2<f32>(turn, k + 5.0))) - 0.5) * select(0.34, 0.04, dripping);
            let e = p.xz - select(slot.zw, under, dripping) - jump;
            let r = length(e) + 1e-4;
            let f = fract(beat);
            let at = f * select(0.34, 0.42, dripping);
            let strong = select(1.0 - smoothstep(4.5, 7.0, a), 0.8, dripping);
            rings += e / r * sin((r - at) * 150.0) * exp(-abs(r - at) * 46.0) * (1.0 - f) * (1.0 - f) * strong;
        }
    }
    if (age <= 0.0) { discard; }
    let rough = (noise2(p.xz * 5.0) - 0.5) * 0.17 + (noise2(p.xz * 17.0) - 0.5) * 0.06 + (noise2(p.xz * 61.0) - 0.5) * 0.018;
    let grain = noise2(p.xz * 140.0);
    let ever = most - rough;
    let field = left - rough;
    let film = smoothstep(0.0, 0.012, field);
    var soaked = smoothstep(-0.030, 0.022, ever + (grain - 0.5) * 0.03) * (1.0 - 0.75 * smoothstep(25.0, 88.0, age));
    for (var i = 0; i < 3; i++) {
        let cell = p.xz * (17.0 + 15.0 * f32(i));
        let id = floor(cell);
        let h = hash21(id + f32(i) * 9.0);
        if (h < spots * 0.42) {
            let off = vec2<f32>(hash21(id + 3.0), hash21(id + 8.0)) * 0.4 + 0.3;
            let size = 0.07 + 0.17 * hash21(id + 21.0);
            soaked = max(soaked, smoothstep(size, size * 0.72, length(fract(cell) - off) + (grain - 0.5) * 0.05) * 0.85);
        }
    }
    if (max(film, soaked) < 0.01) { discard; }
    let view = normalize(p - scene.camera_pos.xyz);
    let deep = smoothstep(0.02, 0.16, field);
    // The skin of it: rings, a little swell, the grain of the floor where it is thin, and round at
    // the rim.
    let swell = vec2<f32>(noise2(p.xz * 14.0 + t * 0.9), noise2(p.xz * 14.0 - t * 0.8 + 9.0)) - 0.5;
    let thin = vec2<f32>(noise2(p.xz * 85.0), noise2(p.zx * 85.0 + 4.0)) - 0.5;
    let rim = smoothstep(0.0, 0.006, field) * smoothstep(0.024, 0.008, field);
    let tilt = rings * 0.17 * film + swell * 0.035 * deep + thin * 0.15 * (1.0 - deep) + out_way * rim * 0.45;
    let m = normalize(vec3<f32>(tilt.x, 1.0, tilt.y));
    let mirror = reflect(view, m);
    let skim = 0.03 + 0.97 * pow(1.0 - clamp(-dot(view, m), 0.0, 1.0), 4.6);
    // What stands in it: the wall behind, the pipe over it, or the roof.
    var seen = relic_probe_light(p + vec3<f32>(0.0, 1.5, 1.0), mirror) * 1.5;
    if (mirror.z < -0.02) {
        let hit = p + mirror * ((wall - p.z) / mirror.z);
        let course = abs(fract(hit.y / 0.2) - 0.5);
        seen = mix(seen, lit(hit, vec3<f32>(0.0, 0.0, 1.0)) * (0.21 - 0.05 * smoothstep(0.46, 0.48, course)), smoothstep(8.6, 7.2, hit.y));
    }
    let pipe = model.custom[2].xyz;
    let o = p.yz - pipe.xy;
    let w = mirror.yz / max(length(mirror.yz), 1e-3);
    let off = o.x * w.y - o.y * w.x;
    if (dot(o, w) < 0.0) {
        let c = clamp(off / pipe.z, -1.0, 1.0);
        let round = vec3<f32>(0.0, w.y * c, -w.x * c) - vec3<f32>(0.0, w.x, w.y) * sqrt(1.0 - c * c);
        let paint = lit(vec3<f32>(p.x, pipe.x, pipe.y) + round * pipe.z, round) * 0.20;
        seen = mix(seen, paint, smoothstep(1.04, 0.97, abs(off / pipe.z)));
    }
    let lamp = pow(max(dot(mirror, normalize(model.custom[1].xyz - p)), 0.0), 260.0);
    let light = lit(p, vec3<f32>(0.0, 1.0, 0.0));
    // Damp concrete is only dark; water on it is a mirror as well.
    let gleam = film * (seen * skim * mix(0.45, 1.0, deep) + vec3<f32>(1.0, 0.62, 0.34) * lamp * 1.6 * (0.25 + skim) + light * rim * 0.05);
    let dark = max(soaked * 0.46, film * mix(0.56, 0.70, deep));
    let alpha = clamp(dark + film * skim * 0.35, 0.0, 0.94);
    return vec4<f32>(light * 0.030 + gleam / max(alpha, 0.2), alpha);
}
"#;
