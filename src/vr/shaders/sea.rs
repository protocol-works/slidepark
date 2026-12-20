//! VR-tuned WGSL rewrites for `src/sea.rs` (`COMMON_WGSL`, `SHOAL_WGSL`, `OVERHEAD_WGSL`) and
//! `src/zones/greenhouse/home/deep.rs`.

use super::replace_exact;

/// Replaces `sea::COMMON_WGSL`, `SHOAL_WGSL`, `OVERHEAD_WGSL`, and `greenhouse/home/deep.rs`
/// procedural bottlenecks while keeping Snell's window, fish shoals, sun shafts, caustics & dust.
pub(super) fn rewrite_sea(s: &mut String) {
    const SEA_CELLS_AND_NET_ORIG: &str = r#"fn cells(p: vec2<f32>, t: f32) -> f32 {
    let i = floor(p);
    let f = fract(p);
    var near = 8.0;
    var next = 8.0;
    for (var y = -1; y <= 1; y++) {
        for (var x = -1; x <= 1; x++) {
            let g = vec2<f32>(f32(x), f32(y));
            let h = hash22(i + g);
            let o = 0.5 + 0.42 * sin(t * (0.7 + 0.6 * h.x) + 6.2831 * h);
            let d = length(g + o - f);
            if (d < near) { next = near; near = d; } else if (d < next) { next = d; }
        }
    }
    return next - near;
}
fn net(p: vec2<f32>, t: f32) -> f32 {
    let warp = vec2<f32>(noise2(p * 0.8 + t * 0.13), noise2(p * 0.8 + vec2<f32>(9.2, 1.4) - t * 0.11)) - 0.5;
    let a = cells(p + warp * 1.9 + t * vec2<f32>(0.05, 0.02), t);
    let turned = vec2<f32>(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80) * 1.27;
    let b = cells(turned - warp * 1.6 - t * vec2<f32>(0.03, 0.06), t * 1.17 + 3.0);
    // Two swells crossing: light gathers where both do, and spreads thin everywhere else.
    let la = exp(-a * 4.6);
    let lb = exp(-b * 4.6);
    let knot = min(la, lb);
    return 2.3 * knot * knot * knot + 0.55 * la * lb + 0.05 * (la + lb);
}"#;

    const SEA_CELLS_AND_NET_VR: &str = r#"fn cells(p: vec2<f32>, t: f32) -> f32 {
    let q = p * 3.14159265;
    let u = q.x + 0.65 * sin(q.y * 0.72 + t * 0.85);
    let v = q.y + 0.65 * cos(q.x * 0.68 - t * 0.79);
    return abs(sin(u)) + abs(sin(v * 0.94 + u * 0.31)) * 0.75;
}
fn net(p: vec2<f32>, t: f32) -> f32 {
    let warp = 0.24 * vec2<f32>(sin(p.y * 1.9 + t * 0.55), cos(p.x * 1.7 - t * 0.48));
    let a = cells(p + warp + t * vec2<f32>(0.05, 0.02), t);
    let turned = vec2<f32>(p.x * 0.80 - p.y * 0.60, p.x * 0.60 + p.y * 0.80) * 1.27;
    let b = cells(turned - warp * 0.85 - t * vec2<f32>(0.03, 0.06), t * 1.17 + 3.0);
    let la = exp(-a * 2.35);
    let lb = exp(-b * 2.35);
    let knot = min(la, lb);
    return 2.3 * knot * knot * knot + 0.55 * la * lb + 0.05 * (la + lb);
}"#;

    replace_exact(s, SEA_CELLS_AND_NET_ORIG, SEA_CELLS_AND_NET_VR);

    // Narrow `shoal()` from 3×3 (9 cells) to the 2×2 (4 cells) nearest neighbours around fract(q0).
    const SHOAL_LOOP_ORIG: &str = r#"    let row = floor(q0.y);
    var dark = 0.0;
    for (var y = -1; y <= 1; y++) {
        let shift = hash22(vec2<f32>(row + f32(y), seed * 5.0)).x * 9.0;
        let q = vec2<f32>(q0.x + shift, q0.y);
        for (var x = -1; x <= 1; x++) {"#;

    const SHOAL_LOOP_VR: &str = r#"    let row = floor(q0.y);
    let y0 = select(-1, 0, fract(q0.y) >= 0.5);
    var dark = 0.0;
    for (var dy = 0; dy <= 1; dy++) {
        let y = y0 + dy;
        let shift = hash22(vec2<f32>(row + f32(y), seed * 5.0)).x * 9.0;
        let q = vec2<f32>(q0.x + shift, q0.y);
        let x0 = select(-1, 0, fract(q.x) >= 0.5);
        for (var dx = 0; dx <= 1; dx++) {
            let x = x0 + dx;"#;

    if s.contains(SHOAL_LOOP_ORIG) {
        replace_exact(s, SHOAL_LOOP_ORIG, SHOAL_LOOP_VR);
    }

    // Old-glass pane refraction wobble (`2 -> 1` `noise2`/px).
    replace_exact(
        s,
        "    let wobble = vec2<f32>(noise2(in.world_pos.xz * 2.3 + in.world_pos.y), noise2(in.world_pos.zx * 2.1 + 7.0)) - 0.5;",
        "    let wn = noise2(in.world_pos.xz * 2.2 + in.world_pos.y) - 0.5;\n    let wobble = vec2<f32>(wn, -wn * 0.85);",
    );

    // Replace 3-tap finite-difference `swell` (`3× noise2`/px) in `OVERHEAD_WGSL` with an
    // analytic 3-wave `cos` swell gradient (`0× noise2`/px), preserving Snell's window shimmer.
    const OVERHEAD_SWELL_DIFF_ORIG: &str = r#"    let e = 0.22;
    let s0 = swell(p, t, far);
    let slope = vec2<f32>(swell(p + vec2<f32>(e, 0.0), t, far) - s0, swell(p + vec2<f32>(0.0, e), t, far) - s0) / e;"#;

    const OVERHEAD_SWELL_DIFF_VR: &str = r#"    let sw_c0 = cos(p.x * 0.31 + p.y * 0.17 + t * 0.62);
    let sw_c1 = cos(p.x * -0.22 + p.y * 0.47 - t * 0.81);
    let sw_c2 = cos(p.x * 0.73 - p.y * 0.61 + t * 1.07);
    let slope = vec2<f32>(0.1705 * sw_c0 - 0.077 * sw_c1 + 0.21 * sw_c2, 0.0935 * sw_c0 + 0.1645 * sw_c1 - 0.18 * sw_c2);"#;

    replace_exact(s, OVERHEAD_SWELL_DIFF_ORIG, OVERHEAD_SWELL_DIFF_VR);

    // `pow`-free Snell's-window sun glare (`3× pow -> 0× pow` exact integer multiply chain).
    replace_exact(
        s,
        "    let sky = day * (0.95 + 0.35 * r.y) + vec3<f32>(1.0, 0.93, 0.76) * (pow(toward, 900.0) * 90.0 + pow(toward, 60.0) * 3.0 + pow(toward, 8.0) * 0.5);",
        "    let t2 = toward * toward; let t4 = t2 * t2; let t8 = t4 * t4; let t16 = t8 * t8; let t32 = t16 * t16;\n    let t60 = t32 * t16 * t8 * t4; let t64 = t32 * t32; let t128 = t64 * t64; let t256 = t128 * t128; let t512 = t256 * t256;\n    let sky = day * (0.95 + 0.35 * r.y) + vec3<f32>(1.0, 0.93, 0.76) * ((t512 * t256 * t128 * t4) * 90.0 + t60 * 3.0 + t8 * 0.5);",
    );

    // Keep 1 clear fish shoal layer instead of 3 stacked shoal calls per skylight pixel.
    const THREE_SHOALS_ORIG: &str = r#"    if (fish > 0.0) {
        let grain = 0.0011 / max(d.y, 0.05);
        let h1 = depth * 0.34 / d.y;
        let h2 = depth * 0.56 / d.y;
        let h3 = depth * 0.80 / d.y;
        let a = shoal((pane + d * h1).xz, t, 0.46, vec2<f32>(0.62, 0.27), 1.0, h1 * grain) * exp(-h1 * clear * 1.3);
        let b = shoal((pane + d * h2).xz + 31.0, t, 0.62, vec2<f32>(-0.45, 0.5), 2.0, h2 * grain) * exp(-h2 * clear * 1.5);
        let c = shoal((pane + d * h3).xz - 57.0, t, 0.5, vec2<f32>(0.3, -0.6), 3.0, h3 * grain) * exp(-h3 * clear * 1.8);
        shade = max(max(a, b * 0.85), c * 0.7) * fish;
    }"#;

    const ONE_SHOAL_VR: &str = r#"    if (fish > 0.0) {
        let grain = 0.0011 / max(d.y, 0.05);
        let h1 = depth * 0.36 / d.y;
        let a = shoal((pane + d * h1).xz, t, 0.48, vec2<f32>(0.62, 0.27), 1.0, h1 * grain) * exp(-h1 * clear * 1.3);
        shade = a * fish;
    }"#;

    replace_exact(s, THREE_SHOALS_ORIG, ONE_SHOAL_VR);

    // `OVERHEAD_WGSL` volumetric sun shafts: 1 clean jitter-free midpoint sample (`s = 0.45`,
    // `1` `broad` `noise2`, `0.85` gain) instead of the 20-step jittered loop (`40 -> 1` `noise2`).
    const OVERHEAD_SHAFTS_ORIG: &str = r#"    var shafts = 0.0;
    let steps = 20;
    // Where between two steps to look: even from pixel to pixel, and another place in each of the
    // frames that temporal anti-aliasing blends, whose rays differ by part of a pixel. A hash, not
    // a plain product: that repeats every few pixels and draws fringes.
    let nudge = hash21(d.xz * 9173.0 + d.y * 3301.0);
    let spot = fract(52.9829189 * fract(dot(in.clip_pos.xy, vec2<f32>(0.06711056, 0.00583715))));
    let jitter = fract(spot + nudge);
    let reach = min(path, 46.0);
    for (var i = 0; i < steps; i++) {
        let s = (f32(i) + jitter) / f32(steps);
        let q = pane + d * (reach * s);
        let climb = (top - q.y) / max(sun.y, 0.2);
        let hit = q.xz + sun.xz * climb;
        // Broad shafts with finer ones inside them.
        let broad = smoothstep(0.5, 0.86, noise2(hit * 0.11 + t * vec2<f32>(0.03, 0.02)));
        let fine = noise2(hit * 0.55 - t * vec2<f32>(0.06, 0.04));
        shafts += broad * (0.5 + 2.4 * fine * fine * fine) * exp(-clear * 1.2 * (reach * s + climb * 0.35));
    }
    shafts = shafts / f32(steps);"#;

    const OVERHEAD_SHAFTS_VR: &str = r#"    let reach = min(path, 46.0);
    let s_mid = 0.45;
    let q = pane + d * (reach * s_mid);
    let climb = (top - q.y) / max(sun.y, 0.2);
    let hit = q.xz + sun.xz * climb;
    let broad = smoothstep(0.5, 0.86, noise2(hit * 0.11 + t * vec2<f32>(0.03, 0.02)));
    let shafts = broad * 0.85 * exp(-clear * 1.2 * (reach * s_mid + climb * 0.35));"#;

    replace_exact(s, OVERHEAD_SHAFTS_ORIG, OVERHEAD_SHAFTS_VR);

    // `greenhouse/home/deep.rs` volumetric shaft steps (`14 -> 4`) and dust depth layers (`3 -> 1`).
    replace_exact(
        s,
        "    var shafts = 0.0;\n    let steps = 14;",
        "    var shafts = 0.0;\n    let steps = 4;",
    );
    replace_exact(
        s,
        "    var dust = 0.0;\n    for (var k = 0; k < 3; k++) {",
        "    var dust = 0.0;\n    for (var k = 0; k < 1; k++) {",
    );

    // `pow`-free `lobe` & `veil` (`2× pow -> 0× pow`) and 1-noise pane grime `spots`.
    replace_exact(
        s,
        "    let lobe = 0.75 + 2.2 * pow(max(dot(d, sun), 0.0), 6.0);\n    // Light comes down: the water is bright overhead and dark towards the level.\n    let veil = (vec3<f32>(1.0) - keep) * mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, d.y), 1.25));",
        "    let ds1 = max(dot(d, sun), 0.0); let ds2 = ds1 * ds1;\n    let lobe = 0.75 + 2.2 * (ds2 * ds2 * ds2);\n    let veil = (vec3<f32>(1.0) - keep) * mix(deep * 0.55, haze, smoothstep(0.0, 1.0, d.y));",
    );
    replace_exact(
        s,
        "    let spots = noise2(in.uv * 7.0 + in.world_pos.xz) * noise2(in.uv * 31.0 - in.world_pos.zx);",
        "    let spots = noise2(pane.xz * 1.9 + pane.y * 1.3);",
    );
}
