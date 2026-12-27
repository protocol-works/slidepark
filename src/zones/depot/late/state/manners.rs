//! What everybody does with the hands they do not have: they wait, try things on, hold them out, and
//! show whoever is stuck what is still wanted.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::{beam, board, lost, stage, worn};
use super::super::queue::{self, CAST, CONDUCTOR, DOOR_Z, DOORS, FIRST, LIFEGUARD, LISTENER};
use super::super::play::Paper;
use super::call::under_step;
use super::{BALLS, CALLS, CAP, Call, ENDS, HEADS, HELPS, HINTS, HOLDS, Head, NOSE, Night, POINTS, SHADES, SHELF, SHOWS, SKY, STRIP, TRIES, WAVES};
use crate::interact::film::Facts;
use crate::zones::guests::Act;

/// How far ahead of themselves somebody holds what is not theirs, in metres.
const NEAR_THEM: f32 = 0.30;

impl Night {
    /// What everybody does with their hands and where they turn.
    pub(super) fn manners(&mut self, facts: &Facts<'_>) {
        let missing = self.missing();
        let boards = self.queue.called();
        let sunny = self.queue.all[LIFEGUARD].head() + super::super::super::sun_dir() * 30.0;
        for who in 0..CAST {
            let tries = self
                .heads
                .iter()
                .enumerate()
                .find_map(|(index, head)| match head {
                    Head::Tried { who: by, t } if *by == who => Some((index, *t)),
                    Head::Offered { who: by } if *by == who => Some((index, TRIES)),
                    _ => None,
                });
            let owner = |thing: usize| {
                let who = HEADS[thing].1;
                self.queue.all[who].manner.feet() + Vec3::Y * 1.4
            };
            let to = tries.map(|(thing, _)| owner(thing));
            let guest = self.queue.all[who];
            let flies = self.heads.iter().find_map(|head| match head {
                Head::Flies { who: by, from, .. } if *by == who => Some(*from),
                _ => None,
            });
            let (act, look) = if let Some(from) = flies {
                // Both hands up for it.
                (Act::Raise(guest.head() + Vec3::Y * 0.05), Some(from))
            } else if let (Some((_, t)), Some(to)) = (tries, to) {
                // On, left, right, no; and out it goes to whose it is.
                let side = Quat::from_rotation_y((t * 3.2).sin() * 0.7);
                let ahead = Quat::from_rotation_y(guest.facing()) * side * Vec3::NEG_Z;
                if t < TRIES * 0.55 {
                    (Act::Pat, Some(guest.head() + ahead * 3.0))
                } else {
                    // Close to them: they have no sleeve that would show whose hand it is out there.
                    let body = guest.manner.feet() + Vec3::Y * 1.3;
                    let way = (to - body).with_y(0.0).normalize_or(Vec3::NEG_Z);
                    (Act::Offer(body + way * NEAR_THEM), Some(to))
                }
            } else {
                match who {
                    CONDUCTOR => self.staff(facts, missing),
                    LIFEGUARD => {
                        let head = guest.head();
                        let ahead = Quat::from_rotation_y(queue::CHAIR_YAW) * Vec3::NEG_Z;
                        match self.heads[1] {
                            _ if self.bats > 0.0 => {
                                (Act::Raise(head + Vec3::Y * 0.18 + ahead * 0.35), None)
                            }
                            // Thanks, and then he sees what is going on down there.
                            Head::Worn(t) if (0.4..2.7).contains(&t) => {
                                (Act::Wave, facts.feet.map(|feet| feet + Vec3::Y * 1.5))
                            }
                            // They are off, and he stays. He waves until they have gone.
                            Head::Worn(_) if self.risen() > 2.0 => {
                                (Act::Wave, Some(queue::car(0.0) + self.moved()))
                            }
                            Head::Worn(_) => {
                                (Act::Hang, Some(self.queue.all[CONDUCTOR].head()))
                            }
                            // Up here with them.
                            _ if facts.holds(SHADES) && self.close(facts, who, super::thrown::REACHES) => {
                                let from = facts.feet.map_or(sunny, |feet| feet + Vec3::Y * 1.5);
                                (Act::Want(from), Some(from))
                            }
                            _ => {
                                // Both hands against it, and now and then he tries it lower, and flinches.
                                let peeps = (self.time * 0.9).sin().powi(8) * (self.time * 0.31).sin().max(0.0);
                                (Act::Raise(beam::against(head) - Vec3::Y * (0.16 * peeps)), Some(sunny))
                            }
                        }
                    }
                    _ if boards => continue,
                    _ => self.waiting(who, facts),
                }
            };
            let taps = self.music.plays() && self.queue.waits(who);
            let guest = &mut self.queue.all[who];
            guest.act(act);
            guest.watch(look);
            if who >= FIRST {
                guest.tap(taps);
            }
        }
        // The one with the Walkman keeps time to a tune that nobody hears.
        if self.queue.waits(LISTENER) {
            self.queue.all[LISTENER].tap(true);
        }
        let spins = self.music.spins() && self.queue.waits(queue::DANCER);
        self.queue.all[queue::DANCER].topple(spins);
        if spins {
            // Nobody stands on their head with their hands at their sides.
            self.queue.all[queue::DANCER].act(Act::Dance);
        }
    }

