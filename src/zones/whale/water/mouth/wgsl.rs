//! The shaders of the slide's mouth: the fans, what is coughed up, the sheet in the bore, the pool.

/// How hard the ring is pressed at `a` seconds after the water has come to it. Before that it is
/// air, which comes in three coughs and brings the rust of the pipe along.
pub(in super::super) const PRESS_WGSL: &str = r#"
fn bump(a: f32, from0: f32, long: f32) -> f32 {
    return smoothstep(from0, from0 + 0.04, a) * (1.0 - smoothstep(from0 + long * 0.4, from0 + long, a));
}
fn coughs(a: f32) -> f32 {
    return max(max(0.50 * bump(a, -1.28, 0.26), 0.72 * bump(a, -0.74, 0.34)), 0.46 * bump(a, -0.26, 0.18));
}
fn press(age: f32, id: f32) -> f32 {
    let own = hash11(id * 3.1 + 0.7);
    let a = age - 0.10 * own;
    let cough = coughs(a) * (0.45 + 0.55 * noise1(a * 41.0 + id * 7.0)) * step(0.15, own + 0.3);
    let surge = 1.0 + 0.20 * sin(a * 12.0 + own) * exp(-max(a, 0.0) * 2.0);
    let splutter = mix(smoothstep(0.25, 0.60, noise1(a * 11.0 + id * 3.1)), 1.0, smoothstep(0.1, 0.9, a));
    let run = (0.30 + 0.70 * smoothstep(0.0, 0.75, a)) * smoothstep(0.0, 0.10, a) * surge * splutter;
    return max(cough, run);
}
// How brown what leaves at `a` is.
fn rusty(a: f32) -> f32 {
    return 1.0 - smoothstep(0.05, 1.15, a);
}
"#;

