//! Water in the air, all of it going up: drips off the floor, and the boil where streams meet the
//! ceiling's. Each is one fixed mesh whose vertex shader works out where every drop is from its
//! age, so nothing is built while playing.

use relic::core::Vertex;
use relic::prelude::*;

use super::foam::{CELL_WGSL, FOAM_WGSL, WHITE_WGSL};
use super::geo::{self, hash};
use super::{Set, wet};

/// How hard loose water falls, upwards.
const G: f32 = 9.81;

/// What every shader here starts with: the engine's bindings, and a drop's look.
pub(super) const HEAD_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertIn { @location(0) pos: vec3<f32>, @location(1) normal_oct: vec2<f32>, @location(2) uv: vec2<f32> };
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) at: vec2<f32>,
    @location(2) look: vec4<f32>,
};
fn hash11(n: f32) -> f32 { return fract(sin(n * 91.3458) * 47453.5453); }
fn noise1(x: f32) -> f32 {
    let i = floor(x);
    let f = fract(x);
    return mix(hash11(i), hash11(i + 1.0), f * f * (3.0 - 2.0 * f));
}
// A corner of a drop at `c` drawn out along its way `v` (metres it blurs over), `r` thick.
fn drop(c: vec3<f32>, v: vec3<f32>, r: f32, corner: vec2<f32>) -> vec3<f32> {
    let see = normalize(c - scene.camera_pos.xyz);
    let way = normalize(v + vec3<f32>(0.0, 1e-4, 0.0));
    var side = cross(way, see);
    side = side / max(length(side), 1e-3);
    let up = normalize(cross(see, side));
    let long = r + 0.5 * length(v);
    return c + side * (corner.x * r) + mix(up, way, clamp(length(v) / r, 0.0, 1.0)) * (corner.y * long);
}
"#;

/// Uniforms: 0 = (level of the water, 0, 0, 0); 1 = light.
const DRIP_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let phase = v.uv.y;
    let corner = vec2<f32>(select(-1.0, 1.0, fract(v.uv.x) > 0.25), select(-1.0, 1.0, v.uv.x > 1.0));
    let period = 1.5 + 3.0 * fract(phase * 7.13);
    let t = fract(scene.time.x / period + phase) * period;
    let level = model.custom[0].x;
    var c = vec3<f32>(v.pos.x, 0.5 * 9.81 * t * t, v.pos.z);
    var r = 0.0095;
    var way = vec3<f32>(0.0, 9.81 * t / 75.0, 0.0);
    // It gathers on the stone before it lets go.
    let gather = smoothstep(period - 0.45, period, t);
    if (t > period - 0.45) {
        c.y = 0.004 * gather;
        r = 0.0115 * gather;
        way = vec3<f32>(0.0);
    } else if (c.y > level) {
        r = 0.0;
    }
    // Far off a drop is as big as it must be to be seen; close by it is its own size, a thin
    // streak. Right before the eye it is gone too soon to be seen at all.
    let near = distance(c, scene.camera_pos.xyz);
    let far = smoothstep(0.6, 5.0, near);
    let size = mix(0.26, 1.0, far);
    var out: VertOut;
    out.world_pos = drop(c, way * mix(1.2, 1.0, far), r * size, corner);
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.at = corner;
    let drawn = clamp(0.5 * length(way) / max(r * size, 1e-4) - 0.5, 0.0, 1.0);
    out.look = vec4<f32>(model.custom[1].rgb * mix(0.8, 1.0, far) * smoothstep(0.7, 1.8, near), drawn);
    return out;
}
"#;

/// What stands in the baked hall for water that is drawn another way once there is light in it:
/// nothing at all.
const STAND_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> @builtin(position) vec4<f32> { return vec4<f32>(v.pos.xy, 2.0, 1.0); }
@fragment
fn fs_main() -> @location(0) vec4<f32> { return vec4<f32>(0.0); }
"#;

pub(super) fn stand_in() -> ShaderMaterial {
    ShaderMaterial::new(format!("{HEAD_WGSL}{STAND_WGSL}")).transparent()
}

