//! The bow, and what leads somebody to it: a light on the boards in the middle of the stage, a man
//! in a coat who bows first, and the front row after him. And once it is done, how everybody's eyes
//! go back to the picture: the light goes there, and the picture waits until it is looked at.

use relic::prelude::*;

use super::{BALL_IN_FILM, LIES, Night, SCREEN};
use crate::interact::film::Facts;
use crate::zones::cinema::{STAGE_Y, seats};

/// Where the light falls that waits for somebody.
pub const MARK: Vec3 = Vec3::new(-0.7, STAGE_Y, -7.3);
/// Where it goes when it has had its bow: the boards under the picture.
const UNDER: Vec3 = Vec3::new(0.2, STAGE_Y, -9.3);
/// Seconds that takes.
const TRAVELS: f32 = 1.6;
/// The part of the stage from which one sees the house and is seen: in front of the picture, and
/// not behind the slide.
const STAGE: (Vec2, Vec2) = (Vec2::new(-5.0, -10.0), Vec2::new(2.2, -6.0));
/// How far down somebody has to look for that to be a bow, and how straight at the house.
const DOWN: f32 = -0.55;
const FACES: f32 = 0.5;
/// How far up the lamps of the house stay while they wait for a bow, and once it is done.
const WAITING: f32 = 0.52;
const AFTER: f32 = 0.34;
/// Those along the back wall, and seconds until the first of them bows to whoever has put the reel
/// on, from one time to the next, and how long they stay down.
const BACK: f32 = 10.0;
const FIRST: f32 = 3.0;
const AGAIN: (f32, f32) = (11.0, 8.0);
const STAYS: f32 = 1.7;
/// Seconds on the stage after which it is said what the bowing means, and what to do; and the seconds
/// of applause after which whoever is still down there is told.
const HINTS: (f32, f32) = (6.0, 20.0);
const PLAIN: f32 = 50.0;

/// Whether somebody is up there in front of the house.
pub fn is_up(facts: &Facts<'_>) -> bool {
    let (low, high) = STAGE;
    facts.feet.is_some_and(|feet| {
        let at = Vec2::new(feet.x, feet.z);
        feet.y > STAGE_Y - 0.2 && at.cmpgt(low).all() && at.cmplt(high).all()
    })
}

/// Whether they look down in front of the audience.
pub fn is_down(facts: &Facts<'_>) -> bool {
    let ahead = facts.look.with_y(0.0).normalize_or_zero();
    is_up(facts) && facts.look.y < DOWN && ahead.z > FACES
}

/// How far up the lamps are to be `tonight`: they go down for the last reel, and come up again for
/// whoever takes a bow, until that is `over`.
pub fn lamps(tonight: Night, over: bool) -> f32 {
    match tonight {
        Night::Ahead | Night::Waits => 1.0,
        Night::Runs(_) | Night::Closes(..) => 0.0,
        Night::Stands(t) if t < 0.8 => 0.0,
        Night::Stands(_) => WAITING,
        Night::Bowed(..) if over => AFTER,
        Night::Bowed(..) => 1.0,
    }
}

/// Where the booth's lamp is `tonight`, `turned` seconds after it has left whoever took the bow.
pub fn light(tonight: Night, turned: f32) -> Option<Vec3> {
    match tonight {
        Night::Stands(t) if t > 0.8 => Some(MARK),
        Night::Bowed(_, at) => Some(at.lerp(UNDER, super::smooth(turned / TRAVELS))),
        _ => None,
    }
}

/// Whether whoever has their place at `feet` bows, `t` seconds into the applause, to somebody who has
/// been on the stage for `climbed` seconds. `own` is something of theirs, `0.0..1.0`.
pub fn invites(feet: Vec3, t: f32, climbed: f32, own: f32) -> bool {
    let (since, again) = if feet.z > BACK {
        // The man in the coat stands next to the hoist, and is the first.
        let slow = if feet.x.abs() < 0.1 { 0.0 } else { 0.5 + own };
        (t - FIRST - slow, AGAIN.0)
    } else if feet.z < seats::place(0, 1.0, 0).z + 0.1 {
        (climbed - 1.6 - 0.9 * own, AGAIN.1)
    } else {
        return false;
    };
    since > 0.0 && since.rem_euclid(again) < STAYS
}

