//! The parasol: striped canvas on eight brass ribs. In the sea its canvas opens and shuts like the bell
//! of a jellyfish, and trails what jellyfish do.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::state::Sky;
use super::unseen;
use crate::interact::kit::Parts;
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{BuildCtx, BuildResult};

/// From the hand to the top, and from the pole to the eaves.
pub const TALL: f32 = 0.95;
pub const WIDE: f32 = 0.82;

/// Canvas with the light coming through it. `uv.x` = turns round it, `uv.y` = 0 at the top, 1 at the
/// eaves, up to 2 along its frills. Uniform 0 = (how far it is open, whether it is in the sea).
const CANVAS_WGSL: &str = r#"
fn shaped(p: vec3<f32>, uv: vec2<f32>) -> vec3<f32> {
    let how = model.custom[0];
    let open = how.x;
    var q = p;
    let k = min(uv.y, 1.0);
    let folds = 1.0 - (1.0 - open) * k * mix(0.86, 0.62, how.y);
    q.x *= folds;
    q.z *= folds;
    q.y -= (1.0 - open) * k * k * 0.42;
    // What trails is only there in the sea, and lags behind the beat.
    let hangs = max(uv.y - 1.0, 0.0);
    q.y -= hangs * mix(0.02, 1.15, how.y) - hangs * 0.02;
    q.x += hangs * how.y * 0.10 * sin(scene.time.x * 1.9 - hangs * 3.4 + uv.x * 25.0);
    q.z += hangs * how.y * 0.10 * cos(scene.time.x * 1.6 - hangs * 3.0 + uv.x * 31.0);
    return q;
}
@vertex
fn vs_main(v: VertIn) -> VertOut {
    let p = shaped(v.pos, v.uv);
    let n = unpacked(v.normal_oct);
    return shown((model.world * vec4<f32>(p, 1.0)).xyz, normalize((model.world * vec4<f32>(n, 0.0)).xyz), v.uv);
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let how = model.custom[0];
    let view = normalize(scene.camera_pos.xyz - in.world_pos);
    var n = normalize(in.world_normal);
    if (dot(n, view) < 0.0) { n = -n; }
    let panel = floor(in.uv.x * 16.0);
    let red = fract(panel * 0.5) * 2.0;
    // Threads of canvas, as far as one can make them out, and slubs in them.
    let q = in.uv * vec2<f32>(1290.0, 230.0);
    let seen = 1.0 - smoothstep(vec2<f32>(0.25), vec2<f32>(0.6), fwidth(q));
    let threads = 0.5 + 0.25 * (cos(q.x * 6.2831853) * seen.x + cos(q.y * 6.2831853) * seen.y);
    let slubs = noise2(in.uv * vec2<f32>(310.0, 9.0)) * 0.5 + noise2(in.uv * vec2<f32>(48.0, 120.0)) * 0.5;
    let weave = 0.84 + 0.16 * threads + 0.10 * slubs;
    var c = mix(vec3<f32>(0.80, 0.74, 0.62), vec3<f32>(0.62, 0.075, 0.055), red) * weave;
    let seam = smoothstep(0.03, 0.0, abs(fract(in.uv.x * 8.0 + 0.5) - 0.5) * min(in.uv.y, 1.0));
    c *= 1.0 - 0.5 * seam;
    let up = 0.5 + 0.5 * n.y;
    let night = mix(vec3<f32>(0.16, 0.18, 0.30), vec3<f32>(0.62, 0.68, 0.92), up);
    let sea = mix(vec3<f32>(0.06, 0.26, 0.30), vec3<f32>(0.62, 1.05, 0.98), up);
    var light = mix(night, sea, how.y);
    c *= light;
    // In the sea there is a light of its own in it.
    let rim = pow(1.0 - abs(dot(n, view)), 2.0);
    c += how.y * mix(vec3<f32>(0.95, 0.62, 0.75), vec3<f32>(1.0, 0.22, 0.30), red) * (0.16 + 0.55 * rim);
    let hangs = max(in.uv.y - 1.0, 0.0);
    var a = 1.0;
    if (hangs > 0.02) {
        let strand = abs(fract(in.uv.x * 40.0) - 0.5) * 2.0;
        a = smoothstep(0.75, 0.30, strand + hangs * 0.55) * (1.0 - hangs) * how.y;
        if (a < 0.08) { discard; }
        c = vec3<f32>(1.0, 0.55, 0.62) * 0.75;
    }
    return vec4<f32>(c, 1.0);
}
"#;

