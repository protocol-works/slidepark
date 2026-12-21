//! Iteration-3 VR WGSL optimizations for Whale Hall (`PUDDLE_WGSL`, `SHEET_WGSL`, `POOL_WGSL`)
//! and hillside rides (`FOG_WGSL`).

pub(super) fn rewrite_whale_and_hill(s: &mut String) {
    rewrite_whale_puddles(s);
    rewrite_whale_sheeting(s);
    rewrite_whale_odd_pool(s);
    rewrite_hill_sky_dome(s);
    rewrite_hill_valley_fog(s);
    rewrite_hill_old_glass(s);
    rewrite_slide_tube_water(s);
    rewrite_slide_tube_lining(s);
    rewrite_then_sky_clouds(s);
}

fn rewrite_whale_puddles(s: &mut String) {
    const PUDDLE_HEAD_ORIG: &str = r#"    let shape = noise2(p.xz * 1.5) * 0.62 + noise2(p.xz * 4.7) * 0.26 + noise2(p.xz * 13.0) * 0.12;
    let level = 0.86 - length(in.uv) + (shape - 0.5) * 1.25;
    let wet = smoothstep(0.0, 0.07, level);
    if (wet < 0.004) { discard; }
    let still = vec2<f32>(noise2(p.xz * 5.0 + t * 0.35), noise2(p.zx * 5.0 - t * 0.31)) - 0.5;"#;

    const PUDDLE_HEAD_VR: &str = r#"    let shape = noise2(p.xz * 1.6);
    let level = 0.86 - length(in.uv) + (shape - 0.5) * 1.25;
    if (level <= 0.0) { return vec4<f32>(0.0); }
    let wet = smoothstep(0.0, 0.07, level);
    if (level <= 0.02) { return vec4<f32>(vec3<f32>(0.010, 0.011, 0.010), wet * 0.34); }
    let s_n = noise2(p.xz * 5.0 + t * 0.35) - 0.5;
    let still = vec2<f32>(s_n, -s_n);"#;

    replace_exact(s, PUDDLE_HEAD_ORIG, PUDDLE_HEAD_VR);

    const PUDDLE_PROBES_ORIG: &str = r#"    var seen = relic_probe_light(q - vec3<f32>(0.0, 0.8, 0.0), vec3<f32>(0.0, -1.0, 0.0)) * vec3<f32>(0.30, 0.165, 0.075) * (0.7 + 0.3 * noise2(q.xz * vec2<f32>(0.6, 9.0)));
    if (abs(q.x) > 15.0 || abs(q.z) > 12.0) {
        // A wall: blocks with damp on them, piers and tie beams, warm low down by the lamps.
        let tx = (sign(ray.x) * 15.0 - p.x) / (abs(ray.x) + 1e-4) * sign(ray.x);
        let tz = (sign(ray.z) * 12.0 - p.z) / (abs(ray.z) + 1e-4) * sign(ray.z);
        let w = p + ray * min(abs(tx), abs(tz));
        let side = select(w.z, w.x, abs(tz) < abs(tx));
        let inwards = select(vec3<f32>(0.0, 0.0, -sign(ray.z)), vec3<f32>(-sign(ray.x), 0.0, 0.0), abs(tx) < abs(tz));
        let light = relic_probe_light(w + inwards * 0.7, inwards);
        seen = light * vec3<f32>(0.20, 0.19, 0.17) * (0.55 + 0.9 * noise2(vec2<f32>(side * 0.9, w.y * 0.5)));
        let band = min(abs(w.y - 3.28), abs(w.y - 6.48));
        let pier = abs(fract(side / 4.0 + 0.5) - 0.5) * 4.0;
        seen = mix(seen, light * vec3<f32>(0.34, 0.32, 0.29), max(smoothstep(0.17, 0.13, band), smoothstep(0.18, 0.14, pier)));
        // The opening with polythene over it.
        if (w.z < -11.9) {
            let o = model.custom[10];
            let inside = min(min(w.x - o.x, o.y - w.x), min(w.y - o.z, o.w - w.y));
            let folds = 0.75 + 0.35 * noise2(vec2<f32>(w.x * 3.0, w.y * 0.3));
            seen = mix(seen, model.custom[1].rgb * 0.62 * folds, smoothstep(0.0, 0.06, inside));
        }
    } else {"#;

    const PUDDLE_PROBES_VR: &str = r#"    let light = relic_probe_ambient(vec3<f32>(p.x, 1.4, p.z));
    var seen = light * vec3<f32>(0.26, 0.14, 0.065);
    if (abs(q.x) > 15.0 || abs(q.z) > 12.0) {
        let tx = (sign(ray.x) * 15.0 - p.x) / (abs(ray.x) + 1e-4) * sign(ray.x);
        let tz = (sign(ray.z) * 12.0 - p.z) / (abs(ray.z) + 1e-4) * sign(ray.z);
        let w = p + ray * min(abs(tx), abs(tz));
        let side = select(w.z, w.x, abs(tz) < abs(tx));
        seen = light * vec3<f32>(0.20, 0.19, 0.17);
        let band = min(abs(w.y - 3.28), abs(w.y - 6.48));
        let pier = abs(fract(side / 4.0 + 0.5) - 0.5) * 4.0;
        seen = mix(seen, light * vec3<f32>(0.34, 0.32, 0.29), max(smoothstep(0.17, 0.13, band), smoothstep(0.18, 0.14, pier)));
        if (w.z < -11.9) {
            let o = model.custom[10];
            let inside = min(min(w.x - o.x, o.y - w.x), min(w.y - o.z, o.w - w.y));
            seen = mix(seen, model.custom[1].rgb * 0.58, smoothstep(0.0, 0.06, inside));
        }
    } else {"#;

    if s.contains(PUDDLE_PROBES_ORIG) {
        replace_exact(s, PUDDLE_PROBES_ORIG, PUDDLE_PROBES_VR);
        replace_exact(
            s,
            "            let swirl = noise2(q.xz * 0.9 + t * 0.22) * noise2(q.xz * 2.3 - t * 0.31);",
            "            let swirl = noise2(q.xz * 1.1 + t * 0.22) * 0.5;",
        );
        replace_exact(
            s,
            "            seen = relic_probe_light(low, vec3<f32>(0.0, -1.0, 0.0)) * vec3<f32>(0.42, 0.23, 0.10);",
            "            seen = light * vec3<f32>(0.42, 0.23, 0.10);",
        );
        replace_exact(
            s,
            "    for (var i = 2; i < 10; i++) {",
            "    for (var i = 3; i < 9; i += 3) {",
        );
    }
}

fn rewrite_whale_sheeting(s: &mut String) {
    const SHEET_MAIN_ORIG: &str = r#"@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let size = model.custom[0].xy;
    let p = in.uv * size;
    let h = 0.012;
    let here = stands(p, t);
    let tilt = vec2<f32>(stands(p + vec2<f32>(h, 0.0), t) - here, stands(p + vec2<f32>(0.0, h), t) - here) / h * 0.10;
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let normal = normalize(vec3<f32>(-tilt.x, tilt.y, 1.0));
    // Light goes through where the sheet lies square to it and is lost where it folds double.
    let slope = length(tilt);
    var c = behind(p + tilt * 0.55) * (1.08 - 0.62 * smoothstep(0.10, 0.75, slope));
    c *= 0.86 + 0.20 * noise2(p * vec2<f32>(2.3, 1.1) + 9.0);
    // Two widths taped together.
    let seam = abs(p.x - 2.02 - 0.012 * sin(p.y * 2.1));
    c *= 1.0 - 0.20 * smoothstep(0.032, 0.026, seam);
    // The hall's own light on it: the skylights along the folds, the lamps low down.
    let up = normalize(view + vec3<f32>(0.25, 0.85, 0.45));
    let shine = pow(max(dot(normal, up), 0.0), 60.0);
    c += vec3<f32>(0.40, 0.47, 0.48) * shine * 0.55;
    c += vec3<f32>(0.022, 0.021, 0.019) * (1.0 + 2.0 * max(normal.y, 0.0));
    // Dust lies in its foot.
    c = mix(c, c * vec3<f32>(0.62, 0.57, 0.49), smoothstep(size.y - 0.5, size.y, p.y + 0.25 * noise2(p * 3.0)));
    return vec4<f32>(c, 1.0);
}"#;

    const SHEET_MAIN_VR: &str = r#"@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let size = model.custom[0].xy;
    let p = in.uv * size;
    let down = p.y / 2.48;
    let belly = sin(down * 3.14159) * (0.85 + 0.25 * sin(t * 0.42 + p.x * 0.35));
    let sway = p.x + 0.10 * down * sin(p.y * 1.3 + p.x * 0.8) + 0.02 * sin(t * 0.6 + p.y * 2.0);
    let tx = (0.34 * cos(sway * 3.1) + 0.24 * cos(sway * 7.7 + 1.4)) * belly;
    let ty = 0.14 * cos(down * 3.14159) * (0.5 + 0.3 * sin(sway * 3.1));
    let tilt = vec2<f32>(tx, ty);
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    let normal = normalize(vec3<f32>(-tilt.x, tilt.y, 1.0));
    let grain = noise2(p * vec2<f32>(2.3, 1.1) + 9.0);
    let slope = length(tilt);
    var c = behind(p + tilt * 0.55) * (1.08 - 0.62 * smoothstep(0.10, 0.75, slope));
    c *= 0.86 + 0.20 * grain;
    let seam = abs(p.x - 2.02 - 0.012 * sin(p.y * 2.1));
    c *= 1.0 - 0.20 * smoothstep(0.032, 0.026, seam);
    let up = normalize(view + vec3<f32>(0.25, 0.85, 0.45));
    let ndh = max(dot(normal, up), 0.0);
    let n4 = ndh * ndh * ndh * ndh;
    let shine = n4 * n4 * n4 * n4;
    c += vec3<f32>(0.40, 0.47, 0.48) * shine * 0.45;
    c += vec3<f32>(0.022, 0.021, 0.019) * (1.0 + 2.0 * max(normal.y, 0.0));
    c = mix(c, c * vec3<f32>(0.62, 0.57, 0.49), smoothstep(size.y - 0.5, size.y, p.y + 0.20 * grain));
    return vec4<f32>(c, 1.0);
}"#;

    replace_exact(s, SHEET_MAIN_ORIG, SHEET_MAIN_VR);
}

