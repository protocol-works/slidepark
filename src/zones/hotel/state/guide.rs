//! What leads on whoever is new here: what everybody looks at, and what the objective says, by what
//! one has and has done. The picture speaks first, and after a while the words become plain.

use relic::prelude::*;

use super::super::cast::CONDUCTOR;
use super::super::fall::{End, Hit};
use super::super::plan::{EDGE, FLOORS, FRONT, GALLERY, HOLLOW, HOOK, LEVERS, SAFE, WALLS};
use super::{
    BAR_NUTS, BUCKET, Hotel, LIGHTS, Piano, SMALL, STAGE, STEP_CLIMB, STEP_PIANO, STEP_REEL, Small,
    TELLS,
};
use crate::interact::film::{Facts, Year};

/// The middles of the three doors, for whoever looks at one.
pub const DOORS: [Vec3; 3] = [
    Vec3::new(WALLS[1], 9.0, FRONT - 0.3),
    Vec3::new(0.0, FLOORS[3], FRONT),
    Vec3::new(0.0, FLOORS[1], FRONT),
];
/// For how many seconds after its lever everybody looks at a door.
pub(super) const TURNS: f32 = 3.0;
/// How long everybody looks at a coconut before they look at the piano, and the other way round.
const TO_AND_FRO: f32 = 1.7;

impl Hotel {
    /// The door that has just been moved, or that somebody stamps shut.
    pub(super) fn door_in_view(&self) -> Option<usize> {
        if self.jolts[STAGE] < 1.7 && self.year == Year::Film {
            return Some(STAGE);
        }
        self.moved.filter(|(_, t)| *t < TURNS).map(|(door, _)| door)
    }

    /// Whether whoever is up there holds something with a colour.
    fn colour_in_hand(&self, facts: &Facts<'_>) -> Option<Vec3> {
        (0..SMALL)
            .find(|index| facts.holds(*index) && facts.coloured(*index))
            .and_then(|index| facts.items.get(index))
            .map(|item| item.pose.position)
    }

