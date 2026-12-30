@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let away = normalize(eye - at);
    let s = in.uv.x;
    let half = model.custom[4].z;
    let tall = model.custom[4].w;
    let sq = smoothstep(model.custom[5].x, model.custom[5].y, s) * (1.0 - smoothstep(model.custom[5].z, model.custom[5].w, s));
    let full = 2.0 * half + tall;
    let grown = mix(2.4819, full, sq) / full;
    let u = in.uv.y / grown;
    let a = abs(u);
    let h = a - half;
    let side = sign(u);

    var g = normalize(turned(in.world_normal));
    if (dot(g, away) < 0.0) { g = -g; }
    let own = untwist(s, g);
    let up = untwist(s, at) + vec3<f32>(0.0, sunk(s), 0.0);
    let floor_ = smoothstep(half + 0.01, half - 0.01, a);
    let above = smoothstep(half + tall - 0.01, half + tall + 0.01, a);
    let wall = 1.0 - floor_ - above;
    let face = vec3<f32>(0.0, floor_ - above, -side * wall);
    let n = normalize(mix(own, face, smoothstep(0.7, 1.0, sq)));

    let carpet = textureSample(tex0, tex_sampler, vec2<f32>(u / 1.7 + 0.5, s / 1.7)).rgb;
    let board = textureSample(tex3, tex_sampler, vec2<f32>(s / 1.6, u / 1.6)).rgb;
    let panel = textureSample(tex1, tex_sampler, vec2<f32>(s / 1.5, 1.0 - h / 0.95)).rgb;
    let paper = textureSample(tex2, tex_sampler, vec2<f32>(s / 1.1, -h * grown / 1.1)).rgb;
    let rough = noise2(vec2<f32>(s, u) * 38.0);
    let stain = fbm2(vec2<f32>(s * 0.7, u * 0.7) + 4.0);

    // The floor: the runner on dark boards, with a thin shadow at its edge.
    let on = smoothstep(0.835, 0.825, a);
    var c = mix(board * vec3<f32>(0.52, 0.38, 0.29), carpet * (0.80 + 0.3 * rough), on);
    c *= 1.0 - 0.5 * smoothstep(0.06, 0.0, abs(a - 0.86)) * (1.0 - on);
    var shine = mix(0.35, 0.05, on);
    // The walls: panels, a carved dado rail, paper, a gilded pinstripe, and a cornice.
    let plaster = vec3<f32>(0.70, 0.64, 0.53) * (0.90 + 0.16 * stain);
    var w = mix(pow(panel, vec3<f32>(0.82)), paper * (0.80 + 0.25 * stain), smoothstep(0.945, 0.95, h));
    // Carved mahogany dado cap highlight and cast shadow.
    let dado_hi = smoothstep(0.018, 0.0, abs(h - 0.935));
    w = mix(w, w * 1.28 + vec3<f32>(0.05, 0.03, 0.015), dado_hi * 0.65);
    w *= 1.0 - 0.52 * smoothstep(0.055, 0.0, h - 0.95) * step(0.95, h);
    let line_ = h - (tall - 0.20);
    // Subtle Art Deco gilt picture-rail pinstripe just below the plaster cornice.
    let gilt_line = smoothstep(0.014, 0.004, abs(line_ + 0.045));
    w = mix(w, vec3<f32>(0.68, 0.46, 0.18), gilt_line * 0.72);
    let moulded = 0.70 + 0.30 * sin(line_ * 62.0 + 0.8) * smoothstep(0.20, 0.10, line_);
    w = mix(w, plaster * moulded, smoothstep(-0.004, 0.004, line_));
    c = mix(c, w, wall);
    shine = mix(shine, mix(0.45, 0.04, smoothstep(0.94, 0.95, h)), wall);
    // The ceiling, which is going to be the floor: mouldings along it, a rose where every other lamp
    // is, a crack or two and the brown edge of an old leak.
    let bay = (fract((s - model.custom[7].y) / 6.0 + 0.5) - 0.5) * 6.0;
    let across = half + tall + half - a;
    let rosy = length(vec2<f32>(bay, across));
    let petal = 0.5 + 0.5 * cos(atan2(across * side, bay) * 12.0);
    let field = max(abs(bay) - 2.62, across - 0.86);
    let ridge = smoothstep(0.035, 0.0, abs(field)) - 0.6 * smoothstep(0.03, 0.0, abs(field - 0.045));
    let leaf = smoothstep(0.50, 0.46, rosy) * (0.35 + 0.65 * petal * smoothstep(0.12, 0.40, rosy)) - 0.5 * smoothstep(0.02, 0.0, abs(rosy - 0.50));
    let crack = smoothstep(0.012, 0.003, abs(across * side - 0.25 + (fbm2(vec2<f32>(s * 1.1, 2.0)) - 0.5) * 1.3)) * smoothstep(0.45, 0.6, noise2(vec2<f32>(s * 0.35, 8.0)));
    let leak = fbm2(vec2<f32>(s * 0.55, u * 0.9) + 21.0);
    let tide = smoothstep(0.03, 0.0, abs(leak - 0.62)) * 0.5 + smoothstep(0.60, 0.70, leak) * 0.25;
    var ceiling = plaster * (0.88 + 0.30 * ridge + 0.26 * leaf) * (1.0 - 0.6 * crack);
    ceiling = mix(ceiling, ceiling * vec3<f32>(0.72, 0.52, 0.32), tide);
    c = mix(c, ceiling, above);
    shine = mix(shine, 0.02, above);

    // Corners keep a little dark.
    let into = min(abs(a - half), abs(a - half - tall));
    let nook = mix(1.0, 0.55 + 0.45 * smoothstep(0.0, 0.32, into), sq);
    // The door frames keep the light off the wall beside them, and the shoes off the skirting.
    let dx = abs((fract(s / model.custom[7].x + 0.5) - 0.5) * model.custom[7].x);
    let door = smoothstep(11.0, 11.9, s) * smoothstep(58.0, 57.1, s);
    let beside = max(max(0.53 - dx, dx - 0.53) * 1.0, h - 2.24);
    let frame = mix(1.0, 0.42 + 0.58 * smoothstep(0.0, 0.26, beside), wall * door * step(h, 2.6));
    let sill = mix(1.0, 0.55 + 0.45 * smoothstep(0.0, 0.30, half - a), floor_ * door * smoothstep(0.75, 0.50, dx));
    // The bowls under the ceiling make pools on it.
    let pool = vec3<f32>(1.0, 0.72, 0.44) * above * smoothstep(1.3, 0.0, rosy) * 0.55 * smoothstep(9.0, 10.0, s) * smoothstep(60.0, 59.0, s);
    let light = (lamps(up, n) + pool) * nook * frame * sill + around(s);
    c = c * light;
    // The lamps in the varnish.
    let i = round((s - model.custom[7].y) / model.custom[7].x);
    var bright = 0.0;
    for (var k = 0; k <= 2; k++) {
        for (var j = -1; j <= 1; j += 2) {
            let lamp = vec3<f32>(model.custom[7].y + (i + f32(k)) * model.custom[7].x, 0.98, f32(j) * (half - 0.17));
            let back = untwist(s, away);
            bright += gloss(n, normalize(lamp - up), back, 0.32) / (1.0 + dot(lamp - up, lamp - up) * 0.25);
        }
    }
    c += vec3<f32>(1.0, 0.72, 0.45) * bright * shine * step(model.custom[7].y - 1.5, s) * step(s, model.custom[7].z + 1.5);
    // It is a little dusty at the far end.
    let d = distance(eye, at);
    c = mix(c, vec3<f32>(0.23, 0.155, 0.10), 1.0 - exp(-d * 0.007));

    let ends = min(s - model.custom[4].x + 4.6, model.custom[4].y + 4.6 - s);
    let k = clamp(ends / 5.0, 0.0, 1.0);
    let skin = covers(at, k);
    if (skin < 0.0) { discard; }
    c *= mix(1.0, 0.35, smoothstep(0.07, 0.0, skin) * smoothstep(1.0, 0.9, k));
    return vec4<f32>(c, 1.0);
}
