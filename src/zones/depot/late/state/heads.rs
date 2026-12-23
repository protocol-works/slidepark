//! The three things that belong on a head, and everything else somebody may lose: who takes it, who has it on,
//! and how it comes back.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::queue::LIFEGUARD;
use super::*;

impl Night {
    /// Takes what is handed over, thrown up or hung on the nose.
    pub(super) fn receive(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for (cradle, held) in facts.cradled.iter().enumerate() {
            let Some(item) = *held else { continue };
            if cradle == BRACKET {
                if !self.named {
                    self.named = true;
                    self.further();
                    acts.cue("depot-hangs", NOSE, 0.8);
                }
                continue;
            }
            let who = hands_of(cradle);
            let Some(index) = HEADS.iter().position(|(thing, _)| *thing == item) else {
                continue;
            };
            self.heads[index] = if HEADS[index].1 == who {
                self.further();
                acts.cue("depot-takes", self.queue.all[who].head(), 0.8);
                Head::Worn(0.0)
            } else {
                Head::Tried { who, t: 0.0 }
            };
        }
        // As long as the car stands on its rails the board can be taken off again.
        if self.named && matches!(self.call, Call::Waits | Call::Boards(_)) {
            self.named = facts.cradled.get(BRACKET).copied().flatten().is_some();
        }
        // What flies past close enough to the high chair is caught.
        let seat = self.queue.all[LIFEGUARD].head();
        let flies = (facts.items.get(SHADES))
            .is_some_and(|state| state.lies() && state.pose.position.distance(seat) < 0.75);
        let here = (facts.tints.get(SHADES)).is_some_and(|tint| tint.year == Year::Then);
        let hit = facts.struck == Some(HIGH_CHAIR);
        if self.heads[1] == Head::Missing && here && (flies || (hit && near(facts, SHADES, seat))) {
            self.heads[1] = Head::Worn(0.0);
            self.further();
            acts.cue("depot-takes", seat, 0.8);
        }
        for (index, head) in self.heads.iter_mut().enumerate() {
            match head {
                Head::Missing => {}
                Head::Offered { who } => {
                    let palm = self.queue.all[*who].palm();
                    let there = (facts.items.get(HEADS[index].0)).is_some_and(|state| {
                        state.lies() && state.pose.position.distance(palm) < 0.6
                    });
                    if !there {
                        *head = Head::Missing;
                    }
                }
                Head::Worn(t) => *t += dt,
                Head::Tried { who, t } => {
                    *t += dt;
                    if *t >= TRIES {
                        // It hangs over the hand that holds it out, for whoever knows better.
                        let item = HEADS[index].0;
                        let palm = self.queue.all[*who].palm() + Vec3::Y * 0.10;
                        acts.drives
                            .push((item, Drive::To(Pose3::new(palm, Quat::IDENTITY))));
                        acts.fall(item, super::super::HANGS);
                        acts.drives.push((item, Drive::Free(Vec3::ZERO)));
                        *head = Head::Offered { who: *who };
                    }
                }
            }
        }
    }

    /// What belongs on a head stays over a collar.
    pub(super) fn wear(&self, acts: &mut Acts) {
        for ((item, owner), head) in HEADS.into_iter().zip(self.heads) {
            let (who, t) = match head {
                Head::Missing | Head::Offered { .. } => continue,
                Head::Worn(t) => (owner, t),
                Head::Tried { who, t } => (who, t),
            };
            let guest = &self.queue.all[who];
            let turn = Quat::from_rotation_y(guest.facing() + PI * 2.0 * guest.toppled());
            let on = guest.head() + turn * super::super::lost::sits(item) * guest.manner.size();
            // It comes to rest there, and never quite does.
            let sinks = 0.10 * (1.0 - ease(t / 0.9));
            let bobs = 0.008 * (self.time * 1.7 + who as f32).sin();
            // A cap goes up with the glove that lifts it.
            let tip = guest.manner.tipped();
            let turn = turn * Quat::from_rotation_x(-0.35 * tip);
            let mut pose = Pose3::new(on + Vec3::Y * (sinks + bobs + 0.2 * tip), turn);
            if matches!(head, Head::Tried { .. }) && t > TRIES * 0.55 {
                let k = ease((t / TRIES - 0.55) / 0.3);
                pose.position = pose.position.lerp(guest.palm() + Vec3::Y * 0.10, k);
            }
            acts.drives.push((item, Drive::To(pose)));
        }
    }

    /// Whatever was thrown away or left in the wrong year comes back.
    pub(super) fn bring_back(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for (slot, item) in NEW.into_iter().chain([OLD_BALL]).enumerate() {
            let (Some(state), Some(tint)) = (facts.items.get(item), facts.tints.get(item)) else {
                continue;
            };
            let worn = HEADS.iter().zip(self.heads);
            let used = worn.into_iter().any(|((thing, _), head)| {
                *thing == item && matches!(head, Head::Worn(_) | Head::Tried { .. })
            });
            let hung = item == SKY && self.named;
            let home = super::super::home_year(item);
            // A picture may be kept wherever one likes: the booth takes more.
            let kept = item == STRIP;
            let ball = BALLS.contains(&item);
            if state.is_held() && !ball {
                // In a hand it has its weight again, for whoever throws it.
                acts.falls.push((item, None));
            }
            if state.is_held() || used || hung || kept || self.ball.flies() == Some(item) {
                self.left[slot] = 0.0;
                continue;
            }
            let astray = tint.year != home;
            let hidden = tint.year != facts.year;
            let from = facts.feet.unwrap_or(facts.eye);
            let far = state.pose.position.distance(from) > 4.0;
            let place = super::super::home(item).distance(state.pose.position) > 0.9;
            // What lies about in its own year is only of no use where nobody would find it.
            // A ball may lie anywhere but in one of the pits, where no arm is long enough.
            let sunk = ball && state.pose.position.y < -0.4;
            let lost = astray || sunk || (place && !ball && (far || state.pose.position.y > 2.6));
            self.left[slot] = if lost { self.left[slot] + dt } else { 0.0 };
            let most = if (hidden && astray) || sunk {
                FORGOTTEN.0
            } else {
                FORGOTTEN.1
            };
            if self.left[slot] > most && (hidden || far || sunk) {
                self.left[slot] = 0.0;
                acts.drives.push((item, Drive::Home));
            }
        }
    }
}

/// Whether item `item` is somewhere about `at`.
fn near(facts: &Facts<'_>, item: usize, at: Vec3) -> bool {
    (facts.items.get(item))
        .is_some_and(|state| state.lies() && state.pose.position.distance(at) < 1.8)
}
