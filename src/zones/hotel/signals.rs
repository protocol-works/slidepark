//! What tells the gallery how the three doors stand: at every door a pair of chequered arms that lie
//! across the way while it is shut and point along it when it is open, and a lamp beside its number
//! that burns for as long. Whoever follows the arms from the first door on has the way of the piano.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::board::Board;
use super::fall::smooth;
use super::kit::{Place, Skin};
use super::plan::{DOOR_1, DOOR_2, DOOR_3, FLOORS, FRONT, LEVERS, PLATE, PLATE_UP, WALLS};
use super::state::Hotel;
use crate::interact::film::Year;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// How long an arm is, how wide, and how many fields it has in a row before its point.
const LONG: f32 = 1.12;
const HIGH: f32 = 0.4;
const FIELDS: u8 = 7;
/// The plane they turn in, before everything on the front of the house.
const PLANE: f32 = FRONT + 0.19;
/// Black and white on the sheet of the signs.
pub const INK: [f32; 2] = [0.762, 0.012];
pub const CREAM: [f32; 2] = [0.0245, 0.2935];

/// Where the lamp of each door is: beside its number.
pub const LAMPS: [Vec3; 3] = [
    Vec3::new(WALLS[1] - 0.6, DOOR_1.1 + 0.5, FRONT + 0.12),
    Vec3::new(DOOR_2.1 + 1.1, FLOORS[3], FRONT + 0.12),
    Vec3::new(DOOR_3.1 + 0.42, FLOORS[1], FRONT + 0.12),
];
/// How big its glass is.
const GLASS: f32 = 0.17;
/// The little ones beside the two words on every plate: how big, and where from its middle, to the
/// right and up or down.
const PILOT: f32 = 0.024;
const BESIDE: Vec2 = Vec2::new(0.289, 0.07);

/// Where the lamp beside OPEN is on the plate of `lever`, or the one beside SHUT.
fn pilot(lever: Vec3, open: bool) -> (Vec3, Quat) {
    let up = PLATE_UP.normalize_or(Vec3::Y);
    let turn = Quat::from_rotation_arc(Vec3::Y, up);
    let high = if open { BESIDE.y } else { -BESIDE.y };
    let at = lever + PLATE + Vec3::X * BESIDE.x + up * high;
    (at, turn * Quat::from_rotation_x(FRAC_PI_2))
}

/// One arm: its door, its pivot, and how it is turned when that is shut and open.
#[derive(Clone, Copy, Debug)]
struct Arm {
    node: NodeId,
    door: usize,
    shut: f32,
    open: f32,
}

/// All of them.
#[derive(Clone, Debug)]
pub struct Signals {
    arms: Vec<Arm>,
    pub lamps: [NodeId; 3],
    pilots: [[NodeId; 2]; 3],
    board: Board,
}

/// Where the arms are: by door, their pivots and how they are turned shut and open.
const ARMS: [(usize, Vec3, f32, f32); 6] = {
    const fn v(x: f32, y: f32) -> Vec3 {
        Vec3::new(x, y, PLANE)
    }
    // Under the stage, clear of its number.
    let low = FLOORS[1] - 0.5;
    [
        // Through the wall, to the right.
        (0, v(WALLS[1], DOOR_1.0 - 0.08), FRAC_PI_2, 0.0),
        (0, v(WALLS[1], DOOR_1.1 + 0.08), -FRAC_PI_2, 0.0),
        // Up through the roof.
        (1, v(DOOR_2.0 - 0.06, FLOORS[3]), 0.0, FRAC_PI_2),
        (1, v(DOOR_2.1 + 0.06, FLOORS[3]), PI, FRAC_PI_2),
        // Down through the stage.
        (2, v(DOOR_3.0 - 0.1, low), 0.0, -FRAC_PI_2),
        (2, v(DOOR_3.1 + 0.1, low), PI, PI + FRAC_PI_2),
    ]
};

/// An arm along `+X` from its pivot, chequered, with a point.
fn arm() -> Parts {
    let mut arm = Parts::new();
    let field = (LONG - 0.12) / f32::from(FIELDS);
    let half = HIGH * 0.5;
    for k in 0..FIELDS {
        for (row, low) in [(0_u8, -half), (1, 0.0)] {
            let uv = if (k + row).is_multiple_of(2) {
                INK
            } else {
                CREAM
            };
            let x = f32::from(k) * field - 0.04;
            arm.sheet(1, 1, |u, v| {
                (Vec3::new(x + field * u, low + half * v, 0.012), uv)
            });
        }
    }
    let end = f32::from(FIELDS) * field - 0.04;
    // The point, and an edge all round it.
    arm.sheet(1, 1, |u, v| {
        let y = half * (2.0 * v - 1.0) * (1.0 - 0.96 * u) * 1.35;
        (Vec3::new(end + 0.2 * u, y, 0.012), INK)
    });
    for y in [-half, half] {
        arm.sheet(1, 1, |u, v| {
            let x = if y < 0.0 { u } else { 1.0 - u };
            let z = 0.012 - 0.024 * (1.0 - v);
            (Vec3::new(end * x, y, z), INK)
        });
    }
    // The boss it turns about.
    arm.turned(
        &[(0.075, 0.0), (0.07, 0.03), (0.001, 0.034)].map(|(r, y)| (r, y + 0.013)),
        20,
        Vec3::ZERO,
        Quat::from_rotation_x(FRAC_PI_2),
    );
    arm
}

