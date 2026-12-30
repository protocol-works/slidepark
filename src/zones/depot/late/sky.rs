//! The sky of the last evening: what stands in the arched windows, the hole over the hill the tram goes
//! into, and the stars that come in by it.

use std::f32::consts::{PI, TAU};

use relic::core::math::hash;
use relic::prelude::*;

use super::super::shell::{WINDOW_HALF, WINDOW_SILL, WINDOW_SPRING};
use super::super::{HALF_L, HALF_W, TRACKS, WALL_T};
use super::path::{self, WALL, axis};
use super::state::ease;
use crate::interact::kit::{Parts, plain};
use crate::sea::COMMON_WGSL;

/// How wide the hole in the evening is, in metres to either side, and how far out.
const HOLE: f32 = 84.0;
const FAR: f32 = 146.0;
/// How many stars have come in.
const STARS: usize = 420;

/// The stars, for whoever looks out along `dir`.
const STARS_WGSL: &str = r#"
fn star(p: vec2<f32>, size: f32) -> f32 {
    let i = floor(p);
    let h = hash22(i + 0.5);
    let r = length(fract(p) - 0.2 - 0.6 * h);
    let bright = hash21(i + 9.7);
    return smoothstep(size * (0.45 + 0.55 * bright), 0.0, r) * pow(bright, 6.0);
}
"#;

/// Uniform 0 = (how far it is open, seconds).
const NIGHT_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let open = model.custom[0].x;
    let time = model.custom[0].y;
    let p = in.uv * 2.0 - 1.0;
    let r = length(p);
    let round = p / max(r, 1e-3);
    // Its edge is no line: the evening thins out into it, in wisps.
    let torn = noise2(round * 2.4 + time * 0.03) * 0.20
        + noise2(round * 6.0 - time * 0.04 + r * 3.0) * 0.12
        + noise2(p * 11.0 + time * 0.05) * 0.06;
    let edge = open * (1.0 - torn);
    let inside = smoothstep(edge, edge * 0.52 - 0.001, r);
    // One looks through it, not at it: what is there goes by the way one looks, and the nearer of it goes by
    // faster than the rest.
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    let q = dir.xy / max(-dir.z, 0.05);
    let deep = smoothstep(0.95, 0.0, r / max(open, 1e-3));
    var night = mix(vec3<f32>(0.022, 0.008, 0.052), vec3<f32>(0.0020, 0.0026, 0.013), deep);
    let near = noise2(q * 5.0 + p * 1.4 + 3.0) * 0.6 + noise2(q * 14.0 + p * 2.2 - time * 0.01) * 0.4;
    let far = noise2(q * 9.0 - 7.0) * 0.6 + noise2(q * 27.0) * 0.4;
    night += vec3<f32>(0.070, 0.016, 0.085) * smoothstep(0.42, 0.90, near) * (0.35 + deep);
    night += vec3<f32>(0.010, 0.032, 0.085) * smoothstep(0.40, 0.85, far) * deep;
    let white = vec3<f32>(0.95, 0.88, 1.0);
    night += white * star(q * 34.0 + p * 1.5, 0.055) * 4.8;
    night += white * star(q * 71.0 + p * 0.6 + 31.0, 0.065) * 2.2;
    night += white * star(q * 150.0 - 11.0, 0.09) * 1.0;
    // The last of the light catches in the wisps.
    let rim = smoothstep(0.25, 0.75, inside) * smoothstep(1.0, 0.55, inside);
    night += mix(vec3<f32>(0.40, 0.09, 0.24), vec3<f32>(0.75, 0.32, 0.12), noise2(round * 3.0 + 5.0)) * rim * 0.55;
    return vec4<f32>(night * (1.0 - model.custom[15].w), inside);
}
"#;

/// Hangs that hole. It is shut.
pub fn night(scene: &mut Scene) -> NodeId {
    let back = (axis(0.0) - axis(FAR)).normalize_or(Vec3::Z);
    let shader =
        ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{STARS_WGSL}{NIGHT_WGSL}"))
            .transparent()
            .with_double_sided(true);
    let mut pane = Parts::new();
    pane.sheet(1, 1, |u, v| {
        let at = Vec3::new(2.0 * u - 1.0, 2.0 * v - 1.0, 0.0) * HOLE;
        (at, [u, v])
    });
    let node = scene.add(
        Mesh::from_shader(Geometry::custom(pane.mesh()), shader)
            .with_name("late-night")
            .with_position(axis(FAR))
            .with_rotation(Quat::from_rotation_arc(Vec3::Z, back))
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
    );
    scene.set_visible(node, false);
    node
}

