//! How the guests receive whoever comes: what they look at, what they show with their gloves, and
//! when they lift their hats.

use relic::prelude::*;

use super::*;
use crate::zones::guests::Act;

/// Those who point at a reel that lies about: whoever sits in front of the stage, and the one who has
/// no seat.
const SHOWS: [usize; 4] = [0, 1, 2, READER];
/// Those who point at the bare wall as soon as somebody has a door for it: the one who stands next to
/// it, and those in front of the stage.
const WALL: [usize; 5] = [0, 1, 2, READER, 5 + 1];
/// Whoever sits next to where the ball lies, and shows that to somebody who has just arrived: seconds of taking off
/// what they have not got, and of pointing to the place.
const TEACHER: usize = 1;
const TEACHES: (f32, f32) = (6.8, 3.4);

impl House {
    /// What everybody looks at: what matters next.
    pub(super) fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        let place = |index: usize| facts.items.get(index).map(|item| item.pose.position);
        let ball = place(BALL);
        if self.found {
            return DOOR;
        }
        if self.is_new() {
            return SCREEN;
        }
        if self.wants_reel() {
            return (place(REEL).filter(|_| !facts.holds(REEL))).unwrap_or(TRAY);
        }
        if self.reels == 1 && self.loaded == 1 {
            return if self.swapped { HOOK } else { SCREEN };
        }
        if self.reels == 2 {
            let ball = ball.unwrap_or(DOOR);
            return (self.pass.overhead(self.time, ball))
                .map_or(DOOR, |over| if facts.holds(BALL) { ball } else { over });
        }
        if facts.is_done(STEP_SHUTTER) {
            DOOR
        } else if let Some(ball) = ball.filter(|_| facts.warm(SPOT_BAGS)) {
            ball
        } else {
            BAGS
        }
    }

    /// Moves everybody on by `dt`.
    pub(super) fn receive(&mut self, dt: f32, facts: &Facts<'_>) {
        let matter = self.matter(facts);
        let (reels, time, pass, shown) = (self.reels, self.time, self.pass, self.leaflet);
        let teaching = self.is_teaching();
        let (swapped, bare) = (self.swapped, self.reels == 1 && self.hang == Hang::Bare);
        self.manners -= dt;
        let ball = facts.items.get(BALL).map(|ball| ball.pose.position);
        // Whoever is nearest to somebody with a grey ball, and in front of them if they can be.
        let drained = facts
            .feet
            .filter(|_| facts.holds(BALL) && !facts.coloured(BALL));
        let asks_for_goggles = drained.and_then(|feet| {
            let far = |guest: &Manner| {
                let way = (guest.head() - facts.eye).with_y(0.0);
                let seen = facts.look.dot(way.normalize_or(Vec3::Z));
                guest.head().distance(feet) + 2.5 * (0.6 - seen).max(0.0)
            };
            (self.guests.iter().enumerate())
                .filter(|(index, _)| cast::since(*index) <= reels)
                .min_by(|a, b| far(a.1).total_cmp(&far(b.1)))
                .map(|(index, _)| index)
        });
        let brings = facts.feet.filter(|_| facts.holds(REEL));
        // Where the reel lies that the player came with, for as long as they have not got it.
        let lies = self.feed == Feed::Loose && !facts.holds(REEL);
        let lies = (facts.items.get(REEL).filter(|_| lies)).map(|reel| reel.pose.position);
        let paper = PROGRAMMES.into_iter().any(|index| facts.holds(index));
        let (handed, holder) = (self.lost.handed(), self.lost.holder());
        let over = pass.overhead(time, ball.unwrap_or(DOOR));
        let turned_to = self.meets.greets().filter(|_| self.manners <= 0.0);
        if let Some(who) = turned_to.and_then(|who| who.checked_sub(GUESTS)) {
            self.gala.greets = Some(who);
            self.manners = POLITE;
        }
        let offers = facts.holds(FLOWER) && matches!(self.gala.night, Night::Bowed(..));
        let asked = self.meets.greets().filter(|_| offers);
        self.gala.asked = asked.and_then(|who| who.checked_sub(GUESTS));
        for (index, guest) in self.guests.iter_mut().enumerate() {
            if cast::since(index) > reels {
                continue;
            }
            if cast::on_their_feet(index) {
                let (at, yaw) = cast::stands(index, reels, pass.parted());
                guest.stand_at(at, yaw);
            }
            if reels > 2 && self.gala.night.runs() {
                premiere::attend(guest, &self.gala.tonight(matter, facts.eye));
                if asked == Some(index) {
                    premiere::nods(guest);
                }
                guest.step(dt);
                continue;
            }
            guest.watch(Some(matter));
            // Whoever is under it has a hand up.
            let reached = over.filter(|over| {
                let apart = (*over - guest.head()).with_y(0.0).length();
                cast::on_their_feet(index) && apart < 0.85
            });
            let near = ball.is_some_and(|at| at.distance(guest.head()) < 1.7);
            let greets = near && facts.coloured(BALL);
            let reaches =
                (self.feed.handed().or(handed)).and_then(|relay| relay.reaches(index, guest));
            let asked = premiere::asks(guest, brings, reaches);
            // Whoever has just come has empty hands, and nobody here can say it.
            let teaches = index == TEACHER && teaching;
            if index == TEACHER {
                guest.rise(teaches);
            }
            if index == READER {
                guest.turn_round(true);
                guest.rise(matches!(shown, Leaflet::Shown(_)));
            }
            if teaches {
                let (takes_off, points) = TEACHES;
                if time.rem_euclid(takes_off + points) < takes_off {
                    guest.watch(Some(facts.eye));
                    guest.act(Act::Peer);
                } else {
                    guest.watch(Some(BALL_LIES));
                    guest.act(Act::Point(BALL_LIES));
                }
            } else if asks_for_goggles == Some(index) {
                // The ball has lost its colour, and they know where there is more: they show it.
                guest.watch(Some(facts.eye));
                guest.act(Act::Peer);
            } else if self.feed == Feed::Kept(index) {
                guest.watch(Some(facts.eye));
                guest.act(Act::Offer(facts.eye - Vec3::Y * 0.4));
            } else if holder == Some(index) {
                // This is not theirs, and they look up to see whose it is.
                guest.watch(Some(facts.eye));
                guest.act(Act::Raise(guest.head() + Vec3::Y * 0.27));
            } else if let Some(at) = lies.filter(|_| SHOWS.contains(&index)) {
                guest.act(Act::Point(at));
            } else if self.manners <= 0.0 && greets {
                guest.tip();
                self.manners = POLITE;
            } else if index == READER && matches!(shown, Leaflet::Shown(_)) {
                // Up, round, and out with it: whoever has seen the door on the screen is to see this.
                guest.watch(Some(facts.eye));
                guest.act(Act::Offer(facts.eye));
            } else if paper && !swapped && index == READER {
                // From the paper to the picture: it is the same door.
                guest.act(Act::Point(SCREEN));
            } else if swapped && bare && WALL.contains(&index) {
                // From the stage one sees those in front of it, and they know where a door goes.
                guest.act(Act::Point(HOOK));
            } else if asked != Act::Rest {
                guest.act(asked);
            } else if turned_to == Some(index) {
                guest.watch(Some(facts.eye));
                guest.tip();
                self.manners = POLITE;
            } else if index == NEAREST && pass == Pass::Waiting && facts.holds(BALL) {
                // Empty gloves, held out to whoever has something to throw.
                guest.act(Act::Offer(facts.feet.unwrap_or(BAGS)));
            } else if let Some(over) = reached {
                guest.act(Act::Point(over));
            } else if facts.stuck > PATIENCE && index == 0 && matches!(reels, 0 | 3) {
                guest.act(Act::Point(matter));
            } else {
                guest.act(Act::Rest);
            }
            guest.step(dt);
        }
    }
}
