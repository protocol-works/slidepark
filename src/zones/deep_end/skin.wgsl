// What lies on the tiles: the light the swell throws about, and what thirty years have left. The
// places of things (ROOMS, RUNS, GONE, ...), `tiles.wgsl` and `broken.wgsl` are put before this.
//
// Uniforms: 0 the sun and the strength of its net; 1 the light's colour and repeats per metre;
// 2, 3, 4 the glass over the three rooms; 5 its heights and the level of the long pool; 6, 7, 8
// the pools; 9 (1 today or 0 in 1988, which tiling this is).

const WALL = 0.0;
const DADO = 1.0;
const DECK = 2.0;
const SMALL = 3.0;
// What the walls of each room get at the least, where the probes are too dark.
const FLOOR_LIGHT = array<f32, 3>(0.42, 0.17, 0.26);

// Wet feet from the steps of the pool, every step a little drier. `s` is how far along.
fn feet(p: vec2<f32>, a: vec2<f32>, b: vec2<f32>, seed: f32) -> f32 {
    let way = normalize(b - a);
    let long = distance(a, b);
    let q = vec2<f32>(dot(p - a, way), dot(p - a, vec2<f32>(-way.y, way.x)));
    if (q.x < 0.0 || q.x > long || abs(q.y) > 0.3) { return 0.0; }
    let step_ = floor(q.x / 0.34);
    let left = select(-1.0, 1.0, (step_ - 2.0 * floor(step_ * 0.5)) > 0.5);
    let wander = 0.05 * sin(q.x * 1.7 + seed);
    let f = vec2<f32>(fract(q.x / 0.34) * 0.34 - 0.17, (q.y - wander - left * 0.075) * 1.0);
    let toe = length((f - vec2<f32>(0.055, left * 0.004)) * vec2<f32>(1.0, 1.35)) - 0.045;
    let heel = length((f + vec2<f32>(0.07, 0.0)) * vec2<f32>(1.0, 1.15)) - 0.028;
    let arch = max(abs(f.x) - 0.06, abs(f.y - left * 0.014) - 0.014);
    var d = min(min(toe, heel), arch);
    for (var i = 0; i < 5; i++) {
        let k = f32(i) - 2.0;
        d = min(d, length(f - vec2<f32>(0.108 - 0.006 * k * k + 0.006 * k * left, k * 0.0155)) - 0.0085);
    }
    return (1.0 - smoothstep(-0.004, 0.006, d + 0.008 * noise(p * 40.0))) * (1.0 - 0.8 * q.x / long);
}

