//! Where everything in the hotel is: one tall stairwell, and before its north side a facade of nine
//! rooms open to the front like a doll's house, every one with a down of its own.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

/// Half the width of the well, the wall behind the arrival, and the height of the ceiling.
pub const WIDE: f32 = 7.2;
pub const SOUTH: f32 = 7.0;
pub const CEILING: f32 = 14.0;
/// The open front of the rooms, and the wall behind them.
pub const FRONT: f32 = -4.5;
pub const BACK: f32 = -7.9;
/// The middles of the walls between the rooms, and of the floors.
pub const WALLS: [f32; 4] = [-WIDE, -2.3, 2.3, WIDE];
pub const FLOORS: [f32; 4] = [0.0, 4.32, 7.56, 10.8];
/// How thick both are.
pub const THICK: f32 = 0.24;
/// How deep from the front the holes in them go.
pub const HOLE_BACK: f32 = -6.95;

/// The gallery: its floor, its front edge, and the top of its rail.
pub const GALLERY: f32 = 4.9;
pub const EDGE: f32 = 4.2;
pub const RAIL: f32 = GALLERY + 1.0;
/// Where the palm comes over the edge: the gap in the balustrade.
pub const GAP: (f32, f32) = (4.35, 5.65);

/// The holes a grand piano fits through, as `(low, high)` along the wall or floor they are in.
pub const HOLE_DA: (f32, f32) = (-5.8, -3.6);
pub const DOOR_1: (f32, f32) = (7.95, 10.05);
pub const DOOR_2: (f32, f32) = (-1.08, 1.08);
pub const ARCH_BC: (f32, f32) = (8.55, 10.68);
pub const HOLE_CF: (f32, f32) = (3.7, 5.9);
pub const ARCH_FE: (f32, f32) = (4.85, 7.0);
pub const DOOR_3: (f32, f32) = (-1.08, 1.08);

/// The way out through the safe: the middle of its round doorway, and its front.
pub const SAFE: Vec3 = Vec3::new(0.0, 1.22, -6.25);
/// The top of the safe.
pub const SAFE_TOP: f32 = 2.42;
/// Where the slide starts.
pub const MOUTH: Vec3 = Vec3::new(0.0, 1.22, -6.9);
/// The lip of the slide that arrives.
pub const LIP: Vec3 = Vec3::new(0.0, 1.1, SOUTH);

/// The planter: where a coconut lies in it.
pub const HOLLOW: Vec3 = Vec3::new(-3.1, 0.8, 0.6);
/// The dish on the rail of the gallery, right beside the levers, into which the guests throw back what they caught: its
/// floor, and how far to either side of its middle things lie in it.
pub const DISH: Vec3 = Vec3::new(2.04, RAIL + 0.03, EDGE + 0.07);
pub const LIES: f32 = 0.3;
/// The three levers, on this side of the rail: their knobs come a hand over it, so that whoever pulls
/// one has the house behind it in view, and they still leave the view of the safe free.
pub const LEVERS: [Vec3; 3] = [
    Vec3::new(0.0, RAIL - 0.08, EDGE + 0.2),
    Vec3::new(0.62, RAIL - 0.08, EDGE + 0.2),
    Vec3::new(1.24, RAIL - 0.08, EDGE + 0.2),
];
/// The knob of lever `index`, half way between its two ends: at eye level, so that whoever has an eye
/// on it has the doors behind it in view.
pub fn knob(index: usize) -> Vec3 {
    LEVERS[index] + Vec3::new(0.0, 0.5, 0.15)
}

/// How a lever is turned while its door is shut, and by how much less while it is open.
pub const LEANS: (f32, f32) = (0.60, 0.58);
/// The plate under a lever: its middle, and which way is up on it.
pub const PLATE: Vec3 = Vec3::new(0.0, -0.225, 0.15);
pub const PLATE_UP: Vec3 = Vec3::new(0.0, 0.83, -0.56);

