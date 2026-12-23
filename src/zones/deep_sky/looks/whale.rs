//! The whale, sixty-two metres of her. By night she is a drawing: stars, and lines from one to the next,
//! with three places in it where a star is missing. In the sea she is alive, and one eye goes with
//! whoever swims past. Once her stars are all there, a galaxy fills the drawing from her eye to her
//! flukes, and she has a mouth to go in by.

pub mod bones;
mod drawing;
pub mod skins;

use std::collections::HashSet;
use std::f32::consts::{PI, TAU};

use relic::core::{LineSegments, LineVertexData, Vertex};
use relic::prelude::*;

use self::drawing::{drawing, fill, stars as points};
use self::skins::{ALIVE_WGSL, GALAXY_WGSL, JAW_WGSL, PLACE_WGSL, STARS_WGSL, WITHIN_WGSL};
use super::super::plan::{self, HOLES, JAW, SIZE};
use super::super::state::{REFUSES, Sky};
use super::sparks;
use super::water::sunken;
use super::{hash, unseen};
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::whale::shape::{Held, Weave};
use crate::links::whale::skin::{self, Look, SKIN_WGSL, SPINE_WGSL, STROKE, SWIM_WGSL, dressed};
use crate::links::whale::{self, Make};
use crate::sea::{COMMON_WGSL, MODULE_WGSL};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::whale::body;

/// What she is made of, the same as beside the first slide of the second lap, whose mesh this is.
const MAKE: Make<'static> = Make {
    weave: Weave {
        body: (112, 82),
        over: 0.36,
        fins: (54, 13),
    },
    held: [
        Held {
            up: -0.62,
            back: 0.62,
        },
        Held {
            up: 0.16,
            back: 0.2,
        },
    ],
    straps: &[],
    from_below: false,
    one_side: false,
};

/// The three places a star goes into: brass sockets with leaves that stand open on the one side it can
/// come from, and a closed cup behind.
fn sockets(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<[[NodeId; 2]; HOLES]> {
    let brass = (ctx.assets.material(scene, "links", "tram_brass", 1.0)?)
        .with_color_hex(0xf2c069)
        .with_metallic(0.45)
        .with_rim(0.25);
    let brass = brass.with_double_sided(true);
    Ok(std::array::from_fn(|index| {
        let (mut parts, mut leaves) = (Parts::new(), Parts::new());
        let (_, out) = plan::hole(index);
        let turn = Quat::from_rotation_arc(Vec3::Y, out);
        // Her brow stands out over her eye.
        let lifts = if index == plan::EYE { 0.16 } else { 0.0 };
        let at = out * lifts;
        let p = |x: f32, y: f32, z: f32| at + turn * Vec3::new(x, y, z);
        // A cup; but the one at her eye is only its rim, and in the sea she looks out through it.
        let cup = [
            (0.0, -0.62),
            (0.30, -0.56),
            (0.52, -0.34),
            (0.60, -0.04),
            (0.66, 0.0),
            (0.66, 0.05),
            (0.57, 0.06),
            (0.50, -0.30),
            (0.28, -0.48),
            (0.0, -0.52),
        ];
        let cup = if index == plan::EYE {
            &cup[3..7]
        } else {
            &cup[..]
        };
        parts.turned(cup, 36, at, turn);
        parts.ring(p(0.0, 0.03, 0.0), out, 0.66, 0.045);
        for k in 0..12 {
            let a = k as f32 / 12.0 * TAU;
            let (sin, cos) = a.sin_cos();
            // A leaf, hollowed, that leans out as those of a lily do.
            leaves.sheet(6, 8, |u, v| {
                let x = u * 2.0 - 1.0;
                let wide = 0.165 * (v * PI * 0.94 + 0.19).sin().max(0.02);
                let r = 0.62 + 0.62 * v * v + 0.05 * x * x;
                let y = 0.03 + 0.62 * v - 0.18 * v * v * v;
                let q = Vec3::new(cos * r - sin * wide * x, y, sin * r + cos * wide * x);
                (q, [u * 0.3, v * 0.8])
            });
            parts.bead(0.032, p(cos * 0.66, 0.06, sin * 0.66), Quat::IDENTITY);
        }
        // The leaves stand about their own axis, so that they can shut.
        [parts, leaves].map(|parts| {
            let mesh = Mesh::new(Geometry::custom(parts.mesh()), brass);
            scene.add(mesh.with_name("sockets"))
        })
    }))
}

/// Where the point `at` of her goes, and how it turns, when her stroke has come to `phase` and she
/// bends: as `bowed` in her shader.
fn bowed(at: Vec3, phase: f32, swing: f32, bend: f32) -> (Vec3, Quat) {
    let s = at.z / body::LENGTH + 0.5;
    let lift = |s: f32| skin::lifted(s, phase, swing);
    let slope = (lift(s + 0.01) - lift(s - 0.01)) / (0.02 * body::LENGTH);
    let back = Vec3::new(2.0 * bend * at.z, slope, 1.0).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Z, back);
    let spine = Vec3::new(bend * at.z * at.z, lift(s), at.z);
    (spine + turn * at.with_z(0.0), turn)
}