/// Where a stream meets the water: rings that run out from a raft of foam, which it keeps feeding
/// and which drifts off and goes out bubble by bubble. Uniforms: 0 = (how wide, how full it runs,
/// 0, 0). The node lies in the water. Its drops are [`super::liquid`]'s.
const BOIL_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let corner = vec2<f32>(select(-1.0, 1.0, fract(v.uv.x) > 0.25), select(-1.0, 1.0, v.uv.x > 1.0));
    let flat = step(v.uv.y, -0.5);
    var out: VertOut;
    out.at = corner * model.custom[0].x * 8.0 * flat;
    out.world_pos = model.world[3].xyz + vec3<f32>(out.at.x, -0.012, out.at.y);
    out.look = vec4<f32>(0.0);
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
// Foam is told by where it came up: it has drifted out since.
fn much(d: vec2<f32>) -> f32 {
    let r = length(d) / model.custom[0].x;
    let full = model.custom[0].y;
    let torn = cell(d * 9.0 + 20.0) * 0.6 + cell(d * 21.0 + 50.0) * 0.4;
    return (1.25 * exp(-r * r / 1.7) + 0.85 * exp(-r * 0.62) * smoothstep(0.42, 0.66, torn)) * (0.45 + 0.55 * full);
}
fn swell(q: vec2<f32>) -> f32 {
    let t = scene.time.x;
    let r = length(q) * (1.0 + 0.05 * sin(atan2(q.y, q.x) * 3.0 + t * 0.9));
    let wide = model.custom[0].x;
    return (0.0040 * sin(r * 70.0 - t * 15.0) + 0.0026 * sin(r * 41.0 - t * 10.5 + 1.0)) * exp(-r / (wide * 2.6)) * smoothstep(0.0, wide, r);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let q = in.at;
    let r = length(q);
    let edge = model.custom[0].x * 8.0;
    if (r > edge || r == 0.0) { discard; }
    let see = normalize(scene.camera_pos.xyz - in.world_pos);
    let p = in.world_pos;
    let t = scene.time.x;
    let e = 0.006;
    let slope = vec2<f32>(
        swell(q + vec2<f32>(e, 0.0)) - swell(q - vec2<f32>(e, 0.0)),
        swell(q + vec2<f32>(0.0, e)) - swell(q - vec2<f32>(0.0, e))) / (2.0 * e);
    let n = normalize(vec3<f32>(-slope.x, -1.0, -slope.y));
    let fade = smoothstep(edge, edge * 0.6, r);
    let tilt = smoothstep(0.0, 0.35, length(slope)) * fade;
    let bent = around(p, reflect(-see, n));
    let level = around(p, reflect(-see, vec3<f32>(0.0, -1.0, 0.0)));
    let wet = clear(max(bent - level * 0.9, vec3<f32>(0.0)) * (0.5 + mirrored(n, see)) * tilt, 0.22 * tilt);
    // Two rafts take turns: each drifts out from the middle while the other starts afresh.
    var white = vec4<f32>(0.0);
    for (var k = 0; k < 2; k++) {
        let turn = t * 0.45 + 0.5 * f32(k);
        let on = fract(turn);
        let raft = foam(q / (0.75 + 0.5 * on) + 0.006 * sin(q.yx * 17.0 + t), floor(turn) * 0.17 + f32(k) * 0.5, p, see);
        white += vec4<f32>(raft.rgb * raft.a, raft.a) * (0.5 - 0.5 * cos(on * 6.2831853));
    }
    let a = clamp(white.a * 1.15, 0.0, 1.0) * fade;
    let body = mix(wet.a, 1.0, a);
    return vec4<f32>(mix(wet.rgb * wet.a, white.rgb / max(white.a, 1e-3), a) / max(body, 1e-3), body);
}
"#;

/// A drop: dark in the middle, bright at the rim, a window of light on one side.
const FRAG_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let d = length(in.at);
    if (d > 1.0) { discard; }
    let rim = smoothstep(0.35, 0.95, d) * (1.0 - smoothstep(0.93, 1.0, d));
    let glint = exp(-12.0 * dot(in.at - vec2<f32>(-0.3, 0.35), in.at - vec2<f32>(-0.3, 0.35)));
    // On its way it is seen drawn out: a soft thread, with nothing to tell in it.
    let thread = 0.34 * (1.0 - smoothstep(0.0, 1.0, abs(in.at.x))) * (1.0 - smoothstep(0.25, 1.0, abs(in.at.y)));
    return vec4<f32>(in.look.rgb * mix(0.06 + 0.2 * rim + 0.9 * glint, thread, in.look.w), 1.0);
}
"#;

