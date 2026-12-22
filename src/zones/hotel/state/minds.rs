//! What the guests make of it: they look at what matters next, and lend a hand to whoever is lost.

use relic::prelude::*;

use super::super::cast::{BARMAN, PAGE, TEA};
use super::super::fall::{End, caught, smooth};
use super::super::plan::{HOLLOW, HOOK, LEVERS, SAFE};
use super::{
    BAR_NUTS, BUCKET, Hotel, POINTS, Piano, SMALL, STEP_CLIMB, STEP_PIANO, Small, TELLS,
};
use crate::interact::film::Facts;

impl Hotel {
    /// What everybody looks at: what matters next.
    pub(super) fn matter(&self, facts: &Facts<'_>) -> Vec3 {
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
            End::Band => LEVERS[2],
            End::Safe => self.piano_at.position,
        }
    }

    /// What there is to do, where that depends on the doors; in the end one door at a time.
    pub(super) fn says(&self, facts: &Facts<'_>) -> Option<&'static str> {
        let upstairs = facts.is_done(STEP_CLIMB) && !facts.is_done(STEP_PIANO);
        if !upstairs || !self.dropped {
            return None;
        }
        if matches!(self.piano, Piano::Returns { .. }) {
            return Some("They pull it up again.");
        }
        let plainly = facts.stuck > TELLS;
        let roped = matches!(self.piano, Piano::Roped { .. });
        Some(match self.way() {
            _ if !plainly && roped => "The rope holds until somebody moves a lever.",
            _ if !plainly => return None,
            End::Bed => "Door 1 is shut, and it is a bed. Lever 1 opens it.",
            End::Cloud => "Door 2 is open, so everything leaves by the roof. Lever 2 shuts it.",
            End::Band => "Door 3 is shut, and the band stands on it. Lever 3 opens it.",
            End::Safe if roped => "The doors are right now. The rope is about to let go.",
            End::Safe => "The doors are right now. The piano wants a coconut's colour.",
        })
    }

    pub(super) fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        let matter = self.matter(facts);
        self.manners -= dt;
        let colour = (0..SMALL)
            .find(|index| facts.holds(*index) && facts.coloured(*index))
            .and_then(|index| facts.items.get(index))
            .map(|item| item.pose.position);
        let small = self.small;
        let falls = matches!(self.piano, Piano::Falls { .. });
        let (page, sweet) = (self.scenes.rises, self.scenes.sweet);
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
