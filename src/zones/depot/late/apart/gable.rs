//! The wall with the two doorways. In 1988 it is built of single bricks where it is going to open: over both
//! doors and beside them, up to the roof. On the last evening they let go one after the other, those round the
//! doorways first, and drift out over the hill. What stays is a frame: the pier between the doors with the round
//! window over it, what the roof rests on, and ragged edges.
//!
//! The bricks lie as they do in the picture the rest of the wall is papered with, a row of long ones and a row
//! of short ones, so nobody sees where one becomes the other.

use std::f32::consts::{PI, TAU};

use relic::core::math::hash;
use relic::prelude::*;

use super::super::super::shell::OCULUS;
use super::super::state::ease;
use super::super::super::{DOOR_HALF, DOOR_SPRING, EAVES, HALF_L, HALF_W, RIDGE, TRACKS, WALL_T};
use super::cut::{self, Triangle};
use super::flock::{Bound, Flock, Loose};
use super::walls::Walls;

/// A row of bricks with its joint, and a long one with its joint: 48 rows and 18 long ones to the four metres of
/// the picture. Two short ones are as long as a long one.
pub const HIGH: f32 = 1.0 / 12.0;
pub const LONG: f32 = 2.0 / 9.0;
/// Where the first joint is in a row of long ones, and in a row of short ones.
pub const JOINTS: [f32; 2] = [0.1836, 0.0078];
/// The rows that can go: from over the whitewashed foot of the wall up to under the roof.
const ROWS: (i32, i32) = (20, 124);
/// What of the wall is laid brick by brick, on either side of its middle.
const LAID: (f32, f32) = (0.95, 6.45);
/// The ring of bricks on edge round each doorway: where it begins and ends, and how many there are.
const RING: (f32, f32, usize) = (DOOR_HALF, DOOR_HALF + 0.34, 54);
/// When the first of them leaves, in seconds after the car let go, and how fast the hole grows, in metres a second.
pub const OPENS: f32 = 4.6;
const GROWS: f32 = 0.80;
/// How far the roof falls to a metre across, and how far under it the bricks end that are laid by hand.
const FALLS: f32 = (RIDGE - EAVES) / HALF_W;
const UNDER: f32 = 0.35;

/// How high the highest brick is that is laid by hand, `x` metres from the middle.
fn line(x: f32) -> f32 {
    RIDGE - UNDER - FALLS * x.abs()
}

/// Whether row `row` is one of short ones.
fn short(row: i32) -> bool {
    row % 2 == 0
}

/// A brick in the wall: its row, the middle of it, and how long it is.
#[derive(Clone, Copy, Debug)]
struct Cell {
    row: i32,
    x: f32,
    long: f32,
}

impl Cell {
    fn y(&self) -> f32 {
        (self.row as f32 + 0.5) * HIGH
    }

    /// The middle of the nearer doorway.
    fn door(&self) -> f32 {
        if self.x < 0.0 { TRACKS[0] } else { TRACKS[1] }
    }

    /// Whether it would lie in the doorway, or under the ring round it.
    fn open(&self) -> bool {
        let off = Vec2::new(self.x - self.door(), self.y() - DOOR_SPRING);
        let door = if off.y < 0.0 { off.x.abs() < DOOR_HALF } else { off.length() < DOOR_HALF + 0.17 };
        door || self.eye() < 0.0
    }

    /// How far it is from the edge of the round window.
    fn eye(&self) -> f32 {
        Vec2::new(self.x, self.y() - OCULUS.0).length() - OCULUS.1
    }

    /// How far it is from the edge of the doorway.
    fn off(&self) -> f32 {
        let off = Vec2::new(self.x - self.door(), (self.y() - DOOR_SPRING).max(0.0));
        off.length() - DOOR_HALF
    }

