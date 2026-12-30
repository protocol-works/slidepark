//! The fire shutter over the way out: slats on a roll in a hood of riveted sheet steel, a drum on
//! the end of its axle, and the rope of the sandbags on that.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::rig::{DOOR, OPENING, TOP};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;
use crate::zones::cinema::hash;

/// The slats of the shutter: enough of them for the light over the door as well.
const SLATS: u8 = 23;
/// How far the shutter hangs in front of the wall, and the radius of its roll.
const HANGS: f32 = 0.075;
const ROLL: f32 = 0.085;
/// Half the length of the hood on the drum side (+Z) and on the pilaster side (-Z), and its foot.
const HOOD: f32 = OPENING.0 + 0.13;
const HOOD_NEG: f32 = OPENING.0 - 0.02;
const FOOT: f32 = TOP + 0.03;
/// The hood from the wall over the top to its lower lip, out from the wall and up.
const BENT: [Vec2; 5] = [
    Vec2::new(0.0, FOOT + 0.335),
    Vec2::new(0.2, FOOT + 0.335),
    Vec2::new(0.325, FOOT + 0.225),
    Vec2::new(0.325, FOOT + 0.05),
    Vec2::new(0.285, FOOT),
];
/// The drum on the end of the axle that is not behind the column, and the radius the rope lies at.
const DRUM: Vec3 = Vec3::new(DOOR.x + HANGS + ROLL, FOOT + 0.15, DOOR.z + HOOD + 0.085);
const COIL: f32 = 0.075;

/// The nodes that move.
#[derive(Clone, Copy, Debug)]
pub struct Shutter {
    slats: NodeId,
    foot: NodeId,
    drum: NodeId,
}

/// Where the rope leaves the drum.
pub const ROPE: Vec3 = Vec3::new(DRUM.x + COIL, DRUM.y, DRUM.z);

/// Height of one slat, and how far up the shutter goes: its foot stops under the hood.
fn slat_pitch() -> f32 {
    FOOT / f32::from(SLATS)
}
const RISE: f32 = TOP - 0.03;

/// Where slat `row`, counted from the floor, is with the shutter `up` so far: on its way to the
/// roll, or wound onto that.
fn slat_at(row: u8, up: f32) -> Mat4 {
    let y = (f32::from(row) + 0.5) * slat_pitch() + up * RISE;
    let axle = Vec3::new(DOOR.x + HANGS + ROLL, DRUM.y, DOOR.z);
    let over = y - axle.y;
    if over <= 0.0 {
        return Mat4::from_translation(Vec3::new(DOOR.x + HANGS, y, DOOR.z));
    }
    let turn = Quat::from_rotation_z(-over / ROLL);
    // Every turn lies inside the last one.
    let radius = (ROLL - 0.003 * over / ROLL).max(0.02);
    Mat4::from_rotation_translation(turn, axle + turn * (Vec3::NEG_X * radius))
}

/// The cheek of the hood: its profile, a little larger, cut out of plate, at `z` and `thick`.
fn cheek(z: f32, thick: f32) -> MeshData {
    let middle = Vec2::new(0.16, FOOT + 0.17);
    let mut edge: Vec<Vec2> = (BENT.iter())
        .chain(&[Vec2::new(0.0, FOOT)])
        .map(|p| middle + (*p - middle) * 1.07)
        .collect();
    for p in &mut edge {
        p.x = p.x.max(0.0);
    }
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut face = |corners: &[Vec3], normal: Vec3, flip: bool| {
        let base = mesh.vertices.len() as u16;
        for p in corners {
            let uv = if normal.z.abs() > 0.5 {
                [p.x, p.y]
            } else {
                [p.z, p.x + p.y]
            };
            (mesh.vertices).push(Vertex::new(p.to_array(), normal.to_array(), uv));
        }
        for k in 1..corners.len() as u16 - 1 {
            let (a, b) = if flip { (k + 1, k) } else { (k, k + 1) };
            mesh.indices.extend([base, base + a, base + b]);
        }
    };
    let at = |p: Vec2, z: f32| Vec3::new(DOOR.x + p.x, p.y, z);
    // The profile runs clockwise as one looks along -Z.
    for (z, normal, flip) in [
        (z + thick * 0.5, Vec3::Z, true),
        (z - thick * 0.5, Vec3::NEG_Z, false),
    ] {
        let corners: Vec<Vec3> = edge.iter().map(|p| at(*p, z)).collect();
        face(&corners, normal, flip);
    }
    for k in 0..edge.len() {
        let (a, b) = (edge[k], edge[(k + 1) % edge.len()]);
        let along = b - a;
        let out = Vec3::new(-along.y, along.x, 0.0).normalize_or(Vec3::Y);
        let (n, f) = (z + thick * 0.5, z - thick * 0.5);
        face(&[at(a, n), at(b, n), at(b, f), at(a, f)], out, false);
    }
    mesh
}

