//! What the diver makes of the water: a wall that stands up all round, strands with lumps on them that
//! one can climb, fine drops, rings, and what springs back up in the middle.

use std::f32::consts::{PI, TAU};

use relic::glam::Mat3;
use relic::prelude::*;

use super::liquid::Liquid;
use super::mats::Works;
use super::plan::Bay;
use super::state::Cutting;
use super::take::{self, CLOTS, DROPS, ENTRY, JET, JET_HIGH, RIM, RINGS, STEMS, WIDE};
use crate::interact::kit::Parts;
use crate::zones::cinema::{hash, shash};

const LEVEL: Quat = Quat::IDENTITY;
/// How much water one looks through in a lump, from afar.
const DEPTH: f32 = 0.15;
/// How far the middle of a lump is over where feet stand on it.
const DOMED: f32 = 0.034;

/// The nodes that move.
#[derive(Clone, Debug)]
pub struct Splash {
    clots: [NodeId; CLOTS],
    /// The bright edge of each, by which one sees from above where it ends.
    lips: [NodeId; CLOTS],
    stems: [NodeId; 2],
    wall: NodeId,
    jet: NodeId,
    drops: NodeId,
    rings: NodeId,
}

/// Water that stands in the air, `thick` metres of it: what is behind shows in it upside down, and it
/// is of the colour of the pool where there is much of it.
fn water(thick: f32) -> StandardMaterial {
    let mut look = StandardMaterial::refractive_glass(0xf2fbfa, 1.33, 0.03)
        .with_thickness(thick)
        .with_clearcoat(1.0, 0.03)
        .with_rim(0.10);
    // Pale: before the orange wall any more of the colour of the pool would make mud of it.
    look.attenuation_color = [0.80, 0.95, 0.94];
    look.attenuation_distance = 0.55;
    look
}

/// Builds all of it, out of sight.
pub fn build(works: &mut Works<'_>) -> Splash {
    let made: [(MeshData, Parts); CLOTS] = std::array::from_fn(lump);
    let bright = StandardMaterial::from_hex(0xf6ffff)
        .with_roughness(0.08)
        .with_emissive(0.15)
        .with_opacity(0.2);
    // The wind has been over it as over the pool.
    let ripples = crate::assets::register(works.scene, &ripples());
    let lumps = water(DEPTH)
        .with_normal_map(ripples)
        .with_normal_scale(0.35)
        .with_uv_scale(1.0 / RIPPLES, 1.0 / RIPPLES);
    let made = made.map(|(skin, lip)| {
        let clot = works.scene.add(
            Mesh::new(Geometry::custom(skin), lumps)
                .with_name("cutting-clot")
                .with_position(ENTRY),
        );
        works.loose.push(clot);
        let lip = works.mover(lip, bright, "cutting-lips", ENTRY);
        works.unshaded(lip);
        (clot, lip)
    });
    let (clots, lips) = (made.map(|pair| pair.0), made.map(|pair| pair.1));

    let mut many = |mesh: MeshData, look: StandardMaterial, count: usize, name: &str| {
        let shadow = name == "cutting-stems";
        works.scene.add_instanced_mesh(
            InstancedMesh::new(Geometry::custom(mesh), look, count)
                .with_name(name)
                .with_pickable(false)
                .with_cast_shadow(shadow)
                .with_frustum_culled(false),
        )
    };
    let stems = [0_u32, 1].map(|kind| {
        many(
            strand(kind).mesh(),
            water(0.10),
            STEMS.div_ceil(2),
            "cutting-stems",
        )
    });
    let mut drop = Parts::new();
    drop.sheet(9, 6, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let (out, up) = (PI * v).sin_cos();
        (Vec3::new(s * out, -up, c * out), [u, v])
    });
    let drops = many(drop.mesh(), water(0.05), DROPS, "cutting-drops");
    let mut ring = Parts::new();
    ring.sheet(96, 12, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        // A crest with a trough on either side, and flat at both ends.
        let off = 2.0 * v - 1.0;
        let high = (off * PI * 1.5).cos() * (off * PI * 0.5).cos().powi(2);
        let r = 1.0 + 0.24 * off;
        (Vec3::new(c * r, high, s * r), [u, v])
    });
    let rings = many(ring.mesh(), water(0.10), RINGS, "cutting-rings");
    let wall = works.mover(sheet_of_it(414, 26), water(0.07), "cutting-wall", ENTRY);
    let jet = works.mover(column(), water(0.16), "cutting-jet", JET);
    Splash {
        clots,
        lips,
        stems,
        wall,
        jet,
        drops,
        rings,
    }
}

