//! Foam on the ceiling's water, seen from under it: a raft of bubbles, every one of them there or
//! not as a whole, so that it ends in single bubbles and never in a veil.

/// Noise over a plane.
pub(super) const CELL_WGSL: &str = r#"
fn cell(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let k = i.x + i.y * 57.0;
    return mix(mix(hash11(k), hash11(k + 1.0), u.x), mix(hash11(k + 57.0), hash11(k + 58.0), u.x), u.y);
}
"#;

/// White water under the light there is. It comes after [`super::wet::head`].
pub(super) const WHITE_WGSL: &str = r#"
// What white water looks like at `p`: all the light there is, with the warmth of the lamps let
// down, as the eye does it.
fn white(p: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let warm = lit(p, n);
    let grey = vec3<f32>(dot(warm, vec3<f32>(0.4, 0.45, 0.15)));
    return mix(warm, grey, 0.45) * 1.25 + cold(p) * 0.75;
}
"#;

/// Whoever uses it has a `much(q)`, which says how full of bubbles the water is at `q`, in metres
/// on the foam itself: from nothing at 0 to packed at 1.
pub(super) const FOAM_WGSL: &str = r#"
// Bubbles about `size` across. What covers it, and how much.
fn bubbles(q: vec2<f32>, size: f32, seed: f32, p: vec3<f32>, see: vec3<f32>) -> vec4<f32> {
    let g = q / size;
    let i = floor(g);
    var front = 0.0;
    var out = vec4<f32>(0.0);
    for (var k = 0; k < 9; k++) {
        let c = i + vec2<f32>(f32(k % 3) - 1.0, f32(k / 3) - 1.0);
        let s = c.x + c.y * 57.0 + seed * 131.0;
        let at = c + 0.15 + 0.7 * vec2<f32>(hash11(s), hash11(s + 13.7));
        let own = hash11(s + 5.1);
        let wide = 0.22 + 0.60 * own * own * own;
        let d = (g - at) / wide;
        let r2 = dot(d, d);
        if (r2 >= 1.0) { continue; }
        let z = sqrt(1.0 - r2);
        if (z * wide <= front || hash11(s + 3.3) * 1.1 + 0.12 >= much(at * size)) { continue; }
        front = z * wide;
        let n = normalize(vec3<f32>(d.x, -z - 0.15, d.y));
        let film = pow(1.0 - z, 1.3);
        let way = reflect(-see, n);
        var glint = vec3<f32>(0.0);
        for (var l = 0; l < 4; l++) {
            let lamp = model.custom[12 + l];
            let to = lamp.xyz - p;
            let far = length(to) + 1e-3;
            glint += WARM * lamp.w * pow(max(dot(way, to / far), 0.0), 60.0) / (0.6 + 0.25 * far * far);
        }
        let colour = white(p, n) * (0.10 + 0.95 * film) + glint * 1.6;
        out = vec4<f32>(colour, 0.10 + 0.80 * film);
    }
    return out;
}
fn foam(q: vec2<f32>, seed: f32, p: vec3<f32>, see: vec3<f32>) -> vec4<f32> {
    return foam_sized(q, seed, p, see, length(fwidth(q)));
}
// The same, for a pixel `pixel` wide on `q`. A browser compares neighbouring pixels only where all
// of them still run, so a caller that may have returned or branched already takes the size itself
// before it does.
fn foam_sized(q: vec2<f32>, seed: f32, p: vec3<f32>, see: vec3<f32>, pixel: f32) -> vec4<f32> {
    let full = much(q);
    if (full < 0.004) { return vec4<f32>(0.0); }
    let n = vec3<f32>(0.0, -1.0, 0.0);
    // Froth: clots with ragged edges, and in them grains that catch the light or do not.
    let clots = cell(q * 24.0 + seed * 31.0) * 0.45 + cell(q * 53.0 - seed * 17.0) * 0.33 + cell(q * 118.0 + seed * 7.0) * 0.22;
    let fine = cell(q * 170.0 + seed * 40.0) * 0.5 + cell(q * 330.0 - seed * 23.0) * 0.5;
    let grain = mix(fine, 0.5, smoothstep(0.002, 0.007, pixel));
    let over = full * 1.15 + (clots - 0.5) * 1.5 - 0.62;
    let thick = smoothstep(0.0, 0.10 + 6.0 * pixel, over);
    let heap = clamp(over * 1.6, 0.0, 1.0);
    var sum = vec4<f32>(white(p, n) * (0.35 + 0.75 * grain + 0.45 * heap), thick * (0.55 + 0.40 * heap));
    var small = bubbles(q, 0.019, seed, p, see);
    small.a *= (1.0 - smoothstep(0.004, 0.012, pixel)) * (1.0 - 0.6 * thick);
    sum = over_it(sum, small);
    var big = bubbles(q + 0.31, 0.047, seed + 0.37, p, see);
    big.a *= 1.0 - smoothstep(0.009, 0.028, pixel);
    return over_it(sum, big);
}
fn over_it(under: vec4<f32>, top: vec4<f32>) -> vec4<f32> {
    let a = top.a + under.a * (1.0 - top.a);
    return vec4<f32>((top.rgb * top.a + under.rgb * under.a * (1.0 - top.a)) / max(a, 1e-3), a);
}
"#;