fn rewrite_whale_odd_pool(s: &mut String) {
    const ODD_NET_ORIG: &str = r#"fn net(p: vec2<f32>, t: f32) -> f32 {
    var q = p * 4.2;
    var sum = 0.0;
    for (var i = 0; i < 3; i++) {
        let k = f32(i);
        q += 0.55 * sin(q.yx * 1.35 + vec2<f32>(t * 0.63 + k * 2.1, -t * 0.51 + k));
        let w = abs(sin(q.x + k) * cos(q.y * 0.9 - k));
        sum += pow(1.0 - w, 7.0);
        q = vec2<f32>(q.x * 0.8 - q.y * 0.6, q.x * 0.6 + q.y * 0.8) * 1.28;
    }
    return sum * 0.5;
}"#;

    const ODD_NET_VR: &str = r#"fn net(p: vec2<f32>, t: f32) -> f32 {
    var q = p * 4.2;
    q += 0.55 * sin(q.yx * 1.35 + vec2<f32>(t * 0.63, -t * 0.51));
    let u = 1.0 - abs(sin(q.x) * cos(q.y * 0.9));
    let u2 = u * u;
    return u2 * u2 * 0.75;
}"#;

    replace_exact(s, ODD_NET_ORIG, ODD_NET_VR);

    const ODD_SLOPE_ORIG: &str = r#"    let e = 0.01;
    let h = swell(p.yz, t);
    let slope = vec2<f32>(swell(p.yz + vec2<f32>(e, 0.0), t) - h, swell(p.yz + vec2<f32>(0.0, e), t) - h) / e * 0.0075;"#;

    const ODD_SLOPE_VR: &str = r#"    let c0 = cos(p.y * 5.1 + p.z * 2.3 + t * 1.3);
    let c1 = cos(p.z * 7.3 - p.y * 3.1 - t * 1.7);
    let slope = vec2<f32>(2.55 * c0 - 1.085 * c1, 1.15 * c0 + 2.555 * c1) * 0.0075;"#;

    replace_exact(s, ODD_SLOPE_ORIG, ODD_SLOPE_VR);
}

