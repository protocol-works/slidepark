//! What there is of it all today: a dust sheet over most of the model, the corner of it that is
//! bare, and outside an empty stage where chalk still marks the places of the set, with one bare
//! bulb left burning, as theatres do.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::buildings;
use super::ground::{self, CINEMA, CINEMA_HALF, DEPOT, DEPOT_HALF, DOME, GLASS, GLASS_HALF, on};
use super::movers;
use super::paints::Paints;
use super::park::{self, Kind, Pile, Track};
use super::scale::{TABLE_MAX, TABLE_MIN, TABLE_TOP, outside};
use super::small::{Small, Swatch, paint, woven};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::zones::cinema::hash;

const LEVEL: Quat = Quat::IDENTITY;
const HOME: Pose3 = Pose3::new(Vec3::ZERO, LEVEL);
/// How high the floor of the empty stage is, and where its back wall stands.
const STAGE: f32 = -1.5;
const WALL: f32 = -50.0;
/// The bulb on its stand in the middle of the stage.
pub const GHOST: Vec3 = Vec3::new(2.6, STAGE + 1.95, -15.0);

/// How far to the right the sheet still covers the model at `z`.
fn hem(z: f32) -> f32 {
    0.60 + 0.09 * (z * 5.0).sin() - 0.50 * ((z - 0.1) / 0.65).clamp(0.0, 1.0).powi(2)
}

/// The top of what is under the sheet.
fn under(at: Vec2, ways: &[Vec3]) -> f32 {
    let mut y = ground::height(at.x, at.y);
    // Account for the proud front table lip so the edge board never pokes through the cloth.
    if at.y > TABLE_MAX.y - 0.035 && at.x < 0.08 {
        y += 0.048;
    }
    let d = at.distance(DOME);
    if d < 0.155 {
        y = y.max(on(DOME).y + 0.13 + (0.155_f32.powi(2) - d * d).sqrt() * 0.95);
    }
    let off = (at - GLASS).abs();
    if off.x < 0.275 && off.y < 0.13 {
        let high = if off.x < 0.08 { 0.15 } else { 0.098 };
        let round = (1.0 - (off.y / 0.13).powi(2)).max(0.0).sqrt();
        y = y.max(on(GLASS).y + 0.034 + high * round);
    }
    let off = at - CINEMA;
    if off.x.abs() < 0.22 && off.y.abs() < 0.27 {
        let fin = off.x.abs() < 0.03 && off.y > 0.23;
        y = y.max(on(CINEMA).y + if fin { 0.25 } else { 0.155 });
    }
    for p in ways {
        if Vec2::new(p.x, p.z).distance_squared(at) < 0.031 * 0.031 {
            y = y.max(p.y + 0.028);
        }
    }
    y
}

/// The dust sheet, sagging between what stands under it and hanging over the edges of the table.
fn sheet() -> MeshData {
    const ACROSS: usize = 132;
    const ALONG: usize = 104;
    const OVER: f32 = 0.27;
    let ways: Vec<Vec3> = (park::slides().into_iter())
        .flat_map(|(_, way)| {
            let curve = CatmullRomCurve::new(way);
            (0..48).map(move |i| curve.point(i as f32 / 47.0))
        })
        .collect();
    let flat = |i: usize, j: usize| {
        let z =
            TABLE_MIN.y - OVER + (TABLE_MAX.y - TABLE_MIN.y + 2.0 * OVER) * j as f32 / ALONG as f32;
        let left = TABLE_MIN.x - OVER;
        Vec2::new(left + (hem(z) - left) * i as f32 / ACROSS as f32, z)
    };
    let row = ACROSS + 1;
    let solid: Vec<f32> = (0..row * (ALONG + 1))
        .map(|k| under(flat(k % row, k / row).clamp(TABLE_MIN, TABLE_MAX), &ways) + 0.006)
        .collect();
    let mut high = solid.clone();
    for _ in 0..420 {
        let was = high.clone();
        for j in 1..ALONG {
            for i in 1..ACROSS {
                let k = j * row + i;
                let mean = (was[k - 1] + was[k + 1] + was[k - row] + was[k + row]) * 0.25;
                high[k] = solid[k].max(mean - 0.00022);
            }
        }
    }
    // Cotton takes no sharp corners.
    for _ in 0..5 {
        let was = high.clone();
        for j in 1..ALONG {
            for i in 1..ACROSS {
                let k = j * row + i;
                let round = was[k - 1] + was[k + 1] + was[k - row] + was[k + row];
                high[k] = was[k] * 0.4 + round * 0.15 + 0.0004;
            }
        }
    }
    woven(ACROSS as u16, ALONG as u16, |i, j| {
        // `along` runs towards the window, so that the cloth faces up.
        let (i, j) = (usize::from(i), ALONG - usize::from(j));
        let at = flat(i, j);
        let foot = at.clamp(TABLE_MIN, TABLE_MAX);
        let over = at - foot;
        let far = over.length();
        let mut y = high[j * row + i];
        let uv = [at.x, at.y];
        // Creases, and a thick fold where it was thrown back.
        y += 0.0035 * ((at.x * 9.0 + at.y * 23.0).sin() * (at.y * 7.0 - at.x * 4.0).cos());
        let back = (hem(at.y) - at.x) / 0.05;
        y += 0.018 * (-(back - 1.0).powi(2)).exp();
        if far < 1e-4 {
            return (Vec3::new(at.x, y, at.y), uv);
        }
        // Over the edge it hangs in folds.
        let way = over / far;
        let run = at.x * way.y.abs() + at.y * way.x.abs();
        let fold = 0.5 + 0.5 * (run * 31.0 + (run * 5.0).sin() * 2.0).sin();
        let out = 0.014 + 0.050 * fold * (far / 0.12).min(1.0);
        let p = foot + way * out;
        (Vec3::new(p.x, y - far * 0.97, p.y), uv)
    })
}

