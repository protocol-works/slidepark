// The frame that sticks. All of it hangs on how far off the rider still is, so it goes the same way
// at any pace: it jumps from 14 m to 8 m, blisters from 7 m, opens from 4.5 m.
fn jump(ahead: f32, at: f32, by: f32) -> f32 {
    let k = clamp((at - ahead) / 0.55, 0.0, 1.0);
    return by * k * k * (3.0 - 2.0 * k);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let ahead = model.custom[6].x - model.custom[3].x;
    let t = model.custom[3].w;
    // It hangs in the gate by its holes: up a hole, back, up again, a last twitch.
    var up = jump(ahead, 14.0, 1.15) + jump(ahead, 12.6, -0.75) + jump(ahead, 11.4, 1.30) + jump(ahead, 10.3, -0.50)
        + jump(ahead, 9.4, 0.62) + jump(ahead, 8.6, -0.22);
    // Until then it runs, and weaves as film does.
    up += 0.03 * sin(t * 2.1) * smoothstep(14.0, 16.0, ahead);
    let p = vec2<f32>(at.z, at.y - 1.2 - up);
    let pitch = 6.45;
    let row = floor((p.y + pitch * 0.5) / pitch);
    let y = p.y - row * pitch;
    let half_ = vec2<f32>(4.35, 3.06);
    let pic = slot(vec2<f32>(p.x, y), half_, 0.30);
    let holes = slot(vec2<f32>(abs(p.x) - 5.02, (fract(p.y / (pitch / 5.0)) - 0.5) * pitch / 5.0), vec2<f32>(0.29, 0.40), 0.14);
    let film = slot(vec2<f32>(p.x, 0.0), vec2<f32>(5.62, 9.0), 0.02);
    let pix = max(max(fwidth(p.x), fwidth(p.y)), 1e-4);
    let uv = vec2<f32>(0.5 + p.x / (half_.x * 2.0) * 0.80, 0.5 - y / (half_.y * 2.0) * 0.98);
    let art = textureSample(tex0, tex_sampler, clamp(uv, vec2<f32>(0.004), vec2<f32>(0.996))).rgb;
    let grain = noise2(p * 60.0) * smoothstep(0.02, 0.006, pix);
    let scratch = smoothstep(0.985, 1.0, noise2(vec2<f32>(p.x * 26.0, 3.0 + p.y * 0.12))) * smoothstep(0.06, 0.02, pix);

    // Behind it burns the lamp: hot in the middle.
    let mid = length((at.zy - vec2<f32>(0.0, 0.5)) / vec2<f32>(5.6, 3.6));
    let lamp = vec3<f32>(1.0, 0.88, 0.68) * (0.55 + 0.75 * exp(-mid * mid * 1.7));
    var c = art * lamp * 1.35 * (0.93 + 0.12 * grain) + scratch * 0.22;
    // The base of the film round the picture.
    let base = vec3<f32>(0.020, 0.014, 0.010) + lamp * vec3<f32>(0.030, 0.018, 0.010);
    c = mix(c, base, smoothstep(-pix, pix, pic));

    // Heat. Blisters first, in many places at once, then they run together about the way through.
    let q = at.zy - vec2<f32>(0.0, model.custom[3].z + 0.10);
    let k = clamp((7.0 - ahead) / 5.6, 0.0, 1.0);
    let d = length(q * vec2<f32>(0.82, 1.0)) + (fbm2(q * 0.75 + 4.0) - 0.5) * 2.2 + (noise2(q * 4.6) - 0.5) * 0.30;
    let heat = k * 7.2 - d * 0.95;
    let cell = noise2(q * 2.1 + 9.0) * 0.6 + noise2(q * 5.3 + 2.0) * 0.4;
    let boil = smoothstep(0.0, 2.6, heat + cell * 2.2 - 0.9);
    let brown = mix(vec3<f32>(1.0, 0.80, 0.46), vec3<f32>(0.36, 0.15, 0.045), smoothstep(0.1, 0.85, boil));
    c = mix(c, c * brown * 1.35 + vec3<f32>(0.05, 0.02, 0.005) * boil, smoothstep(0.0, 0.25, boil));
    let bub = smoothstep(0.52, 0.70, cell) * smoothstep(0.15, 0.6, boil) * (1.0 - smoothstep(0.85, 1.0, boil));
    c += vec3<f32>(0.95, 0.52, 0.18) * bub * 0.38;
    // Where it has gone thin the lamp glows through the brown, in rings, one in the other.
    let rings = 0.5 + 0.5 * cos(cell * 15.0 + fbm2(q * 1.7) * 7.0);
    c += vec3<f32>(1.0, 0.42, 0.10) * rings * smoothstep(0.45, 0.95, boil) * 0.20 * (0.4 + exp(-mid * mid)) * smoothstep(0.35, 0.65, noise2(q * 1.3 + 40.0));
    c = mix(c, vec3<f32>(0.050, 0.019, 0.007), smoothstep(0.80, 1.0, boil) * (0.45 + 0.4 * noise2(q * 3.1)));
    // A few holes of a finger's width go first, all about.
    let pin = noise2(q * 1.7 + 21.0) * 0.7 + noise2(q * 6.0) * 0.3;
    let pins = smoothstep(0.74, 0.77, pin + 0.16 * (k - 1.0) + 0.02) * smoothstep(0.55, 0.9, boil);
    let halos = smoothstep(0.62, 0.76, pin + 0.16 * (k - 1.0)) * smoothstep(0.55, 0.9, boil);
    c += vec3<f32>(1.0, 0.46, 0.12) * halos * 0.5;
    c = mix(c, vec3<f32>(1.0, 0.90, 0.70) * 1.15, pins);

    // The hole: slowly from 4.5 m, and wide when anybody gets there. Its edge glows and is curled.
    let o = clamp((5.4 - ahead) / 4.7, 0.0, 1.0);
    let hole = -0.9 + 4.3 * o * (0.35 + 0.65 * o);
    let left = length(q * vec2<f32>(0.80, 1.0)) + (fbm2(q * 1.1 + 4.0) - 0.5) * 1.25 + (noise2(q * 5.5) - 0.5) * 0.16 - hole;
    let lp = max(fwidth(left), 1e-4);
    let glow = exp(-max(left, 0.0) * 9.0) * smoothstep(0.0, 0.12, o);
    c = mix(c, vec3<f32>(0.022, 0.009, 0.004), exp(-max(left, 0.0) * 2.6) * smoothstep(0.0, 0.1, o));
    c += vec3<f32>(1.0, 0.40, 0.09) * glow * (0.75 + 0.25 * noise2(q * 6.0 + t * 0.4));
    // The lamp comes through in front of it, too.
    c += vec3<f32>(1.0, 0.84, 0.58) * 0.30 * exp(-max(left, 0.0) * 1.1) * smoothstep(0.05, 0.5, o);

    // As a veil in the smoke first, then the film itself; through the holes one sees the lamp.
    let through = smoothstep(-pix, pix, holes);
    let solid = mix(0.55, 1.0, smoothstep(20.0, 13.5, ahead)) * smoothstep(25.0, 18.5, ahead);
    c = mix(lamp * 0.95, c, through);
    let a = air(eye, (at - eye) / max(distance(at, eye), 1e-3), distance(at, eye), hue());
    c = c * mix(1.0, a.w, 0.6) + a.xyz * 0.35 * smoothstep(6.0, 14.0, ahead);
    let there = smoothstep(pix, -pix, film) * smoothstep(-lp, lp, left) * smoothstep(0.2, 0.9, at.x - eye.x + step(at.x, eye.x) * 9.0);
    return vec4<f32>(c, there * solid * shows());
}
