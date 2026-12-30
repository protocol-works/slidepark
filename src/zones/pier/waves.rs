//! The painted sea: breakers of plywood on rollers, row behind row, and the black drapes of the
//! studio, whose folds run out into them.

use std::sync::Arc;

use relic::prelude::*;

use super::plan::{CLOTH, DRAPE, EDGE, FLOOR, HALL, PIECE, POT, REST, ROWS, ease};
use super::shell::{Set, Skins};
use super::state::Pier;
use crate::interact::kit::Parts;
use crate::interact::things::unshadowed;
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
        // Theatrical backstage timber diagonal brace from mid-rib down to rear sledge runner.
        let (rz, ry) = curl(0.62);
        parts.rod(v(x, ry - 0.04, rz - 0.14), v(x, 0.13, -0.52), 0.022, 6);
        // Wooden axle pillow blocks holding the rollers under the sledge runners.
        for z in [-0.4_f32, 0.38] {
            parts.cuboid(v(0.09, 0.06, 0.11), v(x, 0.08, z), Quat::IDENTITY);
        }
    }
    // Horizontal cross-batten stiffening the two ribs behind the plywood face.
    let (bz, by) = curl(0.54);
    parts.cuboid(v(1.06, 0.055, 0.032), v(0.0, by - 0.02, bz - 0.18), Quat::IDENTITY);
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

    /// How the piece of `row` that stands at `home` lies now.
    pub fn lies(pier: &Pier, home: Vec3, row: f32) -> Mat4 {
        let t = pier.time;
        // When the water comes it knocks against all of them.
        let gust = 1.0 + pier.wind.blows + 1.6 * pier.knocks();
        // The first wave gets under it, tips it back and goes over it.
        let (tips, sunk) = pier.sunk(home.x, home.z);
        let phase = t * 0.75 * (0.8 + 0.2 * (1.0 + pier.wind.blows)) + row * 2.2 + home.x * 0.05;
        let jolt = pier.knocks() * (t * 7.0 + row * 1.7 + home.x * 1.3).sin();
        let at =
            home + v(
                0.0,
                0.05 * gust * (phase + home.x * 0.9).sin() + 0.045 * jolt,
                0.15 * gust.min(2.4) * phase.sin(),
            ) + Vec3::Y * (0.34 * tips - 1.9 * sunk);
        let lean = 0.06 * gust * phase.cos() + 0.05 * jolt - 0.75 * tips - 0.6 * sunk;
        Mat4::from_rotation_translation(Quat::from_rotation_x(lean), at)
    }

    /// How far forward the painted face of a piece is `y` over its foot.
    pub fn face_at(y: f32) -> f32 {
        let s = (0..24)
            .map(|k| f32::from(k as u8) / 24.0)
            .find(|s| curl(*s).1 >= y)
            .unwrap_or(1.0);
        curl(s).0
    }

    /// Rocks them, and lets them go under where the water comes.
    pub fn draw(&self, scene: &mut Scene, pier: &Pier) {
        let place = |index: usize| {
            let (home, row) = self.pieces[index];
            let shown = if pier.sunk(home.x, home.z).1 > 0.995 {
                0.0
            } else {
                1.0
            };
            Self::lies(pier, home, row) * Mat4::from_scale(Vec3::splat(shown))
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

/// The foot of it as it lies today: it came down in heavy folds, one over the other, and its torn edge
/// has rolled over.
fn fallen(side: f32, z: f32, k: f32) -> Vec3 {
    let h = (k - HANG) / (1.0 - HANG);
    let mut p = drape(side, z, k);
    // Folds as they hung, down the heap and out over the floor: round backs and sharp creases. They
    // fan out on their way, and no two are as wide.
    let run = z + 0.30 * h * (z * 0.9).sin() + 0.10 * (h * 4.0 + z * 2.1).sin();
    let phase = run * 5.2 + 1.3 * (run * 0.83).sin() + 0.8 * (run * 2.3 + 0.7).sin();
    let back = phase.sin().abs().powf(0.6);
    let deep = 0.55 + 0.45 * (run * 1.13 + 2.0).sin();
    let lies = ease(0.0, 0.10, h) * (1.0 - ease(0.80, 1.0, h));
    p.y += (0.23 * back * deep - 0.10) * lies;
    // Across them lie the two or three it fell in on itself.
    let heap = (h * 9.5 + 1.2 * (z * 0.7).sin() + 0.5 * (z * 1.9).cos()).sin();
    p.y += 0.055 * heap.max(-0.4) * lies;
    // The torn edge, a different length everywhere, leans out from the wall and hangs over.
    let rag = 0.5 + 0.5 * (z * 1.7).sin() * (z * 3.1 + 1.7).cos();
    let top = 1.0 - ease(0.0, 0.20, h);
    p.y -= (0.14 + 0.30 * rag) * top;
    p.x -= side
        * 0.20
        * (h / 0.20 * std::f32::consts::PI)
            .clamp(0.0, std::f32::consts::PI)
            .sin();
    p.y -= 0.16 * (1.0 - ease(0.0, 0.07, h));
    // Towards the end it thins out and lies flat, in tongues.
    let end = ease(1.0, 0.0, 11.7 - z);
    let tongue = 0.7 * (0.5 + 0.5 * (h * 11.0).sin()) * end;
    p.z -= tongue;
    p.y += (FLOOR + 0.03 + 0.05 * rag - p.y) * end * 0.8;
    p
}

/// Ropes that came down with it, over the folds and out into the tank: where each begins along the
/// wall, which side, and how far along it goes.
const ROPES: [(f32, f32, f32); 5] = [
    (-1.0, 9.3, -3.4),
    (-1.0, 2.6, 2.7),
    (-1.0, -8.2, 3.6),
    (1.0, 8.4, -4.2),
    (1.0, -2.4, 3.1),
];

/// Lays them down.
fn ropes(set: &mut Set<'_>) {
    let mut rope = Parts::new();
    for (index, (side, from, long)) in ROPES.into_iter().enumerate() {
        let n = index as f32;
        let line: Vec<Vec3> = (0..=44)
            .map(|k| {
                let t = k as f32 / 44.0;
                // Down the heap in loops, and its end on the floor.
                let z = from + long * t + 0.34 * (t * 15.0 + n).sin() * (1.0 - t * 0.5);
                let h = (0.10 + 0.95 * t + 0.10 * (t * 21.0 + n * 2.0).cos()).min(1.6);
                if h < 0.9 {
                    fallen(side, z, HANG + (1.0 - HANG) * h) + Vec3::Y * 0.03
                } else {
                    let edge = fallen(side, z, HANG + (1.0 - HANG) * 0.9);
                    let down = ease(0.9, 1.15, h);
                    let y = (edge.y + 0.03) * (1.0 - down) + (FLOOR + 0.022) * down;
                    v(edge.x - side * (h - 0.9) * 1.3, y, z)
                }
            })
            .collect();
        rope.bent(&line, 0.019, 6);
    }
    let hemp = StandardMaterial::from_hex(0x9c8357)
        .with_roughness(0.92)
        .with_rim(0.0);
    let node = set.trim(rope, hemp, "today-rope");
    unshadowed(set.scene, node);
}

/// Hangs the drapes.
pub fn drapes(set: &mut Set<'_>) {
    let cloth = set
        .skins
        .canvas
        .with_color_hex(0x23252b)
        .with_roughness(0.78)
        .with_double_sided(true);
    // Eighty-nine years of dust and sun.
    let dusty = (set.skins.canvas)
        .with_color_hex(0xa3a4a8)
        .with_normal_scale(0.35)
        .with_double_sided(true);
    ropes(set);
    for side in [-1.0_f32, 1.0] {
        for (a, b) in [(-13.7_f32, -1.0_f32), (-1.0, 11.7)] {
            // What lies on the floor is still there today; what hung over it has come down.
            for (name, from, to, rows) in [
                ("film-drape", 0.0, HANG, 7),
                ("film-drape-foot", HANG, 1.0, 14),
                ("today-drape-foot", HANG, 1.0, 26),
            ] {
                let today = name == "today-drape-foot";
                let mut sheet = Parts::new();
                sheet.sheet(if today { 270 } else { 150 }, rows, |u, k| {
                    // Facing into the hall on either side.
                    let z = if side > 0.0 {
                        a + (b - a) * u
                    } else {
                        b + (a - b) * u
                    };
                    let k = from + (to - from) * k;
                    let at = if today {
                        fallen(side, z, k)
                    } else {
                        drape(side, z, k)
                    };
                    // Two metres and a half of it lie in the heap.
                    let down = if today { (k - HANG) * 6.6 } else { k * 9.0 };
                    (at, [z, down])
                });
                let node = if today {
                    set.put(sheet, dusty, name)
                } else {
                    set.trim(sheet, cloth, name)
                };
                unshadowed(set.scene, node);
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
                v(side * to, top, 10.95),
            ));
        }
    }
}

/// How many of the waves are left today.
pub const FALLEN: usize = 13;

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
    // On the place of the pot of paint.
    (1.6, 9.75, 0.35, -1.12, 0.3),
];

