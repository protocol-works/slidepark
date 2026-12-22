//! What the machine does besides the puzzle: the things to play with, and the guests who watch.

use relic::prelude::*;

use super::*;
use crate::zones::pier::paint::{HATTED, ON_HAT, Splash};
use crate::zones::pier::plan::{BALL, PUDDLE, RAFT, WIND};

/// How far over water a plywood fish feels it: it has no weight, and has to jump.
const LEAP: f32 = 1.35;

/// How high somebody bounces a ball that is not there, and how long that takes it.
const BOUNCES: (f32, f32) = (0.92, 1.05);

/// Where the ball would be that is bounced where the one of today lies.
fn missed(time: f32) -> Vec3 {
    let k = (time / BOUNCES.1).fract();
    BALL + Vec3::Y * (BOUNCES.0 * 4.0 * k * (1.0 - k))
}

/// Seconds the man at the hook takes to throw what he does not have, and the waves he throws it at.
const MIMES: f32 = 3.6;
const WAVES: Vec3 = Vec3::new(-4.9, -0.2, 9.6);

/// Where the guests stand, and which way they look when there is nothing to look at.
pub const GUESTS: [(Vec3, f32); 3] = [
    (Vec3::new(-4.0, 0.0, 13.0), -0.7),
    (Vec3::new(-2.28, 0.0, 1.55), 0.0),
    (Vec3::new(-2.2, 0.0, 3.15), -2.85),
];

impl Pier {
    /// The things to play with.
    pub(super) fn play(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let turns = facts.toys.get(DRUM).map_or(self.cranked, ToyState::turns);
        let turned = (turns - self.cranked) * std::f32::consts::FRAC_PI_2;
        self.cranked = turns;
        let hat = self.wind.hat;
        if self.wind.step(dt, turned) {
            acts.cue("pier-wind", WIND, 1.0);
        }
        if hat == Hat::On && self.wind.hat != hat {
            acts.cue("pier-hat-flies", self.guests[2].head(), 0.7);
        }
        let shaken = facts.used == Some(THUNDER);
        self.thunder.step(dt, shaken);
        if shaken {
            acts.cue("pier-thunder", SHEET, 1.0);
        }
        let (sea, level) = (self.sea, self.tide.level);
        let wet = |at: Vec3| match sea {
            Sea::Real(front) if front > from_tower(at.x, at.z) => true,
            Sea::Flood(..) if level > FLOOR + 0.4 => true,
            _ => false,
        };
        self.splash.1 = (self.splash.1 + dt).min(60.0);
        for (index, fish) in self.fish.iter_mut().enumerate() {
            let item = FISH[index];
            let Some(state) = facts.items.get(item) else {
                continue;
            };
            let at = state.pose.position;
            let loose = matches!(state.place, Place::Loose(_)) && facts.year == Year::Film;
            let over = at.x.abs() < HALL && at.z < EDGE && at.z > CLOTH;
            if *fish == Fish::Flat && loose && over && wet(at) && at.y < level + LEAP {
                *fish = Fish::Diving(at, 0.0);
                acts.cue("pier-fish", at, 0.8);
            }
            let dives = matches!(fish, Fish::Diving(..));
            fish.step(dt, matches!(sea, Sea::Real(front) if front > 12.0));
            if let Some((at, yaw, nose)) = fish.pose(index, self.tide.level) {
                // Out of the water and into it again.
                let lands = fish.breaks(index, dt);
                if lands || dives && matches!(fish, Fish::Swimming(..)) {
                    self.splash = (at.with_y(self.tide.level.max(PUDDLE)), 0.0);
                }
                // It keeps its colour in the air.
                if fish.leaps(index) {
                    acts.leaks.push(Leak::new(at, 0.55));
                }
                if lands {
                    acts.cue("pier-fish-leaps", at, 0.4);
                }
                let wag = 0.16 * (self.time * 7.0 + index as f32).sin();
                let pose = Pose3::new(
                    at,
                    Quat::from_rotation_y(yaw + wag) * Quat::from_rotation_x(nose),
                );
                acts.drives.push((item, Drive::To(pose)));
            }
        }
    }

