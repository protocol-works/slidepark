// The middle of the beam, where the smoke is thickest: the way the trolley goes.
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let span = distance(at, eye);
    let x = in.uv.x;
    let v = in.uv.y;
    let t = model.custom[3].w;
    let px = max(fwidth(v), 1e-4);
    let edge = smoothstep(1.0, 0.72, abs(v));
    let rays = 0.45 + 0.75 * noise2(vec2<f32>(v * 9.0, x * 0.05 - t * 0.10)) * smoothstep(0.5, 0.1, px * 9.0);
    let smoke = 0.35 + 0.9 * noise3(vec3<f32>(x * 0.9 + t * 0.35, v * 1.7, t * 0.16));
    let rim = smoothstep(0.05 + px, 0.0, abs(abs(v) - 0.80)) * 0.5;
    let on = smoothstep(4.5, 9.0, x) * smoothstep(model.custom[4].z + 1.0, model.custom[4].z - 3.0, x) * shows();
    let c = hue() * (edge * rays * smoke * 0.26 + rim * smoke * 0.25) * on;
    return vec4<f32>(c * smoothstep(46.0, 20.0, span) * smoothstep(0.3, 1.6, span) * (1.0 - 0.7 * smoothstep(9.0, 5.0, model.custom[6].x - model.custom[3].x) * step(model.custom[3].x, model.custom[6].x)), 1.0);
}
