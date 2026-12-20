//! The mosaic by the way into the hall: a duck and her three young on blue waves. In 1988 they are
//! in it. Today there are four holes in the shape of them, and they swim round it over the wall,
//! which gives like water.
//!
//! The wall's own skin and the mosaic bend by the same wake, [`WAKE_WGSL`], which is told only how
//! far round the first of them is.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::aged;
use super::answers::Signal;
use super::duck::duck;
use super::kit::{Frame, Sheet};
use super::skin;
use super::{Baths, ROOM_A};
use crate::assets::TexKind;
use crate::interact::kit::find;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Mark, Trigger};
use crate::zone::BuildResult;

/// Middle and size of the picture on its wall, and its stones across and up.
const MIDDLE: Vec2 = Vec2::new(-3.0, 1.93);
const SIZE: Vec2 = Vec2::new(2.10, 1.05);
const STONES: (f32, f32) = (128.0, 64.0);
/// How far round it they swim, and how many seconds a round takes them.
const ROUND: Vec2 = Vec2::new(0.98, 0.54);
const LAP: f32 = 38.0;
/// How far each is behind the first, in radians, and how large it is.
const FLOCK: [(f32, f32); 4] = [(0.0, 3.5), (0.52, 1.7), (0.84, 1.55), (1.15, 1.65)];
/// How deep they go when something is thrown at them, when one after the other goes under, and how
/// long it is until they are up again.
const DEEP: f32 = 0.36;
const AFTER: f32 = 0.13;
const UNDER: f32 = 3.4;
/// Seconds the rings last that one leaves as it goes under, and as it comes up.
const RINGS: f32 = 3.0;

/// Where a skin has how far round the first of them is, and from where on the last rings of each.
pub(super) const TURN: usize = 11;
pub(super) const DUCKS: usize = 12;

fn wall() -> Frame {
    Frame::wall_z(ROOM_A.1.0, 1.0)
}

/// Its middle and size, for the water that mirrors it.
pub(super) fn place() -> [f32; 4] {
    [MIDDLE.x, MIDDLE.y, SIZE.x, SIZE.y]
}

/// What the shaders have to know of them.
pub(super) fn facts() -> String {
    let four = |pick: fn(&(f32, f32)) -> f32| {
        let [a, b, c, d] = [0, 1, 2, 3].map(|k| pick(&FLOCK[k]));
        format!("array<f32, 4>({a:.4}, {b:.4}, {c:.4}, {d:.4})")
    };
    format!(
        "const FLOCK = vec4<f32>({:.4}, {:.4}, {:.4}, {:.4});\n\
         const BEHIND = {};\nconst LONG = {};\n\
         const MURAL = vec4<f32>({:.4}, {:.4}, {:.4}, {:.4});\n\
         const STONES = vec2<f32>({:.1}, {:.1});\nconst RING_LASTS = {RINGS:.2};\n{WAKE_WGSL}",
        MIDDLE.x,
        MIDDLE.y,
        ROUND.x,
        ROUND.y,
        four(|f| f.0),
        four(|f| f.1 * 0.11),
        MIDDLE.x,
        MIDDLE.y,
        SIZE.x,
        SIZE.y,
        STONES.0,
        STONES.1,
    )
}

