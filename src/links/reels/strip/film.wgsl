// Film, lit from behind; further on a wave of cloth.
// 4 = (where it starts, ends, the splice), 5 = (the wave lifts from, to, closes from, to),
// 6 = (half width in the tube, of the wave left, right), 7 = (the crown opens from, to).

// How much of a stretch `b` long around `x` lies in marks that are `w` wide and one metre `pitch`
// apart: sharp up close and when still, a streak when it rushes by.
fn marks(x: f32, pitch: f32, w: f32, b: f32) -> f32 {
    let p = x / pitch + 0.5 * w / pitch;
    let d = w / pitch;
    let h = max(b / pitch, 1e-3) * 0.5;
    let i1 = floor(p + h) * d + min(fract(p + h), d);
    let i0 = floor(p - h) * d + min(fract(p - h), d);
    return clamp((i1 - i0) / (2.0 * h), 0.0, 1.0);
}
// One row of sprocket holes, `row` = (its middle, half its height).
fn holes(at: vec2<f32>, row: vec2<f32>, pitch: f32, w: f32, b: f32) -> f32 {
    let x = (fract(at.x / pitch + 0.5) - 0.5) * pitch;
    let sharp = smoothstep(0.012, -0.012, slot(vec2<f32>(x, at.y - row.x), vec2<f32>(w * 0.5, row.y), 0.045));
    let streak = marks(at.x, pitch, w, b) * smoothstep(row.y + 0.02, row.y - 0.03, abs(at.y - row.x));
    return mix(sharp, streak, smoothstep(0.02, 0.1, b));
}
// Frame `k` of the film at `q`, 0 to 1 to the right and up.
fn shot(q: vec2<f32>, k: f32, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let n = ((i32(k) % 16) + 16) % 16;
    let c = vec2<f32>(f32(n % 4), f32(n / 4));
    let p = clamp(vec2<f32>(q.x, 1.0 - q.y), vec2<f32>(0.01), vec2<f32>(0.99));
    return textureSampleGrad(tex0, tex_sampler, (c + p) / 4.0, dx / 4.0, dy / 4.0).r;
}
fn moving(q: vec2<f32>, k: f32, dx: vec2<f32>, dy: vec2<f32>) -> f32 {
    let a = floor(k);
    return mix(shot(q, a, dx, dy), shot(q, a + 1.0, dx, dy), smoothstep(0.55, 1.0, k - a));
}

