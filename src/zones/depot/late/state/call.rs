//! How the late tram goes: the gate, the conductor who shows the player in, the car that comes off its rails
//! with whoever is in it, and what the rest of the game is told of all that.

use relic::prelude::*;

use super::super::super::{TRACKS, TRAM_Z, tram};
use super::super::queue::{self, DOOR_Z, DOORS};
use super::super::{loose, open_ground, steps};
use super::*;

/// How close to the open ground somebody still stands on what is about to tear, in metres.
const CLOSE: f32 = 0.5;

/// Whether somebody at `feet` stands on the ground that track `track` comes out of, or within `close` of it.
pub fn on_track(track: usize, feet: Vec3, close: f32) -> bool {
    let [first, nose, below] = open_ground();
    let near = |(from, to): (Vec3, Vec3), close: f32| {
        let (from, to) = (from - Vec3::splat(close), to + Vec3::splat(close));
        feet.x > from.x && feet.x < to.x && feet.z > from.z && feet.z < to.z && feet.y < 0.5
    };
    // Under the car one is no further in the way than it is wide: beside it is its door.
    if track == 0 {
        near(first, close)
    } else {
        near(nose, close) || near(below, close.min(0.2))
    }
}

/// Whether somebody at `feet` stands where the steps come down.
pub(super) fn under_step(feet: Vec3) -> bool {
    let near = |(from, to): (Vec3, Vec3)| {
        let off = (feet - feet.clamp(from, to)).with_y(0.0).length();
        off < crate::player::RADIUS + 0.04 && feet.y < 0.6
    };
    steps::solids().into_iter().any(near)
}

/// How far somebody at `feet` is from the nearer door, along the car.
fn beside_a_door(feet: Vec3) -> f32 {
    DOORS.into_iter().map(|z| (feet.z - z).abs()).fold(f32::MAX, f32::min)
}

/// Whether somebody at `feet` is on a step of the car, neither in nor out.
fn on_step(feet: Vec3) -> bool {
    let edge = TRACKS[1] - tram::HALF_WID;
    (edge - 0.62..edge + 0.05).contains(&feet.x) && beside_a_door(feet) < 0.8
}

/// Whether the gates can shut behind somebody at `feet`, who is in the car.
fn clear_of_the_gate(feet: Vec3) -> bool {
    let inside = TRACKS[1] - tram::HALF_WID + crate::player::RADIUS;
    feet.x > inside || beside_a_door(feet) > 0.9
}

impl Night {
    /// Whether somebody at `feet` is in the car.
    pub fn aboard(&self, feet: Option<Vec3>) -> bool {
        feet.is_some_and(|feet| {
            let at = feet - self.moved();
            (at.x - TRACKS[1]).abs() < tram::HALF_WID
                && (at.z - TRAM_Z).abs() < tram::HALF_LEN
                && at.y > queue::FLOOR - 0.3
        })
    }

    /// Whether somebody at `feet` is on the way to the door, `dt` seconds later.
    fn coming(&mut self, dt: f32, feet: Option<Vec3>) -> bool {
        let doors = DOORS.map(|z| Vec3::new(TRACKS[1] - tram::HALF_WID, 0.0, z));
        let far = |feet: Vec3| doors.map(|door| (feet - door).with_y(0.0).length());
        let off = feet.map_or(f32::MAX, |feet| far(feet).into_iter().fold(f32::MAX, f32::min));
        let (nearest, since) = &mut self.comes;
        *since += dt;
        if off < *nearest - 0.05 {
            (*nearest, *since) = (off, 0.0);
        }
        off < COMES && *since < 0.8
    }

