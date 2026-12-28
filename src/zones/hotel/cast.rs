//! The guests, who stand on whatever is their floor: the shared [`Manner`] in a space of their own,
//! turned into the room's.

use relic::prelude::*;

use super::plan::{Cell, FLOORS};
use crate::interact::spec::Pose3;
use crate::zones::guests::{Act, Bearing, Dress, Hat, Manner, Posture};

/// Who is who.
pub const BARMAN: usize = 0;
pub const GUARD: usize = 2;
pub const CONDUCTOR: usize = 4;
pub const SLEEPLESS: usize = 6;
pub const HARPIST: usize = 9;
/// Whose turn it is to pour, and who has the sugar.
pub const POURER: usize = 10;
/// The porter himself, whom nobody has seen yet.
pub const PAGE: usize = 12;
/// How high the stage is over its floor.
pub const ON_STAGE: f32 = 0.195;
/// Whoever waters the pot.
pub const GARDENER: usize = 13;
/// How many there are.
pub const MANY: usize = 14;

/// Somebody, and what is up for them.
#[derive(Clone, Copy, Debug)]
pub struct Guest {
    /// What they are doing, where up is up.
    pub manner: Manner,
    /// Their own space in the room.
    pub frame: Pose3,
    /// Where they stand in it.
    own: Vec3,
    yaw: f32,
    /// How far they have gone down behind something.
    pub low: f32,
    /// How high over their head their hat is, and how far it has turned over up there.
    pub flung: (f32, f32),
}

impl Guest {
    fn new(foot: Vec3, up: Quat, yaw: f32, bearing: Bearing) -> Self {
        // Their own floor is at the origin, a different corner of it for everybody, so that no two
        // of them breathe in step.
        let own = Vec3::new(foot.x, 0.0, foot.y * 1.7 + foot.z);
        Self {
            manner: Manner::new(own, yaw, bearing),
            frame: Pose3::new(foot - up * own, up),
            own,
            yaw,
            low: 0.0,
            flung: (0.0, 0.0),
        }
    }

    /// Stands `by` metres from their own place, on their own floor, turned `yaw` further.
    pub fn stand(&mut self, by: Vec3, yaw: f32) {
        self.manner.stand_at(self.own + by, self.yaw + yaw);
    }

    /// Looks at `at` in the room.
    pub fn watch(&mut self, at: Vec3) {
        self.manner.watch(Some(self.inward(at)));
    }

    /// A point of the room in their own space.
    fn inward(&self, at: Vec3) -> Vec3 {
        self.frame.rotation.inverse() * (at - self.frame.position)
    }

    /// Where they stand in the room, down or not.
    pub fn floor(&self) -> Vec3 {
        self.frame.position + self.frame.rotation * self.own
    }

    /// How their own space lies in the room while they are down as far as they are.
    fn place(&self) -> (Vec3, Quat) {
        let turn = self.frame.rotation;
        (self.frame.position - turn * Vec3::Y * self.low, turn)
    }

    /// Points at something in the room.
    pub fn point(&mut self, at: Vec3) {
        self.manner.act(Act::Point(self.inward(at)));
    }

    /// Holds a hand out, or up, towards `at`.
    pub fn offer(&mut self, at: Vec3) {
        self.manner.act(Act::Offer(self.inward(at)));
    }

    /// Where their parts are in the room.
    pub fn posture(&self) -> Posture {
        let own = self.manner.posture();
        let (at, turn) = self.place();
        let out = |(p, q): (Vec3, Quat)| (at + turn * p, turn * q);
        Posture {
            bearing: own.bearing,
            body: out(own.body),
            hat: {
                let (up, over) = self.flung;
                let (hat, tilt) = own.hat;
                out((hat + Vec3::Y * up, tilt * Quat::from_rotation_x(over)))
            },
            upper: out(own.upper),
            fore: out(own.fore),
            palm: at + turn * own.palm,
        }
    }

    /// Where their hat is in the room.
    pub fn head(&self) -> Vec3 {
        let (at, turn) = self.place();
        at + turn * self.manner.head()
    }
}

/// The tea party's table on the wall of the well, and the way up from it.
pub const TEA: Vec3 = Vec3::new(super::plan::WIDE, 1.45, 0.95);
/// The turn that stands something on that wall.
pub fn on_east_wall() -> Quat {
    Quat::from_rotation_z(std::f32::consts::FRAC_PI_2)
}

/// Where whoever would like some sugar is taken to be.
pub const ASKS: Vec3 = Vec3::new(5.3, 1.62, 2.75);

/// Where the glove with the sugar on it is.
pub fn glove() -> Vec3 {
    let mut guest = guests()[POURER];
    guest.offer(ASKS);
    for _ in 0..240 {
        guest.manner.step(1.0 / 60.0);
    }
    guest.posture().palm
}