    /// Somebody in the queue: they look about, and in the end the nearest shows where to look.
    fn waiting(&self, who: usize, facts: &Facts<'_>) -> (Act, Option<Vec3>) {
        if let Some(act) = self.ball.catches(who) {
            return act;
        }
        let guest = &self.queue.all[who];
        let held = Self::in_hand(facts);
        let theirs = who == LISTENER && self.heads[0] == Head::Missing;
        if theirs && held == Some(0) && self.close(facts, who, 3.5) {
            let from = facts.feet.map(|feet| feet + Vec3::Y * 1.4).unwrap_or_default();
            return (Act::Want(from), Some(from));
        }
        if let Some(index) = held {
            // Those next to somebody who does not know what to do with it show whose it is.
            let owner = HEADS[index].1;
            if self.offers > POINTS && who != owner && self.beside(facts, who, owner) {
                let to = self.queue.all[owner].head();
                return (Act::Point(to), Some(to));
            }
        } else if self.wants_the_ball(facts, who) {
            // Up with both hands: whoever has a ball may throw it.
            let from = facts.feet.map_or(guest.head(), |feet| feet + Vec3::Y * 1.4);
            return (Act::Raise(guest.head() + Vec3::Y * 0.12), Some(from));
        } else {
            let lost = self.missing().is_some_and(|index| HEADS[index].0 != CAP);
            if self.idle > HELPS && lost && self.nearest(facts) == Some(who) {
                return (Act::Point(SHELF), Some(SHELF));
            }
        }
        if theirs && (self.time / 5.0).fract() < 0.55 {
            // She holds up the plug of a lead that leads nowhere.
            let (at, turn) = guest.stands();
            let taps = Vec3::Y * 0.025 * (self.time * 7.0).sin();
            return (Act::Take { left: true, at: at + turn * (worn::LOOSE - Vec3::Y * 0.05) + taps }, None);
        }
        if self.music.plays() && who.is_multiple_of(3) {
            return (Act::Dance, None);
        }
        // Whoever steps aside for somebody lets go.
        if let Some(act) = self.queue.hands(who) {
            return (act, None);
        }
        // Now and then somebody turns to a neighbour, or looks at the time.
        let k = (self.time * 0.071 + who as f32 * 0.37).fract();
        if k < 0.10 {
            let other = if who + 1 < CAST { who + 1 } else { who - 1 };
            (Act::Hang, Some(self.queue.all[other].head()))
        } else if k > 0.93 && who.is_multiple_of(2) {
            (Act::Watch, Some(guest.head() + Vec3::new(0.0, -0.8, -0.8)))
        } else {
            (Act::Hang, None)
        }
    }