/// Her with eyes as large as the brass round one of them: a real whale's would be lost on her.
fn wide_eyed(mut mesh: MeshData) -> MeshData {
    const LARGER: f32 = 1.9;
    for vertex in &mut mesh.vertices {
        if (1.5..3.5).contains(&vertex.uv[0]) {
            let at = Vec3::from(vertex.pos);
            // Her right one is a ball about its own middle, which her shader puts in its place.
            let left = body::eye(-1.0).0;
            let middle = if at.distance(left) < 0.5 {
                left
            } else {
                Vec3::ZERO
            };
            vertex.pos = (middle + (at - middle) * LARGER).to_array();
        }
    }
    mesh
}

/// The same without the knobs on her head: they are drawn on glass, and would hang in it as bubbles.
fn smooth_headed(mesh: &MeshData) -> MeshData {
    let key = |v: &Vertex| v.pos.map(f32::to_bits);
    let knobs: HashSet<[u32; 3]> = (body::knobs().iter())
        .flat_map(|(_, knob)| knob.vertices.iter().map(key))
        .collect();
    let mut smooth = MeshData::new(mesh.vertices.clone(), Vec::new());
    for tri in mesh.indices.as_chunks::<3>().0 {
        let of = |k: &u16| mesh.vertices.get(usize::from(*k));
        if !(tri.iter().filter_map(of)).all(|v| knobs.contains(&key(v))) {
            smooth.indices.extend(tri);
        }
    }
    smooth
}

/// Looks out of her left side: the one ball there is, put into the other place.
fn left_eyed(mut look: ShaderMaterial) -> ShaderMaterial {
    let (at, out) = body::eye(-1.0);
    look.uniforms[11] = at.extend(0.0).to_array();
    look.uniforms[12] = out.extend(0.0).to_array();
    look
}

/// The skin of `whole` without its eyes, and the eyes: glass is drawn over what lies behind it, and a
/// ball must hide its own back.
fn eyes_apart(whole: &MeshData) -> [MeshData; 2] {
    [false, true].map(|eyes| {
        let is = |k: &u16| {
            let u = whole.vertices.get(usize::from(*k)).map_or(0.0, |v| v.uv[0]);
            (1.5..3.5).contains(&u)
        };
        let mut part = MeshData::new(Vec::new(), Vec::new());
        let mut now = vec![None; whole.vertices.len()];
        for tri in whole.indices.as_chunks::<3>().0 {
            if tri.iter().all(is) != eyes {
                continue;
            }
            for k in tri.iter().map(|k| usize::from(*k)) {
                let index = *now[k].get_or_insert_with(|| {
                    part.vertices.push(whole.vertices[k]);
                    part.vertices.len() as u16 - 1
                });
                part.indices.push(index);
            }
        }
        part
    })
}

const LOOK: Look<'static> = Look {
    stroke: (1.0, 0.5),
    bend: 0.0,
    relief: 1.0,
    wet: 0.75,
    straps: &[],
};

/// What all her shaders know of her.
struct Cut {
    hide: (TextureId, TextureId),
    stroke: String,
    place: String,
}

