//! What is behind the three arches: a model of the room each of them leads to, three metres deep. The
//! Deep Sky is a whale of glass before a galaxy, the Cutting Room a screw of lit film, the Other Yous a
//! tiled shaft with a bathrobe on every wall.
//!
//! [`Niches::new`] is all there is to them: whoever has a better view through an arch builds it instead.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::plan::{OPENING, PIER, SPRING, THROUGH, arch};
use super::set::Set;
use crate::assets::{TexKind, register};
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};

/// How deep and how wide they are.
const DEEP: f32 = 3.3;
const WIDE: f32 = OPENING + 0.45;
/// Seconds the galaxy and the film take to go round once.
const ROUND: [f32; 2] = [76.0, 64.0];
/// Stars in the galaxy.
const STARS: usize = 2600;
/// Pictures on the film.
const FRAMES: usize = 84;

/// What moves in them.
pub struct Niches {
    galaxy: NodeId,
    whale: NodeId,
    film: NodeId,
    /// Where the galaxy, the whale and the film are, and how they are turned there.
    at: [(Vec3, Quat); 3],
}

/// The frame of niche `k`: `+X` to the right of whoever looks in, `+Y` up, `-Z` into it.
fn frame(k: usize) -> Mat4 {
    let into = THROUGH[k];
    let turn = Quat::from_rotation_arc(Vec3::NEG_Z, into);
    Mat4::from_rotation_translation(turn, arch(k) + into * (PIER * 0.5 - 0.02))
}

