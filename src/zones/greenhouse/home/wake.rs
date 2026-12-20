//! What the whale brings with it and leaves behind: kelp that trails from its jaw and flippers and
//! drags over the panes, and the air that creeps up the outside of the glass after it has passed.

use relic::core::Vertex;
use relic::prelude::*;

use super::whale::{GROWN, HELD};
use crate::interact::kit::Parts;
use crate::links::whale::shape;
use crate::links::whale::skin::{SPINE_WGSL, stroke};
use crate::sea::{COMMON_WGSL, MODULE_WGSL, Sea};
use crate::zones::greenhouse::{AISLE_TOP_Y, COL_X, EAVE_Y, HALF_L, HALF_W, SPRING_Y, VAULT_R};
use crate::zones::whale::body;

/// What the kelp is called, and the bubbles.
pub const TRAIL: &str = "home-kelp";
pub const BUBBLES: &str = "home-bubbles";
/// The uniform of the bubbles that says where the whale is: the seconds it has been looked at, the
/// way it swims, the metres its jaw has come and how fast it is.
pub const STATE: usize = 0;

/// A number between 0 and 1 that belongs to `k`.
pub(super) fn roll(k: u32) -> f32 {
    let mut h = k.wrapping_mul(0x9e37_79b9) ^ 0x5bd1_e995;
    h = (h ^ (h >> 15)).wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 13)).wrapping_mul(0xc2b2_ae35);
    ((h ^ (h >> 16)) >> 8) as f32 / 16_777_216.0
}

/// Keeps it out of the house: what comes down on the glass slides over it.
/// Uniforms 8 and 9 hold the outline of the house, and from 5 on the whale's own how she swims.
const TRAIL_WGSL: &str = r#"
const GROWN: f32 = 3.0;
fn kept_off(p: vec3<f32>) -> vec3<f32> {
    let a = model.custom[8];
    let b = model.custom[9];
    if (abs(p.z) > a.w || abs(p.x) > b.x) { return p; }
    var q = p;
    if (abs(p.x) < b.y) {
        q.y = max(p.y, a.x + sqrt(max(a.y * a.y - p.x * p.x, 0.0)));
    } else {
        let k = (abs(p.x) - b.y) / (b.x - b.y);
        q.y = max(p.y, mix(a.z, b.z, k));
    }
    return q;
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let t = model.custom[5].x;
    let phase = t * model.custom[10].x;
    let mirror = model.custom[10].w;
    // `uv.x` holds how far along its strand this is, in tenths of a metre, and then which blade
    // of the picture it belongs to and the place across it; from 3 it is the stalk.
    let tenths = floor(v.uv.x / 4.0);
    let cell = v.uv.x - tenths * 4.0;
    let d = tenths * 0.1;
    var p = v.pos;
    var n = unpacked(v.normal_oct);
    // Hung on the skin by its holdfast, or on a flipper, and so it goes where that goes.
    var root = vec3<f32>(p.xy, p.z - d) / GROWN;
    let side = sign(root.x);
    let shoulder = vec3<f32>(SHOULDER.x * side, SHOULDER.yz);
    let span = length(root.xy - shoulder.xy) / 3.75;
    if (abs(root.x) > 1.95) {
        root = shoulder + spun(root - shoulder, sculled(side, span, phase));
    }
    p += bowed(vec4<f32>(root, 1.0), root.z, phase) * GROWN - vec3<f32>(v.pos.xy, v.pos.z - d);
    let slow = d * 0.42 - t * 2.1 + v.pos.x * 0.9;
    p += vec3<f32>(sin(slow), 0.35 * cos(slow * 1.3), 0.0) * (0.055 * d);
    if (cell < 3.0) {
        p += n * (0.10 * v.uv.y * sin(t * 4.1 + d * 5.0 - v.uv.y * 4.5));
    }
    let sided = vec3<f32>(mirror, 1.0, 1.0);
    var at = (model.world * vec4<f32>(p * sided, 1.0)).xyz;
    let face = (model.normal_mat * vec4<f32>(n * sided, 0.0)).xyz;
    // The weight of its holdfast takes it down.
    at.y -= 0.12 * d * d / (1.0 + 0.12 * d);
    return shown(kept_off(at), face, vec2<f32>(cell, v.uv.y));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let sun = normalize(model.custom[0].xyz);
    let deep = model.custom[1].rgb;
    let haze = model.custom[2].rgb;
    let to_eye = scene.camera_pos.xyz - in.world_pos;
    let far = length(to_eye);
    let view = to_eye / max(far, 0.01);
    var n = normalize(in.world_normal);
    if (dot(n, view) < 0.0) { n = -n; }
    let picture = textureSample(tex0, tex_sampler, vec2<f32>((floor(min(in.uv.x, 2.999)) + 0.02 + 0.96 * fract(in.uv.x)) / 3.0, 1.0 - in.uv.y));
    var albedo = picture.rgb * picture.rgb * vec3<f32>(0.62, 0.70, 0.45);
    var thin = 1.0;
    if (in.uv.x >= 3.0) {
        albedo = vec3<f32>(0.16, 0.105, 0.03);
        thin = 0.2;
    } else if (picture.a < 0.45) {
        discard;
    }
    let through = max(-dot(n, sun), 0.0) + 0.35;
    let lit = model.custom[4].rgb * model.custom[4].w * (0.35 + 0.5 * net(in.world_pos.xz / 1.3, scene.time.x));
    let color = albedo * (haze * 0.7 + lit + model.custom[3].rgb * vec3<f32>(1.1, 1.0, 0.45) * through * thin * 0.85);
    let keep = exp(-vec3<f32>(2.1, 0.82, 0.62) * model.custom[1].w * far);
    let veil = mix(deep * 0.55, haze, pow(smoothstep(0.0, 1.0, max(-view.y, 0.0)), 1.25));
    return vec4<f32>((color * keep + (vec3<f32>(1.0) - keep) * veil) * model.custom[2].w, 1.0);
}
"#;

