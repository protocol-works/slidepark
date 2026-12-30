// The one sheet from tube to tube: horn, hall, back wall and barrel.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let glass = model.custom[4].z;
    let after = max(model.custom[3].x - model.custom[6].x, 0.0);
    let span = distance(at, eye);
    let way = (at - eye) / max(span, 1e-3);
    let n = normalize(turned(in.world_normal));
    let s = in.uv.x;
    let v = in.uv.y;
    let px = max(fwidth(s), 1e-4);
    let pv = max(fwidth(v), 1e-4);
    let pix_ = px * 1.6 + 0.01;
    let to = lens_at() - at;
    let far = length(to);
    let l = to / max(far, 0.1);
    let lamp = hue() * 2.4 / (1.0 + far * far / 330.0);

    // Velvet between gilded ribs: it hangs in pleats, which the lamp rakes.
    let rib_at = (fract(s / 4.4 + 0.18) - 0.5) * 4.4;
    let wave = s * 11.0 + 1.1 * noise2(vec2<f32>(s * 0.9, v * 0.35));
    let fine = smoothstep(0.35, 0.08, px * 11.0 / 6.283);
    let wall = 1.0 - smoothstep(0.55, 0.85, abs(n.y));
    let nw = normalize(n + vec3<f32>(1.0, 0.0, 0.0) * cos(wave) * 0.85 * fine * wall);
    let nap = 0.75 + 0.5 * noise2(vec2<f32>(s * 23.0, v * 3.0)) * fine;
    let velvet_rim = pow(1.0 - abs(dot(nw, way)), 2.8) * wall;
    let velvet = vec3<f32>(0.200, 0.036, 0.036) * nap + vec3<f32>(0.14, 0.035, 0.038) * velvet_rim;
    let up_there = smoothstep(-0.55, -0.8, n.y);
    let coffers = smoothstep(0.02, 0.10, abs(fract(v / 1.1) - 0.5) - 0.02);
    var c = mix(velvet, mix(vec3<f32>(0.075, 0.052, 0.034), vec3<f32>(0.030, 0.021, 0.015), coffers), up_there);
    c = mix(c, vec3<f32>(0.030, 0.012, 0.011) * (0.7 + 0.6 * noise2(vec2<f32>(s, v) * 14.0)), smoothstep(0.6, 0.85, n.y));
    c *= lamp * (0.12 + 1.35 * max(dot(nw, l), 0.0)) + vec3<f32>(0.22, 0.17, 0.13);
    // The ribs, stepped, and a string of small bulbs beside each.
    let step_ = smoothstep(0.26 + px, 0.26, abs(rib_at)) * smoothstep(0.75, 0.4, n.y);
    let relief = cos(rib_at * 42.0) * smoothstep(0.10, 0.03, px);
    let ng = normalize(n + vec3<f32>(1.0, 0.0, 0.0) * relief * 0.7);
    let shine = pow(max(dot(reflect(way, ng), l), 0.0), 9.0);
    let gold = vec3<f32>(0.62, 0.38, 0.13) * (lamp * (0.12 + 0.55 * max(dot(ng, l), 0.0)) + 0.05) + vec3<f32>(1.0, 0.74, 0.36) * lamp * shine * 0.6;
    c = mix(c, gold, step_);
    // Warm recessed cove-light bulbs tucked beside each gilded rib arch.
    let bv = (fract(v / 0.52) - 0.5) * 0.52;
    let bulb_d = length(vec2<f32>(abs(rib_at) - 0.31, bv));
    let bulb_vis = smoothstep(0.75, 0.40, n.y) * smoothstep(9.8, 11.2, s) * smoothstep(glass - 1.5, glass - 3.0, s) * smoothstep(3.5, 8.0, span);
    let bulb_dot = smoothstep(0.055 + px, 0.022, bulb_d);
    let bulb_halo = exp(-bulb_d * 8.5) * 0.22;
    c += vec3<f32>(1.0, 0.78, 0.44) * (bulb_dot * 0.85 + bulb_halo) * bulb_vis * shows();

    // The horn it all comes out of: gilded steps, light hidden in every one of them.
    let horn = smoothstep(9.6, 9.3, s);
    let k = s / 0.62;
    let inside = fract(k);
    // Beside the rider the steps go by too fast to be told apart, and must not flash: there they run
    // together into what they are on average.
    let apart = smoothstep(3.5, 9.0, span);
    let edge = mix(0.93, smoothstep(0.0, 0.08 + px / 0.62, inside) * smoothstep(1.0, 0.93 - px / 0.62, inside), apart);
    let glow = mix(0.284, exp(-inside * 3.4), apart) * (0.35 + 0.65 * smoothstep(2.6, 5.0, s));
    let fan = mix(0.90, 0.80 + 0.20 * smoothstep(-pv * 4.0, pv * 4.0, sin(v * 7.0 + select(0.0, 3.14159, fract(k * 0.5) > 0.5))), apart);
    var bell = vec3<f32>(0.55, 0.33, 0.12) * fan * (0.10 + 0.9 * glow) * (0.45 + 0.55 * edge);
    bell += vec3<f32>(1.0, 0.72, 0.36) * mix(0.0625, exp(-inside * 16.0), apart) * 0.55 * smoothstep(0.5, 0.05, px / 0.62);
    // Flutes run the length of it: they stay where they are however fast one goes.
    let flute = abs(sin(v * 5.2));
    let groove = 0.42 + 0.58 * smoothstep(0.0, 0.75, flute) + 0.55 * smoothstep(0.93, 1.0, flute);
    bell *= mix(groove * (0.62 + 0.5 * smoothstep(1.0, 9.0, span)), 1.0, apart * 0.75);
    c = mix(c, bell * shows(), horn);

    // The wall with the lens: black, and a brass ring to hold the glass.
    let back = smoothstep(glass - 1.62, glass - 1.5, s) * step(s, glass + 0.4);
    let r = length(vec2<f32>(at.y - model.custom[5].x, at.z));
    let lr = model.custom[5].y;
    let holds = smoothstep(lr + 0.50, lr + 0.46, r);
    let threads = 0.65 + 0.35 * sin(r * 70.0) * smoothstep(0.05, 0.015, fwidth(r));
    let brass = vec3<f32>(0.62, 0.40, 0.16) * threads * (0.25 + 0.75 * noise2(normalize(vec2<f32>(at.y - 0.3, at.z) + 1e-4) * 2.6 + 5.0));
    c = mix(c, mix(vec3<f32>(0.020, 0.016, 0.014) * (0.6 + 0.8 * noise2(at.yz * 3.0)), brass, holds), back);

    // Behind it the barrel. Right behind the glass all is black; then comes one step of brass that
    // goes on to the end, brighter and brighter from the house: rings would flash by.
    let barrel = smoothstep(glass + 0.36, glass + 0.40, s);
    let past = s - glass - 4.4;
    let ring = smoothstep(0.0, pix_, past);
    let lit = exp(-max(s - glass, 0.0) / 3.6) * (1.0 + 0.5 * smoothstep(0.0, 6.0, after));
    let ahead = exp(-max(model.custom[4].y - s, 0.0) / 2.8);
    let rim = pow(1.0 - abs(dot(n, way)), 2.0);
    // It is blacked, but worn by years of hands and cloths: along it, never round it.
    let round_ = atan2(at.z, -at.y);
    let about = normalize(vec2<f32>(at.y, at.z) + vec2<f32>(1e-4, 0.0));
    let wear = noise2(about * 3.1 + vec2<f32>(s * 0.10, 4.0)) * 0.5 + noise2(about * 8.3 + vec2<f32>(9.0, s * 0.16)) * 0.3 + noise2(about * 21.0 + vec2<f32>(s * 0.22, 2.0)) * 0.2;
    let streak = smoothstep(0.50, 0.78, wear);
    let hair = 0.90 + 0.10 * cos(round_ * 64.0 + 14.0 * wear);
    let worn = vec3<f32>(0.022, 0.018, 0.015) + vec3<f32>(0.40, 0.28, 0.15) * streak * hair;
    var tube = mix(worn, vec3<f32>(0.66, 0.43, 0.17) * (0.45 + 0.50 * streak) * hair, ring);
    // The edge of the step catches the light from behind.
    tube += vec3<f32>(0.80, 0.55, 0.24) * smoothstep(0.08 + pix_, 0.0, abs(past)) * 0.30;
    tube *= smoothstep(1.0, 3.6, s - glass) * 0.95 + 0.05;
    tube *= vec3<f32>(1.0, 0.86, 0.62) * lit * (0.55 + 0.9 * rim) + vec3<f32>(0.26, 0.98, 0.84) * ahead * (0.3 + rim) + 0.012;
    // After the jam it has soot on it.
    let soot = smoothstep(0.35, 0.75, fbm2(about * 1.7 + vec2<f32>(s * 0.35, 5.0))) * smoothstep(0.0, 4.0, after);
    tube *= 1.0 - 0.75 * soot;
    c = mix(c, tube, barrel);

    let tint = mix(hue(), textureSampleLevel(tex0, tex_sampler, vec2<f32>(0.5 - way.z * 0.45, 0.5 - way.y * 0.6), 4.0).rgb * 2.6, 0.45 * (1.0 - smoothstep(0.0, 2.0, after)));
    let a = air(eye, way, span, tint);
    c = c * a.w + a.xyz * (1.0 - barrel);

    let ends = min(s - model.custom[4].x + 4.6, model.custom[4].y + 4.6 - s);
    let g = clamp(ends / 5.0, 0.0, 1.0);
    let skin = covers(at, g);
    if (skin < 0.0) { discard; }
    // Where the tube goes, it goes up in light.
    c += vec3<f32>(0.95, 0.72, 0.30) * smoothstep(0.16, 0.0, skin) * smoothstep(1.0, 0.9, g) * 0.35 * step(s, 30.0);
    return vec4<f32>(c, 1.0);
}
