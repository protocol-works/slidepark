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
                    self.hung = 0.0;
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
        self.hung += dt;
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
        self.bat_back(dt, seat, facts, acts);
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

    /// Whatever else flies at the high chair comes back down to whoever threw it.
    fn bat_back(&mut self, dt: f32, seat: Vec3, facts: &Facts<'_>, acts: &mut Acts) {
        self.bats = (self.bats - dt).max(0.0);
        if self.bats > 0.0 {
            return;
        }
        let Some(feet) = facts.feet else { return };
        for (item, (state, tint)) in facts.items.iter().zip(facts.tints).enumerate() {
            let at = state.pose.position;
            let theirs = item == SHADES || self.ball.flies() == Some(item);
            let here = state.lies() && tint.year == Year::Then && at.distance(seat) < 0.85;
            if theirs || !here {
                continue;
            }
            let to = feet + (seat - feet).with_y(0.0).normalize_or(Vec3::X) * 0.7;
            let speed = super::super::play::lob(at, to);
            acts.drives.push((item, Drive::Free(speed)));
            acts.cue("depot-ball", at, 0.7);
            self.bats = 0.9;
            // Nobody in the queue takes that for a throw.
            self.rest = self.rest.max(1.2);
            return;
        }
    }

    /// How far `who` has been taken along by the car, or down with the shed.
    pub fn carried(&self, who: usize) -> Vec3 {
        match who {
            LIFEGUARD => Vec3::NEG_Y * super::leave::fallen(self.drives())[0],
            _ => Vec3::NEG_Z * self.gone(),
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
            let on = on + self.carried(who);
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
                *thing == item && !matches!(head, Head::Missing)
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
            // Without its colour a thing drifts instead of falling, and the board has none to give back: nobody has a
            // use for either, wherever it is.
            let heads = HEADS.iter().any(|(thing, _)| *thing == item);
            if (heads && !tint.colour) || (item == SKY && tint.colour) {
                self.left[slot] = 0.0;
                acts.drives.push((item, Drive::Home));
                continue;
            }
            let hidden = tint.year != facts.year;
            // Nothing goes while anybody looks at it.
            let to = state.pose.position - facts.eye;
            let seen = !hidden && to.normalize_or(Vec3::Y).dot(facts.look) > 0.3;
            // Beside the queue it is in good hands.
            let feet = |who: usize| self.queue.all[who].manner.feet();
            let tended = tint.year == Year::Then
                && self.call == Call::Waits
                && (0..CAST).any(|who| feet(who).distance(state.pose.position) < TENDED);
            let astray = tint.year != home && !tended;
            let from = facts.feet.unwrap_or(facts.eye);
            let far = state.pose.position.distance(from) > 4.0;
            let place = super::super::home(item).distance(state.pose.position) > 0.9;
            // What lies about in its own year is only of no use where nobody would find it.
            // A ball may lie anywhere but in one of the pits, where no arm is long enough.
            let sunk = state.pose.position.y < -0.4;
            let away = place && !ball && !tended && (far || state.pose.position.y > 2.6);
            let lost = astray || sunk || away;
            // And from there it is gone after a while as well, or the shelf stays empty for somebody who forgot it.
            let heeded = heads && tended && place;
            self.left[slot] = match (lost, heeded) {
                (true, _) => self.left[slot] + dt,
                (_, true) => self.left[slot] + dt / 3.0,
                _ => 0.0,
            };
            let most = if (hidden && (astray || heeded)) || sunk {
                FORGOTTEN.0
            } else {
                FORGOTTEN.1
            };
            if self.left[slot] > most && !seen && (hidden || far || sunk) {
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
