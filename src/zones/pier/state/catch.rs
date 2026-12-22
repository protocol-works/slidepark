//! The gentleman at the end of the jetty. He takes what he is given, holds it up to the moon to see how
//! they compare, draws back his arm, waits until somebody looks and throws it on the sea. Only what has
//! no colour and would lie on paint there he throws back.
//! And when the boat comes he is the first to see it.

use relic::prelude::*;

use super::{BEACH_BALL, Pier, Sea};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;
use crate::zones::guests::Act;
use crate::zones::pier::plan::{FLOOR, MOON};

/// The guest, by index, and the cradle that is his hand.
pub const GENTLEMAN: usize = 1;
pub const HIS_HAND: usize = 1;

/// Seconds he looks at the ball next to the moon, and at anything that looks nothing like it.
const COMPARES: (f32, f32) = (2.1, 1.0);
/// Seconds he stands with his arm drawn back at most, for whoever gave it to him to look his way, and how
/// straight they have to look.
const HOLDS: f32 = 4.5;
const SEES: f32 = 0.80;
/// Seconds he draws back his arm, and seconds he stands there with it stretched out after the throw.
const DRAWS: f32 = 0.6;
const FOLLOWS: f32 = 1.3;
/// Seconds what he throws back is in the air, and what he throws out to sea.
const THROWS: f32 = 0.78;
const FAR: f32 = 1.05;
/// How far short of whoever threw it he throws it, for it to stop at their feet.
const SHORT: f32 = 0.6;
/// How the air holds back what weighs nothing, per second.
const AIR: f32 = 1.1;
/// What falls to the ground does so at this rate.
const FALLS: f32 = 9.81;
/// Where he throws it if there is nobody there.
const JETTY: Vec3 = Vec3::new(-1.4, 0.0, 4.0);
/// Where he throws it: out over the end of the jetty, where whoever gave it to him sees it.
pub const SEA: Vec3 = Vec3::new(1.9, FLOOR + 0.2, -0.2);

/// What he is about.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Caught {
    /// Nothing.
    #[default]
    Nothing,
    /// He holds this item up to the moon, for so many seconds.
    Compares(usize, f32),
    /// He draws back his arm with it, and holds it there until he is looked at.
    Draws(usize, f32),
    /// He has thrown it there.
    Thrown(Vec3, f32),
}

/// Seconds the boat may take to come, and seconds it is waved at once it is there.
const COMES: f32 = 16.0;
const WAVES: f32 = 3.2;

/// How the boat is greeted the first time.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hail {
    /// There is none.
    #[default]
    Quiet,
    /// It has come out from behind the lighthouse, so many seconds ago.
    Comes(f32),
    /// It is there.
    There(f32),
    /// It has been seen.
    Over,
}

/// How something leaves `from` to get to `to` in `long` seconds if it has its weight, or if it has none.
fn throw(from: Vec3, to: Vec3, weighs: bool, long: f32) -> Vec3 {
    if weighs {
        (to - from) / long + Vec3::Y * (0.5 * FALLS * long)
    } else {
        (to - from) * AIR
    }
}

impl Pier {
    /// Whether he has something in his hand, or his hand still out from throwing it.
    pub fn busy(&self) -> bool {
        self.caught != Caught::Nothing
    }

    /// Whether the boat is being waved at.
    pub fn hails(&self) -> bool {
        matches!(self.hail, Hail::Comes(_) | Hail::There(_))
    }

    /// Where he looks and what he does with his arms while he has something to do.
    pub(super) fn throws(&self) -> Option<(Vec3, Act)> {
        match self.caught {
            Caught::Nothing => None,
            Caught::Compares(..) => Some((MOON, Act::Point(MOON))),
            Caught::Draws(item, _) => {
                let to = self.target(item <= BEACH_BALL);
                let stand = self.guests[GENTLEMAN].head().with_y(to.y);
                // Up and back over the shoulder.
                let back = (stand - to).with_y(0.0).normalize_or(Vec3::Z);
                let up = self.guests[GENTLEMAN].head() + back * 0.6 + Vec3::Y * 1.1;
                Some((to, Act::Point(up)))
            }
            Caught::Thrown(to, _) => Some((to, Act::Point(to + Vec3::Y * 1.2))),
        }
    }

