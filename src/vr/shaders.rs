//! VR-tuned WGSL rewrites for procedural [`ShaderMaterial`] passes and offscreen [`RenderTarget`]s.
//!
//! Desktop and web builds never run this module (`src/sea.rs` and `src/zones/**` stay untouched).
//! When [`super::VrConfig::simplify_shaders`] is enabled, [`optimize_scene_shaders`] rewrites hot
//! procedural fragment loops (18-cell Voronoi caustics, 20-step volumetric raymarches, 230-step
//! lamp-ring gathers, finite-difference quintic noise derivatives, and non-depth-writing
//! `discard;` statements that disable Adreno TBDR Early-Z) into mobile-GPU equivalents that keep
//! every visual motif: Snell's window, swimming fish silhouettes, sun shafts, dancing caustics,
//! dust motes, and room reflections.

mod rooms;
mod whale;

use std::collections::HashMap;
use std::sync::Arc;

use relic::core::{RefreshPolicy, RenderTargetId};
use relic::prelude::*;

/// Maximum offscreen [`RenderTarget`] dimension in VR (downscales `whale`'s `640×640` soft water
/// caustic spotlight gobo to `256×256` — `6.25×` fewer pixels with identical soft projection).
const MAX_VR_RENDER_TARGET_DIM: u32 = 256;

/// Optimizes procedural [`ShaderMaterial`]s and offscreen [`RenderTarget`]s in `scene` for mobile
/// tile-based stereo GPUs.
pub(super) fn optimize_scene_shaders(scene: &mut Scene) {
    let mut cache: HashMap<(Arc<str>, bool), Arc<str>> = HashMap::new();
    let nodes: Vec<NodeId> = scene
        .meshes()
        .iter()
        .filter_map(|m| m.shader.as_ref().map(|_| m.node))
        .collect();

    for node in nodes {
        let Some(shader) = scene.shader_mut(node) else {
            continue;
        };
        let early_z_safe = !shader.depth_write && shader.blend_mode != BlendMode::Opaque;
        let key = (Arc::clone(&shader.wgsl), early_z_safe);
        let rewritten = cache
            .entry(key)
            .or_insert_with_key(|(src, safe)| rewrite_shader_wgsl(src, *safe));
        shader.wgsl = Arc::clone(rewritten);
    }

    let targets: Vec<RenderTargetId> = scene.render_targets().map(|(id, _)| id).collect();
    for id in targets {
        let Some(rt) = scene.render_target_mut(id) else {
            continue;
        };
        rt.width = rt.width.clamp(1, MAX_VR_RENDER_TARGET_DIM);
        rt.height = rt.height.clamp(1, MAX_VR_RENDER_TARGET_DIM);
        rt.refresh = RefreshPolicy::Interval(2);
        if let Some(sub_scene) = &mut rt.scene {
            optimize_scene_shaders(Arc::make_mut(sub_scene));
        }
    }
}

fn rewrite_shader_wgsl(src: &Arc<str>, early_z_safe: bool) -> Arc<str> {
    let mut s = src.as_ref().to_owned();
    rewrite_sea(&mut s);
    rewrite_cistern(&mut s);
    rewrite_deep_end(&mut s);
    rewrite_hall(&mut s);
    rooms::rewrite_rooms(&mut s);
    whale::rewrite_whale_and_hill(&mut s);
    if early_z_safe {
        restore_early_z_in_fs_main(&mut s);
    }
    if s == src.as_ref() {
        Arc::clone(src)
    } else {
        Arc::from(s)
    }
}

