//! The stone porch on the observatory where the tram line ends: a round-arched tunnel mouth
//! built out from the drum, long enough that the car is in the dark before it stops.

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch};
use super::shapes::arched_wall;
use super::terrain::track;
use crate::zone::{BuildCtx, BuildResult};

/// How far the porch reaches out from the end of the track, in metres.
const LENGTH: f32 = 11.0;
/// Half the clear width inside, the wall thickness, the springing of the arch and the height
/// of the parapet, all above the rails at the end of the track.
const HALF: f32 = 1.9;
const THICK: f32 = 0.65;
const SPRING: f32 = 2.7;
const TOP: f32 = 5.5;

/// Whether the porch stands against the observatory's wall at `p`.
pub(super) fn covers(p: Vec3) -> bool {
    let points = track();
    let (Some(&end), Some(&before)) = (points.last(), points.get(points.len().saturating_sub(8)))
    else {
        return false;
    };
    let out = Vec3::new(before.x - end.x, 0.0, before.z - end.z).normalize_or(Vec3::Z);
    let d = Vec3::new(p.x - end.x, 0.0, p.z - end.z);
    d.dot(out) > -1.0 && (d - out * d.dot(out)).length() < HALF + THICK + 0.9
}

/// Whether `p` lies inside the clear tunnel opening of the porch (strictly within the outer
/// porch side walls so cutting the observatory drum there leaves zero light leak).
pub(super) fn inside_mouth(p: Vec3) -> bool {
    let points = track();
    let (Some(&end), Some(&before)) = (points.last(), points.get(points.len().saturating_sub(8)))
    else {
        return false;
    };
    let out = Vec3::new(before.x - end.x, 0.0, before.z - end.z).normalize_or(Vec3::Z);
    let d = Vec3::new(p.x - end.x, 0.0, p.z - end.z);
    d.dot(out) > -2.0 && (d - out * d.dot(out)).length() < HALF + 0.15
}

/// Builds the porch around the last metres of the track.
pub(super) fn add_portal(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let points = track();
    let (Some(&end), Some(&before)) = (points.last(), points.get(points.len().saturating_sub(8)))
    else {
        return Ok(());
    };
    // `out` points back down the line; the porch is level with the end of the track.
    let out = Vec3::new(before.x - end.x, 0.0, before.z - end.z).normalize_or(Vec3::Z);
    let right = out.cross(Vec3::Y);
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    let low = end.y - 3.5;
    let top = end.y + TOP;
    let stone = ctx.material(scene, "stone_wall", 3.0)?;

    let mut walls = Batch::new();
    let mut lining = Batch::new();
    let mid = end + out * (LENGTH * 0.5 - 1.5);
    let half_len = LENGTH * 0.5 + 1.5;
    for side in [-1.0_f32, 1.0] {
        let x = side * (HALF + THICK * 0.5);
        walls.cuboid(
            Vec3::new(mid.x, (low + top) * 0.5, mid.z) + right * x,
            Vec3::new(THICK * 0.5, (top - low) * 0.5, half_len),
            turn,
        );
        // Buttresses down the outside.
        for k in 0..3 {
            let at = end + out * (1.5 + 3.6 * k as f32) + right * (side * (HALF + THICK + 0.25));
            walls.cuboid(
                Vec3::new(at.x, (low + end.y + 3.6) * 0.5, at.z),
                Vec3::new(0.3, (end.y + 3.6 - low) * 0.5, 0.45),
                turn,
            );
        }
        // The inside face, soot-black, extending past the front of the tram car (`END = 5.3 m`).
        let inner = right * (side * (HALF - 0.01));
        let (a, b) = (end - out * 6.2 + inner, end + out * (LENGTH - 0.05) + inner);
        lining.quad(
            [
                Vec3::new(a.x, low, a.z),
                Vec3::new(b.x, low, b.z),
                Vec3::new(b.x, top, b.z),
                Vec3::new(a.x, top, a.z),
            ],
            [
                [0.0, TOP],
                [LENGTH + 6.2, TOP],
                [LENGTH + 6.2, 0.0],
                [0.0, 0.0],
            ],
            right * -side,
        );
    }
    // The roof slab with a coping, and the soffit under it.
    walls.cuboid(
        Vec3::new(mid.x, top - 0.25, mid.z),
        Vec3::new(HALF + THICK, 0.25, half_len),
        turn,
    );
    walls.cuboid(
        Vec3::new(mid.x, top + 0.12, mid.z),
        Vec3::new(HALF + THICK + 0.18, 0.12, half_len + 0.18),
        turn,
    );
    let corner = |x: f32, z: f32| end + right * x + out * z;
    let soffit = end.y + SPRING + HALF + 0.05;
    let quad_at = |y: f32, corners: [Vec3; 4]| corners.map(|c| Vec3::new(c.x, y, c.z));
    lining.quad(
        quad_at(
            soffit,
            [
                corner(-HALF, -6.2),
                corner(HALF, -6.2),
                corner(HALF, LENGTH - 0.05),
                corner(-HALF, LENGTH - 0.05),
            ],
        ),
        [
            [0.0, 0.0],
            [2.0 * HALF, 0.0],
            [2.0 * HALF, LENGTH + 6.2],
            [0.0, LENGTH + 6.2],
        ],
        Vec3::NEG_Y,
    );
    // The far end, well past the front of the tram car (`END = 5.3 m`) so the car never clips it.
    let back = end - out * 6.1;
    lining.quad(
        [
            Vec3::new(back.x, low, back.z) - right * HALF,
            Vec3::new(back.x, low, back.z) + right * HALF,
            Vec3::new(back.x, top, back.z) + right * HALF,
            Vec3::new(back.x, top, back.z) - right * HALF,
        ],
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        out,
    );
    // The arched front.
    let face = end + out * LENGTH;
    arched_wall(
        &mut walls,
        Vec3::new(face.x, end.y - 0.35, face.z),
        right,
        out,
        2.0 * (HALF + THICK),
        TOP + 0.35,
        (0.0, HALF, SPRING + 0.35),
        THICK,
    );
    add_batch(scene, walls, stone, "portal", true);
    let mut soot = stone;
    soot.color = [0.07, 0.065, 0.06];
    add_batch(
        scene,
        lining,
        soot.with_double_sided(true),
        "portal-lining",
        false,
    );
    Ok(())
}
