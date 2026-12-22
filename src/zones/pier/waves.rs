//! The painted sea: breakers of plywood on rollers, row behind row, and the black drapes of the
//! studio, whose folds run out into them.

use relic::prelude::*;

use super::plan::{CLOTH, DRAPE, EDGE, FLOOR, HALL, PIECE, REST, ROWS, ease};
use super::shell::{Set, Skins};
use super::state::Pier;
use crate::interact::kit::Parts;
use crate::zone::Collider;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// The curve of a breaker, `s` from its foot to its lip: how far forward, and how high.
fn curl(s: f32) -> (f32, f32) {
    let z = 0.62 - 1.25 * s + 0.35 * s * s + 1.05 * ease(0.62, 1.08, s) * (s - 0.5);
    let y = 0.1 + 1.28 * (s * 1.3).min(1.0).powf(0.9) * (1.0 - 0.16 * ease(0.8, 1.0, s));
    (z, y)
}

/// How high the lip of a piece stands over the troughs, `u` across it: two breakers to a piece, a long
/// back each and a steep front, which meet the next piece in a trough.
fn lip(u: f32) -> f32 {
    let w = (u * 2.0).fract();
    let up = ease(0.0, 0.8, w).powf(1.3);
    up * (1.0 - ease(0.84, 1.0, w))
}

/// The point of the face at `(u, s)`, across and up. The breakers lean over their steep side.
fn point(u: f32, s: f32) -> Vec3 {
    let (z, y) = curl(s);
    let up = lip(u.min(0.9999)) * s * s;
    let over = 0.15 * up * ease(0.72, 1.0, s) * ease(0.35, 0.8, (u * 2.0).fract());
    v((u - 0.5) * PIECE + over, y * (0.86 + 0.34 * up), z)
}

/// The painted face of one piece.
fn face() -> MeshData {
    let mut parts = Parts::new();
    parts.sheet(32, 9, |u, s| (point(u, s), [u * 1.7, -s * 1.75]));
    parts.mesh()
}

/// The lip, painted white, a finger thick, and the bare back.
fn back() -> MeshData {
    let mut parts = Parts::new();
    parts.sheet(32, 5, |u, s| {
        let at = point(1.0 - u, s) - v(0.0, 0.006, 0.018);
        (at, [u * PIECE, at.y])
    });
    // Ribs sawn to the curve, on a sledge.
    for x in [-0.42_f32, 0.42] {
        for side in [-1.0_f32, 1.0] {
            parts.sheet(1, 5, |a, s| {
                let s = s * 0.86;
                let (z, y) = curl(s);
                let deep = 0.42 * (1.0 - s) + 0.05;
                let a = if side > 0.0 { a } else { 1.0 - a };
                let p = v(x + side * 0.011, y - 0.01, z - 0.02 - deep * a);
                (p, [p.z, p.y])
            });
        }
        parts.cuboid(v(0.07, 0.07, 1.25), v(x, 0.12, 0.0), Quat::IDENTITY);
    }
    parts.cuboid(v(PIECE, 0.06, 0.05), v(0.0, 0.12, -0.55), Quat::IDENTITY);
    for z in [-0.4_f32, 0.38] {
        parts.rod(
            v(-PIECE * 0.5, 0.045, z),
            v(PIECE * 0.5, 0.045, z),
            0.045,
            6,
        );
    }
    parts.mesh()
}

/// The breakers: their two sheets, and where each piece belongs.
#[derive(Clone, Debug)]
pub struct Waves {
    pub nodes: [NodeId; 2],
    pieces: Vec<(Vec3, f32)>,
}

