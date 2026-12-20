// What lies on the tiles of the basins and on every moulding. Below the old waterline: scum, lime,
// silt and algae. And once the long pool has been let out: a film of water that runs down, stands
// in puddles round the grate and dries, the top of the walls first.
//
// Uniforms 0 to 8 as in `skin.wgsl`; 9 (1 today or 0 in 1988, 0 a basin or 1 the mouldings);
// 10 (level of the long pool, seconds since the sluice opened or less than none, strength of the
// whirlpool).

// When the falling water passed the height `y`.
fn bared(y: f32) -> f32 {
    let s = clamp((y - LEVELS.x) / (LEVELS.y - LEVELS.x), 0.0, 1.0);
    return (0.5 - sin(asin(clamp(1.0 - 2.0 * s, -1.0, 1.0)) / 3.0)) * LEVELS.z;
}

// How far the water a gulp has thrown up washes over the bottom, metres from the drain, and how
// strong it still is.
fn surge(since: f32) -> vec2<f32> {
    var gulps = GULPS;
    var out = vec2<f32>(0.0);
    for (var i = 0; i < 3; i++) {
        let k = (since - gulps[i].x - 0.18) / 1.5;
        if (k <= 0.0 || k >= 1.0) { continue; }
        let wide = (0.50 + 0.90 * gulps[i].z) * sin(3.1416 * pow(k, 0.55));
        if (wide > out.x) { out = vec2<f32>(wide, 1.0 - k); }
    }
    return out;
}

// What a puddle on the bottom mirrors: the sides of the pool, the lit mouth in one of them, and over
// the edge the hall.
fn round_about(p: vec3<f32>, d: vec3<f32>, today: f32) -> vec3<f32> {
    let hall = mirrored(p, d, today);
    let r = model.custom[6];
    let x = select(d.x, 1e-4, abs(d.x) < 1e-4);
    let z = select(d.z, 1e-4, abs(d.z) < 1e-4);
    let to_x = (select(r.x, r.y, x > 0.0) - p.x) / x;
    let to_z = (select(r.z, r.w, z > 0.0) - p.z) / z;
    let far = max(min(to_x, to_z), 0.0);
    let h = p + d * far;
    let over = smoothstep(-0.16, -0.02, h.y);
    if (over >= 1.0) { return hall; }
    let n = select(vec3<f32>(-sign(x), 0.0, 0.0), vec3<f32>(0.0, 0.0, -sign(z)), to_z < to_x);
    let along = select(h.z, h.x, to_z < to_x);
    let tile = mix(vec3<f32>(0.15, 0.33, 0.29), vec3<f32>(0.26, 0.45, 0.39), noise(vec2<f32>(along, h.y) * 7.0));
    let lit = vec3<f32>(h.x, max(h.y, -1.9), h.z) + n * 0.35;
    let sun = normalize(model.custom[0].xyz);
    var wall = tile * (relic_probe_light(lit, n) + vec3<f32>(1.97, 1.86, 1.80) * max(dot(n, sun), 0.0) * sunlit(h + n * 0.02, sun));
    wall *= 1.0 - 0.75 * smoothstep(-0.50, -0.44, h.y);
    if (to_z < to_x && z < 0.0) {
        let off = length(h.xy - vec2<f32>(0.0, -1.5));
        // The lip, the tube lit from above behind it, and the dark where it bends away.
        let in_ = mix(vec3<f32>(0.010, 0.008, 0.004), vec3<f32>(0.165, 0.125, 0.052) * (0.55 + 0.45 * smoothstep(-2.2, -0.9, h.y)), smoothstep(0.34, 0.80, off));
        wall = mix(wall, in_, smoothstep(0.93, 0.80, off));
    }
    return mix(wall, hall, over);
}

