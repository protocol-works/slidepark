//! The shaders of her inside: her flesh between the ribs with the galaxy behind it, the gilt of her
//! bones, her heart, the light that falls in by her blowhole, and what she blows.

/// Her sides from within. `uv` = (how far along her, `0.0..=1.0`, and turns round from her back). Uniform
/// 0 = (how strongly the heart beats now, how far along her that is, between two ribs, seconds), 1 = her
/// heart, 2 = her middle and how large she is, 3 = the blowhole: (how far along her, half its length and
/// half its width in turns and lengths of her, how much light comes in). 1.w = how far she has swollen
/// for whoever struck her ribs. 4.x = how far her mouth is open, 5 = the middle of the hole and half its length in metres,
/// 6 = the way out of it and half its width.
pub const FLESH_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut { return shown(v.pos, unpacked(v.normal_oct), v.uv); }
fn star3(p: vec3<f32>, size: f32, few: f32) -> f32 {
    let i = floor(p);
    let h = vec3<f32>(hash31(i + 3.1), hash31(i + 17.7), hash31(i + 41.3));
    let r = length(fract(p) - 0.25 - 0.5 * h);
    return smoothstep(size, size * 0.15, r) * smoothstep(few, 1.0, hash31(i + 71.9));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    // Where she blows there is a way out.
    let hole = model.custom[3];
    let turn = min(in.uv.y, 1.0 - in.uv.y);
    let off = vec2<f32>((in.uv.x - hole.x) / hole.y, turn / hole.z);
    // Her throat is wider than her brow is high. Through the hole nothing of it is seen beyond the hole, and from outside
    // nothing but what is in the hole. That is so for whoever has come to it: from her tongue its plane is under them.
    let up = model.custom[6];
    let mine = dot(scene.camera_pos.xyz - model.custom[5].xyz, up.xyz);
    let its = dot(in.world_pos - model.custom[5].xyz, up.xyz);
    let at = mix(scene.camera_pos.xyz, in.world_pos, clamp(mine / (mine - its), 0.0, 1.0)) - model.custom[5].xyz;
    let by = vec2<f32>(length(at.xy) / model.custom[5].w, at.z / up.w);
    let parted = its * mine < 0.0 && ((dot(by, by) < 1.0) == (mine < 0.0));
    let there = model.custom[4].y > 0.0;
    if (dot(off, off) < 1.0 || (there && (parted || (its > 0.0 && mine > 0.0)))) { discard; return vec4<f32>(0.0); }
    let away = in.world_pos - scene.camera_pos.xyz;
    let far = length(away);
    let v = away / max(far, 0.01);
    var n = normalize(in.world_normal);
    if (dot(n, v) > 0.0) { n = -n; }
    let t = model.custom[0].w;
    let beat = model.custom[0].x;
    let size = model.custom[2].w;
    // She swims towards -X here.
    let w = in.world_pos - model.custom[2].xyz;
    let own = vec3<f32>(-w.z, w.y, w.x) / size;
    let look = vec3<f32>(-v.z, v.y, v.x);
    let a = in.uv.y * 6.2831853;
    let ring = vec2<f32>(cos(a), sin(a));
    // From one rib to the next: thick where it is fast to them, thin enough to see through between.
    let bay = abs(fract((in.uv.x - FIRST) / model.custom[0].z + 0.5) - 0.5) * 2.0;
    let grain = noise3(own * 2.1);
    // Her throat looks as it does from outside, before her lips.
    let throat = smoothstep(23.0, 12.0, in.world_pos.x + (grain - 0.5) * 6.0);
    if (throat >= 1.0) { return vec4<f32>(gullet(in.world_pos, n, v, far, t, beat, model.custom[4].x), 1.0); }
    let fine = noise3(own * vec3<f32>(9.0, 9.0, 5.0));
    let thin = smoothstep(0.22, 0.80, bay + (grain - 0.5) * 0.7);

    // The night behind it, at its own distance, so that it moves against the ribs.
    var night = cosmos(own * 0.8 + look * 0.5, look, t) * 0.26;
    night += vec3<f32>(0.78, 0.88, 1.0) * star3((own + look * 1.0) * 5.2, 0.095, 0.40) * 3.0;
    night += vec3<f32>(1.0, 0.82, 0.58) * star3((own + look * 1.9) * 3.1 + 9.0, 0.080, 0.40) * 5.5;
    night += vec3<f32>(0.80, 0.86, 1.0) * star3((own + look * 3.2) * 1.9 + 4.0, 0.065, 0.35) * 8.0;

    night *= 1.0 + 1.3 * model.custom[1].w;

    // Vessels in the flesh, finer and finer, that the beat goes along.
    let warp = ring * 1.7 + vec2<f32>(own.z * 0.9, 0.0) + (noise3(own * 1.6 + 7.0) - 0.5) * 1.2;
    let wide = 1.0 - abs(noise2(warp * 1.5 + 3.0) * 2.0 - 1.0);
    let small = 1.0 - abs(noise2(warp * 4.6 + 11.0) * 2.0 - 1.0);
    let vein = smoothstep(0.90, 0.99, wide) + 0.55 * smoothstep(0.90, 0.99, small);
    let comes = 0.5 + 0.5 * sin(t * 0.9666 - abs(in.uv.x - model.custom[0].y) * 26.0);

    let to = model.custom[1].xyz - in.world_pos;
    let d2 = dot(to, to);
    let way = to / sqrt(d2);
    // Folds stand across the light and keep it from one another.
    let broad = vec3<f32>(noise3(own * 7.0), noise3(own * 7.0 + 5.0), noise3(own * 7.0 + 9.0)) - 0.5;
    // And the grain of the skin, as fine as a hand and as a finger, as far as one can make it out.
    let hand = smoothstep(26.0, 6.0, far);
    let finger = smoothstep(9.0, 2.0, far);
    let q = own * vec3<f32>(40.0, 40.0, 24.0);
    let h0 = noise3(q);
    var g0 = 0.5;
    var small_folds = vec3<f32>(0.0);
    var pores = vec3<f32>(0.0);
    if (hand > 0.0) { small_folds = vec3<f32>(h0, noise3(q + 5.0), noise3(q + 9.0)) - 0.5; }
    if (finger > 0.0) {
        g0 = noise3(own * 110.0);
        pores = vec3<f32>(g0, noise3(own * 110.0 + 5.0), noise3(own * 110.0 + 9.0)) - 0.5;
    }
    let nn = normalize(n + broad * 0.5 + small_folds * 0.55 * hand + pores * 0.34 * finger);
    let lit = max(dot(nn, way), 0.0);
    let glow = (0.40 + 0.95 * beat) * 20.0 / (12.0 + d2);
    let flesh = mix(vec3<f32>(0.120, 0.026, 0.050), vec3<f32>(0.200, 0.060, 0.070), grain) * (0.65 + 0.7 * fine) * (1.0 + 0.5 * (h0 - 0.5) * hand + 0.3 * (g0 - 0.5) * finger);
    var c = flesh * vec3<f32>(1.0, 0.50, 0.32) * (lit + 0.06) * glow * 1.5;
    c += flesh * vec3<f32>(0.20, 0.24, 0.70) * 0.11;
    c += vec3<f32>(1.0, 0.22, 0.13) * vein * (0.02 + 0.15 * comes * comes) * (1.0 + model.custom[1].w) * (0.35 + 0.65 * thin);
    // It is wet.
    let r = reflect(v, nn);
    // As broad glints on the folds: a sharp one would run along every crease as a bright thread.
    let r1 = reflect(v, normalize(n + broad * 0.42 + small_folds * 0.16 * hand));
    let drops = 0.35 + 0.65 * smoothstep(0.35, 0.75, h0);
    let sheen = pow(max(dot(r1, way), 0.0), 12.0) * 0.26 + pow(max(dot(r, way), 0.0), 44.0) * 0.40 * drops * hand;
    // The light from outside, round the hole.
    let near = length(off);
    c += (flesh * 1.6 + 0.02) * vec3<f32>(0.62, 0.76, 1.10) * exp(-(near - 1.0) * 1.5) * hole.w * 0.45;
    let through = thin * (0.50 + 0.22 * grain) * smoothstep(0.02, 0.30, abs(dot(n, v)) + 0.05);
    // Far down her it is dark; but her skin is as thin there, and the night goes on behind it.
    let dark = smoothstep(0.50, 0.78, in.uv.x);
    c *= 1.0 - 0.92 * dark;
    c = mix(c, night * (1.0 - 0.35 * dark) + c * 0.25, clamp(through * 1.35, 0.0, 0.92));
    // The wet lies on top of all that, however much shows through from behind.
    c += vec3<f32>(1.0, 0.62, 0.38) * sheen * glow * 0.42 * (1.0 - 0.8 * dark);
    c += vec3<f32>(0.22, 0.30, 0.62) * pow(1.0 - abs(dot(nn, v)), 4.0) * 0.08;
    if (throat > 0.0) { c = mix(c, gullet(in.world_pos, n, v, far, t, beat, model.custom[4].x), throat); }
    return vec4<f32>(c, 1.0);
}
"#;

