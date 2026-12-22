// Doors, their frames, brass and numbers, and the lamps. What a face is made of is how often two
// goes into its second texture coordinate: 0 a door, 1 wood by the metre, 2 brass, 3 a digit, 4 a
// lampshade, 5 leather.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let kind = floor(in.uv.y * 0.5 + 0.001);
    let uv = vec2<f32>(in.uv.x, in.uv.y - kind * 2.0);
    let away = untwist(at.x, normalize(eye - at));
    var n = untwist(at.x, normalize(turned(in.world_normal)));
    if (dot(n, away) < 0.0) { n = -n; }
    let up = untwist(at.x, at) + vec3<f32>(0.0, sunk(at.x), 0.0);

    let leaf = textureSample(tex0, tex_sampler, uv).rgb;
    let digit = textureSample(tex1, tex_sampler, uv).r;
    let wood = textureSample(tex2, tex_sampler, vec2<f32>(uv.y * 0.6, 0.955 + 0.03 * fract(uv.x))).rgb;
    let light = lamps(up, n) + around(at.x);
    let i = round((up.x - model.custom[7].y) / model.custom[7].x);
    var bright = 0.0;
    for (var k = 0; k <= 1; k++) {
        for (var j = -1; j <= 1; j += 2) {
            let to = vec3<f32>(model.custom[7].y + (i + f32(k)) * model.custom[7].x, 0.98, f32(j) * (model.custom[4].z - 0.17)) - up;
            bright += gloss(n, normalize(to), away, 0.36) / (1.0 + dot(to, to) * 0.25);
        }
    }
    let warm = vec3<f32>(1.0, 0.72, 0.45);
    // Brass shows the corridor: bright where it looks up at the lamps, dark where it looks at a door.
    let seen = reflect(-away, n);
    let shown = 0.10 + 0.75 * smoothstep(0.0, 0.7, seen.y) + 0.12 * noise2(at.xy * vec2<f32>(3.0, 60.0));
    let brass = vec3<f32>(0.56, 0.33, 0.105) * (light * 0.20 + 0.035 + light * shown * 0.7) + vec3<f32>(1.0, 0.75, 0.38) * bright * 2.0;
    // The red of the wood goes dark on film: it is lifted, so that it still reads as wood there.
    var c = pow(leaf, vec3<f32>(0.82)) * 1.05 * light + warm * bright * 0.4;
    c = select(c, pow(wood, vec3<f32>(0.82)) * light + warm * bright * 0.4, kind == 1.0);
    c = select(c, brass, kind >= 2.0);
    let polish = vec3<f32>(0.045, 0.030, 0.022) * light * 1.6 + warm * (bright * 1.6 + 0.05 * pow(1.0 - max(dot(n, away), 0.0), 3.0));
    c = select(c, polish, kind == 5.0);
    let glow = 0.62 + 0.38 * smoothstep(0.0, 0.5, uv.y) * smoothstep(1.0, 0.5, uv.y);
    c = select(c, vec3<f32>(1.0, 0.74, 0.44) * glow * 1.15, kind == 4.0);
    if (kind == 3.0 && digit < 0.5) { discard; }
    let d = distance(eye, at);
    c = mix(c, vec3<f32>(0.23, 0.155, 0.10), 1.0 - exp(-d * 0.007));
    return vec4<f32>(c, 1.0);
}
