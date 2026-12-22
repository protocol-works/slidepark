//! What the guests make of it: they look at what matters next, and lend a hand to whoever is lost.

use relic::prelude::*;

use super::super::bed;
use super::super::cast::{ASKS, BARMAN, CONDUCTOR, GARDENER, Guest, PAGE, POURER, TEA};
use super::super::fall::{End, caught, smooth};
use super::super::plan::{CROWN, HOLLOW};
use super::{BALL, BUCKET, Hotel, PALM_NUTS, POINTS, Piano, SMALL, STEP_REEL, Small};
use crate::interact::film::{Acts, Drive, Facts, Year};

/// Seconds a hat is in the air when the whole house jumps.
const FLIES: f32 = 0.8;

impl Hotel {
    /// Who is asked with a grey coconut in the hand where there are others: whoever is nearest, and
    /// they look up to where it came from.
    fn wonders(&self, facts: &Facts<'_>) -> Option<usize> {
        let grey = PALM_NUTS
            .into_iter()
            .any(|nut| facts.holds(nut) && !facts.coloured(nut));
        let far = |guest: &Guest| guest.head().distance(facts.eye);
        (self.guests.iter().enumerate())
            .filter(|(index, _)| grey && ![PAGE, POURER, GARDENER].contains(index))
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
        if facts.year == Year::Today {
            self.returns(facts, acts);
        }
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

    /// What belongs to today and was left behind grey in 1936 is of no use there, and nobody would
    /// know where to look for it: today it is where it always was, with its colour.
    fn returns(&self, facts: &Facts<'_>, acts: &mut Acts) {
        let own = (0..SMALL).filter(|index| {
            *index == BUCKET || *index == BALL || self.planted && PALM_NUTS.contains(index)
        });
        for index in own {
            let left = (facts.tints.get(index))
                .is_some_and(|tint| tint.year == Year::Film && !tint.colour);
            if left && !facts.holds(index) && self.small[index].is_none() {
                acts.drives.push((index, Drive::Home));
                if index == BUCKET && !self.planted {
                    acts.toast = Some("Today the bucket is on its hook, as red as ever");
                }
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
        // Whoever waters the pot shows any coconut the way into it.
        let nut = (super::BAR_NUTS.into_iter().chain(PALM_NUTS)).any(|nut| facts.holds(nut));
        let asks = !self.planted && nut;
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
            } else if index == GARDENER {
                if asks {
                    guest.point(HOLLOW + Vec3::Y * 0.1);
                } else {
                    guest.watch(HOLLOW + Vec3::Y * 0.1);
                    guest.offer(super::super::garden::REACHES);
                }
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