const WAKE_WGSL: &str = r#"
struct Wake { slope: vec2<f32>, dark: f32 };
// The slope of the water at `at` on the wall behind the ducks, and how dark it is close to them.
// custom[11].x: how far round the first is; custom[12..16]: for each the middle of its last rings,
// their age, and how far it is out of the wall.
fn wake(at: vec2<f32>) -> Wake {
    var out: Wake;
    let off = (at - FLOCK.xy) / FLOCK.zw;
    let far = length(off);
    if (far > 3.2) { return out; }
    // How far along their way the place is, and how far beside it.
    let turn = atan2(off.y, off.x);
    let ahead = FLOCK.zw * vec2<f32>(-sin(turn), cos(turn));
    let pace = length(ahead);
    let way = ahead / pace;
    let side = vec2<f32>(way.y, -way.x);
    let d = (far - 1.0) * dot(FLOCK.zw * vec2<f32>(cos(turn), sin(turn)), side);
    for (var k = 0; k < 4; k++) {
        let duck = model.custom[12 + k];
        let long = LONG[k];
        var s = model.custom[11].x - BEHIND[k] - turn;
        s = s - 6.28319 * floor(s / 6.28319);
        if (s > 5.0) { s -= 6.28319; }
        let b = s * pace;
        if (duck.w > 0.01 && b > -2.0 * long && b < 3.2) {
            // Two arms that run apart behind it, each a few crests wide, and ripples across between.
            let past = max(b + 0.42 * long, 0.0);
            let arm = abs(d) - 0.24 * long - 0.30 * past;
            let wide = 0.16 * long + 0.10 * past;
            let fades = smoothstep(-0.55 * long, 0.25 * long, b) * exp(-1.15 * past) * duck.w * min(1.0, long * 5.0);
            let crest = cos((arm + 0.02) * 5.2 / wide) * exp(-arm * arm / (wide * wide));
            out.slope += (side * sign(d) - way * 0.3) * crest * fades * 0.72;
            let within = exp(-d * d / (0.02 * long + 0.08 * past * past + 0.0004));
            out.slope += way * cos(b * 4.2 / (0.14 + long * 0.3)) * within * fades * smoothstep(0.1, 0.6, b / long) * 0.34;
            let close = length(vec2<f32>(b / (0.50 * long), d / (0.36 * long)));
            out.dark += duck.w * smoothstep(1.75, 0.75, close) * 0.62;
        }
        if (duck.z < RING_LASTS) {
            let q = at - duck.xy;
            let r = max(length(q), 0.002);
            let since = 0.62 * duck.z + 0.10 * long - r;
            if (since > 0.0) {
                let v = cos(since * 34.0) * exp(-since * 3.2) * smoothstep(0.0, 0.06, since) * smoothstep(0.01, 0.06, r)
                    * (1.0 - duck.z / RING_LASTS) / (1.0 + 1.6 * r);
                out.slope += q / r * v * (0.55 + 1.0 * long);
            }
        }
    }
    out.dark = min(out.dark, 0.75);
    return out;
}
"#;

/// The picture. Its upper half is that of 1988, its lower half today's.
const MOSAIC_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let eye = normalize(scene.camera_pos.xyz - p);
    let today = model.custom[9].x;
    let dx = dpdx(in.uv);
    let dy = dpdy(in.uv);
    let px = max(length(fwidth(p.xy)), 0.0003);
    var w: Wake;
    if (today > 0.5) { w = wake(p.xy); }
    var q = in.uv + vec2<f32>(w.slope.x, -w.slope.y) * 0.052 / MURAL.zw;
    q = clamp(q, vec2<f32>(0.002), vec2<f32>(0.998));
    let half = vec2<f32>(1.0, 0.5);
    let seen = textureSampleGrad(tex0, tex_sampler, vec2<f32>(q.x, (q.y + today) * 0.5), dx * half, dy * half).rgb;
    // Every stone lies a little its own way in the cement.
    let stone = floor(q * STONES);
    let f = (fract(q * STONES) - 0.5) * 2.0;
    let near = smoothstep(0.016, 0.004, px);
    let tip = vec2<f32>(hash(stone + 3.0), hash(stone + 47.0)) - 0.5;
    let edge = f * smoothstep(0.62, 0.95, max(abs(f.x), abs(f.y)));
    var m = normalize(n + vec3<f32>(tip * 0.16 + vec2<f32>(edge.x, -edge.y) * 0.30, 0.0) * near - vec3<f32>(w.slope, 0.0) * 0.5);
    var light = relic_probe_light(p + n * 0.75, n);
    for (var i = 0; i < LIT_COUNT; i++) {
        let way = LIT[i].xyz - p;
        light += vec3<f32>(1.0, 0.62, 0.30) * max(dot(m, normalize(way)), 0.0) * 0.5 / (0.35 + dot(way, way));
    }
    // The light comes from overhead.
    light *= 1.0 + 0.55 * (m.y - n.y);
    var rgb = seen * light;
    let shine = 0.035 + 0.60 * pow(1.0 - max(dot(m, eye), 0.0), 4.0);
    rgb += mirrored(p, reflect(-eye, m), today) * shine * mix(1.0, 0.55, today);
    if (today > 0.5) {
        let shade = dot(w.slope, normalize(vec2<f32>(-0.30, 1.0)));
        rgb *= clamp(1.0 + 1.15 * shade, 0.45, 1.9) * (1.0 - w.dark);
        rgb += vec3<f32>(0.60, 0.72, 0.66) * light * pow(max(shade, 0.0), 2.0) * 0.8;
        // What has run down over it since.
        let old = layers(p.xy * 2.1 + 7.0);
        let drip = smoothstep(0.55, 0.88, noise(vec2<f32>(p.x * 17.0, p.y * 0.4))) * smoothstep(0.35, 0.7, old);
        rgb = mix(rgb, GRIME * light * 1.2, 0.34 * drip + 0.30 * smoothstep(0.56, 0.80, old));
        rgb = mix(rgb, LIME * light, 0.30 * smoothstep(0.62, 0.84, layers(p.xy * vec2<f32>(5.0, 1.3) + 31.0)));
    } else {
        rgb *= 1.12;
    }
    return vec4<f32>(rgb, 1.0);
}
"#;