// What a plate has left on the tiles at `at` after it hung there for years: they are cleaner, with
// dirt along its edge and four holes, rust round them and, on a wall, below.
fn under_plate(dirt: vec4<f32>, at: vec2<f32>, trace: vec4<f32>, albedo: vec3<f32>, flat_: bool, px: f32) -> vec4<f32> {
    let q = at - trace.yz;
    let half = select(PLATE, PLATE.yx, trace.w > 0.5);
    let far = abs(q) - half;
    let d = max(far.x, far.y);
    if (d > 0.5) { return dirt; }
    let wear = noise(at * 23.0);
    // All round it thirty years lie on the tiles.
    var out = coat(dirt, GRIME * 1.1, 0.60 * smoothstep(0.46, 0.02, length(max(far, vec2<f32>(0.0)))) * (0.55 + 0.6 * layers(at * 5.0)));
    let clean = smoothstep(0.0012 + px * 0.6, -0.0012 - px * 0.6, d + 0.003 * (wear - 0.5));
    out = coat(out * (1.0 - 0.93 * clean), min(albedo * 1.35 + 0.03, vec3<f32>(0.86)), 0.62 * clean);
    out = coat(out, GRIME * 0.5, smoothstep(0.0055 + px, 0.0, abs(d)) * (0.35 + 0.45 * wear));
    let hole = length(abs(q) - (half - 0.026));
    if (!flat_) {
        let beside = abs(abs(q.x) - (half.x - 0.026)) + 0.003 * (noise(vec2<f32>(q.y * 40.0, q.x * 9.0)) - 0.5);
        for (var side = -1.0; side < 2.0; side += 2.0) {
            let down = side * (half.y - 0.026) - q.y;
            if (down > 0.0) { out = coat(out, RUST * 0.8, smoothstep(0.0075 + px, 0.001, beside) * exp(-down / 0.085) * 0.85); }
        }
    }
    out = coat(out, RUST * 0.7, smoothstep(0.021, 0.006, hole + 0.006 * (noise(at * 90.0) - 0.5)) * 0.85);
    return coat(out, vec3<f32>(0.006, 0.005, 0.004), smoothstep(0.0066 + px * 0.6, 0.0050 - px * 0.3, hole));
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let n = normalize(in.world_normal);
    let p = in.world_pos;
    let today = model.custom[9].x;
    let kind = model.custom[9].y;
    let water = model.custom[5].w;
    let px = max(length(fwidth(p)), 0.0003);
    let albedo = textureSample(tex0, tex_sampler, in.uv * model.custom[1].w).rgb;
    let to = scene.camera_pos.xyz - p;
    let eye = normalize(to);

    // The room, the surface in it, and where on that.
    var room = 1;
    if (p.z > 5.78) { room = 0; } else if (p.z < -12.22) { room = 2; }
    let box_ = ROOMS[room];
    let high = HEIGHTS[room];
    var code = f32(room) * 4.0;
    var at = p.xz;
    var e1 = vec3<f32>(1.0, 0.0, 0.0);
    var e2 = vec3<f32>(0.0, 0.0, 1.0);
    let flat_ = abs(n.y) > 0.7;
    if (flat_) { code = select(20.0, 24.0, n.y < 0.0); }
    else if (abs(n.x) > 0.6) { at = p.zy; e1 = vec3<f32>(0.0, 0.0, 1.0); e2 = vec3<f32>(0.0, 1.0, 0.0); code += select(1.0, 0.0, n.x > 0.0); }
    else { at = p.xy; e2 = vec3<f32>(0.0, 1.0, 0.0); code += select(3.0, 2.0, n.z > 0.0); }
    let to_x = box_.x - abs(p.x);
    var to_z = min(p.z - box_.y, box_.z - p.z);
    // The openings from room to room are no walls.
    if (flat_ && abs(p.x) < 1.75 && p.z < 12.0) { to_z = 9.0; }

    // Direct light through the swell: gathered here, spread thin there.
    let reach = sunlit(p, sun);
    let facing = max(dot(n, sun), 0.0);
    let top = p.xz + sun.xz * ((9.0 - p.y) / sun.y);
    var add = vec3<f32>(0.0);
    var dirt = vec4<f32>(0.0);
    if (today > 0.5) {
        let net = caustic(top, t * 0.8, 1.0);
        add += albedo * max(net - 0.80, 0.0) * facing * reach * 1.75;
        dirt = coat(dirt, vec3<f32>(0.0), clamp(0.80 - net, 0.0, 1.0) * 0.80 * min(facing * reach * 1.6, 1.0));
        // What is in the shade still has the swell's glimmer on it.
        let glimmer = caustic(top * 0.62 + 3.0, t * 0.7, 1.0);
        add += albedo * max(glimmer - 0.70, 0.0) * 0.16 * clamp(n.y * 0.4 + 0.7, 0.0, 1.0);
        // The strokes of the bell run out over everything, brightest where the sun is.
        let stroke = tolled(p, model.custom[10].x);
        if (stroke != 0.0) {
            add += albedo * max(stroke, 0.0) * (0.50 + 1.1 * facing * reach);
            dirt = coat(dirt, vec3<f32>(0.0), min(max(-stroke, 0.0), 1.0) * 0.66);
        }
    }
    // And thrown up again by the water of the pools, then as now.
    let up = vec3<f32>(sun.x, -sun.y, sun.z);
    let from_water = dot(n, up);
    if (p.y > water && from_water > 0.0) {
        let q = vec3<f32>(p.x, water, p.z) + vec3<f32>(sun.x, 0.0, sun.z) * ((p.y - water) / sun.y);
        var pool = 0.0;
        for (var i = 6; i < 9; i++) { pool = max(pool, inside(q.xz, model.custom[i], 0.12)); }
        if (pool > 0.0) {
            let net = max(caustic(q.xz * 1.6, t * 1.5, 1.0) - 0.55, 0.0);
            add += albedo * net * from_water * pool * (0.25 + 0.75 * sunlit(q, sun)) * mix(1.25, 1.35, today);
        }
    }

    if (today < 0.5) {
        // 1988: clean white tiles hand the sun on to each other, so nothing in here is really dark.
        add += albedo * vec3<f32>(0.115, 0.112, 0.100) * (1.0 - 0.8 * facing * reach);
        // Lamps are alight on the walls, and feet have just come out of the water.
        for (var i = 0; i < LAMP_COUNT; i++) {
            let way = LAMPS[i].xyz - p;
            let d2 = dot(way, way);
            if (d2 < 9.0) {
                let warm = max(dot(n, way) / sqrt(d2), 0.0) / (d2 + 0.03) * (1.0 - d2 / 9.0);
                add += albedo * vec3<f32>(1.0, 0.70, 0.36) * warm * 0.42;
            }
        }
        if (kind == DECK && n.y > 0.9) {
            var wet = 0.0;
            for (var i = 0; i < FEET_COUNT; i++) { wet = max(wet, feet(p.xz, FEET[i].xy, FEET[i].zw, f32(i) * 2.1)); }
            // Water slopped over the edge by the steps.
            for (var i = 0; i < SLOP_COUNT; i++) {
                let s = SLOPS[i];
                let field = 1.0 - length((p.xz - s.xy) / s.zw) + (layers(p.xz * 3.1) - 0.5) * 0.9;
                wet = max(wet, smoothstep(0.12, 0.20, field));
            }
            if (wet > 0.0) {
                let w = vec2<f32>(noise(p.xz * 9.0 + t * 0.4), noise(p.xz * 9.0 - t * 0.37 + 4.0)) - 0.5;
                let m = normalize(vec3<f32>(w.x * 0.05, 1.0, w.y * 0.05));
                let fresnel = 0.03 + 0.97 * pow(1.0 - max(dot(m, eye), 0.0), 4.0);
                dirt = coat(dirt, vec3<f32>(0.0), wet * 0.36);
                add += mirrored(p, reflect(-eye, m), 0.0) * fresnel * wet;
            }
        }
        let a = max(dirt.a, 0.004);
        return vec4<f32>((dirt.rgb + add * model.custom[1].rgb * model.custom[0].w * (1.0 - dirt.a)) / a, a);
    }

    // Today.
    var size = 0.15;
    if (kind == DECK) { size = 0.10; } else if (kind == SMALL) { size = 0.05; }
    var grid = vec2<f32>(size);
    var cell_at = in.uv;
    if (kind == DADO) {
        grid = vec2<f32>(0.15, 0.075);
        cell_at.x += 0.075 * (floor(in.uv.y / 0.075) - 2.0 * floor(in.uv.y / 0.15));
    }
    let cell = floor(cell_at / grid);
    let joint = (0.5 - abs(fract(cell_at / grid) - 0.5)) * grid;
    let edge = min(joint.x, joint.y);
    let own = hash(cell + 31.0);
    let own2 = hash(cell + 77.0);
    let seed = f32(room) * 13.0 + code * 5.3;
    let big = layers(at * 0.62 + seed);
    let mid = layers(at * 2.7 + seed * 1.7);
    let fine = layers(at * 11.0 + seed);
    let grain = noise(at * 64.0 + seed);
    // Too far away to make out, the joints are only a tone.
    let joints = (1.0 - smoothstep(0.0016, 0.0042 + px, edge)) * min(1.0, 0.0045 / px);

    // Every tile has aged in its own way.
    if (kind != DADO) { dirt = coat(dirt, YELLOW, 0.24 * smoothstep(0.55, 1.0, own) * (0.5 + big)); }
    dirt = coat(dirt, GRIME, 0.10 * own2 * own2 + 0.05 * smoothstep(0.4, 0.7, fine));
    dirt = coat(dirt, GRIME * 0.7, joints * (0.30 + 0.55 * mid));
    // Some have cracked across, and the dirt has got in.
    if (own2 > 0.90 && kind != SMALL) {
        let turn = 6.2831 * own;
        let f = (fract(cell_at / grid) - 0.5) * grid;
        let line = dot(f, vec2<f32>(cos(turn), sin(turn))) + (own - 0.5) * 0.05 + (noise(at * 55.0) - 0.5) * 0.012;
        dirt = coat(dirt, GRIME * 0.5, (1.0 - smoothstep(0.0004, 0.0011 + px, abs(line))) * min(1.0, 0.0018 / px) * 0.85);
    }

    if (!flat_) {
        let foot = p.y;
        var top_ = high;
        if (room == 1 && abs(n.z) > 0.6 && abs(p.x) < VAULT.x) {
            top_ = VAULT.w + sqrt(max(VAULT.z * VAULT.z - p.x * p.x, 0.0));
        }
        let head = max(top_ - p.y, 0.0);
        var corner = to_z;
        if (abs(n.z) > 0.6) { corner = to_x; }
        corner = max(corner, 0.0);
        // Damp that has come and gone: each time it left a brown edge.
        // No wall has fared like the next: one has been soaked, one rained down, one gone mouldy.
        let fared = vec3<f32>(hash(vec2<f32>(code, 3.0)), hash(vec2<f32>(code, 17.0)), hash(vec2<f32>(code, 29.0)));
        let damp = big + 0.30 * exp(-head / 0.7) + 0.16 * exp(-corner / 0.4) + 0.14 * exp(-foot / 0.5) + 0.26 * (fared.x - 0.5);
        let rings = abs(fract(damp * 7.0 + 0.6 * mid) - 0.5) * 2.0;
        let soaked = smoothstep(0.58, 0.80, damp);
        dirt = coat(dirt, YELLOW * 0.8, soaked * 0.34 * (0.6 + 0.6 * fine));
        dirt = coat(dirt, vec3<f32>(0.24, 0.17, 0.085), smoothstep(0.50, 0.60, damp) * smoothstep(0.86, 1.0, rings) * 0.34 * (0.3 + mid));
        // Drips from the top, thin ones and broad ones.
        let column = at.x + 0.02 * noise(vec2<f32>(at.x * 3.0, at.y * 2.0));
        let drips = smoothstep(0.58, 0.88, noise(vec2<f32>(column * 13.0, at.y * 0.30 + seed)))
            * (0.45 + 0.55 * noise(vec2<f32>(column * 47.0, at.y * 0.8)));
        let where_ = smoothstep(0.36, 0.66, noise(vec2<f32>(at.x * 0.9, seed)));
        dirt = coat(dirt, GRIME, drips * where_ * (0.16 + 0.5 * exp(-head / mix(0.5, 2.0, fared.y))) * mix(0.35, 1.7, fared.y));
        // Lime that has come through the joints and run, on those that were rained down.
        dirt = coat(dirt, LIME, smoothstep(0.66, 0.90, noise(vec2<f32>(column * 8.0, at.y * 0.22 + 9.0))) * smoothstep(0.55, 0.95, fared.y) * 0.46 * exp(-head / 1.6));
        if (kind == DADO) {
            // The green bricks show the lime, not the dirt.
            let bloom = smoothstep(0.46, 0.80, mid * 0.62 + 0.42 * exp(-foot / 0.38) + 0.16 * noise(vec2<f32>(column * 26.0, at.y * 1.4)));
            dirt = coat(dirt, LIME * 0.72, bloom * (0.34 + 0.30 * fine));
            dirt = coat(dirt, MOULD, smoothstep(0.5, 0.95, fine * 0.7 + 0.62 * exp(-foot / 0.16)) * 0.75);
        }
        // Mould in the corners and under the ceiling, in spots that run together.
        let spots = fine * 0.75 + 0.52 * exp(-head / 0.24) + 0.30 * exp(-corner / 0.16) + 0.22 * soaked;
        dirt = coat(dirt, MOULD, smoothstep(0.62, 1.04, spots + 0.22 * (grain - 0.5) + 0.30 * (fared.z - 0.5)) * 0.74);
        // The first room has stood under water once, as high as a knee, and kept its line.
        if (room == 0) {
            let line = p.y - 0.46 - 0.018 * noise(vec2<f32>(at.x * 2.0, 5.0));
            dirt = coat(dirt, GRIME * 0.9, smoothstep(0.01, -0.015, line) * 0.30 * (0.5 + mid) + smoothstep(0.03, 0.0, abs(line)) * (0.25 + 0.45 * fine));
        }
        // Where the deck was swabbed against it.
        dirt = coat(dirt, GRIME * 0.8, (0.62 * exp(-foot / 0.055) + 0.24 * exp(-foot / 0.22)) * (0.5 + mid));
        if (kind == SMALL) {
            dirt = coat(dirt, ALGAE, smoothstep(0.52, 0.9, mid * 0.8 + 0.5 * exp(-foot / 0.30)) * 0.62);
            dirt = coat(dirt, LIME * 0.8, smoothstep(0.60, 0.78, noise(vec2<f32>(column * 19.0, at.y * 0.55 + 3.0))) * smoothstep(0.45, 0.7, big) * 0.36);
        }
        // Rust below everything that is bolted to the wall.
        for (var i = 0; i < RUN_COUNT; i++) {
            let r = RUNS[i];
            if (r.x != code) { continue; }
            let down = r.z - p.y;
            let dx = at.x - r.y + 0.016 * (noise(vec2<f32>(p.y * 7.0, f32(i))) - 0.5);
            if (down < -0.01 || abs(dx) > r.w) { continue; }
            let long = 0.55 + 1.3 * hash(vec2<f32>(f32(i), 4.0));
            let finger = smoothstep(0.30, 0.78, noise(vec2<f32>(dx * 85.0, f32(i) * 7.0 + p.y * 0.5)));
            let k = smoothstep(r.w, r.w * 0.2, abs(dx) * (1.0 + 0.9 * down / long)) * exp(-2.1 * down / long) * smoothstep(-0.01, 0.02, down);
            dirt = coat(dirt, mix(RUST, RUST * 0.45, fine), k * (0.25 + 0.75 * finger) * 0.92);
            dirt = coat(dirt, LIME, k * smoothstep(0.62, 0.86, noise(vec2<f32>(dx * 120.0, f32(i) * 3.0))) * 0.5);
        }
    } else if (n.y < 0.0) {
        // The ceiling: stains that have spread out from the joints, and mould.
        let edge_ = min(max(to_x, 0.0), max(to_z, 0.0));
        let damp = big + 0.26 * exp(-edge_ / 0.5);
        let rings = abs(fract(damp * 9.0 + 0.5 * mid) - 0.5) * 2.0;
        dirt = coat(dirt, YELLOW * 0.75, smoothstep(0.50, 0.74, damp) * 0.42 * (0.5 + fine));
        dirt = coat(dirt, vec3<f32>(0.22, 0.15, 0.075), smoothstep(0.46, 0.56, damp) * smoothstep(0.84, 1.0, rings) * 0.42);
        dirt = coat(dirt, MOULD, smoothstep(0.62, 1.02, 0.2 * (grain - 0.5) + fine * 0.8 + 0.46 * exp(-edge_ / 0.18) + 0.18 * smoothstep(0.6, 0.8, damp)) * 0.66);
    } else {
        // The deck: grey where feet no longer go, black along the walls and round the coping.
        let wall = min(max(to_x, 0.0), max(to_z, 0.0));
        var lip = 9.0;
        for (var i = 6; i < 9; i++) {
            let r = model.custom[i];
            let q = max(max(r.x - p.x, p.x - r.y), max(r.z - p.z, p.z - r.w)) - 0.3;
            lip = min(lip, abs(q));
        }
        dirt = coat(dirt, GRIME, 0.10 + 0.22 * smoothstep(0.42, 0.72, big) + 0.10 * mid);
        dirt = coat(dirt, GRIME * 0.75, (0.60 * exp(-wall / 0.07) + 0.34 * exp(-wall / 0.4)) * (0.45 + mid));
        dirt = coat(dirt, GRIME * 0.8, (0.44 * exp(-lip / 0.035) + 0.18 * exp(-lip / 0.25)) * (0.4 + mid));
        // Puddles that dried up, leaving lime at their edge each time.
        let dried = layers(at * 0.9 + 40.0);
        let rings = abs(fract(dried * 8.0 + 0.35 * mid) - 0.5) * 2.0;
        dirt = coat(dirt, LIME * 0.9, smoothstep(0.46, 0.66, dried) * smoothstep(0.45, 1.0, rings) * 0.15 * (0.4 + fine));
        dirt = coat(dirt, ALGAE * 0.8, smoothstep(0.60, 0.86, fine * 0.62 + 0.5 * exp(-wall / 0.20) + 0.22 * smoothstep(0.5, 0.7, big)) * 0.62);
        for (var i = 0; i < MARK_COUNT; i++) {
            let m = MARKS[i];
            let d = distance(p.xz, m.xy) - m.z;
            if (d < 0.06) {
                let ring = smoothstep(0.016, 0.004, abs(d)) * (0.35 + 0.65 * noise(at * 23.0)) + 0.16 * smoothstep(0.03, -0.02, d);
                dirt = coat(dirt, RUST * 0.8, ring * m.w);
            }
        }
        // Standing water, with what it mirrors.
        for (var i = 0; i < PUDDLE_COUNT; i++) {
            let s = PUDDLES[i];
            let d = length((p.xz - s.xy) / s.zw);
            if (d > 1.6) { continue; }
            let field = 1.0 - d + (layers(p.xz * 1.9 + 8.0) - 0.5) * 1.1 + (fine - 0.5) * 0.12;
            let lies = smoothstep(0.10, 0.14, field);
            let damp = smoothstep(-0.10, 0.08, field);
            if (damp <= 0.0) { continue; }
            dirt = coat(dirt, GRIME * 0.4, damp * 0.42 + lies * 0.10);
            dirt = coat(dirt, ALGAE * 0.5, lies * 0.22 * mid);
            let w = vec2<f32>(noise(p.xz * 4.0 + t * 0.25), noise(p.xz * 4.0 - t * 0.21 + 4.0)) - 0.5;
            let m = normalize(vec3<f32>(w.x * 0.022, 1.0, w.y * 0.022));
            let fresnel = (0.035 + 0.965 * pow(1.0 - max(dot(m, eye), 0.0), 3.8)) * lies;
            add = add * (1.0 - 0.7 * lies) + mirrored(p, reflect(-eye, m), 1.0) * fresnel / max(model.custom[0].w, 0.01);
        }
    }

    if (kind != DADO) {
        for (var i = 0; i < TRACES_COUNT; i++) {
            if (TRACES[i].x == code) { dirt = under_plate(dirt, at, TRACES[i], albedo, flat_, px); }
        }
    }

    // Round the diving board the wall gives like water: its tiles bend with the rings.
    if (code == 6.0 && model.custom[10].y < BOARD.z) {
        let q = at - BOARD.xy;
        let s = shaken(q, model.custom[10].y);
        if (abs(s) > 0.002) {
            let way = normalize(q + vec2<f32>(1e-4, 0.0));
            let scale = model.custom[1].w;
            let level = max(log2(px * scale * f32(textureDimensions(tex0).x)), 0.0);
            let bent = textureSampleLevel(tex0, tex_sampler, (in.uv + way * s * 0.055) * scale, level).rgb;
            // Lit from the vault overhead, a little from the left.
            let shade = dot(way, normalize(vec2<f32>(-0.35, 1.0))) * s;
            dirt = coat(dirt, bent * (1.0 + 1.5 * shade), smoothstep(0.0, 0.12, abs(s)));
            add += vec3<f32>(0.75, 0.85, 0.78) * pow(max(shade, 0.0), 2.0) * 0.55;
        }
    }

    // And round the ducks that have left the mosaic.
    if (code == 2.0) {
        let w = wake(at);
        let steep = length(w.slope);
        if (steep > 0.004) {
            let scale = model.custom[1].w;
            let level = max(log2(px * scale * f32(textureDimensions(tex0).x)), 0.0);
            let bent = textureSampleLevel(tex0, tex_sampler, (in.uv + vec2<f32>(w.slope.x, w.slope.y) * 0.052) * scale, level).rgb;
            let shade = dot(w.slope, normalize(vec2<f32>(-0.30, 1.0)));
            dirt = coat(dirt, bent * clamp(1.0 + 1.15 * shade, 0.45, 1.9), smoothstep(0.004, 0.07, steep));
            add += vec3<f32>(0.60, 0.72, 0.66) * pow(max(shade, 0.0), 2.0) * 0.45;
        }
        dirt = coat(dirt, vec3<f32>(0.0), w.dark);
    }

    // Tiles that are gone, with the bed they were in.
    // Read a little into the room: the probes behind a wall are dark.
    let light = relic_probe_light(p + n * 0.75, n);
    let beam = vec3<f32>(1.97, 1.86, 1.80);
    var colour = dirt.rgb * (light + beam * facing * reach);
    var a = dirt.a;
    if (kind != DADO) {
        let view = vec3<f32>(dot(eye, e1), dot(eye, e2), dot(eye, n));
        let ray = vec3<f32>(dot(sun, e1), dot(sun, e2), dot(sun, n));
        for (var i = 0; i < GONE_COUNT; i++) {
            let c = GONE[i];
            if (c.x != code || distance(at, c.yz) > c.w * SPREAD + size * 1.6) { continue; }
            let b = bed(at, view, ray, c, size, px);
            // The probes next to the way in are dark; the tiles round the hole are not.
            var here = max(light * 1.2, FLOOR_LIGHT[room] * vec3<f32>(1.0, 1.03, 0.96));
            // And they miss a lamp on the same wall.
            for (var j = 0; j < LIT_COUNT; j++) {
                let off = distance(LIT[j].xyz, p);
                here += vec3<f32>(1.0, 0.62, 0.30) * (0.55 / (0.35 + off * off));
            }
            if (b.there) {
                let net = caustic(top, t * 0.8, 1.0);
                colour = b.colour * (here * b.shade + beam * facing * reach * b.sun * (0.6 + 0.4 * net));
                a = 1.0;
                add = vec3<f32>(0.0);
            } else {
                // The neighbours are loose, dirty at the edge, and some have lost a corner.
                let k = from_middle(at, c);
                let dark = smoothstep(1.7, 0.9, k) * (0.12 + 0.6 * joints);
                colour = mix(colour, GRIME * 0.8 * (light + beam * facing * reach), dark * (1.0 - a));
                a = a + (1.0 - a) * dark;
                let chip = chipped(at, c, size);
                colour = mix(colour, vec3<f32>(0.36, 0.28, 0.20) * (0.65 + 0.5 * grain) * (here * 0.9 + beam * facing * reach), chip);
                a = mix(a, 1.0, chip);
                add *= 1.0 - chip;
            }
        }
    }
    a = max(a, 0.004);
    return vec4<f32>((colour + add * model.custom[1].rgb * model.custom[0].w * (1.0 - 0.75 * a)) / a, a);
}