/// Replaces `sea::COMMON_WGSL`, `SHOAL_WGSL`, `OVERHEAD_WGSL`, and `greenhouse/home/deep.rs`
/// procedural bottlenecks while keeping Snell's window, fish shoals, sun shafts, caustics & dust.
fn rewrite_sea(s: &mut String) {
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
        replace_exact(
            s,
            "            }\n        }\n    }\n    return dark * smoothstep(0.58, 0.63, mass)",
            "            }\n        }\n    }\n    return dark * smoothstep(0.58, 0.63, mass)",
        );
    }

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

    // Jittered volumetric shaft steps (20 -> 3 in sea::overhead, 14 -> 4 in greenhouse/home/deep)
    // and dust mote depth layers (3 -> 1).
    replace_exact(
        s,
        "    var shafts = 0.0;\n    let steps = 20;",
        "    var shafts = 0.0;\n    let steps = 3;",
    );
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
}

/// Replaces Cistern's 18-cell Voronoi `DAPPLE_WGSL` with a fast 2-wave trig caustic lattice and an
/// early zero-return beyond the 22 m / waterline fade-out (preserving Adreno Early-Z).
fn rewrite_cistern(s: &mut String) {
    const CISTERN_WEB_ORIG: &str = r#"fn web(p: vec2<f32>, t: f32) -> f32 {
    let i = floor(p);
    var near = 9.0;
    var other = 9.0;
    for (var k = 0; k < 9; k++) {
        let c = i + vec2<f32>(f32(k % 3) - 1.0, f32(k / 3) - 1.0);
        let h = vec2<f32>(hash21(c), hash21(c + 71.7)) * 6.2831853;
        let d = length(p - c - 0.5 - 0.42 * sin(vec2<f32>(t, t * 1.1) + h));
        other = min(other, max(near, d));
        near = min(near, d);
    }
    return other - near;
}"#;

    const WEB_VR: &str = r#"fn web(p: vec2<f32>, t: f32) -> f32 {
    let q = p * 3.14159265;
    let u = q.x + 0.62 * sin(q.y * 0.74 + t * 0.9);
    let v = q.y + 0.62 * cos(q.x * 0.71 - t * 0.85);
    return (abs(sin(u)) + abs(sin(v * 0.93 + u * 0.29)) * 0.75) * 0.34;
}"#;

    if s.contains(CISTERN_WEB_ORIG) {
        replace_exact(s, CISTERN_WEB_ORIG, WEB_VR);
        replace_exact(
            s,
            "    let far = length(p - scene.camera_pos.xyz);\n    // Measured along the face itself",
            "    let far = length(p - scene.camera_pos.xyz);\n    if (far >= 22.0 || below < -1.6) { return vec4<f32>(0.0); }\n    // Measured along the face itself",
        );
    }
}

/// Trims Deep End's nested Jacobian `CAUSTIC_WGSL` solver (`20 -> 6` wave evaluations) and
/// `surface.wgsl` ripple/froth octave counts.
fn rewrite_deep_end(s: &mut String) {
    const CAUSTIC_ORIG: &str = r#"fn caustic(p: vec2<f32>, t: f32, lens: f32) -> f32 {
    var s = p;
    for (var turn = 0; turn < 3; turn++) {
        var slope = vec2<f32>(0.0);
        for (var i = 0; i < 5; i++) {
            let w = SWELL[i];
            slope += w.xy * (w.w * cos(dot(w.xy, s) + w.z * t + f32(i) * 1.9));
        }
        s = p - slope * lens;
    }
    var h = vec3<f32>(0.0);
    for (var i = 0; i < 5; i++) {
        let w = SWELL[i];
        h -= vec3<f32>(w.x * w.x, w.x * w.y, w.y * w.y) * (w.w * sin(dot(w.xy, s) + w.z * t + f32(i) * 1.9));
    }"#;

    const CAUSTIC_VR: &str = r#"fn caustic(p: vec2<f32>, t: f32, lens: f32) -> f32 {
    var s = p;
    for (var turn = 0; turn < 1; turn++) {
        var slope = vec2<f32>(0.0);
        for (var i = 0; i < 3; i++) {
            let w = SWELL[i];
            slope += w.xy * (w.w * cos(dot(w.xy, s) + w.z * t + f32(i) * 1.9));
        }
        s = p - slope * lens;
    }
    var h = vec3<f32>(0.0);
    for (var i = 0; i < 3; i++) {
        let w = SWELL[i];
        h -= vec3<f32>(w.x * w.x, w.x * w.y, w.y * w.y) * (w.w * sin(dot(w.xy, s) + w.z * t + f32(i) * 1.9));
    }"#;

    replace_exact(s, CAUSTIC_ORIG, CAUSTIC_VR);

    replace_exact(
        s,
        "    for (var i = 0; i < 3; i++) {\n        let scale = 34.0 * pow(1.9, f32(i));",
        "    for (var i = 0; i < 1; i++) {\n        let scale = 34.0 * pow(1.9, f32(i));",
    );
    replace_exact(
        s,
        "    for (var i = 0; i < 10; i++) {\n        let r = RIPPLES[i];",
        "    for (var i = 0; i < 4; i++) {\n        let r = RIPPLES[i];",
    );
}

