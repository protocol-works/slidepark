//! The roof of the late tram opens: its boards lift off the hoops, first those along the ridge, and hang over the car
//! like the petals of a flower, so that whoever is in it looks up into the wheels and the stars. Hoops, lamps and
//! straps stay. When the bell calls they settle again: the ride has a roof.

use relic::core::math::hash;
use relic::prelude::*;

use super::super::tram::{BULKHEAD, CROWN, EAVE, roof_section};
use super::super::{TRACKS, TRAM_Z};
use super::apart::{DONE, cut};
use super::state::ease;
use crate::shared::Shared;

/// When the first of them lifts, in seconds after the car let go, when the last lies again, and how long one takes.
const OPENS: f32 = 9.6;
pub const SHUTS: f32 = DONE + 0.4;
const TAKES: f32 = 4.2;
/// Boards across, and lengths of them in the saloon.
const ACROSS: usize = 12;
const LENGTHS: usize = 2;
/// How thick the canvas is with its board, and the paint under it.
const THICK: (f32, f32) = (0.030, 0.018);

/// One board.
#[derive(Clone, Copy, Debug)]
struct Board {
    /// Its middle on the roof, its turn there, and its size.
    at: Vec3,
    roll: f32,
    wide: f32,
    long: f32,
    /// To which side of the ridge it is, and how far from that, `0.0..=1.0`.
    side: f32,
    out: f32,
    own: f32,
}

impl Board {
    /// Where it is `t` seconds after the car let go, but for how high that hangs.
    fn place(&self, t: f32) -> (Vec3, Quat) {
        let late = 1.5 * self.out + 0.5 * self.own;
        let up = ease((t - OPENS - late) / TAKES) * (1.0 - ease((t - SHUTS - 1.0 + late * 0.6) / TAKES));
        // Off the hoops first, and then aside.
        let aside = ease((up - 0.12) / 0.88);
        let away = Vec3::new(self.side * (0.75 + 0.75 * self.out), 1.9 - 1.0 * self.out + 0.35 * self.own, 0.0);
        let along = (self.at.z - TRAM_Z).signum() * (0.25 + 0.30 * self.own);
        let bob = 0.05 * (t * (0.5 + 0.2 * self.own) + self.own * 6.0).sin() * up;
        let at = self.at + Vec3::new(away.x * aside, away.y * up + bob, along * aside);
        let turn = Quat::from_rotation_z(self.roll - self.side * (0.75 + 0.45 * self.own) * aside)
            * Quat::from_rotation_y(0.16 * (self.own - 0.5) * aside)
            * Quat::from_rotation_x(0.14 * (hash((self.own * 1.0e4) as i32, 5) - 0.5) * aside);
        (at, turn)
    }
}

fn boards() -> Vec<Board> {
    // Rounded, its last point has no height: that is the one of the eave.
    let ring = roof_section(0.0, 1.0, 0.0).into_iter();
    let ring: Vec<Vec3> = ring.map(|p| if p.y.is_finite() { p } else { p.with_y(EAVE) }).collect();
    let long = BULKHEAD * 2.0 / LENGTHS as f32;
    let mut all = Vec::new();
    for (k, pair) in ring.windows(2).enumerate().take(ACROSS) {
        let way = pair[1] - pair[0];
        let middle = (pair[0] + pair[1]) * 0.5;
        for length in 0..LENGTHS {
            let z = -BULKHEAD + long * (length as f32 + 0.5);
            let out = ((k as f32 + 0.5) / ACROSS as f32 * 2.0 - 1.0).abs();
            all.push(Board {
                at: Vec3::new(TRACKS[1] + middle.x, middle.y - 0.018, TRAM_Z + z),
                roll: way.y.atan2(way.x),
                wide: way.length() + 0.006,
                long: long - 0.012,
                side: if k * 2 < ACROSS { -1.0 } else { 1.0 },
                out,
                own: hash((k * 7 + length) as i32, 1204),
            });
        }
    }
    all
}

pub struct Lid {
    /// The meshes of the car that have some of the roof in them, and what is left of them without it.
    whole: Vec<NodeId>,
    rest: Vec<NodeId>,
    /// The outermost board on the right, which the roof of the first lap has never had.
    pub eave: NodeId,
    /// The boards: their canvas, and their paint.
    boards: [NodeId; 2],
    all: Vec<Board>,
    open: Shared<bool>,
}

/// Whether `triangle`, which lies in the saloon, is of the roof: canvas or ceiling, or if it is of `wood`, the planks on
/// top of that. The hoops are of wood as well, and stay.
fn of_roof(triangle: &cut::Triangle, wood: bool) -> bool {
    let (low, high) = cut::reach(triangle);
    // The rail along the windows ends where the roof begins, and is flat on top.
    let rail = high.y - low.y < 1e-3 && low.y < EAVE + 0.01;
    !rail && low.y > if wood { CROWN } else { EAVE - 0.06 }
}