/// Uniforms: 0 = (seconds since the valve); 1 = the lamp and its power; 2 = the light there; 3 =
/// (when the water comes, how fast it is); 4 = the middle of the lip and its radius; 5 = (rays to a
/// fan); 6 and 7 = how far each opens.
pub(in super::super) const FAN_WGSL: &str = r#"
fn noise2(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash11(i.x + i.y * 57.0);
    let b = hash11(i.x + 1.0 + i.y * 57.0);
    let c = hash11(i.x + i.y * 57.0 + 57.0);
    let d = hash11(i.x + i.y * 57.0 + 58.0);
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let rays = model.custom[5].x;
    let id = floor(v.uv.x / 32.0);
    let s = (v.uv.x - id * 32.0) / rays * 2.0 - 1.0;
    let t = v.uv.y;
    let age = model.custom[0].x - model.custom[3].x;
    let pressed = press(age - t, id);
    // The pattern runs on when the clock of the valve has stopped.
    let left = scene.time.x - t;
    let way = unfold(v.normal_oct);
    let sway = vec3<f32>(noise1(left * 2.1 + id) - 0.5, noise1(left * 1.7 + id * 2.0) - 0.5, noise1(left * 1.9 + id * 3.0) - 0.5) * 0.07;
    let fast = normalize(way + sway) * model.custom[3].y * max(pressed, 0.04);
    let p = v.pos + fast * t - vec3<f32>(0.0, 4.9 * t * t, 0.0);
    let goes = fast - vec3<f32>(0.0, 9.8 * t, 0.0);
    var out: VertOut;
    out.world_pos = p;
    out.clip_pos = scene.view_proj * vec4<f32>(p, 1.0);
    // Half as wide as the fan is there, in metres.
    out.at = vec4<f32>(s, t, length(goes), pressed);
    out.who = vec4<f32>(id, left, length(fast) * t * model.custom[6 + i32(id) / 4][i32(id) % 4] + 0.004, age - t);
    out.goes = goes / max(length(goes), 1e-3);
    out.side = normalize(cross(out.goes, cross(vec3<f32>(way.y, -way.x, 0.0), way)) + vec3<f32>(1e-5, 0.0, 0.0));
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let pressed = in.at.w;
    if (pressed < 0.04) { discard; }
    let p = in.world_pos;
    let lip = model.custom[4];
    let off = length(p.xy - lip.xy);
    if (p.z < lip.z + 0.01 && off > lip.w - 0.004) { discard; }
    if (p.y < 0.02) { discard; }
    let px = max(length(fwidth(p)) * 0.72, 1e-5);
    let to = model.custom[1].xyz - p;
    let d2 = dot(to, to);
    let lamp = to / sqrt(d2);
    let on = smoothstep(-0.15, 0.35, model.custom[0].x - model.custom[3].x);
    let power = vec3<f32>(1.0, 0.80, 0.55) * model.custom[1].w * (0.2 + 0.8 * on) / (d2 * 3.14);
    let view = normalize(p - scene.camera_pos.xyz);
    let s = in.at.x;
    let t = in.at.y;
    let speed = in.at.z;
    let id = in.who.x;
    let left = in.who.y;
    let half_wide = in.who.z;
    let goes = normalize(in.goes);
    let side = normalize(in.side);
    let rust = rusty(in.who.w);
    let air = 1.0 - smoothstep(-0.05, 0.25, in.who.w);
    var sum = vec4<f32>(0.0);

    // The sheet, while it is one: waves run out on it, holes open and eat it up from its end.
    let grain = vec2<f32>(s * 8.0 + id * 13.0, left * 29.0);
    let wave = noise2(grain) * 0.6 + noise2(grain * 2.3 + 4.0) * 0.4;
    // Where it tears is never the same: it reaches out in tongues and is eaten back between them.
    let tongue = noise2(vec2<f32>(s * 2.6 + id * 7.0, left * 5.0)) * 0.65 + noise2(vec2<f32>(s * 7.0 + id * 3.0, left * 13.0)) * 0.35;
    let reach = (0.045 + 0.150 * tongue * tongue * 2.0) * (0.6 + 0.4 * pressed);
    let gone = smoothstep(reach * 0.45, reach * 1.25, t) + 0.35 * air;
    let whole = smoothstep(gone - 0.10, gone + 0.10, 0.18 + 0.82 * wave + 0.10 * smoothstep(0.86, 1.0, abs(s)));
    let rim = whole * (1.0 - whole) * 4.0;
    if (whole > 0.02) {
        let e = 0.35;
        let dx = (noise2(grain + vec2<f32>(e, 0.0)) - noise2(grain - vec2<f32>(e, 0.0))) * 0.9;
        let dy = (noise2(grain + vec2<f32>(0.0, e)) - noise2(grain - vec2<f32>(0.0, e))) * 1.3;
        var flat_n = normalize(cross(side, goes));
        flat_n *= select(1.0, -1.0, dot(flat_n, view) > 0.0);
        let n = normalize(flat_n + side * dx + goes * dy + side * s * 0.4);
        let w = water(n, view, 1.0, lamp, power);
        sum = vec4<f32>(w.rgb * (1.0 + 0.35 * rim), whole * clamp(0.08 + 0.42 * w.a + 0.22 * rim, 0.0, 0.80) * (1.0 - 0.45 * smoothstep(0.02, 0.12, t)));
    }
    // Strands, thicker at its edges, and the drops they come apart into: long streaks to the eye, for
    // they are fast.
    SHUTTER = 0.0046;
    LOST = 0.42;
    for (var layer = 0; layer < 2; layer++) {
        let ly = f32(layer);
        let many = 9.0 + 6.0 * ly;
        let q = (s * 0.5 + 0.5) * many;
        for (var j = -1; j <= 1; j++) {
            let rib = floor(q) + f32(j) + 0.5;
            if (rib < 0.0 || rib > many) { continue; }
            let seed = rib * 3.17 + id * 31.0 + ly * 71.0;
            let h = hash11(seed);
            let own = (rib + (hash11(seed * 1.7) - 0.5) * 0.8) / many * 2.0 - 1.0;
            let x = (s - own) * half_wide;
            let edge = smoothstep(0.84, 0.97, abs(own)) * (1.0 - ly);
            let r0 = mix(0.0016, 0.0031, h) * (1.0 + 0.9 * edge) * (0.65 + 0.35 * pressed);
            let rate = mix(66.0, 128.0, hash11(seed * 2.3)) * (1.0 - 0.3 * edge);
            let lasts = mix(0.045, 0.17, h * h) * (1.0 + 0.7 * edge) * (1.0 - 0.75 * air);
            let st = strand(x, left, t, speed, seed, r0, rate, lasts, 0.27, px);
            if (st.x < 0.01) { continue; }
            let skin = side * st.y + goes * st.z * 0.65;
            let n = normalize(skin - view * sqrt(max(1.0 - dot(skin, skin), 0.02)));
            let seen = smoothstep(0.012, 0.05, t + 0.02 * edge);
            let w = water(n, view, st.x * seen, lamp, power);
            // The lamp is over the mouth: every drop has a point of it on its upper side.
            let top = pow(clamp(dot(n, normalize(lamp - view)), 0.0, 1.0), 12.0);
            // Finer and finer, so that far from the nozzle one looks through them.
            let thin = 1.0 - 0.45 * smoothstep(0.10, 0.30, t);
            sum = over(sum, vec4<f32>(w.rgb + power * top * 2.0, w.a * thin));
        }
    }
    // What was standing in the pipe comes out first.
    let brown = vec3<f32>(0.60, 0.27, 0.10);
    sum = vec4<f32>(sum.rgb * mix(vec3<f32>(1.0), brown, rust), min(sum.a * (1.0 + 0.9 * rust), 0.97));
    let alpha = sum.a * smoothstep(0.04, 0.16, pressed) * smoothstep(0.004, 0.014, t);
    if (alpha < 0.01) { discard; }
    return vec4<f32>(sum.rgb, alpha);
}
"#;

