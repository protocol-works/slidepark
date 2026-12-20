//! Lettering: the names of the two ends set in small tiles, and enamel plates cut from one sheet.

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{Frame, Hole, Panel, Sheet};
use super::{Baths, HALL_X};
use crate::interact::kit::Parts;

/// Where the names are let into the hall's left wall.
pub(super) const SHALLOW: Hole = Hole::Door {
    u: (-4.5, -1.1),
    v: (2.4, 2.88),
    r: 0.0,
};
pub(super) const DEEP: Hole = Hole::Door {
    u: (6.0, 9.4),
    v: (2.4, 2.88),
    r: 0.0,
};

/// Side of the sheet of signs in its own pixels.
const SHEET: f32 = 2048.0;

/// A plate on the sheet: left, top, width, height in pixels.
pub(super) type Cell = (f32, f32, f32, f32);

/// Over the staff door, by the sluice, and what is in the plant room.
pub(super) const STAFF: Cell = (502.0, 732.0, 516.0, 344.0);
pub(super) const KEPT: Cell = (502.0, 1084.0, 516.0, 344.0);
pub(super) const CALENDAR: Cell = (4.0, 736.0, 490.0, 686.0);
pub(super) const GAUGES: [Cell; 2] = [(610.0, 1810.0, 230.0, 230.0), (850.0, 1810.0, 230.0, 230.0)];
pub(super) const WIRELESS: Cell = (1120.0, 1440.0, 900.0, 142.0);
pub(super) const RULES_BOARD: Cell = (1024.0, 730.0, 1020.0, 700.0);
pub(super) const DIAL: Cell = (0.0, 1440.0, 600.0, 600.0);
pub(super) const SLUICE: Cell = (610.0, 1440.0, 500.0, 150.0);
pub(super) const BELL: Cell = (610.0, 1600.0, 500.0, 200.0);

/// The clean plate with the depth a valve has in `state`.
pub(super) fn depth_plate(state: u8) -> Cell {
    (f32::from(state.min(5)) * 340.0, 0.0, 336.0, 224.0)
}

/// How far down the sheet the two rows of depths reach, as a share of it.
#[cfg(test)]
pub(super) const DEPTH_ROWS: f32 = 452.0 / SHEET;

/// The number of a mark on the lane, from `0`.
pub(super) fn number(k: usize) -> Cell {
    (k as f32 * 260.0, 460.0, 256.0, 256.0)
}

pub(super) fn locker(k: usize) -> Cell {
    (
        1048.0 + (k % 5) as f32 * 100.0,
        460.0 + (k / 5) as f32 * 68.0,
        96.0,
        64.0,
    )
}