impl Waves {
    /// Builds them.
    pub fn build(scene: &mut Scene, skins: &Skins) -> Self {
        let mut pieces = Vec::new();
        for (row, (z, from, to)) in ROWS.iter().enumerate() {
            let count = ((to - from) / PIECE).round() as u8;
            for k in 0..count {
                let x = from + (f32::from(k) + 0.5) * (to - from) / f32::from(count);
                pieces.push((v(x, FLOOR, *z), row as f32));
            }
        }
        let place = |(at, _): &(Vec3, f32)| Mat4::from_translation(*at);
        let mut add = |mesh: MeshData, skin: StandardMaterial, name: &str| {
            let mut all = InstancedMesh::from_matrices(
                Geometry::custom(mesh),
                skin,
                pieces.iter().map(place),
            );
            all.name = name.into();
            scene.add_instanced_mesh(all)
        };
        let nodes = [
            add(face(), skins.waves.with_double_sided(false), "waves"),
            add(back(), skins.ply, "waves-back"),
        ];
        Self { nodes, pieces }
    }

    /// Rocks them, and lets them go under where the water comes.
    pub fn draw(&self, scene: &mut Scene, pier: &Pier) {
        let t = pier.time;
        let gust = 1.0 + pier.wind.blows;
        let place = |index: usize| {
            let (home, row) = self.pieces[index];
            // The first wave gets under it, tips it back and goes over it.
            let (tips, sunk) = pier.sunk(home.x, home.z);
            let phase = t * 0.75 * (0.8 + 0.2 * gust) + row * 2.2 + home.x * 0.05;
            let at =
                home + v(
                    0.0,
                    0.05 * gust * (phase * 1.0 + home.x * 0.9).sin(),
                    0.15 * gust * phase.sin(),
                ) + Vec3::Y * (0.34 * tips - 1.9 * sunk);
            let lean = Quat::from_rotation_x(0.06 * gust * phase.cos() - 0.75 * tips - 0.6 * sunk);
            let shown = if sunk > 0.995 { 0.0 } else { 1.0 };
            Mat4::from_scale_rotation_translation(Vec3::splat(shown), lean, at)
        };
        for node in self.nodes {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.update_matrices(|index, matrix| *matrix = place(index));
            }
        }
    }
}

/// The part of a drape that hangs down the wall.
const HANG: f32 = 0.62;

/// How the drape hangs at `(along the wall, down)`: the way out from the wall, and the height.
fn drape(side: f32, z: f32, k: f32) -> Vec3 {
    let folds = 0.12 * (z * 6.1).sin() + 0.05 * (z * 14.3 + 1.0).sin();
    // Down the wall, then in a bend out over the floor, where the folds are waves.
    if k < HANG {
        let h = k / HANG;
        let y = 7.6 - (7.6 - 0.55) * h;
        let spread = 1.0 + 0.5 * h;
        return v(
            side * (HALL - 0.42 - (folds * spread + 0.05) - 0.15 * h * h),
            y,
            z,
        );
    }
    let h = (k - HANG) / (1.0 - HANG);
    let out = 0.62 + (HALL - DRAPE + 0.35 - 0.62) * (1.0 - (1.0 - h) * (1.0 - h)).max(h * 0.9);
    let swell = folds * 1.5 * (1.0 - h) + 0.16 * h * (z * 1.45 + h * 1.6).sin();
    let y = 0.55 * (1.0 - h).powi(3) + (REST - 0.02) * (1.0 - (1.0 - h).powi(3)) + swell * h.sqrt();
    let y = y - 0.75 * ease(0.8, 1.0, h);
    v(side * (HALL - out - folds * (1.0 - h) * 0.6), y, z)
}