/// The lip of her blowhole: wet flesh in folds, that the night outside shines on. `uv.x` = eleven times
/// turns round it, `uv.y` = round the lip itself. Uniform 0 = her heart.
pub const LIP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let v = normalize(in.world_pos - scene.camera_pos.xyz);
    var n = normalize(in.world_normal);
    if (dot(n, v) > 0.0) { n = -n; }
    let round = in.uv.x * 0.5711987;
    let p = in.world_pos;
    let fold = 0.5 + 0.5 * sin(round * 17.0 + 1.6 * sin(round * 3.0));
    let pores = noise3(p * 26.0);
    let grain = noise3(p * 5.0) * 0.6 + noise3(p * 12.0) * 0.4;
    let wrinkle = 1.0 - abs(noise2(vec2<f32>(in.uv.x * 7.0, in.uv.y * 1.1) + grain * 0.8) * 2.0 - 1.0);
    let bumps = vec3<f32>(noise3(p * 14.0), noise3(p * 14.0 + 5.0), noise3(p * 14.0 + 9.0)) - 0.5;
    let nn = normalize(n + bumps * 0.55);
    // Pale where it is stretched, dark in its folds.
    var skin = mix(vec3<f32>(0.075, 0.034, 0.085), vec3<f32>(0.235, 0.135, 0.215), grain);
    skin *= (0.30 + 0.70 * smoothstep(0.05, 0.65, fold)) * (1.0 - 0.55 * smoothstep(0.80, 0.98, wrinkle));
    skin *= 0.80 + 0.40 * pores;
    let moon = normalize(vec3<f32>(0.45, 0.80, 0.30));
    var c = skin * vec3<f32>(0.62, 0.74, 1.10) * (0.20 + 0.45 * max(nn.y, 0.0) + 1.10 * max(dot(nn, moon), 0.0));
    let to = model.custom[0].xyz - p;
    c += skin * vec3<f32>(1.0, 0.42, 0.26) * max(dot(nn, normalize(to)), 0.0) * 12.0 / (12.0 + dot(to, to));
    let r = reflect(v, nn);
    c += vec3<f32>(0.70, 0.80, 1.0) * (pow(max(dot(r, moon), 0.0), 36.0) * 0.42 + pow(max(r.y, 0.0), 9.0) * 0.045);
    c += vec3<f32>(0.24, 0.30, 0.55) * pow(1.0 - abs(dot(nn, v)), 4.0) * 0.14;
    return vec4<f32>(c, 1.0);
}
"#;