    /// Whether it leaves. The edge of what stays is ragged, and steps with the bricks.
    fn goes(&self) -> bool {
        let x = self.x.abs();
        let side = if self.x < 0.0 { 0 } else { 1 };
        let y = self.y();
        // Now and then a few rows hold on together.
        let ragged = |salt: i32, wide: f32| {
            let slow = hash(self.row.div_euclid(5), salt + side) - 0.5;
            let own = hash(self.row, salt + 10 + side) - 0.5;
            wide * (0.65 * slow + 0.5 * own)
        };
        let top = line(x) - 0.42 - 0.42 * hash((self.x * 4.5).floor() as i32, 31);
        let outer = 6.05 + ragged(40, 0.70) - 0.55 * (2.6 - y).clamp(0.0, 1.0) - 0.35 * (y - 6.6).clamp(0.0, 2.0);
        let pier = if y < DOOR_SPRING { 1.45 } else { 1.16 + ragged(60, 0.32) };
        // The round window keeps a collar of brick that hangs from the pier and the gable.
        let collar = 0.50 + ragged(80, 0.30);
        self.row >= ROWS.0 && y < top && x > pier && x < outer && self.eye() > collar && !self.open()
    }

    /// The bricks beside it, over it and under it.
    fn beside(&self) -> [(Vec3, Self); 4] {
        let next = |x: f32, y: i32| Self { row: self.row + y, x: self.x + x * self.long, ..*self };
        [
            (Vec3::X, next(1.0, 0)),
            (Vec3::NEG_X, next(-1.0, 0)),
            (Vec3::Y, next(0.0, 1)),
            (Vec3::NEG_Y, next(0.0, -1)),
        ]
    }

    fn hash(&self, salt: i32) -> f32 {
        hash((self.x * 90.0).round() as i32 + self.row * 977, salt)
    }
}

/// Every brick of the part of the wall that is laid by hand.
fn cells() -> impl Iterator<Item = Cell> {
    (ROWS.0..ROWS.1).flat_map(|row| {
        let long = if short(row) { LONG * 0.5 } else { LONG };
        let first = JOINTS[usize::from(short(row))] + long * 0.5;
        let many = (LAID.1 / long).ceil() as i32 + 1;
        (-many..=many)
            .map(move |k| Cell { row, x: first + k as f32 * long, long })
            .filter(|cell| cell.x.abs() + cell.long * 0.5 > LAID.0 && cell.x.abs() - cell.long * 0.5 < LAID.1)
            .filter(|cell| cell.y() + HIGH * 0.5 < line(cell.x))
    })
}

/// Where in the picture `x` and `y` of the wall are.
pub fn papered(x: f32, y: f32) -> Vec2 {
    Vec2::new(x + 40.0, 40.0 - y)
}

/// Brick `cell` as it leaves: a few hang about before the hole, a few come down at the foot of the piers, and
/// all the others go out over the hill, where they go round with the rails.
fn leaves(cell: &Cell) -> Loose {
    let own = |salt: i32| cell.hash(salt);
    let deep = if cell.off() < 0.24 { WALL_T } else { 0.30 };
    let at = Vec3::new(cell.x, cell.y(), -HALF_L - deep * 0.5);
    let from = OPENS + 0.55 + (cell.off().max(0.0) + 0.25 * own(1)) / GROWS + 0.5 * own(2);
    let away = Vec3::new(cell.x - cell.door(), cell.y() - DOOR_SPRING, 0.0).normalize_or(Vec3::Y);
    let fate = own(3);
    let (bound, pace) = if fate < 0.022 {
        // The wall as it was, drawn apart.
        let out = -(0.25 + 2.6 * own(4) * own(4));
        let spread = away * (0.15 - 0.9 * own(5) * own(5)) + Vec3::new(own(6) - 0.5, own(7) - 0.4, 0.0) * 0.5;
        (Bound::Hangs(at + spread + Vec3::Z * out), 0.5)
    } else if fate < 0.14 {
        let side = cell.x.signum();
        let x = side * if own(4) < 0.35 { 0.4 + 0.8 * own(5) } else { 5.2 + 1.5 * own(5) };
        // One on the other, higher towards the middle of the heap.
        let high = 0.05 + 0.34 * own(6) * (1.0 - (2.0 * own(5) - 1.0).abs());
        let lies = Quat::from_rotation_y(own(7) * TAU) * Quat::from_rotation_z(0.5 * (own(8) - 0.5));
        (Bound::Lies(Vec3::new(x, high, -HALF_L - 0.15 - 1.0 * own(9)), lies), 1.3)
    } else {
        // Clear of the funnel, which they go round: nothing hangs before that. Most go in strings, one after the other
        // along the rails, and only a few by themselves.
        let turn = away.y.atan2(away.x);
        let string = (turn / 0.52).round() as i32 * 7 + (own(4) * 7.0) as i32;
        let of = |salt: i32| hash(string, salt + 300);
        let along = own(6) - 0.5;
        let (out, far, turn, seconds) = if own(16) < 0.84 {
            let out = 8.0 + 58.0 * of(1).powf(1.2) + 13.0 * along;
            let turn = (turn / 0.52).round() * 0.52 + 0.5 * (of(2) - 0.5) + 0.42 * along;
            (out, 14.8 + 5.6 * of(3) + 0.9 * own(5), turn, 150.0 + 90.0 * of(4))
        } else {
            let turn = turn + 1.2 * along;
            (6.0 + 66.0 * own(4).powf(1.2), 14.6 + 7.0 * own(5), turn, 150.0 + 90.0 * own(7))
        };
        (Bound::Rounds { out, far, turn, seconds }, 1.1 + 1.5 * own(9))
    };
    let round = Vec3::new(own(10) - 0.5, own(11) - 0.5, own(12) - 0.5).normalize_or(Vec3::X);
    Loose {
        at,
        turned: Quat::IDENTITY,
        size: Vec3::new(1.0, 1.0, deep),
        after: Vec3::new(1.0, 1.0, 0.115),
        bound,
        from,
        pace,
        round,
        spins: 0.10 + 0.35 * own(13),
        own: own(14),
    }
}

