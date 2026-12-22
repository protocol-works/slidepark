//! The gentleman at the end of the jetty, who takes what he is given, holds it up to the moon to see
//! how they compare, and throws it back.

use relic::prelude::*;

use super::{BEACH_BALL, Pier};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;
use crate::zones::pier::plan::MOON;

/// The guest, by index, and the cradle that is his hand.
pub const GENTLEMAN: usize = 1;
pub const HIS_HAND: usize = 1;

/// Seconds he looks at the ball next to the moon, and at anything that looks nothing like it.
const COMPARES: (f32, f32) = (2.6, 1.3);
/// Seconds what he throws is in the air.
const THROWS: f32 = 0.78;
/// How far short of whoever threw it he throws it, for it to stop at their feet.
const SHORT: f32 = 0.6;
/// How the air holds back what weighs nothing, per second.
const AIR: f32 = 1.1;
/// What falls to the ground does so at this rate.
const FALLS: f32 = 9.81;
/// Where he throws it if there is nobody there.
const JETTY: Vec3 = Vec3::new(-1.4, 0.0, 4.0);

/// Something in his hand: which item, and for how many seconds.
pub type Caught = Option<(usize, f32)>;

/// How something leaves `from` to get to `to`, if it has its weight or if it has none.
fn throw(from: Vec3, to: Vec3, weighs: bool) -> Vec3 {
    if weighs {
        (to - from) / THROWS + Vec3::Y * (0.5 * FALLS * THROWS)
    } else {
        (to - from) * AIR
    }
}

impl Pier {
    /// Whether he has the ball in his hand and holds it up to the moon.
    pub fn compares(&self) -> bool {
        matches!(self.caught, Some((BEACH_BALL, _)))
    }

    /// Takes what is put in his hand, and throws it back.
    pub(super) fn catch(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        if self.caught.is_none()
            && let Some(item) = facts.cradled.get(HIS_HAND).copied().flatten()
        {
            self.caught = Some((item, 0.0));
        }
        let Some((item, t)) = self.caught else {
            return;
        };
        let palm = self.guests[GENTLEMAN].posture().palm;
        let from = facts.items[item].pose;
        // From the hand it was in to his, not all at once.
        let to = palm + (MOON - palm).normalize_or(Vec3::Y) * 0.2;
        let at = from.position.lerp(to, 1.0 - (-9.0 * dt).exp());
        let long = if item == BEACH_BALL {
            COMPARES.0
        } else {
            COMPARES.1
        };
        if t < long || facts.year != Year::Film {
            acts.drives
                .push((item, Drive::To(Pose3::new(at, from.rotation))));
            // He does not go on while nobody sees him.
            let on = if facts.year == Year::Film { dt } else { 0.0 };
            self.caught = Some((item, t + on));
        } else {
            // It comes down in front of whoever threw it, where they see it.
            let feet = facts.feet.unwrap_or(JETTY);
            let feet = if feet.distance(palm) < 5.0 {
                feet
            } else {
                JETTY
            };
            let back = (palm - feet).with_y(0.0);
            let to = feet + back.clamp_length_max(SHORT) + Vec3::Y * 0.35;
            let way = throw(at, to, facts.coloured(item));
            acts.drives.push((item, Drive::Free(way)));
            acts.cue("pier-throws-back", at, 0.6);
            self.caught = None;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_he_throws_gets_there() {
        let (from, to) = (Vec3::new(-2.0, 1.9, 1.1), Vec3::new(-1.4, 0.9, 3.4));
        let (mut at, mut way) = (from, throw(from, to, true));
        let steps = 620;
        for _ in 0..steps {
            way.y -= FALLS * THROWS / steps as f32;
            at += way * (THROWS / steps as f32);
        }
        assert!(at.distance(to) < 0.05, "{at}");
        assert!((throw(from, to, false) / AIR + from).distance(to) < 1e-4);
    }
}
