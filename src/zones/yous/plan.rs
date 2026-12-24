//! Where everything is in the bathhouse.
//!
//! There is one room, and three ways up in it. [`Side`] is one of the three who bathe here: the pink one
//! has the floor, the green one the wall to its left, the blue one the ceiling. Everything that happens is
//! worked out in the room's own coordinates, whose origin is the middle of the ball of water. The view of
//! the player never turns, so the whole building stands three times in the zone, far apart, each time
//! turned so that another of the three is upright: [`Side::own`] takes a place of the room to where it is
//! in the copy of one of them, whose floor is at `y = 0`.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

/// Half the room: as high as it is wide, and somewhat longer.
pub const HALF: Vec3 = Vec3::new(8.5, 8.5, 12.0);
/// The ball of water in the middle.
pub const BALL: f32 = 3.5;
/// How far apart the three copies are, along X.
const APART: f32 = 200.0;
/// Half the thickness of a wall.
const THICK: f32 = 0.5;

/// Who bathes here, and what they have for a floor.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum Side {
    /// On the floor.
    #[default]
    Pink,
    /// On the wall that is to the left of the pink one.
    Green,
    /// On the ceiling.
    Blue,
}

impl Side {
    /// All three, in the order they have their turns.
    pub const ALL: [Self; 3] = [Self::Pink, Self::Green, Self::Blue];

    /// Whose turn is next.
    pub const fn next(self) -> Self {
        match self {
            Self::Pink => Self::Green,
            Self::Green => Self::Blue,
            Self::Blue => Self::Pink,
        }
    }

    /// What they wear, sRGB.
    pub const fn colour(self) -> u32 {
        match self {
            Self::Pink => 0xf07a9c,
            Self::Green => 0x46b98a,
            Self::Blue => 0x4f86e0,
        }
    }

    /// From the room to their own frame.
    pub fn turn(self) -> Quat {
        Quat::from_rotation_z(match self {
            Self::Pink => 0.0,
            Self::Green => FRAC_PI_2,
            Self::Blue => FRAC_PI_2 * 2.0,
        })
    }

    /// A way of the room as they have it. Whole quarters, without any rounding.
    pub fn way(self, v: Vec3) -> Vec3 {
        match self {
            Self::Pink => v,
            Self::Green => Vec3::new(-v.y, v.x, v.z),
            Self::Blue => Vec3::new(-v.x, -v.y, v.z),
        }
    }

    /// One of their ways as the room has it.
    pub fn back(self, v: Vec3) -> Vec3 {
        match self {
            Self::Pink => v,
            Self::Green => Vec3::new(v.y, -v.x, v.z),
            Self::Blue => Vec3::new(-v.x, -v.y, v.z),
        }
    }

    /// Where the middle of the room is in their copy.
    pub fn middle(self) -> Vec3 {
        Vec3::new(self as u8 as f32 * APART, HALF.y, 0.0)
    }

    /// A place of the room in their copy.
    pub fn own(self, at: Vec3) -> Vec3 {
        self.way(at) + self.middle()
    }

    /// A place in their copy, in the room.
    pub fn room(self, at: Vec3) -> Vec3 {
        self.back(at - self.middle())
    }

    /// A place given by their own floor (`x` to the right as they come out of their cabin, `y` over the
    /// floor, `z` towards the cabins), in the room.
    pub fn lies(self, x: f32, y: f32, z: f32) -> Vec3 {
        self.back(Vec3::new(x, y - HALF.y, z))
    }

    /// The way things fall for them, in the room.
    pub fn down(self) -> Vec3 {
        self.back(Vec3::NEG_Y)
    }

    /// Whose floor is the nearest to a place of the room.
    pub fn nearest(at: Vec3) -> Self {
        let far = |side: Self| at.dot(side.down());
        // Whoever is first has it if it is the same to all.
        let mut best = Self::Pink;
        for side in [Self::Green, Self::Blue] {
            if far(side) > far(best) + 1e-3 {
                best = side;
            }
        }
        best
    }
}

/// A box with its faces along the room, by two corners.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Block {
    pub low: Vec3,
    pub high: Vec3,
}

impl Block {
    /// The box between two corners, whichever they are.
    pub fn between(a: Vec3, b: Vec3) -> Self {
        Self {
            low: a.min(b),
            high: a.max(b),
        }
    }