    /// What everybody looks at: what matters next.
    pub(super) fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        let falls = matches!(self.piano, Piano::Falls { .. });
        if let Some(door) = self.door_in_view().filter(|_| !falls) {
            return if door == STAGE {
                self.guests[CONDUCTOR].head()
            } else {
                DOORS[door]
            };
        }
        if self.waltz().is_some_and(|t| t > 2.5) {
            // There is nobody on that door now.
            return LEVERS[STAGE];
        }
        // Everybody hears the rope give.
        let gives = matches!(self.piano, Piano::Roped { t } if t > super::descent::GIVING);
        if gives || !matches!(self.piano, Piano::Hangs | Piano::Roped { .. }) {
            return self.piano_at.position;
        }
        let position = |index: usize| facts.items.get(index).map(|item| item.pose.position);
        let falling = self.small.iter().position(Option::is_some);
        if let Some(at) = falling.and_then(position) {
            return at;
        }
        if !self.planted {
            let holds = |index: usize| facts.holds(index);
            let nut = BAR_NUTS.into_iter().find(|index| holds(*index));
            return match (holds(BUCKET), nut) {
                (true, _) if facts.coloured(BUCKET) => position(BAR_NUTS[0]).unwrap_or(HOLLOW),
                (_, Some(nut)) if !facts.coloured(nut) && facts.stuck > LIGHTS => HOOK,
                // The hook where today's bucket hangs is empty in 1936. They are puzzled by it.
                (false, None) if facts.stuck > LIGHTS => HOOK,
                _ => HOLLOW,
            };
        }
        if facts.is_done(STEP_REEL) {
            // Nothing is left to be done but to go.
            return facts.eye;
        }
        if facts.is_done(STEP_PIANO) {
            return SAFE;
        }
        if !facts.is_done(STEP_CLIMB) {
            return HOLLOW + Vec3::Y;
        }
        let hangs = self.piano == Piano::Hangs;
        if let Some(at) = self.colour_in_hand(facts).filter(|_| hangs) {
            // From the one to the other and back: does nobody see it?
            let first = ((self.time / TO_AND_FRO) as u32).is_multiple_of(2);
            return if first { at } else { self.piano_at.position };
        }
        match self.way() {
            _ if !self.dropped && hangs => self.piano_at.position,
            // The first door that sends things the wrong way.
            End::Bed => LEVERS[0],
            End::Cloud => LEVERS[1],
            End::Band | End::Safe => self.piano_at.position,
        }
    }

    /// Whether the follow spot reaches `at`: not what is under the gallery.
    pub(super) fn spot_reaches(at: Vec3) -> bool {
        at.z < EDGE || at.y > GALLERY
    }

    /// What there is to do, where that depends on what one has or how the doors stand.
    pub(super) fn says(&self, facts: &Facts<'_>) -> Option<&'static str> {
        let film = facts.year == Year::Film;
        if !self.planted {
            // Whoever is lost is told by the puzzle, plainly.
            return (facts.stuck < f32::from(super::PLAIN_AFTER)).then(|| self.grows(facts));
        }
        if self.waits(facts) || self.piano == Piano::Landed {
            return None;
        }
        let plainly = facts.stuck > TELLS;
        match self.piano {
            Piano::Falls {
                end: End::Safe, t, ..
            } => {
                // It bounces off the safe, is caught, and comes down again.
                let caught = self.path(End::Safe).when(Hit::Caught).unwrap_or_default();
                return Some(if t < caught {
                    "There it goes."
                } else {
                    "Not hard enough. They haul it up once more."
                });
            }
            Piano::Falls { end: End::Band, .. } => {
                return Some("There it goes, round every corner.");
            }
            Piano::Falls { .. } => return Some("There it goes. Not on the safe."),
            Piano::Rests { end: End::Band, .. } if facts.is_done(STEP_PIANO) => {
                return Some("The lever is over. In 1936 the stage will feel that.");
            }
            Piano::Rests { end: End::Band, .. } if plainly => {
                return Some("While the band plays nobody stands on door 3. Pull lever 3.");
            }
            Piano::Rests { end: End::Band, .. } => {
                return Some("The band has its waltz, right over the safe.");
            }
            Piano::Returns { .. } => return Some("They pull it up again."),
            _ => {}
        }
        let flies = |small: &Option<Small>| matches!(small, Some(Small::Falls { .. }));
        if self.small.iter().any(flies) {
            return Some("There it goes. Where does it come out?");
        }
        let roped = matches!(self.piano, Piano::Roped { .. });
        let has = self.colour_in_hand(facts).is_some();
        let way = self.way();
        Some(match way {
            _ if !self.dropped && !film => "The palm bears coconuts by now, with all their colour.",
            _ if film && !roped && self.sinks > 0.5 => {
                "Beside the coconut the piano turns red, and heavy."
            }
            _ if !self.dropped && plainly => return None,
            _ if !self.dropped && has => "What has a colour has weight. The piano has neither.",
            _ if !self.dropped => "The piano hangs there like a balloon: grey, without any weight.",
            End::Bed if plainly => "Door 1 is shut, and it is a bed. Lever 1 opens it.",
            End::Cloud if plainly => {
                "Door 2 is open, so everything leaves by the roof. Lever 2 shuts it."
            }
            End::Bed if roped => {
                "It ended in the bed on door 1. The rope will not hold for long. The levers turn the doors."
            }
            End::Cloud if roped => {
                "It would leave by door 2. The rope will not hold for long. The levers turn the doors."
            }
            End::Bed => "Whatever falls ends in the bed on door 1. The levers turn the doors.",
            End::Cloud => "Whatever falls leaves by door 2. The levers turn the doors.",
            _ if roped => "The way is right now. It comes down by itself, the rope is old.",
            _ if plainly => "The doors are right now. The piano wants a coconut's colour.",
            _ => "The way is right now. The piano could take it too, if it weighed anything.",
        })
    }

    /// What is on its way or in a glove, and has just been let go by whoever is up there.
    pub(super) fn follows(&self) -> Option<(Vec3, f32)> {
        (0..SMALL).find_map(|index| match self.small[index] {
            Some(Small::Falls { .. } | Small::Tossed { .. } | Small::Handed { .. }) => {
                Some((self.was[index], 7.5))
            }
            Some(Small::Caught { end, t }) if t < 3.0 => {
                Some((super::super::fall::caught(end), 2.8))
            }
            _ => None,
        })
    }
}