/// What there is to be said `t` seconds into the applause, to somebody who has been `up` there for
/// so many seconds.
pub fn says(t: f32, up: f32) -> &'static str {
    let (means, plain) = HINTS;
    match up {
        _ if up > plain => "Take a bow: face them, and look down.",
        _ if up > means => "They bow to you. It is your turn.",
        0.0 if t > PLAIN => "Take a bow: up on the stage, face them and look down.",
        _ => "They are clapping. The stage is yours.",
    }
}

/// Whether the player looks at the picture.
pub fn sees_picture(facts: &Facts<'_>) -> bool {
    let sees = |at: Vec3| facts.look.dot((at - facts.eye).normalize_or(Vec3::Z)) > 0.82;
    facts.feet.is_some() && (sees(SCREEN.0) || sees(BALL_IN_FILM))
}

/// Whether the flowers that `lie` there since the bow `t` seconds ago are still what matters.
pub fn has_flowers(lie: bool, t: f32) -> bool {
    lie && t < 0.6 * LIES
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud_state::Chapter;
    use crate::interact::film::Year;

    fn stands(feet: Vec3, look: Vec3) -> Facts<'static> {
        Facts {
            year: Year::Film,
            feet: Some(feet),
            eye: feet + Vec3::Y * 1.6,
            look: look.normalize(),
            items: &[],
            tints: &[],
            warmth: &[],
            given: &[],
            swapped: &[],
            cradled: &[],
            toys: &[],
            done: 0,
            chapter: Chapter::default(),
            reels: 3,
            struck: None,
            used: None,
            stuck: 0.0,
        }
    }

    #[test]
    fn a_bow_is_only_one_in_front_of_the_audience() {
        let down = Vec3::new(0.1, -1.0, 0.9);
        assert!(is_down(&stands(MARK, down)));
        // Towards the screen, straight ahead, behind the slide, or from the floor of the house.
        assert!(!is_down(&stands(MARK, Vec3::new(0.0, -1.0, -0.9))));
        assert!(!is_down(&stands(MARK, Vec3::new(1.0, -1.0, 0.1))));
        assert!(!is_down(&stands(MARK, Vec3::Z)));
        assert!(!is_down(&stands(Vec3::new(4.2, STAGE_Y, -7.0), down)));
        assert!(!is_down(&stands(Vec3::new(0.0, 0.0, -4.5), down)));
    }

    #[test]
    fn the_man_in_the_coat_bows_first_and_the_front_row_to_whoever_is_up() {
        let coat = Vec3::new(0.0, 1.5, 10.3);
        let front = seats::place(0, -1.0, 2);
        let first = |feet: Vec3, climbed: fn(f32) -> f32| {
            (0..400)
                .map(|k| k as f32 * 0.05)
                .find(|t| invites(feet, *t, climbed(*t), 0.3))
        };
        let coat = first(coat, |_| 0.0).expect("he does");
        let next = first(Vec3::new(2.4, 1.5, 10.3), |_| 0.0).expect("so does she");
        assert!(coat < next);
        assert_eq!(first(front, |_| 0.0), None);
        assert!(first(front, |t| t).is_some());
        assert_eq!(first(seats::place(4, -1.0, 2), |t| t), None);
    }

    #[test]
    fn what_to_do_is_said_last() {
        assert!(!says(5.0, 0.0).contains("bow"));
        assert!(!says(5.0, 2.0).contains("bow"));
        assert!(says(20.0, 8.0).contains("your turn"));
        assert!(says(40.0, 25.0).contains("look down"));
        assert!(says(60.0, 0.0).contains("up on the stage"));
    }
}
