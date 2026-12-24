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

/// The great arches, one in each end of the room, through which it goes on: round, for whoever has whichever wall
/// for a floor.
pub const ARCH: f32 = 5.4;
/// How thick the wall is between this room and the next, and how far apart the two are.
pub const GAP: f32 = 1.2;
pub const NEXT: f32 = HALF.z * 2.0 + GAP;
/// The two arches in the one wall that is nobody's floor and has no cabin, and the six round skylights over and under
/// them.
pub const NICHE: f32 = 3.2;
pub const NICHES: [Vec3; 2] = [Vec3::new(HALF.x, 0.0, -6.0), Vec3::new(HALF.x, 0.0, 6.0)];
pub const LIGHT: f32 = 1.3;
pub const LIGHTS: [Vec3; 6] = [
    Vec3::new(HALF.x, 5.9, -7.8),
    Vec3::new(HALF.x, 5.9, 0.0),
    Vec3::new(HALF.x, 5.9, 7.8),
    Vec3::new(HALF.x, -5.9, -7.8),
    Vec3::new(HALF.x, -5.9, 0.0),
    Vec3::new(HALF.x, -5.9, 7.8),
];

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
    /// Railings of brass.
    Rails,
    /// There, but not to be seen.
    Air,
}

/// The middle of everybody's cabin, along `x` of their own floor. The pink one's is low on the green one's wall, and the
/// other two are near the wall that whoever was here before them has for a floor: so the first thing to be seen, level
/// and a few steps away, is who one was a moment ago, and whoever steps out goes past them at arm's length.
const INSIDES: [f32; 3] = [-4.1, 5.6, 5.6];
pub const fn inside(side: Side) -> f32 {
    INSIDES[side as usize]
}
/// Half as wide as a cabin.
const WIDE: f32 = 1.5;
/// From `x` to `x` where the cabin of `side` is.
pub const fn cabin(side: Side) -> (f32, f32) {
    (inside(side) - WIDE, inside(side) + WIDE)
}
/// Where the hook for the robe of `side` is, along `x`.
pub const fn hook(side: Side) -> f32 {
    inside(side) - 1.0
}
/// Where the cabins end and everybody's time begins.
pub const SILL: f32 = 10.0;
/// How high they are.
pub const LINTEL: f32 = 2.7;

/// The tap beside the cabin of `side`, on a post of its own, on the side away from the wall that whoever was here
/// before them stands on.
pub const fn tap(side: Side) -> [f32; 3] {
    let beside = match side {
        Side::Pink => 2.55,
        Side::Green | Side::Blue => -2.55,
    };
    [inside(side) + beside, 1.15, 9.5]
}

/// The basket of balls, by the pink floor.
pub const BASKET: [f32; 3] = [-1.4, 0.0, 2.6];
/// The hub of the wheel. Whoever turns it looks at the shutter.
pub const WHEEL: [f32; 3] = [-3.4, 1.2, 1.4];
/// The two jets that rise to the ball of water stand in the middle of the pink floor and of the green
/// one; how wide they are.
pub const JET: f32 = 0.85;
/// What each of them has to stand on, by their own floors, and how far from its middle one still does. For
/// whoever comes next the first two are in the same place: on the wall to the right of their cabin, low enough to go
/// there and clap hands.
pub const PLATES: [[f32; 3]; 3] = [[-6.6, 0.0, 8.2], [-6.6, 0.0, 8.2], [1.95, 0.0, 1.9]];
pub const PLATE: f32 = 0.78;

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
/// How high the railing round the island is, which leaves only the bridge.
pub const RAIL: f32 = 1.05;
/// The three great lamps on the wall that everybody has before them as they come out, one over the other for the pink
/// one, and how large they are.
pub const LAMPS: [Vec3; 3] = [
    Vec3::new(-7.25, 2.0, -HALF.z),
    Vec3::new(-7.25, 3.7, -HALF.z),
    Vec3::new(-7.25, 5.4, -HALF.z),
];
pub const LAMP: f32 = 0.62;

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

/// The bench on the floor of `side`: from `x` and `z` to `x` and `z`. Too near the wall for anybody to get behind it.
pub const fn bench(side: Side) -> ([f32; 2], [f32; 2]) {
    match side {
        Side::Pink => ([0.4, 11.2], [2.6, 11.7]),
        Side::Green | Side::Blue => ([-3.4, 11.2], [-1.2, 11.7]),
    }
}

