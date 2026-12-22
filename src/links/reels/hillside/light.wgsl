// 3 = (the rider along the ride, how large the world is there, their pace, seconds), 4 = the way to
// the sun, 5 = the paper sun and its size, 6 = the edge of the table and how long the ride is,
// 7 = the way over that edge, 8 to 10 = where each bend shrinks the world from, to, and by how much.
fn size_at(x: f32) -> f32 {
    let k = smoothstep(model.custom[8].xyz, model.custom[9].xyz, vec3<f32>(x));
    let s = 1.0 + (model.custom[10].xyz - 1.0) * k;
    return s.x * s.y * s.z;
}
// 0 where things are what they seem, 1 where they are models.
fn made(size: f32) -> f32 { return smoothstep(0.62, 0.22, size); }
const SUNLIGHT: vec3<f32> = vec3<f32>(2.10, 1.18, 0.52);
fn daylight(n: vec3<f32>, shade: f32) -> vec3<f32> {
    let l = model.custom[4].xyz;
    let sky = mix(vec3<f32>(0.125, 0.085, 0.062), vec3<f32>(0.21, 0.205, 0.27), n.y * 0.5 + 0.5);
    let round = max(dot(n, l) * 0.88 + 0.12, 0.0);
    return SUNLIGHT * round * shade + sky + vec3<f32>(0.22, 0.12, 0.06) * max(dot(n, l) * 0.5 + 0.5, 0.0) * 0.5;
}
// Evening air: thick in the full-sized valley, gone on the table.
fn aired(c: vec3<f32>, world: vec3<f32>, size: f32) -> vec3<f32> {
    let d = distance(world, scene.camera_pos.xyz);
    let way = (world - scene.camera_pos.xyz) / max(d, 1e-3);
    let sun = pow(max(dot(way, normalize(model.custom[5].xyz - scene.camera_pos.xyz)), 0.0), 6.0);
    let haze = mix(vec3<f32>(0.36, 0.25, 0.21), vec3<f32>(0.90, 0.52, 0.22), sun);
    return mix(c, haze, (1.0 - exp(-max(d - 3.0, 0.0) * 0.0085)) * smoothstep(0.04, 0.8, model.custom[3].y));
}
// How a height map `h` tips the way a surface faces; `d` holds its slopes across the picture.
fn dented(n: vec3<f32>, world: vec3<f32>, dx: f32, dy: f32, px: vec3<f32>, py: vec3<f32>, deep: f32) -> vec3<f32> {
    let g1 = cross(py, n);
    let g2 = cross(n, px);
    let det = dot(px, g1);
    return normalize(abs(det) * n - sign(det) * (dx * g1 + dy * g2) * deep);
}
fn shone(n: vec3<f32>, v: vec3<f32>, rough: f32) -> f32 {
    let l = model.custom[4].xyz;
    let h = normalize(l + v);
    let a = rough * rough;
    let d = max(dot(n, h), 0.0);
    let k = d * d * (a * a - 1.0) + 1.0;
    let f = 0.04 + 0.96 * pow(1.0 - max(dot(h, v), 0.0), 5.0);
    return min(max(dot(n, l), 0.0) * f * a * a / (k * k) * 0.30, 6.0);
}