/// What stands outside the arched windows, by the way one looks: the evening over the hill, and then the
/// night, which comes from the doors. In the end there is coloured glass instead, light by light.
/// Uniform 0 = (how far the night has come, seconds, -, how far along the shed there is).
const OUTSIDE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let time = model.custom[0].y;
    let which = hash21(floor(vec2<f32>(in.uv.x / 0.4, (in.uv.y - 2.0) / 0.52)) + floor(in.world_pos.z / 5.0) * 3.0 + 0.5);
    if ((model.custom[0].w - in.world_pos.z) / 7.0 > 0.15 + 0.8 * which) { discard; }
    // From window to window, away from the doors.
    let far = (in.world_pos.z + 20.0) / 40.0;
    let night = smoothstep(0.0, 1.0, model.custom[0].x * 1.9 - 0.9 * far);
    // Old glass: every light is hung a little differently and is not quite flat.
    let light = floor(vec2<f32>(in.uv.x / 0.4, (in.uv.y - 2.0) / 0.52));
    let own = hash22(light + floor(in.world_pos.z / 3.0) * 7.0 + 0.5) - 0.5;
    let wave = vec2<f32>(noise2(in.uv * 5.0), noise2(in.uv * 5.0 + 19.0)) - 0.5;
    let dir = normalize(in.world_pos - scene.camera_pos.xyz + vec3<f32>(0.0, own.y * 0.12 + wave.y * 0.10, own.x * 0.14 + wave.x * 0.10));
    let round = atan2(dir.x, -dir.z);
    let high = dir.y;
    // The sun is down behind the hill at the end of the shed.
    let west = pow(0.5 + 0.5 * cos(round - 0.4), 2.0);
    var sky = mix(vec3<f32>(1.00, 0.46, 0.17), vec3<f32>(0.42, 0.36, 0.42), smoothstep(0.0, 0.42, high));
    sky = mix(sky, vec3<f32>(0.20, 0.26, 0.40), smoothstep(0.25, 0.95, high));
    sky *= 0.55 + 0.75 * west;
    let cloud = noise2(vec2<f32>(round * 5.0, high * 26.0)) * 0.6 + noise2(vec2<f32>(round * 13.0, high * 60.0)) * 0.4;
    sky += vec3<f32>(0.42, 0.15, 0.09) * smoothstep(0.52, 0.85, cloud) * smoothstep(0.75, 0.15, high) * (0.4 + west);
    // Trees stand before it, dark, with light between the leaves.
    let crowns = 0.09 + 0.15 * noise2(vec2<f32>(round * 3.2, 1.0)) + 0.055 * noise2(vec2<f32>(round * 19.0, 4.0)) + 0.02 * noise2(vec2<f32>(round * 70.0, 9.0));
    let leaves = noise2(vec2<f32>(round * 60.0, high * 75.0));
    let trees = smoothstep(crowns + 0.012, crowns - 0.012, high + 0.02 * leaves);
    let holes = smoothstep(0.80, 0.95, leaves) * smoothstep(crowns - 0.12, crowns, high);
    let wood = mix(vec3<f32>(0.022, 0.020, 0.018), vec3<f32>(0.085, 0.046, 0.022), smoothstep(-0.1, crowns, high) * west);
    // It is no brighter than the lamps in the shed, or it would be white.
    let evening = mix(sky, wood, trees * (1.0 - 0.7 * holes)) * vec3<f32>(0.27, 0.23, 0.22);
    // The night has no hill in it: it goes on down.
    let q = vec2<f32>(round * 1.0, high * 1.15);
    let dust = noise2(q * 4.0 + 3.0) * 0.6 + noise2(q * 11.0 + time * 0.004) * 0.4;
    let band = exp(-pow((high - 0.25 - 0.35 * sin(round + 0.6)) * 3.4, 2.0));
    var dark = mix(vec3<f32>(0.010, 0.009, 0.034), vec3<f32>(0.003, 0.005, 0.022), smoothstep(-0.2, 0.7, high));
    dark += vec3<f32>(0.055, 0.026, 0.095) * band * smoothstep(0.30, 0.80, dust);
    dark += vec3<f32>(0.006, 0.030, 0.050) * smoothstep(0.45, 0.85, noise2(q * 2.4 - 5.0));
    let white = vec3<f32>(0.90, 0.88, 1.0);
    // The stars are looked up by the way one looks, not by that through the glass: it would draw each of them out.
    let straight = normalize(in.world_pos - scene.camera_pos.xyz);
    let s = vec2<f32>(atan2(straight.x, -straight.z), straight.y * 1.15);
    dark += white * (star(s * 21.0, 0.043) * 5.2 + star(s * 47.0 + 31.0, 0.06) * 2.4 + star(s * 90.0 - 7.0, 0.085) * (0.6 + 1.8 * band));
    var c = mix(evening, dark * 0.50, night);
    // Putty and a little dust in the corners of every light.
    let in_light = abs(fract(vec2<f32>(in.uv.x / 0.4, (in.uv.y - 2.0) / 0.52)) - 0.5) * 2.0;
    let corner = pow(in_light.x, 6.0) + pow(in_light.y, 6.0);
    c = mix(c, vec3<f32>(0.10, 0.075, 0.055) * (1.0 - 0.75 * night), 0.35 * clamp(corner, 0.0, 1.0));
    return vec4<f32>(c * model.custom[0].z * (1.0 - model.custom[15].w), 1.0);
}
"#;

