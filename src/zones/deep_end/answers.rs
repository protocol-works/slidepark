//! What answers when something is struck. The bell's strokes run out from it over the tiles, the
//! pools and the sea above the vault; the wall the diving board stands in takes its shaking as
//! water would.

use relic::prelude::*;

use super::kit::{Frame, Sheet};
use super::{HALL_X, HALL_Z, roof, skin::NOISE_WGSL, wrong};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Trigger};

/// Where the bell hangs.
pub(super) fn bell_pin(out: f32) -> Vec3 {
    Frame::wall_x(HALL_X, -1.0).at(-4.35, 2.42, out)
}

/// Seconds between its strokes, and how fast each runs out: as light, and over the water.
const BEAT: f32 = 0.85;
const SPEED: f32 = 3.4;
pub(super) const WATER_SPEED: f32 = 2.3;
/// How long after the first stroke the last of them is gone.
const TOLL: f32 = 7.0;
/// When the first reaches the edge of the long pool, and the pool in the wall.
pub(super) const AT_POOL: f32 = 0.75;
const AT_WALL: f32 = 3.2;
/// How long the wall goes on rippling round the board.
const SHAKES: f32 = 4.0;

/// The places and times of the answers, for the shaders that give them.
pub(super) fn facts() -> String {
    let bell = bell_pin(0.1);
    let (u, v) = wrong::BOARD.centre;
    format!(
        "const BELL = vec4<f32>({:.4}, {:.4}, {:.4}, {TOLL:.4});\n\
         const BEAT = vec2<f32>({BEAT:.4}, {SPEED:.4});\n\
         const BOARD = vec4<f32>({u:.4}, {v:.4}, {SHAKES:.4}, 0.0);\n{TOLL_WGSL}",
        bell.x, bell.y, bell.z
    )
}

/// Seconds between the strokes, and their speed over the water, for the pools.
pub(super) fn on_water() -> String {
    format!("const TOLL = vec2<f32>({BEAT:.4}, {WATER_SPEED:.4});\n")
}

const TOLL_WGSL: &str = r#"
// The strokes of the bell as rings of gathered light, `since` seconds after the first: how much
// brighter it is at `p`, and between them a little darker.
fn tolled(p: vec3<f32>, since: f32) -> f32 {
    if (since <= 0.0 || since > BELL.w) { return 0.0; }
    let way = p - BELL.xyz;
    // Like light thrown up by waves: the front is bent, and the light in it gathered in threads.
    let a = vec2<f32>(dot(p, vec3<f32>(1.3, 1.9, 1.1)), dot(p, vec3<f32>(-1.2, 1.4, 1.7)));
    let r = length(way) + 0.42 * (noise(a * 0.8) - 0.5) + 0.16 * (noise(a * 2.9 + since * 0.9) - 0.5);
    let web = abs(noise(a * 2.6 + since * 0.9) + 0.4 * noise(a * 6.1 - since) - noise(a * 2.6 + 17.3 - since * 0.8) - 0.4 * noise(a * 6.1 + 9.1));
    let gathered = 0.40 + 1.30 * smoothstep(0.22, 0.0, web);
    var sum = 0.0;
    for (var i = 0; i < 3; i++) {
        let age = since - BEAT.x * f32(i);
        if (age <= 0.0) { continue; }
        let off = r - BEAT.y * age;
        let wide = 0.085 + 0.022 * r;
        let crest = exp(-off * off / (wide * wide));
        let next = exp(-(off + 5.0 * wide) * (off + 5.0 * wide) / (wide * wide * 3.0));
        let dip = exp(-(off + 2.4 * wide) * (off + 2.4 * wide) / (wide * wide * 2.2));
        sum += (1.0 - 0.2 * f32(i)) * ((crest + 0.5 * next) * gathered - 0.45 * dip) * smoothstep(0.0, 0.12, age);
    }
    return sum * (1.0 - smoothstep(0.65, 1.0, since / BELL.w)) * smoothstep(0.2, 0.9, length(way)) / (1.0 + 0.05 * r);
}
// The slope of the rings that run out over the wall from the diving board, `q` from its root.
fn shaken(q: vec2<f32>, since: f32) -> f32 {
    if (since <= 0.0 || since > BOARD.z) { return 0.0; }
    let r = max(length(max(abs(q) - vec2<f32>(0.22, 0.0), vec2<f32>(0.0))), 0.001);
    let behind = 1.5 * since - r;
    if (behind < 0.0) { return 0.0; }
    return cos(behind * 21.0) * exp(-behind * 0.85) * smoothstep(0.0, 0.10, behind) * smoothstep(0.02, 0.10, r)
         * (1.0 - since / BOARD.z) / (1.0 + 0.55 * r);
}
"#;