/// The bricks on edge round doorway `door`.
fn ring(door: usize) -> impl Iterator<Item = Loose> {
    let (inner, outer, many) = RING;
    (0..many).map(move |k| {
        let turn = (k as f32 + 0.5) / many as f32 * PI;
        let out = Vec2::from_angle(turn);
        let middle = Vec2::new(TRACKS[door], DOOR_SPRING) + out * (inner + outer) * 0.5;
        let cell = Cell { row: (middle.y / HIGH) as i32, x: middle.x, long: LONG };
        let one = leaves(&cell);
        let wide = PI * (inner + 0.17) / many as f32;
        let size = Vec3::new((outer - inner) / LONG, wide / HIGH, WALL_T + 0.035);
        Loose {
            at: middle.extend(-HALF_L + 0.035 - size.z * 0.5),
            turned: Quat::from_rotation_z(turn),
            size,
            from: OPENS + 1.6 * cell.hash(50),
            ..one
        }
    })
}

/// How the light brick `which` of three is cut out of the picture: a long one, or a short one.
fn shape(which: usize, short: bool) -> MeshData {
    let long = if short { LONG * 0.5 } else { LONG };
    let row = 2 * [3, 10, 17][which] + usize::from(short);
    let from = Vec2::new(
        JOINTS[usize::from(short)] + long * [4.0, 9.0, 13.0][which],
        row as f32 * HIGH,
    );
    cut::block(Vec3::new(long, HIGH, 1.0), |face, u, v| {
        let (u, v) = match face {
            0 | 1 => (u, v),
            // Where it broke out of the wall there is no joint.
            2 | 3 => (0.08 + 0.84 * u, 0.25 + 0.5 * v),
            _ => (0.15 + 0.5 * u, 0.2 + 0.6 * v),
        };
        (from + Vec2::new(long * u, HIGH * v)).to_array()
    })
}

/// Flock `k` of what a wall was of, in the light of the funnel it goes round: a little of one of its colours, or it
/// would be black before the brightest thing there is. `own` is the colour of the brick.
pub fn glows(scene: &mut Scene, node: NodeId, own: [f32; 3], k: usize, t: f32) {
    const FROM: [[f32; 3]; 3] = [[0.95, 0.85, 1.60], [1.25, 0.75, 1.15], [0.75, 1.10, 1.40]];
    let grown = ease((t - OPENS - 1.5) / 5.0);
    let tint = Vec3::ONE.lerp(FROM[k % FROM.len()].into(), 0.75 * grown);
    if let Some(mesh) = scene.instanced_mesh_mut(node) {
        mesh.material.color = (Vec3::from(own) * tint).to_array();
        mesh.material.emissive_map = mesh.material.albedo_map;
        mesh.material.emissive = 0.035 * grown;
    }
}

pub struct Gable {
    /// The walls as they were built, which are not to be seen in 1988.
    built: NodeId,
    /// What of them stays, and what the rest looks like from outside.
    stays: Vec<NodeId>,
    back: Vec<NodeId>,
    bricks: Vec<Flock>,
    /// The colour of a brick, before any light falls on it.
    own: [f32; 3],
    long: Walls,
}