/// Hangs the drapes.
pub fn drapes(set: &mut Set<'_>) {
    let cloth = set
        .skins
        .canvas
        .with_color_hex(0x23252b)
        .with_roughness(0.78)
        .with_double_sided(true);
    for side in [-1.0_f32, 1.0] {
        for (a, b) in [(-13.7_f32, -1.0_f32), (-1.0, 11.7)] {
            // What lies on the floor is still there today; what hung over it has come down.
            for (name, from, to, rows) in
                [("film-drape", 0.0, HANG, 7), ("drape-foot", HANG, 1.0, 14)]
            {
                let mut sheet = Parts::new();
                sheet.sheet(150, rows, |u, k| {
                    // Facing into the hall on either side.
                    let z = if side > 0.0 {
                        a + (b - a) * u
                    } else {
                        b + (a - b) * u
                    };
                    let k = from + (to - from) * k;
                    (drape(side, z, k), [z, k * 9.0])
                });
                let node = set.trim(sheet, cloth, name);
                if let Some(mesh) = set.scene.mesh_mut(node) {
                    mesh.cast_shadow = false;
                }
            }
        }
        let mut rail = Parts::new();
        let x = side * (HALL - 0.42);
        rail.rod(v(x, 7.63, -13.7), v(x, 7.63, EDGE - 0.3), 0.03, 8);
        for k in 0..6_u8 {
            let z = -13.0 + 4.75 * f32::from(k);
            rail.rod(v(x, 7.63, z), v(x, 8.6, z), 0.014, 6);
        }
        let iron = set.skins.iron;
        set.trim(rail, iron, "drape-rail");
        // The heap is stepped as it rises, and a wall where it goes up steeply.
        for (from, to, top) in [
            (DRAPE + 0.1, HALL - 1.25, REST + 0.1),
            (HALL - 1.25, HALL - 0.75, 0.0),
            (HALL - 0.75, HALL, 14.0),
        ] {
            set.colliders.push(Collider::aabb(
                v(side * from, FLOOR, CLOTH),
                v(side * to, top, EDGE),
            ));
        }
    }
}

/// How many of the waves are left today.
pub const FALLEN: usize = 12;

/// Where they are, how they are turned and how they lean, and how high their feet are.
const LIES: [(f32, f32, f32, f32, f32); FALLEN] = [
    (-6.9, 9.6, 0.5, -0.12, 0.0),
    (-5.3, 9.9, 0.1, 0.25, 0.0),
    (-6.6, 4.6, 2.5, -1.25, 0.35),
    (-4.9, 1.2, -0.5, 0.1, 0.0),
    (-6.9, -5.4, 0.9, 0.05, 0.0),
    (-5.7, -6.0, 0.2, -1.38, 0.4),
    (-3.3, -9.8, -0.2, 0.0, 0.0),
    (-2.0, -9.6, 0.15, 0.18, 0.0),
    (4.6, 9.3, -0.3, 0.0, 0.0),
    (6.0, 9.0, 0.35, -0.2, 0.0),
    (5.2, 3.4, 1.9, -1.3, 0.38),
    (6.9, 1.7, -0.7, 0.08, 0.0),
];

/// Higher than anybody gets with a jump and a step.
pub const CLIMBS: f32 = 1.3;

/// What is left of the waves today: a few on their faces, a few still up, none of them in a row.
/// Returns what is solid about them.
pub fn wrecks(set: &mut Set<'_>) -> Vec<Collider> {
    let mut solid = Vec::new();
    let (mesh, bones) = (face(), back());
    let mut painted = Parts::new();
    let mut bare = Parts::new();
    for (x, z, yaw, lean, y) in LIES {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(lean);
        let at = Mat4::from_rotation_translation(turn, v(x, FLOOR + y, z));
        painted.add(&mesh, at);
        bare.add(&bones, at);
        // The box round it as it leans. What still stands is too high to get onto.
        let leans = Quat::from_rotation_x(lean);
        let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
        for vertex in mesh.vertices.iter().chain(&bones.vertices) {
            let p = leans * Vec3::from(vertex.pos) + Vec3::Y * y;
            (low, high) = (low.min(p), high.max(p));
        }
        low.y = 0.0;
        high.y = if y == 0.0 {
            high.y.max(CLIMBS)
        } else {
            // One on its back is a low heap: only its sledge sticks up out of it.
            high.y.min(0.45)
        };
        let middle = Quat::from_rotation_y(yaw) * ((low + high) * 0.5);
        solid.push(Collider::cuboid_yaw(
            v(x, FLOOR, z) + middle,
            high - low,
            yaw,
        ));
    }
    let faded = set
        .skins
        .waves
        .with_color_hex(0xc9c4b4)
        .with_double_sided(true);
    set.put(painted, faded, "today-waves");
    let ply = set.skins.ply.with_color_hex(0xa89c88);
    set.trim(bare, ply, "today-waves-back");
    solid
}