    /// What the guests do about it.
    pub(super) fn mind(&mut self, dt: f32, facts: &Facts<'_>, need: Need) {
        // Of the ball they can do nothing until the light is on the moon.
        let early = matches!(need, Need::Water(_) | Need::Light(..));
        let (next, today) = self.points_at(need, facts);
        let looks = match need {
            Need::Moon(_) if self.lamp != Lamp::Resting => self.aim,
            Need::Tide(true) | Need::Sky { held: true, .. } => self.moon,
            _ => next,
        };
        let shock = matches!(self.sea, Sea::Flood(_, t) if t < SHOCK);
        let throws = self.throws();
        let boat = self
            .hails()
            .then(|| self.ferry.deck(self.tide.level) + Vec3::Y * 0.4);
        // The tide lifts them, and they mind their hats.
        let stands = [0, 1, 2].map(|index| self.raft(index).0 + Vec3::Y * RAFT.1);
        let ball = missed(self.time);
        let thrower = self.guests[GENTLEMAN].head();
        for (index, guest) in self.guests.iter_mut().enumerate() {
            let (_, yaw) = GUESTS[index];
            guest.stand_at(stands[index], yaw);
            guest.hop(shock && index != GENTLEMAN);
            if let (true, Sea::Flood(at, _)) = (shock, self.sea) {
                // It is water, and nobody has seen it coming.
                guest.watch(Some(at));
                guest.act([Act::Wave, Act::Point(at), Act::ClapHigh][index]);
                guest.step(dt);
                continue;
            }
            // What he has in his hand comes first, and then the boat: it has only just come.
            let busy = throws.filter(|_| index == GENTLEMAN).or_else(|| {
                let act = [Act::Point, |_| Act::Wave, Act::Point][index];
                boat.map(|at| (at, act(at)))
            });
            if let Some((at, act)) = busy {
                guest.watch(Some(at));
                guest.act(act);
                guest.step(dt);
                continue;
            }
            // By the place of the beach ball, with empty hands.
            let brings = facts.holds(LIFEBUOY) || facts.holds(BEACH_BALL);
            let plays = index == 2 && early && !brings;
            let plate = index == GENTLEMAN && (early || matches!(need, Need::Moon(_)));
            guest.watch(Some(match (plate, plays) {
                (true, _) if index == GENTLEMAN => MOON,
                (_, true) => ball,
                _ => looks,
            }));
            let act = if index == 2 && brings {
                // That is not for him, but for the one behind him.
                guest.watch(Some(thrower));
                Act::Point(thrower)
            } else if plays {
                // The hand goes down with it, and waits for it higher up.
                Act::Point(ball.with_y(ball.y.max(0.75) + 0.12))
            } else if plate {
                // Held up against the moon, moved away, and again.
                let turn = (self.time * 0.16).fract();
                let off = if turn < 0.62 {
                    Vec3::ZERO
                } else {
                    Vec3::new(5.0, -4.0, 0.0)
                };
                Act::Point(MOON + off)
            } else {
                match shows(need, facts, index, next, today) {
                    Act::Peer => Act::Peer,
                    // Nothing is to be put in his hand: he shows how one throws, and where to.
                    _ if index == 0 && matches!(need, Need::Water(_)) => {
                        let k = (self.time / MIMES).fract();
                        let back = (guest.head() - WAVES).with_y(0.0).normalize_or(Vec3::Z);
                        match k {
                            k if k < 0.36 => Act::Point(guest.head() + back * 0.7 + Vec3::Y * 1.0),
                            k if k < 0.78 => Act::Point(WAVES),
                            _ => Act::Rest,
                        }
                    }
                    act => act,
                }
            };
            if index == 0 && matches!(need, Need::Water(_)) {
                guest.watch(Some(WAVES));
            }
            guest.act(act);
            guest.step(dt);
        }
    }

    /// Lets somebody splash about with the paint.
    pub(super) fn splash_paint(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        // Today there is a wave on top of it.
        let used = facts.used == Some(PAINT) && facts.year == Year::Film;
        match self.paint.step(dt, used) {
            Some(Splash::Leaves) => {
                self.paint.side = self.side();
                acts.cue("pier-paint", self.pot(), 0.8);
            }
            Some(Splash::Lands(ON_HAT)) => {
                self.guests[HATTED].tip();
                acts.cue("pier-paint-lands", self.guests[HATTED].head(), 0.7);
            }
            Some(Splash::Lands(_)) => acts.cue("pier-paint-lands", self.pot(), 0.7),
            None => {}
        }
    }
}

/// What guest `index`, who has nothing else to do, shows the player: `next` is where to go, and `today`
/// whether that is to be found there.
fn shows(need: Need, facts: &Facts<'_>, index: usize, next: Vec3, today: bool) -> Act {
    let grey = matches!(
        need,
        Need::Water(Colour::Lost | Colour::Spent) | Need::Light(Colour::Lost | Colour::Spent, _)
    );
    // Whoever has what it takes in hand is left alone for a while.
    let ready = matches!(
        need,
        Need::Water(Colour::Held)
            | Need::Moon(Double::Ready)
            | Need::Tide(true)
            | Need::Sky { held: true, .. }
    );
    // Seconds until they point, and until they show how one takes goggles off.
    let (begins, peers) = if matches!(need, Need::Water(_)) {
        (25.0, 50.0)
    } else if ready {
        (16.0, 40.0)
    } else {
        (6.0, 20.0)
    };
    if facts.stuck < begins || need == Need::Nothing {
        Act::Rest
    } else if index == 0 && facts.year == Year::Film && (grey || today) && facts.stuck > peers {
        // Take them off.
        Act::Peer
    } else if index == 0 && facts.stuck > 60.0 {
        match need {
            // Both gloves round it: something as round as that.
            Need::Moon(Double::Ready) => Act::Raise(MOON),
            _ => Act::Offer(next),
        }
    } else {
        Act::Point(next)
    }
}
