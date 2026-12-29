//! The water of the bathhouse: the ball in the middle of the room, what falls into it from four sides, each its own
//! way, the pool of the blue one, and the film on the floor one stands on.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::Works;
use super::mats::Mats;
use super::row::REACH;
use crate::interact::kit::{Parts, plain};
use crate::zones::yous::plan::{BALL, HALF, IRIS, ISLAND, JET, MOAT, SHAFT, SURFACE, Side};
use crate::zones::yous::state::Yous;

/// How far one sees in it, and how far off what is seen through it seems: far enough that the room stands on its
/// head.
const CLEAR: f32 = 9.0;
const BENDS: f32 = 9.0;
/// The same for whoever is in it, over so many metres before its skin. What the skin shows of the room is the picture
/// of it, taken from so far behind the skin: from inside, anything nearer than the skin would be in it once more.
const BENDS_WITHIN: f32 = 0.25;
const NEAR: f32 = 0.6;
/// How far its swells reach, as a share of its radius.
const SKIN: f32 = 1.05;
/// How much slower light is in it.
pub const INDEX: f32 = 1.33;
/// How fast what falls falls, in metres a second.
const FALLS: f32 = 3.6;
/// Metres of a fall that one repeat of its strands covers.
const STRAND: f32 = 3.4;

/// One of the falls: a tube of strands, and what is slower inside it.
struct Fall {
    nodes: [NodeId; 2],
}

pub struct Waters {
    ball: NodeId,
    falls: [Fall; 4],
    stream: Fall,
    strands: [StandardMaterial; 2],
    pool: [NodeId; 4],
    film: NodeId,
    duck: NodeId,
}

/// How large the duck is that goes round in the pool, and in how many seconds.
const DUCK: f32 = 2.6;
const ROUND_IN: f32 = 95.0;

/// Somebody's bath duck: who sees it swim knows that there is water. Returns the node its beak and eyes go with.
fn duck(works: &mut Works<'_>) -> NodeId {
    let mut egg = |on: Option<NodeId>, hex: u32, eggs: &[([f32; 3], [f32; 3], f32)]| {
        let mut parts = Parts::new();
        for (half, at, tilt) in eggs {
            parts.add(
                &sphere_mesh(1.0, 10, 16),
                Mat4::from_scale_rotation_translation(
                    Vec3::from_array(*half) * DUCK,
                    Quat::from_rotation_x(*tilt),
                    Vec3::from_array(*at) * DUCK,
                ),
            );
        }
        let rubber = plain(hex, 0.3, 0.0).with_clearcoat(0.5, 0.15);
        let on = on.unwrap_or(works.room);
        works.mover_on(on, parts.mesh(), rubber, "yous-duck")
    };
    let body = egg(
        None,
        0xff_c8_1e,
        &[
            ([0.037, 0.030, 0.050], [0.0, 0.006, 0.0], 0.0),
            ([0.026, 0.025, 0.026], [0.0, 0.054, -0.024], 0.0),
            ([0.019, 0.013, 0.028], [0.0, 0.026, 0.044], 0.7),
        ],
    );
    egg(
        Some(body),
        0xe8_5a_1c,
        &[([0.013, 0.005, 0.017], [0.0, 0.049, -0.050], 0.0)],
    );
    egg(
        Some(body),
        0x14_16_1a,
        &[
            ([0.0035, 0.0045, 0.003], [0.013, 0.060, -0.0445], 0.0),
            ([0.0035, 0.0045, 0.003], [-0.013, 0.060, -0.0445], 0.0),
        ],
    );
    body
}

/// The ball at rest is nearly round: long, low swells go round it.
pub fn swells(way: Vec3) -> f32 {
    let wave = |axis: Vec3, long: f32, phase: f32| (way.dot(axis) * long + phase).sin();
    1.0 + 0.016 * wave(Vec3::new(0.7, 0.5, -0.4), 3.4, 0.3)
        + 0.012 * wave(Vec3::new(-0.3, 0.9, 0.5), 5.2, 1.7)
        + 0.007 * wave(Vec3::new(0.6, -0.2, 0.9), 8.6, 4.1)
}

