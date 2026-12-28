//! Who comes to the picture house, on which evening, and where they sit or stand.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use crate::zones::cinema::{floor_y, hash, seats};
use crate::zones::guests::{Bearing, Dress, Hat, Manner, Style};

/// How many there are in the end.
pub const GUESTS: usize = 21;
/// The one who holds the programme up, and the one who holds out their gloves.
pub const READER: usize = 5;
pub const NEAREST: usize = 20;

/// Everybody who has a seat, in the order of [`GUESTS`] after the first: row, side and number. By the
/// third evening they sit one behind the other up to the hoist, no further apart than a reel is
/// thrown.
pub const TAKEN: [(u32, f32, u32); 13] = [
    // Those who were early.
    (0, -1.0, 1),
    (0, 1.0, 2),
    (3, -1.0, 4),
    (5, -1.0, 0),
    // With the first reel back, the word gets about.
    (0, -1.0, 4),
    (2, -1.0, 1),
    (2, 1.0, 6),
    (8, 1.0, 0),
    (6, 1.0, 0),
    // And with the second.
    (1, -1.0, 3),
    (3, -1.0, 0),
    (10, 1.0, 1),
    (12, 1.0, 0),
];
/// Index of the first of those who come only to stand in the way, and of the one before all of
/// them, who joins them.
const STANDING: usize = 1 + TAKEN.len();
/// Where the crowd stands in front of the door, where it makes way to, and the seconds each waits
/// before setting out: two by two up the aisle along the wall, whoever is nearest to that first.
const STANDS: [([(f32, f32); 2], f32); 8] = [
    ([(-6.35, -4.55), (-6.62, -1.75)], 0.0),
    ([(-6.45, -5.8), (-6.62, -2.95)], 0.50),
    ([(-5.95, -5.2), (-6.62, -2.35)], 0.29),
    ([(-5.4, -5.85), (-6.62, -3.55)], 0.65),
    ([(-5.5, -4.6), (-6.02, -2.35)], 0.11),
    ([(-4.95, -5.3), (-6.02, -3.55)], 1.06),
    ([(-6.0, -4.1), (-6.02, -1.75)], 0.0),
    ([(-4.92, -4.5), (-6.02, -2.95)], 0.90),
];
/// Seconds until the last of them is there, how fast they walk, and where the aisle begins: round
/// the end of the first row.
const WALKS: (f32, f32, f32) = (2.35, 1.7, -3.9);
/// Where the one without a seat stands on the first evening, clear of the bags for whoever comes out of
/// the slide, and on the second.
const EARLY: [(f32, f32); 2] = [(-6.3, -1.5), (-6.15, -3.55)];

/// And where they stand on opening night: along the back wall, on either side of the hoist.
const USHERS: [f32; 8] = [0.0, 2.4, -0.9, 3.3, -1.8, 4.2, -2.7, -3.6];

/// From where to where they stand in a line.
pub const LINES: [(f32, f32); 2] = [(-3.85, 0.25), (2.15, 4.45)];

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
        let size = dress(index).1.size();
        if let Some((row, side, number)) = index.checked_sub(1).and_then(|k| TAKEN.get(k)) {
            let at = seats::place(*row, *side, *number);
            return Manner::new(at, 0.0, Bearing::Seated).sized(size);
        }
        let (at, yaw) = stands(index, 0, 0.0);
        Manner::new(at, yaw, Bearing::Standing).sized(size)
    })
}

/// Where guest `index`, who has no seat, stands with `reels` back, `aside` so far out of the way.
pub fn stands(index: usize, reels: u8, aside: f32) -> (Vec3, f32) {
    let place = |(x, z): (f32, f32)| Vec3::new(x, floor_y(z), z);
    if let Some(at) = EARLY.get(usize::from(reels)).filter(|_| index == 0) {
        return (place(*at), -FRAC_PI_2);
    }
    let slot = if index == 0 { 0 } else { index + 1 - STANDING };
    if reels > 2 {
        return (place((USHERS[slot.min(USHERS.len() - 1)], 10.3)), 0.0);
    }
    let ([before, after], waits) = STANDS[slot.min(STANDS.len() - 1)];
    let (lasts, pace, gate) = WALKS;
    let (from, to) = (Vec2::from(before), Vec2::from(after));
    let corner = Vec2::new(to.x, gate.max(from.y));
    let first = from.distance(corner);
    let gone = ((aside * lasts - waits) * pace).max(0.0);
    let at = if gone < first {
        from.lerp(corner, gone / first)
    } else {
        corner.lerp(to, ((gone - first) / corner.distance(to)).min(1.0))
    };
    // They look the way they wait for something to come from, and then at the door.
    let turned = (gone / first.max(0.1)).min(1.0);
    (place((at.x, at.y)), -FRAC_PI_2 * (1.0 - turned))
}