/// The wall of a niche: round at the back, with half a dome over it. It is seen from within only, and
/// `out` metres larger from without.
fn apse(out: f32) -> Parts {
    let top = SPRING - 0.1;
    let mut parts = Parts::new();
    let on =
        |a: f32, r: f32| Vec3::new(a.sin() * (WIDE + out) * r, 0.0, -a.cos() * (DEEP + out) * r);
    let turned = |u: f32| {
        let u = if out > 0.0 { 1.0 - u } else { u };
        (u - 0.5) * PI
    };
    parts.sheet(28, 1, |u, v| {
        let at = on(turned(u), 1.0) + Vec3::Y * v * top;
        (at, [u * 8.0, v * top])
    });
    parts.sheet(28, 9, |u, v| {
        let up = v * FRAC_PI_2;
        let at = on(turned(u), up.cos()) + Vec3::Y * (top + up.sin() * (WIDE + out));
        (at, [u * 8.0, top + v * 3.4])
    });
    let floor = |u: f32, v: f32| {
        let u = (u - 0.5) * PI;
        on(u, v) + Vec3::Y * 0.012
    };
    if out <= 0.0 {
        parts.sheet(20, 3, |u, v| {
            let at = floor(1.0 - u, v);
            (at, [at.x, at.z])
        });
    }
    parts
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
        let arm = [
            (0.17, 1.33, 0.0),
            (0.27, 1.12, -0.02),
            (0.33, 0.92, -0.06),
            (0.32, 0.76, -0.15),
        ]
        .map(|(x, y, z)| Vec3::new(x * side, y, z));
        for (pair, r) in arm
            .windows(2)
            .zip([(0.075, 0.08), (0.08, 0.09), (0.09, 0.105)])
        {
            parts.cone(pair[0], pair[1], r.0, r.1, 14);
        }
        parts.egg(Vec3::new(0.085, 0.07, 0.085), arm[0], Quat::IDENTITY);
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

/// A whale two and a half metres long, its nose along `-Z`.
fn whale() -> (Parts, Parts) {
    let (mut body, mut ribs) = (Parts::new(), Parts::new());
    // How thick it is, from the nose to the root of the tail, and how high its middle is there.
    let thick =
        |v: f32| 0.46 * (v * PI * 0.93 + 0.06).sin().max(0.0).powf(0.62) * (1.0 - 0.72 * v * v);
    let spine = |v: f32| Vec3::new(0.0, 0.16 * (v * 2.4).sin() + 0.24 * v * v, -1.2 + 2.3 * v);
    body.sheet(26, 30, |u, v| {
        let a = -u * TAU;
        let r = thick(v) + 0.012;
        // Flat below, with a chin.
        let y = a.sin() * r * if a.sin() < 0.0 { 0.78 } else { 0.92 };
        (
            spine(v) + Vec3::new(a.cos() * r, y, 0.0),
            [u * 2.0, v * 3.0],
        )
    });
    for side in [-1.0, 1.0] {
        let tail = spine(1.0);
        body.sheet(6, 3, |u, v| {
            let out = u * 0.62;
            let sweep = 0.36 * u * u;
            let deep = 0.30 * (1.0 - u * 0.86) * (v - 0.35);
            let at = tail + Vec3::new(side * out, 0.10 * u * u, sweep + deep - 0.05);
            (at, [u, v])
        });
        body.sheet(5, 3, |u, v| {
            let root = spine(0.30) + Vec3::new(side * 0.34, -0.20, 0.0);
            let at = Vec3::new(
                side * 0.42 * u,
                -0.30 * u,
                0.42 * u + 0.24 * (1.0 - 0.8 * u) * (v - 0.4),
            );
            (root + at, [u, v])
        });
        for k in 0..4 {
            // The mouth, and the grooves of the throat.
            let low = -0.10 - 0.09 * k as f32;
            let line: Vec<Vec3> = (0..=9)
                .map(|j| {
                    let v = 0.03 + (0.40 - 0.03 * k as f32) * j as f32 / 9.0;
                    let r = thick(v) + 0.02;
                    let y = (low * r / 0.4).max(-r * 0.74);
                    let x = (1.0 - (y / (r * 0.80)).powi(2)).max(0.0).sqrt() * r;
                    spine(v) + Vec3::new(side * x, y, 0.0)
                })
                .collect();
            ribs.bent(&line, 0.008, 5);
        }
        let v = 0.30;
        let r = thick(v);
        ribs.bead(
            0.034,
            spine(v) + Vec3::new(side * r * 0.985, -0.02, 0.0),
            Quat::IDENTITY,
        );
    }
    (body, ribs)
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
        let night = StandardMaterial::from_hex(0x0a1030)
            .with_roughness(0.9)
            .with_emissive(0.10)
            .with_rim(0.0);
        let velvet = StandardMaterial::from_hex(0x1a0c08)
            .with_roughness(1.0)
            .with_rim(0.0);
        for (k, skin) in [night, velvet, tiles].into_iter().enumerate() {
            let mut wall = Parts::new();
            wall.add(&apse(0.0).mesh(), frame(k));
            set.lit(wall, skin, "terminus-niche", 0);
            let mut back = Parts::new();
            back.add(&apse(0.12).mesh(), frame(k));
            let stone = set.skins.ashlar;
            set.lit(back, stone, "terminus-apse", 0);
        }
        let place = |k: usize, at: Vec3| {
            let (_, turn, _) = frame(k).to_scale_rotation_translation();
            (frame(k).transform_point3(at), turn)
        };
        let sky = place(0, Vec3::new(0.0, 3.9, -1.75));
        let swims = place(0, Vec3::new(0.0, 3.3, -0.95));
        let reel = place(1, Vec3::new(0.0, 0.0, -1.55));
        let (galaxy, whale) = deep_sky(set);
        let film = cutting_room(set, ctx)?;
        other_yous(set);
        Ok(Self {
            galaxy,
            whale,
            film,
            at: [sky, swims, reel],
        })
    }

    pub fn show(&self, scene: &mut Scene, time: f32) {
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
fn deep_sky(set: &mut Set<'_>) -> (NodeId, NodeId) {
    let mut star = Parts::new();
    star.cone(Vec3::NEG_Y, Vec3::ZERO, 0.0, 1.0, 4);
    star.cone(Vec3::ZERO, Vec3::Y, 1.0, 0.0, 4);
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
        let size = 0.006 + 0.017 * hash(4.0).powi(5);
        *matrix = Mat4::from_scale_rotation_translation(
            Vec3::splat(size),
            Quat::IDENTITY,
            Vec3::new(a.cos() * r, y, a.sin() * r),
        );
    });
    let galaxy = set.scene.add_instanced_mesh(stars);
    let (body, ribs) = whale();
    let mut glass = StandardMaterial::from_hex(0x4fb4d8)
        .with_roughness(0.08)
        .with_emissive(0.42)
        .with_clearcoat(1.0, 0.05)
        .with_rim(0.35)
        .transparent(0.78);
    glass.double_sided = true;
    let whale = body.spawn(
        set.scene,
        glass,
        "niche-whale",
        super::set::still(Vec3::ZERO),
    );
    let lines = StandardMaterial::from_hex(0xd4f6ff)
        .with_emissive(2.2)
        .with_rim(0.0);
    let ribs = ribs.spawn(
        set.scene,
        lines,
        "niche-whale-lines",
        super::set::still(Vec3::ZERO),
    );
    set.scene.graph_mut().set_parent(ribs, Some(whale));
    for node in [whale, ribs] {
        set.shadowless(node);
    }
    (galaxy, whale)
}

