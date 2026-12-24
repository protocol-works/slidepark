//! The two long walls, from the doors to where the office and the slide are. When the windows have lifted out of them
//! their brick comes away as well, in blocks, bay after bay: most of it sinks away beside the floor, and the rest goes
//! round with the tunnel. The piers stay and carry the trusses, and so does the foot of the walls, as high as the sills.
//!
//! The blocks are three bricks long and six rows high, with teeth at their ends, and lie in the bond of the wall.

use std::f32::consts::TAU;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::super::shell::{WINDOW_HALF, WINDOW_SILL, WINDOW_SPRING};
use super::super::super::{HALF_L, HALF_W, WALL_T};
use super::super::state::ease;
use super::super::tunnel::{TURNS, leaves_wall, middle};
use super::cut::{self, Triangle};
use super::gable::{HIGH, JOINTS, LONG, glows, papered};

/// How long a bay is, and which of them go: on the west side all but the two by the slide, and on the other all before
/// the bell and the office.
const BAY: f32 = 5.0;
const BAYS: usize = 6;
const ENDS: [f32; 2] = [10.0, 5.0];
/// Where the brick of the first bay begins, beside the pier in the corner.
const STARTS: f32 = -HALF_L + 0.75;
/// A block, and how many of the small ones make one each way.
const BLOCK: Vec2 = Vec2::new(LONG * 3.0, HIGH * 6.0);
/// The rows of blocks: from under the sills up to the eaves.
const ROWS: (i32, i32) = (3, 16);
/// Half as wide as a pier, with what of the wall stays behind it.
const PIER: f32 = 0.45;
/// How far from the middle the blocks go round, clear of the floor and of the windows.
const ROUNDS: (f32, f32) = (8.75, 0.35);

/// A piece of the wall on `side`: where its middle is, along the shed and up, and how large it is, in blocks.
#[derive(Clone, Copy, Debug)]
struct Piece {
    side: f32,
    z: f32,
    y: f32,
    size: f32,
}

impl Piece {
    /// The bay it is in.
    fn bay(&self) -> usize {
        ((self.z + HALF_L) / BAY).max(0.0) as usize
    }

    /// How far along the shed it is from the middle of the nearest pier.
    fn pier(&self) -> f32 {
        let off = (self.z + HALF_L) / BAY;
        (off - off.round()).abs() * BAY
    }

    /// How far it is from the edge of the window of its bay: less than nothing if it is in it.
    fn off(&self) -> f32 {
        let across = BAY * 0.5 - self.pier();
        if self.y > WINDOW_SPRING {
            Vec2::new(across, self.y - WINDOW_SPRING).length() - WINDOW_HALF
        } else {
            (across - WINDOW_HALF).max(WINDOW_SILL - self.y)
        }
    }

    fn roll(&self, salt: i32) -> f32 {
        let at = (self.z * 60.0).round() as i32 + (self.y * 60.0).round() as i32 * 1709;
        hash(at + if self.side > 0.0 { 40_009 } else { 0 }, salt)
    }

    /// Whether it stays where it is: behind the piers, under the sills, and here and there on them.
    fn stays(&self) -> bool {
        let low = self.y - WINDOW_SILL;
        self.pier() < PIER + 0.12
            || low < 0.0
            || (self.pier() < 1.15 && self.roll(1) < 0.42 - 0.03 * low)
            || (low < 0.5 && self.roll(1) < 0.55)
            || (low < 1.0 && self.roll(1) < 0.18)
    }

    /// When it lets go: after the window, those round that first.
    fn from(&self) -> f32 {
        let z = -HALF_L + BAY * (self.bay() as f32 + 0.5);
        leaves_wall(z) + 1.1 + (self.off().max(0.0) + 0.6 * self.roll(2)) / 0.75
    }

    /// Where it is built.
    fn at(&self) -> Vec3 {
        Vec3::new(self.side * (HALF_W + WALL_T * 0.5), self.y, self.z)
    }

