//! The sea outside the windows: what it looks like with nothing in it, and how it lights and
//! swallows whatever is.

use relic::core::{Vertex, sphere_mesh};
use relic::prelude::*;

use super::Gallery;
use crate::links::rail::Rail;
use crate::sea::COMMON_WGSL;

/// How far beyond the ride the water goes on: far enough that nothing is seen to end.
const BEYOND: f32 = 46.0;

/// The bindings the engine gives a whole shader module, as its own prelude declares them, for
/// the things out there that move their own vertices.
pub(in crate::links::under) const BINDINGS_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>,
    view: mat4x4<f32>,
    proj: mat4x4<f32>,
    camera_pos: vec4<f32>,
    fog_color: vec4<f32>,
    fog_params: vec4<f32>,
    time: vec4<f32>,
};
struct RelicModel {
    world: mat4x4<f32>,
    normal_mat: mat4x4<f32>,
    custom: array<vec4<f32>, 16>,
};
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
@group(1) @binding(1) var tex_sampler: sampler;
@group(1) @binding(2) var tex0: texture_2d<f32>;
@group(1) @binding(3) var tex1: texture_2d<f32>;
@group(1) @binding(4) var tex2: texture_2d<f32>;
@group(1) @binding(5) var tex3: texture_2d<f32>;
struct VertIn {
    @location(0) pos: vec3<f32>,
    @location(1) normal_oct: vec2<f32>,
    @location(2) uv: vec2<f32>,
};
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
fn unpacked(e: vec2<f32>) -> vec3<f32> {
    var n = vec3<f32>(e.x, e.y, 1.0 - abs(e.x) - abs(e.y));
    let t = max(-n.z, 0.0);
    n.x += select(t, -t, n.x >= 0.0);
    n.y += select(t, -t, n.y >= 0.0);
    return normalize(n);
}
fn shown(at: vec3<f32>, n: vec3<f32>, uv: vec2<f32>) -> VertOut {
    var out: VertOut;
    out.clip_pos = scene.view_proj * vec4<f32>(at, 1.0);
    out.world_pos = at;
    out.world_normal = normalize(n);
    out.uv = uv;
    return out;
}
"#;

/// The light down there. Uniform 0 = the middle of the tube at the first window, `w` = metres to
/// the last; 1 = the unit way on from there.
pub(super) const SEA_WGSL: &str = r#"
const SUN = vec3<f32>(0.33, 0.90, -0.28);
// Endless water, looking along `d`.
fn water_colour(d: vec3<f32>) -> vec3<f32> {
    var c = mix(vec3<f32>(0.0020, 0.0150, 0.0240), vec3<f32>(0.0120, 0.0930, 0.1180), smoothstep(-0.95, 0.10, d.y));
    c = mix(c, vec3<f32>(0.130, 0.460, 0.440), pow(smoothstep(0.0, 1.0, d.y), 1.25));
    return c + vec3<f32>(0.26, 0.42, 0.31) * pow(max(dot(d, SUN), 0.0), 9.0) * 0.75;
}
// What is left of `color`, at `at`, by the time it has come through the water to the eye.
fn drowned(color: vec3<f32>, at: vec3<f32>) -> vec3<f32> {
    let way = at - scene.camera_pos.xyz;
    let far = length(way);
    let keep = exp(-vec3<f32>(0.150, 0.056, 0.048) * max(far - 0.8, 0.0));
    return color * keep + water_colour(way / max(far, 0.01)) * (1.0 - keep);
}
// The light that falls on a surface at `at` facing `n`: the water all round it, and the sun,
// gathered into threads by the swell above.
fn daylight(at: vec3<f32>, n: vec3<f32>) -> vec3<f32> {
    let t = scene.time.x;
    let q = (at.xz - SUN.xz / SUN.y * at.y) / 1.7;
    let threads = net(q, t * 0.7);
    let down = clamp(dot(n, SUN) * 0.85 + 0.15, 0.0, 1.0);
    let dim = clamp(exp((at.y - scene.camera_pos.y) * 0.045), 0.35, 1.5);
    return (water_colour(n) * 1.15 + vec3<f32>(0.36, 0.86, 0.74) * down * (0.45 + 1.9 * threads)) * dim;
}
// Metres the rider is past the first window.
fn ridden() -> f32 {
    return dot(scene.camera_pos.xyz - model.custom[0].xyz, model.custom[1].xyz);
}
"#;

