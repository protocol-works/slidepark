//! Who comes to the picture house, on which evening, and where they sit or stand.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use crate::zones::cinema::{floor_y, seats};
use crate::zones::guests::{Bearing, Dress, Hat, Manner};

/// How many there are in the end.
pub const GUESTS: usize = 21;
/// The one who holds the programme up, and the one who holds out their gloves.
pub const READER: usize = 5;
pub const NEAREST: usize = 20;

/// Everybody who has a seat, in the order of [`GUESTS`] after the first: row, side and number.
pub const TAKEN: [(u32, f32, u32); 13] = [
    // Those who were early.
    (0, -1.0, 1),
    (0, 1.0, 2),
    (3, -1.0, 4),
    (5, 1.0, 1),
    // With the first reel back, the word gets about.
    (0, -1.0, 4),
    (2, -1.0, 2),
    (2, 1.0, 6),
    (4, 1.0, 3),
    (6, -1.0, 1),
    // And with the second.
    (1, -1.0, 3),
    (3, 1.0, 2),
    (5, -1.0, 5),
    (9, 1.0, 1),
];
/// Index of the first of those who come only to stand in the way, and of the one before all of
/// them, who joins them.
const STANDING: usize = 1 + TAKEN.len();
/// Where the crowd stands in front of the door, and where it steps aside to.
const STANDS: [[(f32, f32); 2]; 8] = [
    [(-6.35, -4.55), (-6.5, -3.4)],
    [(-6.45, -5.8), (-6.55, -4.12)],
    [(-5.95, -5.2), (-6.02, -4.14)],
    [(-5.4, -5.85), (-5.46, -4.1)],
    [(-5.5, -4.6), (-6.05, -3.5)],
    [(-4.95, -5.3), (-4.92, -4.16)],
    [(-6.0, -4.1), (-6.5, -2.75)],
    [(-4.92, -4.5), (-5.95, -2.85)],
];

/// And where they stand on opening night: along the back wall, on either side of the hoist.
const USHERS: [f32; 8] = [-1.0, 3.2, -1.9, 4.1, -2.8, 5.0, -3.7, -4.6];

/// The reels that have to be back before guest `index` comes.
pub fn since(index: usize) -> u8 {
    match index {
        0..5 => 0,
        5..10 => 1,
        _ => 2,
    }
}

/// Everybody where they are when they come.
pub fn everybody() -> [Manner; GUESTS] {
    std::array::from_fn(|index| {
        if let Some((row, side, number)) = index.checked_sub(1).and_then(|k| TAKEN.get(k)) {
            let at = seats::place(*row, *side, *number);
            return Manner::new(at, 0.0, Bearing::Seated);
        }
        let (at, yaw) = stands(index, 0, 0.0);
        Manner::new(at, yaw, Bearing::Standing)
    })
}

/// Where guest `index`, who has no seat, stands with `reels` back, `aside` so far out of the way.
pub fn stands(index: usize, reels: u8, aside: f32) -> (Vec3, f32) {
    let place = |(x, z): (f32, f32)| Vec3::new(x, floor_y(z), z);
    if index == 0 && reels < 2 {
        return (place((-6.15, -3.55)), -FRAC_PI_2);
    }
    let slot = if index == 0 { 0 } else { index + 1 - STANDING };
    if reels > 2 {
        return (place((USHERS[slot.min(USHERS.len() - 1)], 10.3)), 0.0);
    }
    let [before, after] = STANDS[slot.min(STANDS.len() - 1)];
    // One after the other.
    let own = (aside * 1.6 - 0.08 * slot as f32).clamp(0.0, 1.0);
    let at = place(before).lerp(place(after), own);
    // They look the way they wait for something to come from.
    (at, -FRAC_PI_2 - 0.5 * own * PI)
}

/// Whether guest `index` is on their feet.
pub fn on_their_feet(index: usize) -> bool {
    index == 0 || index >= STANDING
}

/// What guest `index` came in.
pub fn dress(index: usize) -> Dress {
    const HATS: [Hat; 7] = [
        Hat::Bowler,
        Hat::Top,
        Hat::Cloche,
        Hat::Trilby,
        Hat::Bowler,
        Hat::Cloche,
        Hat::Top,
    ];
    const COATS: [u32; 8] = [
        0x2f3a4a, 0x4a2f2c, 0x3a5a4c, 0x5a4a34, 0x3c3a48, 0x6a3440, 0x2c4a58, 0x54503a,
    ];
    const FELTS: [u32; 5] = [0x1c1b1e, 0x17161a, 0x7a3346, 0x3a3128, 0x201f24];
    Dress {
        hat: HATS[index % HATS.len()],
        coat: COATS[index % COATS.len()],
        felt: FELTS[index % FELTS.len()],
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_has_a_place_of_their_own() {
        for reels in 0..4 {
            for aside in [0.0, 1.0] {
                let there: Vec<Vec3> = (0..GUESTS)
                    .filter(|index| since(*index) <= reels)
                    .map(|index| {
                        if on_their_feet(index) {
                            stands(index, reels, aside).0
                        } else {
                            everybody()[index].head().with_y(0.0)
                        }
                    })
                    .collect();
                for (k, a) in there.iter().enumerate() {
                    for b in &there[k + 1..] {
                        assert!(a.distance(*b) > 0.42, "{a} and {b} with {reels} reels");
                    }
                }
            }
        }
    }

    #[test]
    fn the_way_to_the_door_is_clear_once_they_have_made_room() {
        for index in (0..GUESTS).filter(|index| on_their_feet(*index)) {
            let (at, _) = stands(index, 2, 1.0);
            assert!(at.z > -4.3, "guest {index} still stands at {at}");
        }
    }
}
