//! The house on its feet. They have no faces and make no sound but with their gloves, so joy is all
//! arms and hats: some clap at the chest and some over their heads, a third wave their hats, some
//! throw them up, and the children jump. A few have waited to see who it is, and only get up when
//! that somebody has come up on the stage.

use relic::prelude::*;

use super::{Night, SCREEN, bow};
use crate::zones::guests::{Act, Bearing, Manner};

/// Seconds somebody stays in their seat when the colour has come, and up to one more.
const LINGERS: f32 = 0.5;
/// Seconds they clap before they think of something better.
const CLAPS: f32 = 1.4;
/// How far back a hat can be thrown up: over the rows behind that is the balcony.
const OPEN: f32 = 4.6;

/// Something of its own for whoever has their place at `feet`, `0.0..1.0`, another for each `salt`.
fn own(feet: Vec3, salt: f32) -> f32 {
    ((feet.x * 12.9898 + feet.z * 78.233 + salt * 37.719).sin() * 4375.85).rem_euclid(1.0)
}

/// Seconds since whoever has the seat at `feet` got up; negative before that.
pub(super) fn risen(night: Night, feet: Vec3, climbed: f32) -> f32 {
    if is_late(feet) {
        climbed - 1.2 - 4.6 * own(feet, 2.0)
    } else {
        let head = Manner::new(feet, 0.0, Bearing::Seated).head();
        night.since(head) - LINGERS - own(feet, 1.0)
    }
}

/// Whether whoever has the seat at `feet` is one of the last to get up.
fn is_late(feet: Vec3) -> bool {
    own(feet, 3.0) > 0.955
}

/// How `guest` shows it, and whether they jump.
fn joy(guest: &Manner) -> (Act, bool) {
    let feet = guest.feet();
    let k = own(feet, 4.0);
    if guest.size() < 0.9 {
        return (if k < 0.5 { Act::ClapHigh } else { Act::Wave }, true);
    }
    let act = match k {
        ..0.30 => Act::Clap,
        ..0.52 => Act::ClapHigh,
        0.86.. if feet.z < OPEN => Act::Toss,
        _ => Act::Wave,
    };
    (act, false)
}

/// What somebody in the audience does `tonight`, to whom `eye` has come, who has been on the stage
/// for `climbed` seconds. Until the reel runs they look at `matter`.
pub fn attend(guest: &mut Manner, tonight: Night, matter: Vec3, eye: Vec3, climbed: f32) {
    let feet = guest.feet();
    let up = risen(tonight, feet, climbed);
    guest.rise(up > 0.0);
    let (joy, jumps) = joy(guest);
    let cheers = |at: Vec3| match up {
        ..0.0 => (at, Act::Rest, 0.0),
        ..CLAPS => (at, Act::Clap, 0.0),
        _ => (at, joy, 0.0),
    };
    // Not all of them bow at once.
    let slow = 0.7 * own(feet, 5.0);
    let (gaze, act, bow) = match tonight {
        Night::Ahead | Night::Waits => (matter, Act::Rest, 0.0),
        Night::Runs(_) => cheers(SCREEN.0),
        // Somebody has to begin.
        Night::Stands(t) if up > CLAPS && bow::invites(feet, t, climbed, own(feet, 5.0)) => {
            (eye, Act::Rest, 0.45)
        }
        Night::Stands(_) => cheers(eye),
        Night::Bowed(t, _) if t < 0.35 + slow => cheers(eye),
        Night::Bowed(t, _) if t < 2.3 + slow => (eye, Act::Rest, 0.4),
        // All of them know what is behind the player.
        Night::Bowed(..) if own(feet, 6.0) > 0.45 => (SCREEN.0, Act::Point(SCREEN.0), 0.0),
        Night::Bowed(..) => cheers(SCREEN.0),
        Night::Closes(..) => (SCREEN.0, Act::Rest, 0.0),
    };
    guest.hop(jumps && act == joy);
    guest.watch(Some(gaze));
    guest.act(act);
    guest.bow(bow);
}

#[cfg(test)]
mod tests {
    use super::super::Gala;
    use super::*;

    #[test]
    fn the_house_cheers_in_every_way_there_is() {
        let mut house = Gala::default().house;
        let many = house.len();
        let eye = Vec3::new(-0.6, 2.7, -7.0);
        for tick in 0..900 {
            let night = if tick < 600 {
                Night::Runs(tick as f32 / 30.0)
            } else {
                Night::Stands(tick as f32 / 30.0 - 20.0)
            };
            for guest in &mut house {
                attend(guest, night, eye, eye, 0.0);
                guest.step(1.0 / 30.0);
            }
        }
        let count = |wanted: fn(Act) -> bool| house.iter().filter(|g| wanted(g.doing())).count();
        let share = |count: usize| count as f32 / many as f32;
        assert!(share(count(|act| matches!(act, Act::Clap | Act::ClapHigh))) > 0.35);
        let hats = share(count(|act| matches!(act, Act::Wave | Act::Toss)));
        assert!((0.28..0.6).contains(&hats), "{hats} have their hats off");
        assert!(count(|act| act == Act::Toss) > 10);
        // Those who are late still sit, a few of them, and get up for whoever comes to the stage.
        let late = count(|act| act == Act::Rest);
        assert!((3..16).contains(&late), "{late} are late");
        for guest in &mut house {
            attend(guest, Night::Stands(12.0), eye, eye, 7.0);
            assert_ne!(guest.doing(), Act::Rest);
        }
    }
}
