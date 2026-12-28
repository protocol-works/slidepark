// The house and the beam in it. 3 = (the rider, the clock of the film, how high the rider's rail
// is, seconds), 4 = (where the sheet starts, ends, the lens, what is on), 5 = (how high the lens is,
// its radius, the floor, the ceiling), 6 = (where the film jams).
fn lens_at() -> vec3<f32> { return vec3<f32>(model.custom[4].z, model.custom[5].x, 0.0); }
// The colour of the lamp through this film.
fn hue() -> vec3<f32> {
    let k = model.custom[4].w;
    let burnt = smoothstep(-1.5, 1.0, model.custom[3].x - model.custom[6].x);
    let c = select(select(vec3<f32>(1.0, 0.72, 0.46), vec3<f32>(1.0, 0.76, 0.46), k < 1.5), vec3<f32>(0.56, 0.74, 0.86), k < 0.5);
    return mix(c, vec3<f32>(1.0, 0.86, 0.66), burnt);
}
// How much of the show there is: none of it where the change of scene is.
fn shows() -> f32 {
    let x = model.custom[3].x;
    return smoothstep(-9.0, -4.0, x) * smoothstep(model.custom[4].z + 6.0, model.custom[4].z - 1.0, x);
}
// The smoke in the beam between the eye and a point `span` metres off: what it adds, and how much of
// the point it leaves. `tint` is what the film has in this direction.
fn air(eye: vec3<f32>, way: vec3<f32>, span: f32, tint: vec3<f32>) -> vec4<f32> {
    let to = lens_at() - eye;
    let far = max(length(to), 0.5);
    let a = acos(clamp(dot(way, to / far), -1.0, 1.0));
    let edge = max(a - atan2(model.custom[5].y, far), 0.0);
    let part = clamp(span / far, 0.0, 1.0);
    // Rays: the picture is made of them, so some are bright and some dark, and they drift.
    let off = way - to / far * dot(way, to / far);
    let round = off.yz / max(length(off.yz), 1e-4);
    let t = model.custom[3].w;
    let ray = noise2(round * 3.3 + vec2<f32>(t * 0.05, 3.0)) * 0.6 + noise2(round * 9.0 + vec2<f32>(7.0, t * 0.09)) * 0.4;
    let curl = noise3(vec3<f32>(way.yz * 3.2, t * 0.07) + vec3<f32>(0.0, -t * 0.03, eye.x * 0.05));
    let burst = smoothstep(0.32, 0.78, ray);
    let halo = 0.42 * exp(-edge * 9.0) + (0.05 + 0.30 * burst) * exp(-edge * 2.1) * (0.55 + 0.9 * curl);
    let thick = 1.0 - exp(-span * 0.022);
    // Close to the glass there is less and less of it in between, and none behind it.
    let left = smoothstep(1.0, 15.0, to.x);
    let c = tint * (halo * part * part * left + 0.055 * thick * mix(0.3, 1.0, left)) * shows();
    return vec4<f32>(c, exp(-span * 0.020 * shows()));
}