impl Cut {
    fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let mut map = |file: &str, kind| -> BuildResult<TextureId> {
            Ok(register(scene, &ctx.assets.texture(file, kind)?))
        };
        let hide = (
            map("links/first_whale_albedo.jpg", TexKind::Color)?,
            map("links/first_skin_height.jpg", TexKind::Data)?,
        );
        let stroke = skin::stroke();
        let (at, out) = body::eye(1.0);
        let hinge = plan::hinge();
        let place = format!(
            "const EYE_AT = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_OUT = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_WIDE: f32 = {:.4};
const CORNER: f32 = {:.4};
const JAW: f32 = {JAW:.4};
const HINGE = vec3<f32>(0.0, {:.4}, {:.4});
{PLACE_WGSL}",
            at.x,
            at.y,
            at.z,
            out.x,
            out.y,
            out.z,
            0.16 * body::GROWN,
            body::CORNER,
            hinge.y,
            hinge.z,
        );
        Ok(Self {
            hide,
            stroke,
            place,
        })
    }

    /// Her by night, in the drawing's place: her skin of `mesh`, the stars in her and her bones.
    fn night(&self, scene: &mut Scene, whole: &MeshData) -> [NodeId; 5] {
        let module = |parts: &[&str]| {
            let all = [
                MODULE_WGSL,
                COMMON_WGSL,
                &self.stroke,
                &self.place,
                SPINE_WGSL,
            ];
            let text = all.iter().chain(parts).copied().collect::<String>();
            dressed(ShaderMaterial::new(text), self.hide, LOOK)
        };
        let opens = SWIM_WGSL.replacen("var own = p;", JAW_WGSL, 1);
        let mut light = module(&[&opens, WITHIN_WGSL, GALAXY_WGSL])
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true);
        for k in 0..HOLES {
            light.uniforms[1 + k] = plan::hole(k).0.extend(0.0).to_array();
        }
        let [skin, ball] = eyes_apart(&smooth_headed(whole)).map(Geometry::custom);
        let mut solid = light.clone().with_depth_write(true);
        solid.blend_mode = BlendMode::Opaque;
        let left = left_eyed(solid.clone()).with_double_sided(false);
        let left = scene.add(unseen(ball.clone(), left, "galaxy-eye"));
        let right = solid.clone().with_double_sided(false);
        let right = scene.add(unseen(ball, right, "galaxy-eye"));
        let galaxy = scene.add(unseen(skin, light, "galaxy-whale"));
        let stars = module(&[STARS_WGSL])
            .additive()
            .with_depth_write(false)
            .with_double_sided(true);
        let dots = Geometry::custom(sparks::mesh(&fill()));
        let within = scene.add(unseen(dots, stars, "stars-within"));
        let frame = Geometry::custom(bones::bones());
        let bones = scene.add(unseen(frame, module(&[bones::BONES_WGSL]), "her-bones"));
        [galaxy, within, bones, right, left]
    }
}

/// Her as she is once all her stars are there, somewhere else than in her room.
pub struct Abroad {
    nodes: [NodeId; 5],
    phase: f32,
}

impl Abroad {
    /// `place` is where she is, and how large.
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>, place: Transform) -> BuildResult<Self> {
        let cut = Cut::new(scene, ctx)?;
        let nodes = cut.night(scene, &wide_eyed(whale::whole(&MAKE)));
        for node in nodes {
            if let Some(own) = scene.transform_mut(node) {
                *own = place;
            }
            if let Some(shader) = scene.shader_mut(node) {
                for hole in &mut shader.uniforms[1..=HOLES] {
                    hole[3] = 1.0;
                }
                shader.uniforms[5] = [1.15, 0.0, 0.0, 0.0];
            }
        }
        // From outside only what faces one is to be seen of her.
        if let Some(shader) = scene.shader_mut(nodes[0]) {
            shader.double_sided = false;
        }
        // Of her bones the third uniform row is not a hole, but how much of her is sea.
        if let Some(shader) = scene.shader_mut(nodes[2]) {
            shader.uniforms[5] = [0.0; 4];
        }
        Ok(Self { nodes, phase: 0.0 })
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, dt: f32, there: bool) {
        self.phase = (self.phase + dt * 0.42) % (TAU * 100.0);
        for node in self.nodes {
            scene.set_visible(node, there);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [1.0, self.phase, 1.0, 0.0];
                shader.uniforms[STROKE][1] = 0.22;
                shader.uniforms[4] = [time, 0.86, 0.0, 0.0];
            }
        }
    }
}

/// Her, in every state she is in.
pub struct Whale {
    alive: NodeId,
    eyes: [NodeId; 2],
    /// The same by night.
    embers: [NodeId; 2],
    galaxy: NodeId,
    within: NodeId,
    bones: NodeId,
    /// The cup and its leaves.
    sockets: [[NodeId; 2]; HOLES],
    lines: NodeId,
    stars: NodeId,
    /// The rims of the three places, dark and waiting.
    rims: [NodeId; HOLES],
    /// How far her stroke has come, and how much it swings.
    phase: f32,
    swing: f32,
    looks: f32,
    lit: [f32; HOLES],
    /// How much of the drawing is left.
    drawn: f32,
    then: f32,
}