    /// Where it is `t` seconds after the car let go. Nobody sees it while the wall of its bay is whole.
    fn place(&self, t: f32) -> Mat4 {
        let looks = Quat::from_rotation_y(if self.side > 0.0 { -1.0 } else { 1.0 } * TAU * 0.25);
        if t < breaks(self.bay()) {
            return Mat4::from_scale_rotation_translation(Vec3::ZERO, looks, self.at());
        }
        let gone = (t - self.from()).max(0.0);
        let size = Vec3::new(self.size, self.size, 1.0).lerp(Vec3::new(self.size, self.size, 0.36), ease(gone / 2.5));
        let round = Vec3::new(self.roll(3) - 0.5, self.roll(4) - 0.5, self.roll(5) - 0.5).normalize_or(Vec3::X);
        let spins = 0.08 + 0.24 * self.roll(6);
        let spin = Quat::from_axis_angle(round, spins * (gone - 2.0 * (1.0 - (-gone * 0.5).exp())));
        let out = Vec3::X * self.side * (0.75 + 0.5 * self.roll(7)) * ease(gone / 3.2);
        let at = if self.roll(8) < 0.58 {
            // Down beside the floor, as if through water.
            let sinks = (gone - 1.0).max(0.0);
            let pace = 0.9 + 1.1 * self.roll(9);
            let far = pace * (sinks - 2.0 * (1.0 - (-sinks * 0.5).exp()));
            self.at() + out - Vec3::Y * far
        } else {
            let k = ease(gone / 9.0);
            let on = Vec3::NEG_Z * (1.0 + 6.0 * self.roll(9)) * k;
            let z = (self.z + on.z).max(-HALF_L + 0.8);
            let from = self.at() + out;
            let off = (from - middle(self.z)).truncate();
            let turn = off.y.atan2(off.x) + ease(gone / 12.0) * gone * TAU / (TURNS * (0.85 + 0.5 * self.roll(10)));
            let far = off.length() + (ROUNDS.0 + ROUNDS.1 * self.roll(11) - off.length()) * k;
            middle(z).with_z(z) + (Vec2::from_angle(turn) * far).extend(0.0)
        };
        Mat4::from_scale_rotation_translation(size, spin * looks, at)
    }
}

/// When the wall of bay `bay` is no longer one piece: its window has just left.
fn breaks(bay: usize) -> f32 {
    leaves_wall(-HALF_L + BAY * (bay as f32 + 0.5)) + 0.9
}

/// All the pieces the walls fall into, with those that stay.
fn pieces() -> Vec<Piece> {
    let mut all = Vec::new();
    for (side, end) in [-1.0_f32, 1.0].into_iter().zip(ENDS) {
        let from = (STARTS / BLOCK.x).floor() as i32;
        let to = (end / BLOCK.x).ceil() as i32;
        for (row, k) in (ROWS.0..ROWS.1).flat_map(|row| (from..to).map(move |k| (row, k))) {
            let whole = Piece {
                side,
                z: JOINTS[0] + (k as f32 + 0.5) * BLOCK.x,
                y: (row as f32 + 0.5) * BLOCK.y,
                size: 1.0,
            };
            if whole.z < STARTS || whole.z > end {
                continue;
            }
            // Near the arch it is broken smaller.
            if whole.off() > 0.42 {
                all.push(whole);
                continue;
            }
            for (x, y) in [(-0.25, -0.25), (0.25, -0.25), (-0.25, 0.25), (0.25, 0.25)] {
                let small = Piece { z: whole.z + x * BLOCK.x, y: whole.y + y * BLOCK.y, size: 0.5, ..whole };
                if small.off() > 0.0 {
                    all.push(small);
                }
            }
        }
    }
    all
}

/// The shape of a block, whose picture is that of the wall `from` there on: its rows end by turns half a brick further
/// out and further in, so that it is held by the next.
fn shape(from: Vec2) -> MeshData {
    let mut all = Vec::new();
    for row in 0..6 {
        let teeth = if row % 2 == 0 { LONG * 0.25 } else { -LONG * 0.25 };
        let mesh = cut::block(Vec3::new(BLOCK.x, HIGH, WALL_T), |face, u, v| {
            let deep = if matches!(face, 0 | 1) { 1.0 } else { 0.4 };
            let at = from + Vec2::new(BLOCK.x * u + teeth, HIGH * ((5 - row) as f32 + 0.2 + (v - 0.2) * deep));
            at.to_array()
        });
        let to = Mat4::from_translation(Vec3::new(teeth, (row as f32 - 2.5) * HIGH, 0.0));
        all.push((mesh, to));
    }
    let mut parts = crate::interact::kit::Parts::new();
    for (mesh, to) in all {
        parts.add(&mesh, to);
    }
    parts.mesh()
}