/// Whether guest `index` is on their feet.
pub fn on_their_feet(index: usize) -> bool {
    index == 0 || index >= STANDING
}

/// Somebody who comes to the pictures: what they wear, and what they look like from behind.
/// Everybody is somebody else.
pub fn person(index: usize) -> (Dress, Style) {
    const STYLES: [(Style, Hat); 13] = [
        (Style::Long, Hat::Bowler),
        (Style::Gown, Hat::Cloche),
        (Style::Short, Hat::Top),
        (Style::Long, Hat::Trilby),
        (Style::Gown, Hat::Cloche),
        (Style::Short, Hat::Bowler),
        (Style::Long, Hat::Trilby),
        (Style::Child, Hat::Boater),
        (Style::Gown, Hat::Cloche),
        (Style::Short, Hat::Top),
        (Style::Long, Hat::Bowler),
        (Style::Short, Hat::Trilby),
        (Style::Gown, Hat::Boater),
    ];
    // Dark cloth of all kinds, and gowns that are kept for an evening like this.
    const COATS: [u32; 9] = [
        0x2b323c, 0x3d2f2b, 0x35403a, 0x4a4033, 0x302e38, 0x4c343b, 0x2f3c43, 0x47453a, 0x28282c,
    ];
    const GOWNS: [u32; 7] = [
        0x742a36, 0x35564d, 0x47667e, 0x4b4662, 0x8e5e4c, 0x5a6670, 0x7c6670,
    ];
    const FELTS: [u32; 5] = [0x1c1b1e, 0x17161a, 0x4a2a30, 0x3a3128, 0x201f24];
    let (style, hat) = STYLES[index % STYLES.len()];
    // Not the same row after row.
    let which = (hash(index as u32, 57) * 997.0) as usize;
    let coat = match style {
        Style::Gown => GOWNS[which % GOWNS.len()],
        _ => COATS[which % COATS.len()],
    };
    let felt = match hat {
        Hat::Boater => 0xc8b078,
        // It goes with the gown.
        Hat::Cloche => coat,
        _ => FELTS[which % FELTS.len()],
    };
    (Dress { hat, coat, felt }, style)
}

/// What guest `index` came in. The [`READER`] is a lady with long gloves, and the [`NEAREST`] a
/// gentleman in a dinner jacket.
pub fn dress(index: usize) -> (Dress, Style) {
    match index {
        READER => person(1),
        NEAREST => person(2),
        // Two small ones, who have come to see the ball.
        3 | 16 => person(7 + index * 13),
        _ => person(index + usize::from(index % 13 == 7)),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn everybody_has_a_place_of_their_own() {
        for reels in 0..4 {
            // On the way there as well.
            for step in 0..=40_u8 {
                let aside = f32::from(step) / 40.0;
                let there: Vec<Vec3> = (0..GUESTS)
                    .filter(|index| since(*index) <= reels)
                    .map(|index| {
                        if on_their_feet(index) {
                            stands(index, reels, aside).0.with_y(0.0)
                        } else {
                            everybody()[index].head().with_y(0.0)
                        }
                    })
                    .collect();
                for (k, a) in there.iter().enumerate() {
                    for b in &there[k + 1..] {
                        let apart = a.distance(*b);
                        assert!(apart > 0.54, "{a} and {b} with {reels} reels at {aside}");
                    }
                }
            }
        }
    }

    #[test]
    fn the_way_to_the_door_is_clear_once_they_have_made_room() {
        for index in (0..GUESTS).filter(|index| on_their_feet(*index)) {
            let (at, _) = stands(index, 2, 1.0);
            assert!(at.z > -3.7, "guest {index} still stands at {at}");
            assert!(at.x < -5.9, "guest {index} is among the seats at {at}");
        }
    }
}