/// The bare corner of the model: the depot, the tram off its rails, what is left of the trees.
fn corner(track: &Track) -> Vec<(Option<Kind>, MeshData)> {
    let mut pile = Pile::new();
    buildings::depot(&mut pile);
    track.build(&mut pile);
    let mut meshes = pile.finish();
    let (tip, trees) = (
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.7) * Quat::from_rotation_z(1.45),
            on(Vec2::new(0.80, 0.40)) + Vec3::Y * 0.034,
        ),
        [(0.92, 0.55, 2.0), (1.45, 0.30, 0.4), (1.38, -0.55, 3.0)],
    );
    let mut old = Parts::new();
    for (kind, mesh) in movers::tram() {
        if kind.is_none() {
            old.add(&mesh, tip);
        }
    }
    for (x, z, turn) in trees {
        let at = on(Vec2::new(x, z)) + Vec3::Y * 0.012;
        let world = Mat4::from_rotation_translation(Quat::from_rotation_y(turn), at);
        old.add(&movers::fallen(), world);
    }
    meshes.push((None, old.mesh()));
    meshes
}

/// What there is of the table: hung under `rocked`, which rocks with the handwheel.
pub fn table(scene: &mut Scene, paints: &Paints, track: &Track) -> Group {
    let rocked = scene.add_group("old-table", Transform::IDENTITY);
    let worn = |paint: StandardMaterial| paint.with_color_hex(0x857d6e);
    let mut put = |mesh: MeshData, paint: StandardMaterial, name: &str| {
        let mesh = Mesh::new(Geometry::custom(mesh), paint).with_name(name);
        scene.add_mesh_to(rocked, mesh);
    };
    put(
        ground::mesh(),
        paints.ground[0].with_color_hex(0x9a8c74),
        "ground",
    );
    put(ground::edge(TABLE_TOP - 0.05, 0.6), paints.beams, "edge");
    for (kind, mesh) in corner(track) {
        put(mesh, worn(paints.of(kind, 1.0)), "old-park");
    }
    put(
        sheet(),
        paints
            .sheet
            .with_color_hex(0xd9d0be)
            .with_double_sided(true),
        "sheet",
    );
    rocked
}

/// Rolled skies, stacked against the end of the table, that nobody unrolled again.
fn skies(scene: &mut Scene, paints: &Paints) -> NodeId {
    let mut rolls = Parts::new();
    for (x, y, r, long, slide) in [
        (1.805, 0.090, 0.090, 1.62, 0.02),
        (1.985, 0.085, 0.085, 1.50, -0.05),
        (2.150, 0.075, 0.075, 1.40, 0.07),
        (1.800, 0.262, 0.084, 1.56, 0.06),
        (1.962, 0.246, 0.076, 1.66, -0.02),
        (1.792, 0.420, 0.076, 1.72, 0.04),
        (1.785, 0.566, 0.070, 1.48, -0.03),
    ] {
        let at = Vec3::new(x, y, -0.75 + slide);
        // From the end one sees the turns of the cloth.
        rolls.sheet(100, 1, |u, v| {
            let a = u * TAU * 5.0;
            let r = r * (0.42 + 0.58 * u);
            let edge = 0.012 * (a * 1.7 + x * 40.0).sin();
            let p = Vec3::new(a.cos() * r, a.sin() * r, (v - 0.5) * long + edge);
            (at + p, [0.2 + u * 0.5, 0.5 + 0.35 * v])
        });
    }
    rolls.spawn(scene, paints.sky_cloth, "rolls", HOME)
}