/// The water itself, at whose edge everything in it has become it.
const BACKDROP_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let t = scene.time.x;
    let d = normalize(in.world_pos - scene.camera_pos.xyz);
    var color = water_colour(d);
    // Broad light far off, leaning the way the sun does.
    let turn = atan2(d.z, d.x) * 7.0 + d.y * 2.6;
    let broad = smoothstep(0.45, 0.95, noise2(vec2<f32>(turn, t * 0.07)));
    let fine = noise2(vec2<f32>(turn * 3.7, t * 0.15 + 4.0));
    color += vec3<f32>(0.05, 0.15, 0.13) * broad * (0.3 + 0.9 * fine) * smoothstep(-0.35, 0.5, d.y);
    // Clouds in it.
    let cloud = noise2(vec2<f32>(turn * 0.6, d.y * 4.0)) * 0.6 + noise2(vec2<f32>(turn * 1.7, d.y * 11.0 + 5.0)) * 0.4;
    return vec4<f32>(color * (0.86 + 0.28 * cloud), 1.0);
}
"#;

/// The tube seen from out there: grown over on top, the lamps inside showing through it.
///
/// Uniform 2 = its gelcoat, `w` = how much of the light inside comes through.
const OUTSIDE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let n = normalize(in.world_normal);
    let off = (fract(in.uv.x / 6.0) - 0.5) * 6.0;
    let weed = noise2(in.uv * vec2<f32>(2.1, 17.0)) * 0.6 + noise2(in.uv * vec2<f32>(9.0, 61.0)) * 0.4;
    let grown = smoothstep(0.35, 0.65, weed + 0.25 * n.y);
    let coat = mix(model.custom[2].rgb * 0.5, vec3<f32>(0.035, 0.060, 0.025), grown);
    let lamp = model.custom[2].rgb * (0.12 + 0.9 * exp(-off * off * 0.7)) * model.custom[2].w * (1.0 - 0.8 * grown);
    return vec4<f32>(drowned(coat * daylight(in.world_pos, n) + lamp, in.world_pos), 1.0);
}
"#;

/// A shader of `parts` that knows the sea, with the line of the windows in its first uniforms.
pub(super) fn sunken(line: &Gallery, whole: bool, parts: &[&str]) -> ShaderMaterial {
    let text: String = [COMMON_WGSL, SEA_WGSL]
        .into_iter()
        .chain(parts.iter().copied())
        .collect();
    let material = if whole {
        ShaderMaterial::new(format!("{BINDINGS_WGSL}{text}"))
    } else {
        ShaderMaterial::from_fragment(text)
    };
    let (o, a) = (line.origin, line.along);
    material
        .with_uniform(0, [o.x, o.y, o.z, line.length])
        .with_uniform(1, [a.x, a.y, a.z, 0.0])
}

/// Adds a mesh of the sea that is drawn wherever the rider is, as its vertices move.
pub(super) fn put(scene: &mut Scene, mesh: MeshData, material: ShaderMaterial, name: &str) {
    scene.add(
        Mesh::from_shader(Geometry::custom(mesh), material)
            .with_name(name)
            .with_pickable(false)
            .with_frustum_culled(false)
            .with_cast_shadow(false),
    );
}