/// A drop with its middle at `at`, `tall` times as high as it is wide.
pub fn bead(parts: &mut Parts, at: Vec3, size: f32, tall: f32) {
    parts.sheet(8, 5, |u, v| {
        let (s, c) = (u * TAU).sin_cos();
        let (out, up) = (PI * v).sin_cos();
        (at + Vec3::new(s * out, -up * tall, c * out) * size, [u, v])
    });
}

/// How large a piece of rippled water is that repeats, in metres.
const RIPPLES: f32 = 0.6;

/// The ripples on such a piece, as a normal map.
fn ripples() -> Texture2D {
    const SIZE: u32 = 128;
    /// How many crests across and back, how high, and where they are.
    const CRESTS: [(f32, f32, f32, f32); 6] = [
        (2.0, 1.0, 1.0, 0.3),
        (-1.0, 3.0, 0.7, 1.9),
        (3.0, 2.0, 0.55, 4.0),
        (-4.0, 1.0, 0.4, 2.6),
        (2.0, -5.0, 0.3, 5.1),
        (6.0, 3.0, 0.2, 0.9),
    ];
    let mut texels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for k in 0..SIZE * SIZE {
        let at = Vec2::new((k % SIZE) as f32, (k / SIZE) as f32) / SIZE as f32 * TAU;
        let slope: Vec2 = (CRESTS.iter())
            .map(|&(x, y, high, from)| {
                let way = Vec2::new(x, y);
                way * (high * 0.28 * (way.dot(at) + from).cos())
            })
            .sum();
        let normal = Vec3::new(-slope.x, -slope.y, 1.0).normalize_or(Vec3::Z);
        let part = |v: f32| ((v * 0.5 + 0.5) * 255.0).round() as u8;
        texels.extend([part(normal.x), part(normal.y), part(normal.z), 255]);
    }
    Texture2D::from_linear_rgba8(SIZE, SIZE, texels)
}

/// A lump of water as it hangs in the air: nearly flat on top, with a few lobes of all sizes, a tongue
/// that is drawn out to one side, drops that have just left it, and full underneath, down to the strand
/// it came up on. And the edge up to which one can stand on it.
fn lump(index: usize) -> (MeshData, Parts) {
    let wide = if index < RIM { WIDE.0 } else { WIDE.1 };
    let id = index as u32 + 40;
    let own = TAU * hash(id, 1);
    let mut water = Liquid::new(0.13);
    water.dome = Some((DOMED, 0.62));
    water.egg(
        Vec3::new(0.0, -0.075, 0.0),
        Vec3::new(wide * 0.97, 0.115, wide * 0.93),
    );
    // Heavier on one side than on the other.
    let heavy = Vec3::new(own.cos(), 0.0, own.sin()) * 0.07;
    water.egg(heavy - Vec3::Y * 0.13, Vec3::new(0.27, 0.13, 0.25));
    water.neck(
        heavy * 0.8 - Vec3::Y * 0.16,
        0.13,
        Vec3::new(0.0, -0.36, 0.0),
        0.060,
    );
    let lobes = 3 + id % 3;
    for k in 0..lobes {
        let a = own + TAU * (k as f32 + 0.7 * shash(id * 9 + k, 2)) / lobes as f32;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let size = 0.07 + 0.15 * hash(id * 9 + k, 3).powi(2);
        let at = out * (wide * (1.02 + 0.10 * shash(id * 9 + k, 4)) - size * 0.55);
        water.egg(at - Vec3::Y * 0.055, Vec3::new(size, 0.062, size));
    }
    let from = Vec3::new(0.0, -0.045, 0.0);
    let mut lip = Parts::new();
    lip.sheet(120, 6, |u, v| {
        let a = u * TAU;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        // Thick here and thin there, as light catches it.
        let thick = 0.0042 + 0.0026 * (2.0 * a + own).sin();
        let r = water.reach(from, out) + 0.001 + thick * (v * TAU).cos();
        (out * r + from + Vec3::Y * (thick * (v * TAU).sin()), [u, v])
    });
    // The tongue: it thins out and sinks, and ends in a drop.
    let out = Vec3::new((own + 2.2).cos(), 0.0, (own + 2.2).sin());
    let far = wide + 0.32 + 0.14 * hash(id, 9);
    let side = Vec3::new(-out.z, 0.0, out.x) * 0.10 * shash(id, 10);
    let bend = out * (wide + 0.12) + side * 0.4 - Vec3::Y * 0.075;
    let end = out * far + side - Vec3::Y * 0.14;
    water
        .neck(out * (wide - 0.14) - Vec3::Y * 0.06, 0.075, bend, 0.042)
        .neck(bend, 0.042, end, 0.020)
        .egg(end, Vec3::new(0.046, 0.040, 0.046));
    // What is about to leave it hangs on by a neck, lower than its edge.
    for k in 0..4 + id % 3 {
        let a = own + 1.1 + 2.4 * k as f32 + 0.5 * shash(id * 9 + k, 5);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let edge = water.reach(from, out);
        let far = edge + 0.05 + 0.10 * hash(id * 9 + k, 6);
        let size = 0.022 + 0.020 * hash(id * 9 + k, 7);
        let at = out * far - Vec3::Y * (0.06 + 0.07 * hash(id * 9 + k, 8));
        water
            .neck(out * (edge - 0.05) - Vec3::Y * 0.055, 0.024, at, 0.007)
            .egg(at, Vec3::splat(size));
    }
    let skin = water.skin(
        Vec3::new(-1.12, -0.40, -1.12),
        Vec3::new(1.12, 0.06, 1.12),
        0.026,
    );
    let mut all = Parts::new();
    all.add(&skin, Mat4::IDENTITY);
    // Drops all round it that have come off.
    for k in 0..12 {
        let own = id * 31 + k;
        let a = TAU * hash(own, 11);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let size = 0.009 + 0.028 * hash(own, 12).powi(2);
        let far = wide + 0.10 + size + 0.26 * hash(own, 13);
        let at = out * far + Vec3::Y * (-0.16 + 0.24 * hash(own, 14));
        bead(&mut all, at, size, 1.15);
    }
    (all.mesh(), lip)
}

