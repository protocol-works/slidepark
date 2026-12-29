//! The observatory from outside: a drum of weathered ashlar on a stepped plinth, with deep
//! windows on two storeys, pilasters, a corbelled cornice carrying an iron gallery, and the
//! riveted copper dome with its shutter half run back. The slide leaves through the wall on
//! the south-east; the door and its steps face down the valley.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::buildings::Shared;
use super::{Hour, OBSERVATORY, atlas, collar};
use crate::assets::uv;
use crate::zone::{BuildCtx, BuildResult};

/// Radius of the drum's outer face, its height, and the height of the plinth round its foot.
pub(super) const RADIUS: f32 = 6.5;
const WALL: f32 = 9.4;
const PLINTH: f32 = 1.1;
/// Flat faces round the drum; a window takes two.
const FACES: u32 = 64;
/// How deep the windows sit in the wall.
const REVEAL: f32 = 0.42;
/// The two storeys of windows and the doorway, as heights above the ground.
const LOWER: (f32, f32) = (1.75, 4.1);
const UPPER: (f32, f32) = (5.6, 8.0);
const DOOR: (f32, f32) = (PLINTH, 3.75);
/// The bay with the door in it, and the one the tram's porch covers.
const DOOR_BAY: u32 = 2;
const PORCH_BAY: u32 = 7;

/// The unit vector out of the drum at face boundary `k` (fractions allowed).
fn out(k: f32) -> Vec3 {
    let a = k / FACES as f32 * TAU;
    Vec3::new(a.cos(), 0.0, a.sin())
}

/// A rotation whose `X` is `x` and whose `Y` is `y` (unit and at right angles).
fn oriented(x: Vec3, y: Vec3) -> Quat {
    Quat::from_mat4(&Mat4::from_cols(
        x.extend(0.0),
        y.extend(0.0),
        x.cross(y).extend(0.0),
        Vec3::ZERO.extend(1.0),
    ))
}

/// The openings in bay `bay` (eight round the drum), bottom to top.
fn openings(bay: u32) -> Vec<(f32, f32)> {
    match bay {
        PORCH_BAY => Vec::new(),
        DOOR_BAY => vec![DOOR, UPPER],
        _ => vec![LOWER, UPPER],
    }
}