/// Everything of lever `index` that one can take hold of or point at, as balls: its plate, its foot,
/// and its upper half with the knob, wherever that is just now.
pub fn grips(index: usize) -> [(Vec3, f32); 4] {
    let foot = LEVERS[index] - Vec3::Y * 0.1;
    let along = |lean: f32, up: f32| foot + Quat::from_rotation_x(lean) * Vec3::Y * up;
    let (shut, less) = LEANS;
    [
        (LEVERS[index] + PLATE, 0.17),
        (along(shut - less * 0.5, 0.24), 0.13),
        (along(shut, 0.5), 0.15),
        (along(shut - less, 0.5), 0.15),
    ]
}

/// Where the piano hangs in the air for whoever is on the gallery, and where it does while nobody
/// is: in the middle of the picture for whoever comes in, before the pale fan of the bandstand.
pub const PERCH: Vec3 = Vec3::new(-1.55, 5.72, 3.1);
pub const ADRIFT: Vec3 = Vec3::new(0.05, 3.72, -0.6);
/// Where the rope it is pulled up on comes from: the hoist runs along the ceiling, from over the
/// gallery to over the middle of the well.
pub const HOIST: Vec3 = Vec3::new(-1.55, CEILING - 0.05, 2.9);
pub const TROLLEY: Vec3 = Vec3::new(0.25, CEILING - 0.05, -0.9);
/// The flower box at the end of the gallery where the palm's crown comes to lie.
pub const CROWN: Vec3 = Vec3::new(6.35, GALLERY + 0.86, 5.0);
/// Where a ball has been lying about up there.
pub const PLAYS: Vec3 = Vec3::new(-3.6, GALLERY + 0.21, 5.9);
/// The desk bell.
pub const BELL: Vec3 = Vec3::new(4.1, 1.13, -5.05);
/// The bath on the ceiling over the lobby, and its cord.
pub const BATH: Vec3 = Vec3::new(4.3, 4.62, 5.6);
pub const CORD: Vec3 = Vec3::new(3.2, 1.55, 5.6);
/// The hook of the fire bucket: on a post of its own, where nobody who comes in can miss it.
pub const HOOK: Vec3 = Vec3::new(1.75, 1.12, 0.9);

/// The sunflower beside it, whose head is there when it stands up.
pub const FLOWER: Vec3 = Vec3::new(2.45, 1.22, 0.86);

/// The rooms, by row from the bottom and from the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cell {
    Bar,
    Safe,
    Desk,
    /// Upside down, under the bedroom.
    Study,
    Band,
    /// On its left side.
    Parlour,
    /// On its right side.
    Bed,
    Ball,
    Loft,
}

impl Cell {
    /// All of them, in the order of the facade.
    pub const ALL: [Self; 9] = [
        Self::Bar,
        Self::Safe,
        Self::Desk,
        Self::Study,
        Self::Band,
        Self::Parlour,
        Self::Bed,
        Self::Ball,
        Self::Loft,
    ];

    /// Column and row.
    pub const fn place(self) -> (usize, usize) {
        let index = self as usize;
        (index % 3, index / 3)
    }

    /// The way things fall in it.
    pub const fn down(self) -> Vec3 {
        match self {
            Self::Study | Self::Ball => Vec3::Y,
            Self::Parlour => Vec3::NEG_X,
            Self::Bed => Vec3::X,
            _ => Vec3::NEG_Y,
        }
    }

    /// The turn that stands something on its floor; the open front stays in front.
    pub fn turn(self) -> Quat {
        Quat::from_rotation_z(match self {
            Self::Study | Self::Ball => PI,
            Self::Parlour => -FRAC_PI_2,
            Self::Bed => FRAC_PI_2,
            _ => 0.0,
        })
    }

    /// The lowest and the highest corner of the air in it.
    pub fn air(self) -> (Vec3, Vec3) {
        let (column, row) = self.place();
        let half = THICK * 0.5;
        let low = if row == 0 { 0.0 } else { FLOORS[row] + half };
        (
            Vec3::new(WALLS[column] + half, low, BACK),
            Vec3::new(WALLS[column + 1] - half, FLOORS[row + 1] - half, FRONT),
        )
    }

