//! What the guests make of it: they look at what matters next, and lend a hand to whoever is lost.

use relic::prelude::*;

use super::super::cast::{BARMAN, CONDUCTOR, PORTER, WAITER};
use super::super::fall::{End, caught};
use super::super::plan::{HOLLOW, HOOK, LEVERS, PERCH, SAFE, TRAY};
use super::{BAR_NUTS, BUCKET, Hotel, PATIENCE, Piano, SMALL, STEP_CLIMB, STEP_PIANO, Small};
use crate::interact::film::Facts;

impl Hotel {
    /// What everybody looks at: what matters next.
    pub(super) fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        if !matches!(self.piano, Piano::Hangs) {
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
        if !self.found && self.way() != End::Safe {
            // The first door that sends things the wrong way.
            return match self.way() {
                End::Bed => LEVERS[0],
                End::Cloud => LEVERS[1],
                _ => LEVERS[2],
            };
        }
        if self.found { PERCH } else { TRAY }
    }

    pub(super) fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        let matter = self.matter(facts);
        self.manners -= dt;
        let colour = (0..SMALL)
            .find(|index| facts.holds(*index) && facts.coloured(*index))
            .and_then(|index| facts.items.get(index))
            .map(|item| item.pose.position);
        let small = self.small;
        for (index, guest) in self.guests.iter_mut().enumerate() {
            guest.watch(matter);
            let catches = small.iter().flatten().any(|s| match s {
                Small::Caught { end, .. } => Self::catcher(*end) == index,
                Small::Falls { end, t, .. } => Self::catcher(*end) == index && *t > 2.0,
            });
            let near = colour.is_some_and(|at| at.distance(guest.head()) < 2.6);
            let ducks = matches!(self.piano, Piano::Falls { .. })
                && guest.head().distance(self.piano_at.position) < 2.8;
            if catches {
                let end = End::ALL
                    .into_iter()
                    .find(|end| Self::catcher(*end) == index)
                    .unwrap_or(End::Safe);
                guest.offer(caught(end));
            } else if self.manners <= 0.0 && (near || ducks) {
                guest.manner.tip();
                self.manners = if ducks { 0.0 } else { 6.0 };
            } else if facts.stuck > PATIENCE
                && matches!(index, BARMAN | PORTER | CONDUCTOR | WAITER)
            {
                guest.point(matter);
            } else {
                guest.manner.act(crate::zones::guests::Act::Rest);
            }
            guest.manner.step(dt);
        }
    }
}
