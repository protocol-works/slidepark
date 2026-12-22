// The corridor's shape and its lamps, for its walls and for what hangs on them. 4 = (where it
// starts, ends, half its width, its height), 5 = (it squares off from, to, goes round from, to),
// 6 = (turns from, to, again from, to), 7 = (from door to door, the first and last lamp).
fn turn_at(x: f32) -> f32 {
    return 1.5707963 * (smoothstep(model.custom[6].x, model.custom[6].y, x) + smoothstep(model.custom[6].z, model.custom[6].w, x));
}
// Back out of the twist: as if the corridor had never been turned.
fn untwist(x: f32, v: vec3<f32>) -> vec3<f32> {
    let a = turn_at(x);
    let c = cos(a);
    let s = sin(a);
    return vec3<f32>(v.x, v.y * c + v.z * s, v.z * c - v.y * s);
}
fn sunk(x: f32) -> f32 {
    return (model.custom[4].w * 0.5 - 0.79) * smoothstep(14.0, 22.0, x) * (1.0 - smoothstep(model.custom[5].z, model.custom[5].w, x));
}
// The light of the wall lamps on a surface at `q` that faces `n`, both as if never turned.
fn lamps(q: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let pitch = model.custom[7].x;
    let i = round((q.x - model.custom[7].y) / pitch);
    var sum = 0.0;
    for (var k = -2; k <= 2; k++) {
        let x = model.custom[7].y + (i + f32(k)) * pitch;
        let on = smoothstep(model.custom[7].y - 0.1, model.custom[7].y, x) * smoothstep(model.custom[7].z + 0.1, model.custom[7].z, x);
        for (var j = -1; j <= 1; j += 2) {
            let d = vec3<f32>(x, 0.98, f32(j) * (model.custom[4].z - 0.17)) - q;
            let r2 = dot(d, d);
            // A shade: most of it goes up and down, a little through the cloth.
            let up = abs(d.y) * inverseSqrt(r2 + 0.01);
            sum += on * (max(dot(n, d) * inverseSqrt(r2), 0.0) + 0.08) * (0.16 + 1.25 * up * up * up) / (0.09 + r2);
        }
    }
    return vec3<f32>(1.0, 0.70, 0.42) * sum * 0.72;
}
// What comes from everywhere: a little of the lamps, and the light of the slides at both ends.
fn around(x: f32) -> vec3<f32> {
    return vec3<f32>(0.074, 0.055, 0.041)
        + vec3<f32>(0.62, 0.30, 0.22) * exp(-max(x - model.custom[4].x, 0.0) / 4.5)
        + vec3<f32>(1.0, 0.70, 0.40) * 0.42 * smoothstep(model.custom[7].w - 0.02, model.custom[7].w + 0.4, x) * exp(-max(x - model.custom[7].w, 0.0) / 3.2)
        + vec3<f32>(0.34, 0.27, 0.11) * exp(-max(model.custom[4].y - x, 0.0) / 3.0);
}