/// The wall: sixty-four faces with the window, door, and tram-portal openings cut out of it,
/// their reveals, and what is seen in them.
fn drum(o: Vec3, stones: &mut Batch, details: &mut Batch) {
    let face = TAU * RADIUS / FACES as f32;
    for k in 0..FACES {
        let bay = k / 8;
        let mut cut = if k % 8 < 2 { openings(bay) } else { Vec::new() };
        if super::portal::inside_mouth(o + out(k as f32 + 0.5) * RADIUS) {
            cut.push((0.0, 5.2));
        }
        let (n0, n1) = (out(k as f32), out(k as f32 + 1.0));
        let mut strip = |y0: f32, y1: f32| {
            let (u0, u1) = (k as f32 * face, (k + 1) as f32 * face);
            stones.quad_n(
                [
                    o + n0 * RADIUS + Vec3::Y * y0,
                    o + n1 * RADIUS + Vec3::Y * y0,
                    o + n1 * RADIUS + Vec3::Y * y1,
                    o + n0 * RADIUS + Vec3::Y * y1,
                ],
                [
                    [u0, WALL - y0],
                    [u1, WALL - y0],
                    [u1, WALL - y1],
                    [u0, WALL - y1],
                ],
                [n0, n1, n1, n0],
                n0 + n1,
            );
        };
        let mut from = 0.0;
        for (y0, y1) in &cut {
            strip(from, *y0);
            from = *y1;
        }
        strip(from, WALL);
    }
    for bay in 0..8 {
        let (k0, k1) = (bay as f32 * 8.0, bay as f32 * 8.0 + 2.0);
        let normal = out(k0 + 1.0);
        let (a, b) = (o + out(k0) * RADIUS, o + out(k1) * RADIUS);
        let back = -normal * REVEAL;
        let width = (b - a).length();
        for (i, (y0, y1)) in openings(bay).into_iter().enumerate() {
            let (lo, hi) = (Vec3::Y * y0, Vec3::Y * y1);
            // Jambs, sill and head.
            for (p, toward) in [(a, b - a), (b, a - b)] {
                stones.quad(
                    [p + lo, p + lo + back, p + hi + back, p + hi],
                    [[0.0, y1 - y0], [REVEAL, y1 - y0], [REVEAL, 0.0], [0.0, 0.0]],
                    toward,
                );
            }
            for (y, facing) in [(lo, Vec3::Y), (hi, Vec3::NEG_Y)] {
                stones.quad(
                    [a + y, b + y, b + y + back, a + y + back],
                    [[0.0, 0.0], [width, 0.0], [width, REVEAL], [0.0, REVEAL]],
                    facing,
                );
            }
            let is_door = bay == DOOR_BAY && i == 0;
            let picture = if is_door {
                atlas::OBS_DOOR
            } else {
                atlas::ARCH_WINDOW
            };
            let centre = (a + b) * 0.5 + back * 0.95 + Vec3::Y * ((y0 + y1) * 0.5);
            atlas::panel(
                details,
                picture,
                centre,
                Vec3::Y.cross(normal) * (width * 0.5),
                Vec3::Y * ((y1 - y0) * 0.5),
            );
            // A projecting sill and a lintel with a keystone; the door has a full case.
            let mid = (a + b) * 0.5;
            let turn = oriented(normal, Vec3::Y);
            if is_door {
                doorcase(o, stones, mid, normal, width);
                continue;
            }
            stones.cuboid(
                mid + normal * 0.02 + Vec3::Y * (y0 - 0.1),
                Vec3::new(0.2, 0.1, width * 0.5 + 0.16),
                turn,
            );
            stones.cuboid(
                mid - normal * 0.02 + Vec3::Y * (y1 + 0.19),
                Vec3::new(0.13, 0.19, width * 0.5 + 0.24),
                turn,
            );
            stones.cuboid(
                mid + Vec3::Y * (y1 + 0.24),
                Vec3::new(0.2, 0.27, 0.17),
                turn,
            );
        }
    }
}

/// The stone case round the door, its pediment and the steps up to it.
fn doorcase(o: Vec3, stones: &mut Batch, mid: Vec3, normal: Vec3, width: f32) {
    let turn = oriented(normal, Vec3::Y);
    let side = Vec3::Y.cross(normal);
    let (y0, y1) = DOOR;
    for s in [-1.0_f32, 1.0] {
        stones.cuboid(
            mid + side * (s * (width * 0.5 + 0.22)) + normal * 0.05 + Vec3::Y * ((y0 + y1) * 0.5),
            Vec3::new(0.17, (y1 - y0) * 0.5, 0.2),
            turn,
        );
        // The raking sides of the pediment.
        let foot = mid + side * (s * (width * 0.5 + 0.5)) + normal * 0.1 + Vec3::Y * (y1 + 0.42);
        let peak = mid + normal * 0.1 + Vec3::Y * (y1 + 1.0);
        stones.beam(foot, peak, 0.3, 0.3);
    }
    stones.cuboid(
        mid + normal * 0.08 + Vec3::Y * (y1 + 0.2),
        Vec3::new(0.24, 0.2, width * 0.5 + 0.5),
        turn,
    );
    // Five steps down to the grass, the top one a landing.
    for j in 0..5 {
        let top = PLINTH - 0.22 * j as f32;
        let (near, far) = (6.6, 7.9 + 0.36 * j as f32);
        let centre = o + normal * ((near + far) * 0.5) + side * ((mid - o).dot(side));
        stones.cuboid(
            centre + Vec3::Y * (top * 0.5 - 0.15),
            Vec3::new((far - near) * 0.5, top * 0.5 + 0.15, 1.5 + 0.12 * j as f32),
            turn,
        );
    }
}