/// Builds what moves and what burns; `paint` is the enamel of the signs.
pub fn build(scene: &mut Scene, paint: StandardMaterial) -> Signals {
    let arms = ARMS.map(|(door, at, shut, open)| {
        let pose = Pose3::new(at, Quat::from_rotation_z(shut));
        Arm {
            node: arm().spawn(scene, paint, "door-arm", pose),
            door,

            shut,
            open,
        }
    });
    let lit = StandardMaterial::new([1.0, 0.86, 0.6], 0.0, 0.6)
        .with_emissive(1.1)
        .with_rim(0.0);
    let mut lamp = |at: Vec3, size: f32, turn: Quat| {
        let mut glass = Parts::new();
        glass.turned(
            &[(1.0, 0.0), (0.8, 0.3), (0.45, 0.48), (0.001, 0.54)]
                .map(|(r, y)| (r * size, y * size)),
            26,
            Vec3::ZERO,
            turn,
        );
        let pose = Pose3::new(at, Quat::IDENTITY);
        let node = glass.spawn(scene, lit, "door-lamp", pose);
        crate::interact::things::unshadowed(scene, node);
        node
    };
    let face = Quat::from_rotation_x(FRAC_PI_2);
    let lamps = LAMPS.map(|at| lamp(at + Vec3::Z * 0.035, GLASS, face));
    let pilots = LEVERS.map(|lever| {
        [true, false].map(|open| {
            let (at, turn) = pilot(lever, open);
            lamp(at + turn * Vec3::Y * 0.012, PILOT, turn)
        })
    });
    let board = Board::new(scene, lit);
    Signals {
        arms: arms.to_vec(),
        lamps,
        pilots,
        board,
    }
}

/// The cases of the lamps, with their hoods and the dark glass one sees while they are out.
pub fn cases(place: &mut Place<'_>) {
    let face = Quat::from_rotation_x(FRAC_PI_2);
    place.of(Skin::Black, |p| {
        for (lever, open) in LEVERS.into_iter().flat_map(|l| [(l, true), (l, false)]) {
            let (at, turn) = pilot(lever, open);
            p.turned(
                &[
                    (PILOT + 0.01, -0.03),
                    (PILOT + 0.01, 0.008),
                    (PILOT, 0.01),
                    (0.001, 0.01),
                ],
                18,
                at,
                turn,
            );
        }
        for at in LAMPS {
            p.turned(
                &[
                    (GLASS + 0.055, -0.06),
                    (GLASS + 0.055, 0.03),
                    (GLASS, 0.03),
                    (0.001, 0.045),
                ],
                26,
                at,
                face,
            );
            // A peak over it, against the lamps of the ceiling.
            p.sheet(12, 1, |u, v| {
                let a = PI * (0.08 + 0.84 * u);
                let r = GLASS + 0.055;
                let at = at + Vec3::new(a.cos() * r, a.sin() * r, 0.02 + 0.13 * v);
                (at, [u, v])
            });
        }
    });
}

impl Signals {
    /// Moves everything to where `hotel` has it.
    pub fn draw(&self, scene: &mut Scene, hotel: &Hotel) {
        for arm in &self.arms {
            if let Some(mut node) = scene.node_mut_by_id(arm.node) {
                // With the lever, jolts and all.
                let k = smooth(hotel.lever(arm.door));
                let turn = arm.shut + (arm.open - arm.shut) * k;
                node.set_rotation(Quat::from_rotation_z(turn));
            }
        }
        let film = hotel.year == Year::Film;
        for (index, lamp) in self.lamps.into_iter().enumerate() {
            let on = film && hotel.doors[index] > 0.6;
            scene.set_visible(lamp, on);
            for (pilot, open) in self.pilots[index].into_iter().zip([true, false]) {
                scene.set_visible(pilot, film && on == open);
            }
        }
        self.board.draw(scene, hotel);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shut they lie across the way, open they point where things go.
    #[test]
    fn an_open_arm_points_the_way_things_go() {
        for (door, _, shut, open) in ARMS {
            let along = [Vec3::X, Vec3::Y, Vec3::NEG_Y][door];
            let points = |turn: f32| Quat::from_rotation_z(turn) * Vec3::X;
            assert!(points(open).dot(along) > 0.999, "door {door}");
            assert!(points(shut).dot(along).abs() < 0.001, "door {door}");
        }
    }
}
