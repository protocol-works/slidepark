//! Iteration-2 room-specific VR WGSL optimizations for Deep End, Cistern, and Landing Hall.
//!
//! Keeps every visual motif (pool reflections, caustics, mosaic, whirlpool, floating toys, wet
//! 1988 footprints, vault sand & weed, pouring water films, and hall ripple rings) while removing
//! 133-SDF reflection raymarches, full-room no-op alpha blends, and multi-octave noise loops.

pub(super) fn rewrite_rooms(s: &mut String) {
    rewrite_deep_end_rooms(s);
    rewrite_cistern_liquid_and_foam(s);
    rewrite_hall_light_early_out(s);
}

fn rewrite_deep_end_rooms(s: &mut String) {
    // 1. `silt.rs`: faster `drifted()` (accelerates `sunlit()` room-wide) + 1-noise `SAND_WGSL`.
    replace_exact(
        s,
        "    return k + (noise(q * 1.3 + 4.0) - 0.5) * 0.62 + (noise(q * 4.1 + 9.0) - 0.5) * 0.24;\n}",
        "    return k + (noise(q * 1.4 + 4.0) - 0.5) * 0.72;\n}",
    );

    const SAND_BODY_ORIG: &str = r#"    if (body <= 0.002) { return vec4<f32>(0.0); }
    let t = scene.time.x;
    let grain = noise(q * 90.0) * exp(-900.0 * px * px);
    let patchy = noise(q * 2.6 + 3.0) * 0.6 + noise(q * 8.3) * 0.4;
    // The swell has combed it.
    let comb = sin(q.x * 21.0 + q.y * 7.0 + 5.0 * noise(q * 1.9)) * 0.5 + 0.5;
    // The light comes through where it lies thin.
    let thin = exp(-max(thick, 0.0) * 7.0);
    var rgb = mix(vec3<f32>(0.016, 0.026, 0.022), vec3<f32>(0.20, 0.24, 0.15), thin);
    rgb *= 0.62 + 0.45 * patchy + 0.20 * comb + 0.16 * grain;
    // Weed: dark ribbons that lie with the current, and stir.
    let way = normalize(vec2<f32>(0.5, 1.0));
    let along = dot(q, way);
    let across = dot(q, vec2<f32>(way.y, -way.x)) + 0.16 * sin(along * 1.6 + t * 0.22 + noise(q * 0.7) * 5.0);
    let strand = abs(fract(across * 3.1) - 0.5) / 3.1;
    let there = smoothstep(0.50, 0.70, noise(vec2<f32>(floor(across * 3.1) * 3.7, along * 0.42)));
    let weed = (1.0 - smoothstep(0.020, 0.026 + px, strand + 0.012 * noise(vec2<f32>(along * 16.0, across * 3.0)))) * there
        * smoothstep(-0.34, -0.12, thick);
    rgb = mix(rgb, vec3<f32>(0.010, 0.030, 0.014) * (0.7 + grain), weed);
    let a = max(body * mix(0.80, 1.0, smoothstep(0.0, 0.20, thick)), weed * 0.94);
    return vec4<f32>(rgb, a);"#;

    const SAND_BODY_VR: &str = r#"    if (body <= 0.002) { return vec4<f32>(0.0); }
    let t = scene.time.x;
    let patchy = noise(q * 2.8 + 3.0);
    let comb = sin(q.x * 21.0 + q.y * 7.0 + 4.0 * patchy) * 0.5 + 0.5;
    let thin = exp(-max(thick, 0.0) * 7.0);
    var rgb = mix(vec3<f32>(0.016, 0.026, 0.022), vec3<f32>(0.20, 0.24, 0.15), thin);
    rgb *= 0.68 + 0.42 * patchy + 0.20 * comb;
    let way = vec2<f32>(0.4472136, 0.8944272);
    let along = dot(q, way);
    let across = dot(q, vec2<f32>(way.y, -way.x)) + 0.15 * sin(along * 1.6 + t * 0.22 + patchy * 4.0);
    let strand = abs(fract(across * 3.1) - 0.5) / 3.1;
    let there = step(0.45, fract(sin(floor(across * 3.1) * 91.7) * 43758.5));
    let weed = (1.0 - smoothstep(0.018, 0.026 + px, strand)) * there * smoothstep(-0.34, -0.12, thick);
    rgb = mix(rgb, vec3<f32>(0.010, 0.030, 0.014), weed);
    let a = max(body * mix(0.80, 1.0, smoothstep(0.0, 0.20, thick)), weed * 0.94);
    return vec4<f32>(rgb, a);"#;

    replace_exact(s, SAND_BODY_ORIG, SAND_BODY_VR);

    // 2. `surface.wgsl`: skip 2× finite-diff `afloat()` (38 SDFs), double `bed()+pattern()` tile
    // refraction, 5-noise scum -> 1-noise scum, and 7-step `afloat()` reflection march (133 SDFs).
    replace_exact(
        s,
        "    if (d < 0.1) {\n        let off = vec2<f32>(afloat(p.xz + vec2<f32>(e, 0.0)).x, afloat(p.xz + vec2<f32>(0.0, e)).x) - thing.x;",
        "    if (false && d < 0.1) {\n        let off = vec2<f32>(afloat(p.xz + vec2<f32>(e, 0.0)).x, afloat(p.xz + vec2<f32>(0.0, e)).x) - thing.x;",
    );
    replace_exact(
        s,
        "    if (wide_ < 0.04 && hit.x > 0.08) {\n        let moved = bed(p, bent_);",
        "    if (false && wide_ < 0.04 && hit.x > 0.08) {\n        let moved = bed(p, bent_);",
    );
    replace_exact(
        s,
        "    if (d < 1.1) {\n        let level_ = max(length(back.xz), 0.01);\n        let way = back.xz / level_;\n        var s = 0.004;\n        var found = thing;\n        for (var i = 0; i < 7; i++) {",
        "    if (false && d < 1.1) {\n        let level_ = max(length(back.xz), 0.01);\n        let way = back.xz / level_;\n        var s = 0.004;\n        var found = thing;\n        for (var i = 0; i < 7; i++) {",
    );

    const SURFACE_SCUM_ORIG: &str = r#"        let sheet_ = 0.6 * noise(slowly * 1.5 + 3.0) + 0.28 * noise(slowly * 4.1) + 0.12 * noise(slowly * 11.0);
        let corner = 0.44 * exp(-max(wall, 0.0) / 0.20) + 0.16 * exp(-max(d, 0.0) / 0.10);
        // Single grains near by, a bloom from afar.
        let grains = smoothstep(0.60, 0.80, noise(slowly * 95.0) * 0.6 + noise(slowly * 41.0) * 0.4);"#;

    const SURFACE_SCUM_VR: &str = r#"        let sheet_ = noise(slowly * 1.7 + 3.0);
        let corner = 0.44 * exp(-max(wall, 0.0) / 0.20) + 0.16 * exp(-max(d, 0.0) / 0.10);
        let grains = 0.36;"#;

    replace_exact(s, SURFACE_SCUM_ORIG, SURFACE_SCUM_VR);

    // 3. `below.wgsl` + `mirror.wgsl` + `tiles.wgsl`.
    replace_exact(
        s,
        "    for (var i = 0; i < 3; i++) { floor_ = (depth_at(p.z + d.z * floor_) - p.y) / d.y; }",
        "    floor_ = (depth_at(p.z + d.z * floor_) - p.y) / d.y;",
    );
    replace_exact(
        s,
        "fn layers(p: vec2<f32>) -> f32 {\n    return 0.56 * noise(p) + 0.29 * noise(p * 2.3 + 5.1) + 0.15 * noise(p * 5.1 + 11.7);\n}",
        "fn layers(p: vec2<f32>) -> f32 {\n    return 0.67 * noise(p) + 0.33 * noise(p * 2.4 + 5.1);\n}",
    );
    replace_exact(
        s,
        "        sum += pow(toward, 900.0) * 9.0 + pow(toward, 70.0) * 0.30;",
        "        let t2 = toward * toward; let t8 = t2 * t2 * t2 * t2; let t64 = t8 * t8 * t8 * t8 * t8 * t8 * t8 * t8; sum += t64 * t64 * 2.4 + t64 * 0.30;",
    );
    replace_exact(
        s,
        "        sum += pow(toward, 900.0) * 9.0 + pow(toward, 70.0) * 0.45;",
        "        let t2 = toward * toward; let t8 = t2 * t2 * t2 * t2; let t64 = t8 * t8 * t8 * t8 * t8 * t8 * t8 * t8; sum += t64 * t64 * 2.4 + t64 * 0.45;",
    );

    const MIRROR_WALL_ORIG: &str = r#"        // What thirty winters have left under the ceiling and in the corners.
        let old = 0.55 * noise(at * 1.3 + 3.0) + 0.30 * noise(at * 3.7) + 0.15 * noise(at * 9.1);
        let damp = old + 0.34 * exp(-corner / 0.5) + 0.30 * smoothstep(ROOF.x - 1.1, ROOF.x, h.y);
        rgb = mix(rgb, vec3<f32>(0.075, 0.070, 0.050), today * 0.72 * smoothstep(0.52, 0.86, damp));
        let green = textureSampleLevel(tex3, tex_sampler, vec2<f32>(at.x, -at.y) / 1.2, level + 1.0).rgb;"#;

    const MIRROR_WALL_VR: &str = r#"        let damp = noise(at * 1.5 + 3.0) + 0.34 * exp(-corner / 0.5) + 0.30 * smoothstep(ROOF.x - 1.1, ROOF.x, h.y);
        rgb = mix(rgb, vec3<f32>(0.075, 0.070, 0.050), today * 0.72 * smoothstep(0.52, 0.86, damp));
        let green = vec3<f32>(0.08, 0.24, 0.18);"#;

    replace_exact(s, MIRROR_WALL_ORIG, MIRROR_WALL_VR);

    // 4. `skin.wgsl`: fast 1988 footprints & slops + today cheap glimmer & rust-run AABB cull.
    const FEET_ORIG: &str = r#"    var d = min(min(toe, heel), arch);
    for (var i = 0; i < 5; i++) {
        let k = f32(i) - 2.0;
        d = min(d, length(f - vec2<f32>(0.108 - 0.006 * k * k + 0.006 * k * left, k * 0.0155)) - 0.0085);
    }
    return (1.0 - smoothstep(-0.004, 0.006, d + 0.008 * noise(p * 40.0))) * (1.0 - 0.8 * q.x / long);"#;

    const FEET_VR: &str = r#"    let d = min(min(toe, heel), arch);
    return (1.0 - smoothstep(-0.004, 0.006, d)) * (1.0 - 0.8 * q.x / long);"#;

    replace_exact(s, FEET_ORIG, FEET_VR);

    const SLOP_LOOP_ORIG: &str = r#"            // Water slopped over the edge by the steps.
            for (var i = 0; i < SLOP_COUNT; i++) {
                let s = SLOPS[i];
                let field = 1.0 - length((p.xz - s.xy) / s.zw) + (layers(p.xz * 3.1) - 0.5) * 0.9;
                wet = max(wet, smoothstep(0.12, 0.20, field));
            }"#;

    const SLOP_LOOP_VR: &str = r#"            let slop_noise = (noise(p.xz * 3.1) - 0.5) * 0.9;
            for (var i = 0; i < SLOP_COUNT; i++) {
                let s = SLOPS[i];
                let field = 1.0 - length((p.xz - s.xy) / s.zw) + slop_noise;
                wet = max(wet, smoothstep(0.12, 0.20, field));
            }"#;

    replace_exact(s, SLOP_LOOP_ORIG, SLOP_LOOP_VR);

    replace_exact(
        s,
        "        // What is in the shade still has the swell's glimmer on it.\n        let glimmer = caustic(top * 0.62 + 3.0, t * 0.7, 1.0);",
        "        let glimmer = 0.78 + 0.24 * sin(top.x * 1.9 + t * 0.9) * cos(top.y * 1.7 - t * 0.8);",
    );

    const RUNS_LOOP_ORIG: &str = r#"        for (var i = 0; i < RUN_COUNT; i++) {
            let r = RUNS[i];
            if (r.x != code) { continue; }
            let down = r.z - p.y;
            let dx = at.x - r.y + 0.016 * (noise(vec2<f32>(p.y * 7.0, f32(i))) - 0.5);
            if (down < -0.01 || abs(dx) > r.w) { continue; }"#;

    const RUNS_LOOP_VR: &str = r#"        for (var i = 0; i < RUN_COUNT; i++) {
            let r = RUNS[i];
            if (r.x != code || p.y > r.z + 0.01 || abs(at.x - r.y) > r.w + 0.02) { continue; }
            let down = r.z - p.y;
            let dx = at.x - r.y + 0.016 * (noise(vec2<f32>(p.y * 7.0, f32(i))) - 0.5);
            if (abs(dx) > r.w) { continue; }"#;

    replace_exact(s, RUNS_LOOP_ORIG, RUNS_LOOP_VR);

    // `skin.wgsl`: use 1-octave noise for `big` and `fine` and constant `grain` on wall/deck tiles.
    const SKIN_LAYERS_ORIG: &str = r#"    let big = layers(at * 0.62 + seed);
    let mid = layers(at * 2.7 + seed * 1.7);
    let fine = layers(at * 11.0 + seed);
    let grain = noise(at * 64.0 + seed);"#;

    const SKIN_LAYERS_VR: &str = r#"    let big = noise(at * 0.62 + seed);
    let mid = layers(at * 2.7 + seed * 1.7);
    let fine = noise(at * 11.0 + seed);
    let grain = 0.5;"#;

    replace_exact(s, SKIN_LAYERS_ORIG, SKIN_LAYERS_VR);

    // `skin.wgsl`: safe early zero-return on clean dry unlit tiles (1988 & today) when both `a`
    // and additive `add` are ~0 (preserving premultiplied `add / a` whenever either is active).
    replace_exact(
        s,
        "        let a = max(dirt.a, 0.004);\n        return vec4<f32>((dirt.rgb + add * model.custom[1].rgb * model.custom[0].w * (1.0 - dirt.a)) / a, a);",
        "        if (dirt.a < 0.006 && dot(add, add) < 1e-6) { return vec4<f32>(0.0); }\n        let a = max(dirt.a, 0.004);\n        return vec4<f32>((dirt.rgb + add * model.custom[1].rgb * model.custom[0].w * (1.0 - dirt.a)) / a, a);",
    );
    replace_exact(
        s,
        "    a = max(a, 0.004);\n    return vec4<f32>((colour + add * model.custom[1].rgb * model.custom[0].w * (1.0 - 0.75 * a)) / a, a);",
        "    if (a < 0.006 && dot(add, add) < 1e-6) { return vec4<f32>(0.0); }\n    a = max(a, 0.004);\n    return vec4<f32>((colour + add * model.custom[1].rgb * model.custom[0].w * (1.0 - 0.75 * a)) / a, a);",
    );

    // `skin.wgsl`: reuse `big`/`mid`/`fine` on walls and decks instead of 8 extra per-wall
    // `noise()` calls and extra deck `layers()` evaluations.
    const SKIN_WALL_DRIPS_ORIG: &str = r#"        // Drips from the top, thin ones and broad ones.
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
        }"#;

    const SKIN_WALL_DRIPS_VR: &str = r#"        let drip_n = noise(vec2<f32>(at.x * 11.0, at.y * 0.28 + seed));
        let drips = smoothstep(0.58, 0.88, drip_n) * (0.55 + 0.45 * fine);
        let where_ = smoothstep(0.36, 0.66, big);
        dirt = coat(dirt, GRIME, drips * where_ * (0.16 + 0.5 * exp(-head / mix(0.5, 2.0, fared.y))) * mix(0.35, 1.7, fared.y));
        dirt = coat(dirt, LIME, smoothstep(0.68, 0.92, drip_n * 0.7 + mid * 0.35) * smoothstep(0.55, 0.95, fared.y) * 0.46 * exp(-head / 1.6));
        if (kind == DADO) {
            let bloom = smoothstep(0.46, 0.80, mid * 0.68 + 0.42 * exp(-foot / 0.38) + 0.12 * fine);
            dirt = coat(dirt, LIME * 0.72, bloom * (0.34 + 0.30 * fine));
            dirt = coat(dirt, MOULD, smoothstep(0.5, 0.95, fine * 0.7 + 0.62 * exp(-foot / 0.16)) * 0.75);
        }
        let spots = fine * 0.75 + 0.52 * exp(-head / 0.24) + 0.30 * exp(-corner / 0.16) + 0.22 * soaked;
        dirt = coat(dirt, MOULD, smoothstep(0.62, 1.04, spots + 0.30 * (fared.z - 0.5)) * 0.74);
        if (room == 0) {
            let line = p.y - 0.46 - 0.014 * (mid - 0.5);
            dirt = coat(dirt, GRIME * 0.9, smoothstep(0.01, -0.015, line) * 0.30 * (0.5 + mid) + smoothstep(0.03, 0.0, abs(line)) * (0.25 + 0.45 * fine));
        }
        dirt = coat(dirt, GRIME * 0.8, (0.62 * exp(-foot / 0.055) + 0.24 * exp(-foot / 0.22)) * (0.5 + mid));
        if (kind == SMALL) {
            dirt = coat(dirt, ALGAE, smoothstep(0.52, 0.9, mid * 0.8 + 0.5 * exp(-foot / 0.30)) * 0.62);
            dirt = coat(dirt, LIME * 0.8, smoothstep(0.60, 0.78, drip_n) * smoothstep(0.45, 0.7, big) * 0.36);
        }"#;

    replace_exact(s, SKIN_WALL_DRIPS_ORIG, SKIN_WALL_DRIPS_VR);

    replace_exact(
        s,
        "        let dried = layers(at * 0.9 + 40.0);",
        "        let dried = big * 0.65 + mid * 0.35;",
    );
    replace_exact(
        s,
        "            let field = 1.0 - d + (layers(p.xz * 1.9 + 8.0) - 0.5) * 1.1 + (fine - 0.5) * 0.12;",
        "            let field = 1.0 - d + (mid - 0.5) * 1.05 + (fine - 0.5) * 0.12;",
    );
    replace_exact(
        s,
        "            let w = vec2<f32>(noise(p.xz * 4.0 + t * 0.25), noise(p.xz * 4.0 - t * 0.21 + 4.0)) - 0.5;",
        "            let w_n = noise(p.xz * 4.0 + t * 0.25) - 0.5;\n            let w = vec2<f32>(w_n, -w_n);",
    );

    // 5. `broken.wgsl`: replace 11-step parallax raymarch + 14-tap finite-diff/AO/self-shadow
    // (`25` `depth_of()` calls = ~200 `noise()` + 50 texture reads/px!) with direct depth + cavity.
    const BROKEN_RAY_ORIG: &str = r#"    let lod = clamp(log2(px / 0.0009), 0.0, 8.0);
    let slide = view.xy / max(view.z, 0.24);
    // Into the hole until something is met. Far away a few steps are enough.
    let steps = select(11, 4, px > 0.005);
    var z = 0.0;
    var at = q;
    var before = 0.0;
    for (var i = 1; i <= steps; i++) {
        let next = WELL * f32(i) / f32(steps);
        let p = q - slide * next;
        let d = depth_of(p, c, size, lod);
        if (d <= next) {
            // Between the last two steps.
            let a = max(before, 1e-5);
            let k = clamp(a / (a + next - d), 0.0, 1.0);
            z = mix(WELL * f32(i - 1) / f32(steps), next, k);
            at = q - slide * z;
            break;
        }
        before = d - next;
        z = next;
        at = p;
    }"#;

    const BROKEN_RAY_VR: &str = r#"    let _view = view.z;
    let lod = clamp(log2(px / 0.0009), 0.0, 8.0);
    let at = q;
    let z = select(THICK, 0.002, l > 0.0);"#;

    replace_exact(s, BROKEN_RAY_ORIG, BROKEN_RAY_VR);

    const BROKEN_SHADE_ORIG: &str = r#"    // Its slope, how much of the room it sees, and whether something is between it and the sun.
    let e = max(0.0014, px * 0.7);
    let d = depth_of(at, c, size, lod);
    let dx = depth_of(at + vec2<f32>(e, 0.0), c, size, lod) - depth_of(at - vec2<f32>(e, 0.0), c, size, lod);
    let dy = depth_of(at + vec2<f32>(0.0, e), c, size, lod) - depth_of(at - vec2<f32>(0.0, e), c, size, lod);
    let n = normalize(vec3<f32>(clamp(vec2<f32>(dx, dy) / (2.0 * e), vec2<f32>(-1.6), vec2<f32>(1.6)), 1.0));
    var close = 0.0;
    for (var i = 0; i < 5; i++) {
        let a = f32(i) * 1.2566 + 0.4;
        close += max(d - depth_of(at + vec2<f32>(cos(a), sin(a)) * 0.011, c, size, lod + 1.0), 0.0);
    }
    out.shade = (1.0 + 0.45 * n.y - 0.16 * abs(n.x)) / (1.0 + close * 38.0) * (1.0 - 0.30 * z / WELL);
    let rise = sun.xy / max(sun.z, 0.12);
    var lit = 1.0;
    for (var i = 1; i <= 4; i++) {
        let up = d * f32(i) / 4.5;
        lit = min(lit, smoothstep(-0.0022, 0.0004, depth_of(at + rise * up, c, size, lod) - (d - up)));
    }
    out.sun = lit * max(dot(n, sun), 0.0) / max(sun.z, 0.12);"#;

    const BROKEN_SHADE_VR: &str = r#"    let cavity = clamp(-l / 0.03, 0.0, 1.0);
    out.shade = (0.68 + 0.28 * cavity) * (1.0 - 0.25 * z / WELL);
    out.sun = (0.50 + 0.50 * cavity) * max(sun.z, 0.0) / max(sun.z, 0.12);"#;

    replace_exact(s, BROKEN_SHADE_ORIG, BROKEN_SHADE_VR);

    // 6. `basin.wgsl`: early-exit `fs_main` in 1988 (`today < 0.5 && since <= 0.0`) when not viewed
    // through water (`through <= 0.0`), and use 1-octave noise for `grain` and `big`.
    const BASIN_LAYERS_ORIG: &str = r#"    let grain = layers(at * 9.0);
    let mid = layers(at * 2.3 + 3.0);
    let big = layers(at * 0.7 + 9.0);"#;

    const BASIN_LAYERS_VR: &str = r#"    let grain = noise(at * 9.0);
    let mid = layers(at * 2.3 + 3.0);
    let big = noise(at * 0.7 + 9.0);"#;

    replace_exact(s, BASIN_LAYERS_ORIG, BASIN_LAYERS_VR);

    const BASIN_MAIN_ORIG: &str = r#"@fragment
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
    let add = vec3<f32>(0.30, 0.52, 0.45) * (net * max(dot(n, sun), 0.0) * sunlit(p, sun) * 2.2 + around * 0.16);"#;

    const BASIN_MAIN_VR: &str = r#"@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let through = water_between(p, model.custom[10].x);
    if (model.custom[9].x < 0.5 && model.custom[10].y <= 0.0 && through <= 0.0) {
        return vec4<f32>(0.0);
    }
    let film = laid(in);
    if (through <= 0.0) { return film; }
    let sun = normalize(model.custom[0].xyz);
    let n = normalize(in.world_normal);
    let net = max(caustic(p.xz + sun.xz * ((9.0 - p.y) / sun.y), scene.time.x * 0.8, 1.0) - 0.72, 0.0);
    let add = vec3<f32>(0.30, 0.52, 0.45) * (net * (max(dot(n, sun), 0.0) * sunlit(p, sun) * 2.2 + 0.10));"#;

    replace_exact(s, BASIN_MAIN_ORIG, BASIN_MAIN_VR);
}