fn shader(body: &str) -> ShaderMaterial {
    ShaderMaterial::new(format!("{HEAD_WGSL}{body}{FRAG_WGSL}"))
        .additive()
        .with_double_sided(true)
}

/// Adds one drop's quad: its corners share `pos` and `seed` and are told apart by `u`.
pub(super) fn quad(mesh: &mut MeshData, pos: [Vec3; 2], seed: f32) {
    let base = mesh.vertices.len() as u16;
    for (u, p) in [(0.0, pos[0]), (0.5, pos[0]), (1.1, pos[1]), (1.6, pos[1])] {
        mesh.vertices
            .push(Vertex::new(p.to_array(), [0.0, 1.0, 0.0], [u, seed]));
    }
    mesh.indices
        .extend([0, 1, 2, 1, 3, 2].map(|i: u16| base + i));
}

/// One place that drips.
#[derive(Clone, Copy)]
pub(super) struct Drip {
    at: Vec2,
    phase: f32,
}

impl Drip {
    /// Whether its drop reaches water lying at `level` between the times `before` and `now`.
    pub(super) fn lands(&self, level: f32, before: f32, now: f32) -> Option<Vec2> {
        let period = 1.5 + 3.0 * (self.phase * 7.13).fract();
        let flight = (2.0 * level.max(0.0) / G).sqrt();
        let turn = |t: f32| ((t - flight) / period + self.phase).floor();
        (turn(now) > turn(before)).then_some(self.at)
    }
}

/// The drips: their mesh and where they are.
pub(super) fn drips(set: &mut Set<'_, '_>, light: [f32; 3]) -> (NodeId, Vec<Drip>) {
    let mut mesh = geo::empty();
    let mut places = Vec::new();
    for k in 0..64 {
        let at = Vec2::new(
            geo::between(k * 2 + 900, -6.2, 6.2),
            geo::between(k * 2 + 901, -10.8, 9.6),
        );
        // Not out of a pier.
        let near = |v: f32| ((v / super::PITCH + 0.5).fract().abs() * super::PITCH - 0.0).abs();
        if near(at.x) < 0.6 && near(at.y) < 0.6 {
            continue;
        }
        let phase = hash(k + 4000);
        quad(
            &mut mesh,
            [Vec3::new(at.x, 0.0, at.y), Vec3::new(at.x, 5.0, at.y)],
            phase,
        );
        places.push(Drip { at, phase });
    }
    (
        add(
            set,
            mesh,
            shader(DRIP_WGSL),
            light.map(|c| c * 1.8),
            "drips",
        ),
        places,
    )
}

/// What stands in the baked hall for a stream that rises from `at`; [`super::streams`] shows it.
pub(super) fn stream(set: &mut Set<'_, '_>, at: Vec3, light: [f32; 3]) -> NodeId {
    let mut mesh = geo::empty();
    geo::patch(&mut mesh, (16, 72), |a, b| {
        let angle = a * std::f32::consts::TAU;
        let p = Vec3::new(angle.cos() * 0.2, b * 4.2, angle.sin() * 0.2);
        (p, Vec3::new(angle.cos(), 0.0, angle.sin()), [a, b])
    });
    let node = add(set, mesh, stand_in(), light, "stream");
    if let Some(transform) = set.scene.transform_mut(node) {
        transform.position = at;
    }
    node
}

pub(super) fn add(
    set: &mut Set<'_, '_>,
    mesh: MeshData,
    shader: ShaderMaterial,
    light: [f32; 3],
    name: &str,
) -> NodeId {
    let shader = shader.with_uniform(1, [light[0], light[1], light[2], 1.0]);
    let node = set.scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader)
            .with_name(name)
            .with_cast_shadow(false)
            .with_pickable(false),
    );
    set.probe_lit.push(node);
    node
}

/// What [`boil`] is drawn with.
fn boiling() -> ShaderMaterial {
    ShaderMaterial::new(wet::head() + CELL_WGSL + WHITE_WGSL + FOAM_WGSL + BOIL_WGSL)
        .transparent()
        .with_depth_write(false)
        .with_double_sided(true)
}

