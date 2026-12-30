//! What is behind the three arches: a model of the room each of them leads to, three metres deep. The
//! Deep Sky is a whale of glass before a galaxy, the Cutting Room a screw of lit film, the Other Yous a
//! tiled shaft with a bathrobe on every wall.
//!
//! [`Niches::new`] is all there is to them: whoever has a better view through an arch builds it instead.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::apse::{DEEP, apse};
use super::arches;
use super::plan::{PIER, THROUGH, arch};
use super::set::Set;
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::links::whale::shape::{self, Held, Weave};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::whale::body;

/// Seconds the galaxy and the film take to go round once.
const ROUND: [f32; 2] = [76.0, 64.0];
/// Stars in the galaxy.
const STARS: usize = 3200;
/// Pictures on the film.
const FRAMES: usize = 84;

/// What moves in them.
/// Lamps behind the film that burn together, as many as the stair has steps.
const RUNS: usize = super::plan::STEPS;

pub struct Niches {
    galaxy: NodeId,
    whale: NodeId,
    film: NodeId,
    /// The lamps behind the holes of the film, from below up.
    holes: [NodeId; RUNS],
    /// Where the galaxy, the whale and the film are, and how they are turned there.
    at: [(Vec3, Quat); 3],
}

/// The frame of niche `k`: `+X` to the right of whoever looks in, `+Y` up, `-Z` into it.
fn frame(k: usize) -> Mat4 {
    let into = THROUGH[k];
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, into);
    Mat4::from_rotation_translation(turn, arch(k) + into * (PIER * 0.5 - 0.02))
}

/// The slide that goes out through niche `k`, if there is one, as that niche sees it.
pub(super) fn pipe(k: usize) -> Option<Vec<Vec3>> {
    let (_, high) = (arches::mouths().into_iter()).find(|(arch, _)| *arch == k)?;
    let into = frame(k).inverse();
    let way = arches::course(arch(k) + Vec3::Y * high, THROUGH[k]);
    Some(way.into_iter().map(|p| into.transform_point3(p)).collect())
}

/// Somebody's bathrobe, standing up by itself. Its hem is at the origin.
fn robe() -> Parts {
    let mut parts = Parts::new();
    let fold = |a: f32, y: f32| 1.0 + 0.10 * (1.0 - y / 1.5) * (a * 9.0).sin();
    // An open front, so that one sees there is nobody in it.
    let round = |r: f32| {
        move |u: f32, v: f32| {
            let y = 0.12 + v * 1.32;
            let wide = r * match y {
                y if y < 0.98 => 0.33 - 0.15 * (y / 0.98).powf(0.8),
                y => {
                    0.18 + 0.07 * ((y - 0.98) / 0.36).min(1.0)
                        - 0.13 * ((y - 1.30) / 0.14).clamp(0.0, 1.0)
                }
            };
            let gap = if y > 1.05 { 0.35 } else { 0.05 };
            let a = -FRAC_PI_2 + gap + u * (TAU - 2.0 * gap);
            let r = wide * fold(a, y);
            (
                Vec3::new(a.cos() * r, y, a.sin() * r * 0.72),
                [u * 1.4, v * 1.3],
            )
        }
    };
    parts.sheet(40, 14, |u, v| round(1.0)(1.0 - u, v));
    parts.sheet(40, 14, round(0.94));
    for side in [-1.0, 1.0] {
        // Sleeves with nothing in them: one looks a hand's breadth into the cuff.
        let arm = [
            (0.13, 1.35, 0.0, 0.060),
            (0.20, 1.31, 0.0, 0.085),
            (0.27, 1.14, -0.02, 0.080),
            (0.33, 0.93, -0.06, 0.088),
            (0.33, 0.77, -0.15, 0.108),
        ]
        .map(|(x, y, z, r): (f32, f32, f32, f32)| (Vec3::new(x * side, y, z), r));
        let along = |v: f32| {
            let v = (v * 4.0).clamp(0.0, 3.999);
            let ((a, r), (b, q)) = (arm[v as usize], arm[v as usize + 1]);
            (a.lerp(b, v.fract()), r + (q - r) * v.fract())
        };
        parts.sheet(18, 14, |u, v| {
            let (at, r) = along(v);
            let way = (along((v + 0.05).min(1.0)).0 - along((v - 0.05).max(0.0)).0)
                .normalize_or(Vec3::NEG_Y);
            let across = way.cross(Vec3::Z).normalize_or(Vec3::X);
            let a = u * TAU * side;
            // It creases at the elbow.
            let r =
                r * (1.0 + 0.07 * (v * 34.0 + 1.4 * a.sin()).sin() * (1.0 - (v - 0.6).abs() * 1.4));
            let at = at + (across * a.cos() + way.cross(across) * a.sin()) * r;
            (at, [u * 0.55, v * 0.75])
        });
        // The cuff is turned back.
        let (end, r) = along(1.0);
        let way = (end - along(0.9).0).normalize_or(Vec3::NEG_Y);
        parts.turned(
            &[
                (r - 0.004, 0.004),
                (r + 0.012, 0.0),
                (r + 0.016, -0.07),
                (r + 0.004, -0.078),
            ],
            18,
            end,
            Quat::from_rotation_arc(Vec3::Y, way),
        );
        // The collar, a roll of cloth from the neck down to the belt.
        let collar: Vec<Vec3> = [
            (0.015, 1.455, 0.085),
            (0.085, 1.44, 0.045),
            (0.108, 1.38, -0.045),
            (0.085, 1.24, -0.125),
            (0.030, 1.06, -0.140),
        ]
        .map(|(x, y, z)| Vec3::new(x * side, y, z))
        .to_vec();
        parts.bent(&collar, 0.030, 10);
        // And a pocket.
        parts.block(
            Vec3::new(0.15, 0.17, 0.016),
            0.007,
            Vec3::new(side * 0.135, 0.66, -0.158),
            Quat::from_rotation_y(side * -0.42) * Quat::from_rotation_x(0.10),
        );
    }
    // The belt, and its ends.
    parts.ring(Vec3::Y * 0.99, Vec3::Y, 0.165, 0.028);
    for side in [-0.03, 0.05] {
        parts.cuboid(
            Vec3::new(0.035, 0.34, 0.012),
            Vec3::new(side, 0.82, -0.17),
            Quat::from_rotation_z(side * 2.0),
        );
    }
    parts
}

