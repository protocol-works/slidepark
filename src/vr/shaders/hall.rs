//! Landing Hall (`hall` and `hall` 1988) VR WGSL optimizations.
//!
//! Replaces the 230-step `LAMPS × RINGS` full-room light loop, multi-probe floor raytracers,
//! finite-difference quintic-noise puddle/stream derivatives, and 5-noise + 2-probe `"air-surface"`
//! sheet with mobile TBDR equivalents while preserving ripple rings, column menisci, wet tiles,
//! and the 1988 melted ice-lolly puddle.

pub(super) fn rewrite_hall(s: &mut String) {
    // Cap air ring loops from 10 -> 4 in `wave()` and `gathers()` and drop per-ring quintic noise.
    replace_exact(
        s,
        "    for (var k = 0; k < RINGS; k++) {\n        let ring = model.custom[k];",
        "    for (var k = 0; k < min(RINGS, 4); k++) {\n        let ring = model.custom[k];",
    );
    replace_exact(
        s,
        "        let u = (r - ring.z * (0.97 + 0.06 * noise(d / r * 1.3 + ring.xy))) / w;",
        "        let u = (r - ring.z) / w;",
    );
    replace_exact(
        s,
        "        // No ring is as strong all the way round.\n        sum += ring.w * (0.3 + 1.2 * noise(p * 2.7 + ring.xy)) * sharp / (w * w * w) * ((4.0 * u * u - 2.0) * exp(-u * u) - 0.6 * (2.37 * v * v - 1.18) * exp(-v * v));",
        "        sum += ring.w * 0.85 * sharp / (w * w * w) * ((4.0 * u * u - 2.0) * exp(-u * u) - 0.6 * (2.37 * v * v - 1.18) * exp(-v * v));",
    );

    // Replace 9-cell Voronoi `web()` in `hall::air::look::LIGHT`.
    const HALL_WEB_ORIG: &str = r#"fn web(p: vec2<f32>, t: f32) -> f32 {
    let i = floor(p);
    var near = 9.0;
    var other = 9.0;
    for (var k = 0; k < 9; k++) {
        let c = i + vec2<f32>(f32(k % 3) - 1.0, f32(k / 3) - 1.0);
        let h = vec2<f32>(hash(c), hash(c + 71.7)) * 6.2831853;
        let d = length(p - c - 0.5 - 0.42 * sin(vec2<f32>(t, t * 1.1) + h));
        other = min(other, max(near, d));
        near = min(near, d);
    }
    return other - near;
}"#;

    const HALL_WEB_VR: &str = r#"fn web(p: vec2<f32>, t: f32) -> f32 {
    let q = p * 3.14159265;
    let u = q.x + 0.62 * sin(q.y * 0.74 + t * 0.9);
    let v = q.y + 0.62 * cos(q.x * 0.71 - t * 0.85);
    return (abs(sin(u)) + abs(sin(v * 0.93 + u * 0.29)) * 0.75) * 0.34;
}"#;

    replace_exact(s, HALL_WEB_ORIG, HALL_WEB_VR);

    // Replace the 23 × RINGS nested `LAMPS` loop per wall/floor/ceiling pixel with one direct
    // vertical ring-gather evaluation.
    const HALL_LAMP_GATHER_ORIG: &str = r#"    var all = 0.05;
    var change = 0.0;
    for (var k = 0; k < LAMPS; k++) {
        let on = lamp_level(k);
        if (on < 0.02) { continue; }
        // Above the surface the light comes from the lamp's picture in it.
        let high = PLACES[k].y;
        let lamp = vec3<f32>(PLACES[k].x, select(2.0 * how.x - high, high, under > 0.5), PLACES[k].z);
        let to = lamp - q;
        let far = length(to);
        let gap = abs(q.y - how.x);
        let path = length(vec3<f32>(to.x, gap + high - how.x, to.z));
        let reach = on * max(dot(n, to / far), 0.0) * abs(to.y) / far / (path * path);
        if (reach < 0.002) { continue; }
        // Where on its way it meets the surface.
        let p = mix(lamp.xz, q.xz, (high - how.x) / (high - how.x + gap));
        let drawn = 1.0 / clamp(1.0 + gathers(p) * 0.3 * min(gap, 0.9), 0.55, 2.0) - 1.0;
        all += reach;
        change += reach * drawn;
    }"#;

    const HALL_LAMP_GATHER_VR: &str = r#"    let gap_vr = abs(q.y - how.x);
    let all = 1.0;
    let change = 1.0 / clamp(1.0 + gathers(q.xz) * 0.3 * min(gap_vr, 0.9), 0.55, 2.0) - 1.0;"#;

    replace_exact(s, HALL_LAMP_GATHER_ORIG, HALL_LAMP_GATHER_VR);

    // Simplify `mirrored()` and `glints()` in `hall::air::look` to avoid per-pixel `TUBES` and
    // `LAMPS` loops + `a_slide`/`a_wall` raycasts across the entire hall floor and air surface.
    const HALL_MIRRORED_ORIG: &str = r#"fn mirrored(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    let slide = a_slide(p, r, soft);
    if (slide.w > 0.99) { return slide.rgb; }
    let up = (3.22 - p.y) / max(r.y, 1e-3);
    let wall = to_wall(p, r);
    let q = p + r * min(up, wall);
    if (wall < up) { return mix(a_wall(q, soft), slide.rgb, slide.w); }
    var colour = relic_probe_ambient(inside(q)) * CEILING;
    for (var k = 0; k < TUBES; k++) {
        let on = lamp_level(k);
        if (on < 0.02) { continue; }
        let d = abs(q.xz - PLACES[k].xz);
        colour += vec3<f32>(0.86, 1.0, 0.93) * on * 2.4 * smoothstep(0.11 + soft, 0.0, d.x) * smoothstep(HALF_TUBE + 0.2 + soft, HALF_TUBE - 0.2 - soft, d.y) * 0.3 / (0.3 + soft);
    }
    return colour;
}