    /// Whether `who` in the queue is one of the two nearest to somebody who comes with a ball.
    fn wants_the_ball(&self, facts: &Facts<'_>, who: usize) -> bool {
        BALLS.iter().any(|ball| facts.holds(*ball)) && self.close(facts, who, 4.0) && self.beside(facts, who, who)
    }

    /// Whether the player is no more than `far` metres from `who`.
    fn close(&self, facts: &Facts<'_>, who: usize, far: f32) -> bool {
        let at = self.queue.all[who].manner.feet();
        facts.feet.is_some_and(|feet| (feet - at).with_y(0.0).length() < far)
    }

    /// Whether `who` is one of the two in the queue nearest to the player, `owner` aside.
    fn beside(&self, facts: &Facts<'_>, who: usize, owner: usize) -> bool {
        let Some(feet) = facts.feet else { return false };
        let far = |who: usize| self.queue.all[who].manner.feet().distance(feet);
        let nearer = (FIRST..CAST).filter(|other| ![who, owner].contains(other) && far(*other) < far(who));
        nearer.count() < 2
    }

    /// Who in the queue stands nearest to the player.
    fn nearest(&self, facts: &Facts<'_>) -> Option<usize> {
        let feet = facts.feet?;
        (FIRST..CAST).min_by(|a, b| {
            let far = |who: usize| self.queue.all[who].manner.feet().distance(feet);
            far(*a).total_cmp(&far(*b))
        })
    }

    /// The conductor feels for the cap over his collar, with a glove at either side of where it would sit: twice, and
    /// then they stay there, as if it might come back.
    fn feels(&self) -> Act {
        let k = (self.time / 2.8).fract();
        let pats = if k < 0.6 { (k / 0.3 * PI).sin().abs() } else { 0.35 };
        Act::Raise(self.queue.all[CONDUCTOR].head() + Vec3::Y * (0.05 + 0.08 * pats))
    }

