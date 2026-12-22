// The small things in the tubes. What a face is made of is how often two goes into its second
// texture coordinate: 0 a blade of grass, 1 sponge, 2 silver, 3 steel, 4 a shaving or
// straw, 5 felt, 6 ribbon or film.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let kind = floor(in.uv.y * 0.5 + 0.001);
    let v = in.uv.y - kind * 2.0;
    let away = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, away) < 0.0) { n = -n; }
    let p = in.world_pos;
    // The tube glows on its sunny side, and most of all overhead.
    let light = vec3<f32>(1.0, 0.93, 0.76) * (0.34 + 0.50 * max(dot(n, normalize(vec3<f32>(0.35, 1.0, 0.2))), 0.0));
    let r = reflect(-away, n);
    let sky = smoothstep(-0.3, 0.9, r.y) * (0.55 + 0.6 * smoothstep(0.35, 0.65, noise2(r.xz * 3.0 + p.xz)));
    let pore = noise2(p.xz * 60.0 + p.y * 47.0) * 0.6 + noise2(p.zy * 130.0) * 0.4;
    let blade = mix(vec3<f32>(0.10, 0.16, 0.035), vec3<f32>(0.36, 0.44, 0.12), v) * (0.7 + 0.6 * in.uv.x) * (0.5 + 0.9 * v);
    let sponge = vec3<f32>(0.20, 0.33, 0.08) * (0.30 + 1.1 * smoothstep(0.30, 0.62, pore));
    let silver = vec3<f32>(0.86, 0.85, 0.80) * sky + vec3<f32>(0.10);
    let steel = vec3<f32>(0.62, 0.63, 0.65) * (0.16 + 0.85 * sky) * (0.85 + 0.25 * noise2(p.xz * 90.0));
    let curl = vec3<f32>(0.80, 0.58, 0.32) * (0.75 + 0.4 * noise2(p.xy * 160.0));
    var c = blade * light * 1.5;
    c = select(c, sponge * light * 1.6, kind == 1.0);
    c = select(c, silver, kind == 2.0);
    c = select(c, steel, kind == 3.0);
    c = select(c, curl * light, kind == 4.0);
    let nap = 0.8 + 0.35 * noise2(p.xz * 220.0 + p.y * 90.0);
    let edge = pow(1.0 - max(dot(n, away), 0.0), 3.0);
    c = select(c, vec3<f32>(0.115, 0.095, 0.082) * nap * light * 1.6 + vec3<f32>(0.20, 0.17, 0.13) * edge, kind == 5.0);
    c = select(c, vec3<f32>(0.030, 0.022, 0.018) + vec3<f32>(0.30, 0.25, 0.18) * sky * (0.10 + 0.9 * edge), kind == 6.0);
    return vec4<f32>(c, 1.0);
}