    /// Opens the gate when nobody misses anything, and lets the car rise when all of it is done.
    pub(super) fn advance(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        // A moment for the last of them to be seen with it on.
        let worn = |head: &Head| matches!(head, Head::Worn(t) if *t > 1.4);
        let coming = matches!(self.call, Call::Invites(_)) && self.coming(dt, facts.feet);
        let aboard = self.aboard(facts.feet);
        let door = Vec3::new(TRACKS[1] - tram::HALF_WID, 1.3 + LIFT, DOOR_Z);
        match &mut self.call {
            Call::Waits => {
                if self.heads.iter().all(worn) {
                    self.call = Call::Boards(0.0);
                    self.queue.board();
                    self.ball = Ball::default();
                    self.further();
                    acts.cue("depot-gate", Vec3::new(2.1, 1.3, DOOR_Z), 0.9);
                    acts.cue("depot-bell", NOSE, 0.7);
                }
            }
            Call::Boards(t) => {
                *t += dt;
                if *t > 1.5 {
                    self.queue.walk_to_the_nose();
                }
                if self.named && self.queue.aboard() {
                    self.call = Call::Invites(0.0);
                    self.further();
                    acts.cue("depot-bell", NOSE, 0.5);
                }
            }
            Call::Invites(t) => {
                *t += dt;
                // Nobody is hurried off the step; whoever stays on it all the same goes up on it.
                let patient = *t < PATIENT && (coming || facts.feet.is_some_and(on_step));
                if *t > AFTER_YOU && !patient {
                    self.call = Call::Rises(0.0);
                    acts.cue("depot-lifts", NOSE, 0.8);
                }
            }
            Call::Rises(t) => {
                let was = *t;
                *t += dt;
                let now = *t;
                if was < 1.2 && now >= 1.2 {
                    acts.cue("depot-rails", Vec3::new(-3.2, 0.4, -12.0), 0.8);
                }
                if was < FLOATS && now >= FLOATS {
                    for ball in BALLS.into_iter().filter(|ball| !facts.holds(*ball)) {
                        acts.drives
                            .push((ball, Drive::Free(Vec3::new(0.02, 0.26, -0.05))));
                    }
                }
                if now >= FLOATS {
                    for ball in BALLS {
                        acts.fall(ball, super::super::HANGS);
                    }
                }
                // Its step comes down, but not round anybody's legs.
                if now > STEPS
                    && (self.steps > steps::DOWN
                        || self.steps < steps::PEEPS
                        || !facts.feet.is_some_and(under_step))
                {
                    let was = self.steps;
                    self.steps += dt;
                    if was < steps::DOWN && self.steps >= steps::DOWN {
                        acts.cue("depot-gate", Vec3::new(2.1, 1.3, DOOR_Z), 0.5);
                    }
                }
                if was < SEEN && now >= SEEN {
                    acts.cue("depot-bell", NOSE, 0.9);
                }
                // Whoever is outside sees him from either end, and he shows them the door that is nearer.
                if now > STEPS - WALKS {
                    self.queue.stand_between();
                }
                // Whoever is in is driven off, without having to do anything. The conductor gets in last, and out
                // again after somebody who does: nobody is left behind.
                let ready = self.steps > steps::DOWN;
                self.queue.let_in(ready && aboard && now > SEEN - GETS_IN);
                let shuts = facts.feet.is_some_and(clear_of_the_gate);
                if ready && aboard && shuts && now > SEEN && self.queue.all_in() {
                    self.call = Call::Goes {
                        gone: 0.0,
                        risen: now,
                    };
                    acts.cue("depot-gate", door, 0.8);
                    self.further();
                    return;
                }
                for (track, tears) in self.tears.iter_mut().enumerate() {
                    // It does not come up through somebody: it waits until they have gone.
                    let clear = !facts.feet.is_some_and(|feet| on_track(track, feet, CLOSE));
                    if *tears > 0.0 || clear {
                        *tears += dt;
                    }
                }
            }
            Call::Goes { gone, risen } => {
                let was = *gone;
                (*gone, *risen) = (was + dt, *risen + dt);
                let now = *gone;
                for tears in &mut self.tears {
                    *tears += dt;
                }
                let passes = |at: f32| was < at && now >= at;
                let car = queue::car(LIFT) - Vec3::Z * leave::far(now - leave::STARTS);
                if leave::RINGS.into_iter().any(passes) {
                    acts.cue("depot-bell", car, 0.9);
                }
                if passes(leave::STARTS) {
                    acts.cue("depot-lifts", car, 0.9);
                }
                if passes(leave::STARTS + 1.4) {
                    acts.note("late-breath", Vec3::new(-3.2, 0.4, -12.0), 0.4, 0.5);
                }
            }
        }
        if matches!(self.call, Call::Invites(_)) || self.up() {
            // Now it stays where it is.
            let mut at = super::super::board::hung(self.end, 0.0);
            at.position += self.moved();
            if facts.items.get(SKY).is_some_and(|state| !state.is_held()) {
                acts.drives.push((SKY, Drive::To(at)));
            }
        }
    }

    /// In another year they go on getting in: whoever fetches the board finds most of them in their seats.
    pub(super) fn board_on(&mut self, dt: f32) {
        if let Call::Boards(t) = &mut self.call {
            *t += dt;
            if *t > 1.5 {
                self.queue.walk_to_the_nose();
            }
            self.queue.step(dt, 0.0, None, 0.0, 0.0);
        }
    }

    /// How many things have been put right here, one after the other, for whoever counts them.
    fn told(&self) -> u8 {
        let worn = self
            .heads
            .iter()
            .filter(|head| matches!(head, Head::Worn(_)))
            .count() as u8;
        match worn {
            3 if self.named => 4,
            worn => worn,
        }
    }