fn rewrite_hill_sky_dome(s: &mut String) {
    const DOME_GLARE_ORIG: &str = r#"    let disc = smoothstep(0.99993, 0.99998, toward);
    color += warm * (disc * 120.0 + pow(toward, 3000.0) * 6.0 + pow(toward, 200.0) * 0.6);"#;

    const DOME_GLARE_VR: &str = r#"    let disc = smoothstep(0.99993, 0.99998, toward);
    let t2 = toward * toward;
    let t4 = t2 * t2;
    let t8 = t4 * t4;
    let t16 = t8 * t8;
    let t32 = t16 * t16;
    let t64 = t32 * t32;
    let t128 = t64 * t64;
    color += warm * (disc * 120.0 + smoothstep(0.9988, 0.99992, toward) * 6.0 + (t128 * t64) * 0.6);"#;

    replace_exact(s, DOME_GLARE_ORIG, DOME_GLARE_VR);
}

fn rewrite_hill_valley_fog(s: &mut String) {
    const FOG_SAMPLE_ORIG: &str = r#"    let n = textureSample(tex0, tex_sampler, uv).r * 0.62
        + textureSample(tex0, tex_sampler, uv * 2.9 + vec2<f32>(0.37, 0.11)).r * 0.38;"#;

    const FOG_SAMPLE_VR: &str = r#"    let n = textureSample(tex0, tex_sampler, uv * 1.35).r;"#;

    replace_exact(s, FOG_SAMPLE_ORIG, FOG_SAMPLE_VR);
}