/// One blade from `foot`, leaving along `out` and swept back by the water.
fn blade(mesh: &mut MeshData, foot: Vec3, out: Vec3, d: f32, seed: u32) {
    const ALONG: u16 = 5;
    let own = |k: u32| roll(seed.wrapping_mul(31).wrapping_add(k));
    let size = 0.75 + 0.65 * own(1);
    let wide = size * (0.10 + 0.04 * own(2));
    let cell = (own(3) * 2.999).floor();
    let tenths = (d * 10.0).round() * 4.0;
    let mut along = (out + Vec3::Z * 0.5).normalize_or(out);
    let mut at = foot;
    let base = mesh.vertices.len() as u16;
    for j in 0..=ALONG {
        let v = f32::from(j) / f32::from(ALONG);
        let flat = Quat::from_axis_angle(along, (own(4) - 0.5) * 2.4 + v * (own(5) - 0.5) * 2.0);
        let side = flat * along.cross(Vec3::Y).normalize_or(Vec3::X);
        let face = side.cross(along).normalize_or(Vec3::Y);
        for x in [-1.0_f32, 1.0] {
            let p = at + side * (x * wide) + face * (0.03 * size * x * (v * 15.0).sin());
            let n = (face + along * (0.5 * x * (v * 13.0).cos())).normalize_or(face);
            let across = cell + if x < 0.0 { 0.001 } else { 0.999 };
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                n.to_array(),
                [tenths + across, v],
            ));
        }
        at += along * (size / f32::from(ALONG));
        along = (along + Vec3::Z * 0.55).normalize_or(along);
    }
    for j in 0..ALONG {
        let a = base + j * 2;
        mesh.indices.extend([a, a + 1, a + 2, a + 1, a + 3, a + 2]);
    }
}

/// A strand `long` metres from `root`, all of it trailing straight back; the shader sinks it.
fn strand(mesh: &mut MeshData, root: Vec3, long: f32, seed: u32) {
    const SIDES: u16 = 4;
    let rings = (long / 0.5) as u16;
    let base = mesh.vertices.len() as u16;
    for j in 0..=rings {
        let d = long * f32::from(j) / f32::from(rings);
        let thick = 0.020 * (1.0 - 0.5 * d / long);
        for k in 0..=SIDES {
            let a = f32::from(k) / f32::from(SIDES) * std::f32::consts::TAU;
            let n = Vec3::new(a.cos(), a.sin(), 0.0);
            let p = root + Vec3::Z * d + n * thick;
            let tenths = (d * 10.0).round() * 4.0;
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [tenths + 3.5, d]));
        }
    }
    let stride = SIDES + 1;
    for j in 0..rings {
        for k in 0..SIDES {
            let a = base + j * stride + k;
            mesh.indices
                .extend([a, a + 1, a + stride, a + 1, a + stride + 1, a + stride]);
        }
    }
    let mut d = 0.3;
    let mut k = 0;
    while d < long {
        let own = seed.wrapping_mul(977) + k;
        let a = k as f32 * 2.4 + roll(own) * 1.2;
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        blade(mesh, root + Vec3::Z * d, out, d, own);
        d += 0.30 + 0.22 * roll(own + 500);
        k += 1;
    }
}