/// The steps in the pool of the blue one.
pub fn steps() -> impl Iterator<Item = Block> {
    let (rise, tread) = STEP;
    (1..=(DEEP / rise) as usize).flat_map(move |step| {
        let k = step as f32;
        let back = MOAT - k * tread;
        STEPS.map(move |(from, to)| {
            Block::of(
                Side::Blue,
                [from, -DEEP, back - tread],
                [to, -k * rise, back],
            )
        })
    })
}

/// Everything in the room that stands still and is solid, and what of.
pub fn solids() -> Vec<(Block, Stuff)> {
    let mut all = Vec::with_capacity(96);
    shell(&mut all);
    for side in Side::ALL {
        cubicle(side, &mut all);
    }
    let pink = |a, b| Block::of(Side::Pink, a, b);
    // The wheel's stand, the basket, and a plain bench to rest one's eyes on.
    let [x, _, z] = WHEEL;
    all.push((
        pink([x - 0.15, 0.0, z - 0.5], [x + 0.15, 1.35, z - 0.2]),
        Stuff::Wood,
    ));
    for side in Side::ALL {
        let ([a, c], [b, d]) = bench(side);
        all.push((Block::of(side, [a, 0.0, c], [b, 0.44, d]), Stuff::Wood));
    }
    cage(&mut all);
    rails(&mut all);
    all
}

/// The six walls, with the moat let into one of them.
fn shell(all: &mut Vec<(Block, Stuff)>) {
    let h = HALF;
    let t = 2.0 * THICK;
    let mut wall = |a: Vec3, b: Vec3| all.push((Block::between(a, b), Stuff::Tiles));
    // Floor, both side walls and both ends.
    wall(
        Vec3::new(-h.x - t, -h.y - t, -h.z - t),
        Vec3::new(h.x + t, -h.y, h.z + t),
    );
    wall(
        Vec3::new(-h.x - t, -h.y, -h.z - t),
        Vec3::new(-h.x, h.y, h.z + t),
    );
    wall(
        Vec3::new(h.x, -h.y, -h.z - t),
        Vec3::new(h.x + t, h.y, h.z + t),
    );
    wall(Vec3::new(-h.x, -h.y, -h.z - t), Vec3::new(h.x, h.y, -h.z));
    // The one behind the cabins has a hole where the slide comes in.
    let (wide, low, high) = (LIP.0, LIP.1 - h.y, LIP.2 - h.y);
    let (left, right) = (inside(Side::Pink) - wide, inside(Side::Pink) + wide);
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
    all.extend(steps().map(|step| (step, Stuff::Pool)));
}

/// An open cubicle with a roof, against the end of the room, and the post of the tap beside it.
fn cubicle(side: Side, all: &mut Vec<(Block, Stuff)>) {
    let (a, b) = cabin(side);
    let t = 0.1;
    for (x, to) in [(a - t, a), (b, b + t)] {
        all.push((
            Block::of(side, [x, 0.0, SILL], [to, LINTEL + t, HALF.z]),
            Stuff::Wood,
        ));
    }
    all.push((
        Block::of(side, [a, LINTEL, SILL], [b, LINTEL + t, HALF.z]),
        Stuff::Wood,
    ));
    let [x, y, z] = tap(side);
    let post = Block::of(
        side,
        [x - 0.24, 0.0, z - 0.42],
        [x + 0.24, y - 0.35, z + 0.1],
    );
    all.push((post, Stuff::Tiles));
}

/// The railing round the island, open where the bridge is.
fn rails(all: &mut Vec<(Block, Stuff)>) {
    let (i, t, gap) = (ISLAND, 0.08, BRIDGE + 0.06);
    for (a, b) in [
        ([-i, 0.0, -i], [i, RAIL, t - i]),
        ([-i, 0.0, -i], [t - i, RAIL, i]),
        ([i - t, 0.0, -i], [i, RAIL, i]),
        ([-i, 0.0, i - t], [-gap, RAIL, i]),
        ([gap, 0.0, i - t], [i, RAIL, i]),
    ] {
        all.push((Block::of(Side::Blue, a, b), Stuff::Rails));
    }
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
    Block::of(
        Side::Green,
        [left, 0.0, front - 0.1],
        [right, lintel, front - 0.02],
    )
}

/// Where the weight at the cage is that says how long the shutter stays up, `up` of its way over the lowest mark: on a
/// board beside the doorway.
pub fn gauge(up: f32) -> Vec3 {
    let (low, high) = GAUGE;
    Side::Green.lies(DOOR.1 + 0.36, low + (high - low) * up, CAGE.4 + 0.07)
}
/// How high the lowest and the highest of its marks are.
pub const GAUGE: (f32, f32) = (0.55, 2.35);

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
    let (from, to) = cabin(side);
    at.z > SILL && at.x > from && at.x < to && at.y + HALF.y < LINTEL
}
