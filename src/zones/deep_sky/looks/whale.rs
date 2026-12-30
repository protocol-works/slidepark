//! The whale, sixty-two metres of her. By night she is a drawing: stars, and lines from one to the next,
//! with three places in it where a star is missing. In the sea she is alive, and one eye goes with
//! whoever swims past. Once her stars are all there, a galaxy fills the drawing from her eye to her
//! flukes, and she has a mouth to go in by.

pub mod bones;
mod cuts;
mod drawing;
pub mod gullet;
mod places;
pub mod skins;
pub mod stream;

use std::f32::consts::{PI, TAU};

use relic::core::{LineSegments, LineVertexData};
use relic::prelude::*;

use self::cuts::{both_sides, cut_lips, eyes_apart, smooth_headed, wide_eyed};
use self::drawing::{drawing, fill, stars as points};
use self::places::{Socket, night, sockets};
use self::skins::{ALIVE_WGSL, GALAXY_WGSL, JAW_WGSL, PLACE_WGSL, STARS_WGSL, WITHIN_WGSL};
use super::super::plan::{self, HOLES, JAW, SIZE};
use super::super::state::hull::Stroke;
use super::super::state::{REFUSES, Sky};
use super::sky::VEIL_WGSL;
use super::sparks::{self, Spark};
use super::water::sunken;
use super::{hash, unseen};
use crate::assets::{TexKind, register};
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

/// Seconds in which the part of the drawing round a place swells with light, once, when its star is back.
const SWELLS: f32 = 3.6;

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

/// Looks out of her left side: the one ball there is, put into the other place.
fn left_eyed(mut look: ShaderMaterial) -> ShaderMaterial {
    let (at, out) = body::eye(-1.0);
    look.uniforms[11] = at.extend(0.0).to_array();
    look.uniforms[12] = out.extend(0.0).to_array();
    look
}