/// Replaces Landing Hall's 230-step `LAMPS × RINGS` full-room light loop, multi-probe floor
/// raytracers, and finite-difference quintic-noise puddle/stream derivatives with fast VR forms.
fn rewrite_hall(s: &mut String) {
    // Cap air ring loops from 10 -> 4 in `wave()` and `gathers()`.
    replace_exact(
        s,
        "    for (var k = 0; k < RINGS; k++) {\n        let ring = model.custom[k];",
        "    for (var k = 0; k < min(RINGS, 4); k++) {\n        let ring = model.custom[k];",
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
}

/// Replaces `discard;` inside `@fragment fn fs_main(...) -> @location(0) vec4<f32>` with
/// `return vec4<f32>(0.0);` on non-depth-writing alpha/additive shaders so Adreno TBDR runs
/// Hardware Early-Z before fragment shading.
fn restore_early_z_in_fs_main(s: &mut String) {
    let Some(idx) = s.find("fn fs_main(") else {
        return;
    };
    let head = &s[..idx];
    let tail = &s[idx..];
    if !tail.contains("-> @location(0) vec4<f32>") || !tail.contains("discard;") {
        return;
    }
    let replaced_tail = tail
        .replace("{ discard; }", "{ return vec4<f32>(0.0); }")
        .replace(" discard;\n", " return vec4<f32>(0.0);\n");
    *s = format!("{head}{replaced_tail}");
}

fn replace_exact(s: &mut String, needle: &str, replacement: &str) {
    if s.contains(needle) {
        *s = s.replace(needle, replacement);
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use relic::prelude::SHADER_PRELUDE_WGSL;
    use relic::wgpu::naga;

    use crate::bake::BakeQuality;
    use crate::files::Files;
    use crate::vr::VrPreset;
    use crate::world::{LoadOptions, World};

    const PROBES: &str = "
fn relic_fog_color(p: vec3<f32>) -> vec3<f32> { return scene.fog_color.rgb * p.x; }
fn relic_probe_light(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> { return p * n; }
fn relic_probe_ambient(p: vec3<f32>) -> vec3<f32> { return p; }
";

    fn validate_scene_shaders(scene: &relic::prelude::Scene, label: &str, seen: &mut HashSet<String>) {
        for mesh in scene.meshes() {
            let Some(shader) = &mesh.shader else {
                continue;
            };
            if !shader.depth_write
                && shader.blend_mode != relic::prelude::BlendMode::Opaque
                && let Some(idx) = shader.wgsl.find("fn fs_main(")
            {
                let tail = &shader.wgsl[idx..];
                if tail.contains("-> @location(0) vec4<f32>") {
                    assert!(
                        !tail.contains("discard;"),
                        "{label}: non-depth-write transparent shader still contains `discard;` in fs_main"
                    );
                }
            }
            if !seen.insert(shader.wgsl.to_string()) {
                continue;
            }
            let whole = if shader.is_fragment_only {
                format!("{SHADER_PRELUDE_WGSL}{PROBES}{}", shader.wgsl)
            } else {
                shader.wgsl.to_string()
            };
            let node_name = scene
                .graph()
                .node(mesh.node)
                .map(|n| n.name.as_str())
                .unwrap_or("unnamed");
            let module = naga::front::wgsl::parse_str(&whole)
                .unwrap_or_else(|e| panic!("{label}/{node_name}: {}", e.emit_to_string(&whole)));
            naga::valid::Validator::new(
                naga::valid::ValidationFlags::all(),
                naga::valid::Capabilities::empty(),
            )
            .validate(&module)
            .unwrap_or_else(|e| panic!("{label}/{node_name}: {}", e.emit_to_string(&whole)));
        }
        for (_, rt) in scene.render_targets() {
            assert!(rt.width <= super::MAX_VR_RENDER_TARGET_DIM);
            assert!(rt.height <= super::MAX_VR_RENDER_TARGET_DIM);
            if let Some(sub) = &rt.scene {
                validate_scene_shaders(sub, &format!("{label}/rt"), seen);
            }
        }
    }

    #[test]
    fn vr_rewritten_shaders_validate_across_every_zone_and_link() {
        let preset = VrPreset::Quest3Crisp.config();
        let opts = LoadOptions {
            quality: BakeQuality::Off,
            files: Files::disk("assets"),
            max_texels: Some(64 * 64),
            data_max_texels: Some(64 * 64),
            ..LoadOptions::default()
        };
        let mut world = World::load(&opts).expect("load world");
        preset.apply_to_world(&mut world);

        let mut seen = HashSet::new();
        for zone in world.zones.iter().flatten() {
            validate_scene_shaders(&zone.zone.scene, zone.name, &mut seen);
        }
        for link in world.links.iter().flatten() {
            validate_scene_shaders(&link.link.scene, link.name, &mut seen);
        }
        // Ensure our key VR rewrites actually matched the live zone and link shaders.
        assert!(
            seen.iter()
                .any(|w| w.contains("let steps = 3;") && w.contains("let sw_c0 =")),
            "expected sea::overhead 3-step + analytic swell rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("if (far >= 22.0 || below < -1.6)")),
            "expected cistern dapple early-return rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("for (var turn = 0; turn < 1; turn++)")),
            "expected deep-end caustic 1-turn rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("let gap_vr = abs(q.y - how.x);")),
            "expected hall lamp-ring direct gather rewrite to match"
        );
        assert!(
            seen.iter().any(|w| w.contains("if (false && d < 1.1)")),
            "expected deep-end surface 7-step afloat reflection skip to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("let slop_noise = (noise(p.xz * 3.1) - 0.5) * 0.9;")),
            "expected deep-end skin slop loop hoist to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("if (!near_lolly && share < 0.045 && damp < 0.16)")),
            "expected hall 1988 sheen early-out rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("let light = relic_probe_ambient(vec3<f32>(p.x, 1.4, p.z));")),
            "expected whale puddle single-probe rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("let belly = sin(down * 3.14159)")),
            "expected whale polythene sheeting analytic fold rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("let slope = vec2<f32>(2.55 * c0 - 1.085 * c1")),
            "expected whale odd pool analytic swell rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("return 0.67 * noise(p) + 0.33 * noise(q);")),
            "expected 1988 sky 2-octave clouds rewrite to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("let drip_n = noise(vec2<f32>(at.x * 11.0")),
            "expected deep-end skin wall drip noise reuse to match"
        );
        assert!(
            seen.iter()
                .any(|w| w.contains("if (how.y < 0.05 && how.w < 0.5 && q.y > how.x + 0.35)")),
            "expected hall air-light Visit 0 upper-room early-out to match"
        );
    }
}