/// A duck out of the mosaic, all of small stones. custom[10..13]: where it is, and its own axes.
const DUCK_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let n = normalize(in.world_normal);
    let eye = normalize(scene.camera_pos.xyz - p);
    let px = max(length(fwidth(p)), 0.0002);
    let x = model.custom[11].xyz;
    let y = model.custom[12].xyz;
    let z = model.custom[13].xyz;
    let off = p - model.custom[10].xyz;
    let q = vec3<f32>(dot(off, x), dot(off, y), dot(off, z));
    let m0 = vec3<f32>(dot(n, x), dot(n, y), dot(n, z));
    let a = abs(m0);
    // The stones are laid along the side that they are on, in rows that follow its back.
    var at = vec2<f32>(q.z, q.y);
    var e1 = z;
    var e2 = y;
    if (a.y > max(a.x, a.z)) { at = vec2<f32>(q.z, q.x); e2 = x; }
    else if (a.z > a.x) { at = vec2<f32>(q.x, q.y); e1 = x; }
    let side = 0.0145;
    at = at / side + 40.0;
    at.x += 0.5 * (floor(at.y) - 2.0 * floor(at.y * 0.5));
    let stone = floor(at);
    let f = (fract(at) - 0.5) * 2.0;
    let near = smoothstep(0.009, 0.002, px);
    let edge = max(abs(f.x), abs(f.y));
    let joint = smoothstep(0.80, 0.92, edge) * near;
    let tip = vec2<f32>(hash(stone + 3.0), hash(stone + 47.0)) - 0.5;
    let bevel = f * smoothstep(vec2<f32>(0.5), vec2<f32>(0.95), abs(f));
    let m = normalize(n + (e1 * (tip.x * 0.30 + bevel.x * 0.28) + e2 * (tip.y * 0.30 + bevel.y * 0.28)) * near);
    var own = textureSample(tex0, tex_sampler, in.uv).rgb;
    let luck = hash(stone + 11.0);
    own *= mix(1.0, 0.72 + 0.50 * luck, near);
    own = mix(own, own * vec3<f32>(1.0, 0.86, 0.62), step(0.72, hash(stone + 29.0)) * near);
    own = mix(own, vec3<f32>(0.20, 0.18, 0.13), joint * 0.85);
    let out_ = vec3<f32>(0.0, 0.0, 1.0);
    var light = relic_probe_light(p + out_ * 0.6, m);
    for (var i = 0; i < LIT_COUNT; i++) {
        let way = LIT[i].xyz - p;
        light += vec3<f32>(1.0, 0.62, 0.30) * max(dot(m, normalize(way)), 0.0) * 0.5 / (0.35 + dot(way, way));
    }
    // Close to the wall it is in its own shade, and the wall throws a little back.
    let up = p.z - 6.0;
    light *= 0.42 + 0.58 * smoothstep(0.0, 0.10, up);
    light *= 1.0 + 0.50 * m.y;
    var rgb = own * light * 1.15;
    let shine = (0.045 + 0.75 * pow(1.0 - max(dot(m, eye), 0.0), 4.0)) * (1.0 - joint);
    rgb += mirrored(p, reflect(-eye, m), 1.0) * shine;
    return vec4<f32>(rgb, 1.0);
}
"#;

