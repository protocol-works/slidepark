//! What there is to be said about everybody who waits at Terminus, for whoever looks at them from close by: one short dry
//! line for each, and for those who want something what that is. Nobody speaks. It is only to be read.

use relic::prelude::*;

use super::people::{PALMS, Part, Role, roles};
use super::plan;
use super::state::{BALL, Leaf, POT, Pole, Terminus};
use crate::interact::film::{Acts, Remark};

/// How high the middle of somebody is who stands, and who sits, how far round it counts, and from how far off.
const CHEST: f32 = 1.20;
const LAP: f32 = 0.85;
const ROUND: f32 = 0.42;
const REACH: f32 = 3.4;
/// Whoever holds a hand up is asked about from further off.
const CALLS: f32 = 8.0;
/// The same for the one on the wall of the tower, whom one sees from down on the setts: how far round and from how far off.
const GARDENER: (f32, f32) = (0.6, 13.0);

impl Terminus {
    /// Says something about everybody who is there.
    pub(super) fn talks(&self, acts: &mut Acts) {
        if self.alone() {
            return;
        }
        for role in roles()
            .iter()
            .filter(|role| (role.from..=role.until).contains(&self.lit))
        {
            let (of, says) = self.line(role);
            let high = if matches!(role.part, Part::Sits | Part::Rests) {
                LAP
            } else {
                CHEST
            };
            // On the third visit she only does once one is near.
            let calls = match role.part {
                Part::Again => self.lit > 2,
                Part::Points => self.lit == 0,
                _ => false,
            };
            acts.remarks.push(Remark {
                of,
                says,
                at: role.at + Vec3::Y * high * role.size,
                radius: ROUND,
                reach: if calls { CALLS } else { REACH },
            });
        }
        if self.lit == 2 {
            let (radius, reach) = if self.wall { (ROUND, REACH) } else { GARDENER };
            acts.remarks.push(Remark {
                of: "gardener",
                says: self.gardener(),
                at: self.gardener_at(CHEST),
                radius,
                reach,
            });
        }
    }