/// Builds it: `steel` is sheet steel under old paint, `painted` what the slats are of.
pub fn build(
    scene: &mut Scene,
    stuff: &Stuff,
    painted: StandardMaterial,
    steel: StandardMaterial,
) -> Shutter {
    let iron = stuff.metal(0x6b665f, 0.5);
    let hemp = stuff.matt(0xa98d5e);
    let here = |at: Vec3| Pose3::new(at, Quat::IDENTITY);
    let none = Quat::IDENTITY;
    let half = OPENING.0;
    let pitch = slat_pitch();

    // Each slat is a lath of sheet steel, bent outwards, with a rolled edge that the next one hooks
    // into.
    let mut slat = Parts::new();
    slat.sheet(1, 7, |u, v| {
        let z = (half + 0.015) * (1.0 - 2.0 * u);
        let bulge = 0.017 * (std::f32::consts::PI * v).sin().max(0.0).powf(0.7);
        let at = Vec3::new(bulge - 0.004, pitch * (v - 0.5) * 0.98, z);
        (at, [u * half * 2.0, v * pitch * 1.2])
    })
    .rod(
        Vec3::new(0.0, pitch * 0.44, -half - 0.015),
        Vec3::new(0.0, pitch * 0.44, half + 0.015),
        0.0085,
        8,
    );
    let slats = scene.add_instanced_mesh(
        InstancedMesh::from_matrices(
            Geometry::custom(slat.mesh()),
            painted.with_double_sided(true),
            (0..SLATS)
                .map(|row| slat_at(row, 0.0))
                .collect::<Vec<Mat4>>(),
        )
        .with_name("house-shutter")
        .with_frustum_culled(false),
    );
    // The hands of the staff, and the sun: no two of them have kept the same grey.
    if let Some(mesh) = scene.instanced_mesh_mut(slats) {
        for row in 0..SLATS {
            let shade = 0.78 + 0.22 * hash(u32::from(row), 91);
            mesh.set_color_at(usize::from(row), [shade, shade, shade * 0.98]);
        }
    }
    let mut foot = Parts::new();
    foot.block(
        Vec3::new(0.05, 0.07, half * 2.0 + 0.02),
        0.012,
        Vec3::Y * 0.035,
        none,
    )
    .block(
        Vec3::new(0.058, 0.018, half * 2.0 + 0.026),
        0.004,
        Vec3::Y * 0.068,
        none,
    );
    // Twin forged lift handles and a central lock-hasp plate on the bottom bar.
    for z in [-0.42_f32, 0.42] {
        foot.bent(
            &[
                Vec3::new(0.02, 0.042, z - 0.065),
                Vec3::new(0.064, 0.046, z - 0.055),
                Vec3::new(0.064, 0.046, z + 0.055),
                Vec3::new(0.02, 0.042, z + 0.065),
            ],
            0.0075,
            8,
        );
        for dz in [-0.065_f32, 0.065] {
            foot.bead(0.011, Vec3::new(0.024, 0.042, z + dz), none);
        }
    }
    foot.block(
        Vec3::new(0.012, 0.048, 0.055),
        0.003,
        Vec3::new(0.027, 0.036, 0.0),
        none,
    )
    .ring(Vec3::new(0.038, 0.026, 0.0), Vec3::Z, 0.012, 0.0035);
    let foot = foot.spawn(
        scene,
        iron,
        "shutter-foot",
        here(DOOR.with_y(0.0) + Vec3::X * HANGS),
    );

    // The hood: three lengths of bent sheet, a riveted strap over each joint, cheeks of plate.
    let mut hood = Parts::new();
    let mut rivets = Parts::new();
    let out = |p: Vec2, z: f32| Vec3::new(DOOR.x + p.x, p.y, z);
    let hood_span = HOOD + HOOD_NEG;
    let hood_mid = (HOOD - HOOD_NEG) * 0.5;
    for pair in BENT.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let long = a.distance(b);
        hood.sheet(3, 1, |u, v| {
            let z = DOOR.z + HOOD - hood_span * u;
            (out(a.lerp(b, 1.0 - v), z), [u * hood_span, a.x + long * v])
        });
        // Straps, on every facet but the flat one on top.
        let normal = Vec3::new(a.y - b.y, b.x - a.x, 0.0).normalize_or(Vec3::X);
        let lean = Quat::from_rotation_arc(Vec3::X, normal);
        for z in [
            -HOOD_NEG + 0.035,
            hood_mid - hood_span / 6.0,
            hood_mid + hood_span / 6.0,
            HOOD - 0.035,
        ] {
            let middle = out(a.lerp(b, 0.5), DOOR.z + z);
            hood.cuboid(
                Vec3::new(0.008, long + 0.003, 0.07),
                middle + normal * 0.002,
                lean,
            );
            let count = (long / 0.055).round().max(1.0) as u8;
            for k in 0..count {
                let share = (f32::from(k) + 0.5) / f32::from(count);
                for side in [-0.02_f32, 0.02] {
                    let at = out(a.lerp(b, share), DOOR.z + z + side) + normal * 0.006;
                    rivets.bead(0.0068, at, none);
                }
            }
        }
    }
    // An angle iron along the lower lip.
    let lip = out(BENT[4], DOOR.z + hood_mid);
    hood.block(
        Vec3::new(0.022, 0.03, hood_span),
        0.004,
        lip + Vec3::new(0.0, 0.004, 0.0),
        none,
    );
    for (side, end) in [(-1.0_f32, HOOD_NEG), (1.0, HOOD)] {
        hood.add(
            &cheek(DOOR.z + side * (end + 0.006), 0.012),
            Mat4::IDENTITY,
        );
        // A bearing on either cheek.
        let bearing = Vec3::new(DRUM.x, DRUM.y, DOOR.z + side * (end + 0.012));
        let axis = Quat::from_rotation_x(side * FRAC_PI_2);
        hood.turned(
            &[
                (0.001, 0.0),
                (0.062, 0.0),
                (0.058, 0.012),
                (0.03, 0.016),
                (0.028, 0.03),
                (0.001, 0.03),
            ],
            24,
            bearing,
            axis,
        );
        for k in 0..6_u8 {
            let a = f32::from(k) / 6.0 * TAU;
            let at = bearing + Vec3::new(a.cos() * 0.047, a.sin() * 0.047, side * 0.013);
            rivets.bead(0.006, at, none);
        }
        // The guide its slats run in: a channel with a lip, and a flange on the wall.
        let z = DOOR.z + side * half;
        for (size, at) in [
            (
                Vec3::new(0.012, FOOT, 0.075),
                Vec3::new(HANGS + 0.04, FOOT * 0.5, z + side * 0.02),
            ),
            (
                Vec3::new(HANGS + 0.046, FOOT, 0.012),
                Vec3::new((HANGS + 0.046) * 0.5, FOOT * 0.5, z + side * 0.055),
            ),
            (
                Vec3::new(0.012, FOOT, 0.07),
                Vec3::new(0.006, FOOT * 0.5, z + side * 0.09),
            ),
            // The shoe it stands in.
            (
                Vec3::new(HANGS + 0.07, 0.11, 0.15),
                Vec3::new((HANGS + 0.07) * 0.5, 0.055, z + side * 0.06),
            ),
        ] {
            hood.block(size, 0.004, at + Vec3::X * DOOR.x, none);
        }
        for k in 0..10_u8 {
            let y = 0.18 + 0.255 * f32::from(k);
            rivets.bead(0.0085, Vec3::new(DOOR.x + 0.012, y, z + side * 0.105), none);
        }
    }
    let steel = steel.with_double_sided(true);
    hood.spawn(scene, steel, "shutter-box", here(Vec3::ZERO));
    rivets.spawn(scene, steel, "shutter-rivets", here(Vec3::ZERO));

    // The drum, with the rope wound onto it.
    let mut drum = Parts::new();
    let along = Quat::from_rotation_x(FRAC_PI_2);
    drum.turned(
        &[
            (0.001, -0.075),
            (0.105, -0.075),
            (0.108, -0.068),
            (0.105, -0.058),
            (0.064, -0.054),
            (0.064, 0.054),
            (0.105, 0.058),
            (0.108, 0.068),
            (0.105, 0.075),
            (0.001, 0.075),
        ],
        28,
        Vec3::ZERO,
        along,
    );
    for k in 0..5_u8 {
        let a = f32::from(k) / 5.0 * TAU;
        let way = Vec3::new(a.cos(), a.sin(), 0.0);
        drum.rod(
            way * 0.02 + Vec3::Z * 0.078,
            way * 0.09 + Vec3::Z * 0.078,
            0.009,
            8,
        );
    }
    drum.turned(
        &[
            (0.001, -0.095),
            (0.024, -0.095),
            (0.026, 0.09),
            (0.001, 0.09),
        ],
        14,
        Vec3::ZERO,
        Quat::from_rotation_x(FRAC_PI_2),
    );
    let drum = drum.spawn(scene, iron, "shutter-drum", here(DRUM));
    let mut coil = Parts::new();
    for k in 0..4_u8 {
        let z = -0.042 + 0.028 * f32::from(k);
        coil.ring(DRUM + Vec3::Z * z, Vec3::Z, COIL, 0.0128);
    }
    coil.spawn(scene, hemp, "shutter-coil", here(Vec3::ZERO));
    Shutter { slats, foot, drum }
}

