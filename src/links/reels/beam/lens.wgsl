// The lens, seen from the wrong side: a disc of light with the film in it upside down.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let q = (at.zy - vec2<f32>(0.0, model.custom[5].x)) / model.custom[5].y;
    let r = length(q);
    let ahead = at.x - eye.x;
    let after = model.custom[3].x - model.custom[6].x;
    let px = max(fwidth(r), 1e-4);
    // Every glass in it shows the lamp again, a little beside the last.
    let lean = vec2<f32>(-eye.z, eye.y - model.custom[5].x) / max(ahead, 2.0);
    let a = length(q - lean * 0.5 - vec2<f32>(0.05, 0.10));
    let b = length(q + lean * 0.8 + vec2<f32>(0.12, 0.16));
    let film = textureSampleLevel(tex0, tex_sampler, vec2<f32>(0.5 - q.x * 0.30, 0.5 + q.y * 0.50), 2.0).rgb;
    let run = clamp(after * 0.4, 0.0, 1.0);
    var c = hue() * (0.62 + 0.50 * exp(-a * a * 5.0) + 0.30 * smoothstep(0.62, 0.60, b));
    c *= mix(0.45 + film * 1.5, vec3<f32>(1.05), run);
    c = mix(c, vec3<f32>(1.0, 0.93, 0.80) * 1.25, 0.75 * exp(-a * a * 16.0));
    // The rim: colours, then the black edge of the mount, which is as round as the glass.
    c += vec3<f32>(0.50, 0.14, 0.02) * smoothstep(0.78, 0.90, r) - vec3<f32>(0.0, 0.10, 0.25) * smoothstep(0.84, 0.92, r);
    c *= 1.0 - 0.95 * smoothstep(0.900, 0.912 + px, r);
    // A thin line of light on its bevel, plus a subtle optical doublet ring inside the glass.
    c += vec3<f32>(0.36, 0.24, 0.10) * smoothstep(0.015 + px, 0.004, abs(r - 0.955)) * (0.35 + 0.65 * smoothstep(-0.4, 0.9, dot(normalize(q + 1e-4), vec2<f32>(0.4, 0.9))));
    c += vec3<f32>(0.24, 0.28, 0.34) * smoothstep(0.025 + px, 0.0, abs(r - 0.76)) * 0.18 * (1.0 - run);
    // Once the film has burnt, so has this: a brown bloom, and a crack across it.
    let burn = run * smoothstep(0.75, 0.15, length(q - vec2<f32>(0.42, 0.38)) + (fbm2(q * 4.0) - 0.5) * 0.7);
    c *= mix(vec3<f32>(1.0), vec3<f32>(0.42, 0.22, 0.10), burn * 0.9);
    let line_ = abs(q.y - 0.32 + 0.55 * q.x + (noise2(vec2<f32>(q.x * 5.0, 1.0)) - 0.5) * 0.35);
    let fork = abs(q.x - 0.30 - 0.6 * q.y + (noise2(vec2<f32>(q.y * 6.0, 9.0)) - 0.5) * 0.30) + step(q.y, 0.18) * 9.0;
    c *= 1.0 - 0.55 * run * smoothstep(0.006 + px, 0.003, min(line_, fork));
    // Nearer it is no brighter to look into, and then one is through.
    c *= mix(0.05, 1.0, smoothstep(1.6, 11.0, ahead));
    let there = smoothstep(0.6, 5.2, ahead) * smoothstep(1.0, 1.0 - px * 1.5, r) * shows();
    return vec4<f32>(c, there);
}