fn ball_mesh() -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let (stacks, slices) = (56_u16, 96_u16);
    let at = |v: f32, u: f32| {
        let (s, c) = (v * PI).sin_cos();
        let (x, z) = (u * TAU).sin_cos();
        let way = Vec3::new(x * s, c, z * s);
        way * swells(way) * BALL
    };
    for j in 0..=stacks {
        for i in 0..=slices {
            let (v, u) = (
                f32::from(j) / f32::from(stacks),
                f32::from(i) / f32::from(slices),
            );
            let p = at(v, u);
            let e = 0.004;
            let inner = v.clamp(0.01, 0.99);
            let dv = at(inner + e, u) - at(inner - e, u);
            let du = at(inner, u + e) - at(inner, u - e);
            let normal = dv.cross(du).normalize_or(p.normalize_or(Vec3::Y));
            let normal = if normal.dot(p) < 0.0 { -normal } else { normal };
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                normal.to_array(),
                [u * 8.0, v * 4.0],
            ));
        }
    }
    for j in 0..stacks {
        for i in 0..slices {
            let a = j * (slices + 1) + i;
            let (b, c, d) = (a + 1, a + slices + 1, a + slices + 2);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// A tube of falling water from the origin along `Y`, `long` metres. It draws together as it gets faster.
fn tube(long: f32, from: f32, to: f32, rounds: f32) -> MeshData {
    let mut parts = Parts::new();
    parts.sheet(28, 14, |u, v| {
        let a = -u * TAU;
        // Where it has got to after the same times, not after the same ways.
        let r = from + (to - from) * v.sqrt() + ((1.0 - v) * 9.0 + a * 3.0).sin() * 0.02;
        (
            Vec3::new(r * a.cos(), long * v, r * a.sin()),
            [u * rounds, long * v / STRAND],
        )
    });
    parts.mesh()
}

impl Fall {
    /// One that comes out at `at` and falls along `way` for `long` metres, as wide as `wide` at both ends.
    fn new(
        works: &mut Works<'_>,
        strands: &[StandardMaterial; 2],
        at: Vec3,
        way: Vec3,
        long: f32,
        wide: (f32, f32),
    ) -> Self {
        let turn = Quat::from_rotation_arc(Vec3::Y, way);
        let mut one = |share: f32, rounds: f32, strand: StandardMaterial| {
            let mesh = tube(long, wide.0 * share, wide.1 * share, rounds);
            let node = works.mover(mesh, strand, "yous-fall");
            super::put(works.scene, node, at, turn);
            if let Some(mesh) = works.scene.mesh_mut(node) {
                mesh.cast_shadow = false;
            }
            node
        };
        Self {
            nodes: [one(1.0, 3.0, strands[0]), one(0.72, 2.0, strands[1])],
        }
    }

    fn show(&self, scene: &mut Scene, strands: &[StandardMaterial; 2], gone: f32, there: bool) {
        for (k, node) in self.nodes.iter().enumerate() {
            scene.set_visible(*node, there);
            if !there {
                continue;
            }
            let k_ = k as f32;
            // The inner one is slower, so that they never go by as one picture.
            let along = gone * (1.0 - 0.27 * k_) / STRAND;
            if let Some(mut node) = scene.node_mut_by_id(*node) {
                node.set_material(strands[k].with_uv_offset(0.37 * k_, -along.fract()));
            }
        }
    }
}

impl Waters {
    pub fn new(works: &mut Works<'_>, m: &Mats) -> Self {
        let clear = StandardMaterial::new([1.0; 3], 0.0, 0.0)
            .with_transmission(1.0, INDEX)
            .with_thickness(BENDS)
            .with_attenuation(0xc8_f2_f4, BENDS * CLEAR / (2.0 * BALL))
            .with_rim(0.0)
            .with_double_sided(true);
        let ball = works.mover(ball_mesh(), clear, "yous-ball");
        let strand = |opacity: f32| {
            plain(0xe6_f8_fb, 0.12, 0.0)
                .with_albedo_map(m.strands)
                .with_opacity(opacity)
                .with_blend_mode(BlendMode::Alpha)
                .with_double_sided(true)
                .with_rim(0.0)
        };
        let strands = [strand(0.85), strand(0.6)];
        let long = HALF.y - BALL + 0.35;
        let blue = Side::Blue.down();
        let falls = [
            // For the blue one it falls out of the floor of the pink one, for the pink one out of the iris, for the green
            // one out of the wall with the sky behind it. What rises from the green floor falls for nobody.
            (Vec3::NEG_Y * HALF.y, blue, JET, 0.9),
            (Vec3::NEG_X * HALF.x, Vec3::X, JET, 0.9),
            (Vec3::X * (HALF.x - 0.1), Vec3::NEG_X, 0.56, 0.42),
            (Vec3::Y * HALF.y, Vec3::NEG_Y, 0.5, 0.36),
        ]
        .map(|(at, way, from, to)| Fall::new(works, &strands, at, way, long, (from, to)));
        let stream = Fall::new(
            works,
            &strands,
            blue * (BALL - 0.35),
            blue,
            HALF.y + SHAFT - BALL,
            (1.0, IRIS * 0.86),
        );
        // Four strips of water round the island: the iris is not to be under water.
        let (mid, wide) = ((MOAT + ISLAND) * 0.5, MOAT - ISLAND);
        let pool = [
            (0.0, mid, MOAT * 2.0, wide),
            (0.0, -mid, MOAT * 2.0, wide),
            (mid, 0.0, wide, ISLAND * 2.0),
            (-mid, 0.0, wide, ISLAND * 2.0),
        ]
        .map(|(x, z, w, d)| {
            works.scene.add_water_to(
                works.room,
                Water::new(w, d)
                    .with_name("yous-moat")
                    .with_transform(
                        Transform::from_translation(Side::Blue.lies(x, -SURFACE, z))
                            .with_rotation(Side::Blue.turn().inverse()),
                    )
                    .with_surface(
                        WaterSurface::lake()
                            .with_layer(
                                0,
                                WaveLayer::new(Vec2::new(1.0, 0.4), 2.1, 0.14).with_strength(0.55),
                            )
                            .with_layer(
                                1,
                                WaveLayer::new(Vec2::new(-0.5, 1.0), 0.8, 0.11).with_strength(0.42),
                            )
                            .with_distortion(0.6)
                            .with_colors_hex(0x6a_dc_d2, 0x07_6a_7c)
                            .with_clarity(2.0)
                            .with_shore_softness(0.0)
                            .with_reflectivity(0.05)
                            .with_roughness(0.05)
                            .with_caustics(0.55),
                    ),
            )
        });
        let duck = duck(works);
        // On the floor one stands on: thinner than a slipper's sole, and it shows the whole room.
        let film = works.scene.add_water(
            Water::new(HALF.x * 2.0, HALF.z * 2.0)
                .with_name("yous-film")
                .with_position(Vec3::Y * 0.004)
                .with_surface(
                    WaterSurface::lake()
                        .with_layer(
                            0,
                            WaveLayer::new(Vec2::new(1.0, 0.3), 1.9, 0.05).with_strength(0.10),
                        )
                        .with_layer(
                            1,
                            WaveLayer::new(Vec2::new(-0.4, 1.0), 0.8, 0.04).with_strength(0.07),
                        )
                        .with_distortion(0.35)
                        .with_colors_hex(0xe8_f6_f4, 0x5a_90_98)
                        .with_clarity(6.0)
                        .with_shore_softness(0.0)
                        .with_reflectivity(0.03)
                        .with_roughness(0.05)
                        .with_planar_reflection(true)
                        .with_resolution_scale(0.5)
                        .with_max_draw_distance(REACH)
                        // All but still: the joints of the tiles under it flicker otherwise.
                        .with_taa_reactivity(0.0),
                ),
        );
        Self {
            ball,
            falls,
            stream,
            strands,
            pool,
            film,
            duck,
        }
    }

    /// How it all stands at `time`.
    pub fn show(&self, scene: &mut Scene, time: f32, yous: &Yous) {
        let (side, open) = (yous.side, yous.open());
        let off = ((yous.eye.length() - BALL * SKIN) / NEAR).clamp(0.0, 1.0);
        let bends = BENDS_WITHIN + (BENDS - BENDS_WITHIN) * off * off * (3.0 - 2.0 * off);
        if let Some(water) = scene.material_mut(self.ball) {
            water.thickness = bends;
            // As clear as ever.
            water.attenuation_distance = bends * CLEAR / (2.0 * BALL);
        }
        let slow = Quat::from_rotation_y(time * 0.050)
            * Quat::from_axis_angle(Vec3::new(0.6, 0.2, -0.7).normalize(), time * 0.083);
        let breathes = |k: f32| 1.0 + 0.012 * (time * 0.61 + k * 2.1).sin();
        if let Some(node) = scene.graph_mut().transform_mut(self.ball) {
            node.rotation = slow;
            node.scale = Vec3::new(breathes(0.0), breathes(1.0), breathes(2.0));
        }
        for (k, fall) in self.falls.iter().enumerate() {
            let gone = time * FALLS + k as f32 * 1.3;
            // What fell out of the iris goes back up through it in the end.
            fall.show(scene, &self.strands, gone, k != 3 || !open);
        }
        self.stream
            .show(scene, &self.strands, time * FALLS * 1.6, open);
        // Round the island, and a little round itself.
        let round = time * TAU / ROUND_IN;
        let bobs = 0.008 * (time * 1.9).sin();
        super::put(
            scene,
            self.duck,
            Side::Blue.lies(5.2 * round.cos(), bobs - SURFACE, 5.2 * round.sin()),
            Side::Blue.turn().inverse()
                * Quat::from_rotation_y(PI - round + 0.5 * (time * 0.21).sin())
                * Quat::from_rotation_z(0.06 * (time * 1.3).sin()),
        );
        let floor = side.middle() - Vec3::Y * HALF.y;
        super::put(scene, self.film, floor + Vec3::Y * 0.004, Quat::IDENTITY);
        scene.set_visible(self.film, side != Side::Blue);
        for pool in self.pool {
            if let Some(water) = scene.water_mut(pool) {
                water.surface.planar_reflection = false;
            }
        }
    }
}