/// Her ribs and her spine: gilt, bright where it is worn and black in its hollows. `uv.y` = twice the
/// number of the rib and how far down it, `uv.x` = turns round it. Uniform 0 = (where her heart is, how
/// strongly it beats), 1 = (the blowhole, how much of the night comes in there), 8 to 10 = (the number of
/// a rib that was struck, .., how brightly it glows), 11 = (the rib an answer goes out from, how many ribs
/// it has come either way, how brightly they stay lit, how strong it is).
pub const GILT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    let p = in.world_pos;
    // Worn along it, as a banister is: long fine streaks, and pits no larger than a finger.
    let round = abs(in.uv.x * 2.0 - 1.0);
    let pits = noise2(vec2<f32>(round * 11.0 + floor(in.uv.y * 0.5) * 7.0, in.uv.y * 16.0)) * 0.55 + noise2(vec2<f32>(p.x * 41.0 - p.y * 19.0, p.z * 43.0 + p.y * 37.0)) * 0.45;
    var n = normalize(in.world_normal);
    n = normalize(n + (vec3<f32>(noise2(p.yz * 19.0), noise2(p.zx * 19.0), noise2(p.xy * 19.0)) - 0.5) * 0.16);
    let r = reflect(-view, n);
    let gold = vec3<f32>(1.0, 0.62, 0.24);
    // Gilt is left where hands and water wore it bright; the rest has gone black.
    let kept = smoothstep(0.12, 0.70, pits + 0.25 * noise2(vec2<f32>(p.x * 61.0 + p.z * 40.0, p.y * 57.0)) - 0.12);
    let base = mix(vec3<f32>(0.060, 0.042, 0.034), gold, 0.48 + 0.52 * kept);
    let heart = model.custom[0].xyz - p;
    let d2 = dot(heart, heart);
    let way = heart / sqrt(d2);
    let much = (0.32 + 0.75 * model.custom[0].w) * 15.0 / (8.0 + d2);
    // What stands round it in the metal: violet above, embers below.
    var c = base * mix(vec3<f32>(0.34, 0.12, 0.10), vec3<f32>(0.30, 0.22, 0.62), smoothstep(-0.6, 0.7, r.y)) * 0.10;
    c += base * vec3<f32>(1.0, 0.60, 0.38) * max(dot(n, way), 0.0) * much;
    c += base * vec3<f32>(1.0, 0.70, 0.45) * (pow(max(dot(r, way), 0.0), 14.0) * 1.2 + pow(max(dot(r, way), 0.0), 70.0) * 3.0 * kept) * much;
    let out = model.custom[1].xyz - p;
    let o2 = dot(out, out);
    let night = 12.0 / (8.0 + o2) * model.custom[1].w;
    c += (base + 0.05) * vec3<f32>(0.62, 0.76, 1.10) * (max(dot(n, out / sqrt(o2)), 0.0) + 0.7 * pow(max(dot(r, out / sqrt(o2)), 0.0), 12.0)) * night;
    c += base * pow(1.0 - max(dot(n, view), 0.0), 4.0) * 0.16;
    // What was struck glows from within, all the way round.
    let own = floor(in.uv.y * 0.5);
    let down = in.uv.y - own * 2.0;
    var rung = 0.0;
    for (var k = 8; k < 11; k++) {
        let struck = model.custom[k];
        if (abs(struck.x - own) < 0.5) { rung += struck.w; }
    }
    // The answer runs from rib to rib both ways, and what it has passed glows on for a while.
    let answer = model.custom[11];
    let since = answer.y - abs(own - answer.x);
    if (since > 0.0 && own < 29.0) {
        rung += smoothstep(0.0, 1.2, since) * (answer.z + answer.w * exp(-since * 0.11));
    }
    c += mix(vec3<f32>(1.0, 0.30, 0.05), vec3<f32>(1.0, 0.66, 0.26), pow(max(dot(n, view), 0.0), 2.0)) * rung * (0.55 + 0.45 * down) * (0.36 + 0.50 * max(dot(n, view), 0.0));
    return vec4<f32>(c, 1.0);
}
"#;

