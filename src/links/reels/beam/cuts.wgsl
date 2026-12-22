// A piece of scenery in the beam. tex0 = all the pieces, tex1 = their outlines, 7 = (how bright the
// picture on it is, how much of the lamp comes round its edges).
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let at = local(in.world_pos);
    let eye = local(scene.camera_pos.xyz);
    let span = distance(at, eye);
    let way = (at - eye) / max(span, 1e-3);
    let art = textureSample(tex0, tex_sampler, in.uv).rgb;
    let mask = textureSample(tex1, tex_sampler, in.uv).r;
    let near = textureSampleBias(tex1, tex_sampler, in.uv, 3.0).r;
    let px = max(fwidth(mask), 0.08);
    let there = smoothstep(0.5 - px, 0.5 + px, mask);
    // Old card: the paint is dry and a little uneven, and the lamp behind finds every edge.
    let worn = 0.86 + 0.28 * noise2(at.yz * 5.0 + at.x);
    var c = art * model.custom[7].x * worn * 1.15;
    // Lamps and moons in the picture are what they are.
    let bright = max(art.r, max(art.g, art.b));
    c *= 1.0 + 0.8 * smoothstep(0.78, 0.98, bright);
    let rim = smoothstep(0.98, 0.45, near) * model.custom[7].y;
    c += hue() * rim * 0.55;
    // Down in the pit it is dark.
    c *= 0.30 + 0.70 * smoothstep(model.custom[5].z - 0.2, model.custom[5].z + 1.5, at.y);
    let a = air(eye, way, span, hue());
    c = c * a.w + a.xyz;
    let from_far = smoothstep(46.0, 26.0, span);
    return vec4<f32>(c, there * smoothstep(0.35, 1.3, span) * shows() * from_far);
}
