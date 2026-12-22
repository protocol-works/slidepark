//! What the guests make of it: they look at what matters next, and lend a hand to whoever is lost.

use relic::prelude::*;

use super::super::cast::{BARMAN, CONDUCTOR, ON_STAGE, PAGE, TEA};
use super::super::fall::{End, caught, smooth};
use super::super::plan::{Cell, HOLLOW, HOOK, LEVERS, SAFE};
use super::{
    BAR, BAR_NUTS, BUCKET, Hotel, POINTS, Piano, SMALL, STAGE, STEP_CLIMB, STEP_PIANO, Small, TELLS,
};
use crate::interact::film::Facts;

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
        if self.waltz().is_some() {
            return Some("The band dances, and nobody stands on door 3.");
        }
        if matches!(self.piano, Piano::Falls { end: End::Safe, .. }) {
            return Some("There it goes.");
        }
        if matches!(self.piano, Piano::Returns { .. }) {
            return Some("They pull it up again.");
        }
        let plainly = facts.stuck > TELLS;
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
            _ if roped && self.waltzed => {
                "The conductor is back on door 3. Move a lever, and he gets another waltz."
            }
            _ if roped => "The rope holds until somebody moves a lever.",
            _ => return None,
        })
    }

    /// The conductor stands on door 3. For a piano he makes way, and for a waltz he comes down and
    /// dances; and everybody else in the house sways where they are.
    fn dance(&mut self, dt: f32) {
        let stage = Cell::Band.at(0.0, 0.7, 1.25);
        let near = self.piano_at.position.distance(stage) < 2.3;
        let comes = matches!(self.piano, Piano::Falls { t, end: End::Band, .. }
            if t > self.path(End::Band).seconds() - 2.6);
        let off = near || comes || self.doors[STAGE] > 0.02 || self.wish[STAGE];
        let to = f32::from(u8::from(off));
        self.aside += (to - self.aside).clamp(-dt / 0.8, dt / 0.55);
        let k = smooth(self.aside);
        let hop = Vec3::Y * (0.3 * (k * std::f32::consts::PI).sin() - ON_STAGE * k);
        let waltz = self.waltz();
        // Six beats for once round.
        let turn = waltz.map_or(0.0, |t| t / BAR / 6.0 * std::f32::consts::TAU);
        let step = waltz.map_or(0.0, |t| {
            0.035 * (t / BAR * std::f32::consts::PI).sin().abs()
        });
        let ease = waltz.map_or(0.0, |t| smooth(t));
        let circle = Vec3::new(turn.cos(), 0.0, -turn.sin()) * (0.2 * ease);
        let ducks = near && matches!(self.piano, Piano::Falls { .. });
        for (index, guest) in self.guests.iter_mut().enumerate() {
            if index == CONDUCTOR {
                let by = Vec3::new(1.45, 0.0, -0.75) * k + hop + (circle + Vec3::Y * step) * k;
                guest.stand(by, turn);
                guest.manner.bow(if ducks { 0.9 } else { 0.0 });
            } else {
                let sway = waltz.map_or(0.0, |t| {
                    0.13 * smooth(t) * (t / BAR / 3.0 * std::f32::consts::PI).sin()
                });
                guest.stand(Vec3::Y * (step * 0.5), sway);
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
        for (index, guest) in self.guests.iter_mut().enumerate() {
            guest.watch(matter);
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
            } else if let Some(t) = waltz.filter(|_| index == CONDUCTOR) {
                // An arm round somebody whom one sees even less than him.
                guest.manner.watch(None);
                let turn = t / BAR / 6.0 * std::f32::consts::TAU;
                let out = Vec3::new(-turn.sin(), -0.25, -turn.cos());
                guest.offer(guest.head() + out);
            } else if index == PAGE {
                guest.watch(facts.eye);
                if self.scenes.salutes() {
                    guest.manner.tip();
                }
            } else if self.manners <= 0.0 && (near || ducks) {
                guest.manner.tip();
                self.manners = if ducks { 0.0 } else { 6.0 };
            } else if facts.stuck > POINTS && index != BARMAN || facts.stuck > POINTS + 6.0 {
                guest.point(matter);
            } else if drinks {
                guest.offer(facts.eye);
            } else {
                guest.manner.act(crate::zones::guests::Act::Rest);
            }
            guest.manner.step(dt);
        }
    }
}