impl Lid {
    /// Finds the roof in the meshes at `car`.
    pub fn new(scene: &mut Scene, car: &[Vec<NodeId>; 3]) -> Self {
        let mut rest = Vec::new();
        let mut looks = Vec::new();
        for (which, node) in car.iter().enumerate().flat_map(|(which, all)| all.iter().map(move |node| (which, node))) {
            let Some(look) = scene.meshes().iter().find(|mesh| mesh.node == *node).map(|mesh| mesh.material) else {
                continue;
            };
            looks.push(look);
            let mut left = Vec::new();
            for one in cut::triangles(scene, *node) {
                let (low, high) = cut::reach(&one);
                if low.y < EAVE - 0.06 {
                    left.push(one);
                    continue;
                }
                let bounds = [TRAM_Z - BULKHEAD, TRAM_Z + BULKHEAD];
                for (from, to) in [(-1.0e3, bounds[0]), (bounds[0], bounds[1]), (bounds[1], 1.0e3)] {
                    if low.z < to && high.z > from {
                        let within = from == bounds[0];
                        let some = cut::between_floor_cuts(&one, [-1.0e3, 1.0e3, from, to]);
                        left.extend(some.into_iter().filter(|part| !(within && of_roof(part, which == 1))));
                    }
                }
            }
            for mesh in cut::meshes(&left) {
                let mesh = Mesh::new(Geometry::custom(mesh), look)
                    .with_name("late-car-open")
                    .with_cast_shadow(false)
                    .with_pickable(false);
                let node = scene.add(mesh);
                scene.set_visible(node, false);
                rest.push(node);
            }
        }
        let all = boards();
        // The first of them is painted, and the last covered with canvas.
        let ceiling = looks.first().copied().unwrap_or_default();
        let canvas = looks.last().copied().unwrap_or_default();
        let boards = [(canvas, THICK.0, false), (ceiling, THICK.1, true)].map(|(look, thick, painted)| {
            let shape = cut::block(Vec3::ONE, |_, u, v| {
                // The paint over the windows, on the sheet of the sides; the canvas is in metres.
                if painted { [0.05 + 0.6 * v, 0.012 + 0.05 * u] } else { [u * 0.3, v * 3.7] }
            });
            let mesh = InstancedMesh::new(Geometry::custom(shape), look, all.len())
                .with_name(if painted { "late-lid-paint" } else { "late-lid" })
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false)
                .with_frustum_culled(false);
            let node = scene.add_instanced_mesh(mesh);
            scene.set_visible(node, false);
            (node, thick)
        });
        let eave = {
            let mut parts = crate::interact::kit::Parts::new();
            for board in all.iter().filter(|board| board.side > 0.0 && board.out > 0.9) {
                let shape = cut::block(Vec3::new(board.wide, THICK.1, board.long + 0.012), |_, u, v| {
                    [0.05 + 0.6 * v, 0.012 + 0.05 * u]
                });
                parts.add(&shape, Mat4::from_rotation_translation(Quat::from_rotation_z(board.roll), board.at));
            }
            let mesh = Mesh::new(Geometry::custom(parts.mesh()), ceiling).with_name("late-eave").with_pickable(false);
            let node = scene.add(mesh.with_cast_shadow(false));
            scene.set_visible(node, false);
            node
        };
        Self {
            whole: car.iter().flatten().copied().chain([eave]).collect(),
            eave,
            rest,
            boards: boards.map(|(node, _)| node),
            all,
            open: Shared::new(false),
        }
    }

    /// What of it goes up with the car.
    pub fn nodes(&self) -> Vec<NodeId> {
        self.rest.iter().chain(&self.boards).chain([&self.eave]).copied().collect()
    }

    /// Draws it `t` seconds after the car let go.
    pub fn draw(&self, scene: &mut Scene, t: f32) {
        let open = (OPENS..SHUTS + TAKES + 1.5).contains(&t);
        if self.open.replace(open) != open {
            for node in &self.whole {
                scene.set_visible(*node, !open);
            }
            for node in self.rest.iter().chain(&self.boards) {
                scene.set_visible(*node, open);
            }
        }
        if !open {
            return;
        }
        for (node, (thick, off)) in self.boards.into_iter().zip([(THICK.0, 0.0), (THICK.1, -(THICK.0 + THICK.1) * 0.5)]) {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|index, matrix| {
                    if let Some(board) = self.all.get(index) {
                        let (at, turn) = board.place(t);
                        let size = Vec3::new(board.wide, thick, board.long);
                        *matrix = Mat4::from_scale_rotation_translation(size, turn, at + turn * Vec3::Y * off);
                    }
                });
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_boards_lie_on_the_hoops_and_hang_over_every_head() {
        for board in boards() {
            for t in [0.0, OPENS, SHUTS + TAKES + 1.5] {
                assert!((board.place(t).0 - board.at).length() < 1e-3, "{board:?} at {t}");
            }
            let mut was = board.at;
            for tick in 0..300 {
                let (at, _) = board.place(OPENS + tick as f32 * 0.1);
                assert!(at.y >= board.at.y - 0.06 && at.distance(was) < 0.16, "{board:?}");
                was = at;
            }
        }
    }
}