/// The kelp that has caught on it, in metres in the whale's own space.
fn trail() -> MeshData {
    let shoulder = body::skin(body::SHOULDER.0, body::SHOULDER.1);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let chin = |s: f32, a: f32| body::skin(s, a) * GROWN;
    // From the corner of its mouth, its chin and its belly, and from both flippers.
    let mut roots = vec![
        (chin(0.10, 2.75), 9.0),
        (chin(0.13, 3.65), 10.5),
        (chin(0.215, 2.1), 8.0),
        (chin(0.34, 3.35), 8.0),
        (chin(0.87, 3.0), 7.0),
    ];
    for (side, t, long) in [
        (1.0_f32, 0.46, 9.5),
        (1.0, 0.72, 8.0),
        (1.0, 0.93, 6.5),
        (-1.0, 0.50, 9.0),
        (-1.0, 0.80, 6.5),
    ] {
        let held = if side > 0.0 { HELD[0] } else { HELD[1] };
        let (out, back, _) = shape::flipper_axes(held);
        let p = shoulder + out * (shape::REACH * t) + back * (0.10 + 0.62 * t * t);
        roots.push((p.with_x(p.x * side) * GROWN, long));
    }
    for (k, (root, long)) in roots.into_iter().enumerate() {
        strand(&mut mesh, root, long, k as u32 + 1);
    }
    mesh
}

/// `uv` is the place on a bubble; `pos` is where along the house it starts, on which side, and a
/// number of its own.
const BUBBLES_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let state = model.custom[0];
    let house = model.custom[8];
    let a = hash22(vec2<f32>(v.pos.z * 911.0, 3.7));
    let b = hash22(vec2<f32>(v.pos.z * 577.0, 8.1));
    // The wash reaches this place some time after the jaw, and lets go of it bit by bit.
    let age = (state.z - v.pos.x * state.y) / state.w - 0.6 - 5.5 * a.x * a.x;
    let full = mix(0.035, 0.23, b.x * b.x * b.x * b.x);
    let size = full * smoothstep(0.0, 0.35, age);
    let climb = 0.45 + 5.0 * full;
    let from_low = 0.15 + 1.1 * a.y;
    let turn = from_low + climb * max(age, 0.0) / house.y;
    let top = 1.5708;
    var at: vec3<f32>;
    let sway = 0.05 * sin(age * (5.0 + 3.0 * b.y) + a.x * 40.0) + 0.02 * sin(age * 13.0);
    if (turn < top) {
        // Under the glazing bars it runs up the slope of the vault in little jerks.
        let jerk = turn - 0.012 * sin(age * 4.0 + b.y * 30.0);
        at = vec3<f32>(v.pos.y * cos(jerk) * (house.y + size), house.x + sin(jerk) * (house.y + size), v.pos.x + sway);
    } else {
        // Over the ridge it lets go.
        let free = (turn - top) * house.y / climb;
        at = vec3<f32>(v.pos.y * 0.1 + 3.0 * sway, house.x + house.y + size + free * (climb + 0.5), v.pos.x + sway * 2.0);
    }
    let right = vec3<f32>(scene.view[0].x, scene.view[1].x, scene.view[2].x);
    let up = vec3<f32>(scene.view[0].y, scene.view[1].y, scene.view[2].y);
    let live = step(0.0, age) * step(age, 14.0);
    at += (right * v.uv.x * (1.0 + 0.12 * sin(age * 9.0 + a.y * 20.0)) + up * v.uv.y) * size * live;
    return shown(at, vec3<f32>(0.0, 1.0, 0.0), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let r = length(in.uv);
    if (r > 1.0) { discard; }
    // Mirror at its rim, clear in the middle, with the surface high above standing small in it.
    let rim = smoothstep(0.55, 0.92, r) * (1.0 - smoothstep(0.94, 1.0, r));
    let spark = smoothstep(0.30, 0.05, length(in.uv - vec2<f32>(0.32, 0.42)));
    let glow = smoothstep(0.75, 0.2, length(in.uv + vec2<f32>(0.25, 0.40)));
    let color = model.custom[2].rgb * 1.5 * rim + model.custom[3].rgb * (2.2 * spark + 0.35 * glow);
    let alpha = clamp(0.05 + 0.42 * rim + 0.9 * spark + 0.16 * glow, 0.0, 1.0);
    return vec4<f32>(color * model.custom[2].w / max(alpha, 0.05) * alpha, alpha);
}
"#;