const LOOK: Look<'static> = Look {
    stroke: (1.0, 0.5),
    bend: 0.0,
    // Its pores are laid out in her own metres, and here she is nearly four times as large.
    relief: 0.35,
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
        let moon = super::sky::MOON.normalize();
        let place = format!(
            "const EYE_AT = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_OUT = vec3<f32>({:.4}, {:.4}, {:.4});
const EYE_WIDE: f32 = {:.4};
const CORNER: f32 = {:.4};
const JAW: f32 = {JAW:.4};
const HINGE = vec3<f32>(0.0, {:.4}, {:.4});
const MOON = vec3<f32>({:.4}, {:.4}, {:.4});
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
            moon.x,
            moon.y,
            moon.z,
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
        let mut light = module(&[&opens, SKIN_WGSL, WITHIN_WGSL, GALAXY_WGSL])
            .transparent()
            .with_depth_write(false)
            .with_double_sided(true);
        for k in 0..HOLES {
            light.uniforms[1 + k] = plan::hole(k).0.extend(0.0).to_array();
        }
        let [skin, ball] = eyes_apart(&smooth_headed(whole));
        let [skin, ball] = [cut_lips(&skin), ball].map(Geometry::custom);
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
    /// `place` is where she is, and how large, `hole` her blowhole, as [`skins::BREATH_WGSL`] tells it, and `into` what
    /// [`skins::INTO_WGSL`] knows of it, with that.
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        place: Transform,
        hole: [f32; 3],
        into: &str,
    ) -> BuildResult<Self> {
        let [at, long, wide] = hole;
        let hole = format!("vec3<f32>({at:.5}, {long:.5}, {wide:.5})");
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
        // Whoever goes into the cloud beside her loses her in it.
        let lost = [
            (
                "return vec4<f32>(c, whole);",
                &*format!(
                    "{}    return vec4<f32>(mix(c, scene.fog_color.rgb, veil(far)), max(whole * ends, veil(far)));",
                    skins::BREATH_WGSL.replace("HOLE_IS", &hole)
                ),
            ),
            (
                "twinkle * own / size);",
                "twinkle * own / size * (1.0 - veil(far)));",
            ),
            (
                "return vec4<f32>(mix(sea, c, keep), 1.0);",
                "return vec4<f32>(mix(mix(sea, c, keep), scene.fog_color.rgb, veil(far)), 1.0);",
            ),
        ];
        for node in nodes {
            if let Some(shader) = scene.shader_mut(node) {
                let veiled =
                    (lost.iter()).fold(shader.wgsl.to_string(), |all, (a, b)| all.replace(a, b));
                shader.wgsl = format!("{into}{VEIL_WGSL}{veiled}").into();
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

    pub fn show(&mut self, scene: &mut Scene, time: f32, dt: f32, there: bool, clouded: f32) {
        self.phase = (self.phase + dt * 0.42) % (TAU * 100.0);
        for node in self.nodes {
            scene.set_visible(node, there);
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [1.0, self.phase, 1.0, 0.0];
                shader.uniforms[STROKE][1] = 0.22;
                shader.uniforms[4] = [time, 0.45, clouded, 0.0];
            }
        }
    }
}

/// Her, in every state she is in.
pub struct Whale {
    /// Her glass in the sea: the far side of it, then the near one.
    alive: [NodeId; 2],
    eyes: [NodeId; 2],
    /// The same by night.
    embers: [NodeId; 2],
    galaxy: NodeId,
    gullet: gullet::Gullet,
    within: NodeId,
    bones: NodeId,
    sockets: [Socket; HOLES],
    /// The drawing, in three parts: what is nearest to each place.
    lines: [NodeId; HOLES],
    stars: [NodeId; HOLES],
    /// The rims of the three places, dark and waiting.
    rims: [NodeId; HOLES],
    /// What shows between the leaves in the sea: the night, in the two places with a cup behind them.
    nights: [NodeId; 2],
    /// How far her eye has come round.
    looks: f32,
    lit: [f32; HOLES],
    /// Seconds since each part of the drawing got its light back.
    since: [f32; HOLES],
    /// How far the leaves of each place are shut, and which world it was a moment ago.
    shuts: [f32; HOLES],
    /// How far they part for a star that is held out to them in the sea.
    parts: [f32; HOLES],
    wet: bool,
    /// How much of the drawing is left.
    drawn: f32,
    then: f32,
    /// Whether it has not been shown yet.
    fresh: bool,
}

impl Whale {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let cut = Cut::new(scene, ctx)?;
        let whole = wide_eyed(whale::whole(&MAKE));
        let [glass, balls] = eyes_apart(&smooth_headed(&whole));
        let balls = Geometry::custom(balls);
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
        let skin = (skin.transparent())
            .with_depth_write(false)
            .with_double_sided(false);
        let alive = both_sides(&glass)
            .map(|side| scene.add(unseen(Geometry::custom(side), skin.clone(), "sky-whale")));
        let [galaxy, within, bones, right, left] = cut.night(scene, &whole);
        let sockets = sockets(scene, ctx)?;
        let gullet = gullet::Gullet::new(scene);

        let strokes = drawing();
        let mut ends: [Vec<LineVertexData>; HOLES] = Default::default();
        let mut count = 0;
        for stroke in &strokes {
            for pair in stroke.windows(2) {
                let k = count;
                count += 2;
                let warm = hash(k, 520);
                let color = [0.42 + 0.5 * warm, 0.62, 1.0 - 0.45 * warm, 1.0];
                let part = nearest_place((pair[0] + pair[1]) * 0.5);
                ends[part].extend(pair.iter().map(|p| LineVertexData {
                    pos: *p * SIZE,
                    color,
                }));
            }
        }
        let lines = ends.map(|ends| scene.add_lines(glowing(ends, 0.012, "constellation")));
        let all = points(&strokes);
        let stars = std::array::from_fn(|k| {
            let part: Vec<Spark> = (all.iter().copied())
                .filter(|star| nearest_place(star.at / SIZE) == k)
                .collect();
            let dots = Geometry::custom(sparks::mesh(&part));
            scene.add(unseen(dots, sparks::lit(1.0, 0.45, 0.9), "whale-stars"))
        });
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
            gullet,
            within,
            bones,
            sockets,
            lines,
            stars,
            rims,
            nights: [plan::BELLY, plan::BACK].map(|hole| night(scene, plan::hole(hole).1)),
            looks: 0.0,
            lit: [0.0; HOLES],
            since: [SWELLS; HOLES],
            shuts: [0.0; HOLES],
            parts: [0.0; HOLES],
            wet: false,
            drawn: 1.0,
            then: 0.0,
            fresh: true,
        })
    }

    pub fn show(&mut self, scene: &mut Scene, time: f32, sky: &Sky) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let crossed = std::mem::replace(&mut self.wet, sky.wet) != sky.wet;
        let berth = sky.berth();
        let galaxy = sky.show.galaxy();
        let alive = sky.alive();
        let ease = |now: &mut f32, to: f32, rate: f32| {
            *now += (to - *now) * (1.0 - (-dt * rate).exp());
        };
        let Stroke { phase, swing } = sky.stroke;
        ease(&mut self.looks, 1.0, 0.7);
        if !alive && galaxy == 0.0 {
            self.looks = 0.0;
        }
        let begins = std::mem::take(&mut self.fresh);
        for ((lit, since), there) in (self.lit.iter_mut().zip(&mut self.since)).zip(sky.bright()) {
            let to = f32::from(u8::from(there));
            if there && *lit < 0.001 && !begins {
                *since = 0.0;
            }
            *since += dt;
            ease(lit, to, 1.4);
            if !there && *lit < 0.001 {
                *lit = 0.0;
            }
            if begins {
                *lit = to;
            }
        }
        self.gullet.show(scene, time, sky);
        ease(&mut self.drawn, 1.0 - galaxy, 1.0);
        // One soft swell, and then it stays lit.
        let swells = self
            .since
            .map(|t| ((t / SWELLS).min(1.0) * PI).sin().powi(2));

        let all = [self.galaxy, self.within, self.bones];
        for node in (all.into_iter().chain(self.alive))
            .chain(self.eyes)
            .chain(self.embers)
        {
            if let Some(place) = scene.transform_mut(node) {
                (place.position, place.rotation) = (berth.at, berth.turn);
                place.scale = Vec3::splat(SIZE);
            }
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[0] = [self.looks, phase, galaxy, sky.show.gape()];
                shader.uniforms[STROKE][1] = swing;
                shader.uniforms[STROKE][2] = sky.show.bend() * SIZE;
            }
        }
        for node in self.alive.into_iter().chain(self.eyes) {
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
                shader.uniforms[1 + k][3] = lit * (1.0 + 1.3 * swells[k] * (1.0 - galaxy));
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
        for node in self.alive {
            if let Some(shader) = scene.shader_mut(node) {
                shader.uniforms[4][0] = time;
            }
        }
        for (k, socket) in self.sockets.into_iter().enumerate() {
            let bend = sky.show.bend() * SIZE;
            let (at, turn) = bowed(plan::hole(k).0, phase, swing, bend);
            let (at, turn) = (berth.at + berth.turn * at * SIZE, berth.turn * turn);
            if let Some(place) = scene.transform_mut(socket.cup) {
                (place.position, place.rotation) = (at, turn);
            }
            if let Some(night) = self.nights.get(k) {
                scene.set_visible(*night, alive && self.lit[k] < 0.5);
                if let Some(place) = scene.transform_mut(*night) {
                    (place.position, place.rotation) = (at, turn);
                }
            }
            // In the sea they are shut, for nothing of it goes in from there. A star from the wrong side
            // or in the wrong world: they shut and open once, or tremble.
            let no = (sky.refused[k] / REFUSES * PI).clamp(0.0, PI).sin().powi(2);
            let shuts = &mut self.shuts[k];
            let to = f32::from(u8::from(sky.wet && self.lit[k] < 0.5));
            *shuts += (to - *shuts).clamp(-dt / 0.6, dt / 0.6);
            if galaxy == 0.0 && crossed && sky.wet {
                *shuts = to;
            }
            // For a star they part a little, and one sees the night in there.
            let held = sky.brings().map(|(star, _)| sky.things[star].pose.position);
            let near = held.map_or(0.0, |star| {
                1.0 - ((star.distance(at) - plan::DRAWS) / 3.0).clamp(0.0, 1.0)
            });
            ease(&mut self.parts[k], near, 2.2);
            let shut = (shuts.max(no) - 0.16 * no * *shuts) * (1.0 - 0.30 * self.parts[k] * *shuts);
            socket.lean(scene, k, (at, turn), shut, self.lit[k]);
        }
        let drawn = !alive && self.drawn > 0.01;
        for node in (self.lines.into_iter()).chain(self.stars).chain(self.rims) {
            scene.set_visible(node, drawn);
            if let Some(place) = scene.transform_mut(node) {
                (place.position, place.rotation) = (berth.at, berth.turn);
            }
        }
        // With every star the drawing gets clearer.
        let all: f32 = self.lit.iter().sum();
        for (k, (lit, swell)) in self.lit.iter().zip(swells).enumerate() {
            let own = lit * (1.0 + 1.2 * swell);
            if let Some(lines) = scene.lines_mut(self.lines[k]) {
                lines.emissive = (0.08 + 0.12 * all + 0.55 * own) * self.drawn;
            }
            if let Some(shader) = scene.shader_mut(self.stars[k]) {
                shader.uniforms[0][0] = self.drawn * (0.36 + 0.20 * all + 0.62 * own);
                // The part that has its star is golden.
                shader.uniforms[1][3] = 0.62 * lit;
            }
        }
        for (k, node) in self.rims.iter().enumerate() {
            if let Some(rim) = scene.lines_mut(*node) {
                // It breathes, slowly, and is gone when it has its star.
                let waits = 0.75 + 0.35 * (time * 0.9 + k as f32 * 2.1).sin();
                rim.emissive = waits * (1.0 - self.lit[k]) * self.drawn;
            }
        }
    }
}

/// The place that `own` on her is nearest to: which part of the drawing it is of.
fn nearest_place(own: Vec3) -> usize {
    let far = |hole: &usize| plan::hole(*hole).0.distance(own);
    (0..HOLES)
        .min_by(|a, b| far(a).total_cmp(&far(b)))
        .unwrap_or(0)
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