/// Adds the picture and the ducks.
pub(super) fn build(baths: &mut Baths<'_, '_>) -> BuildResult<TextureId> {
    let file = "mosaic_albedo.webp";
    let texture = (baths.ctx).texture(&mut baths.scene, file, TexKind::Color)?;
    let frame = wall();
    let (a, b) = (MIDDLE - SIZE * 0.5, MIDDLE + SIZE * 0.5);
    let mut card = Sheet::new();
    let corners = [(a.x, a.y), (b.x, a.y), (b.x, b.y), (a.x, b.y)];
    card.quad(
        corners.map(|(u, v)| frame.at(u, v, 0.0075)),
        frame.n,
        [(0.0, 1.0), (1.0, 1.0), (1.0, 0.0), (0.0, 0.0)].map(|(u, v)| Vec2::new(u, v)),
    );
    let source = |own: &str| [&skin::source(""), &facts(), own].concat();
    let picture = skin::lit(ShaderMaterial::from_fragment(source(MOSAIC_WGSL)), 1.0, 1.0)
        .with_uniform(9, [1.0, 0.0, 0.0, 0.0])
        .with_texture(0, texture);
    baths.skin("mosaic", card, &picture);

    let Some(sheet) = baths.mats.things.albedo_map else {
        return Ok(texture);
    };
    for (k, (_, scale)) in FLOCK.iter().enumerate() {
        let skin = skin::lit(
            ShaderMaterial::from_fragment(skin::source(DUCK_WGSL)),
            1.0,
            1.0,
        )
        .with_uniform(9, [1.0, 0.0, 0.0, 0.0])
        .with_uniform(10, [0.0; 4])
        .with_uniform(11, [1.0, 0.0, 0.0, 0.0])
        .with_uniform(12, [0.0, 1.0, 0.0, 0.0])
        .with_uniform(13, [0.0, 0.0, 1.0, 0.0])
        .with_texture(0, sheet);
        let mesh = duck(*scale, k, aged::DUCK_STONE).mesh();
        let node = baths.scene.add(
            Mesh::from_shader(Geometry::custom(mesh), skin)
                .with_name(NAMES[k])
                .with_cast_shadow(false),
        );
        baths.probe_lit.push(node);
    }
    Ok(texture)
}

const NAMES: [&str; 4] = [
    "mosaic-duck",
    "mosaic-young-1",
    "mosaic-young-2",
    "mosaic-young-3",
];

/// The ducks under way.
pub(super) struct Flock {
    ducks: Vec<NodeId>,
    /// What bends with them: the skin of the walls, and the picture.
    skins: Vec<NodeId>,
    hit: Signal,
    /// How far round the first of them is.
    turn: f32,
    /// The last rings of each: their middle and their age.
    rings: [[f32; 3]; 4],
    /// How far each was out of the wall a moment ago.
    out: [f32; 4],
}