/// Plinth, string course and cornice, the dentils under it and the pilasters between bays.
fn mouldings(o: Vec3, stones: &mut Batch, skip: &dyn Fn(Vec3) -> bool) {
    for (y, radius, height) in [
        (-0.3, RADIUS + 0.7, 0.75),
        (0.0, RADIUS + 0.45, PLINTH),
        (4.72, RADIUS + 0.12, 0.26),
        (8.45, RADIUS + 0.2, 0.3),
        (8.75, RADIUS + 0.42, 0.35),
        (9.1, RADIUS + 0.62, 0.3),
    ] {
        if y < 5.2 {
            // Lower rings stop cleanly at the tram portal mouth so plinth/string-course masonry
            // never cuts across the track inside the porch.
            let step = TAU * radius / FACES as f32;
            for k in 0..FACES {
                let (n0, n1) = (out(k as f32), out(k as f32 + 1.0));
                if super::portal::inside_mouth(o + out(k as f32 + 0.5) * radius) {
                    continue;
                }
                let (u0, u1) = (k as f32 * step, (k + 1) as f32 * step);
                stones.quad_n(
                    [
                        o + n0 * radius + Vec3::Y * y,
                        o + n1 * radius + Vec3::Y * y,
                        o + n1 * radius + Vec3::Y * (y + height),
                        o + n0 * radius + Vec3::Y * (y + height),
                    ],
                    [[u0, height], [u1, height], [u1, 0.0], [u0, 0.0]],
                    [n0, n1, n1, n0],
                    n0 + n1,
                );
                stones.quad(
                    [
                        o + n0 * RADIUS + Vec3::Y * (y + height),
                        o + n1 * RADIUS + Vec3::Y * (y + height),
                        o + n1 * radius + Vec3::Y * (y + height),
                        o + n0 * radius + Vec3::Y * (y + height),
                    ],
                    [
                        [u0, 0.0],
                        [u1, 0.0],
                        [u1, radius - RADIUS],
                        [u0, radius - RADIUS],
                    ],
                    Vec3::Y,
                );
            }
            continue;
        }
        let mut ring = uv::cylinder_m(radius, height, 64, (0.0, TAU), false);
        ring.vertices
            .iter_mut()
            .for_each(|v| v.pos[1] += height * 0.5);
        stones.append(&ring, Mat4::from_translation(o + Vec3::Y * y));
        let mut cap = uv::disc_m(radius, 64);
        cap.vertices.iter_mut().for_each(|v| v.pos[1] = height);
        stones.append(&cap, Mat4::from_translation(o + Vec3::Y * y));
    }
    for k in 0..FACES {
        let n = out(k as f32 + 0.5);
        stones.cuboid(
            o + n * (RADIUS + 0.28) + Vec3::Y * 8.3,
            Vec3::new(0.14, 0.13, 0.15),
            oriented(n, Vec3::Y),
        );
    }
    for bay in 0..8 {
        let n = out(bay as f32 * 8.0 + 5.0);
        if skip(o + n * RADIUS) {
            continue;
        }
        let turn = oriented(n, Vec3::Y);
        let (foot, top) = (PLINTH, 8.45);
        stones.cuboid(
            o + n * (RADIUS + 0.08) + Vec3::Y * ((foot + top) * 0.5),
            Vec3::new(0.2, (top - foot) * 0.5, 0.46),
            turn,
        );
        for (y, h) in [(foot + 0.3, 0.3), (top - 0.22, 0.22)] {
            stones.cuboid(
                o + n * (RADIUS + 0.12) + Vec3::Y * y,
                Vec3::new(0.26, h, 0.56),
                turn,
            );
        }
    }
}