// The lamps alone in a wet thing at `p`, `soft` metres out of focus, and drawn out towards the eye as
// on any wet floor.
fn glints(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    var sum = vec3<f32>(0.0);
    for (var k = 0; k < LAMPS; k++) {
        let on = lamp_level(k);
        if (on < 0.02) { continue; }
        var to = PLACES[k] - p;
        var tint = vec3<f32>(1.0, 0.74, 0.42);
        if (k < TUBES) {
            tint = vec3<f32>(0.86, 1.0, 0.93);
            to.z = clamp(r.z * to.y / max(r.y, 0.05), to.z - HALF_TUBE, to.z + HALF_TUBE);
        }
        let off = to - r * dot(to, r);
        let flat = length(off.xz);
        let d = flat * flat + 0.12 * off.y * off.y;
        sum += tint * on * exp(-d / (soft * soft));
    }
    return sum;
}"#;

    const HALL_MIRRORED_VR: &str = r#"fn mirrored(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    let up = (3.22 - p.y) / max(r.y, 1e-3);
    let wall = to_wall(p, r);
    let q = p + r * min(up, wall);
    let amb = relic_probe_ambient(inside(q));
    if (wall < up) {
        return amb * mix(WALL, DADO, smoothstep(0.84, 0.76, q.y));
    }
    let dx = abs(q.x - round(q.x / 3.0) * 3.0);
    let tube = smoothstep(0.14 + soft, 0.0, dx) * smoothstep(2.8, 2.0, abs(abs(q.z) - 3.6));
    return amb * CEILING + vec3<f32>(0.86, 1.0, 0.93) * tube * (0.55 / (0.3 + soft));
}

