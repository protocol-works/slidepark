// The room in the mirror of a pool, for `surface.wgsl`, after whose helpers it is put: its walls with
// their tiles and what is in them, the vault with its ribs, and the sun on both. There is one planar
// reflector to a scene and no draw calls to spare for one here, so the water has to know the room.

fn inside(p: vec2<f32>, r: vec4<f32>, soft: f32) -> f32 {
    let a = smoothstep(r.x - soft, r.x + soft, p.x) * (1.0 - smoothstep(r.y - soft, r.y + soft, p.x));
    let b = smoothstep(r.z - soft, r.z + soft, p.y) * (1.0 - smoothstep(r.w - soft, r.w + soft, p.y));
    return a * b;
}
// Whether the sun reaches `p` through the glass, and past the edge of the pool if it is in it.
fn sunlit(p: vec3<f32>) -> f32 {
    var pane = inside(p.xz + SUN.xz * ((ROOF.y - p.y) / SUN.y), PANE, 0.06);
    if (ROOF.z > 0.5 && pane > 0.0) { pane *= 1.0 - silted(p, SUN.xyz) * model.custom[1].z; }
    // Past the kerb of a lantern too.
    if (ROOF.z < 0.5) { pane *= inside(p.xz + SUN.xz * ((ROOF.x - p.y) / SUN.y), PANE, 0.06); }
    let top = p.xz - SUN.xz * (min(p.y, 0.0) / SUN.y);
    return pane * (1.0 - smoothstep(-0.03, 0.03, top.x - POOL.y)) * smoothstep(-0.03, 0.03, top.y - POOL.z);
}
fn line(x: f32, half: f32, soft: f32) -> f32 {
    return 1.0 - smoothstep(half - soft, half + soft, abs(x));
}
// The lamps that still burn, as a mirror at `p` shows them along `d`: a spot, and a haze about it.
fn lamps_seen(p: vec3<f32>, d: vec3<f32>) -> vec3<f32> {
    var sum = 0.0;
    for (var i = 0; i < LIT_COUNT; i++) {
        let toward = max(dot(d, normalize(LIT[i].xyz - p)), 0.0);
        sum += pow(toward, 900.0) * 9.0 + pow(toward, 70.0) * 0.30;
    }
    return vec3<f32>(1.0, 0.62, 0.30) * sum;
}
// The sea over the glass, or the sky of 1988.
fn over_glass(p: vec2<f32>, d: vec3<f32>) -> vec3<f32> {
    let glow = pow(max(dot(d, SUN.xyz), 0.0), 7.0);
    let t = scene.time.x;
    let drift = 0.80 + 0.55 * noise(p * 0.8 + vec2<f32>(t * 0.05, -t * 0.03)) * noise(p * 2.3 - t * 0.06 + 5.0);
    var sea = vec3<f32>(0.040, 0.185, 0.195) * drift + vec3<f32>(0.70, 1.05, 0.92) * glow;
    // What lies on the glass is a shade in the image, not a shape: the water is never that still.
    if (ROOF.z > 0.5) { sea *= 1.0 - 0.50 * smoothstep(-0.35, 0.45, drifted(p)); }
    let sky = vec3<f32>(0.42, 0.62, 0.86) + vec3<f32>(1.0, 0.95, 0.8) * glow;
    return mix(sky, sea, model.custom[1].z);
}
// How far `p` is outside the opening between two rooms.
fn outside_arch(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(abs(p.x) - ARCH.x + ARCH.z, p.y - ARCH.y + ARCH.z);
    return length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - ARCH.z;
}
// A wall of the room where a mirrored ray along `d` meets it, at `h`; `wide` is how much of it one
// pixel takes in.
fn wall_seen(h: vec3<f32>, d: vec3<f32>, side: bool, wide: f32) -> vec3<f32> {
    let today = model.custom[1].z;
    let at = select(h.xy, h.zy, side);
    let soft = 0.006 + wide;
    let level = clamp(log2(wide * 1024.0 / 2.4), 0.0, 7.0);
    let corner = select(min(h.x - ROOM.x, ROOM.y - h.x), min(h.z - ROOM.z, ROOM.w - h.z), side);
    var rgb = textureSampleLevel(tex0, tex_sampler, at / 1.2, level + 1.0).rgb;
    if (ROOF.w > 0.5) {
        rgb = textureSampleLevel(tex2, tex_sampler, vec2<f32>(at.x, -at.y) / 2.4, level).rgb;
        let clean = vec3<f32>(0.60, 0.62, 0.56) * (0.6 + 0.8 * dot(rgb, vec3<f32>(0.35)));
        rgb = mix(clean, rgb, 0.35 + 0.65 * today);
        // What thirty winters have left under the ceiling and in the corners.
        let old = 0.55 * noise(at * 1.3 + 3.0) + 0.30 * noise(at * 3.7) + 0.15 * noise(at * 9.1);
        let damp = old + 0.34 * exp(-corner / 0.5) + 0.30 * smoothstep(ROOF.x - 1.1, ROOF.x, h.y);
        rgb = mix(rgb, vec3<f32>(0.075, 0.070, 0.050), today * 0.72 * smoothstep(0.52, 0.86, damp));
        let green = textureSampleLevel(tex3, tex_sampler, vec2<f32>(at.x, -at.y) / 1.2, level + 1.0).rgb;
        rgb = mix(green, rgb, smoothstep(1.2 - soft, 1.2 + soft, h.y));
        rgb = mix(rgb, vec3<f32>(0.20, 0.33, 0.26), line(h.y - 1.2, 0.03, soft));
    }
    // Daylight comes from overhead, and little of it gets into the corners.
    var light = mix(0.50, 1.0, smoothstep(-0.2, 2.6, h.y)) * (1.0 - 0.40 * exp(-corner / 0.45));
    if (ROOF.z > 0.5 && side) { light *= 1.0 - 0.35 * smoothstep(3.0, 4.2, h.y); }
    var sun = 0.0;
    if (side == (d.x < 0.0) && (side || d.z > 0.0)) {
        sun = sunlit(h);
        if (ROOF.z > 0.5) {
            let bay = fract((h.z + SUN.z * ((5.6 - h.y) / SUN.y) - ROOM.z) / 1.755 + 0.5) - 0.5;
            sun *= 1.0 - line(bay * 1.755, 0.07, 0.03 + soft);
        }
    }
    rgb *= light * 0.95 + vec3<f32>(2.7, 2.6, 2.4) * sun * select(-SUN.z, SUN.x, side);
    if (side) {
        // The pool that stands in the hall's left wall.
        if (ROOF.z > 0.5 && d.x < 0.0) {
            let in_ = inside(h.zy, SET_IN, soft);
            let rim = inside(h.zy, SET_IN + vec4<f32>(-0.15, 0.15, -0.15, 0.15), soft);
            rgb = mix(rgb, vec3<f32>(0.22, 0.33, 0.26), rim);
            rgb = mix(rgb, mix(vec3<f32>(0.08, 0.36, 0.38), vec3<f32>(0.035, 0.23, 0.22), today), in_);
        }
        return rgb;
    }
    // The way into the next room, with its frame, and what light there is in there.
    let off = outside_arch(h.xy);
    if (off < 0.3) {
        let lit = smoothstep(0.0, 2.7, h.y);
        var through = mix(vec3<f32>(0.10, 0.15, 0.125), vec3<f32>(0.30, 0.42, 0.36), lit);
        if (ROOF.z > 0.5 && d.z > 0.0) { through = mix(vec3<f32>(0.06, 0.085, 0.07), vec3<f32>(0.26, 0.28, 0.24), lit); }
        rgb = mix(rgb, vec3<f32>(0.24, 0.36, 0.28) * light, 1.0 - smoothstep(0.15 - soft, 0.15 + soft, off));
        rgb = mix(rgb, through, 1.0 - smoothstep(-soft, soft, off));
    }
    if (ROOF.z > 0.5 && d.z < 0.0) {
        let clock = length(h.xy - vec2<f32>(0.0, SPRING - 0.62));
        rgb = mix(rgb, vec3<f32>(0.16), 1.0 - smoothstep(0.40 - soft, 0.40 + soft, clock));
        rgb = mix(rgb, vec3<f32>(0.62, 0.61, 0.54), 1.0 - smoothstep(0.36 - soft, 0.36 + soft, clock));
    }
    if (ROOF.z < 0.5 && ROOF.w > 0.5 && d.z < 0.0) {
        // And the mosaic over the first of the pools.
        let q = (h.xy - MOSAIC.xy) / MOSAIC.zw + 0.5;
        if (all(abs(q - 0.5) < vec2<f32>(0.5))) {
            let shown = textureSampleLevel(tex1, tex_sampler, vec2<f32>(q.x, (1.0 - q.y + today) * 0.5), clamp(level - 0.5, 0.0, 6.0)).rgb;
            rgb = shown * light * 0.95;
        }
    }
    return rgb;
}
// What the water at `p` shows along `way`, seen from `seen_from` metres off.
fn mirrored(p: vec3<f32>, way: vec3<f32>, seen_from: f32) -> vec3<f32> {
    let d = normalize(vec3<f32>(way.x, max(way.y, 0.02), way.z));
    let inv = 1.0 / select(d, vec3<f32>(1e-5), abs(d) < vec3<f32>(1e-5));
    // The side of the pool over the water.
    let sx = (select(POOL.x, POOL.y, d.x > 0.0) - p.x) * inv.x;
    let sz = (select(POOL.z, POOL.w, d.z > 0.0) - p.z) * inv.z;
    let edge = max(min(sx, sz), 0.0);
    let up = p.y + d.y * edge;
    if (up < 0.0) {
        let q = p + d * edge;
        let at = select(q.xy, q.zy, sx < sz);
        let tile = textureSampleLevel(tex0, tex_sampler, at / 1.2, 2.5).rgb;
        let trough = smoothstep(-0.30, -0.27, up) * (1.0 - smoothstep(-0.12, -0.09, up));
        let lit = mix(0.85, 2.1, sunlit(q + vec3<f32>(0.0, 0.001, 0.0)));
        return mix(tile * lit, vec3<f32>(0.05, 0.10, 0.075), trough * 0.8);
    }
    let rx = (select(ROOM.x, ROOM.y, d.x > 0.0) - p.x) * inv.x;
    let rz = (select(ROOM.z, ROOM.w, d.z > 0.0) - p.z) * inv.z;
    let wall = min(rx, rz);
    let lamps = lamps_seen(p, d) * ROOF.z;
    // The smallest of the ripples cannot be drawn: they soften what is far away.
    let wide = 0.0022 * (seen_from + wall);
    let soft = 0.010 + wide;
    let roof = (ROOF.x - p.y) * inv.y;
    let cream = vec3<f32>(0.50, 0.52, 0.45);
    if (ROOF.z > 0.5) {
        // The vault: a piece of a cylinder between its springs.
        let o = vec2<f32>(p.x, p.y - VAULT.w);
        let a = dot(d.xy, d.xy);
        let b = dot(o, d.xy);
        let t = (-b + sqrt(max(b * b - a * (dot(o, o) - VAULT.z * VAULT.z), 0.0))) / a;
        let h = p + d * t;
        if (t < wall && abs(h.x) < VAULT.x && h.y > VAULT.y) {
            let far = 0.008 + 0.0014 * (seen_from + t);
            let bay = (fract((h.z - ROOM.z) / 1.755 + 0.5) - 0.5) * 1.755;
            let third = (fract((h.z - ROOM.z) / 0.585 + 0.5) - 0.5) * 0.585;
            let round = asin(clamp(h.x / VAULT.z, -1.0, 1.0)) / asin(VAULT.x / VAULT.z) * 3.0;
            let purlin = (fract(round + 0.5) - 0.5) * 1.41;
            // The ribs are deep: one sees their side as well, and it is the darker for it.
            let deep_ = line(bay - 0.07 * sign(d.z), 0.10, far);
            let rib = line(bay, 0.055, far);
            let bars = max(0.8 * line(third, 0.022, far), line(purlin, 0.045, far));
            let paint_ = vec3<f32>(0.40, 0.42, 0.36);
            var rgb = over_glass(h.xz, d);
            rgb = mix(rgb, paint_ * 0.80, bars);
            rgb = mix(rgb, paint_ * 0.28, deep_);
            return mix(rgb, paint_, rib) + lamps;
        }
        // The kerb under the glass.
        if (t < wall && h.y > ROOF.x && abs(h.x) < VAULT.x + 0.25) { return cream * 0.5 + lamps; }
    } else {
        let h = p + d * ((ROOF.y - p.y) * inv.y);
        let in_pane = inside(h.xz, PANE, soft);
        if (in_pane > 0.0 && roof < wall) {
            let pitch = (PANE.yw - PANE.xz) / vec2<f32>(3.0, 4.0);
            let grid = abs(fract((h.xz - PANE.xz) / pitch + 0.5) - 0.5) * pitch;
            let iron = 1.0 - smoothstep(0.03, 0.03 + soft, min(grid.x, grid.y));
            return mix(cream * 0.5, mix(over_glass(h.xz, d) * 1.3, cream * 0.9, iron), in_pane);
        }
    }
    if (roof < wall) {
        // Tiled as the walls are, and the darkest thing in the room.
        let h = p + d * roof;
        let tile = textureSampleLevel(tex0, tex_sampler, h.xz / 2.4, clamp(log2(wide * 430.0), 0.0, 7.0)).rgb;
        return mix(cream, tile * 1.3, 0.5) * 0.46;
    }
    return wall_seen(p + d * wall, d, rx < rz, wide) + lamps;
}