impl Shutter {
    /// Puts it `up` so far, `0.0..=1.0`.
    pub fn draw(self, scene: &mut Scene, up: f32) {
        if let Some(mut foot) = scene.node_mut_by_id(self.foot) {
            foot.set_position(DOOR.with_y(RISE * up) + Vec3::X * HANGS);
        }
        if let Some(mut drum) = scene.node_mut_by_id(self.drum) {
            drum.set_rotation(Quat::from_rotation_z(-up * RISE / COIL));
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.slats) {
            mesh.refit_matrices(|index, matrix| *matrix = slat_at(index as u8, up));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_covers_the_door_when_it_is_down_and_clears_it_when_it_is_up() {
        let lowest = |up: f32| {
            (0..SLATS)
                .map(|row| slat_at(row, up).w_axis.y)
                .fold(f32::MAX, f32::min)
        };
        let highest = slat_at(SLATS - 1, 0.0).w_axis.y + slat_pitch() * 0.5;
        assert!(highest > TOP, "{highest}");
        assert!(lowest(0.0) < 0.1);
        assert!(lowest(1.0) > TOP - 0.05, "{}", lowest(1.0));
        // What is wound up stays inside the hood.
        for row in 0..SLATS {
            let at = slat_at(row, 1.0).w_axis;
            assert!(at.x < DOOR.x + 0.3 && at.y < FOOT + 0.31, "{at}");
        }
    }
}