/// Everybody where they are at the start.
pub fn guests() -> [Guest; MANY] {
    use std::f32::consts::{FRAC_PI_2, PI};
    let stand = |cell: Cell, right: f32, deep: f32, yaw: f32| {
        Guest::new(
            cell.at(right, 0.0, deep),
            cell.turn(),
            yaw,
            Bearing::Standing,
        )
    };
    let sit = |cell: Cell, right: f32, deep: f32, yaw: f32| {
        Guest::new(cell.at(right, 0.0, deep), cell.turn(), yaw, Bearing::Seated)
    };
    let wall = on_east_wall();
    // Beside the table: one below it and one over it, as the room sees them.
    let tea = |along: f32, yaw: f32| {
        Guest::new(
            TEA + Vec3::new(-0.0, along, 0.0),
            wall,
            yaw,
            Bearing::Seated,
        )
    };
    let up = Quat::IDENTITY;
    [
        stand(Cell::Bar, 0.4, 2.35, PI),
        stand(Cell::Desk, 0.55, 2.2, PI),
        Guest::new(Vec3::new(-1.62, 0.0, -5.75), up, PI + 0.5, Bearing::Seated),
        sit(Cell::Study, -1.6, 1.0, PI - 0.5),
        // On the stage, which is a door, and nobody opens a door that somebody stands on.
        Guest::new(
            Cell::Band.at(0.0, ON_STAGE, 1.25),
            up,
            PI,
            Bearing::Standing,
        ),
        // In the bath, which comes up to the elbows.
        sit(Cell::Parlour, -0.36, 2.93, FRAC_PI_2 + PI),
        stand(Cell::Bed, -0.2, 2.88, PI),
        stand(Cell::Ball, 1.62, 1.5, PI + 0.5),
        stand(Cell::Loft, -1.72, 1.2, PI - 0.5),
        Guest::new(
            Vec3::new(4.5, FLOORS[3] + 1.17, -5.95),
            up,
            PI - 0.9,
            Bearing::Seated,
        ),
        tea(-0.86, -FRAC_PI_2),
        tea(0.86, FRAC_PI_2),
        stand(Cell::Desk, -0.72, 1.0, PI),
        Guest::new(
            super::garden::STANDS,
            up,
            -FRAC_PI_2 - 0.3,
            Bearing::Standing,
        ),
    ]
}

/// What they came in: the greys are for the film, the colours for whoever brings some.
pub const DRESS: [Dress; MANY] = {
    const fn dress(hat: Hat, coat: u32, felt: u32) -> Dress {
        Dress { hat, coat, felt }
    }
    [
        dress(Hat::Trilby, 0x8f8a7e, 0x4a2a24),
        dress(Hat::Bowler, 0x6e1f26, 0x541a20),
        dress(Hat::Bowler, 0x2c3340, 0x17171b),
        dress(Hat::Trilby, 0x6a5636, 0x4a3b26),
        dress(Hat::Top, 0x19191d, 0x121215),
        dress(Hat::Cloche, 0x7d5a76, 0x9b3d56),
        dress(Hat::Cloche, 0x8d9aa8, 0x7e93a8),
        dress(Hat::Top, 0xa8a294, 0x1b1a1d),
        dress(Hat::Bowler, 0x4c5a3a, 0x2a2f22),
        dress(Hat::Cloche, 0xe8e2d2, 0xd9b64c),
        dress(Hat::Cloche, 0x3a5a4c, 0x7a3346),
        dress(Hat::Trilby, 0x74492c, 0x3c2a1e),
        dress(Hat::Bowler, 0x7a2028, 0x7a2028),
        dress(Hat::Trilby, 0x5d6b3a, 0xb89a5a),
    ]
};

#[cfg(test)]
mod tests {
    const READER: usize = 3;
    const KNITTER: usize = 5;
    use super::*;

    #[test]
    fn guests_on_walls_and_ceilings_look_at_what_they_are_told_to() {
        for (index, mut guest) in guests().into_iter().enumerate() {
            let head = guest.head();
            let ahead = guest.posture().hat.1 * Vec3::NEG_Z;
            let at = head + ahead * 3.0 + guest.frame.rotation * Vec3::new(0.3, 0.5, 0.2);
            guest.watch(at);
            for _ in 0..400 {
                guest.manner.step(1.0 / 60.0);
            }
            let (hat, turn) = guest.posture().hat;
            let off = (turn * Vec3::NEG_Z).angle_between(at - hat);
            assert!(off < 0.2, "guest {index} looks {off} rad past it");
        }
    }

    #[test]
    fn guests_have_their_feet_on_their_own_floor() {
        for cell in [Cell::Study, Cell::Parlour, Cell::Bed, Cell::Ball] {
            let index = match cell {
                Cell::Study => READER,
                Cell::Parlour => KNITTER,
                Cell::Bed => SLEEPLESS,
                _ => 7,
            };
            let guest = guests()[index];
            let up = guest.head() - guest.posture().body.0;
            assert!(up.normalize().dot(-cell.down()) > 0.98, "{cell:?}");
        }
    }
}