fn rewrite_hill_old_glass(s: &mut String) {
    const HILL_GLASS_ORIG: &str = r#"    let toward = max(dot(view, sun), 0.0);
    let scatter = behind * (0.03 + 0.07 * pow(toward, 6.0) + 2.0 * pow(toward, 48.0)) * (1.0 - solid)
        * model.custom[5].w;
    // Solid parts are lit like any matt surface facing the viewer.
    if dot(normal, view) > 0.0 { normal = -normal; }
    let front = max(dot(normal, sun), 0.0) * solid * 0.6;
    let lit = dirt.rgb * model.custom[5].rgb * (model.custom[2].rgb + model.custom[1].rgb * (scatter + front));
    // The glass itself: sky at a glancing angle, and the sun where it mirrors into the eye.
    let glance = pow(1.0 - abs(dot(normal, view)), 5.0) * (1.0 - solid) * model.custom[5].w * pane;
    let mirrored = reflect(view, normal);
    // Dirt breaks the mirror up: only the cleaner parts of a pane flash.
    let glint = pow(max(dot(mirrored, sun), 0.0), 220.0) * model.custom[4].z * (1.0 - solid) * pane
        * smoothstep(0.75, 0.2, dirt.a);
    let cover = clamp(dirt.a * model.custom[0].w + model.custom[4].w * (1.0 - solid) * pane, 0.0, 1.0);
    let alpha = clamp(cover + glance * 0.6 + glint, 0.0, 0.97);"#;

    const HILL_GLASS_VR: &str = r#"    let toward = max(dot(view, sun), 0.0);
    let t2 = toward * toward;
    let t6 = t2 * t2 * t2;
    let t12 = t6 * t6;
    let t48 = t12 * t12 * t12 * t12;
    let scatter = behind * (0.03 + 0.07 * t6 + 2.0 * t48) * (1.0 - solid) * model.custom[5].w;
    if dot(normal, view) > 0.0 { normal = -normal; }
    let g1 = 1.0 - abs(dot(normal, view));
    let g2 = g1 * g1;
    let glance = g2 * g2 * g1 * (1.0 - solid) * model.custom[5].w * pane;
    let mirrored = reflect(view, normal);
    let m1 = max(dot(mirrored, sun), 0.0);
    let m2 = m1 * m1;
    let m4 = m2 * m2;
    let m16 = m4 * m4;
    let m32 = m16 * m16;
    let m64 = m32 * m32;
    let glint = m64 * m64 * m64 * m32 * model.custom[4].z * (1.0 - solid) * pane
        * smoothstep(0.75, 0.2, dirt.a);
    let cover = clamp(dirt.a * model.custom[0].w + model.custom[4].w * (1.0 - solid) * pane, 0.0, 1.0);
    let alpha = clamp(cover + glance * 0.6 + glint, 0.0, 0.97);
    if (alpha < 0.015) { return vec4<f32>(0.0); }
    let front = max(dot(normal, sun), 0.0) * solid * 0.6;
    let lit = dirt.rgb * model.custom[5].rgb * (model.custom[2].rgb + model.custom[1].rgb * (scatter + front));"#;

    replace_exact(s, HILL_GLASS_ORIG, HILL_GLASS_VR);
}

