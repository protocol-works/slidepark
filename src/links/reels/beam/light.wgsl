// The beam: a cone from the lens, whose every ray has the colour of one point of the picture.
// 3 = (the rider, the clock of the film, how high the rider's rail is, seconds), 4 = (where it
// starts, ends, the lens, what is on), 5 = (radius of the lens, widest, opens from, to),
// 6 = (where the film jams).
fn wide_at(x: f32) -> f32 {
    let l = model.custom[5].x;
    let cone = l + (model.custom[5].y - l) * clamp((model.custom[4].z - x) / (model.custom[4].z - model.custom[5].w), 0.0, 1.4);
    return l + (cone - l) * smoothstep(model.custom[5].z, model.custom[5].w, x);
}
// The point `p` of the picture, -1 to 1 to the right and up, as the film has it at this moment.
// `cut` is which of its shots: each a little closer in than the last.
fn film_at(p: vec2<f32>, cut: f32, level: f32) -> vec3<f32> {
    let t = model.custom[3].y;
    let kind = model.custom[4].w;
    let near = 0.86 - 0.10 * fract(cut * 0.37 + 0.2);
    var q = p * near;
    // The Pier heaves, the Hotel turns about its stairs, the Miniature is panned across.
    let pier = vec2<f32>(q.x + 0.05 * sin(t * 0.7), q.y + 0.030 * sin(t * 0.9) + 0.012 * sin(q.x * 7.0 + t * 1.9) * smoothstep(0.0, -0.4, q.y));
    let a = 0.35 * sin(t * 0.22 + cut);
    let hotel = vec2<f32>(q.x * cos(a) - q.y * sin(a), q.x * sin(a) + q.y * cos(a)) * 0.92;
    let hill = q + vec2<f32>(0.34 * sin(t * 0.30 + cut * 1.3), 0.02 * sin(t * 0.8));
    q = select(select(hill, hotel, kind < 1.5), pier, kind < 0.5);
    let uv = vec2<f32>(0.5 + q.x * 0.5 * 0.5625, 0.5 - q.y * 0.5);
    let c = textureSampleLevel(tex0, tex_sampler, clamp(uv, vec2<f32>(0.004), vec2<f32>(0.996)), level).rgb;
    // A film has soft shoulders, and a lamp behind it.
    return c * 1.15 + vec3<f32>(0.022, 0.018, 0.012);
}
// Whether the audience has let this ray by: hats, along the lower edge.
fn hats(p: vec2<f32>) -> f32 {
    let i = floor(p.x * 2.0 + 0.5);
    let h = hash22(vec2<f32>(i, 3.0));
    let c = vec2<f32>((i + (h.x - 0.5) * 0.35) / 2.0, -0.74 + 0.12 * h.y);
    let d = p - c;
    let crown = slot(d - vec2<f32>(0.0, 0.075 + 0.035 * step(0.6, h.x)), vec2<f32>(0.088, 0.075 + 0.035 * step(0.6, h.x)), 0.055 - 0.03 * step(0.6, h.x));
    let brim = slot(d, vec2<f32>(0.155, 0.013), 0.013);
    // Nobody between hat and collar.
    let coat = slot(d + vec2<f32>(0.0, 0.43), vec2<f32>(0.215, 0.26), 0.17);
    return smoothstep(-0.012, 0.012, min(min(crown, brim), coat));
}
