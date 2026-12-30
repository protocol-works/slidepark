//! The painted sky: canvas from wall to wall with a seam in it, the moon on its wire, clouds and
//! gulls of plywood on theirs, and the beam of the lighthouse.

mod rags;
mod seam;

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::behind::{landing, relic};
use super::plan::{CLOTH, EAVES, FLOOR, HALL, HORIZON, LAMP, MOON, MOON_RADIUS, RENT, SEAM, ease};
use super::shell::Set;
use super::state::{FLIGHT, Pier, Sky, flight};
use crate::assets::TexKind;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::{Stuff, beach_ball, unshadowed};
use crate::zone::{BuildCtx, BuildResult};
use seam::{HEM, Seam};

/// How high the canvas goes.
const TOP: f32 = 9.6;
/// Where the horizon is in the picture, from its top.
const LINE: f32 = 0.775;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The place in the picture of a point of the canvas.
pub fn picture(x: f32, y: f32) -> [f32; 2] {
    let up = if y > HORIZON {
        LINE * (1.0 - (y - HORIZON) / (TOP - HORIZON))
    } else {
        LINE + (1.0 - LINE) * (HORIZON - y) / (HORIZON - FLOOR)
    };
    [(x + HALL) / (2.0 * HALL), up]
}

/// The canvas is never quite flat.
fn hangs(x: f32, y: f32) -> f32 {
    0.05 * (x * 1.9).sin() * ease(TOP, 0.0, y) + 0.03 * (x * 4.7 + y).sin()
}

/// How far to the side of its line the seam is torn at height `y`.
fn jag(y: f32) -> f32 {
    0.035 * (y * 17.0).sin() + 0.05 * (y * 7.3 + 1.0).sin() + 0.02 * (y * 41.0).sin()
}