pub struct Walls {
    /// All of the brick while it is whole, which is until the first bay breaks.
    unbroken: Vec<NodeId>,
    /// The brick of each bay while it is whole, and what is left of it after that.
    whole: Vec<Vec<NodeId>>,
    left: Vec<Vec<NodeId>>,
    /// The pieces, in two halves that have another part of the picture each.
    flocks: Vec<(NodeId, Vec<Piece>)>,
    own: [f32; 3],
}

/// Whether `triangle` belongs to one of the long walls, and is no pier.
fn of_wall(triangle: &Triangle) -> bool {
    let (low, high) = cut::reach(triangle);
    let near = low.x.abs().min(high.x.abs());
    let pier = high.x - low.x < 1e-3 && (near - HALF_W).abs() < 1e-3 && triangle[0].out.x * low.x > 0.0;
    near > HALF_W - 0.06 && !pier
}

impl Walls {
    /// Takes what goes out of `built`, the triangles of all the brick there is, and leaves the rest in it. The brick
    /// has the `look`.
    pub fn new(scene: &mut Scene, built: &mut Vec<Triangle>, look: StandardMaterial) -> Self {
        let (walls, rest): (Vec<Triangle>, Vec<Triangle>) = std::mem::take(built).into_iter().partition(of_wall);
        *built = rest;
        let mut bays: Vec<Vec<Triangle>> = vec![Vec::new(); BAYS];
        for one in &walls {
            let (low, high) = cut::reach(one);
            let end = ENDS[usize::from(low.x > 0.0)];
            for (from, to) in [(-1.0e3, STARTS), (end, 1.0e3)] {
                if low.z < to && high.z > from {
                    built.extend(cut::between_floor_cuts(one, [-1.0e3, 1.0e3, from, to]));
                }
            }
            for (bay, all) in bays.iter_mut().enumerate() {
                let from = (-HALF_L + BAY * bay as f32).max(STARTS);
                let to = (-HALF_L + BAY * (bay + 1) as f32).min(end);
                if from < to && low.z < to && high.z > from {
                    all.extend(cut::between_floor_cuts(one, [-1.0e3, 1.0e3, from, to]));
                }
            }
        }
        let mut add = |all: &[Triangle], name: &str| -> Vec<NodeId> {
            (cut::meshes(all).into_iter())
                .map(|mesh| {
                    let mesh = Mesh::new(Geometry::custom(mesh), look).with_name(name).with_pickable(false);
                    let node = scene.add(mesh);
                    scene.set_visible(node, false);
                    node
                })
                .collect()
        };
        let unbroken = add(&bays.concat(), "late-long-walls");
        let whole = bays.iter().map(|all| add(all, "late-long-wall")).collect();
        let (stay, go): (Vec<Piece>, Vec<Piece>) = pieces().into_iter().partition(Piece::stays);
        let left = (0..BAYS)
            .map(|bay| {
                let all: Vec<Triangle> = stay.iter().filter(|piece| piece.bay() == bay).flat_map(Piece::stands).collect();
                add(&all, "late-long-wall-left")
            })
            .collect();
        let mut halves = [Vec::new(), Vec::new()];
        for piece in go {
            halves[usize::from(piece.roll(12) < 0.5)].push(piece);
        }
        let flocks = (halves.into_iter().zip([Vec2::new(JOINTS[0], 0.0), Vec2::new(JOINTS[0] + 2.0 * LONG, HIGH * 20.0)]))
            .map(|(all, from)| {
                let places = all.iter().map(|piece: &Piece| piece.place(0.0));
                let mut mesh = InstancedMesh::from_matrices(Geometry::custom(shape(from)), look, places)
                    .with_name("late-blocks")
                    .with_cast_shadow(false)
                    .with_pickable(false)
                    .with_reflect_in_mirrors(false)
                    .with_frustum_culled(false);
                for (index, piece) in all.iter().enumerate() {
                    mesh.set_color_at(index, [0.88 + 0.24 * piece.roll(13); 3]);
                }
                let node = scene.add_instanced_mesh(mesh);
                scene.set_visible(node, false);
                (node, all)
            })
            .collect();
        Self { unbroken, whole, left, flocks, own: look.color }
    }