/// The boil where a stream `wide` across meets the water at `at`.
pub(super) fn boil(set: &mut Set<'_, '_>, at: Vec2, wide: f32, light: [f32; 3]) -> NodeId {
    let mut mesh = geo::empty();
    quad(&mut mesh, [Vec3::ZERO; 2], -1.0);
    for k in 0..40 {
        quad(&mut mesh, [Vec3::ZERO; 2], hash(k + 5200));
    }
    in_the_water(set, mesh, boiling(), at, wide, light, "boil")
}

/// Adds what lies in the water over `at` and is drawn by `shader`.
pub(super) fn in_the_water(
    set: &mut Set<'_, '_>,
    mut mesh: MeshData,
    shader: ShaderMaterial,
    at: Vec2,
    wide: f32,
    light: [f32; 3],
    name: &str,
) -> NodeId {
    reach(&mut mesh, Vec3::splat(wide * 5.0));
    let node = add(
        set,
        mesh,
        shader.with_uniform(0, [wide, 0.0, 0.0, 0.0]),
        light,
        name,
    );
    if let Some(t) = set.scene.transform_mut(node) {
        t.position = Vec3::new(at.x, super::HIGH, at.y);
    }
    node
}

/// Adds two corners no triangle uses, so that the mesh is not culled for being a point.
pub(super) fn reach(mesh: &mut MeshData, half: Vec3) {
    for p in [-half, half] {
        mesh.vertices
            .push(Vertex::new(p.to_array(), [0.0, 1.0, 0.0], [0.0, 0.0]));
    }
}

/// The face of the water in the bucket, which stands at the node's own origin. It is dark and
/// clear, and has the lamps in it.
const FACE_WGSL: &str = r#"
@vertex
fn vs_main(v: VertIn) -> VertOut {
    var out: VertOut;
    out.world_pos = (model.world * vec4<f32>(v.pos, 1.0)).xyz;
    out.at = v.pos.xz;
    out.look = vec4<f32>(normalize((model.world * vec4<f32>(0.0, -1.0, 0.0, 0.0)).xyz), 0.0);
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    return out;
}
fn heave(q: vec2<f32>) -> f32 {
    let t = scene.time.x;
    let d = length(q);
    return 0.010 * sin(d * 17.0 - t * 11.0) * exp(-d * 1.6) + 0.006 * sin(dot(q, vec2<f32>(7.0, 4.0)) + t * 5.0)
        + 0.004 * sin(dot(q, vec2<f32>(-5.0, 11.0)) + t * 7.3);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let see = normalize(scene.camera_pos.xyz - in.world_pos);
    let e = 0.02;
    let slope = vec2<f32>(
        heave(in.at + vec2<f32>(e, 0.0)) - heave(in.at - vec2<f32>(e, 0.0)),
        heave(in.at + vec2<f32>(0.0, e)) - heave(in.at - vec2<f32>(0.0, e))) / (2.0 * e);
    let side = normalize(cross(in.look.xyz, vec3<f32>(0.0, 0.0, 1.0)));
    var n = normalize(in.look.xyz + side * slope.x * 2.2 + cross(side, in.look.xyz) * slope.y * 2.2);
    n = n * sign(dot(n, see) + 1e-4);
    let m = mirrored(n, see);
    // The red of the bucket comes through it at the edge, where it is not so deep.
    let deep = mix(vec3<f32>(0.012, 0.03, 0.03), vec3<f32>(0.07, 0.012, 0.008), smoothstep(0.55, 1.0, length(in.at)));
    let p = in.world_pos;
    return vec4<f32>(around(p, reflect(-see, n)) * (m * 1.2 + 0.1) + deep * (0.5 + 1.6 * lit(p, n)), 1.0);
}
"#;

/// The water in the bucket as it is seen: `disc` is the node that stands for it in the baked hall.
pub(super) fn face(scene: &mut Scene, disc: NodeId) -> Option<NodeId> {
    let geometry = (scene.meshes().iter())
        .find(|mesh| mesh.node == disc)
        .map(|mesh| mesh.geometry.clone())?;
    let [r, g, b] = super::SPRAY;
    let shader = ShaderMaterial::new(wet::head() + FACE_WGSL)
        .with_double_sided(true)
        .with_uniform(1, [r, g, b, 1.0]);
    scene.set_visible(disc, false);
    Some(
        scene.add(
            Mesh::from_shader(geometry, shader)
                .with_name("pail-face")
                .with_cast_shadow(false)
                .with_pickable(false),
        ),
    )
}