/// The empty stage. Returns its nodes.
pub fn stage(scene: &mut Scene, paints: &Paints) -> Vec<NodeId> {
    let mut nodes = Vec::new();
    let mut put = |mesh: MeshData, paint: StandardMaterial, name: &str| {
        let mesh = Mesh::new(Geometry::custom(mesh), paint)
            .with_name(name)
            .with_cast_shadow(false);
        nodes.push(scene.add(mesh));
    };
    let mut floor = Small::new();
    floor.sheet(1, 1, |u, v| {
        let at = Vec3::new(-60.0 + 120.0 * u, STAGE, -2.8 + (WALL + 2.8) * v);
        (at, [at.z, at.x])
    });
    put(
        floor.mesh(),
        paints
            .boards_old
            .with_uv_scale(0.8, 0.8)
            .with_normal_scale(0.3),
        "stage",
    );
    let mut wall = Small::new();
    wall.sheet(1, 1, |u, v| {
        let at = Vec3::new(-60.0 + 120.0 * u, STAGE + 24.0 * v, WALL);
        (at, [at.x, -at.y])
    });
    put(wall.mesh(), paints.brick_far, "stage-wall");

    // Chalk where the buildings stood.
    let mut chalk = Small::new();
    let mut line = |a: Vec2, b: Vec2| {
        let lift = |p: Vec2| outside(Vec3::new(p.x, 0.0, p.y)).with_y(STAGE + 0.012);
        let (a, b) = (lift(a), lift(b));
        let turn = Quat::from_rotation_arc(Vec3::X, (b - a).normalize_or(Vec3::X));
        let size = Vec3::new(a.distance(b) + 0.09, 0.004, 0.09);
        chalk.cuboid(size, (a + b) * 0.5, turn);
    };
    let round = |k: usize| DOME + Vec2::from_angle(k as f32 / 40.0 * TAU) * 0.148;
    for k in 0..40 {
        line(round(k), round(k + 1));
    }
    for (middle, half) in [
        (GLASS, GLASS_HALF),
        (CINEMA, CINEMA_HALF),
        (DEPOT, DEPOT_HALF),
    ] {
        let at = |x: f32, z: f32| middle + half * Vec2::new(x, z) * 0.95;
        let ring = [at(-1.0, -1.0), at(1.0, -1.0), at(1.0, 1.0), at(-1.0, 1.0)];
        for k in 0..4 {
            line(ring[k], ring[(k + 1) % 4]);
        }
        line(ring[0], ring[2]);
        line(ring[1], ring[3]);
    }
    let mut things = Parts::new();
    things.add(&paint(chalk.mesh(), Swatch::White), Mat4::IDENTITY);

    // The bulb on its stand, and a folding chair somebody left facing the window.
    let mut iron = Small::new();
    let foot = GHOST.with_y(STAGE);
    iron.rod(foot, GHOST - Vec3::Y * 0.09, 0.017, 10);
    for k in 0..3 {
        let a = k as f32 / 3.0 * TAU;
        iron.rod(
            foot + Vec3::Y * 0.22,
            foot + Vec3::new(a.cos() * 0.34, 0.0, a.sin() * 0.34),
            0.012,
            8,
        );
        iron.ring(GHOST, Vec3::new(a.cos(), 0.0, a.sin()), 0.085, 0.003);
    }
    things.add(&paint(iron.mesh(), Swatch::Iron), Mat4::IDENTITY);
    let mut wood = Small::new();
    for x in [-0.26, 0.26] {
        wood.rod(Vec3::new(x, 0.0, -0.24), Vec3::new(x, 0.62, 0.24), 0.016, 6);
        wood.rod(Vec3::new(x, 0.0, 0.24), Vec3::new(x, 0.62, -0.24), 0.016, 6);
        wood.rod(
            Vec3::new(x, 0.62, -0.26),
            Vec3::new(x, 0.98, -0.30),
            0.016,
            6,
        );
        wood.block(
            Vec3::new(0.06, 0.02, 0.56),
            0.004,
            Vec3::new(x, 0.63, 0.0),
            LEVEL,
        );
    }
    let mut cloth = Small::new();
    cloth.block(
        Vec3::new(0.52, 0.012, 0.42),
        0.003,
        Vec3::new(0.0, 0.42, 0.0),
        LEVEL,
    );
    cloth.block(
        Vec3::new(0.52, 0.18, 0.012),
        0.003,
        Vec3::new(0.0, 0.88, -0.29),
        LEVEL,
    );
    let chair =
        Mat4::from_rotation_translation(Quat::from_rotation_y(-0.35), Vec3::new(0.9, STAGE, -13.6));
    things.add(&paint(wood.mesh(), Swatch::Bark), chair);
    things.add(&paint(cloth.mesh(), Swatch::Navy), chair);
    put(things.mesh(), paints.paint, "stage-things");

    let mut bulb = Small::new();
    bulb.egg(Vec3::new(0.045, 0.06, 0.045), GHOST, LEVEL);
    put(
        bulb.mesh(),
        plain(0xffe9c4, 0.3, 0.0).with_emissive(14.0),
        "ghost-light",
    );

    // A sky that came down at one corner.
    let sky = woven(36, 14, |i, j| {
        let (u, v) = (f32::from(i) / 36.0, f32::from(j) / 14.0);
        let down = (u - 0.55).max(0.0) * 2.2;
        let top = 15.0 - 9.5 * down * down;
        let y = STAGE + (top * v).max(0.12 * hash(u32::from(i), 1));
        let gather = 0.5 * (u * 60.0).sin() * (0.35 + down);
        let x = -36.0 + 44.0 * u - 2.0 * down * v;
        (
            Vec3::new(x, y, WALL + 3.0 + gather),
            [0.1 + 0.6 * u, 0.88 - 0.6 * v],
        )
    });
    put(sky, paints.sky_cloth, "old-sky");
    nodes.push(skies(scene, paints));
    nodes
}