    /// What the rest of the game is told.
    pub(super) fn tell(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        let summer = facts.year == Year::Then;
        acts.together = false;
        acts.told = Some(self.told());
        acts.flag(flags::LATE, true);
        acts.flag(flags::SUMMER, summer);
        acts.flag(flags::TODAY, facts.year == Year::Today);
        acts.flag(flags::SET, facts.year == Year::Film);
        let rises = self.up();
        let risen = summer && rises;
        acts.flag(flags::RISEN, risen);
        acts.flag(flags::PLAYS, summer && self.music.plays());
        let open = summer && self.gate() > 0.9;
        acts.barrier(GATE, open);
        acts.barrier(FAR_GATE, open);
        for wall in SUMMER_WALLS {
            acts.barrier(wall, !summer);
        }
        let film = facts.year == Year::Film;
        acts.barrier(SHELF_WALL, false);
        for pit in PLANKS {
            acts.barrier(pit, false);
        }
        for wall in FILM_WALLS {
            acts.barrier(wall, !film);
        }
        acts.flag(flags::SHED, !film);
        for leaf in LEAVES..OPEN_GROUND[0] {
            acts.barrier(leaf, summer);
        }
        // Whoever is in the car goes up with it.
        acts.deck(STANDS as u32, false);
        for deck in CAR.into_iter().chain([STANDS]) {
            acts.decks[deck] = if summer { self.moved() } else { Vec3::ZERO };
        }
        // And whoever is in when it goes stays in.
        let goes = summer && matches!(self.call, Call::Goes { .. });
        acts.decks[SHUT_GATE] = if goes { self.moved() } else { Vec3::ZERO };
        acts.deck(SHUT_GATE as u32, !goes);
        acts.barrier(DOORWAY, goes);
        acts.departs =
            (goes && self.drives() > 0.0).then(|| leave::departs(self.drives(), self.moved()));
        // What hangs in the air is not in the way, and does not come back where somebody stands.
        let loose = risen && self.risen() > loose::LOOSE;
        let down = Vec3::NEG_Y * loose::BURIED;
        for (deck, there, stands) in [
            (AIR[0], !loose, Vec3::ZERO),
            (AIR[1], summer && !loose, -down),
        ] {
            if !there {
                acts.decks[deck] = stands + down;
            } else if acts.decks[deck] != stands && loose::clear(facts.feet) {
                acts.decks[deck] = stands;
            }
        }
        for (track, ground) in OPEN_GROUND.into_iter().enumerate() {
            acts.barrier(ground, !(risen && self.tears[track.min(1)] > 0.0));
        }
        for tread in STAIRS..STAIRS + steps::ALL as u32 {
            acts.barrier(tread, !(risen && self.ready()));
        }
        // In another year one can stand where in this one there is no floor any more.
        let over = |feet: Vec3| (0..2).any(|k| self.tears[k] > 0.0 && on_track(k, feet, 0.3));
        let there = !summer && rises && facts.feet.is_some_and(over);
        // Nor where in the other year something stands.
        let within = |solids: &[(Vec3, Vec3)]| {
            facts.feet.is_some_and(|feet| {
                solids.iter().any(|(from, to)| {
                    let near = feet.clamp(*from, *to);
                    feet.y < to.y
                        && (feet - near).with_y(0.0).length() < crate::player::RADIUS + 0.03
                })
            })
        };
        let stands = (!summer && within(&super::super::booth::solids()))
            || (facts.year != Year::Film && within(&super::super::stage::solids()));
        acts.refuses = if summer && self.lift() > 0.05 && self.aboard(facts.feet) {
            Some("In any other year there is nothing under you here")
        } else if there {
            Some("In August 1988 there is no floor here any more")
        } else if !summer && self.steps > 0.0 && rises && facts.feet.is_some_and(under_step) {
            Some("In August 1988 the steps of the late tram hang here")
        } else {
            stands.then_some("Something else stood here then")
        };
        // It weighs nothing, and settles a little below where it was hung.
        let near = |at: &Vec3| {
            let off = *at - super::super::home(SKY);
            off.with_y(0.0).length() < 0.15 && off.y.abs() < 0.7
        };
        let board = facts.items.get(SKY).filter(|state| state.lies() || self.kept);
        self.strung = board.map(|state| state.pose.position).filter(near);
        acts.flag(flags::HANGS, film && self.strung.is_some());
        // Only what is his is aimed at the lifeguard: he bats back anything else, and is no toy.
        // And only from where he catches it.
        let his = matches!(self.heads[1], Head::Missing) && facts.holds(SHADES) && self.in_reach(1, facts.eye);
        acts.early = u32::from(!summer || !his) << HIGH_CHAIR;
        // The radio is out of reach once it hangs in the air.
        acts.absent_toys = match (summer, loose) {
            (false, _) => u32::MAX,
            (true, true) => 1 << BOOMBOX,
            (true, false) => 0,
        };
        // Nor does a second press do anything while the booth takes its pictures.
        if self.booth != Booth::Dark {
            acts.absent_toys |= 1 << BOOTH;
        }
        // It leaves with whoever is in it, and by itself.
        acts.way = Some(false);
        acts.shut = Some(match self.call {
            _ if !summer => "The late tram ran in August 1988",
            Call::Waits => "Somebody is not complete yet",
            Call::Boards(_) if self.named => "Not everybody is in yet",
            Call::Boards(_) => "It does not know where to go",
            Call::Invites(_) => "It is about to leave the ground",
            Call::Rises(_) | Call::Goes { .. } => "Stay in. It leaves by itself",
        });
        self.remarks(facts, acts);
        let (objective, hints) = self.words(facts);
        (acts.objective, acts.hints) = (Some(objective), Some(hints));
    }
}
