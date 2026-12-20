//! What has become of the tiles that are no longer in the ceiling: some hang by an edge, some have
//! come down, as far as the air lets them, and two are about to.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::afloat::{Down, Slab};
use super::air::AIR;
use super::ceiling::{HOLE, HOLE_R, Put, SHAKY, TILE, height, middle_of};
use super::geo::{Sheets, hash};
use super::paint::Paint;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// What has come loose round the hole and the other gaps: tiles hanging by an edge, bent bars,
/// cable, and tiles that have come down.
pub(super) fn loose(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    let mut slabs = Sheets::new();
    let mut tile = |at: Vec3, rotation: Quat, size: Vec2, from: Vec2| {
        let mut mesh = crate::assets::uv::rounded_box_m(Vec3::new(size.x, 0.016, size.y), 0.005, 1);
        for v in &mut mesh.vertices {
            v.uv = [
                v.pos[0] + size.x * 0.5 + from.x,
                v.pos[2] + size.y * 0.5 + from.y,
            ];
        }
        slabs.mesh(&mesh, Mat4::from_rotation_translation(rotation, at));
    };
    let y = height(HOLE);
    // Two still held by one edge at the hole, two slipped askew elsewhere.
    let hang = |x: f32, z: f32, tilt: Quat, drop: f32| (Vec3::new(x, y - drop, z), tilt);
    let (p, r) = hang(
        HOLE.x - 1.3,
        HOLE.y + 0.2,
        Quat::from_rotation_z(-1.1),
        0.25,
    );
    tile(p, r, Vec2::splat(0.59), Vec2::new(0.0, 0.6));
    let (p, r) = hang(
        HOLE.x + 0.4,
        HOLE.y - 1.28,
        Quat::from_rotation_x(-0.9),
        0.2,
    );
    tile(p, r, Vec2::splat(0.59), Vec2::new(0.6, 1.2));
    for (x, z, size, turn, from) in [
        (-7.6, 0.6, 0.31, 0.5, Vec2::new(1.8, 1.2)),
        (2.9, -1.3, 0.24, -0.4, Vec2::new(1.2, 0.6)),
    ] {
        // What went down wet stayed down.
        tile(
            Vec3::new(x, 0.012, z),
            Quat::from_rotation_y(turn),
            Vec2::new(0.42, size),
            from,
        );
    }
    // Round the worst of the sags, tiles that hang by one edge.
    for (x, z, turn, tilt) in [
        (-8.4, 1.2, 0.0, 0.85),
        (-6.6, 2.25, FRAC_PI_2, 0.6),
        (1.65, -0.45, FRAC_PI_2, -0.95),
        (3.0, 0.15, 0.0, 0.5),
        (-1.35, 6.2, 0.0, -0.7),
        (6.45, -4.65, FRAC_PI_2, 0.75),
    ] {
        let p = Vec2::new(x, z);
        let turned = Quat::from_rotation_y(turn) * Quat::from_rotation_x(tilt);
        let drop = 0.29 * f32::sin(f32::abs(tilt));
        tile(
            Vec3::new(x, height(p) - drop, z),
            turned,
            Vec2::splat(0.59),
            Vec2::new(0.6 * (hash((x * 9.0) as i32, 1, 5) * 3.0).floor(), 0.6),
        );
    }
    // No shadow: the bake would keep it on the floor of 1988.
    let mut nodes = slabs.lay(scene, paint.ceiling, "hall-hanging");

    let mut bent = Parts::new();
    let rim = |a: f32, r: f32, drop: f32| {
        let p = HOLE + Vec2::new(a.cos(), a.sin()) * r;
        Vec3::new(p.x, y + 0.03 - drop, p.y)
    };
    for (a, reach, drop) in [
        (0.4, 0.5, 0.35),
        (1.9, 0.35, 0.5),
        (2.9, 0.6, 0.28),
        (4.4, 0.45, 0.42),
    ] {
        bent.strap(
            &[
                rim(a, HOLE_R, 0.0),
                rim(a + 0.05, reach + 0.3, drop * 0.25),
                rim(a + 0.12, reach, drop),
            ],
            Vec3::new(-f32::sin(a), 0.0, f32::cos(a)),
            0.024,
            0.003,
        );
    }
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    nodes.push(bent.spawn(scene, paint.enamel, "hall-bent", still));
    let mut cable = Parts::new();
    for (a, long, sway) in [(0.9, 1.0, 0.12), (2.4, 0.55, -0.2), (5.2, 0.8, 0.16)] {
        let top = rim(a, 0.95, -0.5);
        let way = Vec3::new(f32::cos(a), 0.0, f32::sin(a)) * sway;
        cable.bent(
            &[
                top,
                top - Vec3::Y * 0.5 + way * 0.2,
                top - Vec3::Y * (0.5 + long * 0.6) + way,
                top - Vec3::Y * (0.5 + long) + way * 0.6,
            ],
            0.006,
            6,
        );
    }
    nodes.push(cable.spawn(scene, paint.rubber, "hall-cable", still));
    nodes
}