/// Uniforms as for the fans, but 5 = (how many cards cough, how many drift).
pub(in super::super) const BREATH_WGSL: &str = r#"
fn hash2(a: f32, b: f32) -> f32 { return hash11(a * 1.37 + b * 7.71 + 0.31); }
fn puffs(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hash2(i.x, i.y), hash2(i.x + 1.0, i.y), u.x), mix(hash2(i.x, i.y + 1.0), hash2(i.x + 1.0, i.y + 1.0), u.x), u.y);
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let card = floor(v.uv.x / 4.0);
    let corner = v.uv.x - card * 4.0;
    let drifts = card > model.custom[5].x - 0.5;
    let size = select(vec2<f32>(0.62, 0.62), vec2<f32>(0.95, 0.52), drifts);
    let to = scene.camera_pos.xyz - v.pos;
    let far = length(to);
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), to));
    let y = normalize(cross(to, x));
    let q = vec2<f32>((corner % 2.0) * 2.0 - 1.0, floor(corner / 2.0) * 2.0 - 1.0) * size;
    var out: VertOut;
    out.world_pos = v.pos + x * q.x + y * q.y;
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.at = vec4<f32>(q, size);
    out.who = vec4<f32>(card, model.custom[0].x - model.custom[3].x, f32(drifts), 0.0);
    out.side = v.pos;
    out.goes = unfold(v.normal_oct);
    return out;
}
// A drop at `at` that goes `goes`, drawn out along its way: how much of the pixel it covers.
fn speck(q: vec2<f32>, at: vec2<f32>, goes: vec2<f32>, r: f32, px: f32) -> vec2<f32> {
    let fast = length(goes);
    let dir = goes / max(fast, 1e-3);
    let d = q - at;
    let along = dot(d, dir) / (r + 0.0022 * fast);
    if (abs(along) >= 1.0) { return vec2<f32>(0.0); }
    let wide = r * sqrt(1.0 - along * along);
    let seen = max(wide, 0.42 * px);
    let across = dot(d, vec2<f32>(-dir.y, dir.x));
    return vec2<f32>(clamp((seen - abs(across)) / px + 0.5, 0.0, 1.0) * sqrt(wide / seen), across / seen);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let px = max(length(fwidth(p)) * 0.72, 1e-5);
    let view = normalize(p - scene.camera_pos.xyz);
    let x = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), -view));
    let y = normalize(cross(-view, x));
    let to = model.custom[1].xyz - p;
    let d2 = dot(to, to);
    let age = in.who.y;
    let on = smoothstep(-0.15, 0.35, age);
    let light = model.custom[2].rgb * 1.5 + vec3<f32>(1.0, 0.80, 0.55) * model.custom[1].w * (0.2 + 0.8 * on) / (d2 * 3.14);
    let q = in.at.xy;
    let card = in.who.x;
    let border = smoothstep(1.0, 0.72, abs(q.x) / in.at.z) * smoothstep(1.0, 0.72, abs(q.y) / in.at.w);
    var alpha = 0.0;
    var colour = vec3<f32>(0.0);
    if (in.who.z < 0.5) {
        // Three coughs: rusty water in lumps and drops, and a breath of damp air with each.
        let way = in.goes;
        var lump = vec2<f32>(0.0);
        for (var i = 0; i < 30; i++) {
            let k = f32(i) + card * 30.0;
            let h = hash2(k, 1.0);
            let which = i % 3;
            let began = select(select(-0.26, -0.74, which == 1), -1.28, which == 0);
            let t = age - began - 0.20 * hash2(k, 2.0) - 0.04 * card * hash2(card, 4.0);
            if (t <= 0.0 || t > 0.75) { continue; }
            let hard = 1.1 + 2.0 * h * h + select(0.0, 0.7, which == 1);
            let aside = vec3<f32>(hash2(k, 5.0) - 0.5, hash2(k, 6.0) - 0.5, hash2(k, 7.0) - 0.25) * 0.75;
            let start = normalize(way + aside) * hard;
            let o = start * t - vec3<f32>(0.0, 4.9 * t * t, 0.0);
            let v = start - vec3<f32>(0.0, 9.8 * t, 0.0);
            let world = in.side + o;
            let out_of = length(world.xy - model.custom[4].xy);
            if (world.z < model.custom[4].z && out_of > model.custom[4].w) { continue; }
            if (world.y < 0.02) { continue; }
            let r = mix(0.0011, 0.0052, hash2(k, 8.0) * h);
            let s = speck(q, vec2<f32>(dot(o, x), dot(o, y)), vec2<f32>(dot(v, x), dot(v, y)), r, px);
            lump = select(lump, s, s.x > lump.x);
        }
        let hot = pow(max(1.0 - abs(lump.y + 0.45) * 2.2, 0.0), 2.0);
        colour = mix(vec3<f32>(0.30, 0.115, 0.035) * light * 1.3, light * 2.6, 0.55 * hot);
        alpha = lump.x * 0.94;
        // The air: it rolls out of the nozzle and is gone at once.
        var damp = 0.0;
        for (var i = 0; i < 3; i++) {
            let began = select(select(-0.26, -0.74, i == 1), -1.28, i == 0);
            let t = age - began - 0.05;
            if (t <= 0.0 || t > 1.1) { continue; }
            let gone = way * (0.46 * (1.0 - exp(-t * 4.5)));
            let c = q - vec2<f32>(dot(gone, x), dot(gone, y)) - vec2<f32>(0.0, 0.05 * t);
            let wide = 0.07 + 0.26 * (1.0 - exp(-t * 3.5));
            let body = smoothstep(wide, wide * 0.15, length(c));
            let roll = puffs(c * 9.0 + card * 3.0 + f32(i) * 11.0 - vec2<f32>(0.0, t * 1.4)) * 0.65 + puffs(c * 23.0 - card) * 0.35;
            damp = max(damp, body * smoothstep(0.25, 0.75, roll + 0.2) * exp(-t * 3.6) * 0.40);
        }
        damp *= border;
        let haze = light * vec3<f32>(0.85, 0.70, 0.52);
        colour = (colour * alpha + haze * damp * (1.0 - alpha)) / max(alpha + damp * (1.0 - alpha), 1e-4);
        alpha = alpha + damp * (1.0 - alpha);
    } else {
        // What the fans throw up hangs before the mouth, drifts out over the floor and sinks: grains
        // of water, and only where they are thick a little paler than the air.
        let risen = smoothstep(0.35, 2.4, age);
        if (risen <= 0.0) { discard; }
        let clock = scene.time.x;
        var s = vec2<f32>(0.0);
        for (var i = 0; i < 22; i++) {
            let k = f32(i) + card * 22.0;
            let every = 1.5 + 1.8 * hash2(k, 1.0);
            let beat = clock / every + hash2(k, 2.0);
            let turn = floor(beat);
            let t = fract(beat) * every;
            let at = vec2<f32>((hash2(k, turn) - 0.5) * 1.7, hash2(k + 3.0, turn) * 0.95 - 0.35);
            let blown = vec2<f32>(0.10 * sin(k * 3.0 + clock * 0.7), -0.11 - 0.22 * hash2(k, 6.0));
            let here = at + blown * t;
            let r = mix(0.0005, 0.0013, hash2(k, 5.0));
            let fades = smoothstep(0.0, 0.3, t) * smoothstep(every, every - 0.5, t);
            let one = speck(q, here, blown, r, px) * vec2<f32>(fades, 1.0);
            s = select(s, one, one.x > s.x);
        }
        let c = q * 3.1 + vec2<f32>(card * 5.0, -clock * 0.22);
        let roll = puffs(c) * 0.6 + puffs(c * 2.7 + 3.0) * 0.4;
        let haze = smoothstep(0.42, 0.95, roll) * 0.085;
        alpha = clamp(s.x * 0.85 + haze, 0.0, 1.0) * border * risen;
        colour = light * mix(vec3<f32>(0.80), vec3<f32>(2.4), clamp(s.x * 1.5, 0.0, 1.0));
    }
    // Nothing of a card goes into the floor with a hard edge.
    alpha *= smoothstep(0.0, 0.16, p.y) * smoothstep(0.0, 0.25, length(scene.camera_pos.xyz - p) - 0.3);
    if (alpha < 0.006) { discard; }
    return vec4<f32>(colour, alpha);
}
"#;