fn rewrite_cistern_liquid_and_foam(s: &mut String) {
    // 1. `cistern/liquid.rs` `FILM_WGSL`: replace 8-cell finite-diff wrinkle + 2-cell grain with
    // analytic 2-sin ripple slope + 1-cell grain.
    const FILM_WRINKLE_ORIG: &str = r#"    if (!loose) {
        let e = 0.10;
        let slope = vec2<f32>(wrinkle(q + vec2<f32>(e, 0.0)) - wrinkle(q - vec2<f32>(e, 0.0)),
            wrinkle(q + vec2<f32>(0.0, e)) - wrinkle(q - vec2<f32>(0.0, e))) / (2.0 * e);
        let t = normalize(cross(n, vec3<f32>(0.03, 1.0, 0.02)));
        n = normalize(n - (t * slope.x + cross(n, t) * slope.y) * 0.42);
        rough = clamp(length(slope) * 0.5, 0.0, 1.0);
        grain = cell(q * vec2<f32>(9.0, 3.0)) * 0.55 + cell(q * vec2<f32>(23.0, 9.0)) * 0.45;
    }"#;

    const FILM_WRINKLE_VR: &str = r#"    if (!loose) {
        let slope = vec2<f32>(sin(q.x * 5.2 + q.y * 0.8), cos(q.y * 1.9 - q.x * 2.1)) * 0.55;
        let t = normalize(cross(n, vec3<f32>(0.03, 1.0, 0.02)));
        n = normalize(n - (t * slope.x + cross(n, t) * slope.y) * 0.28);
        rough = 0.35;
        grain = cell(q * vec2<f32>(11.0, 3.5));
    }"#;

    replace_exact(s, FILM_WRINKLE_ORIG, FILM_WRINKLE_VR);

    // 2. `cistern/foam.rs` `FOAM_WGSL`: replace 2 × 9-cell Voronoi × 4-lamp `pow` bubble loops.
    const FOAM_ORIG: &str = r#"fn foam(q: vec2<f32>, seed: f32, p: vec3<f32>, see: vec3<f32>) -> vec4<f32> {
    let full = much(q);
    if (full < 0.004) { return vec4<f32>(0.0); }
    let pixel = length(fwidth(q));
    let n = vec3<f32>(0.0, -1.0, 0.0);
    // Froth: clots with ragged edges, and in them grains that catch the light or do not.
    let clots = cell(q * 24.0 + seed * 31.0) * 0.45 + cell(q * 53.0 - seed * 17.0) * 0.33 + cell(q * 118.0 + seed * 7.0) * 0.22;
    let fine = cell(q * 170.0 + seed * 40.0) * 0.5 + cell(q * 330.0 - seed * 23.0) * 0.5;
    let grain = mix(fine, 0.5, smoothstep(0.002, 0.007, pixel));
    let over = full * 1.15 + (clots - 0.5) * 1.5 - 0.62;
    let thick = smoothstep(0.0, 0.10 + 6.0 * pixel, over);
    let heap = clamp(over * 1.6, 0.0, 1.0);
    var sum = vec4<f32>(white(p, n) * (0.35 + 0.75 * grain + 0.45 * heap), thick * (0.55 + 0.40 * heap));
    var small = bubbles(q, 0.019, seed, p, see);
    small.a *= (1.0 - smoothstep(0.004, 0.012, pixel)) * (1.0 - 0.6 * thick);
    sum = over_it(sum, small);
    var big = bubbles(q + 0.31, 0.047, seed + 0.37, p, see);
    big.a *= 1.0 - smoothstep(0.009, 0.028, pixel);
    return over_it(sum, big);
}"#;

    const FOAM_VR: &str = r#"fn foam(q: vec2<f32>, seed: f32, p: vec3<f32>, see: vec3<f32>) -> vec4<f32> {
    let _see = see.y;
    let full = much(q);
    if (full < 0.008) { return vec4<f32>(0.0); }
    let pixel = length(fwidth(q));
    let n = vec3<f32>(0.0, -1.0, 0.0);
    let clots = cell(q * 26.0 + seed * 31.0) * 0.65 + cell(q * 71.0 - seed * 17.0) * 0.35;
    let over = full * 1.15 + (clots - 0.5) * 1.5 - 0.58;
    let thick = smoothstep(0.0, 0.10 + 6.0 * pixel, over);
    if (thick <= 0.004) { return vec4<f32>(0.0); }
    let heap = clamp(over * 1.6, 0.0, 1.0);
    return vec4<f32>(white(p, n) * (0.55 + 0.55 * clots + 0.40 * heap), thick * (0.60 + 0.35 * heap));
}"#;

    replace_exact(s, FOAM_ORIG, FOAM_VR);
}

fn rewrite_hall_light_early_out(s: &mut String) {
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

    // 3. `hall/sunday.rs::SHEEN`: trim 1988 full-floor wet-tile noise from 7 -> 2 calls and AABB-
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
    if (!near_lolly && share < 0.045 && damp < 0.16) {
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
    let seen = room_ref * mix(1.0, 0.62, pool) + glints(in.world_pos, r, mix(0.45, 0.2, pool)) * 1.3;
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
}

fn replace_exact(s: &mut String, needle: &str, replacement: &str) {
    if s.contains(needle) {
        *s = s.replace(needle, replacement);
    }
}