    /// Shows them as they are `t` seconds after the car let go, or not at all in the other years.
    pub fn draw(&self, scene: &mut Scene, t: Option<f32>) {
        let begun = t.is_some_and(|t| t >= breaks(0));
        for node in &self.unbroken {
            scene.set_visible(*node, t.is_some() && !begun);
        }
        for (bay, (whole, left)) in self.whole.iter().zip(&self.left).enumerate() {
            let broken = t.is_some_and(|t| t >= breaks(bay));
            for node in whole {
                scene.set_visible(*node, begun && !broken);
            }
            for node in left {
                scene.set_visible(*node, broken);
            }
        }
        let t = t.filter(|t| *t >= breaks(0));
        for (k, (node, all)) in self.flocks.iter().enumerate() {
            scene.set_visible(*node, t.is_some());
            if let Some(t) = t {
                glows(scene, *node, self.own, k, t);
            }
            if let (Some(t), Some(mesh)) = (t, scene.instanced_mesh_mut(*node)) {
                mesh.refit_matrices(|index, matrix| {
                    if let Some(piece) = all.get(index) {
                        *matrix = piece.place(t);
                    }
                });
            }
        }
    }
}

impl Piece {
    /// Its six sides, where it stays.
    fn stands(&self) -> Vec<Triangle> {
        let half = BLOCK * 0.5 * self.size;
        let low = (self.y - half.y).max(1.5);
        let (z0, z1, y1) = (self.z - half.x, self.z + half.x, self.y + half.y);
        let (x0, x1) = (self.side * HALF_W, self.side * (HALF_W + WALL_T));
        let mut all = Vec::new();
        for x in [x0, x1] {
            let round = [(z0, low), (z1, low), (z1, y1), (z0, y1)];
            let facing = Vec3::X * if x == x0 { -self.side } else { self.side };
            cut::square(&mut all, round.map(|(z, y)| Vec3::new(x, y, z)), round.map(|(z, y)| papered(z, y)), facing);
        }
        let mut edge = |a: (f32, f32), b: (f32, f32), facing: Vec3| {
            let p = |x: f32, (z, y): (f32, f32)| Vec3::new(x, y, z);
            // Where it broke there are bricks and mortar all through.
            let long = (a.0 - b.0).abs() + (a.1 - b.1).abs();
            let uv = if a.0 == b.0 {
                [(0.0, a.1), (0.0, b.1), (WALL_T, b.1), (WALL_T, a.1)].map(|(z, y)| papered(self.z + z, y))
            } else {
                [(0.0, 0.0), (long, 0.0), (long, WALL_T), (0.0, WALL_T)].map(|(z, y)| papered(z0 + z, y))
            };
            cut::square(&mut all, [p(x0, a), p(x0, b), p(x1, b), p(x1, a)], uv, facing);
        };
        edge((z0, y1), (z1, y1), Vec3::Y);
        edge((z0, low), (z0, y1), Vec3::NEG_Z);
        edge((z1, low), (z1, y1), Vec3::Z);
        all
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::super::EAVES;
    use super::*;

    #[test]
    fn no_block_comes_in_or_goes_through_the_floor() {
        let mut goes = 0;
        for piece in pieces().iter().filter(|piece| !piece.stays()) {
            goes += 1;
            let mut was = piece.at();
            for tick in 0..500 {
                let t = breaks(piece.bay()) + tick as f32 * 0.1;
                let at = piece.place(t).w_axis.truncate();
                assert!(at.x.abs() > HALF_W + 0.1 || !(-0.8..EAVES).contains(&at.y), "{piece:?} at {at}");
                assert!(at.distance(was) < 0.25, "{piece:?} jumps {} m at {t}", at.distance(was));
                was = at;
            }
        }
        assert!((500..2600).contains(&goes), "{goes} pieces");
    }

    #[test]
    fn a_wall_breaks_when_its_window_has_left_it() {
        for piece in pieces().iter().filter(|piece| !piece.stays()) {
            assert!(piece.from() > breaks(piece.bay()), "{piece:?}");
            assert!(piece.from() < 20.0, "{piece:?} waits until {}", piece.from());
        }
    }
}