/// The strokes in the sea over the glass.
const SKY_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let ring = tolled(p + vec3<f32>(0.0, 0.35 * noise(p.xz * 1.7), 0.0), model.custom[0].x);
    let lit = vec3<f32>(0.42, 0.92, 0.84) * max(ring, 0.0) * 1.15;
    let a = clamp(max(-ring, 0.0) * 0.55 + max(ring, 0.0) * 0.25, 0.0, 0.8);
    return vec4<f32>(lit / max(a, 0.004), a);
}
"#;

/// Flakes of rust and lime shaken off the board. Uniform 0 is the seconds since it was struck;
/// `pos` is the corner of the card and the number of the flake.
const FLAKES: u32 = 110;
const FLAKES_WGSL: &str = r#"
@vertex
fn vs_main(@location(0) pos: vec3<f32>) -> VertOut {
    let id = pos.z;
    let h = vec4<f32>(hash(vec2<f32>(id, 1.0)), hash(vec2<f32>(id, 2.0)), hash(vec2<f32>(id, 3.0)), hash(vec2<f32>(id, 4.0)));
    // Most come loose at the wall, the rest all along it, some a shake or two later.
    let t = model.custom[0].x - 0.05 - 0.9 * h.w * h.w;
    let along = h.x * h.x * 3.1;
    let start = vec3<f32>(BOARD.x + (h.y - 0.5) * 0.62, BOARD.y - 0.03 + 0.05 * h.z * step(h.x, 0.3), WALL_Z + 0.02 + along);
    let light = 0.35 + 0.65 * h.z;
    let fall = min(4.9 * t * t * light, 1.9 * t);
    let sway = 0.07 * sin(t * (4.0 + 5.0 * h.y) + h.x * 20.0) * t;
    let p = start + vec3<f32>(sway, -fall, (h.y - 0.35) * 0.35 * t);
    let there = t > 0.0 && p.y > select(0.01, -0.235, p.z > -9.6);
    let size = select(0.0, 0.004 + 0.013 * h.w * h.y, there);
    let turn = t * (5.0 + 9.0 * h.z) + h.x * 6.0;
    let right = vec3<f32>(cos(turn), 0.3 * sin(turn), sin(turn));
    let up = vec3<f32>(-0.4 * sin(turn), cos(turn * 0.7), 0.5);
    var out: VertOut;
    out.world_pos = p + (right * pos.x + up * pos.y) * size;
    out.clip_pos = scene.view_proj * vec4<f32>(out.world_pos, 1.0);
    out.world_normal = normalize(cross(right, up));
    out.uv = vec2<f32>(h.y, h.z);
    return out;
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let kind = in.uv.x;
    let rust = vec3<f32>(0.22, 0.085, 0.030);
    let lime = vec3<f32>(0.62, 0.60, 0.52);
    let colour = mix(rust, lime, step(0.62, kind)) * (0.7 + 0.6 * in.uv.y);
    let light = vec3<f32>(0.62, 0.70, 0.66) * (0.9 + 0.5 * in.world_normal.y);
    return vec4<f32>(colour * light, 1.0);
}
"#;

/// Something struck again and again: a node the puzzle moves out along `x` at each blow.
pub(super) struct Signal {
    node: NodeId,
    seen: f32,
    since: f32,
}

impl Signal {
    pub(super) fn new(scene: &mut Scene, game: &mut Gameplay, trigger: Trigger) -> Self {
        let node = scene.add_group("signal", Transform::default());
        let kind = EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: Vec3::X,
        };
        game.effects.push(Effect::new(trigger, 0.3, kind));
        Self {
            node,
            seen: 0.0,
            since: f32::MAX,
        }
    }

    /// Seconds since the last blow, `passed` of which are new.
    pub(super) fn step(&mut self, scene: &Scene, passed: f32) -> f32 {
        let now = scene.world_position(self.node).x;
        let hit = now > 0.0 && (self.seen <= 0.0 || now < self.seen);
        self.since = if hit { 0.0 } else { self.since + passed };
        self.seen = now;
        self.since
    }
}

/// How far something is worked by hand: a node the puzzle moves along `x` with it, from 0 to 1.
pub(super) struct Progress(NodeId);

impl Progress {
    pub(super) fn new(scene: &mut Scene, game: &mut Gameplay, fixture: usize) -> Self {
        let node = scene.add_group("signal", Transform::default());
        let kind = EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: Vec3::X,
        };
        let trigger = Trigger::Holding(fixture);
        game.effects.push(Effect::new(trigger, 0.0, kind));
        Self(node)
    }

    pub(super) fn read(&self, scene: &Scene) -> f32 {
        scene.world_position(self.0).x.clamp(0.0, 1.0)
    }
}

/// How long ago the bell and the board were struck.
#[derive(Clone, Copy)]
pub(super) struct Since {
    pub(super) bell: f32,
    pub(super) board: f32,
}

/// What the animation has to watch and to show.
pub(super) struct Answers {
    bell: Signal,
    board: Signal,
    sky: NodeId,
    flakes: NodeId,
}