/// The dome unwrapped onto its picture: once round along `u` from `yaw`, zenith at the top.
fn dome_mesh(radius: f32, yaw: f32) -> MeshData {
    const SEGMENTS: u32 = 56;
    const RINGS: u32 = 11;
    let mut data = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let elevation = FRAC_PI_2 * ring as f32 / RINGS as f32;
        for seg in 0..=SEGMENTS {
            let t = seg as f32 / SEGMENTS as f32;
            let a = yaw + t * TAU;
            let n = Vec3::new(
                elevation.cos() * a.cos(),
                elevation.sin(),
                elevation.cos() * a.sin(),
            );
            data.vertices.push(Vertex::new(
                (n * radius).to_array(),
                n.to_array(),
                [t, 1.0 - ring as f32 / RINGS as f32],
            ));
        }
    }
    let stride = (SEGMENTS + 1) as u16;
    for ring in 0..RINGS as u16 {
        for seg in 0..SEGMENTS as u16 {
            let a = ring * stride + seg;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            data.indices.extend([a, c, b, b, c, d]);
        }
    }
    data
}

/// The dome's ironwork: shutter rails with the shutter run half way back, ribs, the gutter it
/// turns on, a finial, and the gallery rail round the cornice.
fn dome_iron(base: Vec3, o: Vec3, hour: &Hour, iron: &mut Batch, details: &mut Batch) {
    let slit_yaw = hour.sun_dir.z.atan2(hour.sun_dir.x);
    let across = Vec3::new(-slit_yaw.sin(), 0.0, slit_yaw.cos());
    let along = Vec3::new(slit_yaw.cos(), 0.0, slit_yaw.sin());
    const STEPS: i32 = 14;
    let e = |j: i32| 0.14 + (FRAC_PI_2 + 0.45 - 0.14) * j as f32 / STEPS as f32;
    let point = |j: i32, r: f32| base + (along * e(j).cos() + Vec3::Y * e(j).sin()) * r;
    for i in 0..STEPS {
        let (a, b) = (point(i, 6.42), point(i + 1, 6.42));
        let run = (b - a).normalize_or(Vec3::Y);
        let turn = oriented(across, run);
        for side in [-1.0_f32, 1.0] {
            iron.cuboid(
                (a + b) * 0.5 + across * (side * 0.98),
                Vec3::new(0.11, (b - a).length() * 0.5 + 0.01, 0.15),
                turn,
            );
        }
        let normal = across.cross(run);
        if i < 7 {
            // The open slit, and the dark of the room inside.
            let (a, b) = (point(i, 6.33), point(i + 1, 6.33));
            atlas::quad(
                details,
                atlas::DARK,
                [
                    a - across * 0.9,
                    a + across * 0.9,
                    b + across * 0.9,
                    b - across * 0.9,
                ],
                normal,
            );
        } else {
            // The shutter, in overlapping leaves, standing a little proud on its rails.
            let lift = normal * (0.08 + 0.03 * (i % 2) as f32);
            iron.cuboid(
                (a + b) * 0.5 + lift,
                Vec3::new(1.02, (b - a).length() * 0.5 + 0.04, 0.035),
                turn,
            );
        }
    }
    // A rib on every other seam of the plates, stopping short of the shutter.
    for k in 0..14 {
        let a = slit_yaw + (k as f32 + 0.5) / 14.0 * TAU;
        let n = Vec3::new(a.cos(), 0.0, a.sin());
        let aside = n.dot(across).abs();
        let top = if aside < 0.4 { 1.05 } else { 1.44 };
        for j in 0..8 {
            let e = |j: i32| 0.02 + (top - 0.02) * j as f32 / 8.0;
            let p = |j: i32| base + (n * e(j).cos() + Vec3::Y * e(j).sin()) * 6.33;
            iron.beam(p(j), p(j + 1), 0.08, 0.1);
        }
    }
    for k in 0..48 {
        let p = |k: i32, r: f32, y: f32| {
            let a = k as f32 / 48.0 * TAU;
            Vec3::new(a.cos() * r, y, a.sin() * r)
        };
        iron.beam(
            base + p(k, 6.36, 0.0),
            base + p(k + 1, 6.36, 0.0),
            0.3,
            0.22,
        );
        // The gallery: two rails on posts round the edge of the cornice.
        for y in [0.55, 1.05] {
            iron.beam(
                o + p(k, 7.02, WALL + y),
                o + p(k + 1, 7.02, WALL + y),
                0.045,
                0.045,
            );
        }
        if k % 2 == 0 {
            let foot = o + p(k, 7.02, WALL);
            iron.rod(foot, foot + Vec3::Y * 1.05, 0.024, 5);
        }
    }
    iron.cone(base + Vec3::Y * 6.25, base + Vec3::Y * 6.75, 0.55, 0.12, 10);
    iron.rod(base + Vec3::Y * 6.75, base + Vec3::Y * 8.2, 0.035, 5);
    iron.cone(base + Vec3::Y * 7.3, base + Vec3::Y * 7.55, 0.16, 0.035, 8);
}

