//! Where everything is. The player comes in at `+Z` and looks down the jetty towards `-Z`: the sea
//! in its tank, the lighthouse on the right, the painted sky across the far end.
//!
//! `y = 0` is the floor of the hall and the deck of the jetty.

use relic::prelude::*;

/// Half the width of the hall, its two ends and the edge of the tank.
pub const HALL: f32 = 10.0;
pub const FRONT: f32 = 19.0;
pub const BACK: f32 = -19.0;
pub const EDGE: f32 = 12.0;
/// How high the walls are, and the ridge of the roof.
pub const EAVES: f32 = 8.6;
pub const RIDGE: f32 = 11.6;
/// The floor of the tank.
pub const FLOOR: f32 = -1.3;
/// Where the floors that move lie when there is no use for them: under that of the tank.
pub const SUNK: f32 = FLOOR - 0.04;
/// The painted sky.
pub const CLOTH: f32 = -14.0;
/// Where the painted sea ends and the painted sky begins.
pub const HORIZON: f32 = 4.75;

/// The sea with nothing to follow, and as high as it goes.
pub const REST: f32 = -0.45;
pub const HIGH: f32 = 3.95;

/// The jetty: its sides and its end.
pub const JETTY: (f32, f32, f32) = (-2.6, -0.4, 1.0);

/// The middle of the lighthouse, how thick it is at the bottom and at the lamp, and the square of
/// the stairs round it, inside and out.
pub const TOWER: Vec3 = Vec3::new(4.4, 0.0, -4.0);
pub const GIRTH: (f32, f32) = (1.45, 1.02);
pub const STAIR: (f32, f32) = (1.5, 2.6);
/// The four landings: south-west, south-east, north-east and north-west.
pub const LANDINGS: [f32; 4] = [0.0, 1.4, 2.8, 4.2];
/// The posts the boat is made fast to, at the foot of the lighthouse and at its top landing: where the
/// rope goes round them.
pub const MOORINGS: [Vec3; 2] = [
    Vec3::new(1.93, 0.34, -3.42),
    Vec3::new(4.4 - 2.55, 4.2 + 0.40, -4.0 - 0.58 * 2.55),
];
/// The lamp.
pub const LAMP: Vec3 = Vec3::new(4.4, 6.75, -4.0);
/// Where the lighthouse takes colour: a painted lantern by its door.
pub const LANTERN: Vec3 = Vec3::new(3.3, 1.3, -2.9);

/// The painted door beside it takes colour as well: the middle of the two, and how far that reaches.
pub const WALL: (Vec3, f32) = (Vec3::new(3.16, 1.2, -3.32), 0.92);

/// The painters' bridge under the sky: its middle and its size.
pub const BRIDGE: Vec3 = Vec3::new(0.9, 4.2, -13.26);
pub const BRIDGE_SIZE: Vec3 = Vec3::new(3.2, 0.14, 1.28);
/// The seam in the sky: the middle of the opening behind it and half its size.
pub const SEAM: Vec3 = Vec3::new(0.9, 5.45, CLOTH);
pub const RENT: Vec2 = Vec2::new(1.15, 1.25);

/// The lost reel, in the room behind the sky.
pub const REEL: Vec3 = Vec3::new(0.9, 4.2 + 0.2, -16.9);

/// The moon on its wire.
pub const MOON: Vec3 = Vec3::new(-1.6, 6.5, -10.4);
pub const MOON_RADIUS: f32 = 1.1;

/// Where the boat lies: at the jetty, at the foot and at the top of the lighthouse, at the bridge.
pub const BERTHS: [Vec2; 4] = [
    Vec2::new(0.49, 2.3),
    Vec2::new(0.93, -1.95),
    Vec2::new(0.93, -6.05),
    Vec2::new(0.93, -11.24),
];
/// Half the boat's deck, and how high that is over the water.
pub const BOAT: Vec2 = Vec2::new(0.75, 1.3);
pub const FREEBOARD: f32 = 0.15;

/// The boards the path of the moon turns into: middles, and half the size of each. They lead from the
/// jetty to the boat at the lighthouse and end there: to the sky there is only the boat.
pub const BOARDS: [Vec2; 4] = [
    Vec2::new(-1.25, 0.05),
    Vec2::new(-0.65, -1.9),
    Vec2::new(-0.5, -3.85),
    Vec2::new(-0.45, -5.8),
];
pub const BOARD: Vec2 = Vec2::new(0.55, 0.9);

/// The boat of 1936 as it lies there today, with a hole in it.
pub const WRECKED: Vec3 = Vec3::new(5.7, FLOOR + 0.42, 6.2);

/// The hook of the lifebuoy, on a post at the root of the jetty.
pub const HOOK: Vec3 = Vec3::new(-2.75, 1.22, 11.75);
/// Where the beach ball lies: at the end of the jetty, where whoever takes the boat comes past it.
pub const BALL: Vec3 = Vec3::new(-1.95, 0.2, 3.9);
/// The pot of paint, in the gap between the waves where one sees it from the floor of the hall.
pub const POT: Vec3 = Vec3::new(1.55, FLOOR + 0.16, 9.5);
/// Where it lies today: a wave has come down on its place.
pub const DRIED: Vec3 = Vec3::new(1.0, FLOOR, 10.35);
/// How high a puddle stands on the floor of the tank.
pub const PUDDLE: f32 = FLOOR + 0.06;
/// The box a guest stands on, which is a raft when it has to be: half its width, and its height.
pub const RAFT: (f32, f32) = (0.31, 0.16);
/// The drum of the wind machine, the sheet of thunder and the crate of fish.
pub const WIND: Vec3 = Vec3::new(-6.4, 1.05, 14.6);
pub const SHEET: Vec3 = Vec3::new(6.6, 1.25, 14.4);
pub const CRATE: Vec3 = Vec3::new(4.6, 0.0, 12.85);

/// How wide one piece of a plywood wave is.
pub const PIECE: f32 = 1.4;
/// Rows of plywood waves: the row's `z`, and from where to where it goes. One may walk between them.
pub const ROWS: [(f32, f32, f32); 16] = [
    (10.2, -7.8, -3.6),
    (8.2, -7.8, -3.6),
    (6.2, -7.8, -3.6),
    (4.2, -7.8, -3.6),
    (2.2, -7.8, -3.6),
    (0.0, -7.8, -0.8),
    (-2.2, -7.8, -0.8),
    (-4.6, -7.8, -0.8),
    (-7.0, -7.8, -0.8),
    (-9.6, -7.8, -0.8),
    (10.2, 2.3, 7.9),
    (8.0, 2.3, 7.9),
    (5.8, 2.3, 7.9),
    (3.6, 2.3, 7.9),
    (1.4, 2.3, 7.9),
    (-9.6, 2.3, 7.9),
];
/// The black drapes stand out this far from the middle at their feet.
pub const DRAPE: f32 = 8.0;

/// Where landing `index` of the lighthouse is, on its floor.
pub fn landing(index: usize) -> Vec3 {
    let mid = (STAIR.0 + STAIR.1) * 0.5;
    let (x, z) = [(-mid, mid), (mid, mid), (mid, -mid), (-mid, -mid)][index % 4];
    TOWER + Vec3::new(x, LANDINGS[index % 4], z)
}

/// `0.0` at `a`, `1.0` at `b`, and smooth between them.
pub fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