/// The whale of the sea and of the sky, two and a half metres long and all of glass, her nose along `-Z`:
/// her body, and her eyes.
fn whale() -> (Parts, Parts) {
    let weave = Weave {
        body: (72, 52),
        over: 0.36,
        fins: (34, 9),
    };
    let held = |up: f32| Held { up, back: 0.45 };
    let small = Mat4::from_scale(Vec3::splat(2.7 / body::LENGTH));
    let (mut all, mut eyes) = (Parts::new(), Parts::new());
    for part in [
        shape::hull(&weave, &[]),
        shape::flipper(&weave, held(-0.35)),
        shape::mirrored(&shape::flipper(&weave, held(0.10))),
        shape::flukes(&weave),
        shape::back_fin(&weave),
    ] {
        all.add(&part, small);
    }
    for side in [-1.0, 1.0] {
        let (at, _) = body::eye(side);
        eyes.bead(0.022, small.transform_point3(at), Quat::IDENTITY);
    }
    (all, eyes)
}

impl Niches {
    pub fn new(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let mut greenhouse = BuildCtx {
            assets: ctx.assets,
            dir: "greenhouse",
        };
        let tiles = greenhouse
            .material(set.scene, "pooltile", 3.4)?
            .with_rim(0.0)
            .with_color_hex(0xffffff);
        // Small tiles of the blue of the night, and the curtain of a picture house.
        let night = greenhouse
            .material(set.scene, "pooltile", 1.7)?
            .with_rim(0.0)
            .with_color_hex(0x1c2a58)
            .with_roughness(0.30);
        let folds = ctx
            .assets
            .texture("cinema/curtain_albedo.jpg", TexKind::Color)?;
        let folds = register(set.scene, &folds);
        let sinks = ctx
            .assets
            .normal_from_height("cinema/curtain_height.jpg", 3.0)?;
        let sinks = register(set.scene, &sinks);
        let velvet = StandardMaterial::from_hex(0x6a4436)
            .with_albedo_map(folds)
            .with_normal_map(sinks)
            .with_roughness(0.95)
            .with_sheen(0.35, 0.5, 0xffb890)
            .with_rim(0.0);
        for (k, skin) in [night, velvet, tiles].into_iter().enumerate() {
            let mut wall = Parts::new();
            wall.add(&apse(0.0, pipe(k).as_deref()).mesh(), frame(k));
            set.lit(wall, skin, "terminus-niche", 0);
            let mut back = Parts::new();
            back.add(&apse(0.12, pipe(k).as_deref()).mesh(), frame(k));
            let stone = set.skins.ashlar;
            // It keeps the last light out of the room.
            set.put(back, stone, "terminus-apse", 0);
        }
        let place = |k: usize, at: Vec3| {
            let (_, turn, _) = frame(k).to_scale_rotation_translation();
            (frame(k).transform_point3(at), turn)
        };
        let sky = place(0, Vec3::new(0.0, 3.9, -1.75));
        let swims = place(0, Vec3::new(0.0, 3.3, -0.95));
        let reel = place(1, Vec3::new(0.0, 0.0, -1.55));
        let (galaxy, whale) = deep_sky(set, ctx)?;
        let (film, holes) = cutting_room(set, ctx)?;
        other_yous(set, ctx)?;
        Ok(Self {
            galaxy,
            whale,
            film,
            holes,
            at: [sky, swims, reel],
        })
    }