/// A strand of water from the origin to one metre over it, all in one piece: broad where it leaves the
/// pool, with necks where it is about to break, and wider again under what it holds. It goes out along
/// X before it goes up.
fn strand(kind: u32) -> Parts {
    let mut strand = Parts::new();
    let own = 1.9 * kind as f32;
    strand.sheet(14, 56, |u, v| {
        let (a, y) = (u * TAU, 1.0 - v);
        let bows = 0.20 * (y.max(1e-4).powf(0.45) - y);
        let necks = (y * 17.0 + own).sin() + 0.55 * (y * 31.0 + 2.0 * own).sin();
        let r = 0.050
            + 0.016 * necks * (PI * y).sin()
            + 0.15 * (-y * 17.0).exp()
            + 0.05 * ((y - 0.84) / 0.16).clamp(0.0, 1.0).powi(2);
        let r =
            r * (1.0 + 0.10 * (2.0 * a + 7.0 * y + own).sin() + 0.05 * (3.0 * a - 11.0 * y).sin());
        let (s, c) = a.sin_cos();
        (Vec3::new(bows + c * r, y, s * r), [u, v])
    });
    strand
}

/// The wall of the crown at its highest: a sheet of water with tongues, thicker along its edge, in so
/// many patches round it and up and down it.
pub fn sheet_of_it(across: u32, along: u32) -> Parts {
    let mut wall = Parts::new();
    wall.sheet(across, along, |u, v| {
        let a = u * TAU;
        let high = take::wall(a);
        // Up the inside, over the edge and down the outside.
        let (side, k) = if v < 0.5 {
            (-1.0_f32, 2.0 * v)
        } else {
            (1.0, 2.0 - 2.0 * v)
        };
        let up = (k * PI * 0.5).sin();
        let edge = ((1.0 - k) * high / 0.045).min(1.0);
        let round = (1.0 - (1.0 - edge) * (1.0 - edge)).max(0.0).sqrt();
        let thick = (0.011
            + 0.016 * (-(1.0 - up) * high / 0.07).exp()
            + 0.010 * (1.0 - up)
            + 0.004 * (a * 9.0 + up * 5.0).sin())
            * round;
        let foot = 0.16 * (-up * high * 11.0).exp();
        // Folds, as in a curtain, that run up into the tongues.
        let folds = 0.030 * up * (a * take::TONGUES as f32 + 1.4 * (a * 4.0).sin()).cos();
        let r = take::leans(up) + folds + side * (thick + foot);
        (Vec3::new(a.cos() * r, high * up, a.sin() * r), [u, v])
    });
    wall
}

