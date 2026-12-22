//! What the guests make of it: they look at what matters next, and lend a hand to whoever is lost.

use relic::prelude::*;

use super::super::bed;
use super::super::cast::{ASKS, BARMAN, CONDUCTOR, Guest, PAGE, POURER, TEA};
use super::super::fall::{End, caught, smooth};
use super::super::plan::{CROWN, HOLLOW, HOOK, LEVERS, SAFE};
use super::{
    BAR_NUTS, BUCKET, Hotel, PALM_NUTS, POINTS, Piano, SMALL, STAGE, STEP_CLIMB, STEP_PIANO,
    STEP_REEL, Small, TELLS,
};
use crate::interact::film::{Acts, Facts, Year};

/// Seconds a hat is in the air when the whole house jumps.
const FLIES: f32 = 0.8;

impl Hotel {
    /// What everybody looks at: what matters next.
    pub(super) fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        if self.waltz().is_some_and(|t| t > 2.5) {
            // Now, before it is over.
            return LEVERS[STAGE];
        }
        if !matches!(self.piano, Piano::Hangs | Piano::Roped { .. }) {
            return self.piano_at.position;
        }
        let position = |index: usize| facts.items.get(index).map(|item| item.pose.position);
        let falling = self.small.iter().position(Option::is_some);
        if let Some(at) = falling.and_then(position) {
            return at;
        }
        if !self.planted {
            let holds = |index: usize| facts.holds(index);
            let nut = BAR_NUTS.into_iter().any(holds);
            let bucket = facts.holds(BUCKET);
            return match (bucket, nut) {
                // The hook where today's bucket hangs is empty in 1936. They are puzzled by it.
                (false, false) => HOOK,
                (false, true) if self.warm == 0.0 && !facts.coloured(1) && !facts.coloured(2) => {
                    HOOK
                }
                (true, false) => position(BAR_NUTS[0]).unwrap_or(HOLLOW),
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
        let first = !self.dropped && self.piano == Piano::Hangs;
        match self.way() {
            _ if first => self.piano_at.position,
            // The first door that sends things the wrong way.
            End::Bed => LEVERS[0],
            End::Cloud => LEVERS[1],
            End::Band | End::Safe => self.piano_at.position,
        }
    }

    /// What there is to do, where that depends on the doors; in the end one door at a time.
    pub(super) fn says(&self, facts: &Facts<'_>) -> Option<&'static str> {
        let upstairs = facts.is_done(STEP_CLIMB) && !facts.is_done(STEP_PIANO);
        if !upstairs || !self.dropped {
            return None;
        }
        let plainly = facts.stuck > TELLS;
        if self.waltz().is_some() {
            return Some(if plainly {
                "While the band dances nobody stands on door 3. Lever 3, now."
            } else {
                "The band has its waltz."
            });
        }
        if matches!(self.piano, Piano::Falls { end: End::Safe, .. }) {
            return Some("There it goes.");
        }
        if matches!(self.piano, Piano::Returns { .. }) {
            return Some("They pull it up again.");
        }
        let roped = matches!(self.piano, Piano::Roped { .. });
        Some(match self.way() {
            End::Bed if plainly => "Door 1 is shut, and it is a bed. Lever 1 opens it.",
            End::Cloud if plainly => {
                "Door 2 is open, so everything leaves by the roof. Lever 2 shuts it."
            }
            _ if plainly && roped => {
                "Any lever shakes the rope loose. While the piano plays on the stage, pull lever 3."
            }
            _ if plainly => "The doors are right now. The piano wants a coconut's colour.",
            _ if roped && self.waltzed => "The conductor is back in his place. He liked it.",
            _ if roped => "It is back where it was, on a rope this time.",
            _ => return None,
        })
    }

    /// Who is asked with a grey coconut in the hand where there are others: whoever is nearest, and
    /// they look up to where it came from.
    fn wonders(&self, facts: &Facts<'_>) -> Option<usize> {
        let grey = PALM_NUTS
            .into_iter()
            .any(|nut| facts.holds(nut) && !facts.coloured(nut));
        let far = |guest: &Guest| guest.head().distance(facts.eye);
        (self.guests.iter().enumerate())
            .filter(|(index, _)| grey && ![PAGE, POURER].contains(index))
            .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
            .map(|(index, _)| index)
    }

    /// Whoever sleeps on the first door, and the coconuts that get their colour back.
    pub(super) fn wake(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let was = self.alarm;
        self.alarm = was.map(|t| t + dt).filter(|t| *t < bed::OUT + 1.0);
        let lands = matches!(self.piano, Piano::Rests { t, end: End::Bed } if t < 0.1)
            || (self.small.iter().flatten())
                .any(|s| matches!(s, Small::Caught { end: End::Bed, t } if *t < 0.1));
        if lands && was.is_none_or(|t| t > 0.5) {
            self.alarm = Some(0.0);
        }
        if bed::burns(self.alarm) && !bed::burns(was) {
            acts.cue("hotel-bed-lamp", bed::light(), 0.9);
        }
        self.flush.1 += dt;
        for (nut, grey) in PALM_NUTS.into_iter().zip(&mut self.greys) {
            let coloured = facts.tints.get(nut).is_some_and(|tint| tint.colour);
            if !facts.holds(nut) {
                *grey = false;
            } else if facts.year == Year::Film {
                *grey = !coloured;
            } else if *grey && coloured {
                *grey = false;
                let at = facts.items.get(nut).map(|item| item.pose.position);
                self.flush = (at.unwrap_or(facts.eye), 0.0);
                acts.cue("hotel-nut-flushes", self.flush.0, 0.8);
            }
        }
    }

    pub(super) fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        self.dance(dt);
        let matter = self.matter(facts);
        self.manners -= dt;
        let colour = (0..SMALL)
            .find(|index| facts.holds(*index) && facts.coloured(*index))
            .and_then(|index| facts.items.get(index))
            .map(|item| item.pose.position);
        let small = self.small;
        let falls = matches!(self.piano, Piano::Falls { .. });
        let (page, sweet) = (self.scenes.rises, self.scenes.sweet);
        let waltz = self.waltz();
        let up = self.wonders(facts);
        for (index, guest) in self.guests.iter_mut().enumerate() {
            guest.watch(if up == Some(index) { CROWN } else { matter });
            // Behind the bar one goes down in time; the porter comes up when he has had enough.
            guest.low = match index {
                BARMAN => {
                    let near = guest.floor().distance(self.piano_at.position) < 5.6 && falls;
                    let to = f32::from(u8::from(near)) * 0.78;
                    guest.low + (to - guest.low) * (1.0 - (-9.0 * dt).exp())
                }
                PAGE => 1.95 * (1.0 - smooth(page)),
                _ => 0.0,
            };
            let catches = small.iter().flatten().any(|s| match s {
                Small::Caught { end, .. } => Self::catcher(*end) == index,
                Small::Falls { end, t, .. } => Self::catcher(*end) == index && *t > 2.0,
                _ => false,
            });
            let near = colour.is_some_and(|at| at.distance(guest.head()) < 2.6);
            let ducks = falls && guest.head().distance(self.piano_at.position) < 2.8;
            // Once the tea is wet they drink to whoever sweetened it.
            let drinks = guest.floor().distance(TEA) < 1.2 && sweet.is_some_and(|t| t % 14.0 < 9.0);
            if catches {
                let end = End::ALL
                    .into_iter()
                    .find(|end| Self::catcher(*end) == index)
                    .unwrap_or(End::Safe);
                guest.offer(caught(end));
            } else if waltz.is_some() && index == CONDUCTOR {
                // An arm round somebody whom one sees even less than him.
                guest.manner.watch(None);
                let ahead = guest.posture().body.1 * Vec3::NEG_Z;
                guest.offer(guest.head() + ahead - Vec3::Y * 0.25);
            } else if index == POURER && sweet.is_none() {
                // One lump or two?
                guest.watch(facts.eye);
                guest.offer(ASKS);
            } else if up == Some(index) {
                guest.point(CROWN);
            } else if index == PAGE {
                guest.watch(facts.eye);
                if self.scenes.salutes() {
                    guest.manner.tip();
                }
            } else if self.manners <= 0.0 && (near || ducks) {
                guest.manner.tip();
                self.manners = if ducks { 0.0 } else { 6.0 };
            } else if !facts.is_done(STEP_REEL)
                && (facts.stuck > POINTS && index != BARMAN || facts.stuck > POINTS + 6.0)
            {
                guest.point(matter);
            } else if drinks {
                guest.offer(facts.eye);
            } else {
                guest.manner.act(crate::zones::guests::Act::Rest);
            }
            // The house jumps, and the hats a moment longer; then everybody lifts what has come down.
            let (since, high) = self.thrown;
            let late = 0.02 * (index % 5) as f32;
            let k = ((since - late) / FLIES).clamp(0.0, 1.0);
            let turns = if high > 0.3 {
                std::f32::consts::TAU
            } else {
                0.0
            };
            let own = 0.75 + 0.1 * (index % 4) as f32;
            guest.flung = (4.0 * high * own * k * (1.0 - k), turns * smooth(k));
            if high > 0.3 && (FLIES + 0.25..FLIES + 0.35).contains(&since) {
                guest.manner.tip();
            }
            guest.manner.step(dt);
        }
    }
}