    /// Between two corners given by the floor of `side`.
    pub fn of(side: Side, a: [f32; 3], b: [f32; 3]) -> Self {
        Self::between(side.lies(a[0], a[1], a[2]), side.lies(b[0], b[1], b[2]))
    }

    pub fn centre(&self) -> Vec3 {
        (self.low + self.high) * 0.5
    }

    pub fn size(&self) -> Vec3 {
        self.high - self.low
    }

    /// The same box in the copy of `side`.
    pub fn own(&self, side: Side) -> Self {
        Self::between(side.own(self.low), side.own(self.high))
    }

    /// The place in it that is nearest to `at`.
    pub fn nearest(&self, at: Vec3) -> Vec3 {
        at.clamp(self.low, self.high)
    }

    pub fn holds(&self, at: Vec3) -> bool {
        at.cmpge(self.low).all() && at.cmple(self.high).all()
    }
}

/// What a solid is made of, for whoever draws it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Stuff {
    /// White tiles.
    Tiles,
    /// The wood of the cabins and the bench.
    Wood,
    /// One sees through it: the bars of the green one's cage.
    Bars,
    /// The floor of a pool.
    Pool,
    /// There, but not to be seen.
    Air,
}

/// Where a cabin is, by the floor of whoever it belongs to: from `x` to `x`, and its open side.
pub const CABIN: (f32, f32) = (1.0, 4.0);
/// Where the cabins end and everybody's time begins.
pub const SILL: f32 = 10.0;
/// How high they are.
pub const LINTEL: f32 = 2.7;
/// The middle of a cabin.
pub const INSIDE: f32 = 2.5;

/// The tap by a cabin, on its post.
pub const TAP: [f32; 3] = [4.05, 1.15, SILL];

/// The mirror before the cabin of `side`: from `x` to `x`, and where its glass is. It leaves the view free
/// to whoever was here before, who stands on the wall to the right of the green one and of the blue one.
pub const fn mirror(side: Side) -> (f32, f32, f32) {
    match side {
        Side::Pink => (4.2, 5.7, 7.6),
        Side::Green => (-0.9, 0.6, 7.6),
        Side::Blue => (-2.6, -1.1, 8.7),
    }
}

/// The basket of balls, by the pink floor.
pub const BASKET: [f32; 3] = [2.3, 0.0, 6.2];
/// The hub of the wheel. Whoever turns it looks at the shutter.
pub const WHEEL: [f32; 3] = [-3.4, 1.2, 1.4];
/// The two jets that rise to the ball of water stand in the middle of the pink floor and of the green
/// one; how wide they are.
pub const JET: f32 = 0.85;
/// What each of them has to stand on, by their own floors, and how far from its middle one still does. For
/// whoever comes next the first two are in the same place: on the wall to the right of their cabin, low enough to go
/// there and clap hands.
pub const PLATES: [[f32; 3]; 3] = [[-6.6, 0.0, 6.9], [-6.6, 0.0, 6.9], [2.35, 0.0, 0.0]];
pub const PLATE: f32 = 0.62;

/// The cage on the green floor: from `x` to `x`, how high, and from `z` to `z`.
pub const CAGE: (f32, f32, f32, f32, f32) = (-1.0, 5.0, 3.0, -12.0, -6.6);
/// Its doorway, where the shutter runs: from `x` to `x` and how high.
pub const DOOR: (f32, f32, f32) = (1.1, 3.1, 2.5);
/// The bowl that hangs in it, by the green floor, and how wide it is.
pub const BOWL: [f32; 3] = [0.35, 1.25, -8.6];
pub const BOWL_WIDE: f32 = 0.5;

/// Half the island on the blue floor, half the moat round it, and how deep that is.
pub const ISLAND: f32 = 3.0;
pub const MOAT: f32 = 7.0;
/// One wades in it, with the eyes just above the floor, and gets out by the steps.
pub const DEEP: f32 = 1.45;
/// How far the water stands below the floor.
pub const SURFACE: f32 = 0.4;
/// The iris in the island, and the shaft under it.
pub const IRIS: f32 = 1.55;
pub const SHAFT: f32 = 4.2;
/// Half as wide as the bridge.
pub const BRIDGE: f32 = 0.85;

