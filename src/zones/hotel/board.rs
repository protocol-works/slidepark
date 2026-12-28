//! The little plan of the house beside the levers: its nine rooms with the openings between them, the
//! numbers of the doors, and a lit line along the way that whatever falls now would take. While
//! something does fall, a bright spot runs along there with it.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::fall::{End, Path};
use super::kit::{Place, Skin};
use super::plan::{
    ARCH_BC, ARCH_FE, DOOR_1, DOOR_2, DOOR_3, FLOORS, FRONT, HOLE_CF, HOLE_DA, LEVERS, PLATE,
    PLATE_UP, SAFE_TOP, WALLS,
};
use super::signals::CREAM;
use super::slab::Slab;
use super::state::Hotel;
use crate::interact::film::Year;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// How many metres of it are a metre of the house, how big it is, and which height is in its middle.
const SCALE: f32 = 0.031;
const SIZE: f32 = 0.47;
const MIDDLE: f32 = 6.85;
/// Where it is: to the left of the first lever, as those plates are.
const ASIDE: f32 = -0.6;

/// What is lit on it.
#[derive(Clone, Copy, Debug)]
pub struct Board {
    ways: [(End, NodeId); 4],
    spot: NodeId,
}

fn middle() -> Vec3 {
    LEVERS[0] + PLATE + Vec3::X * ASIDE
}

fn turn() -> Quat {
    Quat::from_rotation_arc(Vec3::Y, PLATE_UP.normalize_or(Vec3::Y))
}

/// Where a place in the house is on the plan, `over` metres in front of it.
fn on(x: f32, y: f32, over: f32) -> Vec3 {
    middle() + turn() * Vec3::new(x * SCALE, (y - MIDDLE) * SCALE, over)
}

/// A strip from `a` to `b`, so wide on the plan.
fn strip(p: &mut Parts, (a, b): (Vec2, Vec2), wide: f32, over: f32, uv: [f32; 2]) {
    let way = (b - a).normalize_or(Vec2::X);
    let side = Vec2::new(-way.y, way.x) * (0.5 * wide / SCALE);
    p.sheet(1, 1, |u, v| {
        let at = a.lerp(b, u) + side * (2.0 * v - 1.0);
        (on(at.x, at.y, over), uv)
    });
}

/// What it stands on.
pub fn back(place: &mut Place<'_>) {
    place.of(Skin::Iron, |p| {
        let size = Vec3::new(SIZE, SIZE, 0.014);
        p.slab(size, 0.006, middle() - turn() * Vec3::Z * 0.009, turn());
    });
}

/// The plan itself, on the sheet of the signs.
pub fn plan(p: &mut Parts) {
    // Walls and floors with their openings left out.
    let holes = |low: f32, high: f32, holes: &[(f32, f32)]| {
        let mut runs = Vec::new();
        let mut from = low;
        for (a, b) in holes {
            runs.push((from, *a));
            from = *b;
        }
        runs.push((from, high));
        runs
    };
    let high = FLOORS[3];
    let walls = [
        holes(0.0, high, &[]),
        holes(0.0, high, &[DOOR_1]),
        holes(0.0, high, &[ARCH_FE, ARCH_BC]),
        holes(0.0, high, &[]),
    ];
    for (x, runs) in WALLS.into_iter().zip(walls) {
        for (a, b) in runs {
            let ends = (Vec2::new(x, a), Vec2::new(x, b));
            strip(p, ends, 0.006, 0.0, CREAM);
        }
    }
    let floors = [
        holes(WALLS[0], WALLS[3], &[]),
        holes(WALLS[0], WALLS[3], &[HOLE_DA, DOOR_3]),
        holes(WALLS[0], WALLS[3], &[HOLE_CF]),
        holes(WALLS[0], WALLS[3], &[DOOR_2]),
    ];
    for (y, runs) in FLOORS.into_iter().zip(floors) {
        for (a, b) in runs {
            let ends = (Vec2::new(a, y), Vec2::new(b, y));
            strip(p, ends, 0.006, 0.0, CREAM);
        }
    }
    // The safe, with its round door.
    let (across, up) = (turn() * Vec3::X, turn() * Vec3::Y);
    p.card(
        on(0.0, SAFE_TOP * 0.5, 0.001),
        across * (2.3 * SCALE),
        up * (SAFE_TOP * SCALE),
        [CREAM[0], CREAM[1], CREAM[0], CREAM[1]],
    );
    p.turned(
        &[(0.8 * SCALE, 0.0), (0.001, 0.001)],
        20,
        on(0.0, SAFE_TOP * 0.5, 0.002),
        turn() * Quat::from_rotation_x(FRAC_PI_2),
    );
    // The numbers, each beside its door and clear of the way through it.
    let beside = [
        Vec2::new(WALLS[1] + 1.05, DOOR_1.0 + 0.42),
        Vec2::new(DOOR_2.0 - 1.3, FLOORS[3] + 1.0),
        Vec2::new(DOOR_3.0 - 1.35, FLOORS[1] - 0.95),
    ];
    for (index, at) in beside.into_iter().enumerate() {
        let x = index as f32 * 0.25;
        p.card(
            on(at.x, at.y, 0.0045),
            across * 0.044,
            up * 0.044,
            [x + 0.002, 0.752, x + 0.248, 0.998],
        );
    }
}

