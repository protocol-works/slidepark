// The frame that sticks: it stands across the beam, turns brown and opens.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let q = at.zy / wide_at(at.x);
    let ahead = model.custom[6].x - model.custom[3].x;
    let k = clamp((14.5 - ahead) / 12.7, 0.0, 1.0);
    // Slowly at first; by the time anybody is there, it is out of their way.
    let hole = -0.55 + 2.55 * k * k * (0.35 + 0.65 * k);
    let from_ = vec2<f32>(0.06, model.custom[3].z / wide_at(at.x) + 0.12);
    let d = length(q - from_) + (fbm2(q * 2.6 + 4.0) - 0.5) * 0.55 + (noise2(q * 17.0) - 0.5) * 0.07;
    let left = d - hole;
    let rx = dpdx(left);
    let ry = dpdy(left);
    let pix = max(length(vec2<f32>(rx, ry)), 1e-4);

    var c = film_at(q, 5.0, 0.6) * hats(q) * 0.72;
    // Scorched: yellow, brown, black, and blisters before it goes.
    let scorch = smoothstep(0.62, 0.0, left);
    let brown = mix(vec3<f32>(1.0, 0.78, 0.42), vec3<f32>(0.30, 0.13, 0.045), smoothstep(0.15, 0.85, scorch));
    let blister = smoothstep(0.45, 0.75, noise2(q * 21.0 + 9.0)) * scorch * (1.0 - scorch);
    c = mix(c, c * brown * 1.5, smoothstep(0.0, 0.35, scorch));
    c = mix(c, vec3<f32>(0.055, 0.022, 0.009), smoothstep(0.72, 0.97, scorch));
    c += vec3<f32>(0.55, 0.30, 0.10) * blister * 0.5;
    // The edge glows, and never flickers.
    let glow = exp(-max(left, 0.0) * 42.0) * smoothstep(0.02, 0.12, k);
    c += vec3<f32>(1.0, 0.42, 0.10) * glow * (0.55 + 0.3 * noise2(q * 12.0 + model.custom[3].w * 0.5));
    let solid = smoothstep(23.0, 15.0, ahead) * smoothstep(1.0, 0.97, length(q)) * smoothstep(-pix, pix, left);
    let through = smoothstep(0.4, 1.2, at.x - eye.x);
    return vec4<f32>(c, solid * through);
}