/// The tiles that float on the air, and those that are about to: the ones a hit on the sign
/// shakes down. A few crumbs go with them.
pub(super) fn slabs(scene: &mut Scene, paint: &Paint) -> Vec<Slab> {
    let mut list = Vec::new();
    let mut add = |scene: &mut Scene, mesh: MeshData, home: Vec3, yaw: f32, down: Down| {
        let mesh = Mesh::new(Geometry::custom(mesh), paint.ceiling)
            .with_name("hall-fallen")
            .with_position(home)
            .with_rotation(Quat::from_rotation_y(yaw))
            .with_cast_shadow(false);
        list.push(Slab {
            node: scene.add(mesh),
            home,
            yaw,
            down,
        });
    };
    let slab = |size: Vec2, put: Put| {
        let mut mesh = crate::assets::uv::rounded_box_m(Vec3::new(size.x, 0.016, size.y), 0.005, 1);
        for v in &mut mesh.vertices {
            let uv = put.uv(v.pos[0] / TILE + 0.5, v.pos[2] / TILE + 0.5);
            v.uv = uv.to_array();
        }
        mesh
    };
    let put = |tile: (u8, u8), turned: u8| Put {
        tile,
        turned,
        over: false,
    };
    for (i, j) in SHAKY {
        let p = middle_of(i, j);
        let home = Vec3::new(p.x, height(p), p.y);
        let mesh = slab(Vec2::splat(0.588), put((0, 2), i as u8 % 4));
        add(scene, mesh, home, 0.0, Down::Not);
    }
    for (x, z, size, yaw, tile) in [
        (-7.0, 1.15, Vec2::splat(0.59), 0.5, (1, 1)),
        (-8.05, 2.2, Vec2::new(0.59, 0.36), 1.9, (3, 2)),
        (1.75, -1.55, Vec2::new(0.59, 0.44), -0.4, (2, 1)),
        (3.35, -0.35, Vec2::splat(0.59), 0.9, (0, 1)),
        (6.1, -2.35, Vec2::new(0.59, 0.5), 2.4, (1, 3)),
    ] {
        let home = Vec3::new(x, AIR + 0.004, z);
        let mesh = slab(size, put(tile, 0));
        add(scene, mesh, home, yaw, Down::Afloat(1e3));
    }
    for (x, z) in [(-7.5, 1.8), (2.6, -0.95)] {
        let mut crumbs = Sheets::new();
        for k in 0..26 {
            let a = hash(k, 1, 31) * std::f32::consts::TAU;
            let d = 0.75 * (0.15 + 0.85 * hash(k, 2, 31));
            let s = 0.012 + 0.06 * hash(k, 3, 31).powi(3);
            let crumb = slab(Vec2::new(s * 1.6, s), put((1, 0), 0));
            let at = Vec3::new(a.cos() * d, -0.003, a.sin() * d);
            let turn = Quat::from_rotation_y(a * 3.0);
            crumbs.mesh(&crumb, Mat4::from_rotation_translation(turn, at));
        }
        let home = Vec3::new(x, AIR + 0.004, z);
        for mesh in crumbs.finish() {
            add(scene, mesh, home, 0.0, Down::Afloat(1e3));
        }
    }
    list
}