impl Flock {
    /// Takes hold of them, and adds what is hit when something is thrown at them.
    pub(super) fn build(scene: &mut Scene, game: &mut Gameplay) -> Self {
        let mark = game.marks.len();
        let frame = wall();
        let ducks: Vec<NodeId> = NAMES
            .iter()
            .filter_map(|name| find(scene, name).first().copied())
            .collect();
        for node in &ducks {
            let show = EffectKind::Show(*node);
            game.effects.push(Effect::new(Trigger::Now, 0.0, show));
        }
        game.marks.push(Mark {
            name: "mosaic",
            centre: frame.at(MIDDLE.x, MIDDLE.y, 0.12),
            radius: 0.72,
            step: None,
            parts: ducks.clone(),
        });
        Self {
            ducks,
            skins: [find(scene, "dance"), find(scene, "mosaic")].concat(),
            hit: Signal::new(scene, game, Trigger::Struck(mark)),
            turn: 2.5,
            rings: [[0.0, 0.0, f32::MAX]; 4],
            out: [1.0; 4],
        }
    }

    /// Moves them on by `passed` seconds.
    pub(super) fn pose(&mut self, scene: &mut Scene, passed: f32, today: bool) {
        let since = self.hit.step(scene, passed);
        if !today {
            return;
        }
        // They make haste while they are under.
        let haste = if since < UNDER { 2.2 } else { 1.0 };
        self.turn = (self.turn + passed * TAU / LAP * haste) % TAU;
        let frame = wall();
        for (k, (behind, scale)) in FLOCK.iter().enumerate() {
            let (s, c) = (self.turn - behind).sin_cos();
            let at = MIDDLE + ROUND * Vec2::new(c, s);
            let way = (ROUND * Vec2::new(-s, c)).normalize_or(Vec2::X);
            let late = AFTER * k as f32;
            let dive = rise(0.04, 0.42, since - late) - rise(0.0, 0.5, since - late - UNDER);
            let dive = if since < UNDER + 2.0 { dive } else { 0.0 };
            let out = 1.0 - dive;
            self.rings[k][2] = (self.rings[k][2] + passed).min(1e3);
            // Rings where it goes under and where it comes up.
            if (self.out[k] > 0.8 && out <= 0.8) || (self.out[k] < 0.35 && out >= 0.35) {
                self.rings[k] = [at.x, at.y, 0.0];
            }
            self.out[k] = out;
            let Some(node) = self.ducks.get(k) else {
                continue;
            };
            // It rides as it would on any water, and goes down head first.
            let rock = (self.turn * 9.0 + k as f32 * 1.9).sin();
            let down = if since - late < UNDER { 1.1 } else { -0.5 };
            let tip = Quat::from_rotation_x(down * 4.0 * dive * (1.0 - dive) + 0.02 * rock);
            let head = frame.u * way.x + frame.v * way.y;
            let turn = Quat::from_mat4(&Mat4::from_cols(
                frame.n.cross(head).extend(0.0),
                frame.n.extend(0.0),
                head.extend(0.0),
                Vec3::ZERO.extend(1.0),
            )) * tip;
            let high = 0.017 * scale + 0.003 * rock - DEEP * dive;
            let place = frame.at(at.x, at.y, high);
            if let Some(transform) = scene.transform_mut(*node) {
                transform.position = place;
                transform.rotation = turn;
            }
            if let Some(shader) = scene.shader_mut(*node) {
                for (slot, v) in [place, turn * Vec3::X, turn * Vec3::Y, turn * Vec3::Z]
                    .into_iter()
                    .enumerate()
                {
                    shader.uniforms[10 + slot][..3].copy_from_slice(&v.to_array());
                }
            }
        }
        for node in &self.skins {
            if let Some(shader) = scene.shader_mut(*node) {
                shader.uniforms[TURN][0] = self.turn;
                for k in 0..FLOCK.len() {
                    let [x, y, age] = self.rings[k];
                    shader.uniforms[DUCKS + k] = [x, y, age, (self.out[k] * 1.3 - 0.3).max(0.0)];
                }
            }
        }
    }
}

/// From 0 to 1 while `t` goes from `a` to `b`.
fn rise(a: f32, b: f32, t: f32) -> f32 {
    let k = ((t - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