/// Her heart: glass blown in the shape of one, with a flame in either chamber that shines through it, so
/// that it moves in there as one goes round. `uv` = turns round it and from its top to its foot; from
/// `uv.x` = 4 on, the vessels that lie over it. Uniform 0 = (how strongly it beats, how much it has
/// swollen, seconds).
pub const HEART_WGSL: &str = r#"
// How near the look comes to a flame at `at`, seen from `o` along `d`.
fn flame(o: vec3<f32>, d: vec3<f32>, at: vec3<f32>, tight: vec3<f32>) -> f32 {
    let to = at - o;
    let off = (to - d * dot(to, d)) * tight;
    return exp(-dot(off, off));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let eye = scene.camera_pos.xyz;
    let to_eye = eye - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    var n = normalize(in.world_normal);
    if (dot(n, view) < 0.0) { n = -n; }
    let how = model.custom[0];
    let large = length(model.world[0].xyz);
    let own = (in.world_pos - model.world[3].xyz) / large;
    let o = (eye - model.world[3].xyz) / large;
    let beat = how.x + 0.6 * how.y;
    // Muscle, in bands that wind down to its tip, and the grain of it.
    let a = atan2(own.x, own.z);
    let wound = vec2<f32>(a * 2.2 + own.y * 2.6, own.y * 0.9);
    let band = noise2(wound * vec2<f32>(3.0, 1.2)) * 0.6 + noise2(wound * vec2<f32>(9.0, 2.0) + 4.0) * 0.4;
    let grain = noise2(own.xy * 31.0 + own.z * 17.0) * 0.5 + noise2(own.zy * 74.0 + own.x * 30.0) * 0.5;
    n = normalize(n + (vec3<f32>(noise2(own.yz * 24.0), noise2(own.zx * 24.0), noise2(own.xy * 24.0)) - 0.5) * 0.22);
    let round = max(dot(n, view), 0.0);
    // The two flames, and what is left of them by the time they have come through it: least where
    // one looks along the wall.
    let sway = vec3<f32>(0.03 * sin(how.z * 0.7), 0.05 * sin(how.z * 0.9 + 1.0), 0.03 * cos(how.z * 0.6));
    let one = flame(o, -view, vec3<f32>(-0.20, -0.30, 0.28) + sway, vec3<f32>(2.0, 1.35, 2.0));
    let two = flame(o, -view, vec3<f32>(0.18, 0.02, -0.46) - sway, vec3<f32>(2.6, 1.9, 2.6));
    let wall = (0.30 + 0.70 * round) * (0.62 + 0.55 * band) * (0.86 + 0.28 * grain);
    let light = (one + 0.72 * two) * wall * (0.40 + 0.62 * beat);
    var c = vec3<f32>(0.070, 0.006, 0.010) * (0.5 + band);
    c += vec3<f32>(0.62, 0.035, 0.012) * light;
    c += vec3<f32>(1.0, 0.30, 0.050) * light * light * 1.25;
    c += vec3<f32>(1.0, 0.78, 0.45) * pow(light, 4.0) * 1.6;
    if (in.uv.x > 3.5) {
        // Dark cords, and the light behind them round their edges.
        c = c * 0.16 + vec3<f32>(0.055, 0.004, 0.012) + vec3<f32>(1.0, 0.16, 0.06) * pow(1.0 - round, 2.0) * (0.10 + 0.5 * light);
    }
    c += vec3<f32>(1.0, 0.14, 0.08) * pow(1.0 - round, 3.0) * (0.10 + 0.14 * beat);
    // It is wet, and she is violet round it.
    let r = reflect(-view, n);
    c += vec3<f32>(0.55, 0.62, 1.0) * (pow(max(dot(r, normalize(vec3<f32>(-0.75, 0.62, 0.1))), 0.0), 90.0) * 0.8 + pow(max(r.y, 0.0), 5.0) * 0.045);
    return vec4<f32>(c, 1.0);
}
"#;