    /// The middle of its floor, at the open front.
    pub fn foot(self) -> Vec3 {
        let (low, high) = self.air();
        let middle = (low + high) * 0.5;
        let half = (high - low) * 0.5;
        let down = self.down();
        (middle + down * half.dot(down.abs())).with_z(FRONT)
    }

    /// How wide it is across, and how high, for who stands in it.
    pub fn size(self) -> Vec2 {
        let (low, high) = self.air();
        let size = high - low;
        if self.down().x == 0.0 {
            Vec2::new(size.x, size.y)
        } else {
            Vec2::new(size.y, size.x)
        }
    }

    /// A point of the room given as metres to the right of the middle, up from the floor and in
    /// from the front, for who stands in it.
    pub fn at(self, right: f32, up: f32, deep: f32) -> Vec3 {
        self.foot() + self.turn() * Vec3::new(right, up, -deep)
    }
}

/// Which way things fall at `point`: every room has its own down, and the well has everybody's.
pub fn down_at(point: Vec3) -> Vec3 {
    if point.z > FRONT || point.y > FLOORS[3] {
        return Vec3::NEG_Y;
    }
    let inside = |cell: &&Cell| {
        let (low, high) = cell.air();
        let half = THICK * 0.5;
        point.x > low.x - half
            && point.x < high.x + half
            && point.y > low.y - half
            && point.y < high.y + half
    };
    Cell::ALL
        .iter()
        .find(inside)
        .map_or(Vec3::NEG_Y, |cell| cell.down())
}

/// The trunk of the palm that was planted in 1936, as it is today: points along the middle of the
/// way on top of it, from the spilled earth to the edge of the gallery.
pub const TRUNK: [Vec3; 12] = [
    Vec3::new(-1.15, 0.0, 1.35),
    Vec3::new(-2.0, 0.32, 1.0),
    Vec3::new(-3.1, 0.78, 0.45),
    Vec3::new(-4.45, 1.42, -0.7),
    Vec3::new(-4.55, 2.0, -2.2),
    Vec3::new(-3.0, 2.55, -3.35),
    Vec3::new(-0.6, 3.05, -3.6),
    Vec3::new(1.9, 3.55, -3.3),
    Vec3::new(4.0, 4.05, -2.2),
    Vec3::new(5.0, 4.45, -0.3),
    Vec3::new(5.05, 4.75, 2.0),
    Vec3::new(5.0, GALLERY, EDGE + 0.1),
];

/// The way up the trunk as a curve.
pub fn trunk() -> CatmullRomCurve3 {
    CatmullRomCurve3::new(TRUNK.to_vec())
}

/// Half the width of the way on top of the trunk.
pub const TREAD: f32 = 0.52;

/// How far `feet` are from the trunk: to the side of its middle, and over its top.
pub fn from_trunk(feet: Vec3) -> (f32, f32) {
    let mut best = (f32::MAX, 0.0_f32);
    for pair in TRUNK.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let way = (b - a).with_y(0.0);
        let k = ((feet - a).dot(way) / way.length_squared()).clamp(0.0, 1.0);
        let on = a.lerp(b, k);
        let aside = (feet - on).with_y(0.0).length();
        let over = feet.y - on.y;
        // Under the high end and on it are different places.
        let far = aside + over.abs() * 0.25;
        if far < best.0 + best.1.abs() * 0.25 || best.0 == f32::MAX {
            best = (aside, over);
        }
    }
    best
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_stands_on_their_own_floor() {
        for cell in Cell::ALL {
            let foot = cell.foot();
            let (low, high) = cell.air();
            let up = cell.turn() * Vec3::Y;
            assert!(up.distance(-cell.down()) < 1e-5, "{cell:?}");
            let head = cell.at(0.0, 1.7, 1.0);
            assert!(head.cmpge(low - 1e-3).all() && head.cmple(high + 1e-3).all());
            assert!((head - foot).dot(up) > 1.69);
        }
    }

    #[test]
    fn the_trunk_is_a_gentle_way_up() {
        for pair in TRUNK.windows(2) {
            let way = pair[1] - pair[0];
            let slope = way.y / way.with_y(0.0).length();
            assert!((0.0..0.5).contains(&slope), "{pair:?} climbs {slope}");
        }
    }
}