    /// `runs` is how far the lamps of the film have run up with the stair, and how much all of them are lit
    /// after that, or how bright they are while they do not.
    pub fn show(&self, scene: &mut Scene, runs: Result<(f32, f32), f32>, time: f32) {
        for (k, node) in self.holes.into_iter().enumerate() {
            let glow = runs.map_or_else(
                |rests| rests,
                |(up, all)| {
                    let from = up * RUNS as f32 - k as f32;
                    // The front of it burns brightest.
                    let lit = super::state::ease(from)
                        * (1.7 + 1.3 * (-(from - 1.0).max(0.0) * 0.7).exp());
                    0.5 + lit + 0.6 * all
                },
            );
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.material.emissive = glow;
            }
        }
        let turn = |round: f32| time / round * TAU;
        let whale = Quat::from_rotation_y(FRAC_PI_2 + 0.30 + 0.22 * (time * 0.13).sin())
            * Quat::from_rotation_x(0.10 * (time * 0.21).sin());
        let bobs = Vec3::Y * 0.16 * (time * 0.21).cos();
        let poses = [
            (
                self.galaxy,
                Vec3::ZERO,
                Quat::from_rotation_x(1.0) * Quat::from_rotation_y(turn(ROUND[0])),
            ),
            (self.whale, bobs, whale),
            (
                self.film,
                Vec3::ZERO,
                Quat::from_rotation_y(-turn(ROUND[1])),
            ),
        ];
        for ((node, off, pose), (at, frame)) in poses.into_iter().zip(self.at) {
            if let Some(place) = scene.transform_mut(node) {
                (place.position, place.rotation) = (at + off, frame * pose);
            }
        }
    }
}