/// Glazes the arched windows at `places` (where along the shed, and in which wall) with that.
pub fn windows(scene: &mut Scene, places: &[(f32, f32)]) -> NodeId {
    const ROUND: u32 = 20;
    let mut glass = Parts::new();
    for &(z, side) in places {
        // In the plane of the frames, a hand's breadth further out than what is in them today.
        let x = side * (HALF_W + WALL_T * 0.45 + 0.02);
        let at = |along: f32, y: f32| (Vec3::new(x, y, z - side * along), [along + 1.2, y]);
        let half = WINDOW_HALF;
        glass.sheet(1, 1, |u, v| {
            at(
                half * (2.0 * u - 1.0),
                WINDOW_SILL + (WINDOW_SPRING - WINDOW_SILL) * (1.0 - v),
            )
        });
        glass.sheet(ROUND, 1, |u, v| {
            let turn = PI * (1.0 - u);
            at(
                half * turn.cos() * (1.0 - v),
                WINDOW_SPRING + half * turn.sin() * (1.0 - v),
            )
        });
    }
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{STARS_WGSL}{OUTSIDE_WGSL}"))
        .with_double_sided(true)
        .with_uniform(0, [0.0, 0.0, 1.0, -99.0]);
    scene.add(
        Mesh::from_shader(Geometry::custom(glass.mesh()), shader)
            .with_name("late-windows")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
    )
}

/// The night all round, over the shed once that has no roof and under it once there is no hill. It comes up from behind the doors.
/// Uniform 0 = (how far it has come, seconds, how near it is to the night of the ride, in which there is more to see).
const OVER_WGSL: &str = r#"
// Stars all over the sky, with no pole where they crowd: on the six faces of a box round the eye.
fn all_stars(dir: vec3<f32>, many: f32, size: f32) -> f32 {
    let a = abs(dir);
    var p = dir.xy / a.z;
    var face = 3.0 + sign(dir.z);
    if (a.x > a.y && a.x > a.z) {
        p = dir.zy / a.x;
        face = 9.0 + sign(dir.x);
    } else if (a.y > a.z) {
        p = dir.xz / a.y;
        face = 15.0 + sign(dir.y);
    }
    return star(p * many + face * 40.0, size);
}