@fragment
fn fs_main(in: VertOut, @builtin(front_facing) front: bool) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let s = in.uv.x;
    let u = in.uv.y;
    let px = max(fwidth(s), 0.004);
    let pu = max(fwidth(u), 0.004);
    let gx = vec2<f32>(dpdx(s), dpdy(s));
    let gu = vec2<f32>(dpdx(u), dpdy(u));
    let rider = model.custom[3];
    let away = normalize(eye - at);
    var n = normalize(turned(in.world_normal));
    if (dot(n, away) < 0.0) { n = -n; }

    let ends = min(s - model.custom[4].x + 4.6, model.custom[4].y + 4.6 - s);
    let skin = covers(at, clamp(ends / 5.0, 0.0, 1.0));

    let lift = smoothstep(model.custom[5].x, model.custom[5].y, s) * (1.0 - smoothstep(model.custom[5].z, model.custom[5].w, s));
    let open = smoothstep(model.custom[7].x, model.custom[7].y, s);
    let wide = model.custom[6].x + (select(model.custom[6].y, model.custom[6].z, u > 0.0) - model.custom[6].x) * lift;
    let edge = wide - abs(u);

    // What is beside the rider is a streak, what is ahead of them stands sharp.
    let near = smoothstep(2.6, 0.9, abs(s - rider.x));
    // The film runs too, a little slower than the trolley: so its holes pass by slowly enough to be
    // seen, and never flash.
    let f = s - 0.8 * rider.x;
    let blur = max(px, min(abs(rider.z) / 60.0, 0.10) * 0.2 * near);
    let after = smoothstep(-px, px, s - model.custom[4].z - u * 0.12);

    // The sprocket holes and the picture, on the floor before the splice and up the side after it.
    let hb = holes(vec2<f32>(f, abs(u)), vec2<f32>(2.29, 0.095), 0.54, 0.22, blur) + holes(vec2<f32>(f, abs(u)), vec2<f32>(0.88, 0.095), 0.54, 0.22, blur);
    let ha = holes(vec2<f32>(f, u), vec2<f32>(0.76, 0.115), 0.66, 0.27, blur) + holes(vec2<f32>(f, u), vec2<f32>(3.78, 0.115), 0.66, 0.27, blur)
        + holes(vec2<f32>(f, -u), vec2<f32>(1.76, 0.13), 0.66, 0.27, blur);
    let hole = mix(hb, ha, after);

    // Before the splice a row of pictures stands along each side, for whoever looks ahead.
    let hand = select(1.0, -1.0, u > 0.0);
    let fb = f / 1.6 - 0.5 + 0.25 * hand;
    let kb = floor(fb);
    let qb = vec2<f32>(0.5 + (fract(fb) - 0.5) * hand, (abs(u) - 1.03) / 1.11);
    let fa = f / 2.6;
    let ka = floor(fa);
    let qa = vec2<f32>(fract(fa), (u - 1.1) / 2.35);
    let pb = moving(qb, kb + rider.y, vec2<f32>(gx.x / 1.6, gu.x / 1.11), vec2<f32>(gx.y / 1.6, gu.y / 1.11));
    let pa = moving(qa, ka + rider.y * 0.8, vec2<f32>(gx.x / 2.6, gu.x / 2.35), vec2<f32>(gx.y / 2.6, gu.y / 2.35));
    let inb = smoothstep(0.545 + pu, 0.545 - pu, abs(abs(u) - 1.585)) * (1.0 - marks(f + 0.8 - 0.4 * hand, 1.6, 0.07, max(blur, px)));
    let ina = smoothstep(1.17 + pu, 1.17 - pu, abs(u - 2.275)) * (1.0 - marks(f, 2.6, 0.09, max(blur * 0.4, px)));
    let picture = mix(pb * inb, pa * ina, after);

    // The projector's lamp behind it is never quite even.
    let lamp = 0.80 + 0.35 * noise2(vec2<f32>(s * 0.35, u * 0.6));
    let warm = vec3<f32>(1.0, 0.90, 0.74);
    let grain = hash21(floor(vec2<f32>(s, u) * 420.0)) - 0.5;
    var c = vec3<f32>(0.012, 0.011, 0.010) + warm * pow(picture, 1.5) * 0.80 * lamp * (1.0 + grain * 0.12);
    // Light creeps round the holes into the film.
    let halo = mix(holes(vec2<f32>(f, abs(u)), vec2<f32>(2.29, 0.16), 0.54, 0.32, blur + 0.22) + holes(vec2<f32>(f, abs(u)), vec2<f32>(0.88, 0.16), 0.54, 0.32, blur + 0.22), ha * 0.5, after);
    // Numbers, edge-code ticks and a 1936 variable-area optical soundtrack stripe along the margin.
    let tick = marks(f, 1.6, 0.03, max(blur, px)) * smoothstep(0.03, 0.02, abs(abs(u) - 0.70)) + marks(f + 0.4, 1.6, 0.16, max(blur, px)) * smoothstep(0.022, 0.012, abs(abs(u) - 0.70));
    let wave_amp = 0.014 + 0.030 * (0.5 + 0.5 * sin(f * 19.0 + sin(f * 5.3) * 2.4)) * (0.4 + 0.6 * noise2(vec2<f32>(f * 8.0, 1.7)));
    let track = smoothstep(wave_amp + pu, wave_amp - pu, abs(abs(u) - 0.99)) * (1.0 - after) * smoothstep(0.12, 0.02, pu);
    c += vec3<f32>(0.90, 0.55, 0.22) * tick * 0.55 * (1.0 - after);
    c += warm * track * 0.28 * lamp;
    c += vec3<f32>(0.13, 0.078, 0.038) * halo * lamp;
    let side = at.y - eye.y;
    c = mix(c, warm * (0.74 + 0.10 * side) * (0.62 + 0.45 * lamp) * (1.0 - 0.22 * near), hole);
    // Scratches, along the film as they always are.
    let worn = smoothstep(0.80, 0.98, noise2(vec2<f32>(u * 46.0, s * 0.11))) * smoothstep(0.35, 0.7, noise2(vec2<f32>(u * 9.0, s * 0.5)));
    c += warm * worn * 0.035 * (1.0 - hole);

    // It is glossy: the floor of the channel shows the bright holes of its sides as long bars.
    let r = reflect(-away, n);
    let toward = select(-1.0, 1.0, r.z > 0.0);
    let t = (1.18 - at.z * toward) / max(abs(r.z), 0.05);
    let hit = at + r * t;
    let bar = holes(vec2<f32>(hit.x - 0.8 * rider.x, hit.y + 0.79 + 1.02), vec2<f32>(2.29, 0.12), 0.54, 0.22, blur + 0.04 + t * 0.02) * 1.6;
    let fresnel = 0.05 + 0.95 * pow(1.0 - max(dot(n, away), 0.0), 5.0);
    let flat_floor = smoothstep(0.85, 0.98, n.y) * open * (1.0 - lift);
    c += warm * bar * (0.10 + fresnel) * flat_floor * smoothstep(6.0, 2.0, t) * 0.9;
    // The moon over the street, and the sky, on what is wet and black.
    let moon = normalize(vec3<f32>(0.90, 0.34, -0.27));
    c += vec3<f32>(0.50, 0.58, 0.72) * (min(gloss(n, moon, away, 0.24), 1.1) * 0.55 + fresnel * 0.05) * open;

    // The splice: a bright cut, and the tape over it.
    let cut = s - model.custom[4].z - u * 0.12;
    let tape = smoothstep(0.17, 0.165, abs(cut));
    c = mix(c, c * 0.75 + warm * 0.055 * (0.8 + 0.4 * noise2(vec2<f32>(s * 14.0, u * 5.0))), tape);
    c = mix(c, warm * 0.75, smoothstep(0.016 + px * 0.5, 0.004, abs(cut)));

    // The wave: the pictures wash out, and what they were on is silk with the moon behind it.
    let wash = smoothstep(0.0, 1.0, (s - 45.0) / 8.0 + (fbm2(vec2<f32>(s * 0.9, u * 0.8)) - 0.5) * 1.1);
    let high = clamp((at.y + 0.8) / 3.0, 0.0, 1.0);
    let run = noise2(vec2<f32>(s * 1.1 - u * 0.5, u * 3.2 - scene.time.x * 0.5));
    let foam = smoothstep(0.60, 0.86, fbm2(vec2<f32>(s * 1.5 + run, u * 5.0 - scene.time.x * 0.35)) + high * 0.16);
    let weave = 0.88 + 0.24 * noise2(vec2<f32>(s * 60.0, u * 4.0));
    let behind = max(dot(-n, moon), 0.0) * 0.6 + high * 0.55;
    var silk = mix(vec3<f32>(0.006, 0.018, 0.025), vec3<f32>(0.060, 0.155, 0.165), behind * behind) * weave;
    silk += vec3<f32>(0.55, 0.66, 0.70) * foam * (0.03 + 0.20 * high);
    silk += vec3<f32>(0.62, 0.74, 0.86) * (min(gloss(n, moon, away, 0.34), 1.2) * 0.8 + fresnel * 0.07);
    silk *= 0.55 + 0.8 * run;
    c = mix(c, silk, wash);

    // Its edge goes to threads.
    let thread = noise2(vec2<f32>(s * 95.0, u * 2.6)) * 0.45 + noise2(vec2<f32>(s * 31.0 + sin(u * 3.0), u * 1.3)) * 0.35 + noise2(vec2<f32>(s * 3.1, 2.0)) * 0.3;
    let frayed = wash * lift;
    let bare = edge - frayed * (thread * 0.62 - 0.05);
    c += vec3<f32>(0.40, 0.46, 0.48) * frayed * smoothstep(0.30, 0.0, bare) * 0.30;
    if (skin < 0.0 || bare < 0.0) { discard; }
    // Where it lies on the tube there is a thin dark line round it.
    c *= mix(1.0, 0.35, smoothstep(0.07, 0.0, skin) * smoothstep(1.0, 0.9, clamp(ends / 5.0, 0.0, 1.0)));
    return vec4<f32>(c, 1.0);
}