/// The light of the moon that falls in by the hole. `uv.x` = across it, `uv.y` = down it. Uniform 0.x =
/// how much, .y = seconds.
pub const SHAFT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = length(in.world_pos - scene.camera_pos.xyz);
    let t = model.custom[0].y;
    let edge = pow(max(1.0 - abs(in.uv.x), 0.0), 1.6);
    let dust = 0.55 + 0.9 * pow(noise2(vec2<f32>(in.uv.x * 3.0 + in.uv.y * 0.8, in.uv.y * 4.0 + t * 0.10)), 2.0);
    let much = edge * smoothstep(0.0, 0.06, in.uv.y) * pow(1.0 - in.uv.y, 1.5) * dust * smoothstep(2.0, 7.0, far) * smoothstep(0.05, 0.55, abs(dot(normalize(in.world_normal), normalize(in.world_pos - scene.camera_pos.xyz))));
    return vec4<f32>(vec3<f32>(0.40, 0.55, 0.95) * much * model.custom[0].x, 1.0);
}
"#;

/// The stars she blows. `pos` = three numbers of its own. Uniform 0 = (seconds, how high it goes, how
/// wide it is at the top, how large one is), 1 = where it comes from, 2 = the way up, 3 = to the side.
pub const SPOUT_WGSL: &str = r#"
struct Drop {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) look: vec2<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Drop {
    let how = model.custom[0];
    let life = fract(how.x / 5.2 * (0.8 + 0.4 * v.pos.y) + v.pos.z);
    let a = v.pos.x * 6.2831853;
    // Up fast, slower and slower, then over and down again outside.
    let up = 1.0 - pow(1.0 - min(life * 1.5, 1.0), 2.0) - pow(max(life - 0.45, 0.0), 2.0) * 2.4;
    let wide = 1.10 * sqrt(fract(v.pos.y * 3.7 + v.pos.x * 1.3)) + how.z * pow(life, 1.5) * (0.35 + 0.65 * v.pos.y);
    let side = model.custom[3].xyz;
    let over = normalize(cross(side, model.custom[2].xyz));
    let p = model.custom[1].xyz + model.custom[2].xyz * (up * how.y * (0.55 + 0.45 * v.pos.y)) + (side * cos(a) + over * sin(a)) * wide;
    let way = normalize(p - scene.camera_pos.xyz);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let top = cross(right, way);
    let far = length(p - scene.camera_pos.xyz);
    let own = how.w * (0.3 + 1.4 * pow(fract(v.pos.y * 17.0 + v.pos.x * 5.0), 3.0));
    let size = max(own, far * 0.0030);
    let there = smoothstep(0.0, 0.05, life) * smoothstep(1.0, 0.62, life) * smoothstep(0.35, 1.3, far);
    var out: Drop;
    out.clip_pos = scene.view_proj * vec4<f32>(p + (right * v.uv.x + top * v.uv.y) * size, 1.0);
    out.at = v.uv;
    out.look = vec2<f32>(there * min(own / size, 1.0), fract(v.pos.z * 7.7));
    return out;
}
@fragment
fn fs_main(in: Drop) -> @location(0) vec4<f32> {
    let r = length(in.at);
    let edge = max(1.0 - r, 0.0);
    let light = exp(-r * r * 60.0) * 3.2 + exp(-r * 5.0) * 0.5 * edge;
    return vec4<f32>(mix(vec3<f32>(0.45, 0.70, 1.0), vec3<f32>(1.0, 0.72, 0.36), in.look.y) * light * in.look.x, 1.0);
}
"#;