/// Adds the observatory. `skip` tells where the tram's porch stands against the wall.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    shared: &mut Shared,
    skip: &dyn Fn(Vec3) -> bool,
) -> BuildResult<()> {
    let o = OBSERVATORY;
    shared.weather.drum(o + Vec3::Y * PLINTH, RADIUS, 7.3);
    let stone = ctx.material(scene, "stone_wall", 3.0)?;
    let copper = ctx
        .material(scene, "ext_dome", 1.0)?
        .with_metallic(0.45)
        .with_normal_scale(0.8);
    let metal = ctx
        .material(scene, "dome_metal", 3.0)?
        .with_metallic(0.55)
        .with_normal_scale(0.7);

    // Where the slide leaves through a hole cut in the wall. Neither a pilaster nor the porch
    // of the tram line leaves room for the other.
    let inside = |p: Vec3| Vec2::new(p.x - o.x, p.z - o.z).length() < RADIUS;
    let crossing = collar::crossing(0, true, inside);
    let taken = |p: Vec3| {
        skip(p) || crossing.is_some_and(|c| Vec2::new(p.x - c.at.x, p.z - c.at.z).length() < 2.0)
    };
    let mut stones = Batch::new();
    drum(o, &mut stones, &mut shared.details);
    // The mouldings are too slight for their shadows to be worth drawing.
    let mut trim = Batch::new();
    mouldings(o, &mut trim, &taken);
    add_batch(scene, stones, stone, "observatory-drum", true);
    add_batch(scene, trim, stone, "observatory-trim", false);

    let base = o + Vec3::Y * (WALL + 0.12);
    let slit_yaw = hour.sun_dir.z.atan2(hour.sun_dir.x);
    scene.add(
        Mesh::new(Geometry::custom(dome_mesh(6.3, slit_yaw)), copper)
            .with_name("observatory-dome")
            .with_position(base),
    );
    let mut iron = Batch::new();
    dome_iron(base, o, hour, &mut iron, &mut shared.details);
    add_batch(scene, iron, metal, "observatory-iron", false);

    // A stone breach arch and steel flange round the tube, and the stain of thirty years of leaking joint.
    if let Some(c) = crossing {
        let normal = Vec3::new(c.at.x - o.x, 0.0, c.at.z - o.z).normalize_or(Vec3::X);
        collar::stone_arch(&mut shared.stone, &c, normal);
        collar::flashing(&mut shared.steel, &c, normal, 0.34);
        collar::flange(&mut shared.steel, &c, 0.16, 0.2);
        let side = Vec3::Y.cross(normal);
        atlas::panel(
            &mut shared.details,
            atlas::MOSS,
            c.at + normal * 0.05 - Vec3::Y * 2.6,
            side * 1.5,
            Vec3::Y * 1.5,
        );
    }

    for bay in [1_u32, 3, 4, 6] {
        let k = bay as f32 * 8.0 + 4.0;
        let n = out(k);
        let side = Vec3::Y.cross(n);
        let top = o + n * (RADIUS + 0.3) + Vec3::Y * (5.2 + 3.0 * hash1(bay, 3));
        shared.hang_ivy(top - side * 2.4, top + side * 2.4, n, 100 + bay);
        // Moss under the string course.
        atlas::panel(
            &mut shared.details,
            atlas::MOSS,
            o + out(k - 2.5) * (RADIUS + 0.03) + Vec3::Y * 4.0,
            Vec3::Y.cross(out(k - 2.5)) * 1.3,
            Vec3::Y * 0.75,
        );
    }
    Ok(())
}