@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let time = model.custom[0].y;
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    // It has a front, which is a sky wide and has no line.
    let front = model.custom[0].x * 2.0 - 0.5 - 0.5 * dir.z;
    let grain = fract(52.9829189 * fract(dot(floor(in.clip_pos.xy), vec2<f32>(0.06711056, 0.00583715))));
    if (smoothstep(0.0, 1.0, front) <= grain) { discard; }
    let high = dir.y;
    // Clouds that have no direction in which they are drawn out.
    let near = noise2(dir.xz * 3.1 + dir.y * 2.0 + 3.0) * 0.5 + noise2(dir.xy * 6.7 - dir.z * 3.0 + 8.0) * 0.3
        + noise2(dir.zy * 14.0 + dir.x * 5.0 + time * 0.004) * 0.2;
    let fine = noise2(dir.xz * 23.0 + dir.y * 17.0) * 0.6 + noise2(dir.yx * 47.0 - dir.z * 31.0) * 0.4;
    var dark = mix(vec3<f32>(0.017, 0.010, 0.046), vec3<f32>(0.004, 0.006, 0.028), smoothstep(-0.1, 0.7, high));
    dark += vec3<f32>(0.046, 0.020, 0.080) * smoothstep(0.40, 0.80, near);
    // The Milky Way goes the length of the shed, up from behind the doors and over the roof.
    let off = dot(dir, normalize(vec3<f32>(1.0, 0.24, 0.16))) + 0.05 * (near - 0.5);
    let band = exp(-pow(off * 4.2, 2.0));
    let core = exp(-pow(off * 10.0, 2.0));
    let lanes = smoothstep(0.30, 0.62, near * 0.55 + fine * 0.45 + 0.10 * abs(off) * 10.0);
    dark += (vec3<f32>(0.026, 0.020, 0.055) * band + vec3<f32>(0.066, 0.042, 0.050) * core) * (0.18 + 0.82 * lanes) * (0.55 + 0.9 * fine);
    let white = vec3<f32>(0.92, 0.90, 1.0);
    let gold = vec3<f32>(1.0, 0.74, 0.50);
    dark += white * all_stars(dir, 11.0, 0.018) * 18.0;
    dark += gold * all_stars(dir.zxy, 15.0, 0.020) * 12.0;
    dark += white * (all_stars(dir, 31.0, 0.038) * 7.2 + all_stars(dir.yzx, 62.0, 0.06) * (1.6 + 4.8 * band));
    return vec4<f32>(dark * mix(0.34, 1.0, model.custom[0].z) * (1.0 - model.custom[15].w), 1.0);
}
"#;

/// Hangs that night behind everything.
pub fn over(scene: &mut Scene) -> NodeId {
    const ROUND: f32 = 225.0;
    let mut dome = Parts::new();
    // It goes on under the shed, where the hill was.
    const LOW: f32 = -1.5;
    dome.sheet(32, 20, |u, v| {
        let (s, c) = (TAU * u).sin_cos();
        let (up, out) = (LOW + (PI * 0.5 - LOW) * v).sin_cos();
        (Vec3::new(s * out, up, c * out) * ROUND, [u, v])
    });
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{STARS_WGSL}{OVER_WGSL}")).with_double_sided(true);
    scene.add(
        Mesh::from_shader(Geometry::custom(dome.mesh()), shader)
            .with_name("late-over")
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
    )
}

/// Sets the first two numbers of the shader of `node`: how far it has got, and the time.
pub fn set(scene: &mut Scene, node: NodeId, k: f32, time: f32) {
    if let Some(shader) = scene.shader_mut(node) {
        (shader.uniforms[0][0], shader.uniforms[0][1]) = (k, time);
    }
}

/// Lets the night over the shed go over into that of the ride, by `k`.
pub fn nears(scene: &mut Scene, over: NodeId, k: f32) {
    if let Some(shader) = scene.shader_mut(over) {
        shader.uniforms[0][2] = k;
    }
}

/// Fills the arched windows with other glass, which hangs behind this, up to `z` along the shed.
pub fn fill(scene: &mut Scene, windows: NodeId, z: f32) {
    if let Some(shader) = scene.shader_mut(windows) {
        shader.uniforms[0][3] = z;
    }
}