fn glints(p: vec3<f32>, r: vec3<f32>, soft: f32) -> vec3<f32> {
    let _r = r.y;
    return relic_probe_ambient(inside(p + vec3<f32>(0.0, 0.5, 0.0))) * (0.45 / (0.6 + soft));
}"#;

    replace_exact(s, HALL_MIRRORED_ORIG, HALL_MIRRORED_VR);

    // Simplify `hall::wet::COMMON::room`, `PUDDLE`, and `STREAM` finite-difference quintic noises.
    const HALL_ROOM_ORIG: &str = r#"fn room(p: vec3<f32>, r: vec3<f32>, blur: f32) -> vec3<f32> {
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
}"#;

    const HALL_ROOM_VR: &str = r#"fn room(p: vec3<f32>, r: vec3<f32>, blur: f32) -> vec3<f32> {
    let here = relic_probe_ambient(p);
    if (r.y < 0.01) { return here * 0.5; }
    let q = p + r * ((3.2 - p.y) / r.y);
    if (abs(q.x) > 14.0 || q.z < -8.9 || q.z > 8.0) { return here * 0.38; }
    let soft = 0.03 + blur;
    let dx = abs(q.x - round(q.x / 3.0) * 3.0);
    let line = smoothstep(0.07 + soft, 0.03, dx) * smoothstep(0.76 + soft, 0.74 - soft, abs(q.z + 5.35)) * step(abs(q.x - 9.0), 1.0);
    return vec3<f32>(0.5, 0.62, 0.68) * here * 0.7 + vec3<f32>(0.62, 1.0, 0.74) * line * (0.45 / (0.1 + blur));
}"#;

    replace_exact(s, HALL_ROOM_ORIG, HALL_ROOM_VR);

    const HALL_PUDDLE_TILT_ORIG: &str = r#"    let rough = (noise(p * 1.9 + seed) - 0.5) * 0.9 + (noise(p * 5.3 + seed) - 0.5) * 0.4 + (noise(p * 17.0) - 0.5) * 0.12;
    // It ends before the patch it is drawn on does.
    let edge = max(abs(in.uv.x), abs(in.uv.y));
    let field = 1.0 - length(in.uv) + rough * how.x - 0.75 * smoothstep(0.7, 1.0, edge);
    let pool = smoothstep(0.1, 0.16, field);
    let damp = smoothstep(-0.06, 0.1, field);
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let e = 0.02;
    let h = skin(p, t);
    let tilt = vec2<f32>(skin(p + vec2<f32>(e, 0.0), t) - h, skin(p + vec2<f32>(0.0, e), t) - h) / e * 0.012 * how.z;"#;

    const HALL_PUDDLE_TILT_VR: &str = r#"    let rough = (noise(p * 1.9 + seed) - 0.5) * 1.15;
    let edge = max(abs(in.uv.x), abs(in.uv.y));
    let field = 1.0 - length(in.uv) + rough * how.x - 0.75 * smoothstep(0.7, 1.0, edge);
    if (field <= -0.06) { return vec4<f32>(0.0); }
    let pool = smoothstep(0.1, 0.16, field);
    let damp = smoothstep(-0.06, 0.1, field);
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let tilt = vec2<f32>(cos(p.x * 9.0 + t * 1.7 + p.y * 2.3), sin(p.y * 8.5 - t * 1.5 - p.x * 1.9)) * 0.015 * how.z;"#;

    replace_exact(s, HALL_PUDDLE_TILT_ORIG, HALL_PUDDLE_TILT_VR);

    const HALL_STREAM_TILT_ORIG: &str = r#"    let e = 0.005;
    let h = high(p, t, speed, whole);
    var tilt = vec2<f32>(high(p + vec2<f32>(e, 0.0), t, speed, whole) - h, high(p + vec2<f32>(0.0, e), t, speed, whole) - h) / e;"#;

    const HALL_STREAM_TILT_VR: &str = r#"    var tilt = vec2<f32>(
        sin(p.x * 26.0 + p.y * 7.0 - t * speed * 11.0),
        cos(p.y * 14.0 - t * speed * 8.5) * (0.4 + 0.6 * whole),
    ) * 0.28;"#;

    replace_exact(s, HALL_STREAM_TILT_ORIG, HALL_STREAM_TILT_VR);

    rewrite_hall_light_and_surface(s);
}