/// The whale and the galaxy behind it.
fn deep_sky(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<(NodeId, NodeId)> {
    let mut star = Parts::new();
    star.turned(
        &[(0.0, -1.0), (1.0, 0.0), (0.0, 1.0)],
        6,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let white = StandardMaterial::from_hex(0xbfdcff)
        .with_emissive(2.6)
        .with_rim(0.0);
    let mut stars = InstancedMesh::new(Geometry::custom(star.mesh()), white, STARS)
        .with_name("niche-stars")
        .with_cast_shadow(false)
        .with_pickable(false)
        .with_frustum_culled(false);
    stars.refit_matrices(|k, matrix| {
        // Two arms that wind outwards, thicker in the middle, by a hash and not by chance.
        let hash = |salt: f32| {
            ((k as f32 * 12.9898 + salt).sin() * 43_758.547)
                .fract()
                .abs()
        };
        let out = hash(1.0).powf(0.75);
        let r = 0.10 + 2.05 * out;
        let arm = (k % 2) as f32 * PI;
        let strays = (hash(2.0) - 0.5) * (0.35 + 0.8 * hash(5.0) * hash(5.0)) * 1.7;
        let a = arm + 4.6 * r.sqrt() + strays;
        let y = (hash(3.0) - 0.5) * 0.34 * (1.0 - out).powi(2);
        let size = 0.0045 + 0.012 * hash(4.0).powi(6);
        *matrix = Mat4::from_scale_rotation_translation(
            Vec3::splat(size),
            Quat::IDENTITY,
            Vec3::new(a.cos() * r, y, a.sin() * r),
        );
    });
    let galaxy = set.scene.add_instanced_mesh(stars);
    let (skin, eyes) = whale();
    let hide = ctx
        .assets
        .texture("links/first_whale_albedo.jpg", TexKind::Color)?;
    let hide = register(set.scene, &hide);
    // Solid: through a clear one one would see how it is put together.
    let glass = StandardMaterial::new([0.26, 0.74, 1.0], 0.0, 0.12)
        .with_albedo_map(hide)
        .with_emissive_map(hide)
        .with_emissive(1.5)
        .with_clearcoat(1.0, 0.05)
        .with_rim(0.6);
    let whale = skin.spawn(
        set.scene,
        glass,
        "niche-whale",
        super::set::still(Vec3::ZERO),
    );
    let lines = StandardMaterial::from_hex(0xd4f6ff)
        .with_emissive(2.2)
        .with_rim(0.0);
    let eyes = eyes.spawn(
        set.scene,
        lines,
        "niche-whale-eyes",
        super::set::still(Vec3::ZERO),
    );
    set.scene.graph_mut().set_parent(eyes, Some(whale));
    for node in [whale, eyes] {
        set.shadowless(node);
    }
    Ok((galaxy, whale))
}

/// The film: a screw of pictures, each lit from behind.
fn cutting_room(
    set: &mut Set<'_>,
    ctx: &mut BuildCtx<'_>,
) -> BuildResult<(NodeId, [NodeId; RUNS])> {
    let picture = ctx.assets.texture("house/reel.jpg", TexKind::Color)?;
    let picture = register(set.scene, &picture);
    let mut lit = StandardMaterial::new([0.7, 0.6, 0.5], 0.0, 0.3)
        .with_albedo_map(picture)
        .with_emissive_map(picture)
        .with_emissive(1.15)
        .with_rim(0.0);
    lit.double_sided = true;
    let (r, rise) = (1.42, 0.125);
    let group = set.scene.add_group("niche-film", Transform::default());
    let (mut pictures, mut strip) = (Parts::new(), Parts::new());
    let on = |k: f32, y: f32, out: f32| {
        let a = k * 0.355;
        Vec3::new(
            a.cos() * (r + out),
            0.35 + k * rise * 0.92 + y,
            a.sin() * (r + out),
        )
    };
    // None of it is where the slide goes through: it ends under that and begins again over it.
    let slide = arches::mouths()[1].1;
    let clear = arches::PIPE + 0.08 + 0.28;
    let gap = |k: &usize| {
        let at = |k: usize| on(k as f32, 0.0, 0.0).y - slide;
        at(k + 1) > -clear && at(*k) < clear
    };
    let from = (0..FRAMES).find(gap).unwrap_or(FRAMES);
    let to = (from..FRAMES).find(|k| !gap(k)).unwrap_or(FRAMES);
    let shown = || (0..from).chain(to..FRAMES);
    for k in shown() {
        let (col, row) = ((k % 3) as f32, (k / 3 % 5) as f32);
        let from = k as f32;
        pictures.sheet(4, 1, |u, v| {
            let at = on(from + 0.06 + 0.88 * u, 0.19 * (2.0 * v - 1.0), 0.0);
            let uv = [(col + 0.02 + 0.96 * u) / 3.0, (row + 0.98 - 0.96 * v) / 5.0];
            (at, uv)
        });
    }
    for (from, to) in [(0, from), (to, FRAMES)] {
        let long = to - from;
        for (low, high) in [(-0.265, -0.185), (0.185, 0.265)] {
            for side in [false, true] {
                strip.sheet(long as u32 * 4, 1, |u, v| {
                    let k = from as f32 + if side { 1.0 - u } else { u } * long as f32;
                    let at = on(k, low + (high - low) * v, 0.002);
                    (at, [k / FRAMES as f32 * 80.0, v * 0.1])
                });
            }
        }
    }
    let mut holes: [Parts; RUNS] = std::array::from_fn(|_| Parts::new());
    let all = (from + FRAMES - to) * 4;
    for (n, k) in shown().flat_map(|k| k * 4..k * 4 + 4).enumerate() {
        let band = (n * RUNS / all.max(1)).min(RUNS - 1);
        for y in [-0.225, 0.225] {
            let at = on(k as f32 / 4.0 + 0.125, y, 0.004);
            let out = at.with_y(0.0).normalize_or(Vec3::X);
            holes[band].cuboid(
                Vec3::new(0.045, 0.034, 0.012),
                at,
                Quat::from_rotation_arc(Vec3::Z, out),
            );
        }
    }
    let celluloid = StandardMaterial::from_hex(0x1c120c)
        .with_roughness(0.25)
        .with_clearcoat(0.8, 0.1)
        .with_rim(0.0);
    let light = StandardMaterial::from_hex(0xffc888)
        .with_emissive(1.2)
        .with_rim(0.0);
    for (parts, skin, name) in [
        (pictures, lit, "niche-pictures"),
        (strip, celluloid, "niche-strip"),
    ] {
        let node = parts.spawn(set.scene, skin, name, super::set::still(Vec3::ZERO));
        set.shadowless(node);
        set.scene.graph_mut().set_parent(node, Some(group));
    }
    let holes = holes.map(|parts| {
        let node = parts.spawn(
            set.scene,
            light,
            "niche-holes",
            super::set::still(Vec3::ZERO),
        );
        set.shadowless(node);
        set.scene.graph_mut().set_parent(node, Some(group));
        node
    });
    Ok((group, holes))
}

/// A robe on every wall, on the floor and under the roof, each upright where it stands.
fn other_yous(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let weave = (ctx.assets).normal_from_height("house/sack_height.jpg", 2.2)?;
    let weave = register(set.scene, &weave);
    let cloth = |hex: u32| {
        let mut cloth = StandardMaterial::from_hex(hex)
            .with_normal_map(weave)
            .with_uv_scale(3.4, 3.4)
            .with_roughness(1.0)
            .with_sheen(0.15, 0.7, 0xffffff)
            .with_rim(0.0);
        cloth.double_sided = true;
        cloth
    };
    let robe = Geometry::custom(robe().mesh());
    let stands = [
        // Where its hem is, which way is up for it, which way it looks, and its colour.
        (Vec3::new(0.75, 0.0, -1.7), Vec3::Y, Vec3::Z, 0xf4f0e6),
        (Vec3::new(-2.28, 2.7, -1.0), Vec3::X, Vec3::Z, 0x982638),
        (Vec3::new(2.28, 5.4, -1.0), Vec3::NEG_X, Vec3::Z, 0xc88a20),
        (
            Vec3::new(-0.7, 6.9, -DEEP + 0.25),
            Vec3::Z,
            Vec3::Y,
            0x28509c,
        ),
        (Vec3::new(0.0, 9.45, -0.9), Vec3::NEG_Y, Vec3::Z, 0x2c7c68),
    ];
    let (mut rugs, mut lamps, mut shades) = (Parts::new(), Parts::new(), Parts::new());
    for (at, up, looks, _) in stands {
        let side = looks.cross(up);
        // Everybody has a rug and a lamp to read by.
        let turn = Quat::from_rotation_arc(Vec3::Y, up);
        let low = at + up * 0.03;
        let mut disc = Parts::new();
        super::set::plate(
            &mut disc,
            &[
                (0.0, 0.0),
                (0.62, 0.0),
                (0.65, 0.02),
                (0.62, 0.04),
                (0.0, 0.04),
            ],
            28,
            Vec3::ZERO,
        );
        rugs.add(&disc.mesh(), Mat4::from_rotation_translation(turn, low));
        let foot = low + side * 0.85 - looks * 0.1;
        lamps.turned(
            &[
                (0.0, 0.0),
                (0.17, 0.0),
                (0.15, 0.035),
                (0.02, 0.06),
                (0.016, 2.02),
                (0.028, 2.05),
                (0.0, 2.09),
            ],
            12,
            foot,
            turn,
        );
        shades.turned(&[(0.27, 1.62), (0.15, 2.0)], 18, foot, turn);
        shades.turned(&[(0.146, 2.0), (0.266, 1.62)], 18, foot, turn);
    }
    let wool = StandardMaterial::from_hex(0x7c3a52)
        .with_normal_map(weave)
        .with_uv_scale(4.2, 4.2)
        .with_roughness(0.95)
        .with_sheen(0.28, 0.65, 0xd8a8b4)
        .with_rim(0.0);
    let paper = StandardMaterial::from_hex(0xffcf94)
        .with_emissive(1.5)
        .with_rim(0.0);
    let brass = set.skins.brass;
    for (parts, skin) in [(rugs, wool), (lamps, brass), (shades, paper)] {
        let mut there = Parts::new();
        there.add(&parts.mesh(), frame(2));
        set.lit(there, skin, "niche-home", 0);
    }
    let (_, turn, _) = frame(2).to_scale_rotation_translation();
    for (at, up, looks, hex) in stands {
        let side = looks.cross(up);
        let stands = Quat::from_mat3(&relic::glam::Mat3::from_cols(side, up, -looks));
        let mesh = Mesh::new(robe.clone(), cloth(hex))
            .with_name("niche-robe")
            .with_position(frame(2).transform_point3(at))
            .with_rotation(turn * stands)
            .with_scale(Vec3::splat(1.5))
            .with_cast_shadow(false)
            .with_pickable(false);
        set.scene.add(mesh);
    }
    Ok(())
}