fn canopy() -> MeshData {
    const ROUND: u16 = 96;
    const ROWS: u16 = 12;
    const HANG: u16 = 9;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for row in 0..=ROWS + HANG {
        let v = f32::from(row.min(ROWS)) / f32::from(ROWS);
        let hang = f32::from(row.saturating_sub(ROWS)) / f32::from(HANG);
        for k in 0..=ROUND {
            let turn = f32::from(k) / f32::from(ROUND);
            let a = turn * TAU;
            // Between two ribs the canvas is pulled in, and hangs in a scallop at its edge.
            let bay = ((turn * 8.0).fract() * PI).sin();
            let r = WIDE * (v * PI * 0.5).sin() * (1.0 - 0.045 * bay * v) * (1.0 - 0.10 * hang);
            let y = TALL - 0.40 * (1.0 - (v * PI * 0.5).cos()) + 0.035 * bay * v * v;
            let n = Vec3::new(a.cos() * v, 1.15 - 0.55 * v, a.sin() * v).normalize_or(Vec3::Y);
            let at = [a.cos() * r, y, a.sin() * r];
            (mesh.vertices).push(Vertex::new(at, n.to_array(), [turn, v + hang]));
        }
    }
    let across = ROUND + 1;
    for row in 0..ROWS + HANG {
        for k in 0..ROUND {
            let a = row * across + k;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    mesh
}

/// The nodes of one: its pole, its ribs and its canvas.
pub type Parasol = [NodeId; 3];

/// Its pole and its ribs, the hand at the origin.
fn frame() -> [MeshData; 2] {
    let mut parts = Parts::new();
    parts.rod(Vec3::Y * -0.16, Vec3::Y * (TALL + 0.02), 0.011, 10);
    parts.cone(
        Vec3::Y * (TALL + 0.01),
        Vec3::Y * (TALL + 0.11),
        0.017,
        0.003,
        10,
    );
    // The crook one holds it by.
    let crook = [
        (0.0, -0.14),
        (0.0, -0.22),
        (0.03, -0.275),
        (0.075, -0.265),
        (0.09, -0.215),
    ];
    let crook: Vec<Vec3> = crook.iter().map(|(x, y)| Vec3::new(*x, *y, 0.0)).collect();
    parts.bent(&crook, 0.014, 10);
    parts.ring(Vec3::Y * (TALL - 0.42), Vec3::Y, 0.018, 0.008);
    let mut ribs = Parts::new();
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let rib: Vec<Vec3> = (0..=6)
            .map(|j| {
                let v = j as f32 / 6.0 * PI * 0.5;
                out * (WIDE * v.sin()) + Vec3::Y * (TALL - 0.012 - 0.40 * (1.0 - v.cos()))
            })
            .collect();
        ribs.bent(&rib, 0.0035, 5);
        ribs.rod(Vec3::Y * (TALL - 0.42), rib[3], 0.003, 5);
    }
    [parts.mesh(), ribs.mesh()]
}

/// Adds one.
pub fn add(scene: &mut Scene, ctx: &mut BuildCtx<'_>, at: Transform) -> BuildResult<Parasol> {
    let brass = (ctx.assets.material(scene, "links", "tram_brass", 1.0)?)
        .with_metallic(1.0)
        .with_rim(0.0);
    let [pole, ribs] = frame().map(|mesh| {
        let mut mesh = Mesh::new(Geometry::custom(mesh), brass).with_name("parasol-frame");
        mesh.transform = at;
        scene.add(mesh)
    });
    let look = ShaderMaterial::new(format!("{MODULE_WGSL}{COMMON_WGSL}{CANVAS_WGSL}"))
        .with_double_sided(true)
        .with_uniform(0, [1.0, 0.0, 0.0, 0.0]);
    let mut canvas = unseen(Geometry::custom(canopy()), look, "parasol");
    canvas.transform = at;
    Ok([pole, ribs, scene.add(canvas)])
}

/// Holds it at `hand`, open by `open`.
pub fn show(scene: &mut Scene, parasol: Parasol, hand: Vec3, turn: Quat, open: f32, wet: bool) {
    let [_, ribs, canvas] = parasol;
    for node in parasol {
        if let Some(place) = scene.transform_mut(node) {
            (place.position, place.rotation) = (hand, turn);
        }
    }
    // Its ribs fold up with the canvas.
    if let Some(place) = scene.transform_mut(ribs) {
        let shut = 1.0 - open;
        let thin = 1.0 - shut * if wet { 0.62 } else { 0.86 };
        let long = 1.0 + 1.05 * shut;
        place.scale = Vec3::new(thin, long, thin);
        place.position += turn * Vec3::Y * (TALL * (1.0 - long));
    }
    if let Some(shader) = scene.shader_mut(canvas) {
        shader.uniforms[0] = [open, f32::from(u8::from(wet)), 0.0, 0.0];
    }
}

/// The player's own, on the node of the thing it is: what they hold is brought before them, at arm's
/// length and upright, once the picture is made.
pub struct Own {
    pub thing: NodeId,
    nodes: Parasol,
}

impl Own {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>, at: Vec3) -> BuildResult<Self> {
        let thing = scene.add_group("parasol", Transform::from_translation(at));
        let nodes = add(scene, ctx, Transform::default())?;
        for node in nodes {
            scene.graph_mut().set_parent(node, Some(thing));
        }
        Ok(Self { thing, nodes })
    }

    /// Open, one looks out from under it, also straight down; shut, it is carried like a cane.
    pub fn look(&self, scene: &mut Scene, sky: &Sky) {
        let up = if sky.wet { 1.0 } else { smooth(sky.opens) };
        let down = (-sky.look.y).clamp(0.0, 0.8);
        let over = Vec3::new(0.0, down * 1.25, (1.0 - down * down).sqrt() - 1.0);
        let cane = Vec3::new(0.06, 0.02, 0.52);
        let points = Quat::from_rotation_y(0.16) * Quat::from_rotation_x(-1.72);
        let hand = cane.lerp(over, up) * sky.leans;
        let turn = Quat::IDENTITY.slerp(points, sky.leans * (1.0 - up));
        show(scene, self.nodes, hand, turn, sky.opens, sky.wet);
    }
}

fn smooth(k: f32) -> f32 {
    k * k * (3.0 - 2.0 * k)
}