/// What springs back at its highest: a column that leans the way the diver went, with necks, and the
/// drops that have come off the top of it.
fn column() -> Parts {
    let mut column = Parts::new();
    let middle = |y: f32| Vec3::new(0.26 * (y / JET_HIGH).powi(2), y, 0.03 * (y * 4.0).sin());
    const ENDS: f32 = 1.92;
    column.sheet(26, 96, |u, v| {
        let (a, y) = (u * TAU, ENDS * (1.0 - v));
        let k = y / ENDS;
        let necks = (y * 9.0).sin() + 0.6 * (y * 15.0 + 1.0).sin();
        let r = 0.034
            + 0.10 * (1.0 - k).powf(1.3)
            + 0.30 * (-y * 9.0).exp()
            + (0.012 + 0.016 * k) * necks;
        // Its end is round.
        let end = ((ENDS - y) / 0.06).min(1.0);
        let r = r.max(0.014) * (1.0 - (1.0 - end) * (1.0 - end)).max(0.0).sqrt();
        let r = r * (1.0 + 0.08 * (2.0 * a + 5.0 * y).sin() + 0.06 * (5.0 * a - 3.0 * y).sin());
        let (s, c) = a.sin_cos();
        (middle(y) + Vec3::new(c * r, 0.0, s * r), [u, v])
    });
    for (y, size) in [
        (2.03, 0.060),
        (2.20, 0.075),
        (2.42, 0.048),
        (2.55, 0.028),
        (2.72, 0.042),
    ] {
        let half = Vec3::new(size, size * 1.18, size);
        column.egg(half, middle(y), LEVEL);
    }
    column
}

impl Splash {
    /// Draws the moment that `room` has come to.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let t = room.t(Bay::Pool);
        for (index, node) in self.clots.iter().enumerate() {
            let at = take::clot(index, t);
            scene.set_visible(*node, at.is_some());
            scene.set_visible(self.lips[index], at.is_some());
            let (Some(at), Some(place)) = (at, scene.transform_mut(*node)) else {
                continue;
            };
            place.position = at - Vec3::Y * room.low(index);
            // It spreads as it is trodden on, and comes out of the water small.
            let whole = ((at.y + 0.05) * 4.0).clamp(0.05, 1.0);
            let quiver = 0.07 * room.quiver(at);
            place.scale = Vec3::new(whole + quiver, whole * (1.0 - 2.0 * quiver), whole + quiver);
            let same = *place;
            if let Some(place) = scene.transform_mut(self.lips[index]) {
                *place = same;
            }
        }
        for (kind, node) in self.stems.iter().enumerate() {
            let Some(mesh) = scene.instanced_mesh_mut(*node) else {
                continue;
            };
            mesh.refit_matrices(|slot, matrix| {
                let index = slot * 2 + kind;
                let stem = (index < STEMS).then(|| take::stem(index, t)).flatten();
                *matrix = stem.map_or(HIDDEN, |(foot, head, thick)| {
                    // It ends inside of what it holds.
                    let head = head
                        - Vec3::Y
                            * if index < CLOTS {
                                0.27 + room.low(index)
                            } else {
                                0.0
                            };
                    let up = head - foot;
                    let long = up.length().max(0.02);
                    let up = up / long;
                    let out = (foot - ENTRY).with_y(0.0);
                    let out = (out - up * out.dot(up)).normalize_or(Vec3::X);
                    let turn = Quat::from_mat3(&Mat3::from_cols(out, up, out.cross(up)));
                    Mat4::from_scale_rotation_translation(Vec3::new(thick, long, thick), turn, foot)
                });
            });
        }
        let crown = take::crown(t);
        scene.set_visible(self.wall, crown.is_some());
        if let (Some((wide, high)), Some(place)) = (crown, scene.transform_mut(self.wall)) {
            place.scale = Vec3::new(wide, high, wide);
        }
        let jet = take::jet(t);
        scene.set_visible(self.jet, jet.is_some());
        if let (Some(high), Some(place)) = (jet, scene.transform_mut(self.jet)) {
            let wide = 0.6 + 0.4 * high;
            place.scale = Vec3::new(wide, high, wide);
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.rings) {
            mesh.refit_matrices(|index, matrix| {
                *matrix = take::ring(index, t).map_or(HIDDEN, |(at, radius, high)| {
                    Mat4::from_scale_rotation_translation(
                        Vec3::new(radius, 0.4 * high, radius),
                        LEVEL,
                        at - Vec3::Y * super::set::LOWER,
                    )
                });
            });
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.drops) {
            mesh.refit_matrices(|slot, matrix| {
                *matrix = take::drop(slot, t).map_or(HIDDEN, |drop| {
                    let size = Vec3::new(drop.size, drop.size * drop.long, drop.size);
                    let turn = Quat::from_rotation_arc(Vec3::Y, drop.along);
                    Mat4::from_scale_rotation_translation(size, turn, room.nudged(drop.at))
                });
            });
        }
    }
}

/// Somewhere under the pool, too small to be seen.
pub const HIDDEN: Mat4 = Mat4::from_cols_array(&[
    1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, -3.0, -1.6, -3.0, 1.0,
]);
