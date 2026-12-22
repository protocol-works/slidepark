// What lies on the wall of a closed tube. 4 = (what it is, where it starts and ends along the tube,
// 1 for all of it or 0 for a sign of it).
// Texture coordinates are metres: along the tube, and round it from the middle of the floor.
fn faded(s: f32, soft: f32) -> f32 {
    return smoothstep(model.custom[4].y, model.custom[4].y + soft, s) * smoothstep(model.custom[4].z, model.custom[4].z - soft, s);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let kind = model.custom[4].x;
    let s = in.uv.x;
    let v = in.uv.y;
    let a = abs(v);
    let full = model.custom[4].w;
    let run = (s - model.custom[4].y) / (model.custom[4].z - model.custom[4].y);
    let k = run * mix(0.35, 1.0, full);
    let t = scene.time.x;
    let px = max(max(fwidth(s), fwidth(v)), 1e-4);
    let away = normalize(scene.camera_pos.xyz - in.world_pos);
    let n = normalize(in.world_normal);
    let glance = pow(1.0 - abs(dot(n, away)), 4.0);
    // Round the tube without an end.
    let turn = vec2<f32>(sin(v * 1.27), cos(v * 1.27));
    let blot = fbm2(vec2<f32>(s * 1.3 + turn.y * 0.9, turn.x * 1.5));
    let carpet = textureSample(tex0, tex_sampler, vec2<f32>(v / 1.7 + 0.5, s / 1.7)).rgb;
    let turf = textureSample(tex0, tex_sampler, vec2<f32>(s, v) * 1.6).rgb;
    let warm = vec3<f32>(1.0, 0.87, 0.66);
    var c = vec3<f32>(0.0);
    var on = 0.0;

    // Sprocket holes: first a few, small, then all of them.
    let pitch = 0.46;
    let cell = floor(s / pitch);
    let grown = smoothstep(-0.1, 0.55, k + 0.35 * (hash21(vec2<f32>(cell, sign(v))) - 0.5));
    let hole = slot(vec2<f32>((fract(s / pitch) - 0.5) * pitch, a - 1.18), vec2<f32>(0.105, 0.15) * grown, 0.05 * grown);
    let cut = smoothstep(px, -px, hole) * step(0.05, grown);
    let round_ = exp(-max(hole, 0.0) * 9.0) * step(0.05, grown);
    // The light of a projector goes over the wall: slow patches, never a flash.
    let patch_ = smoothstep(0.50, 0.75, noise2(vec2<f32>(s * 0.9 - t * 1.6, v * 1.1 + t * 0.25)));
    if (kind < 0.5) {
        // Those beside the rider all but run together into a band of light: they must not flash.
        let apart = smoothstep(2.8, 7.0, distance(scene.camera_pos.xyz, in.world_pos));
        let band = (0.34 * smoothstep(0.24, 0.10, abs(a - 1.18)) + 0.14 * cut) * grown;
        c = mix(warm * 0.9, warm * 1.25, cut * apart);
        on = max(mix(band, max(cut, 0.30 * round_), apart), 0.16 * patch_ * k);
    }

    // The runner, its end a little crooked, with a fringe; a brass plate with a number on the wall.
    let end = s - model.custom[4].y - 1.2 - v * 0.10;
    let threads = 0.06 * noise2(vec2<f32>(v * 90.0, 1.0));
    let rug = smoothstep(0.52 + px, 0.52 - px, a) * smoothstep(-0.05 - px, -0.05 + px, end + threads) * full;
    let q = vec2<f32>(s - model.custom[4].y - 2.6, v + 1.12);
    let plate = slot(q, vec2<f32>(0.20, 0.11), 0.03);
    let i = clamp(floor(q.x / 0.105 + 1.5), 0.0, 2.0);
    let digit = select(select(0.0, 2.0, i > 1.5), 9.0, i == 1.0);
    let dq = vec2<f32>(fract(q.x / 0.105 + 1.5), 0.5 - q.y / 0.15);
    let ink = textureSampleLevel(tex1, tex_sampler, vec2<f32>((digit + clamp(dq.x, 0.02, 0.98)) / 10.0, clamp(dq.y, 0.02, 0.98)), 0.0).r * step(abs(q.x), 0.156) * step(abs(q.y), 0.074);
    if (kind > 0.5 && kind < 1.5) {
        let shade = smoothstep(0.62, 0.50, a) * smoothstep(-0.16, 0.0, end) * full;
        c = carpet * (0.62 + 0.25 * blot);
        on = rug;
        let under = (1.0 - rug) * shade * 0.55;
        on = max(on, under);
        c = mix(vec3<f32>(0.02), c, rug);
        let brass = vec3<f32>(0.80, 0.54, 0.22) * (0.55 + 0.35 * sin(q.y * 9.0 + 1.0) + 0.9 * glance) * (0.9 + 0.2 * noise2(q * vec2<f32>(9.0, 130.0)));
        let p = smoothstep(px, -px, plate);
        let cast_ = smoothstep(0.05, 0.0, slot(q - vec2<f32>(0.008, -0.02), vec2<f32>(0.20, 0.11), 0.03));
        c = mix(mix(c, vec3<f32>(0.03), cast_ * (1.0 - rug)), mix(brass, vec3<f32>(0.05, 0.035, 0.02), ink), p);
        on = max(on, max(p, cast_ * 0.5));
    }

    // Moss and flock, creeping down from the seams at both sides.
    if (kind > 1.5 && kind < 2.5) {
        let bed = smoothstep(0.62, 0.0, abs(a - 0.92)) + k * 0.55 + (blot - 0.5) * 1.5 + (noise2(vec2<f32>(s, v) * 22.0) - 0.5) * 0.3;
        on = smoothstep(0.78, 0.86, bed);
        c = turf * vec3<f32>(0.95, 1.15, 0.60) * (0.55 + 0.5 * blot);
    }

    // Light through a hole overhead: its rim, and the pool it makes on the floor.
    let at = model.custom[4].y + (model.custom[4].z - model.custom[4].y) * 0.55;
    let pool = length(vec2<f32>((s - at - 0.35) * 0.8, v + 0.12) + (blot - 0.5) * 0.10);
    let gap = length(vec2<f32>(s - at + 0.25, v - 2.153)) + (noise2(vec2<f32>(s, v) * 7.0) - 0.5) * 0.10;
    if (kind > 2.5 && kind < 3.5) {
        let lit = smoothstep(0.36, 0.20, pool);
        let sky = smoothstep(0.24 + px, 0.24 - px, gap);
        c = mix(vec3<f32>(1.0, 0.86, 0.60), vec3<f32>(1.0, 0.95, 0.84) * 1.3, max(sky, lit * 0.3));
        on = max(sky, 0.55 * lit + 0.16 * smoothstep(1.0, 0.2, pool));
    }

    // A little sea, running on ahead with foam at its edge.
    let lip = 0.60 * mix(0.42 - 0.28 * run, 1.0 - 0.55 * run, full) + 0.07 * sin(s * 2.1 - t * 0.9) + 0.05 * (blot - 0.5);
    let ripple = net(vec2<f32>(s * 1.7 - t * 0.8, v * 2.2), t * 0.7);
    if (kind > 3.5 && kind < 4.5) {
        let wet = smoothstep(lip + 0.01, lip - 0.01, a);
        let foam = smoothstep(0.075, 0.0, abs(a - lip + 0.035)) * smoothstep(0.35, 0.65, noise2(vec2<f32>(s * 14.0 - t * 1.4, v * 14.0)) + 0.12);
        let crest = smoothstep(0.55, 0.8, noise2(vec2<f32>(s * 3.0 - t * 1.6, v * 5.0)));
        c = vec3<f32>(0.03, 0.17, 0.18) + vec3<f32>(0.25, 0.42, 0.40) * ripple * 0.5 + vec3<f32>(0.6, 0.7, 0.68) * glance;
        c = mix(c, vec3<f32>(0.80, 0.86, 0.82), max(foam, crest * 0.35));
        on = max(wet * (0.62 + 0.3 * glance), foam * step(a, lip + 0.05) * 0.9);
    }

    // Where the wine went.
    if (kind > 4.5 && kind < 5.5) {
        let w = length(vec2<f32>((s - (model.custom[4].y + model.custom[4].z) * 0.5 - 0.42) * 0.6, v - 0.34 + 0.25 * (s - model.custom[4].y - 1.5) * 0.1));
        let spill = smoothstep(0.20, 0.17, w + (blot - 0.5) * 0.25);
        c = vec3<f32>(0.16, 0.012, 0.018) + vec3<f32>(0.5) * glance;
        on = spill * 0.85;
    }

    // Soot in streaks from the lamp, and its light on the wall, less and less.
    if (kind > 6.5) {
        let wisp = fbm2(vec2<f32>(s * 0.7 + turn.y * 2.6, turn.x * 2.8 + 3.0)) + 0.35 * (fbm2(vec2<f32>(s * 2.2, turn.x * 6.0 + turn.y * 4.0)) - 0.5);
        let smoke = smoothstep(0.46, 0.92, wisp + mix(0.10, 0.34 * (1.0 - run), full));
        let lamp = exp(-run * 4.0) * (0.12 + 0.45 * glance) * full;
        let dark = smoke * 0.72;
        on = max(dark, lamp * (1.0 - dark));
        c = mix(vec3<f32>(0.022, 0.017, 0.013), vec3<f32>(1.0, 0.90, 0.72), lamp * (1.0 - dark) / max(on, 0.001));
    }
    on *= select(faded(s, 1.2), 1.0, kind > 0.5 && kind < 1.5);
    on *= smoothstep(model.custom[4].z, model.custom[4].z - 0.6, s);
    return vec4<f32>(c, clamp(on, 0.0, 1.0));
}