/// The film: a screw of pictures, each lit from behind, leaving room for the slide.
fn cutting_room(set: &mut Set<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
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
    for k in 0..FRAMES {
        let (col, row) = ((k % 3) as f32, (k / 3 % 5) as f32);
        let from = k as f32;
        pictures.sheet(4, 1, |u, v| {
            let at = on(from + 0.06 + 0.88 * u, 0.19 * (2.0 * v - 1.0), 0.0);
            let uv = [(col + 0.02 + 0.96 * u) / 3.0, (row + 0.98 - 0.96 * v) / 5.0];
            (at, uv)
        });
    }
    let last = FRAMES as f32;
    for (low, high) in [(-0.265, -0.185), (0.185, 0.265)] {
        for side in [false, true] {
            strip.sheet(FRAMES as u32 * 4, 1, |u, v| {
                let u = if side { 1.0 - u } else { u };
                (
                    on(u * last, low + (high - low) * v, 0.002),
                    [u * 80.0, v * 0.1],
                )
            });
        }
    }
    let mut holes = Parts::new();
    for k in 0..FRAMES * 4 {
        for y in [-0.225, 0.225] {
            let at = on(k as f32 / 4.0 + 0.125, y, 0.004);
            let out = at.with_y(0.0).normalize_or(Vec3::X);
            holes.cuboid(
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
        (holes, light, "niche-holes"),
    ] {
        let node = parts.spawn(set.scene, skin, name, super::set::still(Vec3::ZERO));
        set.shadowless(node);
        set.scene.graph_mut().set_parent(node, Some(group));
    }
    Ok(group)
}

/// A robe on each wall and one on the floor, each upright where it stands.
fn other_yous(set: &mut Set<'_>) {
    let cloth = |hex: u32| {
        let mut cloth = StandardMaterial::from_hex(hex)
            .with_roughness(1.0)
            .with_sheen(0.5, 0.6, 0xffffff)
            .with_rim(0.0);
        cloth.double_sided = true;
        cloth
    };
    let robe = Geometry::custom(robe().mesh());
    let stands = [
        // Where its hem is, which way is up for it, which way it looks, and its colour.
        (Vec3::new(0.35, 0.0, -1.5), Vec3::Y, Vec3::Z, 0xf4f0e6),
        (Vec3::new(-2.1, 3.4, -1.1), Vec3::X, Vec3::Z, 0xf2a8b4),
        (
            Vec3::new(2.1, 5.3, -1.1),
            Vec3::NEG_X,
            Vec3::NEG_Y,
            0xf0d060,
        ),
        (
            Vec3::new(0.1, 6.6, -DEEP + 0.15),
            Vec3::Z,
            Vec3::Y,
            0x8fc8e0,
        ),
    ];
    let (_, turn, _) = frame(2).to_scale_rotation_translation();
    for (at, up, looks, hex) in stands {
        let side = looks.cross(up);
        let stands = Quat::from_mat3(&relic::glam::Mat3::from_cols(-side, up, -looks));
        let mesh = Mesh::new(robe.clone(), cloth(hex))
            .with_name("niche-robe")
            .with_position(frame(2).transform_point3(at))
            .with_rotation(turn * stands)
            .with_cast_shadow(false)
            .with_pickable(false);
        set.scene.add(mesh);
    }
}