/// The steps out of the moat, to both sides of the bridge: from `x` to `x`, by the blue floor.
const STEPS: [(f32, f32); 2] = [(4.4, 6.4), (-6.4, -4.4)];
/// How high and how deep one of them is.
const STEP: (f32, f32) = (0.3, 0.36);

/// Where the way out begins, and the way it goes: a piped gutter under the iris that is in no copy.
pub const GUTTER: Vec3 = Vec3::new(APART * 3.0, 0.0, 0.0);
/// The mouth of the slide in it.
pub const MOUTH: Vec3 = Vec3::new(GUTTER.x, 0.95, -4.6);

/// The mouth of the slide one arrives by, in the back of the pink one's cabin: how far to both sides of its
/// middle, and from what height to what height.
pub const LIP: (f32, f32, f32) = (0.65, 0.25, 1.8);

/// Everything in the room that stands still and is solid, and what of.
pub fn solids() -> Vec<(Block, Stuff)> {
    let mut all = Vec::with_capacity(96);
    shell(&mut all);
    for side in Side::ALL {
        cabin(side, &mut all);
    }
    let pink = |a, b| Block::of(Side::Pink, a, b);
    // The wheel's stand, the basket, and a plain bench to rest one's eyes on.
    let [x, _, z] = WHEEL;
    all.push((pink([x - 0.15, 0.0, z - 0.5], [x + 0.15, 1.35, z - 0.2]), Stuff::Wood));
    all.push((pink([-3.4, 0.36, 9.6], [-1.2, 0.44, 10.1]), Stuff::Wood));
    for end in [-3.3, -1.4] {
        all.push((pink([end, 0.0, 9.65], [end + 0.1, 0.36, 10.05]), Stuff::Wood));
    }
    cage(&mut all);
    all
}

/// The six walls, with the moat let into one of them.
fn shell(all: &mut Vec<(Block, Stuff)>) {
    let h = HALF;
    let t = 2.0 * THICK;
    let mut wall = |a: Vec3, b: Vec3| all.push((Block::between(a, b), Stuff::Tiles));
    // Floor, both side walls and both ends.
    wall(Vec3::new(-h.x - t, -h.y - t, -h.z - t), Vec3::new(h.x + t, -h.y, h.z + t));
    wall(Vec3::new(-h.x - t, -h.y, -h.z - t), Vec3::new(-h.x, h.y, h.z + t));
    wall(Vec3::new(h.x, -h.y, -h.z - t), Vec3::new(h.x + t, h.y, h.z + t));
    wall(Vec3::new(-h.x, -h.y, -h.z - t), Vec3::new(h.x, h.y, -h.z));
    // The one behind the cabins has a hole where the slide comes in.
    let (wide, low, high) = (LIP.0, LIP.1 - h.y, LIP.2 - h.y);
    let (left, right) = (INSIDE - wide, INSIDE + wide);
    wall(Vec3::new(-h.x, -h.y, h.z), Vec3::new(left, h.y, h.z + t));
    wall(Vec3::new(right, -h.y, h.z), Vec3::new(h.x, h.y, h.z + t));
    wall(Vec3::new(left, -h.y, h.z), Vec3::new(right, low, h.z + t));
    wall(Vec3::new(left, high, h.z), Vec3::new(right, h.y, h.z + t));
    // Nobody goes back up there, and no ball.
    let plug = Block::between(Vec3::new(left, low, h.z), Vec3::new(right, high, h.z + 0.1));
    all.push((plug, Stuff::Air));
    // The ceiling is the blue one's floor: a rim, the moat, and the island with its shaft.
    let blue = |a, b| Block::of(Side::Blue, a, b);
    let (m, i, r) = (MOAT, ISLAND, IRIS);
    let bottom = -SHAFT - t;
    for (a, b) in [
        ([-h.x - t, bottom, m], [h.x + t, 0.0, h.z + t]),
        ([-h.x - t, bottom, -h.z - t], [h.x + t, 0.0, -m]),
        ([-h.x - t, bottom, -m], [-m, 0.0, m]),
        ([m, bottom, -m], [h.x + t, 0.0, m]),
        ([-i, bottom, r], [i, 0.0, i]),
        ([-i, bottom, -i], [i, 0.0, -r]),
        ([-i, bottom, -r], [-r, 0.0, r]),
        ([r, bottom, -r], [i, 0.0, r]),
    ] {
        all.push((blue(a, b), Stuff::Tiles));
    }
    for (a, b) in [
        ([-m, bottom, i], [m, -DEEP, m]),
        ([-m, bottom, -m], [m, -DEEP, -i]),
        ([-m, bottom, -i], [-i, -DEEP, i]),
        ([i, bottom, -i], [m, -DEEP, i]),
    ] {
        all.push((blue(a, b), Stuff::Pool));
    }
    let (rise, tread) = STEP;
    for step in 1..=(DEEP / rise) as usize {
        let k = step as f32;
        let back = m - k * tread;
        for (from, to) in STEPS {
            let block = blue([from, -DEEP, back - tread], [to, -k * rise, back]);
            all.push((block, Stuff::Pool));
        }
    }
}