impl Whale {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let cut = Cut::new(scene, ctx)?;
        let whole = wide_eyed(whale::whole(&MAKE));
        let [glass, balls] = eyes_apart(&whole).map(Geometry::custom);
        let parts = [
            &cut.stroke,
            &cut.place,
            SPINE_WGSL,
            SWIM_WGSL,
            SKIN_WGSL,
            WITHIN_WGSL,
            ALIVE_WGSL,
        ];
        let skin = dressed(sunken(true, &parts), cut.hide, LOOK);
        let eyes = [skin.clone(), left_eyed(skin.clone())]
            .map(|look| scene.add(unseen(balls.clone(), look, "her-eyes")));
        let skin = skin.transparent().with_depth_write(false);
        let alive = scene.add(unseen(glass, skin, "sky-whale"));
        let [galaxy, within, bones, right, left] = cut.night(scene, &whole);
        let sockets = sockets(scene, ctx)?;

        let strokes = drawing();
        let mut ends = Vec::new();
        for stroke in &strokes {
            for pair in stroke.windows(2) {
                let k = ends.len() as u32;
                let warm = hash(k, 520);
                let color = [0.42 + 0.5 * warm, 0.62, 1.0 - 0.45 * warm, 1.0];
                ends.extend(pair.iter().map(|p| LineVertexData {
                    pos: *p * SIZE,
                    color,
                }));
            }
        }
        let lines = scene.add_lines(glowing(ends, 0.022, "constellation"));
        let look = sparks::lit(1.0, 0.45, 0.9);
        let dots = Geometry::custom(sparks::mesh(&points(&strokes)));
        let stars = scene.add(unseen(dots, look, "whale-stars"));
        let rims = std::array::from_fn(|k| {
            let (at, out) = plan::hole(k);
            let turn = Quat::from_rotation_arc(Vec3::Z, out);
            let mut ends = Vec::new();
            const ROUND: u32 = 48;
            for step in (0..ROUND).filter(|step| step % 4 != 3) {
                ends.extend([step, step + 1].map(|step| {
                    let a = step as f32 / ROUND as f32 * TAU;
                    LineVertexData {
                        pos: (at + out * 0.03) * SIZE
                            + turn * (Vec2::from_angle(a) * 1.35).extend(0.0),
                        color: [1.0, 0.62, 0.25, 1.0],
                    }
                }));
            }
            scene.add_lines(glowing(ends, 0.05, "hole"))
        });
        Ok(Self {
            alive,
            eyes,
            embers: [right, left],
            galaxy,
            within,
            bones,
            sockets,
            lines,
            stars,
            rims,
            phase: 0.0,
            swing: 0.0,
            looks: 0.0,
            lit: [0.0; HOLES],
            drawn: 1.0,
            then: 0.0,
        })
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let berth = sky.berth();
        let galaxy = sky.show.galaxy();
        let alive = sky.wet && galaxy == 0.0;
        let ease = |now: &mut f32, to: f32, rate: f32| {
            *now += (to - *now) * (1.0 - (-dt * rate).exp());
        };
        // As a drawing she hangs still; alive she breathes; under way her tail does the work.
        let (pace, swing) = match (alive, sky.show.under_way()) {
            (true, _) => (0.42, 0.55),
            (false, true) => (0.95, 0.85),
            (false, false) => (0.30, 0.16 * galaxy),
        };
        self.phase = (self.phase + dt * pace) % (TAU * 100.0);
        if alive && self.swing < 0.3 {
            self.swing = swing;
        }
        ease(
            &mut self.swing,
            if alive { swing } else { swing * galaxy },
            0.8,
        );
        if !alive && galaxy == 0.0 {
            self.swing = 0.0;
        }
        ease(&mut self.looks, 1.0, 0.7);
        if !alive && galaxy == 0.0 {
            self.looks = 0.0;
        }
        let filled = sky.alight();
        for (lit, there) in self.lit.iter_mut().zip(filled) {
            ease(lit, f32::from(u8::from(there)), 1.4);
        }
        ease(&mut self.drawn, 1.0 - galaxy, 1.0);