/// The drapes came down on these: no more than their tips stick out, over what is solid of the heap.
const BURIED: [(f32, f32, f32, f32, f32); 5] = [
    (-8.35, 7.3, 1.15, -0.30, 0.18),
    (-8.45, -2.2, 1.9, 0.22, 0.10),
    (8.40, 5.3, -1.25, -0.22, 0.22),
    (8.30, -4.6, -1.7, 0.30, 0.12),
    (8.45, -9.3, -1.1, -0.35, 0.15),
];

/// What is solid about one piece: its face, its ribs and what is between them, and its sledge.
fn hull() -> MeshData {
    let mut parts = Parts::new();
    let deep = |s: f32| 0.42 * (1.0 - s) + 0.06;
    let behind = |u: f32, s: f32| point(u, s) - Vec3::Z * deep(s);
    parts.sheet(12, 6, |u, s| (point(u, s), [u, s]));
    parts.sheet(12, 6, |u, s| (behind(1.0 - u, s), [u, s]));
    parts.sheet(12, 1, |u, k| {
        (point(u, 1.0) - Vec3::Z * (deep(1.0) * k), [u, k])
    });
    parts.sheet(1, 6, |k, s| {
        (point(1.0, s) - Vec3::Z * (deep(s) * k), [k, s])
    });
    parts.sheet(1, 6, |k, s| {
        (point(0.0, s) - Vec3::Z * (deep(s) * (1.0 - k)), [k, s])
    });
    parts.cuboid(v(PIECE, 0.14, 1.25), v(0.0, 0.07, 0.0), Quat::IDENTITY);
    parts.mesh()
}

/// What is left of the waves today: a few on their faces, a few still up, none of them in a row.
/// Returns what is solid about them.
pub fn wrecks(set: &mut Set<'_>) -> Vec<Collider> {
    let mut solid = Vec::new();
    let (mesh, bones, hull) = (face(), back(), Arc::new(hull()));
    let mut painted = Parts::new();
    let mut bare = Parts::new();
    for (index, (x, z, yaw, lean, y)) in LIES.into_iter().chain(BURIED).enumerate() {
        let turn = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(lean);
        let at = Mat4::from_rotation_translation(turn, v(x, FLOOR + y, z));
        painted.add(&mesh, at);
        bare.add(&bones, at);
        if index >= FALLEN {
            continue;
        }
        solid.push(Collider::Mesh {
            mesh: hull.clone(),
            position: v(x, FLOOR + y, z),
            rotation: turn,
            scale: Vec3::ONE,
        });
    }
    // One gets no paint out of what lies under it.
    if let Some(last) = solid.last_mut() {
        *last = Collider::cuboid_yaw(v(POT.x, FLOOR + 0.31, POT.z), v(1.1, 0.62, 0.9), 0.35);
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
