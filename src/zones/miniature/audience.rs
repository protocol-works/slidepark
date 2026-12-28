//! The guests in the loft: they look at what matters next, point at it when nothing happens for a
//! while, and in the end the room itself shows how it goes.

use relic::prelude::*;

use super::ground;
use super::loose::{BALL, CAN, REEL, WHEEL};
use super::projector::SPINDLE;
use super::reel::Reel;
use super::scale::outside;
use super::state::{
    MOUTH, PATIENCE, POURS_AT, SHOWS, STEP_BALL, STEP_COLOUR, STEP_REEL, STEP_THREAD, STEP_TREE,
    Stage, TREE, Tram, WHEEL_AT,
};
use crate::interact::film::{Acts, Facts};
use crate::zones::guests::Act;

impl Stage {
    /// What everybody looks at: what matters next.
    fn matter(&self, facts: &Facts<'_>) -> Vec3 {
        let at = |index: usize| self.items[index].0.position;
        if !facts.is_done(STEP_BALL) {
            // Whatever anybody has to throw belongs there.
            POURS_AT
        } else if !facts.is_done(STEP_TREE) {
            // From what is in the way to what may help, and back.
            if (self.time * 0.16).fract() < 0.6 {
                self.rocked.place(ground::on(TREE))
            } else {
                WHEEL_AT
            }
        } else if matches!(self.tram, Tram::Stuck(_) | Tram::Climbs(..)) {
            self.ride(0).position
        } else if !facts.is_done(STEP_REEL) {
            if facts.holds(WHEEL) {
                self.rocked.place(super::booth::reel_at())
            } else {
                at(WHEEL)
            }
        } else if !facts.is_done(STEP_THREAD) {
            if facts.holds(REEL) { SPINDLE } else { at(REEL) }
        } else if !facts.is_done(STEP_COLOUR) {
            // From the can to where it belongs, and back.
            if facts.holds(CAN) || (self.time * 0.2).fract() > 0.6 {
                POURS_AT + Vec3::Y * 0.7
            } else {
                at(CAN)
            }
        } else if matches!(self.reel, Reel::Leaves(_)) {
            at(REEL)
        } else {
            MOUTH
        }
    }

    /// One tick of the audience.
    pub(super) fn receive(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let matter = self.matter(facts);
        self.throw(dt, facts, acts);
        let busy = self.throws(1);
        self.manners -= dt;
        let ball = self.items[BALL].0.position;
        let nearest = (0..self.guests.len())
            .min_by(|a, b| {
                let far = |i: usize| self.guests[i].head().distance(matter);
                far(*a).total_cmp(&far(*b))
            })
            .unwrap_or(0);
        for (index, guest) in self.guests.iter_mut().enumerate() {
            guest.watch(Some(matter));
            let thrower = index == 1 && busy;
            let greets = facts.coloured(BALL) && ball.distance(guest.head()) < 1.7;
            if thrower {
                // Their hands are full.
            } else if self.manners <= 0.0 && greets {
                guest.tip();
                self.manners = 7.0;
            } else if facts.stuck > PATIENCE && index == nearest {
                guest.act(Act::Point(matter));
            } else {
                guest.act(Act::Rest);
            }
            guest.step(dt);
        }
        // After a while the room shows how it goes, now and then, and stops again.
        let shown = facts.stuck - SHOWS;
        if shown > 0.0 && shown.rem_euclid(9.0) < dt {
            if !facts.is_done(STEP_BALL) {
                self.kick(
                    ground::on(Vec2::new(ground::VALLEY_X, ground::VALLEY_Z)),
                    0.5,
                );
                self.shake.y += 0.8;
                acts.cue("giant-thud", outside(POURS_AT), 0.4);
            } else if !facts.is_done(STEP_TREE) {
                // The table gives a start, and settles again.
                self.rocked.tilt += 0.014;
                acts.cue("wheel-rattles", WHEEL_AT, 0.6);
            } else if !facts.is_done(STEP_COLOUR) && facts.is_done(STEP_THREAD) {
                self.sides.drips.fall(POURS_AT + Vec3::Y * 0.5);
            }
        }
    }
}