/// Puts the water round the whole ride, and gives the tube that is seen through the windows
/// further on an outside for it to stand in.
pub(super) fn add(scene: &mut Scene, rail: &Rail, line: &Gallery) {
    let points = rail.points();
    let (low, high) = points
        .iter()
        .fold((Vec3::MAX, Vec3::MIN), |(a, b), p| (a.min(*p), b.max(*p)));
    let middle = (low + high) * 0.5;
    let mut ball = sphere_mesh((high - low).length() * 0.5 + BEYOND, 24, 48);
    for v in &mut ball.vertices {
        v.pos = (Vec3::from(v.pos) + middle).to_array();
    }
    let backdrop = sunken(line, false, &[BACKDROP_WGSL]).with_double_sided(true);
    put(scene, ball, backdrop, "outside-sea");

    let outside = sunken(line, false, &[OUTSIDE_WGSL]).with_double_sided(true);
    let coat = outside
        .clone()
        .with_uniform_color_hex(2, super::super::SICKLY, 0.5);
    let steel = outside.with_uniform_color_hex(2, 0x4a4a3c, 0.0);
    put(scene, casing(rail), steel.clone(), "sea-casing");
    let named: Vec<(NodeId, bool)> = (scene.meshes().iter())
        .filter_map(
            |mesh| match scene.graph().node(mesh.node).map(|n| n.name.as_str()) {
                Some("tube-section") => Some((mesh.node, true)),
                Some("tube-flanges") => Some((mesh.node, false)),
                _ => None,
            },
        )
        .collect();
    for (node, wall) in named {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.shader = Some(if wall { coat.clone() } else { steel.clone() });
        }
    }

    // The stream along the windows mirrors the sea, not lamps that are out.
    let streams: Vec<NodeId> = (scene.meshes().iter())
        .filter(|mesh| {
            let name = scene.graph().node(mesh.node).map(|n| n.name.as_str());
            let Some(first) = (name == Some("tube-water"))
                .then(|| mesh.geometry.to_mesh_data())
                .and_then(|data| data.vertices.first().map(|v| Vec3::from(v.pos)))
            else {
                return false;
            };
            let off = first - line.origin;
            let on = off.dot(line.along);
            (-1.0..line.length - 1.0).contains(&on) && (off - line.along * on).length() < 2.0
        })
        .map(|mesh| mesh.node)
        .collect();
    for node in streams {
        if let Some(shader) = scene.mesh_mut(node).and_then(|mesh| mesh.shader.as_mut()) {
            shader.uniforms[1] = [0.30, 0.80, 0.72, 0.0];
            shader.uniforms[2] = [0.10, 0.26, 0.24, shader.uniforms[2][3]];
            shader.uniforms[4] = [0.24, 0.62, 0.58, shader.uniforms[4][3]];
        }
    }
}

/// The steel round the far end of the tube, carried on until the water has swallowed it.
fn casing(rail: &Rail) -> MeshData {
    const SIDES: u16 = 24;
    const ON: f32 = 60.0;
    let length = rail.length();
    let end = rail.position(length);
    let way = rail.tangent(length);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let rings: u16 = 24;
    for i in 0..=rings {
        // The first ring closes the front of it round the tube that goes in.
        let radius = if i == 0 { 0.80 } else { 0.96 };
        let part = f32::from(i.max(1) - 1) / f32::from(rings - 1);
        let s = length - 5.0 + (ON + 5.0) * part;
        let (_, right, up) = rail.frame(s.min(length));
        let center = if s < length {
            rail.position(s)
        } else {
            end + way * (s - length)
        };
        for k in 0..=SIDES {
            let turn = f32::from(k) / f32::from(SIDES);
            let (sin, cos) = (turn * std::f32::consts::TAU).sin_cos();
            let out = right * sin - up * cos;
            mesh.vertices.push(Vertex::new(
                (center + out * radius).to_array(),
                out.to_array(),
                [s, turn],
            ));
        }
    }
    for i in 0..rings {
        for k in 0..SIDES {
            let a = i * (SIDES + 1) + k;
            let b = a + SIDES + 1;
            mesh.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
        }
    }
    mesh
}