/// A round of papier-mâché with the picture of the moon on both faces, `up` pieces from pole to pole.
pub fn moon_mesh(radius: f32, up: u16) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let round = 2 * up;
    for j in 0..=up {
        let a = f32::from(j) / f32::from(up) * std::f32::consts::PI;
        for i in 0..=round {
            let b = f32::from(i) / f32::from(round) * TAU;
            let n = v(a.sin() * b.sin(), a.cos(), a.sin() * b.cos());
            // Paste and paper: a little lumpy, and flatter than a ball.
            let lump = 1.0
                + 0.012 * (n.x * 11.0).sin() * (n.y * 9.0).cos()
                + 0.01 * (n.z * 13.0 + n.y * 7.0).sin();
            let p = v(n.x, n.y, n.z * 0.82) * (radius * lump);
            let flip = if n.z < 0.0 { -1.0 } else { 1.0 };
            // Nearly as one sees it from the front, but not drawn out along the rim.
            let off = n.z.abs().min(1.0).acos().max(0.02);
            let edge = 0.985 * (0.5 + 0.5 * off / std::f32::consts::FRAC_PI_2 / off.sin()).min(1.0);
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                n.to_array(),
                [0.5 + 0.5 * n.x * flip * edge, 0.5 - 0.5 * n.y * edge],
            ));
        }
    }
    let across = round + 1;
    for j in 0..up {
        for i in 0..round {
            let a = j * across + i;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// What of the sky moves.
#[derive(Clone, Debug)]
pub struct Heavens {
    canvas: Vec<NodeId>,
    seam: Seam,
    moon: NodeId,
    wire: NodeId,
    ball: Vec<NodeId>,
    clouds: [NodeId; 4],
    gulls: NodeId,
    storm: [NodeId; 2],
    bolt: NodeId,
    beam: NodeId,
    lamp: NodeId,
}

/// Where the clouds hang and how big they are.
const CLOUDS: [(Vec3, f32, bool); 4] = [
    (Vec3::new(-6.2, 6.9, -12.2), 1.5, false),
    (Vec3::new(-3.4, 5.9, -12.9), 1.05, true),
    (Vec3::new(5.6, 7.1, -12.4), 1.3, true),
    (Vec3::new(3.1, 7.7, -13.1), 0.95, false),
];
/// Where the gulls hang.
const GULLS: [Vec3; 5] = [
    Vec3::new(-5.0, 4.6, -5.5),
    Vec3::new(-6.2, 5.2, -2.0),
    Vec3::new(-3.6, 5.5, 1.5),
    Vec3::new(1.6, 5.9, 3.4),
    Vec3::new(7.6, 5.0, 4.6),
];

/// The skin of the moon, which has a lamp in it.
pub fn moon_skin(
    ctx: &mut BuildCtx<'_>,
    scene: &mut Scene,
    glow: f32,
) -> BuildResult<StandardMaterial> {
    let map = ctx.texture(scene, "moon_albedo.jpg", TexKind::Color)?;
    Ok(plain(0xffffff, 0.85, 0.0)
        .with_albedo_map(map)
        .with_emissive_map(map)
        .with_emissive(glow))
}

/// Hangs the sky of 1936 and what is left of it today.
pub fn build(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>, stuff: &Stuff) -> BuildResult<Heavens> {
    let map = ctx.texture(set.scene, "sky_albedo.jpg", TexKind::Color)?;
    let paint = plain(0xffffff, 0.95, 0.0)
        .with_albedo_map(map)
        .with_emissive_map(map)
        .with_emissive(0.16);

    let (left, right) = (SEAM.x - RENT.x, SEAM.x + RENT.x);
    let (low, top) = (SEAM.y - RENT.y, SEAM.y + RENT.y);
    let piece = |parts: &mut Parts, (x0, y0): (f32, f32), (x1, y1): (f32, f32), z: f32| {
        // Never across the horizon, where the picture has a kink.
        let bend = HORIZON.clamp(y0, y1);
        for (y0, y1) in [(y0, bend), (bend, y1)] {
            if y1 - y0 < 0.001 {
                continue;
            }
            let across = ((x1 - x0) * 3.0).ceil() as u32;
            let along = ((y1 - y0) * 2.0).ceil() as u32;
            parts.sheet(across, along, |a, b| {
                let (x, y) = (x0 + (x1 - x0) * a, y0 + (y1 - y0) * b);
                (v(x, y, z + hangs(x, y)), picture(x, y))
            });
        }
    };
    let mut canvas = Vec::new();
    let pieces = [
        ((-HALL, FLOOR), (left, TOP)),
        ((right, FLOOR), (HALL, TOP)),
        ((left, FLOOR), (right, low)),
        ((left, top), (right, TOP)),
    ];
    rags::build(set, ctx, pieces)?;
    for (a, b) in pieces {
        let mut parts = Parts::new();
        piece(&mut parts, a, b, CLOTH);
        if a == (left, top) {
            // It is hemmed over the two sides of the seam.
            parts.sheet(12, 1, |a, b| {
                let (x, y) = (left + (right - left) * a, top - HEM * (1.0 - b));
                (
                    v(x, y, CLOTH + hangs(x, y) + 0.014 * (1.0 - b)),
                    picture(x, y),
                )
            });
        }
        let node = set.trim(parts, paint, "film-sky");
        unshadowed(set.scene, node);
        canvas.push(node);
    }
    let seam = seam::build(set, paint);

    let skin = moon_skin(ctx, set.scene, 0.78)?;
    let moon = set.scene.add(
        Mesh::new(Geometry::custom(moon_mesh(MOON_RADIUS, 72)), skin)
            .with_name("moon")
            .with_position(MOON)
            .with_cast_shadow(false),
    );
    let mut wire = Parts::new();
    wire.rod(
        Vec3::Y * MOON_RADIUS * 0.98,
        v(0.0, EAVES - MOON.y, 0.0),
        0.007,
        6,
    )
    .ring(Vec3::Y * (MOON_RADIUS + 0.03), Vec3::Z, 0.035, 0.008);
    let wire = wire.spawn(
        set.scene,
        set.skins.iron,
        "moon-wire",
        Pose3::new(MOON, Quat::IDENTITY),
    );
    set.loose.extend([moon, wire]);
    // The same thing as a beach ball, for whoever swaps them.
    let ball = beach_ball(
        set.scene,
        stuff,
        [0xc4341f, 0x2f6f8f],
        Pose3::new(MOON, Quat::IDENTITY),
    )
    .parts;
    set.loose.extend(ball.iter().copied());

    let clouds = CLOUDS.map(|(at, size, flip)| {
        let mut parts = Parts::new();
        cloud(&mut parts, size, flip);
        parts
            .rod(
                v(-size * 0.5, 0.2, 0.0),
                v(-size * 0.5, EAVES - at.y, 0.0),
                0.006,
                5,
            )
            .rod(
                v(size * 0.5, 0.2, 0.0),
                v(size * 0.5, EAVES - at.y, 0.0),
                0.006,
                5,
            );
        let pale = set
            .skins
            .canvas
            .with_color_hex(0xdfe3ea)
            .with_double_sided(true);
        let node = parts.spawn(
            set.scene,
            pale,
            "film-cloud",
            Pose3::new(at, Quat::IDENTITY),
        );
        set.loose.push(node);
        node
    });
    let gulls = {
        let mut parts = Parts::new();
        gull(&mut parts);
        // Up between the rafters, for the lowest of them.
        parts.rod(Vec3::Y * 0.05, Vec3::Y * (EAVES - GULLS[0].y), 0.004, 5);
        let white = set.skins.ply.with_color_hex(0xf1efe8);
        let mut all = InstancedMesh::from_matrices(
            Geometry::custom(parts.mesh()),
            white,
            GULLS.iter().map(|at| Mat4::from_translation(*at)),
        );
        all.name = "film-gull".into();
        set.scene.add_instanced_mesh(all)
    };
    let bolt = {
        let mut parts = Parts::new();
        let line = [
            (0.0, 0.0),
            (-0.34, -0.7),
            (-0.02, -0.62),
            (-0.3, -1.35),
            (0.05, -1.22),
            (-0.16, -2.0),
        ];
        for (k, pair) in line.windows(2).enumerate() {
            let (a, b) = (v(pair[0].0, pair[0].1, 0.0), v(pair[1].0, pair[1].1, 0.0));
            let wide = 0.17 - 0.026 * k as f32;
            let turn = Quat::from_rotation_arc(Vec3::NEG_Y, (b - a).normalize_or(Vec3::NEG_Y));
            parts.cuboid(
                v(wide, (b - a).length() + wide * 0.5, 0.02),
                (a + b) * 0.5,
                turn,
            );
        }
        parts.rod(Vec3::ZERO, Vec3::Y * 4.0, 0.005, 5);
        let skin = plain(0xf4f1e2, 0.6, 0.0).with_emissive(0.7);
        let node = parts.spawn(set.scene, skin, "bolt", Pose3::new(BOLT, Quat::IDENTITY));
        set.loose.push(node);
        node
    };
    // The storm: a cloud the colour of slate, twice as big as the others.
    let storm = {
        let mut parts = Parts::new();
        cloud(&mut parts, 2.1, true);
        // Its edge, where the moon catches it, is a second one a little larger behind it.
        for x in [-1.1_f32, 1.0] {
            parts.rod(v(x, 0.3, 0.0), v(x, 3.4, 0.0), 0.007, 5);
        }
        let ply = set.skins.canvas.with_double_sided(true);
        let at = Pose3::new(STORM, Quat::IDENTITY);
        let node = parts.spawn(set.scene, ply.with_color_hex(0x24272d), "film-cloud", at);
        let mut edge = Parts::new();
        cloud(&mut edge, 2.25, true);
        let rim = edge.spawn(set.scene, ply.with_color_hex(0xd4d8dc), "film-cloud", at);
        set.loose.extend([node, rim]);
        [node, rim]
    };
    let (beam, lamp) = light(set.scene);
    Ok(Heavens {
        canvas,
        seam,
        moon,
        wire,
        ball,
        clouds,
        gulls,
        storm,
        bolt,
        beam,
        lamp,
    })
}

/// Where the storm cloud and the bolt hang when they are down.
const STORM: Vec3 = Vec3::new(-3.7, 5.75, -9.7);
const BOLT: Vec3 = Vec3::new(-3.9, 5.75, -9.78);

/// A cloud sawn out of ply: a flat foot and four humps.
pub fn cloud(parts: &mut Parts, size: f32, flip: bool) {
    let turn = if flip { -1.0 } else { 1.0 };
    for side in [-1.0_f32, 1.0] {
        parts.sheet(40, 1, |a, b| {
            let x = (a - 0.5) * 2.0;
            let hump = |at: f32, r: f32, h: f32| {
                let d = (x * turn - at) / r;
                h * (1.0 - d * d).max(0.0).sqrt()
            };
            let y = hump(-0.62, 0.36, 0.28)
                .max(hump(-0.15, 0.42, 0.5))
                .max(hump(0.35, 0.36, 0.38))
                .max(hump(0.74, 0.26, 0.2));
            let x = x * size * side;
            (
                v(x, (y * b - 0.05 * (1.0 - b)) * size, side * 0.012),
                [x * 0.7, y * b * 0.7],
            )
        });
    }
}

/// A gull sawn out of ply: a body and two wings.
fn gull(parts: &mut Parts) {
    parts.egg(v(0.05, 0.045, 0.19), Vec3::ZERO, Quat::IDENTITY);
    parts.cone(v(0.0, 0.0, -0.17), v(0.0, -0.01, -0.25), 0.02, 0.004, 8);
    parts.cuboid(v(0.13, 0.008, 0.1), v(0.0, 0.0, 0.2), Quat::IDENTITY);
    for side in [-1.0_f32, 1.0] {
        let inner = Quat::from_rotation_z(side * 0.42);
        parts.cuboid(v(0.3, 0.012, 0.14), v(side * 0.15, 0.06, -0.02), inner);
        let outer = Quat::from_rotation_z(side * -0.12) * Quat::from_rotation_y(side * 0.32);
        parts.cuboid(v(0.34, 0.01, 0.1), v(side * 0.43, 0.105, 0.03), outer);
    }
}

const BEAM_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let k = in.uv.x;
    let to_eye = normalize(scene.camera_pos.xyz - in.world_pos);
    let edge = abs(dot(normalize(in.world_normal), to_eye));
    let near = smoothstep(0.6, 2.2, length(scene.camera_pos.xyz - in.world_pos));
    let dust = 0.8 + 0.2 * sin(in.world_pos.x * 3.0 + scene.time.x * 0.4) * sin(in.world_pos.y * 4.0 - scene.time.x * 0.3);
    let glow = pow(edge, 1.7) * (0.12 + 0.6 * pow(1.0 - k, 1.6)) * smoothstep(1.0, 0.86, k) * dust * near;
    return vec4<f32>(vec3<f32>(1.0, 0.95, 0.84) * glow * model.custom[0].x, 1.0);
}
"#;

/// The beam, a cone along `-Z` one metre long and as wide at its far end, and the lamp itself.
fn light(scene: &mut Scene) -> (NodeId, NodeId) {
    let mut cone = Parts::new();
    cone.sheet(40, 12, |a, b| {
        let turn = a * TAU;
        let r = 0.13 + 0.87 * b;
        (v(turn.cos() * r, turn.sin() * r, -b), [b, a])
    });
    let shader = ShaderMaterial::from_fragment(BEAM_WGSL)
        .with_uniform(0, [0.0, 0.0, 0.0, 0.0])
        .additive()
        .with_double_sided(true);
    let beam = scene.add(
        Mesh::new(Geometry::custom(cone.mesh()), plain(0xffffff, 1.0, 0.0))
            .with_shader(shader)
            .with_name("beam")
            .with_position(LAMP)
            .with_cast_shadow(false)
            .with_receive_shadow(false),
    );
    // Stepped dioptric Fresnel lens profile.
    let mut lamp = Parts::new();
    lamp.turned(
        &[
            (0.001, -0.44),
            (0.18, -0.42),
            (0.24, -0.34),
            (0.21, -0.31),
            (0.29, -0.22),
            (0.26, -0.18),
            (0.34, -0.07),
            (0.34, 0.07),
            (0.26, 0.18),
            (0.29, 0.22),
            (0.21, 0.31),
            (0.24, 0.34),
            (0.18, 0.42),
            (0.001, 0.44),
        ],
        32,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let lamp = lamp.spawn(
        scene,
        plain(0xb79d66, 0.4, 0.0).with_emissive(0.0),
        "lamp",
        Pose3::new(LAMP, Quat::IDENTITY),
    );
    (beam, unshadowed(scene, lamp))
}

impl Heavens {
    /// Everything a bake leaves alone.
    pub fn loose(&self) -> [NodeId; 2] {
        [self.beam, self.lamp]
    }

    /// Puts everything where it is now. `film` is whether 1936 is on show.
    pub fn draw(&self, scene: &mut Scene, pier: &Pier, film: bool) {
        let mut put = |node: NodeId, shown: bool, at: Vec3, turn: Quat, scale: Vec3| {
            if let Some(mut node) = scene.node_mut_by_id(node) {
                node.set_visible(shown);
                node.set_position(at);
                node.set_rotation(turn);
                node.set_scale(scale);
            }
        };
        let t = pier.time;
        let blow = pier.wind.blows;
        // The moon sways when it thunders for the third time, and a little always.
        let shaken = if pier.thunder.times >= 3 {
            pier.thunder.since.map_or(0.0, |t| (-t * 0.5).exp())
        } else {
            0.0
        };
        let sway = Quat::from_rotation_z(
            0.012 * (t * 0.7).sin() + 0.10 * blow + 0.13 * shaken * (t * 2.6).sin(),
        );
        let hung = v(MOON.x, EAVES, MOON.z);
        let hang = hung + sway * (MOON - hung);
        let (moon, at, size) = match pier.sky {
            Sky::Struck(from, t) => {
                let k = t / FLIGHT;
                (
                    true,
                    flight(from, k),
                    (0.2 + 0.7 * ease(0.0, 0.9, k)) / MOON_RADIUS,
                )
            }
            _ => (!pier.swapped && !pier.through(), hang, 1.0),
        };
        // Once it has gone through the sky it lies in its crate, in either year.
        let (moon, at, turn, size) = match pier.fell {
            Some((from, t)) if film => {
                let (at, turn, size) = landing(from, t);
                let turn = Quat::from_rotation_z(turn) * Quat::from_rotation_x(0.35);
                (true, at, turn, Vec3::splat(size / MOON_RADIUS))
            }
            Some(_) => relic(pier).map_or((false, at, sway, Vec3::ONE), |(at, turn, size)| {
                (true, at, turn, size / MOON_RADIUS)
            }),
            None => (film && moon, at, sway, Vec3::splat(size)),
        };
        put(self.moon, moon, at, turn, size);
        put(self.wire, film, hang, sway, Vec3::ONE);
        let ball = pier.swapped || pier.through();
        for part in &self.ball {
            put(
                *part,
                film && ball,
                hang,
                sway * Quat::from_rotation_y(0.4),
                Vec3::splat(MOON_RADIUS / 0.2),
            );
        }
        for (index, cloud) in self.clouds.into_iter().enumerate() {
            let home = CLOUDS[index].0;
            let n = index as f32;
            let lean =
                0.35 * blow + 0.015 * (t * 0.5 + n).sin() + 0.05 * blow * (t * 2.3 + n * 2.0).sin();
            let long = EAVES - home.y;
            let at = home + v(lean.sin() * long, long * (1.0 - lean.cos()), 0.0);
            put(
                cloud,
                film,
                at,
                Quat::from_rotation_z(lean * 0.3),
                Vec3::ONE,
            );
        }
        let low = pier.thunder.low;
        for (part, back) in self.storm.into_iter().zip([0.0, 0.05]) {
            put(
                part,
                film && low > 0.0,
                STORM + v(0.0, 3.3 * (1.0 - low) - 0.6 * back, -back),
                Quat::from_rotation_z(0.05 * (t * 2.1).sin() + 0.2 * blow),
                Vec3::ONE,
            );
        }
        let down = pier.thunder.bolt();
        put(
            self.bolt,
            film && down > 0.0,
            BOLT + Vec3::Y * (3.4 * (1.0 - down)),
            Quat::IDENTITY,
            Vec3::splat(1.45),
        );

        let to = pier.aim - LAMP;
        let long = to.length().max(0.5);
        let way = Quat::from_rotation_arc(Vec3::NEG_Z, to / long);
        let wide = 0.95;
        let bright = pier.light();
        put(
            self.beam,
            film && bright > 0.01,
            LAMP,
            way,
            v(wide, wide, long),
        );
        let gull = |index: usize| {
            let home = GULLS[index % GULLS.len()];
            let n = index as f32;
            let long = EAVES - home.y;
            let lean =
                0.62 * blow + 0.06 * (t * 0.8 + n * 1.3).sin() + 0.08 * blow * (t * 3.1 + n).sin();
            let back = 0.05 * (t * 0.6 + n * 2.1).cos();
            let at = home + v(lean.sin() * long, long * (1.0 - lean.cos()), back * long);
            // They turn their beaks into the wind.
            let turn = Quat::from_rotation_z(lean)
                * Quat::from_rotation_y(
                    0.5 + n * 0.8 + (1.57 - 0.5 - n * 0.8) * ease(0.1, 0.6, blow),
                );
            Mat4::from_rotation_translation(turn, at)
        };
        scene.set_visible(self.gulls, film);
        if let Some(mesh) = scene.instanced_mesh_mut(self.gulls) {
            mesh.update_matrices(|index, matrix| *matrix = gull(index));
        }
        if let Some(shader) = scene.shader_mut(self.beam) {
            shader.uniforms[0] = [bright, 0.0, 0.0, 0.0];
        }
        let flick =
            pier.flicker * (0.35 + 0.65 * (t * 21.0).sin().max(0.0) * (t * 6.7).sin().abs());
        let burns = if film {
            7.0 * bright + 2.4 * flick
        } else {
            0.0
        };
        self.shine(scene, self.lamp, burns);
        // It is only paper, seen from behind.
        let paper = pier.fell.map_or(0.0, |(_, t)| ease(0.0, 1.2, t));
        let moon = if film { 0.78 - 0.65 * paper } else { 0.0 };
        self.shine(scene, self.moon, moon);
        self.seam.draw(scene, pier, film);
        let glow = 0.16 + 1.5 * pier.thunder.glow();
        for node in self.canvas.iter().chain(&self.seam.faces()) {
            self.shine(scene, *node, glow);
        }
    }

    fn shine(&self, scene: &mut Scene, node: NodeId, by: f32) {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.material.emissive = by;
        }
    }
}