/// The vapour that shuts the tube as long as one is not in it. Uniform 0 = (how much there is, whether it
/// has a colour of its own), 1 = that.
pub const PLUG_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let there = smoothstep(0.35, 2.2, far) * smoothstep(1.0, 0.7, length(in.uv)) * model.custom[0].x;
    return vec4<f32>(mix(scene.fog_color.rgb, model.custom[1].rgb, model.custom[0].y), there);
}
"#;

/// The light in the air round her heart. Uniform 0 = where it is, and how brightly it shines.
pub const HALO_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let middle = model.custom[0].xyz;
    let way = normalize(middle - scene.camera_pos.xyz);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let up = cross(right, way);
    let at = sign(v.uv);
    return shown(middle - way * 2.6 + (right * at.x + up * at.y) * 8.5, -way, at);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    let far = distance(scene.camera_pos.xyz, model.custom[0].xyz);
    let much = (0.35 + 0.85 * model.custom[0].w) * smoothstep(5.0, 18.0, far);
    let rays = 0.85 + 0.30 * noise2(vec2<f32>(atan2(in.uv.y, in.uv.x) * 3.0, scene.time.x * 0.12));
    let glow = (exp(-r * 4.2) * 0.42 + exp(-r * r * 34.0) * 0.25) * rays * smoothstep(1.0, 0.55, r);
    return vec4<f32>(vec3<f32>(1.0, 0.40, 0.17) * glow * much, 1.0);
}
"#;