fn rewrite_slide_tube_water(s: &mut String) {
    const TUBE_SHEET_ORIG: &str = r#"fn sheet(x: f32, s: f32, t: f32, fine: f32) -> f32 {
    let wander = noise(vec2<f32>(x * 1.3 + 9.2, s * 0.31 - t * 0.6)) - 0.5;
    let xs = x + wander * 0.1;
    let patchy = noise(vec2<f32>(x * 2.1 + 4.0, s * 0.8 - t * 0.3));
    // Noise read along both diagonals gives rhombic cells with no period to beat against
    // the pixel grid, which a true lattice of sines does at a distance.
    let da = s * 9.0 + xs * 24.0;
    let db = s * 9.0 - xs * 24.0;
    let cell = noise(vec2<f32>(da, db)) + 0.5 * noise(vec2<f32>(da * 2.3 + 5.0, db * 2.3 + 1.0));
    let standing = (1.0 - abs(cell / 0.75 - 1.0)) * smoothstep(0.3, 0.75, patchy);
    var h = standing * 0.16 * fine;
    h += noise(vec2<f32>(xs * 7.0, s * 1.3 - t * 2.6)) * 0.34;
    h += noise(vec2<f32>(xs * 19.0 + 7.3, s * 3.1 - t * 4.9 + wander)) * 0.2;
    h += noise(vec2<f32>(xs * 70.0, s * 2.2 - t * 5.5)) * 0.15 * fine;
    h += noise(vec2<f32>(xs * 150.0 + 3.0, s * 5.0 - t * 9.0)) * 0.08 * fine * fine;
    return h;
}"#;

    const TUBE_SHEET_VR: &str = r#"fn sheet(x: f32, s: f32, t: f32, fine: f32) -> f32 {
    let da = s * 9.0 + x * 24.0;
    let db = s * 9.0 - x * 24.0;
    let standing = (1.0 - abs(noise(vec2<f32>(da, db)) * 2.0 - 1.0)) * 0.14 * fine;
    return standing + noise(vec2<f32>(x * 8.5, s * 1.6 - t * 2.8)) * 0.50;
}"#;

    if !s.contains(TUBE_SHEET_ORIG) {
        return;
    }
    replace_exact(s, TUBE_SHEET_ORIG, TUBE_SHEET_VR);
    replace_exact(
        s,
        "    let bank = half * (0.9 + 0.2 * noise(vec2<f32>(s * 0.37, 1.7)) + 0.08 * noise(vec2<f32>(s * 1.9, 5.1)))\n        + (noise(vec2<f32>(s * 9.0, 2.3)) - 0.5) * 0.02;",
        "    let bank_n = noise(vec2<f32>(s * 0.55, 1.7));\n    let bank = half * (0.88 + 0.24 * bank_n);",
    );
    replace_exact(
        s,
        "    let cloud = noise(r.xz / (0.4 + max(r.y, 0.0)) * 1.3 + vec2<f32>(0.3, 0.7));",
        "    let cloud = 0.55;",
    );
    replace_exact(
        s,
        "    let facet = noise(vec2<f32>(x * 85.0, s * 22.0 - t * 14.0)) * noise(vec2<f32>(x * 29.0 + 2.0, s * 9.0 - t * 6.0));\n    let spark = mix(0.12, smoothstep(0.28, 0.62, facet) * 0.65, fine);",
        "    let facet = noise(vec2<f32>(x * 36.0, s * 11.0 - t * 7.0));\n    let spark = mix(0.12, smoothstep(0.35, 0.72, facet) * 0.65, fine);",
    );
    replace_exact(
        s,
        "    let raft = noise(vec2<f32>(x * 3.1 + 1.0, ride * 0.9));\n    let speck = noise(vec2<f32>(x * 65.0, ride * 18.0)) * noise(vec2<f32>(x * 24.0 + 3.0, ride * 7.5 + 1.7));\n    let bar = 0.67 - churn * 0.18 - smoothstep(0.55, 0.85, raft) * 0.12;",
        "    let _ride = ride;\n    let speck = facet * facet;\n    let bar = 0.64 - churn * 0.22;",
    );
    replace_exact(
        s,
        "    let tongue = 0.44 + 0.32 * noise(vec2<f32>(shore * 0.9, 3.3)) + 0.13 * noise(vec2<f32>(shore * 6.0, 8.1)) + 0.04 * noise(vec2<f32>(shore * 31.0, 1.0));\n    let reach = model.custom[3].z * tongue + (noise(vec2<f32>(x * 38.0, shore * 30.0)) - 0.5) * 0.02;",
        "    let _shore = shore;\n    let reach = model.custom[3].z * (0.46 + 0.38 * bank_n);",
    );
}