/// A square for each of so many bubbles.
fn bubbles(count: u32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..count {
        // They gather in runs, between the same few bars.
        let run = roll(k / 9 + 7000) * 2.0 - 1.0;
        let z = (run * HALF_L + (roll(k * 3) - 0.5) * 0.7).clamp(-HALF_L + 0.1, HALF_L - 0.1);
        let side = if roll(k / 9 + 9000) < 0.5 { -1.0 } else { 1.0 };
        let seed = roll(k * 3 + 1);
        let base = mesh.vertices.len() as u16;
        for uv in [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]] {
            mesh.vertices
                .push(Vertex::new([z, side, seed], [0.0, 1.0, 0.0], uv));
        }
        (mesh.indices).extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    mesh
}

/// The outline of the house, for what comes against it from outside.
fn outside(shader: ShaderMaterial) -> ShaderMaterial {
    shader
        .with_uniform(
            8,
            [SPRING_Y, VAULT_R + 0.12, AISLE_TOP_Y + 0.14, HALF_L + 0.2],
        )
        .with_uniform(9, [HALF_W + 0.1, COL_X + 0.1, EAVE_Y + 0.14, 0.0])
}

fn lit(shader: ShaderMaterial, sea: &Sea) -> ShaderMaterial {
    let sun = sea.sun.normalize_or(Vec3::Y);
    outside(shader)
        .with_uniform(0, [sun.x, sun.y, sun.z, 0.0])
        .with_uniform_color_hex(1, sea.deep, sea.murk)
        .with_uniform_color_hex(2, sea.haze, sea.gain)
        .with_uniform_color_hex(3, sea.day, 0.0)
        .with_uniform_color_hex(4, 0xf6ecbe, 0.7)
        .with_double_sided(true)
}

/// The kelp and the bubbles in `sea`; `weed` is the picture of the kelp's blades.
pub fn meshes(sea: &Sea, weed: TextureId) -> [Mesh; 2] {
    let stroke = stroke();
    let kelp = ShaderMaterial::new(format!(
        "{MODULE_WGSL}{COMMON_WGSL}{stroke}{SPINE_WGSL}{TRAIL_WGSL}"
    ))
    .with_texture(0, weed);
    let air = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{BUBBLES_WGSL}"))
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    [
        Mesh::from_shader(Geometry::custom(trail()), lit(kelp, sea)).with_name(TRAIL),
        Mesh::from_shader(Geometry::custom(bubbles(900)), lit(air, sea)).with_name(BUBBLES),
    ]
}

/// Hangs `node` by its ends, at the height `top`: the engine's wind moves a mesh by how high it
/// is over its own origin, so it is turned over and what hangs lowest moves most.
pub fn hung(scene: &mut Scene, node: NodeId, top: f32, sway: f32) {
    let over = Quat::from_rotation_x(std::f32::consts::PI);
    let Some(entry) = scene.mesh_mut(node) else {
        return;
    };
    let mesh = entry.geometry.to_mesh_data();
    let mut turned = Parts::new();
    turned.add(
        &mesh,
        Mat4::from_quat(over) * Mat4::from_translation(Vec3::Y * -top),
    );
    entry.geometry = Geometry::custom(turned.mesh());
    entry.material = entry.material.with_wind_sway(sway);
    if let Some(transform) = scene.transform_mut(node) {
        transform.position = Vec3::Y * top;
        transform.rotation = over;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_trails_fits_one_mesh_and_hangs_on_behind() {
        let mesh = trail();
        assert!(mesh.vertices.len() < 16_000, "{}", mesh.vertices.len());
        // The place along its strand is coded into the texture coordinates.
        for v in &mesh.vertices {
            let d = (v.uv[0] / 4.0).floor() * 0.1;
            assert!((0.0..=10.6).contains(&d));
        }
        assert!(bubbles(900).vertices.len() == 3600);
    }
}