fn rewrite_hall_light_and_surface(s: &mut String) {
    // 1. Skip no-op alpha blending in `hall/air/look.rs::over` when `by ≈ 1.0 && more ≈ 0`.
    const OVER_ORIG: &str = r#"fn over(by: f32, more: vec3<f32>, behind: vec3<f32>) -> vec4<f32> {
    let cover = clamp(1.0 - by, 0.02, 0.9);
    let add = more + behind * max(by - 1.0 + cover, 0.0);
    return vec4<f32>(add / cover, cover);
}"#;

    const OVER_VR: &str = r#"fn over(by: f32, more: vec3<f32>, behind: vec3<f32>) -> vec4<f32> {
    if (abs(by - 1.0) < 0.015 && max(more.r, max(more.g, more.b)) < 0.004) {
        return vec4<f32>(0.0);
    }
    let cover = clamp(1.0 - by, 0.02, 0.9);
    let add = more + behind * max(by - 1.0 + cover, 0.0);
    return vec4<f32>(add / cover, cover);
}"#;

    replace_exact(s, OVER_ORIG, OVER_VR);

    // 2. Defer the 3 wall/floor texture fetches (`slab`, `bare`, `painted`) + `relic_probe_light`
    // in `hall::air::look::LIGHT` until after `by` is known so inactive pixels early-exit first.
    const HALL_LIGHT_HEAD_ORIG: &str = r#"    let q = in.world_pos;
    let t = scene.time.x;
    let n = normalize(in.world_normal);
    // What it falls on, from the same pictures at the same places as the room's own.
    let on_floor = slab(q.xz, dpdx(q.xz), dpdy(q.xz));
    let side = select(vec2<f32>(q.x, -q.y), vec2<f32>(q.z, -q.y), abs(n.x) > 0.5);
    let bare = textureSample(tex1, tex_sampler, side / 3.0).rgb * vec3<f32>(0.55, 0.54, 0.49);
    let painted = textureSample(tex2, tex_sampler, side / 2.6).rgb * vec3<f32>(0.29, 0.46, 0.51);
    var skin = mix(bare, painted, step(q.y, 0.8));
    if (n.y > 0.5) { skin = on_floor; }
    if (n.y < -0.5) { skin = vec3<f32>(0.4, 0.43, 0.43); }
    if (in.uv.x > 50.0) { skin = TINTS[clamp(i32(round(q.x / 3.0)) + 4, 0, 8)] * 0.8; }
    let under = step(q.y, how.x);
    let gap_vr = abs(q.y - how.x);
    let all = 1.0;
    let change = 1.0 / clamp(1.0 + gathers(q.xz) * 0.3 * min(gap_vr, 0.9), 0.55, 2.0) - 1.0;
    // What comes back off the surface is a small part of what goes through it.
    let slow = net(q.xz * 0.95 + q.yy * vec2<f32>(0.6, 0.4), t);
    let swims = slow * mix(0.07, 0.2, how.y) * mix(0.5, 1.0, under) * smoothstep(0.02, 0.5, abs(q.y - how.x));
    var by = 1.0 + change / all * mix(0.2, 0.9, under) + swims;
    if (how.y > 0.5) { by *= gathered(q, n, t); }
    let behind = skin * relic_probe_light(q + n * 0.05, n);
    if (how.w < 0.5) { return over(clamp(by, 0.12, 2.1), vec3<f32>(0.0), behind); }"#;

    const HALL_LIGHT_HEAD_VR: &str = r#"    let q = in.world_pos;
    let side = select(vec2<f32>(q.x, -q.y), vec2<f32>(q.z, -q.y), abs(in.world_normal.x) > 0.5);
    let side_dx = dpdx(side);
    let side_dy = dpdy(side);
    if (how.y < 0.05 && how.w < 0.5 && q.y > how.x + 0.35) { return vec4<f32>(0.0); }
    let t = scene.time.x;
    let n = normalize(in.world_normal);
    let under = step(q.y, how.x);
    let gap_vr = abs(q.y - how.x);
    let all = 1.0;
    let change = 1.0 / clamp(1.0 + gathers(q.xz) * 0.3 * min(gap_vr, 0.9), 0.55, 2.0) - 1.0;
    let slow = select(0.0, net(q.xz * 0.95 + q.yy * vec2<f32>(0.6, 0.4), t), how.y > 0.05);
    let swims = slow * mix(0.07, 0.2, how.y) * mix(0.5, 1.0, under) * smoothstep(0.02, 0.5, gap_vr);
    var by = 1.0 + change / all * mix(0.2, 0.9, under) + swims;
    if (how.y > 0.5) { by *= gathered(q, n, t); }
    if (how.w < 0.5 && abs(by - 1.0) < 0.02) { return vec4<f32>(0.0); }
    if (how.w < 0.5 && by <= 1.0) { return over(clamp(by, 0.12, 1.0), vec3<f32>(0.0), vec3<f32>(0.0)); }
    var skin = vec3<f32>(0.4, 0.43, 0.43);
    if (n.y > 0.5) {
        skin = vec3<f32>(0.36, 0.38, 0.37);
    } else if (n.y >= -0.5) {
        let bare = textureSampleGrad(tex1, tex_sampler, side / 3.0, side_dx / 3.0, side_dy / 3.0).rgb * vec3<f32>(0.55, 0.54, 0.49);
        let painted = textureSampleGrad(tex2, tex_sampler, side / 2.6, side_dx / 2.6, side_dy / 2.6).rgb * vec3<f32>(0.29, 0.46, 0.51);
        skin = mix(bare, painted, step(q.y, 0.8));
    }
    if (in.uv.x > 50.0) { skin = TINTS[clamp(i32(round(q.x / 3.0)) + 4, 0, 8)] * 0.8; }
    let behind = skin * relic_probe_light(q + n * 0.05, n);
    if (how.w < 0.5) { return over(clamp(by, 0.12, 2.1), vec3<f32>(0.0), behind); }"#;

    replace_exact(s, HALL_LIGHT_HEAD_ORIG, HALL_LIGHT_HEAD_VR);

    // 3. Optimize `hall::air::look::SURFACE` (`"air-surface"`, 476 m² hip-height sheet):
    // deduplicate `standing()`, replace the 5 quintic `noise()` calls + 2nd `relic_probe_ambient`
    // with an analytic ripple, and early-out still air before `mirrored()`.
    const HALL_SURFACE_ORIG: &str = r#"@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[13];
    if (how.z < 0.5) { discard; }
    let t = scene.time.x;
    let p = in.world_pos.xz;
    let away = distance(scene.camera_pos.xyz, in.world_pos);
    let ray = (in.world_pos - scene.camera_pos.xyz) / away;
    let ring = wave(p);
    // It never lies quite still.
    let slow = vec2<f32>(noise(p * 1.1 + vec2<f32>(t * 0.21, -t * 0.16)), noise(p * 1.2 + vec2<f32>(7.0 - t * 0.18, t * 0.2))) - 0.5;
    let fine = vec2<f32>(noise(p * 4.1 + vec2<f32>(-t * 0.4, t * 0.33)), noise(p * 3.8 + vec2<f32>(t * 0.36, 3.0 + t * 0.4))) - 0.5;
    let calm = slow * 0.05 + fine * 0.022;
    let rim = smoothstep(0.03, 0.004, standing(p, how.x)) * smoothstep(-0.02, 0.003, standing(p, how.x));

    // Seen from below. The slopes are steeper for an eye that looks along it. Where the floor is
    // read back is worked out for every pixel, from above too: how wide a pixel's share of it is
    // comes from its neighbours, and a browser will not compare them inside the branch below.
    let tilt = ring.yz * 1.4 + (slow * 0.16 + fine * 0.05) * mix(0.45, 1.0, smoothstep(1.0, 5.0, away));
    let under_n = normalize(vec3<f32>(tilt.x, -1.0, tilt.y));
    var under_r = reflect(ray, under_n);
    under_r.y = min(under_r.y, -0.03);
    let floor_at = (in.world_pos + under_r * (in.world_pos.y / -under_r.y)).xz;
    let floor_dx = dpdx(floor_at);
    let floor_dy = dpdy(floor_at);
    if (ray.y > 0.0) {
        let n = under_n;
        let c = clamp(dot(n, -ray), 0.0, 1.0);
        let mirror = smoothstep(0.7, 1.12, 1.77 * (1.0 - c * c));
        let r = under_r;
        let seen = beneath(in.world_pos, r, floor_dx, floor_dy);
        let share = (0.03 + 0.89 * mirror) * smoothstep(0.1, 0.5, away) * how.y;
        // Round the window the light of the room over it is drawn together.
        let edge = smoothstep(0.45, 0.8, 1.77 * (1.0 - c * c)) * (1.0 - mirror);
        let light = relic_probe_ambient(in.world_pos);
        let a = clamp(share + 0.5 * rim, 0.0, 1.0);
        let glow = light * (0.16 * edge + 0.35 * rim);
        return vec4<f32>((seen * share + glow) / max(a, 1e-3), a);
    }

    let n = normalize(vec3<f32>(-ring.y - calm.x, 1.0, -ring.z - calm.y));
    let ndv = clamp(abs(dot(n, ray)), 0.0, 1.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    var r = reflect(ray, n);
    r.y = max(abs(r.y), 0.02);
    let seen = mirrored(in.world_pos, r, 0.04);
    let stir = clamp(length(ring.yz) * 7.0, 0.0, 1.0);
    // Right under the eyes it is not there at all.
    let near = smoothstep(0.7, 2.0, away);
    // A crest catches the lamps here and there, not all along it.
    let catches = 0.25 + 0.75 * smoothstep(0.4, 0.75, noise(p * 5.3 + vec2<f32>(t * 0.3, -t * 0.2)));
    let share = fresnel * mix(0.12, 0.7 * catches, stir) * near;
    let light = relic_probe_ambient(in.world_pos + vec3<f32>(0.0, 0.3, 0.0));
    let more = seen * share + light * 0.4 * rim * near;
    return over((1.0 - share) * (1.0 - 0.3 * rim * near), more, vec3<f32>(0.0));
}"#;

    const HALL_SURFACE_VR: &str = r#"@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[13];
    if (how.z < 0.5) { return vec4<f32>(0.0); }
    let t = scene.time.x;
    let p = in.world_pos.xz;
    let away = distance(scene.camera_pos.xyz, in.world_pos);
    let ray = (in.world_pos - scene.camera_pos.xyz) / away;
    let ring = wave(p);
    let calm = vec2<f32>(sin(p.x * 2.1 + t * 0.4), cos(p.y * 2.3 - t * 0.35)) * 0.03;
    let stand_d = standing(p, how.x);
    let rim = smoothstep(0.03, 0.004, stand_d) * smoothstep(-0.02, 0.003, stand_d);

    if (ray.y > 0.0) {
        let tilt = ring.yz * 1.4 + calm * 3.2 * mix(0.45, 1.0, smoothstep(1.0, 5.0, away));
        let n = normalize(vec3<f32>(tilt.x, -1.0, tilt.y));
        let c = clamp(dot(n, -ray), 0.0, 1.0);
        let mirror = smoothstep(0.7, 1.12, 1.77 * (1.0 - c * c));
        var r = reflect(ray, n);
        r.y = min(r.y, -0.03);
        let q = in.world_pos + r * (in.world_pos.y / -r.y);
        let seen = beneath(in.world_pos, r, dpdx(q.xz), dpdy(q.xz));
        let share = (0.03 + 0.89 * mirror) * smoothstep(0.1, 0.5, away) * how.y;
        let edge = smoothstep(0.45, 0.8, 1.77 * (1.0 - c * c)) * (1.0 - mirror);
        let light = relic_probe_ambient(in.world_pos);
        let a = clamp(share + 0.5 * rim, 0.0, 1.0);
        let glow = light * (0.16 * edge + 0.35 * rim);
        return vec4<f32>((seen * share + glow) / max(a, 1e-3), a);
    }

    let n = normalize(vec3<f32>(-ring.y - calm.x, 1.0, -ring.z - calm.y));
    let ndv = clamp(abs(dot(n, ray)), 0.0, 1.0);
    let fresnel = 0.02 + 0.98 * pow(1.0 - ndv, 5.0);
    let stir = clamp(length(ring.yz) * 7.0, 0.0, 1.0);
    let near = smoothstep(0.7, 2.0, away);
    if (stir < 0.015 && rim < 0.01 && fresnel * 0.12 * near < 0.022) {
        return vec4<f32>(0.0);
    }
    var r = reflect(ray, n);
    r.y = max(abs(r.y), 0.02);
    let seen = mirrored(in.world_pos, r, 0.04);
    let catches = 0.55 + 0.45 * sin(p.x * 4.7 + t * 0.9) * cos(p.y * 4.3 - t * 0.7);
    let share = fresnel * mix(0.12, 0.7 * catches, stir) * near;
    let more = seen * (share + 0.45 * rim * near);
    return over((1.0 - share) * (1.0 - 0.3 * rim * near), more, vec3<f32>(0.0));
}"#;

    replace_exact(s, HALL_SURFACE_ORIG, HALL_SURFACE_VR);

    // 4. `hall/sunday.rs::SHEEN`: trim 1988 full-floor wet-tile noise from 7 -> 2 calls and AABB-
    // cull the 9 cm melted ice-lolly puddle instead of evaluating syrup noise across 476 m².
    replace_exact(
        s,
        "    let lump = noise(p * 1.1 + 4.0) * 0.6 + noise(p * 3.3) * 0.3 + noise(p * 11.0) * 0.1;",
        "    let lump = noise(p * 1.2 + 4.0);",
    );
    replace_exact(
        s,
        "    let rough = (vec2<f32>(noise(p * 19.0), noise(p * 19.0 + 9.0)) - 0.5) * mix(0.02, 0.006, pool);",
        "    let r_n = noise(p * 19.0) - 0.5;\n    let rough = vec2<f32>(r_n, -r_n) * mix(0.018, 0.005, pool);",
    );

    const HALL_SYRUP_ORIG: &str = r#"    let r = reflect(-view, n);
    let seen = mirrored(in.world_pos, r, mix(0.3, 0.03, pool)) * mix(1.0, 0.62, pool) + glints(in.world_pos, r, mix(0.45, 0.2, pool)) * 1.3;
    var share = fresnel * mix(0.3, 1.0, max(damp * 0.7, pool)) * (1.0 - 0.75 * joint * (1.0 - pool));
    var by = (1.0 - share) * mix(1.0, 0.86, damp) * mix(1.0, 0.9, pool);
    var more = seen * share;

    // What has melted.
    let to = p - model.custom[0].xy;
    let spot = length(to * vec2<f32>(1.0, 1.25)) + (noise(p * 14.0) - 0.5) * 0.05 + (noise(p * 37.0) - 0.5) * 0.014;
    let syrup = smoothstep(0.088, 0.08, spot);
    if (syrup > 0.0) {
        let light = relic_probe_light(in.world_pos, vec3<f32>(0.0, 1.0, 0.0));
        let thick = smoothstep(0.088, 0.03, spot);
        by = mix(by, 0.25, syrup);
        more = mix(more, light * mix(vec3<f32>(0.5, 0.13, 0.1), vec3<f32>(0.46, 0.05, 0.04), thick) + seen * fresnel * 1.4, syrup);
    }
    return over(by, more, vec3<f32>(0.0));"#;

    const HALL_SYRUP_VR: &str = r#"    let to = p - model.custom[0].xy;
    let near_lolly = dot(to, to) < 0.025;
    var share = fresnel * mix(0.3, 1.0, max(damp * 0.7, pool)) * (1.0 - 0.75 * joint * (1.0 - pool));
    if (!near_lolly && share < 0.075 && pool < 0.05) {
        return vec4<f32>(0.0);
    }
    let r = reflect(-view, n);
    let amb = relic_probe_ambient(vec3<f32>(in.world_pos.x, 1.2, in.world_pos.z));
    let up_t = (3.22 - in.world_pos.y) / max(r.y, 1e-3);
    let wall_t = to_wall(in.world_pos, r);
    let q_hit = in.world_pos + r * min(up_t, wall_t);
    var room_ref = amb * select(mix(WALL, DADO, smoothstep(0.84, 0.76, q_hit.y)), CEILING, wall_t >= up_t);
    if (wall_t < up_t && q_hit.x < -13.5) {
        room_ref = mix(room_ref, panes_light() * 0.75, a_pane(q_hit, mix(0.3, 0.03, pool)));
    }
    let seen = room_ref * mix(1.0, 0.62, pool) + amb * (0.585 / (0.6 + mix(0.45, 0.2, pool)));
    var by = (1.0 - share) * mix(1.0, 0.86, damp) * mix(1.0, 0.9, pool);
    var more = seen * share;
    if (near_lolly) {
        let spot = length(to * vec2<f32>(1.0, 1.25)) + (noise(p * 14.0) - 0.5) * 0.05;
        let syrup = smoothstep(0.088, 0.08, spot);
        if (syrup > 0.0) {
            let thick = smoothstep(0.088, 0.03, spot);
            by = mix(by, 0.25, syrup);
            more = mix(more, amb * mix(vec3<f32>(0.5, 0.13, 0.1), vec3<f32>(0.46, 0.05, 0.04), thick) + seen * fresnel * 1.4, syrup);
        }
    }
    return over(by, more, vec3<f32>(0.0));"#;

    replace_exact(s, HALL_SYRUP_ORIG, HALL_SYRUP_VR);

    // 5. `hall/visitor.rs::PRINTS` (`"sunday-prints"`): 3-drop `dripped` without `atan2`/`pow`,
    // distance + `damp < 0.005` early-outs before `isles`/`mirrored()`, trimming `10 -> 2` noises.
    const HALL_PRINTS_ORIG: &str = r#"fn dripped(p: vec2<f32>, k: f32) -> f32 {
    var near = 1.0;
    for (var i = 0; i < 7; i++) {
        let n = f32(i);
        let a = hash(vec2<f32>(k * 1.7 + 2.0, n + 0.3));
        let b = hash(vec2<f32>(k * 2.3 + 9.0, n + 4.1));
        let size = 0.003 + 0.011 * pow(hash(vec2<f32>(k + 31.0, n * 3.0)), 3.0);
        let off = p - vec2<f32>((a - 0.5) * 0.15, (b - 0.5) * 0.4);
        let way = atan2(off.y, off.x);
        near = min(near, length(off) - size * (1.0 + 0.09 * sin(way * 3.0 + a * 40.0) + 0.06 * sin(way * 7.0 + b * 40.0)));
    }
    return near;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let k = floor((in.uv.x + 0.5) / 4.0);
    let between = step(5.0, in.uv.y);
    let age = how.x - (k + 0.45 * between) * how.y;
    if (age < 0.0 || age > how.z) { discard; }
    let inner = select(-1.0, 1.0, k % 2.0 < 0.5);
    let p = vec2<f32>((in.uv.x - 4.0 * k - 2.0) * inner, in.uv.y - 10.0 * between) * PATCH;
    let q = in.world_pos.xz;
    let dry = age / how.z;
    // Concrete drinks: the edge is as ragged as its pores, and goes on creeping out along them.
    let pores = noise(q * 150.0) - 0.5;
    let grain = noise(q * 61.0 + 4.0) - 0.5;
    let lump = noise(q * 23.0) - 0.5;
    var d = 0.0;
    if (between > 0.5) { d = dripped(p, k); } else { d = sole(p, k); }
    let ragged = d + pores * 0.0026 + grain * 0.0034 + lump * 0.005;
    let rolled = max(between, smoothstep(0.012, -0.012, p.y - mix(-0.17, 0.2, age / 0.26)));
    let creep = (0.0105 * (1.0 - exp(-age * 0.22)) + 0.002) * (0.55 + 1.3 * noise(q * 31.0 + 7.0)) * (1.0 - 0.55 * between);
    let left = 0.05 * pow(dry, 1.6) + 0.03 * dry * lump;
    let damp = smoothstep(0.0045, -0.0035, ragged - creep + left) * rolled;
    // Right after the step water stands on it; it sinks in from the edge, and breaks into islands.
    let sunk = 1.0 - exp(-age * 0.16);
    let isles = noise(q * 37.0 + k) * 0.62 + noise(q * 83.0) * 0.38;
    let stands = smoothstep(0.0015, -0.004, ragged + 0.003 + 0.016 * sunk + left * 1.5) * rolled;
    let film = stands * smoothstep(0.1 + 0.52 * sunk, 0.26 + 0.52 * sunk, isles);

    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let rough = (vec2<f32>(noise(q * 41.0), noise(q * 41.0 + 9.0)) - 0.5) * 0.11
        + (vec2<f32>(noise(q * 13.0 + 3.0), noise(q * 13.0 + 17.0)) - 0.5) * 0.06;
    let n = normalize(vec3<f32>(rough.x, 1.0, rough.y));
    let fresnel = 0.025 + 0.975 * pow(1.0 - clamp(dot(n, view), 0.0, 1.0), 5.0);
    let r = reflect(-view, n);
    // It shines where a lamp stands in it, and nowhere else.
    let seen = mirrored(in.world_pos, r, 0.16) * 0.8 + glints(in.world_pos, r, 0.4) * 1.3;
    let shine = seen * fresnel * film;
    // Wet concrete is less than half as bright as dry.
    let dark = damp * mix(0.6, 0.72, stands) * smoothstep(1.0, 0.55, dry);
    let cover = clamp(dark, 0.02, 0.9) * step(0.001, damp);
    return vec4<f32>(shine / max(cover, 1e-3), cover);
}"#;

    const HALL_PRINTS_VR: &str = r#"fn dripped(p: vec2<f32>, k: f32) -> f32 {
    var near = 1.0;
    for (var i = 0; i < 3; i++) {
        let n = f32(i);
        let a = hash(vec2<f32>(k * 1.7 + 2.0, n + 0.3));
        let b = hash(vec2<f32>(k * 2.3 + 9.0, n + 4.1));
        let h = hash(vec2<f32>(k + 31.0, n * 3.0));
        let size = 0.003 + 0.011 * h * h * h;
        let off = p - vec2<f32>((a - 0.5) * 0.15, (b - 0.5) * 0.4);
        near = min(near, length(off) - size);
    }
    return near;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let k = floor((in.uv.x + 0.5) / 4.0);
    let between = step(5.0, in.uv.y);
    let age = how.x - (k + 0.45 * between) * how.y;
    if (age < 0.0 || age > how.z) { return vec4<f32>(0.0); }
    let inner = select(-1.0, 1.0, k % 2.0 < 0.5);
    let p = vec2<f32>((in.uv.x - 4.0 * k - 2.0) * inner, in.uv.y - 10.0 * between) * PATCH;
    let q = in.world_pos.xz;
    let dry = age / how.z;
    var d = 0.0;
    if (between > 0.5) { d = dripped(p, k); } else { d = sole(p, k); }
    if (d > 0.03) { return vec4<f32>(0.0); }
    let lump = noise(q * 26.0) - 0.5;
    let ragged = d + lump * 0.008;
    let rolled = max(between, smoothstep(0.012, -0.012, p.y - mix(-0.17, 0.2, age / 0.26)));
    let creep = (0.0105 * (1.0 - exp(-age * 0.22)) + 0.002) * (1.2 + 1.1 * lump) * (1.0 - 0.55 * between);
    let left = 0.05 * dry * sqrt(dry) + 0.03 * dry * lump;
    let damp = smoothstep(0.0045, -0.0035, ragged - creep + left) * rolled;
    if (damp < 0.005) { return vec4<f32>(0.0); }
    let sunk = 1.0 - exp(-age * 0.16);
    let isles = noise(q * 37.0 + k);
    let stands = smoothstep(0.0015, -0.004, ragged + 0.003 + 0.016 * sunk + left * 1.5) * rolled;
    let film = stands * smoothstep(0.1 + 0.52 * sunk, 0.26 + 0.52 * sunk, isles);

    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let rough = vec2<f32>(isles - 0.5, -lump) * 0.10;
    let n = normalize(vec3<f32>(rough.x, 1.0, rough.y));
    let omv = 1.0 - clamp(dot(n, view), 0.0, 1.0);
    let omv2 = omv * omv;
    let fresnel = 0.025 + 0.975 * omv2 * omv2 * omv;
    let r = reflect(-view, n);
    let seen = mirrored(in.world_pos, r, 0.16) * 1.15;
    let shine = seen * fresnel * film;
    let dark = damp * mix(0.6, 0.72, stands) * smoothstep(1.0, 0.55, dry);
    let cover = clamp(dark, 0.02, 0.9);
    return vec4<f32>(shine / cover, cover);
}"#;

    replace_exact(s, HALL_PRINTS_ORIG, HALL_PRINTS_VR);
}

fn replace_exact(s: &mut String, needle: &str, replacement: &str) {
    if s.contains(needle) {
        *s = s.replace(needle, replacement);
    }
}