/// A pressed plate `size` metres across, dished at the edge, facing `+Z` about its middle. With
/// `round` it is a disc.
pub(super) fn plate(size: Vec2, cell: Cell, round: bool) -> MeshData {
    let uv = |x: f32, y: f32| {
        [
            (cell.0 + (x / size.x + 0.5).clamp(0.004, 0.996) * cell.2) / SHEET,
            (cell.1 + (0.5 - y / size.y).clamp(0.004, 0.996) * cell.3) / SHEET,
        ]
    };
    let outline = |inset: f32| -> Vec<Vec2> {
        let h = size * 0.5 - Vec2::splat(inset);
        if round {
            (0..48)
                .map(|k| {
                    let a = k as f32 / 48.0 * std::f32::consts::TAU;
                    Vec2::new(a.cos(), a.sin()) * h
                })
                .collect()
        } else {
            let r = 0.014_f32;
            [
                (1.0, 1.0, 0.0),
                (-1.0, 1.0, 1.0),
                (-1.0, -1.0, 2.0),
                (1.0, -1.0, 3.0),
            ]
            .into_iter()
            .flat_map(|(sx, sy, q)| {
                (0..=5).map(move |k| {
                    let a = (q + k as f32 / 5.0) * std::f32::consts::FRAC_PI_2;
                    Vec2::new(sx * (h.x - r) + r * a.cos(), sy * (h.y - r) + r * a.sin())
                })
            })
            .collect()
        }
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    // Back edge, turned lip, face.
    let rings = [(0.0, 0.0), (0.0, 0.004), (0.0022, 0.0062), (0.006, 0.0068)];
    let count = outline(0.0).len();
    for (k, (inset, z)) in rings.iter().enumerate() {
        for p in outline(*inset) {
            let out = (p / (size * 0.5)).normalize_or(Vec2::X);
            let tilt = [1.0, 0.85, 0.5, 0.0][k];
            let n = Vec3::new(out.x * tilt, out.y * tilt, 1.0 - tilt * 0.9).normalize_or(Vec3::Z);
            mesh.vertices
                .push(Vertex::new([p.x, p.y, *z], n.to_array(), uv(p.x, p.y)));
        }
    }
    for k in 0..rings.len() - 1 {
        for i in 0..count {
            let j = (i + 1) % count;
            let at = |ring: usize, i: usize| (ring * count + i) as u16;
            mesh.indices.extend([at(k, i), at(k, j), at(k + 1, i)]);
            mesh.indices.extend([at(k, j), at(k + 1, j), at(k + 1, i)]);
        }
    }
    let centre = mesh.vertices.len() as u16;
    mesh.vertices.push(Vertex::new(
        [0.0, 0.0, 0.0068],
        [0.0, 0.0, 1.0],
        uv(0.0, 0.0),
    ));
    let face = ((rings.len() - 1) * count) as u16;
    for i in 0..count as u16 {
        mesh.indices
            .extend([centre, face + i, face + (i + 1) % count as u16]);
    }
    mesh
}

/// Where a plate at `(u, v)` on `frame` goes, `n` metres out.
pub(super) fn on(frame: &Frame, u: f32, v: f32, n: f32) -> Mat4 {
    Mat4::from_rotation_translation(frame.rotation(), frame.at(u, v, n))
}

/// The enamel of a plate where the light probes are dark, on the ceiling or close to a wall: it
/// glows `much`, about what the tiles round it get.
pub(super) fn glowing(enamel: StandardMaterial, much: f32) -> StandardMaterial {
    match enamel.albedo_map {
        Some(map) => enamel.with_emissive_map(map).with_emissive(much),
        None => enamel,
    }
}

/// The size of a depth plate, and how far its number is above it.
pub(super) const DEPTH: Vec2 = Vec2::new(0.45, 0.3);
pub(super) const NUMBER_UP: f32 = 0.33;

pub(super) fn build(baths: &mut Baths<'_, '_>) -> crate::zone::BuildResult<()> {
    let names = baths
        .ctx
        .material(&mut baths.scene, "names", 1.0)?
        .with_normal_scale(0.8);
    let wall = Frame::wall_x(-HALL_X, 1.0);
    for (hole, row) in [(SHALLOW, 0.0), (DEEP, 0.5)] {
        let Hole::Door { u, v, .. } = hole else {
            continue;
        };
        let mut sheet = Sheet::new();
        Panel {
            frame: wall,
            u,
            v,
            holes: &[],
            vault: None,
        }
        .add_to(&mut sheet);
        for mut mesh in sheet.finish() {
            for vertex in &mut mesh.vertices {
                let p = Vec3::from(vertex.pos);
                let s = (p.dot(wall.u) - u.0) / (u.1 - u.0);
                let t = (v.1 - p.y) / (v.1 - v.0);
                vertex.uv = [s, row + t * 0.5];
            }
            baths
                .scene
                .add(Mesh::new(Geometry::custom(mesh), names).with_name("names"));
        }
    }

    let (mut plates, mut above, mut below) = (Parts::new(), Parts::new(), Parts::new());
    for (k, (frame, u, v)) in super::marks::places().iter().enumerate() {
        let plates = match k {
            0 => &mut below,
            _ if frame.n.y < -0.5 => &mut above,
            _ => &mut plates,
        };
        plates.add(
            &plate(Vec2::splat(0.26), number(k), true),
            on(frame, *u, *v + NUMBER_UP, 0.001),
        );
    }
    // No other depths than those of the marks: any figure in here is taken for one of them.
    let right = Frame::wall_x(HALL_X, -1.0);
    plates.add(
        &plate(Vec2::new(0.36, 0.24), KEPT, false),
        on(&right, SLUICE_U + 0.66, 1.56, 0.001),
    );
    let near = Frame::wall_z(HALL_Z1, -1.0);
    plates.add(
        &plate(Vec2::new(1.02, 0.7), RULES_BOARD, false),
        on(&near, -3.4, 1.95, 0.001),
    );
    plates.add(
        &plate(Vec2::new(0.4, 0.16), BELL, false),
        on(&right, -4.35, 1.62, 0.001),
    );
    let enamel = baths.mats.boards;
    baths.fitting("plates", plates.mesh(), glowing(enamel, 0.16));
    baths.fitting("plates", above.mesh(), glowing(enamel, 0.34));
    baths.works("plant-number", below.mesh(), enamel);
    Ok(())
}

const HALL_Z1: f32 = super::HALL_Z.1;
const SLUICE_U: f32 = super::plumbing::SLUICE.0;