/// An open cubicle with a roof, against the end of the room.
fn cabin(side: Side, all: &mut Vec<(Block, Stuff)>) {
    let (a, b) = CABIN;
    let t = 0.1;
    for (x, to) in [(a - t, a), (b, b + t)] {
        all.push((Block::of(side, [x, 0.0, SILL], [to, LINTEL + t, HALF.z]), Stuff::Wood));
    }
    all.push((Block::of(side, [a, LINTEL, SILL], [b, LINTEL + t, HALF.z]), Stuff::Wood));
    // The mirror is a box one looks into, for now.
    let (a, b, front) = mirror(side);
    let back = front - 1.1;
    for (from, to) in [
        ([a - t, 0.0, back], [a, 2.3, front]),
        ([b, 0.0, back], [b + t, 2.3, front]),
        ([a - t, 0.0, back - t], [b + t, 2.3, back]),
        ([a - t, 2.2, back], [b + t, 2.3, front]),
    ] {
        all.push((Block::of(side, from, to), Stuff::Tiles));
    }
    let glass = Block::of(side, [a, 0.0, front - 0.06], [b, 2.2, front - 0.02]);
    all.push((glass, Stuff::Air));
}

/// The green one's cage: bars, a lid, and a doorway.
fn cage(all: &mut Vec<(Block, Stuff)>) {
    let (a, b, high, back, front) = CAGE;
    let (left, right, lintel) = DOOR;
    let t = 0.12;
    let mut bars = |a, b| all.push((Block::of(Side::Green, a, b), Stuff::Bars));
    bars([a - t, 0.0, back], [a, high, front]);
    bars([b, 0.0, back], [b + t, high, front]);
    bars([a, high, back], [b, high + t, front]);
    bars([a, 0.0, front - t], [left, high, front]);
    bars([right, 0.0, front - t], [b, high, front]);
    bars([left, lintel, front - t], [right, high, front]);
}

/// What the shutter fills when it is down.
pub fn shutter() -> Block {
    let (left, right, lintel) = DOOR;
    let front = CAGE.4;
    Block::of(Side::Green, [left, 0.0, front - 0.1], [right, lintel, front - 0.02])
}

/// What the bridge fills when it is down.
pub fn bridge() -> Block {
    Block::of(Side::Blue, [-BRIDGE, -0.12, ISLAND], [BRIDGE, 0.0, MOAT])
}

/// The iris while it is shut.
pub fn iris() -> Block {
    Block::of(Side::Blue, [-IRIS, -0.15, -IRIS], [IRIS, 0.0, IRIS])
}

/// Somebody's plate, in the room.
pub fn plate(side: Side) -> Vec3 {
    let [x, y, z] = PLATES[side as usize];
    side.lies(x, y, z)
}

/// Whether somebody of `side` whose feet are at `feet` stands on their plate.
pub fn on_plate(side: Side, feet: Vec3) -> bool {
    let off = side.way(feet - plate(side));
    off.y.abs() < 0.3 && off.with_y(0.0).length() < PLATE
}

/// Whether somebody of `side` whose feet are at `feet` is in their cabin.
pub fn in_cabin(side: Side, feet: Vec3) -> bool {
    let at = side.way(feet);
    at.z > SILL && at.x > CABIN.0 && at.x < CABIN.1 && at.y + HALF.y < LINTEL
}