/// In the bore: a stream down its middle in ridges that stand and run, rivulets off its sides, and
/// grains of foam where the fans come down. What shines in it is the light at the far end.
///
/// Uniforms: 0 and 1 as ever; 2 = (when it comes); 3 = the lamp over the slide.
pub(in super::super) const SHEET_WGSL: &str = r#"
// Bubbles of one size that ride on the water at `q`, as much of the floor covered as `share` says.
fn grains(q: vec2<f32>, share: f32, seed: f32) -> vec2<f32> {
    let cell = floor(q);
    let h = hash21(cell + seed);
    if (h > share) { return vec2<f32>(0.0); }
    let at = vec2<f32>(hash21(cell + seed + 7.0), hash21(cell + seed + 19.0)) * 0.4 + 0.3;
    let r = 0.10 + 0.24 * hash21(cell + seed + 31.0);
    let d = length(fract(q) - at) / r;
    return vec2<f32>(smoothstep(1.0, 0.80, d) * (0.35 + 0.65 * smoothstep(0.3, 0.9, d)), smoothstep(0.5, 0.2, length((fract(q) - at) / r + vec2<f32>(0.3, -0.3))));
}
// How high the water stands: long ridges that run with it, and cross waves that hardly move.
fn skin(q: vec2<f32>, t: f32) -> f32 {
    let run = vec2<f32>(q.x * 15.0 + 0.8 * noise2(vec2<f32>(q.x * 3.0, q.y * 2.0 - t * 2.4)), q.y * 2.6 - t * 8.0);
    let ridge = noise2(run) * 0.50 + noise2(run * vec2<f32>(2.3, 2.1) + 5.0) * 0.28 + noise2(run * vec2<f32>(5.1, 4.3) + 11.0) * 0.14;
    let stand = noise2(vec2<f32>(q.x * 5.0 + 3.0, q.y * 13.0 - t * 1.3)) * 0.34;
    return ridge + stand;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let since = model.custom[0].x - model.custom[2].x - 0.25;
    if (since <= 0.0) { discard; }
    let x = in.uv.x;
    let along = in.uv.y;
    // Its front runs away down the bore.
    let front = since * 3.4 - 0.1 + 0.25 * noise2(vec2<f32>(x * 9.0, 2.0));
    if (along > front) { discard; }
    // The stream fills the bottom; up the sides it comes down in fingers of its own.
    let full = smoothstep(0.0, 1.6, since);
    let wide = 0.30 + 0.16 * full + 0.05 * noise2(vec2<f32>(along * 3.0 - t * 2.0, 4.0));
    let stream = smoothstep(wide + 0.035, wide - 0.015, abs(x));
    let lane = along * 10.0 - abs(x) * 6.0;
    let finger = noise2(vec2<f32>(lane + 0.5 * noise2(vec2<f32>(x * 9.0, along * 5.0)), sign(x) * 7.0)) ;
    let hits = smoothstep(0.12, 0.45, along) * smoothstep(2.1, 1.1, along);
    let pulse = noise2(vec2<f32>(lane * 0.7, abs(x) * 9.0 + t * 5.0));
    let side = smoothstep(0.50, 0.62, finger + 0.22 * hits - 0.10) * smoothstep(0.98, 0.74, abs(x)) * (1.0 - stream) * full * (0.55 + 0.45 * pulse) * smoothstep(2.9, 2.0, along);
    let here = max(stream, side);
    if (here < 0.02) { discard; }
    let hit = hits * full * (0.45 + 0.75 * noise2(vec2<f32>(x * 8.0 + floor(t * 9.0) * 3.0, along * 7.0)));
    let q = vec2<f32>(x, along);
    let h = skin(q, t);
    let e = 0.010;
    let steep = 0.55 + 0.75 * hit;
    let tilt = vec2<f32>(skin(q + vec2<f32>(e, 0.0), t) - h, skin(q + vec2<f32>(0.0, e), t) - h) / e * vec2<f32>(0.030, 0.052) * steep;
    let n = normalize(in.world_normal);
    let aside = normalize(cross(n, vec3<f32>(0.0, 0.0, 1.0)));
    let m = normalize(n + aside * tilt.x + vec3<f32>(0.0, 0.0, 1.0) * tilt.y);
    let view = normalize(p - scene.camera_pos.xyz);
    let mirror = reflect(view, m);
    let skim = 0.03 + 0.97 * pow(1.0 - clamp(-dot(view, m), 0.0, 1.0), 4.0);
    // The bore is bright at its far end, and dim and yellow all round.
    let far_end = pow(max(dot(mirror, normalize(vec3<f32>(0.0, 0.30, -1.0))), 0.0), 9.0);
    let glint = pow(max(dot(mirror, normalize(vec3<f32>(0.12 * sin(p.z * 5.0), 0.42, -0.90))), 0.0), 90.0);
    let light = lit(p, n);
    let wall = vec3<f32>(0.86, 0.72, 0.26);
    let seen = wall * light * 0.55 + vec3<f32>(1.0, 0.95, 0.62) * light * far_end * 2.2;
    // Foam gathers in the hollows below where the fans strike.
    let hollow = smoothstep(0.75, 0.42, h);
    let wash = smoothstep(0.25, 0.9, along) * exp(-max(along - 1.2, 0.0) * 1.1);
    let share = clamp(hit * 0.55 + wash * 0.50 * hollow, 0.0, 0.90) * stream;
    let ride = vec2<f32>(x * 1.49, along - t * 2.3);
    var foam = vec2<f32>(0.0);
    for (var i = 0; i < 3; i++) {
        let k = f32(i);
        foam = max(foam, grains(ride * (26.0 + 25.0 * k), share * (0.42 + 0.20 * k), k * 17.0));
    }
    let edge = smoothstep(0.10, 0.55, length(tilt));
    let rim = here * (1.0 - here) * 4.0;
    let clear = seen * (skim + 0.12) + light * vec3<f32>(1.0, 0.95, 0.78) * glint * 7.0 + wall * light * 0.10;
    let thin = clamp(0.16 + 0.42 * edge + skim * 0.55 + glint + 0.35 * rim, 0.0, 0.93);
    let white = foam.x * 0.82;
    let alpha = white + thin * (1.0 - white);
    let rust = mix(vec3<f32>(1.0), vec3<f32>(0.62, 0.33, 0.14), 1.0 - smoothstep(0.5, 2.0, since));
    let pale = light * vec3<f32>(0.84, 0.86, 0.84) * (0.9 + 0.8 * foam.y);
    return vec4<f32>((pale * white + clear * thin * (1.0 - white)) / alpha * rust, here * alpha * smoothstep(0.0, 0.03, along));
}
"#;