    fn gardener(&self) -> &'static str {
        if self.hatch != Leaf::Shut {
            "That was the lid. The plant is doing well"
        } else if self.strains > 0.0 {
            "Waits for you to step off the lid"
        } else if self.taken(POT) {
            "Points at the empty holder. That is where the pot goes"
        } else {
            "Waters a plant up there, without a ladder"
        }
    }

    /// Who `role` is, and what there is to be said about them now.
    fn line(&self, role: &Role) -> (&'static str, &'static str) {
        match role.part {
            Part::Conducts => (
                "conductor",
                match self.pole {
                    Pole::Up => "He cannot reach that rope. He is a head too short",
                    Pole::Falls(_) | Pole::Gives(_) => {
                        "He has waited all night for somebody with a head"
                    }
                    Pole::Bare => "He has what he wanted, and nowhere to put a smile",
                },
            ),
            Part::Points => (
                "bather",
                match (self.basket, self.beside) {
                    (Leaf::Shut, true) => "Points at the lifebuoy, and then at the slide up there",
                    (Leaf::Shut, false) => "Points at the slide up there. There are no stairs",
                    _ => "Would have gone first, but for the height",
                },
            ),
            Part::Sits if self.stool => (
                "passenger",
                "Feet up on a stone. It looks like a step of a stair",
            ),
            Part::Sits => (
                "passenger",
                "That was his footrest. He wants to know whether it comes back",
            ),
            Part::Pays => ("passenger", "Has the exact fare, and nowhere to go"),
            Part::Boards => ("passenger", "Waits to be let on. The doorstep is loose"),
            Part::Wonders | Part::Queues => self.points(role),
            Part::Again if self.lit < 3 => (
                "girl",
                if self.clapped < 90.0 {
                    "Points up the tower now"
                } else {
                    "Holds up a hand. It wants another one"
                },
            ),
            Part::Again => (
                "girl",
                if self.clock.knows()[2] {
                    "The clock has heard that one"
                } else {
                    "She holds up a hand for you to clap"
                },
            ),
            Part::Offers if self.taken(BALL) => {
                ("child", "Has nothing to hold any more, and holds it out")
            }
            Part::Offers => ("child", "Would like to see that ball thrown at the board"),
            Part::Chats(_) => (
                "bather",
                match (role.at.x < -19.5, role.at.z.fract() > 0.15) {
                    (false, true) => "Is telling the one about the whale",
                    (false, false) => "Has heard the one about the whale",
                    (true, true) => "Never listens. There is nothing to do it with",
                    (true, false) => "Says it was warmer in August",
                },
            ),
            Part::Rests if role.at.x > plan::SHELTER.x => {
                ("passenger", "Gave up on the last tram. It came")
            }
            Part::Rests => ("passenger", "Has sat here since the season ended"),
            Part::Rings if self.clock.knows()[0] => {
                ("conductor", "Has heard his bell. He stands a little taller")
            }
            Part::Rings => (
                "conductor",
                "Points at the thick rope beside him. It rings the bell",
            ),
            Part::Throws(_) if self.taken(BALL) => {
                ("bather", "Would like the ball back, some time")
            }
            Part::Throws(0) => ("bather", "Throws well, for somebody who cannot see it"),
            Part::Throws(_) => ("bather", "Has not dropped it yet"),
            Part::Juggles => ("bather", "Five oranges, and no idea how to stop"),
            Part::Jumps => ("child", "Jumps, to be as tall as everybody"),
            Part::Licks => ("bather", "Has an ice cream, and nothing to eat it with"),
        }
    }

    /// Those who point, once they do, at what the clock still waits for.
    fn points(&self, role: &Role) -> (&'static str, &'static str) {
        let armed = super::people::long_sleeves(&role.wears);
        let says = match self.shows() {
            Some(_) if self.lit > 2 && !armed => "Knows what is missing. Has no arm to point with",
            Some(at) if self.lit > 2 && at == PALMS[1] => "Points at the girl with her hand up",
            Some(at) if self.lit > 2 && at == plan::KNOT => "Points at the thick rope on the tram",
            Some(_) if self.lit > 2 => "Points at the board on the shelter",
            _ if self.lit > 2 && self.clock.done() => "The clock is open. After you",
            _ if role.part == Part::Wonders => "Looks up at whoever hangs up there",
            _ if !armed => "Not in the queue. Only near it",
            _ if role.at.z < 4.0 => "First in the queue, for a clock",
            _ if role.at.z < 5.3 => "Second in the queue, and very sure of it",
            _ => "Queues, because the others do",
        };
        ("bather", says)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn said(now: &Terminus) -> Vec<Remark> {
        let mut acts = Acts::default();
        now.talks(&mut acts);
        acts.remarks
    }

    /// Everybody of all four visits has a line of their own, and a short one.
    #[test]
    fn everybody_has_something_to_be_said_about_them() {
        for lit in 0..4_u8 {
            let now = Terminus {
                lit,
                ..Terminus::default()
            };
            let all = said(&now);
            let there = roles()
                .iter()
                .filter(|role| (role.from..=role.until).contains(&lit))
                .count();
            assert_eq!(all.len(), there + usize::from(lit == 2));
            for (k, one) in all.iter().enumerate() {
                assert!((12..64).contains(&one.says.len()), "{}", one.says);
                assert!(
                    all[..k].iter().all(|other| other.says != one.says),
                    "twice: {}",
                    one.says
                );
            }
            let alone = Terminus {
                beside: true,
                ..now
            };
            assert_eq!(
                said(&alone).is_empty(),
                lit == 3,
                "on the first night there is nobody"
            );
        }
    }

    /// Those who point say at what: at whatever the clock has not heard, one after the other.
    #[test]
    fn whoever_points_says_at_what() {
        let mut now = Terminus {
            lit: 3,
            here: 60.0,
            ..Terminus::default()
        };
        for (k, what) in [(2, "girl"), (1, "board"), (0, "rope")] {
            let points = said(&now)
                .iter()
                .filter(|one| one.says.starts_with("Points at the") && one.says.contains(what))
                .count();
            assert!(points >= 3, "{points} point at the {what}");
            now.clock.has_heard(k);
        }
    }
}
