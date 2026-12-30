//! The three things that belong on a head, and everything else somebody may lose: who takes it, who has it on,
//! and how it comes back.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::queue::LIFEGUARD;
use super::*;

/// How far beside the middle of a bracket, over or under it and before it the board still finds the hooks.
const CATCHES: Vec3 = Vec3::new(1.15, 1.1, 0.6);

impl Night {
    /// Takes what is handed over, thrown up or hung on the nose.
    pub(super) fn receive(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        for (cradle, held) in facts.cradled.iter().enumerate() {
            let Some(item) = *held else { continue };
            if let Some(end) = cradle.checked_sub(BRACKET) {
                self.hangs(end, acts);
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
        if matches!(self.call, Call::Waits | Call::Boards(_)) {
            let cradled = facts.cradled.iter().skip(BRACKET).any(Option::is_some);
            self.named &= cradled || facts.items.get(SKY).is_some_and(|state| state.lies());
            if !cradled {
                self.catch_board(facts, acts);
            }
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
        for (index, (item, _)) in HEADS.into_iter().enumerate() {
            self.heads[index] = match self.heads[index] {
                Head::Missing => Head::Missing,
                Head::Worn(t) => Head::Worn(t + dt),
                Head::Flies { who, from, t } => {
                    let to = self.queue.all[who].head();
                    if !super::thrown::on_the_way(from, to, t + dt).1 {
                        Head::Flies { who, from, t: t + dt }
                    } else {
                        acts.cue("depot-takes", to, 0.8);
                        if who == HEADS[index].1 {
                            self.further();
                            Head::Worn(0.0)
                        } else {
                            Head::Tried { who, t: 0.0 }
                        }
                    }
                }
                Head::Tried { who, t } if t + dt < TRIES => Head::Tried { who, t: t + dt },
                Head::Tried { who, .. } => {
                    self.holds_out(item, who, acts);
                    Head::Offered { who }
                }
                Head::Offered { who } => {
                    let palm = self.queue.all[who].palm();
                    let there = (facts.items.get(item)).is_some_and(|state| {
                        state.lies() && state.pose.position.distance(palm) < 0.6
                    });
                    if there {
                        self.holds_out(item, who, acts);
                        Head::Offered { who }
                    } else {
                        Head::Missing
                    }
                }
            };
        }
    }

    /// The board hangs on that end of the car now.
    fn hangs(&mut self, end: usize, acts: &mut Acts) {
        if !self.named {
            (self.named, self.end, self.hung) = (true, end, 0.0);
            self.further();
            acts.cue("depot-hangs", ENDS[end.min(1)], 0.8);
        }
    }

    /// Thrown at the front of the car, or let go of before it, the board finds the hooks as well, and stays on them.
    fn catch_board(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(state) = facts.items.get(SKY).filter(|state| state.lies()) else { return };
        let here = facts.tints.get(SKY).is_some_and(|tint| tint.year == Year::Then);
        let near = |end: &Vec3| {
            let off = (state.pose.position - *end).abs();
            off.x < CATCHES.x && off.y < CATCHES.y && off.z < CATCHES.z
        };
        let Some(end) = ENDS.iter().position(near).filter(|_| here) else {
            self.named = false;
            return;
        };
        self.hangs(end, acts);
        acts.drives.push((SKY, Drive::To(super::super::board::hung(end, 0.0))));
        acts.fall(SKY, super::super::HANGS);
        acts.drives.push((SKY, Drive::Free(Vec3::ZERO)));
    }

    /// Where item `item` is in the hand of `who`, who holds it out: on the palm, and it goes where that goes.
    fn held_out(&self, item: usize, who: usize) -> Pose3 {
        let guest = &self.queue.all[who];
        let over = if item == PHONES { 0.085 } else { 0.035 };
        Pose3::new(guest.palm() + Vec3::Y * over, Quat::from_rotation_y(guest.facing()))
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

    /// It weighs nothing on the hand that holds it out, for whoever knows better.
    fn holds_out(&self, item: usize, who: usize, acts: &mut Acts) {
        acts.drives.push((item, Drive::To(self.held_out(item, who))));
        acts.fall(item, super::super::HANGS);
        acts.drives.push((item, Drive::Free(Vec3::ZERO)));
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
                Head::Flies { who, from, t } => {
                    let (at, _) = super::thrown::on_the_way(from, self.queue.all[who].head(), t);
                    acts.drives.push((item, Drive::To(Pose3::new(at, Quat::from_rotation_y(t * 5.0)))));
                    continue;
                }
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
                pose.position = pose.position.lerp(self.held_out(item, who).position, k);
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
            if item == SKY && state.lies() && !hung {
                // Only on its set it weighs next to nothing.
                acts.falls.push((item, (tint.year != home).then_some(super::super::DROPS)));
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
                acts.toast = HEADS.iter().position(|(thing, _)| *thing == item).map(super::thrown::returned).or(acts.toast);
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
            let away = place && !ball && !tended && (far || state.pose.position.y > 2.6);
            let lost = astray || away;
            // And from there it is gone after a while as well, or the shelf stays empty for somebody who forgot it.
            let heeded = heads && tended && place;
            self.left[slot] = match (lost, heeded) {
                (true, _) => self.left[slot] + dt,
                (_, true) => self.left[slot] + dt / 3.0,
                _ => 0.0,
            };
            let most = if hidden && (astray || heeded) {
                FORGOTTEN.0
            } else {
                FORGOTTEN.1
            };
            if self.left[slot] > most && !seen && (hidden || far) {
                self.left[slot] = 0.0;
                acts.toast = HEADS.iter().position(|(thing, _)| *thing == item).map(super::thrown::returned).or(acts.toast);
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