/// In place of [`VEIL_WGSL`](crate::zones::deep_sky::looks::sky::VEIL_WGSL) for what is outside: once one sees no further
/// than a few metres it is as white as the air, and be it right before the eye.
pub const LOST_WGSL: &str = r#"
fn veil(far: f32) -> f32 {
    let deep = scene.fog_params.y;
    let there = smoothstep(30.0, 12.0, deep) * step(0.01, deep);
    return there * max(clamp((far - scene.fog_params.x) / max(deep, 0.01), 0.0, 1.0), smoothstep(25.0, 6.5, deep));
}
fn veiled(color: vec3<f32>, far: f32) -> vec3<f32> { return mix(color, scene.fog_color.rgb, veil(far)); }
"#;

/// And for the tube: real mist, that takes the same share of what is left with every metre and ends nowhere.
pub const THINS_WGSL: &str = r#"
fn veil(far: f32) -> f32 {
    let deep = scene.fog_params.y;
    return smoothstep(30.0, 12.0, deep) * step(0.01, deep) * (1.0 - exp(-4.5 * max(far - scene.fog_params.x, 0.0) / max(deep, 0.01)));
}
fn veiled(color: vec3<f32>, far: f32) -> vec3<f32> { return mix(color, scene.fog_color.rgb, veil(far)); }
"#;

/// The mist that thickens about whoever goes into the bank: soft heads of it that drift past. `pos` = where one hangs, `uv` = the
/// corner. Uniform 0 = (seconds, how thick it has got).
pub const MIST_WGSL: &str = r#"
struct Head {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) at: vec2<f32>,
    @location(1) own: vec3<f32>,
};
@vertex
fn vs_main(v: VertIn) -> Head {
    let one = hash22(v.pos.xz * 7.3 + v.pos.y);
    let how = model.custom[0];
    let p = v.pos + vec3<f32>(sin(how.x * 0.21 + one.x * 6.3), 0.5 * sin(how.x * 0.17 + one.y * 6.3), cos(how.x * 0.19 + one.x * 5.0)) * 0.5;
    let way = p - scene.camera_pos.xyz;
    let far = length(way);
    let right = normalize(cross(way, vec3<f32>(0.0, 1.0, 0.0)));
    let top = normalize(cross(right, way));
    let corner = sign(v.uv);
    let size = 1.5 + 2.2 * one.y;
    var out: Head;
    out.clip_pos = scene.view_proj * vec4<f32>(p + (right * corner.x + top * corner.y) * size, 1.0);
    out.at = corner;
    // None comes up as a sheet before the eye, and none is there before the air is thick enough for it.
    out.own = vec3<f32>(one, smoothstep(0.7, 3.2, far) * smoothstep(0.02, 0.45, how.y - 0.25 * one.x) * smoothstep(34.0, 20.0, far));
    return out;
}
@fragment
fn fs_main(in: Head) -> @location(0) vec4<f32> {
    let r = length(in.at);
    let q = in.at * 1.5 + in.own.xy * 40.0;
    let t = model.custom[0].x * 0.10;
    let wool = noise2(q + t) * 0.52 + noise2(q * 2.3 - t) * 0.30 + noise2(q * 5.1 + 7.0) * 0.18;
    let there = smoothstep(1.0, 0.0, r + (wool - 0.5) * 0.9) * in.own.z;
    let lit = 0.93 + 0.16 * smoothstep(-0.8, 0.9, in.at.y + (wool - 0.5) * 1.6);
    return vec4<f32>(scene.fog_color.rgb * lit + vec3<f32>(0.10, 0.11, 0.15) * (1.0 - smoothstep(0.30, 0.62, model.custom[0].y)), there * 0.55);
}
"#;

/// The vapour that is left before the end of the ride: as much as there would be up to the wall of the tube beyond it.
/// Uniform 0.x = how much wider than that it is.
pub const AHEAD_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = distance(scene.camera_pos.xyz, in.world_pos);
    let wall = far / clamp(length(in.uv) * model.custom[0].x, 0.05, 1.0);
    return vec4<f32>(scene.fog_color.rgb, veil(wall));
}
"#;