/// A lit line along the way to `end`, with a point.
fn line(end: End) -> Parts {
    let path = Path::new(end);
    let mut p = Parts::new();
    let mut last: Option<Vec2> = None;
    let mut way = Vec2::NEG_Y;
    let steps = (path.seconds() / 0.04) as u32;
    for k in 0..=steps {
        let at = path.at(k as f32 * 0.04).at;
        // What it does in front of the house is no part of the plan.
        if at.z > FRONT + 0.2 {
            continue;
        }
        let at = at.truncate();
        let Some(from) = last else {
            last = Some(at);
            continue;
        };
        if at.distance(from) > 0.22 {
            way = (at - from).normalize_or(way);
            let ends = (from - way * 0.05, at + way * 0.05);
            strip(&mut p, ends, 0.0085, 0.003, [0.5, 0.5]);
            last = Some(at);
        }
    }
    if let Some(tip) = last {
        // It points the way things fall where they end.
        let side = Vec2::new(-way.y, way.x);
        p.sheet(1, 1, |u, v| {
            let at = tip + way * (0.95 * u - 0.1) + side * ((1.0 - u) * (v - 0.5) * 1.1);
            (on(at.x, at.y, 0.0035), [0.5, 0.5])
        });
    }
    p
}

impl Board {
    /// Builds what is lit on it, of the same stuff as the lamps.
    pub fn new(scene: &mut Scene, lit: StandardMaterial) -> Self {
        let ways = [End::Bed, End::Cloud, End::Band, End::Safe].map(|end| {
            let here = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
            let node = line(end).spawn(scene, lit, "plan-way", here);
            crate::interact::things::unshadowed(scene, node);
            scene.set_visible(node, false);
            (end, node)
        });
        let mut ball = Parts::new();
        ball.egg(Vec3::new(0.012, 0.012, 0.012), Vec3::ZERO, Quat::IDENTITY);
        let bright = lit.with_emissive(4.0);
        let spot = ball.spawn(scene, bright, "plan-spot", Pose3::new(middle(), turn()));
        crate::interact::things::unshadowed(scene, spot);
        scene.set_visible(spot, false);
        Self { ways, spot }
    }

    /// Shows the way as the levers want it now.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        let film = hotel.year == Year::Film;
        let next = hotel.next_end();
        for (end, node) in self.ways {
            scene.set_visible(node, film && end == next);
        }
        let falls = hotel.on_its_way().filter(|at| film && at.z < FRONT + 0.6);
        scene.set_visible(self.spot, falls.is_some());
        if let (Some(at), Some(mut node)) = (falls, scene.node_mut_by_id(self.spot)) {
            node.set_position(on(at.x, at.y, 0.012));
        }
    }
}
