//! What everybody does with the hands they do not have: they wait, try things on, hold them out, and
//! show whoever is stuck what is still wanted.

use relic::prelude::*;

use super::super::{lost, stage};
use super::super::queue::{self, CAST, CONDUCTOR, DOOR_Z, FIRST, LIFEGUARD, LISTENER};
use super::super::play::Paper;
use super::{CAP, Call, HEADS, HELPS, HINTS, HOLDS, Head, NOSE, Night, SHELF, SHOWS, STRIP, TRIES, WAVES};
use crate::interact::film::Facts;
use crate::zones::guests::Act;

impl Night {
    /// What everybody does with their hands and where they turn.
    pub(super) fn manners(&mut self, facts: &Facts<'_>) {
        let missing = self.missing();
        let boards = self.queue.called();
        let sunny = Vec3::new(-20.0, 9.0, -30.0);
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
            let (act, look) = if let (Some((_, t)), Some(to)) = (tries, to) {
                // On, left, right, no; and out it goes to whose it is.
                let side = Quat::from_rotation_y((t * 3.2).sin() * 0.7);
                let ahead = Quat::from_rotation_y(guest.facing()) * side * Vec3::NEG_Z;
                if t < TRIES * 0.55 {
                    (Act::Pat, Some(guest.head() + ahead * 3.0))
                } else {
                    (Act::Offer(to), Some(to))
                }
            } else {
                match who {
                    CONDUCTOR => self.staff(facts, missing),
                    LIFEGUARD => {
                        let head = guest.head();
                        match self.heads[1] {
                            _ if self.bats > 0.0 => {
                                (Act::Raise(head + Vec3::new(-0.35, 0.18, 0.0)), None)
                            }
                            // Thanks, and then he sees what is going on down there.
                            Head::Worn(t) if (0.7..2.7).contains(&t) => {
                                (Act::Wave, facts.feet.map(|feet| feet + Vec3::Y * 1.5))
                            }
                            // They are off, and he stays. He waves until they have gone.
                            Head::Worn(_) if self.risen() > 2.0 => {
                                (Act::Wave, Some(queue::car(0.0) + self.moved()))
                            }
                            Head::Worn(_) => {
                                (Act::Hang, Some(self.queue.all[CONDUCTOR].head()))
                            }
                            _ => (Act::Shade, Some(sunny)),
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
    }

    /// Somebody in the queue: they look about, and in the end the nearest shows where to look.
    fn waiting(&self, who: usize, facts: &Facts<'_>) -> (Act, Option<Vec3>) {
        if let Some(act) = self.ball.catches(who) {
            return act;
        }
        let guest = &self.queue.all[who];
        let lost = self.missing().is_some_and(|index| HEADS[index].0 != CAP);
        if self.idle > HELPS && lost && self.nearest(facts) == Some(who) {
            return (Act::Point(SHELF), Some(SHELF));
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

    /// Who in the queue stands nearest to the player.
    fn nearest(&self, facts: &Facts<'_>) -> Option<usize> {
        let feet = facts.feet?;
        (FIRST..CAST).min_by(|a, b| {
            let far = |who: usize| self.queue.all[who].manner.feet().distance(feet);
            far(*a).total_cmp(&far(*b))
        })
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
            let act = if self.capped() { Act::Tip(0.0) } else { Act::Point(NOSE) };
            return (act, Some(NOSE));
        }
        match self.call {
            Call::Waits => match missing {
                Some(index) if self.capped() => {
                    let to = self.queue.all[HEADS[index].1].head();
                    (Act::Point(to), Some(to))
                }
                _ => {
                    // The time, and the place where a cap should be.
                    let k = (self.time / 9.0).fract();
                    if self.idle > HELPS && k > 0.62 {
                        // And, when nobody gets any further, where it is.
                        let lamp = lost::homes()[2].position;
                        return (Act::Point(lamp), Some(lamp));
                    }
                    let act = if k < 0.52 { Act::Watch } else { Act::Pat };
                    let look = facts.feet.map(|feet| feet + Vec3::Y * 1.5);
                    let near = look.filter(|at| at.distance(staff.head()) < 5.0);
                    (act, near)
                }
            },
            _ if !self.queue.at_the_nose() => (Act::Hang, None),
            Call::Boards(_) if !self.named => {
                if self.idle > SHOWS {
                    // How one hangs something up there, and where that leads.
                    let up = (self.idle / 4.2).fract() > 0.7;
                    let look = if up { NOSE + Vec3::Y * 6.0 } else { NOSE };
                    return (Act::HangUp(NOSE), Some(look));
                }
                // A knuckle on the empty bracket, again and again.
                let knock = 0.05 * (self.time * 5.0).sin().max(0.0);
                let k = (self.time / 5.0).fract();
                let look = facts.feet.map(|feet| feet + Vec3::Y * 1.5);
                if k < 0.62 {
                    (
                        Act::Point(NOSE + Vec3::X * -0.2 + Vec3::Z * knock),
                        Some(NOSE),
                    )
                } else if self.idle > HINTS {
                    // And where in here there is something that would fit.
                    (Act::Point(stage::BOARD), Some(stage::BOARD))
                } else {
                    (Act::Hang, look)
                }
            }
            Call::Boards(_) => (Act::Hang, Some(NOSE)),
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
                let door = Vec3::new(3.0, 1.3 + self.lift(), DOOR_Z);
                if self.aboard(facts.feet) {
                    // Whoever goes with it is seen off.
                    let up = (HOLDS + 2.0..HOLDS + 2.3).contains(&t);
                    let act = if up { Act::Tip(0.0) } else { Act::Hang };
                    (act, facts.feet.map(|feet| feet + Vec3::Y * 1.5))
                } else if self.ready() {
                    // All aboard.
                    (Act::Point(door), Some(door))
                } else {
                    (Act::Hang, Some(NOSE + Vec3::Y * (self.lift() + 1.2)))
                }
            }
        }
    }
}
