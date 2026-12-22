// Light that falls in, with dust in it: the coordinates run across it and down.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let away = normalize(scene.camera_pos.xyz - in.world_pos);
    let facing = abs(dot(normalize(in.world_normal), away));
    let t = scene.time.x;
    let body = pow(max(1.0 - in.uv.x * in.uv.x, 0.0), 1.6) * facing * facing;
    let smoke = 0.5 + 0.7 * noise3(in.world_pos * 3.0 + vec3<f32>(0.0, t * 0.12, t * 0.05));
    let grid = in.uv * vec2<f32>(11.0, 30.0) + vec2<f32>(t * 0.10, -t * 0.16);
    let h = hash22(floor(grid));
    let speck = smoothstep(0.13, 0.03, length(fract(grid) - 0.2 - 0.6 * h)) * step(0.62, h.x);
    let near = smoothstep(0.25, 0.9, distance(scene.camera_pos.xyz, in.world_pos));
    return vec4<f32>(vec3<f32>(1.0, 0.88, 0.64) * (body * smoke * 0.20 + body * speck * 0.6) * near, 1.0);
}