/// The shade over the yard ends at a line 25 metres out. In 1988 no weeds hide that, so from there on
/// this one goes on under the trees and thins out over the setts.
const SHADE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz;
    let crowns = noise2(p * vec2<f32>(0.22, 0.10)) * 0.65 + noise2(p * vec2<f32>(0.75, 0.30) + 7.0) * 0.35;
    let thin = smoothstep(0.38, 1.0, in.uv.y * 1.35 - 0.55 * crowns * in.uv.y);
    return vec4<f32>(0.004, 0.003, 0.004, 0.95 * smoothstep(0.0, 0.14, in.uv.y) * (1.0 - thin) * (1.0 - 0.35 * crowns * in.uv.y));
}
"#;

/// The shadow of the car on the ground, when it hangs over it. Uniform 0 = (how high it hangs, -).
const UNDER_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = abs(in.uv * 2.0 - 1.0);
    let soft = 0.10 + 0.55 * model.custom[0].x;
    let shade = smoothstep(1.0, 1.0 - soft, p.x) * smoothstep(1.0, 1.0 - soft * 0.4, p.y);
    return vec4<f32>(0.004, 0.003, 0.002, 0.45 * shade * smoothstep(0.0, 0.25, model.custom[0].x));
}
"#;

/// Lays a sheet of shade.
fn shaded(scene: &mut Scene, wgsl: &str, name: &str, sheet: Parts) -> NodeId {
    let shader = ShaderMaterial::from_fragment(format!("{COMMON_WGSL}{wgsl}")).transparent();
    scene.add(
        Mesh::from_shader(Geometry::custom(sheet.mesh()), shader)
            .with_name(name)
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
    )
}

/// Lays the shade over the yard.
pub fn shade(scene: &mut Scene) -> NodeId {
    let near = -HALF_L - WALL_T - 17.0;
    let mut sheet = Parts::new();
    sheet.sheet(1, 1, |u, v| {
        (Vec3::new(120.0 * u - 60.0, 0.03, near - 44.0 * v), [u, v])
    });
    shaded(scene, SHADE_WGSL, "late-shade", sheet)
}

/// Lays the shadow of the car, `half` as wide and as long, round `middle`.
pub fn under(scene: &mut Scene, middle: Vec3, half: Vec2) -> NodeId {
    let mut sheet = Parts::new();
    sheet.sheet(1, 1, |u, v| {
        let at = Vec3::new(half.x * (2.0 * u - 1.0), 0.0, half.y * (1.0 - 2.0 * v));
        (middle + at, [u, v])
    });
    shaded(scene, UNDER_WGSL, "late-under", sheet)
}

/// The stars that have come in: they drift from the doors down the shed, under the roof, and are as small as
/// dust and do not go out.
pub fn stars(scene: &mut Scene) -> NodeId {
    let look = plain(0xffffff, 1.0, 0.0).with_emissive(9.0);
    let mut mesh = InstancedMesh::new(Geometry::custom(super::dust::speck()), look, STARS)
        .with_name("late-stars")
        .with_cast_shadow(false)
        .with_receive_shadow(false)
        .with_pickable(false)
        .with_reflect_in_mirrors(false);
    for index in 0..STARS {
        let k = hash(index as i32, 71);
        let [r, g, b] = if k < 0.2 {
            [1.0, 0.55, 0.32]
        } else if k < 0.5 {
            [0.62, 0.50, 1.0]
        } else {
            [0.95, 0.92, 1.0]
        };
        mesh.set_color_at(index, [r, g, b]);
    }
    scene.add_instanced_mesh(mesh)
}