/// The marks whose blows are answered.
pub(super) struct Struck {
    pub(super) bell: usize,
    pub(super) board: usize,
}

fn add(scene: &mut Scene, name: &str, mesh: MeshData, shader: ShaderMaterial) -> NodeId {
    let node = scene.add(
        Mesh::from_shader(Geometry::custom(mesh), shader)
            .with_name(name)
            .with_cast_shadow(false),
    );
    scene.set_visible(node, false);
    node
}

/// Adds them for the marks `struck`.
pub(super) fn build(scene: &mut Scene, game: &mut Gameplay, struck: &Struck) -> Option<Answers> {
    let sheet: Sheet = roof::inside_glass(0.012);
    let source = [NOISE_WGSL, &facts(), SKY_WGSL].concat();
    let shader = ShaderMaterial::from_fragment(source)
        .with_double_sided(true)
        .transparent();
    let sky = add(scene, "toll-sky", sheet.finish().pop()?, shader);

    let mut cards = Parts::new();
    for k in 0..FLAKES {
        cards.sheet(1, 1, |u, v| {
            (Vec3::new(u * 2.0 - 1.0, v * 2.0 - 1.0, k as f32), [u, v])
        });
    }
    let source = [
        MODULE_WGSL,
        NOISE_WGSL,
        &facts(),
        &format!("const WALL_Z = {:.4};\n", HALL_Z.0),
        FLAKES_WGSL,
    ]
    .concat();
    let shader = ShaderMaterial::new(source).with_double_sided(true);
    let flakes = add(scene, "flakes", cards.mesh(), shader);
    // The shader puts every flake in its place; the node only says where to look for them.
    if let Some(node) = scene.transform_mut(flakes) {
        node.position = wrong::board_tip() - Vec3::new(0.0, 1.2, 1.4);
        node.scale = Vec3::new(0.6, 1.4, 1.6 / FLAKES as f32);
    }

    // The pool in the wall has its own rings, once the strokes get there.
    Some(Answers {
        bell: Signal::new(scene, game, Trigger::Struck(struck.bell)),
        board: Signal::new(scene, game, Trigger::Struck(struck.board)),
        sky,
        flakes,
    })
}

/// When the pool in the wall answers the bell.
pub(super) fn wall_answers(effect: Effect) -> Effect {
    effect.after(AT_WALL)
}

pub(super) const MODULE_WGSL: &str = r#"
struct RelicScene {
    view_proj: mat4x4<f32>, view: mat4x4<f32>, proj: mat4x4<f32>,
    camera_pos: vec4<f32>, fog_color: vec4<f32>, fog_params: vec4<f32>, time: vec4<f32>,
};
struct RelicModel { world: mat4x4<f32>, normal_mat: mat4x4<f32>, custom: array<vec4<f32>, 16> };
@group(0) @binding(0) var<uniform> scene: RelicScene;
@group(1) @binding(0) var<uniform> model: RelicModel;
struct VertOut {
    @builtin(position) clip_pos: vec4<f32>,
    @location(0) world_pos: vec3<f32>,
    @location(1) world_normal: vec3<f32>,
    @location(2) uv: vec2<f32>,
};
"#;

impl Answers {
    /// Steps on by `passed` seconds and shows what is under way. `today` is whether there is a sea.
    pub(super) fn pose(&mut self, scene: &mut Scene, passed: f32, today: bool) -> Since {
        let since = Since {
            bell: self.bell.step(scene, passed),
            board: self.board.step(scene, passed),
        };
        for (node, t, long) in [
            (self.sky, since.bell, TOLL),
            (self.flakes, since.board, 2.6),
        ] {
            let on = t < long && today;
            if scene.graph().world_visible(node) != on {
                scene.set_visible(node, on);
            }
            if on && let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0][0] = t.max(1e-3);
            }
        }
        since
    }
}

/// How far the strokes lift the long pool at `at`, and the way they tip what floats there.
pub(super) fn swell(at: Vec2, since: f32) -> (f32, Vec2) {
    let way = at - toll_edge();
    let r = way.length().max(0.05);
    let mut lift = 0.0;
    let mut slope = 0.0;
    for k in 0..3 {
        let age = since - AT_POOL - BEAT * k as f32;
        if !(0.0..6.0).contains(&age) {
            continue;
        }
        let off = r - WATER_SPEED * age;
        let packet = (-off * off / 0.25).exp() * (1.0 - age / 6.0) / (1.0 + 0.08 * r);
        lift += packet * (off * 8.0).cos();
        slope += packet * (off * 8.0).sin();
    }
    (lift * 0.040, way / r * (slope * 0.20))
}

/// Where the strokes first touch the long pool.
pub(super) fn toll_edge() -> Vec2 {
    Vec2::new(super::POOL_X, bell_pin(0.0).z)
}
