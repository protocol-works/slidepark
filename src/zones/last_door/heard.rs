//! What there is to hear at the last door, which is next to nothing: laps of water, a tone that rises as one walks and
//! never arrives, and the air of the first room, which comes through the gap. Only the door matters.

use relic::prelude::*;

use super::state::{HANDLE, LastDoor, SWINGS, Stage, WIDE, smooth};
use super::{DOOR, OPENING, TABLE};
use crate::interact::film::{Acts, Climb};

/// How loud the tone gets, and how many frames one has to walk through for one octave of it.
pub(super) const RISES: f32 = 0.16;
pub(super) const OCTAVE: f32 = 14.0;
/// How loud the first room is through the door when that is wide open.
pub(super) const HOME: f32 = 0.7;
/// Between which seconds after the goggles have been laid down the diamond rings, how loud, and how high: it goes up a
/// little as it leaves.
const RINGS: [f32; 2] = [3.4, 6.8];
const STONE: (f32, f32, f32) = (0.12, 2.0, 0.25);

/// How loud the first room is through the gap: nothing before a hand is on the door, then as much as that stands open.
pub(super) fn home(door: &LastDoor) -> f32 {
    HOME * door.stirs() * (door.leaf() / WIDE).clamp(0.0, 1.0)
}

/// How loud the diamond is `t` seconds after the goggles have been laid down.
fn stone(t: f32) -> f32 {
    let [from, to] = RINGS;
    STONE.0 * smooth((t - from) / 1.3) * smooth((to - t) / 2.0)
}

/// Says what is heard of `door`, whose stage was `was` a tick of `dt` seconds ago.
pub(super) fn heard(door: &LastDoor, was: Stage, dt: f32, acts: &mut Acts) {
    // It rises as far as one has walked, stands when one stands, thins out as it dawns, and goes with the frames.
    acts.climb = Climb {
        octaves: door.passed / OCTAVE,
        gain: RISES * door.night() * door.there(),
    };
    if let (Stage::Worn, Stage::Laid(_)) = (was, door.stage) {
        acts.note("late-wood", TABLE, 0.28, 1.7);
    }
    if let Some(t) = door.laid() {
        let passes = |at: f32| t - dt < at && at <= t;
        if passes(0.09) {
            acts.note("late-click", TABLE, 0.18, 1.3);
        }
        let rings = stone(t);
        if rings > 0.0 {
            let up = smooth((t - RINGS[0]) / (RINGS[1] - RINGS[0]));
            acts.keep("late-tone", TABLE + Vec3::Y, rings, STONE.1 + STONE.2 * up);
        }
    }
    let leaf = DOOR + Vec3::new(OPENING.x, 0.98, 0.1);
    if let (Stage::Laid(_), Stage::Tried(..)) = (was, door.stage) {
        acts.note("late-click", leaf, 0.2, 0.8);
    }
    if let Stage::Opening(t, _) = door.stage
        && (t - dt..t).contains(&(SWINGS * 0.97))
    {
        acts.note("late-wood", leaf + Vec3::Z * OPENING.x, 0.12, 0.75);
    }
    let home = home(door);
    if home > 0.0 {
        acts.keep("late-home", DOOR + Vec3::Y, home, 1.0);
    }
}

const _: () = assert!(HANDLE > 1.0 && RISES <= 0.2 && OCTAVE >= 12.0);

#[cfg(test)]
mod tests {
    use super::*;

    /// How loud the first room is, over how far the door is open: all the way up, never a step, and never down again.
    #[test]
    fn the_first_room_comes_through_the_gap() {
        let mut door = LastDoor::default();
        let mut curve = Vec::new();
        for tick in 0..=(HANDLE * 60.0) as usize {
            door.stage = Stage::Tried(tick as f32 / 60.0, 9.0);
            curve.push((door.leaf(), home(&door)));
        }
        for tick in 0..=(SWINGS * 60.0) as usize {
            door.stage = Stage::Opening(tick as f32 / 60.0, 9.0);
            curve.push((door.leaf(), home(&door)));
        }
        for part in curve.chunks(30) {
            println!("leaf {:.2}, gain {:.3}", part[0].0, part[0].1);
        }
        assert_eq!(curve[0].1, 0.0);
        assert!(
            curve
                .windows(2)
                .all(|w| (0.0..0.02).contains(&(w[1].1 - w[0].1)))
        );
        assert!((curve[curve.len() - 1].1 - HOME).abs() < 1e-3);
        door.stage = Stage::Laid(9.0);
        assert_eq!(home(&door), 0.0);
    }

    #[test]
    fn the_diamond_rings_once_and_softly() {
        assert_eq!((stone(3.3), stone(6.9)), (0.0, 0.0));
        let most = (0..100).map(|k| stone(k as f32 * 0.1)).fold(0.0, f32::max);
        assert!((0.08..=0.12).contains(&most), "{most}");
    }
}