/// Before the mouth: single drops first, then they close to a pool that finds its way to the river,
/// in which one sees the mouth, the wall and the lamp.
///
/// Uniforms: 0 = (seconds since the valve, -, -, the wall); 1 = the flood lamp; 2 = (when the water
/// comes); 3 = the lamp over the slide; 4 = the middle of the lip and its radius.
pub(in super::super) const POOL_WGSL: &str = r#"
fn pool(p: vec2<f32>, age: f32) -> f32 {
    let lip = model.custom[4].xyz;
    let d = (p - vec2<f32>(lip.x, lip.z + 0.40)) * vec2<f32>(0.80, 1.0);
    let wide = 0.20 + 1.02 * (1.0 - exp(-max(age - 0.5, 0.0) * 0.16));
    var s = wide - length(d);
    // Three runs off it, each later than the last.
    for (var i = 0; i < 3; i++) {
        let k = f32(i);
        let start = vec2<f32>(lip.x - 0.55 + 0.62 * k, lip.z + 0.8);
        let far = 1.9 * (1.0 - exp(-max(age - 2.0 - 1.7 * k, 0.0) * 0.17));
        let e = p - start;
        let bend = 0.13 * sin(e.y * 2.6 + k * 2.1) + 0.05 * sin(e.y * 6.7 + k);
        let over = max(max(e.y - far, -e.y), 0.0);
        let head = 0.045 * exp(-pow((e.y - far + 0.07) * 8.0, 2.0));
        let run = 0.085 - 0.012 * k + head - length(vec2<f32>(e.x - bend, over)) - step(far, 0.02) * 9.0;
        let h = max(0.12 - abs(s - run), 0.0) / 0.12;
        s = max(s, run) + h * h * 0.030;
    }
    return s;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let p = in.world_pos;
    let age = model.custom[0].x - model.custom[2].x;
    let lip = model.custom[4];
    let board = in.uv.x > 9.0;
    let d = p.xz - vec2<f32>(lip.x, lip.z + 0.35);
    let rough = (noise2(p.xz * 4.3) - 0.5) * 0.22 + (noise2(p.xz * 15.0) - 0.5) * 0.07 + (noise2(p.xz * 59.0) - 0.5) * 0.02;
    let grain = noise2(p.xz * 140.0);
    // Wood drinks it, and dries last.
    let field = select(pool(p.xz, age) - rough, 0.34 * smoothstep(0.2, 2.6, age) - 0.55 * abs(d.x) - 0.10 * length(d) + 0.9 * rough, board);
    let film = smoothstep(0.0, 0.012, field) * smoothstep(0.35, 0.9, age);
    var soaked = smoothstep(-0.055, 0.02, field + (grain - 0.5) * 0.04) * smoothstep(0.2, 0.7, age);
    // Drops all round it: brown ones out of the coughs, then clear.
    let near = exp(-dot(d, d) * 0.75);
    for (var i = 0; i < 4; i++) {
        let cell = p.xz * (9.0 + 11.0 * f32(i));
        let id = floor(cell);
        let h = hash21(id + f32(i) * 9.0);
        let falls = -1.0 + 5.5 * hash21(id + 13.0) * (0.35 + h);
        if (h < near * 0.50 && age > falls) {
            let off = vec2<f32>(hash21(id + 3.0), hash21(id + 8.0)) * 0.4 + 0.3;
            let size = (0.07 + 0.19 * hash21(id + 21.0)) * smoothstep(falls, falls + 0.06, age);
            soaked = max(soaked, smoothstep(size, size * 0.72, length(fract(cell) - off) + (grain - 0.5) * 0.05) * 0.85);
        }
    }
    if (max(film, soaked) < 0.01) { discard; }
    let view = normalize(p - scene.camera_pos.xyz);
    let deep = smoothstep(0.015, 0.14, field);
    var rings = vec2<f32>(0.0);
    for (var i = 0; i < 9; i++) {
        let k = f32(i);
        let beat = t * (1.6 + 0.25 * k) + k * 0.37;
        let turn = floor(beat);
        let at = vec2<f32>(hash21(vec2<f32>(turn, k)) - 0.5, hash21(vec2<f32>(turn, k + 5.0)) - 0.62) * vec2<f32>(1.7, 1.1);
        let e = p.xz - vec2<f32>(lip.x, lip.z + 0.40) - at;
        let r = length(e) + 1e-4;
        let f = fract(beat);
        let out_to = f * 0.30;
        rings += e / r * sin((r - out_to) * 170.0) * exp(-abs(r - out_to) * 52.0) * (1.0 - f) * (1.0 - f);
    }
    let swell = vec2<f32>(noise2(p.xz * 11.0 + t * 1.1), noise2(p.xz * 11.0 - t * 0.9 + 9.0)) - 0.5;
    let thin = vec2<f32>(noise2(p.xz * 85.0), noise2(p.zx * 85.0 + 4.0)) - 0.5;
    let rim = smoothstep(0.0, 0.006, field) * smoothstep(0.024, 0.008, field);
    let tilt = rings * 0.12 * film + swell * 0.030 * deep + thin * 0.13 * (1.0 - deep) + normalize(d + 1e-4) * rim * 0.4;
    let m = normalize(vec3<f32>(tilt.x, 1.0, tilt.y));
    let mirror = reflect(view, m);
    let skim = 0.035 + 0.965 * pow(1.0 - clamp(-dot(view, m), 0.0, 1.0), 4.4);
    // What stands in it: the mouth, its flange, the wall with the lamp on it.
    var seen = relic_probe_light(p + vec3<f32>(0.0, 1.5, 1.0), mirror) * 1.4;
    var burns = 0.0;
    if (mirror.z < -0.02) {
        let hit = p + mirror * ((model.custom[0].w - p.z) / mirror.z);
        let course = abs(fract(hit.y / 0.2) - 0.5);
        seen = mix(seen, lit(hit, vec3<f32>(0.0, 0.0, 1.0)) * (0.24 - 0.06 * smoothstep(0.46, 0.48, course)), smoothstep(8.6, 7.2, hit.y));
        let lamp = length((hit - model.custom[3].xyz).xy * vec2<f32>(1.0, 1.1));
        burns = smoothstep(0.17, 0.08, lamp) + 0.30 * exp(-lamp * 2.2);
        let mouth = p + mirror * ((lip.z - p.z) / mirror.z);
        let r = length(mouth.xy - lip.xy) / lip.w;
        if (mouth.z < p.z && r < 1.12) {
            let gold = lit(vec3<f32>(lip.xy, lip.z - 0.6), vec3<f32>(0.0, 1.0, 0.0));
            let inside = gold * vec3<f32>(0.95, 0.80, 0.26) * (0.75 + 0.9 * exp(-r * r * 4.0));
            seen = mix(gold * vec3<f32>(0.50, 0.38, 0.10) * 0.6, inside, smoothstep(1.0, 0.97, r));
            burns = 0.0;
        }
    }
    let on = smoothstep(-0.15, 0.35, age);
    let light = lit(p, vec3<f32>(0.0, 1.0, 0.0));
    let gleam = film * (seen * skim * mix(0.5, 1.0, deep) + vec3<f32>(1.0, 0.83, 0.58) * burns * on * (0.12 + skim) * 3.2 + light * rim * 0.06);
    let dark = max(soaked * select(0.46, 0.58, board), film * mix(0.54, 0.68, deep));
    let rust = vec3<f32>(0.10, 0.045, 0.018) * light * (1.0 - smoothstep(1.0, 5.0, age)) * 0.6;
    let alpha = clamp(dark + film * skim * 0.35, 0.0, 0.94);
    return vec4<f32>(light * 0.030 + rust + gleam / max(alpha, 0.2), alpha);
}
"#;