    /// The conductor, who says without a word what is still wanted.
    fn staff(&self, facts: &Facts<'_>, missing: Option<usize>) -> (Act, Option<Vec3>) {
        let staff = &self.queue.all[CONDUCTOR];
        // A strip out of the booth is as good a ticket as any.
        if let (Paper::Under(_), Some(strip)) = (self.strip.paper, facts.items.get(STRIP)) {
            let at = strip.pose.position;
            return (Act::Offer(at), Some(at));
        }
        // The board hangs: that is worth a greeting.
        if self.named && self.hung < 0.4 && matches!(self.call, Call::Waits | Call::Boards(_)) {
            let there = ENDS[self.end];
            let act = if self.capped() { Act::Tip(0.0) } else { Act::Point(there) };
            return (act, Some(there));
        }
        // Whoever brings the right thing is shown at once where it goes.
        let waits = matches!(self.call, Call::Waits | Call::Boards(_));
        if waits && facts.holds(SKY) && self.close(facts, CONDUCTOR, 7.0) {
            return (Act::Point(NOSE), Some(NOSE));
        }
        if facts.holds(CAP) && self.close(facts, CONDUCTOR, 5.0) {
            let from = facts.feet.map(|feet| feet + Vec3::Y * 1.4).unwrap_or_default();
            return (Act::Want(from), Some(from));
        }
        if self.refuses > 0.0 && !self.capped() {
            // The ticket is good. No: it is him that is not complete.
            let side = Quat::from_rotation_y(staff.facing() + 0.5 * (self.refuses * 5.0).sin());
            return (self.feels(), Some(staff.head() + side * Vec3::NEG_Z * 3.0));
        }
        match self.call {
            Call::Waits => match missing {
                Some(_) if self.capped() => {
                    let index = Self::in_hand(facts).or(missing).unwrap_or_default();
                    let to = self.queue.all[HEADS[index].1].head();
                    (Act::Point(to), Some(to))
                }
                _ => {
                    // The place where a cap should be, the time, and a look at where one might hang.
                    let k = (self.time / 9.0).fract();
                    if k > 0.76 {
                        let lamp = lost::homes()[2].position;
                        // When nobody gets any further, he shows it.
                        let act = if self.idle > HELPS { Act::Point(lamp) } else { Act::Hang };
                        return (act, Some(lamp));
                    }
                    let act = if k < 0.64 { self.feels() } else { Act::Watch };
                    let look = facts.feet.map(|feet| feet + Vec3::Y * 1.5);
                    let near = look.filter(|at| at.distance(staff.head()) < 5.0);
                    (act, near)
                }
            },
            _ if !self.queue.at_the_nose() => (Act::Hang, None),
            Call::Boards(_) if !self.named => {
                // The empty bracket, again and again, the poster that shows what hung there, and the player.
                let knock = 0.05 * (self.time * 5.0).sin().max(0.0);
                let k = (self.time / 8.0).fract();
                let look = facts.feet.map(|feet| feet + Vec3::Y * 1.5);
                if k < 0.44 && self.idle > SHOWS {
                    // How one hangs something up there.
                    (Act::HangUp(NOSE), Some(NOSE))
                } else if k < 0.44 {
                    (
                        Act::Point(NOSE + Vec3::X * -0.2 + Vec3::Z * knock),
                        Some(NOSE),
                    )
                } else if k < 0.70 {
                    (Act::Point(board::POSTER), Some(board::POSTER))
                } else if self.idle > HINTS {
                    // And where in here there is something that would fit.
                    (Act::Point(stage::BOARD), Some(stage::BOARD))
                } else {
                    (Act::Hang, look)
                }
            }
            Call::Boards(_) => (Act::Hang, Some(ENDS[self.end])),
            // After you.
            Call::Invites(t) => {
                let door = Vec3::new(3.0, 1.3, DOOR_Z);
                // The cap, and then one sweep of the arm.
                if t < 0.9 {
                    (Act::Tip(0.0), facts.feet.map(|feet| feet + Vec3::Y * 1.5))
                } else {
                    // Whoever stops on the step is waved on.
                    let on = t > WAVES && facts.feet.is_some_and(|feet| feet.distance(door) < 2.2);
                    let on = on && (t * 0.6).fract() > 0.45;
                    let act = if on { Act::Point(door + Vec3::X * 0.6) } else { Act::Offer(door) };
                    (act, Some(door))
                }
            }
            // On his way in, and at his place with his back to where it goes.
            Call::Goes { .. } => (if self.queue.at_the_front() { Act::Rest } else { Act::Hang }, None),
            Call::Rises(_) if self.queue.gets_in() => (Act::Hang, None),
            Call::Rises(t) => {
                // The door that is nearer to whoever is still outside.
                let to = |z: &f32| facts.feet.map_or(0.0, |feet| (feet.z - z).abs());
                let near = DOORS.into_iter().min_by(|a, b| to(a).total_cmp(&to(b))).unwrap_or(DOOR_Z);
                let door = Vec3::new(3.0, 1.3 + self.lift(), near);
                if self.aboard(facts.feet) {
                    // Whoever goes with it is seen off.
                    let up = (HOLDS + 2.0..HOLDS + 2.3).contains(&t);
                    let act = if up { Act::Tip(0.0) } else { Act::Hang };
                    (act, facts.feet.map(|feet| feet + Vec3::Y * 1.5))
                } else if self.ready() {
                    // All aboard: up with the cap, at whoever is still down here, and then the way in.
                    match facts.feet {
                        Some(feet) if (self.time / CALLS).fract() < 0.5 => (Act::Wave, Some(feet + Vec3::Y * 1.5)),
                        _ => (Act::Point(door), Some(door)),
                    }
                } else if let Some(feet) = facts.feet.filter(|feet| t > 5.0 && under_step(*feet)) {
                    // Back a little, or it cannot come down.
                    let to = feet + Vec3::new(-0.2, 1.3, 0.0);
                    let back = (self.time * 0.8).fract() < 0.5;
                    let act = if back { Act::Point(feet + Vec3::new(-2.4, 1.2, 0.3)) } else { Act::Offer(to) };
                    (act, Some(to))
                } else {
                    (Act::Hang, Some(NOSE + Vec3::Y * (self.lift() + 1.2)))
                }
            }
        }
    }
}