    /// Where he throws something that has its colour if it is `bright`.
    fn target(&self, bright: bool) -> Vec3 {
        if self.sea != Sea::Painted || bright {
            return SEA.with_y(SEA.y.max(self.tide.level + 0.1));
        }
        // It comes down in front of whoever gave it to him, where they see it.
        let palm = self.guests[GENTLEMAN].posture().palm;
        let feet = if self.stands.distance(palm) < 5.0 {
            self.stands
        } else {
            JETTY
        };
        let back = (palm - feet).with_y(0.0);
        feet + back.clamp_length_max(SHORT) + Vec3::Y * 0.35
    }

    /// Whether the player looks his way, and would see him throw.
    fn seen(&self, facts: &Facts<'_>) -> bool {
        let to = self.guests[GENTLEMAN].head() - facts.eye;
        facts.feet.is_some() && to.normalize_or_zero().dot(facts.look) > SEES
    }

    /// Takes what is put in his hand, and throws it.
    pub(super) fn catch(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.stands = facts.feet.unwrap_or(JETTY);
        if let Some(item) = facts.cradled.get(HIS_HAND).copied().flatten() {
            self.caught = Caught::Compares(item, 0.0);
        }
        // He does not go on while nobody sees him.
        let film = facts.year == Year::Film;
        let on = if film { dt } else { 0.0 };
        let (item, next) = match self.caught {
            Caught::Nothing => return,
            Caught::Thrown(to, t) => {
                self.caught = if t < FOLLOWS {
                    Caught::Thrown(to, t + dt)
                } else {
                    Caught::Nothing
                };
                return;
            }
            Caught::Compares(item, t) => {
                let long = if item == BEACH_BALL {
                    COMPARES.0
                } else {
                    COMPARES.1
                };
                let next = if t < long {
                    Caught::Compares(item, t + on)
                } else {
                    acts.toast = Some("He draws back his arm");
                    Caught::Draws(item, 0.0)
                };
                (item, next)
            }
            Caught::Draws(item, t) => (item, Caught::Draws(item, t + on)),
        };
        self.caught = next;
        let palm = self.guests[GENTLEMAN].posture().palm;
        let from = facts.items[item].pose;
        let ready = match next {
            Caught::Draws(_, t) => film && (t > DRAWS && self.seen(facts) || t > HOLDS),
            _ => false,
        };
        if !ready {
            // From the hand it was in to his, not all at once.
            let to = palm + (MOON - palm).normalize_or(Vec3::Y) * 0.2;
            let at = from.position.lerp(to, 1.0 - (-9.0 * dt).exp());
            acts.drives
                .push((item, Drive::To(Pose3::new(at, from.rotation))));
            return;
        }
        let bright = facts.coloured(item);
        let to = self.target(bright);
        let out = bright || self.sea != Sea::Painted;
        let long = if out { FAR } else { THROWS };
        let way = throw(from.position, to, bright, long);
        acts.drives.push((item, Drive::Free(way)));
        acts.cue("pier-throws-back", from.position, 0.6);
        acts.toast = Some(if out {
            "He throws it on the sea"
        } else {
            "It has no colour, and he throws it back"
        });
        self.caught = Caught::Thrown(to, 0.0);
    }

    /// Lets the boat be noticed when it comes for the first time.
    pub(super) fn hail(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.hail = match self.hail {
            Hail::Quiet if self.ferry.afloat() => Hail::Comes(0.0),
            Hail::Comes(t) if self.ferry.along < 0.3 || t > COMES => {
                acts.cue("pier-boat-bell", self.ferry.deck(self.tide.level), 1.0);
                if facts.year == Year::Film {
                    acts.toast = Some("A boat, and nobody in it");
                }
                Hail::There(0.0)
            }
            Hail::Comes(t) => Hail::Comes(t + dt),
            Hail::There(t) if t > WAVES => Hail::Over,
            Hail::There(t) => Hail::There(t + dt),
            other => other,
        };
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_he_throws_gets_there() {
        let (from, to) = (Vec3::new(-2.0, 1.9, 1.1), Vec3::new(-1.4, 0.9, 3.4));
        for long in [THROWS, FAR] {
            let (mut at, mut way) = (from, throw(from, to, true, long));
            let steps = 620;
            for _ in 0..steps {
                way.y -= FALLS * long / steps as f32;
                at += way * (long / steps as f32);
            }
            assert!(at.distance(to) < 0.05, "{at}");
        }
        assert!((throw(from, to, false, THROWS) / AIR + from).distance(to) < 1e-4);
    }
}