/// Sorts what the walls are built of: what is always there, and what goes with the bricks.
fn sorted(all: Vec<Triangle>) -> (Vec<Triangle>, Vec<Triangle>) {
    let (mut stays, mut goes) = (Vec::new(), Vec::new());
    let near = |z: f32, at: f32| (z - at).abs() < 2e-3;
    for one in all {
        let (low, high) = cut::reach(&one);
        let flat = high.z - low.z < 1e-3;
        let face = flat && near(low.z, -HALF_L);
        let outside = flat && near(low.z, -HALF_L - WALL_T);
        // The rings stand a hand's breadth out of the wall; the insides of the openings go through it.
        let on_it = low.z > -HALF_L - WALL_T - 0.03 && high.z < -HALF_L + 0.04 && low.x > -5.6 && high.x < 5.6;
        if outside {
            goes.push(one);
        } else if face {
            let (x0, x1) = LAID;
            let y0 = ROWS.0 as f32 * HIGH;
            for cuts in [
                [-x0, x0, 0.0, 20.0],
                [-9.0, -x1, 0.0, 20.0],
                [x1, 9.0, 0.0, 20.0],
                [-x1, -x0, 0.0, y0],
                [x0, x1, 0.0, y0],
            ] {
                stays.extend(cut::between_cuts(&one, cuts));
            }
            // Under the roof, down to behind the uppermost of the bricks that are laid by hand.
            for side in [-1.0_f32, 1.0] {
                let across = Vec3::X * side;
                let over = RIDGE - UNDER - 0.22;
                stays.extend(cut::cut(&one, &[(across, x0), (-across, -x1), (Vec3::Y + across * FALLS, over)]));
            }
        } else if on_it && low.y > 7.0 {
            stays.push(one);
        } else if on_it {
            // The sides of the doorways: those of the pier between them stay, and the feet of the others.
            let inner = high.x.abs().max(low.x.abs()) < TRACKS[1] - DOOR_HALF + 0.01 && high.y < DOOR_SPRING + 0.01;
            if inner {
                stays.push(one);
            } else {
                let foot = ROWS.0 as f32 * HIGH;
                let upright = high.x - low.x < 1e-3;
                if upright {
                    stays.extend(cut::between_cuts(&one, [-9.0, 9.0, -1.0, foot]));
                    goes.extend(cut::between_cuts(&one, [-9.0, 9.0, foot, 20.0]));
                } else {
                    goes.push(one);
                }
            }
        } else {
            stays.push(one);
        }
    }
    (stays, goes)
}

/// The bricks between the two that are laid by hand and stay: their faces, and their sides where the next is gone.
fn laid() -> Vec<Triangle> {
    let mut all = Vec::new();
    let deep = Vec3::Z * -WALL_T;
    for cell in cells().filter(|cell| !cell.goes() && !cell.open()) {
        let sides = cell.x.signum();
        let clamp = |x: f32| {
            let mut x = (x * sides).clamp(LAID.0, LAID.1);
            // Beside the doorway it ends where that begins.
            if cell.y() < DOOR_SPRING {
                let (from, to) = (TRACKS[1] - DOOR_HALF, TRACKS[1] + DOOR_HALF);
                x = if cell.x.abs() < TRACKS[1] { x.min(from) } else { x.max(to) };
            }
            x * sides
        };
        let (x0, x1) = (clamp(cell.x - cell.long * 0.5), clamp(cell.x + cell.long * 0.5));
        let (y0, y1) = (cell.row as f32 * HIGH, (cell.row + 1) as f32 * HIGH);
        let p = |x: f32, y: f32| Vec3::new(x, y, -HALF_L);
        let round = [(x0, y0), (x1, y0), (x1, y1), (x0, y1)];
        cut::square(&mut all, round.map(|(x, y)| p(x, y)), round.map(|(x, y)| papered(x, y)), Vec3::Z);
        for (out, next) in cell.beside() {
            if !next.goes() {
                continue;
            }
            let (a, b) = match (out.x, out.y) {
                (x, _) if x > 0.5 => (p(x1, y0), p(x1, y1)),
                (x, _) if x < -0.5 => (p(x0, y0), p(x0, y1)),
                (_, y) if y > 0.5 => (p(x0, y1), p(x1, y1)),
                _ => (p(x0, y0), p(x1, y0)),
            };
            let uv = |k: f32, d: f32| papered(cell.x - 0.3 * cell.long + k * 0.6 * cell.long, cell.y() + (d - 0.5) * 0.5 * HIGH);
            cut::square(
                &mut all,
                [a, b, b + deep, a + deep],
                [uv(0.0, 0.0), uv(1.0, 0.0), uv(1.0, 1.0), uv(0.0, 1.0)],
                out,
            );
        }
    }
    all
}