/// What wheels, shoes and oil have left on the floor of the shed by the last evening of the summer.
const MARKS_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos.xz;
    let side = smoothstep(0.0, 0.05, in.uv.x) * smoothstep(0.0, 0.05, 1.0 - in.uv.x)
        * smoothstep(0.0, 0.04, in.uv.y) * smoothstep(0.0, 0.04, 1.0 - in.uv.y);
    let worn = noise2(p * 1.7 + 4.0) * 0.6 + noise2(p * 6.0) * 0.4;
    let fine = noise2(p * 34.0) * 0.6 + noise2(p * 90.0) * 0.4;
    var a = 0.0;
    // Trolleys: pairs of wheels that wander along the shed.
    for (var i = 0; i < 4; i++) {
        let k = f32(i);
        let way = 0.95 * sin(k * 2.4 + 0.4) + (0.32 + 0.1 * k) * sin(p.y * (0.13 + 0.05 * k) + k * 2.1);
        let wheel = abs(abs(p.x - way) - 0.31);
        a = max(a, smoothstep(0.034, 0.010, wheel) * smoothstep(0.34, 0.72, worn + 0.08 * sin(k * 5.0)) * 0.42);
    }
    // Oil: drops, with a stain round them.
    let cell = floor(p * 0.8);
    let own = hash22(cell + 0.5);
    let far = length(fract(p * 0.8) - 0.25 - 0.5 * own) / (0.05 + 0.24 * pow(hash21(cell + 3.7), 3.0));
    let ragged = far + 0.35 * (worn - 0.5) + 0.12 * (fine - 0.5);
    let has = step(0.45, hash21(cell + 8.1));
    a = max(a, has * (smoothstep(1.0, 0.80, ragged) * 0.62 + smoothstep(1.7, 0.7, ragged) * 0.20));
    // Everybody walks down the middle.
    a = max(a, 0.24 * smoothstep(0.45, 0.80, worn) * smoothstep(1.7, 0.4, abs(p.x)));
    // They are lit by nothing: when the night comes in they have to go dark with the floor.
    let left = 1.0 - 0.97 * model.custom[0].x;
    return vec4<f32>(vec3<f32>(0.016, 0.013, 0.011) * left, a * side * (0.72 + 0.5 * fine));
}
"#;

/// Lays that on the floor, but for what comes out of it later.
pub fn marks(scene: &mut Scene) -> NodeId {
    let mut sheet = Parts::new();
    let [west, east] = path::TORN;
    for ([x0, x1], [z0, z1]) in [
        ([-1.65, 1.95], [-HALF_L + 0.2, HALF_L - 3.5]),
        ([-6.3, -4.3], [west + 0.9, HALF_L - 0.5]),
        ([4.4, 6.4], [east + 0.6, 12.5]),
    ] {
        sheet.sheet(1, 1, |u, v| {
            (Vec3::new(x0 + (x1 - x0) * u, 0.0075, z1 + (z0 - z1) * v), [u, v])
        });
    }
    shaded(scene, MARKS_WGSL, "late-marks", sheet)
}

/// How far from the eye they keep, and how high over the floor.
const KEEPS_OFF: f32 = 1.5;
const LOWEST: f32 = 2.45;

/// Draws them `t` seconds after the car let go, for somebody whose eye is at `eye`.
pub fn drift(scene: &mut Scene, stars: NodeId, t: f32, eye: Vec3) {
    let Some(mesh) = scene.instanced_mesh_mut(stars) else {
        return;
    };
    mesh.refit_matrices(|index, matrix| {
        let own = |salt: i32| hash(index as i32 + 40, salt);
        // Each comes in by one of the doors and goes the length of the shed in a minute or two.
        let pace = 0.16 + 0.22 * own(1);
        let gone = (own(2) * 36.0 + t * pace) % 36.0;
        let z = WALL + 0.4 + gone;
        let spread = ease(gone / 8.0);
        let door = TRACKS[index % 2] + (own(3) - 0.5) * 2.6;
        let hall = (own(3) - 0.5) * 12.4;
        let low = 1.2 + 4.4 * own(4);
        // Over everybody's head, and under the ties of the roof.
        let high = 3.4 + 4.2 * own(4).powf(0.7);
        let at = Vec3::new(
            door + (hall - door) * spread + 0.25 * (t * 0.21 + own(5) * TAU).sin(),
            low + (high - low) * spread + 0.18 * (t * 0.27 + own(6) * TAU).sin(),
            z,
        );
        // One walks about under them, and none is ever before the eye.
        let at = at.with_y(at.y.max(LOWEST + 0.5 * own(8)));
        let off = ease((at.distance(eye) - KEEPS_OFF) / 0.7);
        let there = ease((path::front(t) - 14.0 - gone * 0.45) / 6.0)
            * ease(gone / 1.5)
            * ease((36.0 - gone) / 5.0)
            * off;
        let size = (0.0045 + 0.010 * own(7).powi(3)) * there;
        *matrix = Mat4::from_scale_rotation_translation(Vec3::splat(size), Quat::IDENTITY, at);
    });
}
