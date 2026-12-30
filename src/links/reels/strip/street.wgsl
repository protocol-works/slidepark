// The street round the film. 4 = the middle of the sky and its size, 5 = the moon and its size,
// 6 = (it goes soft from, to, half its width).
fn lampglow(at: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    // Five lamps, left and right by turns; no more than two are ever near.
    var sum = 0.0;
    let i = clamp(round((at.x - 8.0) / 7.5), 0.0, 4.0);
    for (var k = -1; k <= 1; k++) {
        let j = i + f32(k);
        let on = step(-0.5, j) * step(j, 4.5);
        let side = select(1.0, -1.0, fract(j * 0.5) < 0.25);
        let d = vec3<f32>(8.0 + j * 7.5, 2.6, side * 4.55) - at;
        let r2 = dot(d, d);
        sum += on * max(dot(n, d) * inverseSqrt(r2), 0.0) / (1.0 + r2 * 0.32);
    }
    return vec3<f32>(1.0, 0.62, 0.30) * sum;
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let away = normalize(eye - at);
    let n = normalize(turned(in.world_normal));
    let s = in.uv.x;
    let u = in.uv.y;
    let half = model.custom[6].z;
    let high = abs(u) - half;
    let wall = smoothstep(-0.12, 0.12, high);
    let moon = normalize(model.custom[5].xyz - at);

    let hp = vec2<f32>(s * sign(u) / 24.0 + select(0.0, 0.37, u > 0.0), 1.0 - high / 12.4);
    let house = textureSample(tex0, tex_sampler, hp).rgb;
    let gp = vec2<f32>(s, u) / 2.6;
    let stone = textureSample(tex1, tex_sampler, gp).rgb;
    let h = textureSample(tex2, tex_sampler, gp).r;
    let hx = dpdx(h);
    let hy = dpdy(h);
    let px = dpdx(at);
    let py = dpdy(at);
    let cell = hash22(floor(vec2<f32>(s * sign(u) / 3.05 + 0.1, high / 3.6)) + 5.0);

    let soft = smoothstep(0.0, 1.0, (s - model.custom[6].x) / (model.custom[6].y - model.custom[6].x) * 1.5 - 0.25
        + (fbm2(vec2<f32>(s * 0.35, u * 0.35)) - 0.5) * 0.9);

    // Stone at night: the moon from ahead, the lamps, and what light comes off the film.
    var m = n;
    let g1 = cross(py, n);
    let g2 = cross(n, px);
    let det = dot(px, g1);
    m = normalize(abs(det) * n - sign(det) * (hx * g1 + hy * g2) * 0.05 * (1.0 - wall));
    let film = vec3<f32>(1.0, 0.88, 0.68) * 0.62 / (1.0 + pow(max(length(at.yz) - 1.2, 0.0), 2.0) * 0.22)
        * smoothstep(8.0, 16.0, s);
    let sky = vec3<f32>(0.075, 0.098, 0.138) * (0.6 + 0.4 * n.y);
    let light = sky + vec3<f32>(0.10, 0.125, 0.165) * max(dot(m, moon), 0.0) + lampglow(at, m) * 1.5 + film;
    var c = mix(stone, house, wall) * light;
    // Wet between the stones.
    let wet = (1.0 - wall) * (1.0 - smoothstep(0.35, 0.65, h) * 0.7);
    c += vec3<f32>(0.5, 0.58, 0.7) * gloss(m, moon, away, 0.30) * wet * 1.2;
    // Somebody is still up behind a few of the windows: only the panes light up, which are dark.
    let pane = smoothstep(0.09, 0.03, max(house.r, house.g)) * wall * smoothstep(3.6, 4.4, high);
    c += vec3<f32>(1.0, 0.58, 0.24) * pane * step(0.72, cell.x) * 0.5;

    // Velvet and a silken sea.
    let rim = pow(1.0 - max(dot(n, away), 0.0), 2.6);
    let fold = clamp(0.5 + 0.5 * n.x, 0.0, 1.0);
    let valley = smoothstep(0.0, 0.75, abs(n.z));
    let nap = 0.82 + 0.34 * noise2(vec2<f32>(s * 18.0, high * 4.5));
    var velvet = vec3<f32>(0.32, 0.055, 0.060) * nap * (0.28 + 1.55 * pow(max(dot(n, moon), 0.0), 1.4)) * (0.45 + 0.55 * valley)
        + vec3<f32>(0.30, 0.095, 0.105) * rim * (0.45 + 0.55 * fold);
    // Gilded brocade hem band near the bottom of the stage curtain.
    let hem = smoothstep(0.14, 0.04, abs(high - 0.55)) * (0.65 + 0.35 * sin(s * 24.0));
    velvet = mix(velvet, vec3<f32>(0.58, 0.38, 0.14) * (0.45 + 0.85 * max(dot(n, moon), 0.0)), hem * 0.75);
    velvet *= 0.38 + 0.62 * smoothstep(12.4, 2.0, high);
    let ripple = noise2(vec2<f32>(s * 3.1 + scene.time.x * 0.4, u * 2.2)) - noise2(vec2<f32>(s * 3.1 + 0.35 + scene.time.x * 0.4, u * 2.2));
    let w = normalize(n + vec3<f32>(ripple * 0.5, 0.0, ripple * 0.25));
    let glance = pow(1.0 - max(dot(w, away), 0.0), 4.0);
    var sea = vec3<f32>(0.006, 0.026, 0.034) + vec3<f32>(0.02, 0.075, 0.085) * max(dot(w, moon), 0.0);
    sea += vec3<f32>(0.60, 0.68, 0.74) * (gloss(w, moon, away, 0.28) * 1.3 + glance * 0.05);
    let crest = smoothstep(0.13, 0.34, at.y + 0.85 + 1.35);
    sea += vec3<f32>(0.34, 0.40, 0.42) * crest * smoothstep(0.45, 0.8, fbm2(vec2<f32>(s * 5.0, u * 2.0))) * 0.5;
    c = mix(c, mix(sea, velvet * (0.7 + 0.5 * fold), wall), soft);

    // Night air.
    let d = distance(eye, at);
    c = mix(c, vec3<f32>(0.020, 0.030, 0.046), 1.0 - exp(-d * 0.013));
    let skyline = 1.0 - smoothstep(0.0, 6.0, s - 2.0);
    c *= 1.0 - skyline;
    return vec4<f32>(c, 1.0);
}