impl Gable {
    /// Takes the walls `built` apart and hangs them under `group`, whose brick has the `look` in 1988.
    pub fn new(scene: &mut Scene, (group, built): (NodeId, &[NodeId]), look: StandardMaterial) -> Self {
        let all = built.iter().flat_map(|node| cut::triangles(scene, *node)).collect();
        let (mut stays, goes) = sorted(all);
        let long = Walls::new(scene, &mut stays, look);
        stays.extend(laid());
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
        let stays = add(&stays, "late-wall");
        let back = add(&goes, "late-wall-back");
        let mut sorts: [Vec<Loose>; 6] = Default::default();
        for cell in cells().filter(Cell::goes) {
            let sort = ((cell.hash(20) * 3.0) as usize).min(2) + if short(cell.row) { 3 } else { 0 };
            sorts[sort].push(leaves(&cell));
        }
        for (k, one) in (0..2).flat_map(ring).enumerate() {
            sorts[k % 3].push(one);
        }
        let bricks = (sorts.into_iter().enumerate())
            .map(|(sort, all)| {
                Flock::new(scene, "late-bricks", (shape(sort % 3, sort >= 3), look), all, 0.22)
            })
            .collect();
        cut::gathered(scene, group, built);
        Self { built: group, stays, back, bricks, own: look.color, long }
    }

    /// Shows it as it is `t` seconds after the car let go, or as it is in the other years if there is no such time.
    pub fn draw(&self, scene: &mut Scene, t: Option<f32>) {
        scene.set_visible(self.built, t.is_none());
        self.long.draw(scene, t);
        for node in &self.stays {
            scene.set_visible(*node, t.is_some());
        }
        for node in &self.back {
            scene.set_visible(*node, t.is_some_and(|t| t < OPENS));
        }
        for (k, flock) in self.bricks.iter().enumerate() {
            scene.set_visible(flock.node, t.is_some());
            if let Some(t) = t {
                flock.draw(scene, t);
                glows(scene, flock.node, self.own, k, t);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wall_is_whole_until_it_opens() {
        let all: Vec<Cell> = cells().collect();
        let gone: Vec<&Cell> = all.iter().filter(|cell| cell.goes()).collect();
        assert!((2200..5600).contains(&gone.len()), "{} bricks", gone.len());
        for cell in gone {
            let one = leaves(cell);
            assert!(one.from >= OPENS);
            let at = one.place(OPENS).w_axis.truncate();
            assert!((at.truncate() - Vec2::new(cell.x, cell.y())).length() < 1e-4);
        }
    }

    #[test]
    fn the_hole_reaches_the_roof_and_the_piers_stay() {
        let gone: Vec<Cell> = cells().filter(Cell::goes).collect();
        let high = gone.iter().map(Cell::y).fold(0.0, f32::max);
        assert!((9.0..10.2).contains(&high), "{high}");
        for cell in &gone {
            assert!((1.0..6.45).contains(&cell.x.abs()), "{cell:?}");
            assert!(cell.y() > 1.6 && cell.eye() > 0.2);
        }
        // It is open all the way within some seven seconds.
        let last = gone.iter().map(|cell| leaves(cell).from).fold(0.0, f32::max);
        assert!((9.0..13.0).contains(&last), "{last}");
    }

    #[test]
    fn no_brick_comes_in_at_anybody() {
        for cell in cells().filter(Cell::goes) {
            let one = leaves(&cell);
            for half in 0..160 {
                let at = one.place(half as f32 * 0.5);
                assert!(at.is_finite() && at.w_axis.z < -HALF_L + 0.1, "{cell:?} at {}", at.w_axis);
            }
        }
    }
}
