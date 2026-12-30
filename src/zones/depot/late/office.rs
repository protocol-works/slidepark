//! The office of the foreman, whose ledgers have titles, and whose clock goes in 1988. They stand before what
//! the first lap has there.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::super::{HALF_L, HALF_W};
use super::Kit;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// The wall behind the shelves, and the middle of the clock over the notice board on the wall beside it.
const WALL: f32 = HALF_L;
const CLOCK: Vec3 = Vec3::new(HALF_W - 0.04, 2.40, 17.2);
/// The notice board: its middle and half of it.
const BOARD: (Vec3, Vec2) = (Vec3::new(HALF_W - 0.056, 1.65, 17.2), Vec2::new(0.74, 0.49));
/// The shelves: from where to where, how high the first is, and how far they are apart.
const SHELVES: (f32, f32, f32, f32) = (4.995, 6.495, 1.315, 0.38);
/// Spines on the sheet.
const SPINES: usize = 24;
/// Seconds past midnight when the evening begins.
const HOUR: f32 = (19.0 * 60.0 + 41.0) * 60.0;

/// Three shelves of ledgers.
pub fn ledgers(scene: &mut Scene, kit: &Kit) -> NodeId {
    let mut books = Parts::new();
    let (from, to, first, apart) = SHELVES;
    for shelf in 0..3 {
        let y = first + apart * shelf as f32;
        let mut x = from;
        let mut n = shelf * 17 + 3;
        while x < to - 0.03 {
            let odd = |k: usize| ((n * k) % 11) as f32 / 10.0;
            let wide = (0.044 + 0.030 * odd(7)).min(to - x);
            let high = 0.324 + 0.014 * odd(5);
            let front = WALL - 0.290 + 0.007 * odd(3);
            let [u0, u1] = [0.0, 1.0].map(|k| ((n * 5 % SPINES) as f32 + 0.02 + 0.96 * k) / SPINES as f32);
            // The spine is round; its right is towards `-X` for whoever looks at it.
            books.sheet(8, 1, |u, v| {
                let round = 0.007 * (1.0 - (2.0 * u - 1.0).powi(2));
                let at = Vec3::new(x + wide * (1.0 - u) - 0.0008, y + high * v, front - round);
                (at, [u0 + (u1 - u0) * u, 0.498 - 0.496 * v])
            });
            // Its boards and its top, in the same cloth.
            let cloth = [u0 + 0.01, 0.10, u0 + 0.02, 0.14];
            let deep = 0.12;
            let mid = Vec3::new(x + wide * 0.5, y + high * 0.5, front + deep * 0.5);
            books
                .card(mid - Vec3::X * wide * 0.5, Vec3::Z * deep, Vec3::Y * high, cloth)
                .card(mid + Vec3::X * wide * 0.5, Vec3::NEG_Z * deep, Vec3::Y * high, cloth)
                .card(mid + Vec3::Y * high * 0.5, Vec3::NEG_X * wide, Vec3::Z * deep, cloth);
            x += wide + 0.0015;
            n += 1;
        }
    }
    // And cork, with papers on it that nobody has taken down.
    let (at, half) = BOARD;
    let cork = [0.3345, 0.501, 0.999, 0.999];
    books.card(at, Vec3::Z * half.x * 2.0, Vec3::Y * half.y * 2.0, cork);
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    books.spawn(scene, kit.office, "late-ledgers", still)
}

/// A clock that goes: its case and dial, and its two long hands.
pub struct Clock {
    pub nodes: [NodeId; 4],
}

impl Clock {
    /// Hangs it over the one that stopped.
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        // Built to look along `-Z`, and turned to look into the room.
        let still = Pose3::new(CLOCK, Self::hangs());
        let out = Quat::from_rotation_x(-FRAC_PI_2);
        let mut case = Parts::new();
        case.turned(
            &[
                (0.196, 0.0),
                (0.204, 0.020),
                (0.204, 0.052),
                (0.194, 0.066),
                (0.182, 0.066),
                (0.178, 0.050),
            ],
            48,
            Vec3::ZERO,
            out,
        );
        let mut dial = Parts::new();
        let corner = [0.001, 0.501, 0.332, 0.999];
        dial.dial(Vec3::NEG_Z * 0.052, Vec3::NEG_X * 0.182, Vec3::Y * 0.182, 0.0, corner);
        let mut hour = Parts::new();
        let turn = Self::hand(0.0, 43_200.0);
        hour.block(Vec3::new(0.013, 0.100, 0.002), 0.0009, turn * Vec3::Y * 0.036 - Vec3::Z * 0.055, turn);
        let mut minute = Parts::new();
        minute.block(Vec3::new(0.009, 0.155, 0.002), 0.0009, Vec3::new(0.0, 0.060, -0.058), Quat::IDENTITY);
        let mut second = Parts::new();
        second
            .block(Vec3::new(0.0035, 0.185, 0.0016), 0.0007, Vec3::new(0.0, 0.058, -0.061), Quat::IDENTITY)
            .turned(&[(0.0, 0.054), (0.009, 0.054), (0.008, 0.064), (0.0, 0.065)], 16, Vec3::ZERO, out);
        // The short hand and the case are of one enamel.
        let black = kit.stuff.paint(0x1c1b1c);
        let mut shell = case;
        shell.add(&hour.mesh(), Mat4::IDENTITY);
        Self {
            nodes: [
                shell.spawn(scene, black, "late-clock", still),
                dial.spawn(scene, kit.office, "late-dial", still),
                minute.spawn(scene, black, "late-minute", still),
                second.spawn(scene, kit.stuff.paint(0xa8322a), "late-second", still),
            ],
        }
    }

    fn hangs() -> Quat {
        Quat::from_rotation_y(FRAC_PI_2)
    }

    /// How the hand is turned that goes round once in `round` seconds, `time` seconds into the evening.
    fn hand(time: f32, round: f32) -> Quat {
        Quat::from_rotation_z(((HOUR + time) / round).fract() * TAU)
    }

    /// Sets the hands.
    pub fn draw(&self, scene: &mut Scene, time: f32) {
        // The long one creeps; the thin one moves on once a second.
        let tick = time.floor() + super::state::ease((time.fract() * 5.0).min(1.0));
        for (node, turn) in [
            (self.nodes[2], Self::hand(time, 3_600.0)),
            (self.nodes[3], Quat::from_rotation_z((tick / 60.0).fract() * TAU)),
        ] {
            if let Some(place) = scene.transform_mut(node) {
                place.rotation = Self::hangs() * turn;
            }
        }
    }
}
