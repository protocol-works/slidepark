@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let rider = model.custom[3];
    let lens = model.custom[4].z;
    let jam = model.custom[6].x;
    let span = distance(at, eye);
    let way = (at - eye) / max(span, 1e-3);
    let n = normalize(turned(in.world_normal));

    // The haze between here and there. The steps are short up close, where it is seen best.
    var c = vec3<f32>(0.0);
    var clear = 1.0;
    let shake = hash21(in.clip_pos.xy);
    var before = 0.0;
    for (var i = 0; i < 10; i++) {
        let k = (f32(i) + 0.25 + 0.5 * shake) / 10.0;
        let t = span * k * k;
        let step_ = span * (f32(i) + 1.0) * (f32(i) + 1.0) / 100.0 - before;
        before += step_;
        let p = eye + way * t;
        let r = wide_at(p.x);
        let q = p.zy / r;
        let on = smoothstep(0.0, 5.0, p.x) * smoothstep(lens + 1.0, lens - 4.0, p.x);
        let smoke = noise3(p * vec3<f32>(0.55, 0.9, 0.9) + vec3<f32>(0.0, -rider.w * 0.10, rider.w * 0.06));
        let thick = on * (0.026 + 0.085 * smoothstep(0.35, 0.85, smoke)) * smoothstep(1.0, 0.86, length(q)) * smoothstep(0.4, 2.2, t);
        var ray = film_at(q, 0.0, 4.0) * hats(q);
        // Past the jam there is no film any more, only the lamp.
        ray = select(ray, vec3<f32>(0.56, 0.44, 0.27) * hats(q) * (0.55 + 0.9 * noise2(q * 5.0 + 3.0)), p.x > jam);
        let a = 1.0 - exp(-thick * step_);
        c += clear * a * ray * 1.5;
        clear *= 1.0 - a;
    }

    // Veils of it, where the whole picture hangs.
    for (var k = 0; k < 7; k++) {
        let x = 12.0 + f32(k) * 7.0;
        let t = (x - eye.x) / max(way.x, 1e-3);
        let p = eye + way * t;
        let r = wide_at(x);
        let q = p.zy / r;
        let far = x - eye.x;
        let seen = smoothstep(0.6, 5.0, far) * smoothstep(34.0, 12.0, far) * step(t, span + 0.4) * step(0.02, way.x) * step(x, jam - 3.0);
        let ragged = fbm2(q * 2.3 + vec2<f32>(f32(k) * 7.0, rider.w * 0.08));
        let mask = smoothstep(0.02, 0.40, 1.0 - length(q) + (ragged - 0.5) * 0.55);
        let pic = film_at(q, f32(k), clamp(log2(max(far, 1.0)) * 0.6, 0.0, 3.0)) * hats(q);
        let lines = 0.94 + 0.06 * noise2(vec2<f32>(q.x * 90.0, f32(k)));
        c += clear * mask * seen * pic * 0.52 * (0.55 + 0.75 * ragged) * lines;
        clear *= 1.0 - mask * seen * 0.35;
    }

    // The lens, straight ahead, as bright as one may look at.
    let to = normalize(vec3<f32>(lens, 0.0, 0.0) - eye);
    let off = acos(clamp(dot(way, to), -1.0, 1.0));
    let there = smoothstep(lens - 1.0, lens - 16.0, eye.x) * smoothstep(1.0, 9.0, eye.x);
    c += vec3<f32>(1.0, 0.90, 0.70) * (0.55 * exp(-off * 26.0) + 0.16 * exp(-off * 5.0)) * there * clear;

    // In the lens: black barrel, ground threads, brass rings.
    let s = in.uv.x;
    let px = fwidth(s);
    let inside = smoothstep(lens - 3.0, lens - 0.5, s);
    let thread = 0.5 + 0.10 * sin(s * 42.0) * smoothstep(0.05, 0.012, px);
    let behind = exp(-max(s - lens, 0.0) / 2.6);
    let ahead = exp(-max(model.custom[4].y - s, 0.0) / 3.2);
    let rim = pow(1.0 - abs(dot(n, way)), 2.0);
    var barrel = vec3<f32>(0.016, 0.015, 0.014) * (0.6 + 0.8 * thread);
    barrel += vec3<f32>(0.30, 0.24, 0.155) * behind * thread * (0.10 + 0.90 * rim);
    barrel += vec3<f32>(0.05, 0.21, 0.185) * ahead * thread * (0.15 + 0.85 * rim);
    let ring = smoothstep(0.17, 0.14, abs(fract((s - lens) / 3.0 + 0.5) - 0.5) * 3.0) * step(s, lens + 6.8);
    let brass = vec3<f32>(0.85, 0.56, 0.20) * (0.05 + 0.55 * behind * (0.25 + rim) + 0.28 * ahead * (0.3 + rim)) * (0.75 + 0.25 * sin(s * 190.0) * smoothstep(0.02, 0.006, px));
    barrel = mix(barrel, brass, ring);
    c += barrel * clear * inside;

    let ends = min(s - model.custom[4].x + 4.6, model.custom[4].y + 4.6 - s);
    let k = clamp(ends / 5.0, 0.0, 1.0);
    let skin = covers(at, k);
    if (skin < 0.0) { discard; }
    // Where the tube goes, it goes up in light.
    c += vec3<f32>(0.95, 0.72, 0.30) * smoothstep(0.16, 0.0, skin) * smoothstep(1.0, 0.9, k) * 0.35 * step(s, 30.0);
    return vec4<f32>(c, 1.0);
}