fn rewrite_slide_tube_lining(s: &mut String) {
    const LINING_HEAD_ORIG: &str = r#"    let hole_uv = vec2<f32>(in.uv.x * lay.x, in.uv.y + model.custom[3].z);
    let crack = textureSample(tex1, tex_sampler, hole_uv);
    var albedo = textureSample(tex0, tex_sampler, vec2<f32>(in.uv.x * lay.x + lay.z, in.uv.y * lay.y + lay.w)).rgb
        * model.custom[3].w;

    // Where sunlight that came in through a hole lands: follow the ray back towards the sun to
    // where it left the tube, and see whether the wall is missing there.
    let rel = in.world_pos - model.custom[4].xyz;
    let p = vec3<f32>(dot(rel, model.custom[5].xyz), dot(rel, model.custom[6].xyz), dot(rel, model.custom[7].xyz));
    let d = vec3<f32>(dot(sun, model.custom[5].xyz), dot(sun, model.custom[6].xyz), dot(sun, model.custom[7].xyz));
    let a2 = max(dot(d.yz, d.yz), 1e-4);
    let b = dot(p.yz, d.yz);
    let reach = (-b + sqrt(max(b * b - a2 * (dot(p.yz, p.yz) - radius * radius), 0.0))) / a2;
    let out = p + d * reach;
    let out_uv = vec2<f32>((model.custom[6].w + out.x) * lay.x, atan2(out.y, -out.z) / tau + model.custom[3].z);
    let gap = textureSampleLevel(tex1, tex_sampler, out_uv, 4.5).a;

    // The broken edge: glass fibre standing out of the laminate, ragged along the weave.
    let weave = noise(vec2<f32>(in.uv.x * 240.0 + in.uv.y * 900.0, in.uv.y * 380.0))
        * 0.6 + noise(vec2<f32>(in.uv.x * 60.0, in.uv.y * 2400.0)) * 0.4;
    let edge = crack.a + (weave - 0.5) * 0.16;
    if (broken > 0.5 && edge < 0.56) {
        discard;
    }
    let frayed = broken * smoothstep(0.82, 0.64, edge);
    // The cut edge of the laminate itself, a finger thick, in shade.
    let core = broken * smoothstep(0.65, 0.62, edge);
    albedo = albedo * mix(vec3<f32>(1.0), crack.rgb * 1.25, broken);"#;

    const LINING_HEAD_VR: &str = r#"    let uv0 = vec2<f32>(in.uv.x * lay.x + lay.z, in.uv.y * lay.y + lay.w);
    if (glow_only > 0.5) {
        let uv0_dx = dpdx(uv0);
        let uv0_dy = dpdy(uv0);
        let facing_g = dot(n, sun);
        var out_glow = vec3<f32>(0.0);
        if (facing_g > -0.42) {
            var albedo_g = textureSampleGrad(tex0, tex_sampler, uv0, uv0_dx, uv0_dy).rgb
                * model.custom[3].w;
            let lamps_g = model.custom[7].w;
            let pigment_g = model.custom[9].rgb;
            albedo_g = mix(albedo_g, pigment_g * (0.15 + 2.0 * dot(albedo_g, vec3<f32>(0.3, 0.5, 0.2))), lamps_g);
            let grey_g = dot(albedo_g, vec3<f32>(0.3, 0.5, 0.2));
            let clear_g = 0.12 + 0.88 * smoothstep(0.02, 0.4, grey_g);
            let vivid_g = max(mix(vec3<f32>(grey_g), albedo_g, 1.9), vec3<f32>(0.0));
            let through_g = mix(vivid_g, pigment_g * (0.35 + 1.5 * grey_g), 0.55) * 1.5;
            let wf_g = clamp((facing_g + 0.45) / 1.45, 0.0, 1.0);
            let wrap_g = wf_g * wf_g;
            let glow_g = 0.4 + 0.55 * model.custom[0].w;
            let sunned_g = mix(vec3<f32>(dot(warm, vec3<f32>(0.33))), warm, 0.5 + 0.5 * model.custom[1].w);
            let tinted_g = through_g * sunned_g;
            let s1_g = max(dot(-to_eye, sun), 0.0);
            let s2_g = s1_g * s1_g;
            let s4_g = s2_g * s2_g;
            let s8_g = s4_g * s4_g;
            let at_sun_g = s8_g * s8_g * s2_g * smoothstep(0.0, 0.4, facing_g);
            let dapple_g = mix(0.68, 0.5, lamps_g);
            let light_g = (tinted_g * (wrap_g * 3.4) + (tinted_g + warm * 0.12) * (at_sun_g * 2.6)) * (dapple_g * clear_g * glow_g);
            out_glow = light_g * 0.4;
        }
        return vec4<f32>(out_glow, 1.0);
    }
    var albedo = textureSample(tex0, tex_sampler, uv0).rgb * model.custom[3].w;
    var gap = 1.0;
    var weave = 0.5;
    var edge = 1.0;
    var frayed = 0.0;
    var core = 0.0;
    if (broken > 0.5) {
        let hole_uv = vec2<f32>(in.uv.x * lay.x, in.uv.y + model.custom[3].z);
        let crack = textureSample(tex1, tex_sampler, hole_uv);
        let rel = in.world_pos - model.custom[4].xyz;
        let p = vec3<f32>(dot(rel, model.custom[5].xyz), dot(rel, model.custom[6].xyz), dot(rel, model.custom[7].xyz));
        let d = vec3<f32>(dot(sun, model.custom[5].xyz), dot(sun, model.custom[6].xyz), dot(sun, model.custom[7].xyz));
        let a2 = max(dot(d.yz, d.yz), 1e-4);
        let b = dot(p.yz, d.yz);
        let reach = (-b + sqrt(max(b * b - a2 * (dot(p.yz, p.yz) - radius * radius), 0.0))) / a2;
        let out = p + d * reach;
        let out_uv = vec2<f32>((model.custom[6].w + out.x) * lay.x, atan2(out.y, -out.z) / tau + model.custom[3].z);
        gap = textureSampleLevel(tex1, tex_sampler, out_uv, 4.5).a;
        weave = noise(vec2<f32>(in.uv.x * 240.0 + in.uv.y * 900.0, in.uv.y * 380.0));
        edge = crack.a + (weave - 0.5) * 0.16;
        if (edge < 0.56) {
            discard;
        }
        frayed = smoothstep(0.82, 0.64, edge);
        core = smoothstep(0.65, 0.62, edge);
        albedo = albedo * (crack.rgb * 1.25);
    }"#;

    if !s.contains(LINING_HEAD_ORIG) {
        return;
    }
    replace_exact(s, LINING_HEAD_ORIG, LINING_HEAD_VR);
    replace_exact(
        s,
        "    let leafy = noise(q * 0.55) * 0.55 + noise(q * 1.7 + vec2<f32>(3.1, 7.7)) * 0.3 + noise(q * 4.3) * 0.15;\n    let trunks = noise(vec2<f32>(q.x * 1.9, q.y * 0.15));\n    let shade = 0.2 + 0.8 * smoothstep(0.42, 0.6, leafy * 0.75 + trunks * 0.25);",
        "    let shade = 0.2 + 0.8 * smoothstep(0.38, 0.62, noise(q * 0.65));",
    );
    replace_exact(
        s,
        "    let wrap = pow(clamp((facing + 0.45) / 1.45, 0.0, 1.0), 1.7);",
        "    let wf = clamp((facing + 0.45) / 1.45, 0.0, 1.0);\n    let wrap = wf * sqrt(wf);",
    );
    replace_exact(
        s,
        "    let at_sun = pow(max(dot(-to_eye, sun), 0.0), 18.0) * smoothstep(0.0, 0.4, facing);",
        "    let s1 = max(dot(-to_eye, sun), 0.0); let s2 = s1 * s1; let s4 = s2 * s2; let s8 = s4 * s4;\n    let at_sun = s8 * s8 * s2 * smoothstep(0.0, 0.4, facing);",
    );
    replace_exact(
        s,
        "    let grazing = pow(1.0 - max(dot(-n, to_eye), 0.0), 4.0);\n    let wet = smoothstep(0.24, 0.08, abs(in.uv.y) + (noise(in.uv * vec2<f32>(3.0, 40.0)) - 0.5) * 0.06);",
        "    let g1 = 1.0 - max(dot(-n, to_eye), 0.0); let g2 = g1 * g1; let grazing = g2 * g2;\n    let wet = smoothstep(0.24, 0.08, abs(in.uv.y));",
    );
}