        let all = [self.alive, self.galaxy, self.within, self.bones];
        for node in all.into_iter().chain(self.eyes).chain(self.embers) {
            if let Some(place) = scene.transform_mut(node) {
                (place.position, place.rotation) = (berth.at, berth.turn);
                place.scale = Vec3::splat(SIZE);
            }
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [self.looks, self.phase, galaxy, sky.show.gape()];
                shader.uniforms[STROKE][1] = self.swing;
                shader.uniforms[STROKE][2] = sky.show.bend() * SIZE;
            }
        }
        scene.set_visible(self.alive, alive);
        for node in self.eyes {
            scene.set_visible(node, alive);
        }
        for node in self.embers {
            scene.set_visible(node, !alive && galaxy > 0.0);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[4][0] = time;
            }
        }
        scene.set_visible(self.galaxy, !alive);
        if let Some(shader) = scene.shader_mut(self.galaxy) {
            for (k, lit) in self.lit.iter().enumerate() {
                shader.uniforms[1 + k][3] = *lit;
            }
            // Before the jetty one stands close to her, and must not see one skin through another.
            let solid = (sky.show.gape() * 2.0).min(1.0);
            shader.uniforms[4] = [time, solid, 0.0, 0.0];
            shader.depth_write = solid >= 1.0;
        }
        // In the sea they are what one sees in the glass of her, dim behind the skin.
        scene.set_visible(self.within, alive || galaxy > 0.0);
        if let Some(shader) = scene.shader_mut(self.within) {
            shader.uniforms[4][0] = time;
            shader.uniforms[5] = if alive {
                [0.16, 1.0, 0.0, 0.0]
            } else {
                [1.15, 0.0, 0.0, 0.0]
            };
        }
        scene.set_visible(self.bones, alive || galaxy > 0.0);
        if let Some(shader) = scene.shader_mut(self.bones) {
            shader.uniforms[5] = [f32::from(u8::from(alive)), 0.0, 0.0, 0.0];
        }
        if let Some(shader) = scene.shader_mut(self.alive) {
            shader.uniforms[4][0] = time;
        }
        let still = self.swing * f32::from(u8::from(alive || galaxy > 0.0));
        for (k, [cup, leaves]) in self.sockets.into_iter().enumerate() {
            let bend = sky.show.bend() * SIZE;
            let (at, turn) = bowed(plan::hole(k).0, self.phase, still, bend);
            let (at, turn) = (berth.at + berth.turn * at * SIZE, berth.turn * turn);
            if let Some(place) = scene.transform_mut(cup) {
                (place.position, place.rotation) = (at, turn);
            }
            // A star from the wrong side: they shut and open, once.
            let shut = (sky.refused[k] / REFUSES * PI).clamp(0.0, PI).sin().powi(2);
            let out = plan::hole(k).1;
            let lifts = if k == plan::EYE { 0.16 } else { 0.0 };
            if let Some(place) = scene.transform_mut(leaves) {
                place.position = at + turn * out * lifts;
                place.rotation = turn
                    * Quat::from_rotation_arc(Vec3::Y, out)
                    * Quat::from_rotation_y(0.9 * shut);
                place.scale = Vec3::new(1.0 - 0.62 * shut, 1.0 + 0.35 * shut, 1.0 - 0.62 * shut);
            }
        }
        let drawn = !alive && self.drawn > 0.01;
        for node in [self.lines, self.stars].into_iter().chain(self.rims) {
            scene.set_visible(node, drawn);
            if let Some(place) = scene.transform_mut(node) {
                (place.position, place.rotation) = (berth.at, berth.turn);
            }
        }
        // With every star the drawing gets clearer.
        let all: f32 = self.lit.iter().sum();
        if let Some(lines) = scene.lines_mut(self.lines) {
            lines.emissive = (0.10 + 0.10 * all) * self.drawn;
        }
        if let Some(shader) = scene.shader_mut(self.stars) {
            shader.uniforms[0][0] = self.drawn * (0.40 + 0.25 * all);
        }
        for (k, node) in self.rims.iter().enumerate() {
            if let Some(rim) = scene.lines_mut(*node) {
                // It breathes, slowly, until it has its star.
                let waits = 0.75 + 0.35 * (time * 0.9 + k as f32 * 2.1).sin();
                rim.emissive = (waits * (1.0 - self.lit[k]) + 1.5 * self.lit[k]) * self.drawn;
            }
        }
    }
}

/// Lines of light, `wide` metres thick.
pub fn glowing(ends: Vec<LineVertexData>, wide: f32, name: &str) -> LineSegments {
    let mut lines = LineSegments::from_colored_vertices(ends)
        .with_name(name)
        .with_width_world(wide)
        .with_emissive(1.0);
    lines.blend_mode = BlendMode::Additive;
    lines.depth_write = false;
    lines
}