// What lies on it and the light thrown on that.
fn laid(in: VertOut) -> vec4<f32> {
    let t = scene.time.x;
    let sun = normalize(model.custom[0].xyz);
    let n = normalize(in.world_normal);
    let p = in.world_pos;
    let today = model.custom[9].x;
    let level = model.custom[10].x;
    let since = model.custom[10].y;
    let eye = normalize(scene.camera_pos.xyz - p);
    let px = max(length(fwidth(p)), 0.0003);
    let up = n.y > 0.7;
    var at = p.xz;
    if (!up) { at = select(p.xy, p.zy, abs(n.x) > 0.6); }
    let long = p.z < 3.0 && p.z > -10.2;
    let grain = layers(at * 9.0);
    let mid = layers(at * 2.3 + 3.0);
    let big = layers(at * 0.7 + 9.0);
    var dirt = vec4<f32>(0.0);
    var add = vec3<f32>(0.0);
    let reach = sunlit(p, sun);
    let facing = max(dot(n, sun), 0.0);

    if (model.custom[9].y > 0.5) {
        if (today < 0.5) { return vec4<f32>(0.0); }
        // Mouldings: grey on top, black in the hollows, lime where water has run over the edge.
        let below = smoothstep(0.02, -0.16, p.y) * step(-0.5, p.y);
        dirt = coat(dirt, GRIME, 0.10 + 0.40 * smoothstep(0.40, 0.75, mid) * (0.4 + grain));
        dirt = coat(dirt, GRIME * 0.6, smoothstep(0.55, 0.9, grain * 0.7 + 0.3 * mid) * 0.46);
        dirt = coat(dirt, MOULD, smoothstep(0.5, -0.3, n.y) * 0.34 * (0.3 + mid));
        dirt = coat(dirt, ALGAE * 0.8, below * smoothstep(0.25, 0.75, mid + 0.2 * grain) * 0.72);
        let drip = smoothstep(0.56, 0.84, noise(vec2<f32>((p.x + p.z) * 15.0, 2.0 + p.y * 1.4)));
        dirt = coat(dirt, LIME, drip * smoothstep(0.9, 0.2, n.y) * 0.46);
        dirt = coat(dirt, RUST, drip * smoothstep(0.66, 0.8, noise(vec2<f32>((p.x - p.z) * 2.1, 8.0))) * 0.5);
        let light = relic_probe_light(p + n * 0.3, n) + vec3<f32>(1.97, 1.86, 1.80) * facing * reach;
        let net = max(caustic(p.xz + sun.xz * ((9.0 - p.y) / sun.y), t * 0.8, 1.0) - 0.8, 0.0);
        add = vec3<f32>(0.62, 0.72, 0.64) * net * facing * reach * 1.4;
        dirt = vec4<f32>(dirt.rgb * light, dirt.a);
        let dry = since - bared(p.y);
        if (long && since > 0.0 && dry > 0.0 && p.y < -0.12 && p.y > -0.5) {
            // The gutter: what was in it stays behind in puddles, and its lip drips for a while.
            let run = select(p.z, p.x, abs(p.z + 3.6) > 5.9);
            let flat_ = smoothstep(0.6, 0.9, n.y);
            let keeps = layers(vec2<f32>(run * 0.9, 4.0)) + 0.10 * noise(at * 14.0) - 0.06 * smoothstep(30.0, 240.0, dry);
            let pool = smoothstep(0.40, 0.425, keeps) * flat_;
            let damp = (1.0 - smoothstep(20.0, 90.0, dry + 50.0 * mid)) * (1.0 - pool);
            dirt = coat(dirt, light * vec3<f32>(0.012, 0.030, 0.024), 0.62 * damp + 0.74 * pool);
            let w = vec2<f32>(noise(p.xz * 9.0 + t * 0.7), noise(p.xz * 9.0 - t * 0.6 + 4.0)) - 0.5;
            let m = normalize(n + vec3<f32>(w.x, 0.0, w.y) * (0.05 + 0.15 * exp(-dry / 5.0)));
            let back = reflect(-eye, m);
            let fresnel = 0.16 + 0.84 * pow(1.0 - max(dot(m, eye), 0.0), 2.4);
            add += mirrored(p, vec3<f32>(back.x, abs(back.y), back.z), today) * fresnel * max(pool * 1.6, damp * 0.35);
            let drop = smoothstep(0.62, 0.9, noise(vec2<f32>(run * 31.0, p.y * 9.0 + t * 2.2))) * (1.0 - flat_) * exp(-dry / 16.0);
            add += light * drop * 0.35;
        }
        let a = max(dirt.a, 0.004);
        return vec4<f32>((dirt.rgb + add * (1.0 - min(dirt.a, 0.5))) / a, a);
    }

    // The corners of the basin: what the water put down there stays.
    let line = -0.235;
    let under = line - p.y;
    var edge = 9.0;
    for (var i = 6; i < 9; i++) {
        let r = model.custom[i];
        if (p.z > r.z - 0.1 && p.z < r.w + 0.1) { edge = min(min(p.x - r.x, r.y - p.x), min(p.z - r.z, r.w - p.z)); }
    }
    var floor_ = -1.14;
    if (p.z < -12.0) { floor_ = -0.84; }
    if (long) { floor_ = BED.x + (BED.y - BED.x) * clamp((BED.z - p.z) / (BED.z - BED.w), 0.0, 1.0); }
    let above = max(p.y - floor_, 0.0);
    if (today > 0.5) {
        let joint = 0.025 - abs(fract(in.uv / 0.05) - 0.5) * 0.05;
        let joints = (1.0 - smoothstep(0.0012, 0.0034 + px, min(joint.x, joint.y))) * min(1.0, 0.004 / px);
        dirt = coat(dirt, GRIME, joints * (0.20 + 0.5 * mid));
        if (up) {
            let silt = smoothstep(0.35, 0.75, big * 0.8 + 0.34 * exp(-max(edge, 0.0) / 0.35));
            dirt = coat(dirt, vec3<f32>(0.17, 0.155, 0.095), silt * (0.18 + 0.34 * grain) * smoothstep(-0.9, -1.9, p.y + 0.3 * mid));
            dirt = coat(dirt, ALGAE, smoothstep(0.45, 0.95, 0.75 * mid + 0.6 * exp(-max(edge, 0.0) / 0.16)) * 0.66);
        } else {
            // Scum at the waterline, and fainter lines where the water once stood lower.
            let wave = 0.012 * (noise(vec2<f32>(at.x * 5.0, 1.0)) - 0.5);
            let here = under + wave;
            dirt = coat(dirt, vec3<f32>(0.13, 0.115, 0.055), exp(-pow((here - 0.085) / 0.055, 2.0)) * (0.62 + 0.36 * grain));
            dirt = coat(dirt, LIME * 0.9, exp(-pow((here - 0.150) / 0.012, 2.0)) * 0.75);
            for (var i = 0; i < 3; i++) {
                let low = 0.27 + 0.31 * f32(i) + 0.07 * f32(i * i);
                let off = here - low;
                dirt = coat(dirt, vec3<f32>(0.20, 0.175, 0.095), (exp(-pow(off / 0.011, 2.0)) * 0.80 + 0.20 * smoothstep(0.0, 0.01, off) * exp(-off / 0.10)) * (0.4 + mid));
            }
            let drip = smoothstep(0.60, 0.88, noise(vec2<f32>(at.x * 17.0, p.y * 0.8)));
            dirt = coat(dirt, LIME * 0.85, drip * smoothstep(0.42, 0.66, noise(vec2<f32>(at.x * 1.1, 5.0))) * exp(-max(under, 0.0) / 0.8) * 0.38);
            dirt = coat(dirt, ALGAE, smoothstep(0.48, 0.98, 0.72 * mid + 0.62 * exp(-above / 0.22) + 0.16 * grain) * 0.72);
        }
    }
    let light = relic_probe_light(p + n * 0.35, n) + vec3<f32>(1.97, 1.86, 1.80) * facing * reach;
    dirt = vec4<f32>(dirt.rgb * light, dirt.a);

    // The pool is out: what is left runs down, lies about and dries.
    if (long && since > 0.0 && p.y <= level) {
        // Still under water, and as dark as it will be when that has gone.
        let soon = exp(-(level - p.y) / select(0.10, 0.22, up));
        dirt = coat(dirt, light * vec3<f32>(0.012, 0.030, 0.024), (select(0.40, 0.52, up) + select(0.28, 0.18, up) * soon) * smoothstep(0.0, 5.0, since));
    }
    if (long && since > 0.0 && p.y > level && under > -0.02) {
        let dry = since - bared(p.y);
        if (dry > 0.0) {
            // Walls dry in a minute and a half, from the top; the bottom in three or so.
            let spare = layers(at * 1.6 + 21.0);
            var lasts = 34.0 + 46.0 * clamp(under / 2.2, 0.0, 1.0) + 62.0 * (spare - 0.35);
            if (up) { lasts = 110.0 + 260.0 * (spare - 0.3) + 60.0 * smoothstep(-1.4, -2.4, p.y); }
            let wet = 1.0 - smoothstep(lasts * 0.72, lasts, dry);
            var m = n;
            var pool = 0.0;
            var rim = 0.0;
            var film = wet * 0.80;
            // Just bared: dark and streaming. It runs off in tongues, some long after the rest.
            var fresh = 0.0;
            // What the water has only just left does not shine at once: it has to run smooth first.
            let settles = select(1.0, smoothstep(0.0, 1.6, dry), up);
            if (up) {
                // The water lies evenly over the fold where the slope ends.
                let fold = (BED.x - BED.y) / (BED.z - BED.w);
                m = normalize(vec3<f32>(0.0, 1.0, -fold * smoothstep(-0.30, 0.45, p.z - BED.w + 0.5 * (mid - 0.5))));
                let d = distance(p.xz, DRAIN.xz);
                let late = 5.0 + 9.0 * spare + 4.0 * exp(-d * d / 4.0);
                fresh = 1.0 - smoothstep(late * 0.15, late, dry);
                // What runs down the slope goes in waves, each with a crest that catches the light.
                let slope_ = smoothstep(BED.w - 0.3, BED.w + 0.5, p.z);
                let bent = p.z + 0.30 * noise(vec2<f32>(p.x * 1.3, 3.0)) + 0.10 * noise(vec2<f32>(p.x * 5.0, p.z * 2.0));
                let f = fract(bent * 1.25 + t * 1.15);
                let thin = exp(-dry / 5.5) * slope_ * smoothstep(0.35, 0.75, noise(vec2<f32>(p.x * 4.6, floor(bent * 1.25 + t * 1.15) * 3.7)));
                let wave = smoothstep(0.0, 0.10, f) * exp(-f * 6.0) * thin;
                m = normalize(m + vec3<f32>(0.0, 0.0, -0.22 * wave + 0.10 * thin * (noise(vec2<f32>(p.x * 24.0, p.z * 5.0 + t * 6.0)) - 0.5)));
                add += light * wave * 0.30;
                // On the bottom it draws together towards the grate.
                let turn = atan2(p.x - DRAIN.x, p.z - DRAIN.z);
                let stray = 1.3 * layers(p.xz * 2.3 + 4.0);
                let draws = noise(vec2<f32>(turn * 6.0 + 2.2 * stray, d * 3.1 + stray + t * 1.9)) * (1.0 - slope_) * exp(-dry / 6.0) * smoothstep(2.6, 0.5, d) * settles;
                m = normalize(m + vec3<f32>(cos(turn), 0.0, -sin(turn)) * (draws - 0.4) * 0.16 * (1.0 - slope_) * exp(-dry / 6.0) * settles);
                add += light * smoothstep(0.62, 0.85, draws) * 0.09;
                // Puddles: round the grate, and where the tiler let the floor sink.
                let flat_ = smoothstep(-2.27, -2.42, p.y);
                let field = (0.62 * exp(-d * d / 1.5) + 0.80 * (layers(p.xz * 1.25 + 2.0) - 0.36) + 0.20 * (noise(p.xz * 5.0) - 0.5)) * flat_
                    - 0.10 * smoothstep(40.0, 260.0, dry);
                pool = smoothstep(0.20, 0.225, field) * settles;
                // Tiles on a slope only stay damp.
                film *= 0.45 + 0.55 * flat_;
                // A gulp washes out over the tiles and runs back, with a ragged edge of froth.
                let wash = surge(since);
                if (wash.x > 0.0) {
                    let off = wash.x + 0.22 * (layers(p.xz * 4.0 + since) - 0.5) - d;
                    let sheet = smoothstep(0.0, 0.03, off);
                    pool = max(pool, sheet);
                    let lace = abs(2.0 * noise(p.xz * 24.0 + t) - 1.0);
                    let froth = exp(-max(off, 0.0) / (0.05 + 0.10 * wash.y)) * sheet * smoothstep(0.75, 0.2, lace) * smoothstep(0.0, 0.35, wash.y);
                    let o = (p.xz - DRAIN.xz) / max(d, 0.05);
                    m = normalize(m + vec3<f32>(o.x, 0.0, o.y) * 0.30 * cos(d * 34.0 - since * 15.0) * sheet * wash.y);
                    dirt = coat(dirt, light * vec3<f32>(0.80, 0.86, 0.80), froth * 0.85);
                }
                // The edge of a puddle is round, and catches the light.
                let soft = 0.010 + px * 0.5;
                rim = exp(-pow((field - 0.222) / soft, 2.0)) * min(1.0, 0.012 / px) * smoothstep(0.50, 0.78, noise(p.xz * 3.3 + 11.0)) * settles;
                // Today the leak runs on, down the slope to the grate.
                if (today > 0.5) {
                    let way = DRAIN.xz - LEAK.xz;
                    let k = clamp(dot(p.xz - LEAK.xz, way) / dot(way, way), 0.0, 1.0);
                    let bend = 0.16 * sin(k * 9.0) * (1.0 - k) * smoothstep(0.0, 0.2, k);
                    let side = dot(p.xz - LEAK.xz, normalize(vec2<f32>(-way.y, way.x))) - bend;
                    let wide = 0.045 + 0.05 * noise(vec2<f32>(k * 14.0, 3.0));
                    let run = smoothstep(wide, wide * 0.6, abs(side)) * step(0.001, k) * step(k, 0.999);
                    let splash = smoothstep(0.42, 0.05, distance(p.xz, LEAK.xz) + 0.16 * (mid - 0.5));
                    pool = max(pool, max(run * 0.55, splash));
                    film = max(film, smoothstep(wide + 0.10, wide, abs(side) + 0.06 * (grain - 0.5)) * step(0.001, k) * 0.9);
                    let flow = noise(vec2<f32>(side * 60.0, k * 60.0 - t * 5.0)) - 0.5;
                    m = normalize(m + vec3<f32>(flow * 0.16 * run, 0.0, flow * 0.10 * run));
                    let r = distance(p.xz, LEAK.xz);
                    let beat = cos(r * 70.0 - t * 26.0) * exp(-r * 9.0) * 0.22;
                    m = normalize(m + vec3<f32>(p.x - LEAK.x, 0.0, p.z - LEAK.z) / max(r, 0.01) * beat);
                    add += light * smoothstep(0.05, 0.0, r - 0.03 * noise(vec2<f32>(atan2(p.x - LEAK.x, p.z - LEAK.z) * 4.0, t * 11.0))) * 0.5;
                }
                let w = vec2<f32>(noise(p.xz * 5.0 + t * 0.5), noise(p.xz * 5.0 - t * 0.44 + 4.0)) - 0.5;
                let lively = 0.012 + 0.11 * exp(-max(dry, 0.0) / 6.0);
                m = normalize(m + vec3<f32>(w.x, 0.0, w.y) * lively);
            } else {
                // The band behind the water: its upper edge hangs in tongues where a seam still runs.
                let tongue = noise(vec2<f32>(at.x * 6.5, 2.0)) * 0.6 + noise(vec2<f32>(at.x * 19.0, 6.0 + p.y * 0.7)) * 0.4;
                let late = 3.0 + 8.5 * tongue * tongue + 6.5 * (0.65 * mid + 0.35 * grain);
                fresh = 1.0 - smoothstep(late * 0.52, late, dry);
                // Threads of water still on their way down.
                let col = at.x + 0.012 * noise(vec2<f32>(at.x * 4.0, p.y * 6.0));
                let thread = smoothstep(0.50, 0.80, noise(vec2<f32>(col * 42.0, p.y * 1.5 + t * 0.9)) * 0.65 + 0.35 * noise(vec2<f32>(col * 11.0, 2.0)));
                let runs = thread * exp(-dry / 26.0);
                film = max(film, runs * 0.9);
                let bump = noise(vec2<f32>(col * 42.0 + 0.4, p.y * 1.5 + t * 0.9)) - noise(vec2<f32>(col * 42.0 - 0.4, p.y * 1.5 + t * 0.9));
                let side = select(vec3<f32>(1.0, 0.0, 0.0), vec3<f32>(0.0, 0.0, 1.0), abs(n.x) > 0.6);
                m = normalize(m + side * bump * (0.10 * exp(-dry / 26.0) + 0.13 * fresh));
                // And the sheet itself, sliding after the level, with a bright hem at the water.
                let slides = noise(vec2<f32>(at.x * 8.0, p.y * 2.6 + t * 2.4));
                add += light * fresh * smoothstep(0.60, 0.86, slides * 0.6 + 0.4 * noise(vec2<f32>(col * 42.0, p.y * 3.0 + t * 3.1))) * 0.11;
                let hem = p.y - level;
                add += light * exp(-hem * hem / 0.0005) * 0.35 * smoothstep(0.5, 2.0, since);
            }
            let cover = max(film, pool);
            // Wet tiles are darker, their joints most; those the water has only just left, most of all.
            dirt = coat(dirt, light * vec3<f32>(0.012, 0.030, 0.024), max(cover * select(0.46, 0.50, up), fresh * select(0.80, 0.70, up)) + pool * 0.34 * (1.0 - fresh));
            let away = max(dot(m, eye), 0.0);
            // Water on white tiles is seen by what it mirrors, so a little more of it than there is.
            let fresnel = 0.17 + 0.83 * pow(1.0 - away, 2.3);
            let back = reflect(-eye, m);
            var image = round_about(p, vec3<f32>(back.x, abs(back.y), back.z), today);
            // A film is not a mirror: the lamps in it are no more than a sheen.
            if (pool < 0.5) { image = min(image, vec3<f32>(0.20, 0.24, 0.22) + light * 0.5); }
            add += image * fresnel * max(max(pool * 1.40, film * select(0.40, 0.16, up)), fresh * select(0.46, 0.42, up)) * settles;
            add += light * rim * 0.13;
            let glint = pow(max(dot(back, sun), 0.0), 220.0) * 6.0 + pow(max(dot(back, sun), 0.0), 18.0) * 0.45;
            add += vec3<f32>(1.0, 0.97, 0.88) * glint * reach * max(max(pool, film * 0.6), fresh);
            // Foam left where the whirl was.
            if (up) {
                let d = distance(p.xz, DRAIN.xz);
                let suds = smoothstep(0.50, 0.72, layers(p.xz * 7.0 + 5.0)) * smoothstep(1.3, 0.35, d) * exp(-dry / 9.0);
                // Bubbles side by side, and the thin walls between them once most have gone.
                let cell = abs(2.0 * noise(p.xz * 46.0) - 1.0) + abs(2.0 * noise(p.xz * 83.0 + 4.0) - 1.0) * 0.5;
                let walls = smoothstep(0.62, 0.10, cell) * min(1.0, 0.008 / px) + 0.22 * smoothstep(0.004, 0.012, px);
                dirt = coat(dirt, light * vec3<f32>(0.74, 0.80, 0.74), suds * clamp(walls, 0.0, 1.0) * 0.62);
            }
        }
    }
    let a = max(dirt.a, 0.004);
    return vec4<f32>((dirt.rgb + add) / a, a);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let film = laid(in);
    let p = in.world_pos;
    let through = water_between(p, model.custom[10].x);
    if (through <= 0.0) { return film; }
    // Through the window of the plant room: the swell's light on the tiles, and over it all the water
    // between, which the pool's surface lays over them for whoever stands above it.
    let sun = normalize(model.custom[0].xyz);
    let n = normalize(in.world_normal);
    let net = max(caustic(p.xz + sun.xz * ((9.0 - p.y) / sun.y), scene.time.x * 0.8, 1.0) - 0.72, 0.0);
    let around = max(caustic(p.xz * 0.8 + n.xz * p.y * 1.7, scene.time.x * 0.7, 1.0) - 0.75, 0.0);
    let add = vec3<f32>(0.30, 0.52, 0.45) * (net * max(dot(n, sun), 0.0) * sunlit(p, sun) * 2.2 + around * 0.16);
    let haze = pool_haze(p, through, model.custom[9].x);
    let a = 1.0 - (1.0 - film.a) * (1.0 - haze.a);
    return vec4<f32>(((film.rgb * film.a + add) * (1.0 - haze.a) + haze.rgb * haze.a) / max(a, 0.004), a);
}