fn rewrite_then_sky_clouds(s: &mut String) {
    const CLOUDS_ORIG: &str = r#"fn clouds(p: vec2<f32>) -> f32 {
    var sum = 0.0;
    var size = 0.5;
    var q = p;
    for (var i = 0; i < 6; i++) {
        sum += size * noise(q);
        q = vec2<f32>(q.x * 1.6 - q.y * 1.2, q.x * 1.2 + q.y * 1.6) + 7.3;
        size *= 0.5;
    }
    return sum;
}"#;

    const CLOUDS_VR: &str = r#"fn clouds(p: vec2<f32>) -> f32 {
    let q = vec2<f32>(p.x * 1.6 - p.y * 1.2, p.x * 1.2 + p.y * 1.6) + 7.3;
    return 0.67 * noise(p) + 0.33 * noise(q);
}"#;

    replace_exact(s, CLOUDS_ORIG, CLOUDS_VR);
    replace_exact(
        s,
        "    sky += vec3<f32>(1.0, 0.92, 0.74) * (0.55 * pow(near, 24.0) + 5.0 * smoothstep(0.9985, 0.9993, near));\n    let heap = clouds(p);\n    let thick = smoothstep(0.52, 0.74, heap);\n    let shade = smoothstep(0.50, 0.85, clouds(p + sun.xz * 0.16));",
        "    let n2 = near * near; let n4 = n2 * n2; let n8 = n4 * n4;\n    sky += vec3<f32>(1.0, 0.92, 0.74) * (0.55 * (n8 * n8 * n8) + 5.0 * smoothstep(0.9985, 0.9993, near));\n    let heap = clouds(p);\n    let thick = smoothstep(0.52, 0.74, heap);\n    let shade = smoothstep(0.50, 0.85, heap * 0.85 + 0.10);",
    );
}

fn replace_exact(s: &mut String, needle: &str, replacement: &str) {
    if s.contains(needle) {
        *s = s.replace(needle, replacement);
    }
}
