//! What the room answers to whoever tries things out, whatever they try and in whichever year: what
//! lies on the table of today comes along into 1936, a guest throws a ball onto the park for whoever
//! does not, and what is said depends on what one has in hand.

use relic::prelude::*;

use super::ground;
use super::loose::{BALL, SIZES, TREE_ITEM};
use super::loose::{BALL_R, BUCKET, CAN, COUNT, DUCK, REEL, WHEEL, homes};
use super::reel::Reel;
use super::scale::TABLE_TOP;
use super::state::{
    HOOK, POUR, RING, STEP_BALL, STEP_COLOUR, STEP_THREAD, STEP_TREE, Stage, Tram, Tree, WHEEL_AT,
};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::runtime::Place;
use crate::interact::spec::Pose3;
use crate::zones::guests::Act;

/// How high over the table its rules still hold.
pub(super) const CEILING: f32 = 2.1;
/// How far over its place something of today comes through into 1936, so that it falls.
const FALLS: f32 = 0.34;
/// How far a ball has to be rolled by the handwheel alone to have shown that it does.
const SHOWN: f32 = 0.12;
/// The guest by the stands, and the balls there: the seconds without progress until each is thrown.
const THROWER: usize = 1;
const THROWS: [(usize, f32); 2] = [(1, 28.0), (2, 58.0)];
/// Seconds until the ball is in the hands, until it leaves them, and until it is over the table.
const THROW: [f32; 3] = [0.9, 1.7, 2.7];
/// Where over the table the guest lets it fall.
const LANDS_AT: Vec3 = Vec3::new(-0.62, 1.30, 0.34);
/// Seconds of looking at something until it is said what it is about, and until the same is said again.
const LOOKS: f32 = 1.1;
const AGAIN: f32 = 24.0;

/// Seconds a cartwheel in the colour of today lies in 1936 until it is grey.
const PALES: f32 = 0.9;
const PALED: &str = "Its colour has run out. Now it looks just like the tiny reel";

const NOT_TODAY: &str = "Nothing falls outside today. In 1936 it would: put the goggles on";
const EMPTY_TODAY: &str =
    "The table rocks, and today nothing is out there to rock with it. In 1936 there is";
const NOTHING_ROLLS: &str = "The hills outside rock as well. A ball on the table would roll";
/// How long after it was let go something is still thrown, and not only rolling about.
const THROWN: f32 = 1.8;
/// Seconds the handwheel rests until it is said that the table stays as it is.
const RESTS: f32 = 0.6;
/// Seconds somebody has a thing in hand, or gets no further, until it is said plainly what it is for.
const PLAINLY: (f32, f32) = (18.0, 25.0);
const LEANS: &str = "The ball lies against the little tree. Tilt the table with the handwheel: that gives it a push";
const STAYS: &str = "The table stays as you leave it. Wound the other way, it tilts the other way";
const SHEETED: &str = "Under the sheet the park lies still. In 1936 nobody has covered it yet";

/// What was tried, and what is under way because of it.
#[derive(Clone, Debug)]
pub struct Lessons {
    /// By item: whether the player had it in hand, and where it lay before the table was rocked.
    touched: [bool; COUNT],
    from: [Vec3; COUNT],
    /// By item: ticks since it began to come through from today.
    brings: [Option<(u8, Pose3)>; COUNT],
    /// By item: whether it was said that nothing falls outside today.
    told: [bool; COUNT],
    /// The ball that is being thrown, for so many seconds, and how many there were.
    throw: Option<(usize, f32)>,
    throws: usize,
    /// Where the handwheel stood when it last counted as turned.
    wound: f32,
    /// Seconds the cartwheel has been lying about in the colour of today.
    bright: f32,
    /// By item: seconds since the player let go of it.
    since: [f32; COUNT],
    /// Seconds the player has had each thing in hand while nothing got any further.
    had: [f32; COUNT],
    /// Whether something lies against the little tree that only a push from the table would move.
    pub(super) leans: bool,
    /// Seconds since the handwheel last moved, and what has been said about it.
    still: f32,
    stays: bool,
    /// Seconds the sheet has been looked at, and until something may be said again.
    gaze: f32,
    pub(super) quiet: f32,
}

impl Default for Lessons {
    fn default() -> Self {
        Self {
            touched: [false; COUNT],
            from: homes().map(|home| home.position),
            brings: [None; COUNT],
            told: [false; COUNT],
            throw: None,
            throws: 0,
            wound: 0.0,
            bright: 0.0,
            since: [f32::INFINITY; COUNT],
            had: [0.0; COUNT],
            leans: false,
            still: 0.0,
            stays: false,
            gaze: 0.0,
            quiet: 0.0,
        }
    }
}

/// What holds the can and the jug: either place counts, the ring itself or anywhere over the table.
pub(super) fn hung(facts: &Facts<'_>, item: usize) -> bool {
    [HOOK, RING]
        .into_iter()
        .any(|at| facts.cradled.get(at).copied().flatten() == Some(item))
}

impl Stage {
    /// What lies on the table of today lies on that of 1936: it is the same table. It comes
    /// through a little over its place, and falls.
    pub(super) fn bring(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        for index in [BALL, DUCK, BUCKET] {
            let (Some(item), Some(tint)) = (facts.items.get(index), facts.tints.get(index)) else {
                continue;
            };
            if let Some((ticks, pose)) = self.lessons.brings[index] {
                self.lessons.brings[index] = match ticks {
                    0 => {
                        acts.drives.push((index, Drive::To(pose)));
                        Some((1, pose))
                    }
                    _ => {
                        acts.drives.push((index, Drive::Free(Vec3::ZERO)));
                        None
                    }
                };
                continue;
            }
            let elsewhere = matches!(item.place, Place::Elsewhen) && tint.year != facts.year;
            // What has kept its colour in 1936 stays there: today would only take it off again.
            let goes = facts.year == Year::Film || !tint.colour;
            let at = self.rocked.back(item.pose.position);
            if elsewhere && goes && over_table(at) {
                acts.drives.push((index, Drive::Away));
                let up = item.pose.position + Vec3::Y * if self.film { FALLS } else { 0.02 };
                self.lessons.brings[index] = Some((0, Pose3::new(up, item.pose.rotation)));
                self.lessons.touched[index] = true;
                self.lessons.since[index] = 0.0;
            }
        }
    }

    /// A cartwheel that was in today comes back in colour, and is no double of a grey reel any more.
    /// Laid down, it turns grey again.
    fn pale(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(item) = facts.items.get(WHEEL) else {
            return;
        };
        if let Some((ticks, pose)) = self.lessons.brings[WHEEL] {
            let (drive, next) = match ticks {
                0 => (Drive::To(pose), Some((1, pose))),
                _ => (Drive::Free(Vec3::ZERO), None),
            };
            acts.drives.push((WHEEL, drive));
            self.lessons.brings[WHEEL] = next;
            return;
        }
        let lies = self.film
            && self.reel == Reel::Tiny
            && facts.coloured(WHEEL)
            && matches!(item.place, Place::Loose(_));
        self.lessons.bright = if lies { self.lessons.bright + dt } else { 0.0 };
        if self.lessons.bright > PALES {
            self.lessons.bright = 0.0;
            acts.drives.push((WHEEL, Drive::Away));
            self.lessons.brings[WHEEL] = Some((0, item.pose));
            acts.toast = Some(PALED);
        }
    }

    /// Whether what lies at `at` on the table has come there by the player's doing: dropped, or
    /// rolled by the handwheel.
    pub(super) fn earned(&mut self, index: usize, at: Vec3) -> bool {
        if self.rocked.tilt.abs() < 0.004 {
            self.lessons.from[index] = at;
        }
        self.lessons.touched[index] || self.lessons.from[index].distance(at) > SHOWN
    }

    /// Answers what the player does that leads to nothing yet.
    pub(super) fn answer(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.lessons.quiet -= dt;
        let mut says = None;
        if acts.steps != 0 {
            self.lessons.had = [0.0; COUNT];
        }
        for index in 0..COUNT {
            self.lessons.since[index] += dt;
            if facts.holds(index) {
                self.lessons.had[index] += dt;
                self.lessons.since[index] = 0.0;
                self.lessons.touched[index] = true;
                self.lessons.told[index] = false;
            } else if !self.film
                && !facts.is_done(STEP_BALL)
                && !self.lessons.told[index]
                && self.lessons.touched[index]
                && self.bodies[index].is_some_and(|body| body.rests)
            {
                self.lessons.told[index] = true;
                says = Some(NOT_TODAY);
            }
        }
        let rolls =
            (self.bodies.iter().zip(&SIZES)).any(|(body, size)| body.is_some() && size.round);
        // Once, when the wheel is let go for the first time: the table does not come back by itself.
        self.lessons.still = if (self.rocked.tilt - self.leaning()).abs() > 0.002 {
            0.0
        } else {
            self.lessons.still + dt
        };
        let tilted = self.leaning().abs() > 0.01;
        if self.film && tilted && !self.lessons.stays && self.lessons.still > RESTS {
            self.lessons.stays = true;
            says = says.or(Some(STAYS));
        }
        if std::mem::take(&mut self.lessons.leans) && self.lessons.quiet <= 0.0 {
            says = says.or(Some(LEANS));
        }
        // By where it stands: a wheel that is wound by hand is not used once, but all the time.
        let turned = (self.wound - self.lessons.wound).abs() > 0.4;
        self.lessons.wound = if turned {
            self.wound
        } else {
            self.lessons.wound
        };
        if turned && self.lessons.quiet <= 0.0 {
            if !self.film && !facts.is_done(STEP_TREE) {
                says = says.or(Some(EMPTY_TODAY));
            } else if self.film && !rolls && self.tram_waits() {
                says = Some(NOTHING_ROLLS);
            }
        }
        let looks =
            !self.film && !facts.is_done(STEP_TREE) && facts.feet.is_some() && at_sheet(facts);
        self.lessons.gaze = if looks { self.lessons.gaze + dt } else { 0.0 };
        if self.lessons.gaze > LOOKS && self.lessons.quiet <= 0.0 {
            says = says.or(Some(SHEETED));
        }
        if says.is_some() && acts.toast.is_none() {
            (self.lessons.quiet, self.lessons.gaze) = (AGAIN, 0.0);
            acts.toast = says;
        }
        if !matches!(self.tree, Tree::Across(_))
            && (facts.items.get(TREE_ITEM)).is_some_and(|item| matches!(item.place, Place::Riding))
        {
            acts.drives.push((TREE_ITEM, Drive::Away));
        }
        acts.shut = self.shut();
        // Whoever comes with the can finds the ring free.
        if facts.holds(CAN) && hung(facts, super::loose::JUG) {
            let falls = Drive::Free(Vec3::new(-0.3, 0.0, 0.2));
            acts.drives.push((super::loose::JUG, falls));
        }
        self.pale(dt, facts, acts);
        acts.objective = self.says(facts);
    }

    /// Whether the player is behind what item `index` does now: they threw it, or they have the
    /// table tilted.
    pub(super) fn meant(&self, index: usize) -> bool {
        self.lessons.since[index] < THROWN || self.leaning().abs() > 0.006
    }

    /// Why there is no way out yet: what its picture wants, and where.
    pub(super) fn shut(&self) -> Option<&'static str> {
        if self.open() {
            None
        } else if !self.film {
            Some("Only a dark round today. In 1936 it is the picture of a way out")
        } else if !self.threaded() {
            Some("The picture of a way out, and it stands still. Its projector wants a reel")
        } else if self.pours < POUR {
            Some("The film of a way out. It is only as colourful as the park on the table")
        } else {
            Some("The colour is on its way here from the park on the table")
        }
    }

    fn tram_waits(&self) -> bool {
        matches!(self.tram, Tram::Stuck(_))
    }

    /// The objective, where it depends on what the player has and on what is under way.
    fn says(&self, facts: &Facts<'_>) -> Option<&'static str> {
        let film = self.film;
        let done = |step: usize| facts.is_done(step);
        let ball = (0..COUNT).any(|i| facts.holds(i) && SIZES[i].round);
        // First what there is to see, and only then what to do about it.
        let had = |i: usize| self.lessons.had[i] > PLAINLY.0 || facts.stuck > 2.0 * PLAINLY.1;
        let plainly = if ball {
            (0..COUNT).any(|i| SIZES[i].round && had(i))
        } else {
            facts.stuck > PLAINLY.1
        };
        if !done(STEP_BALL) {
            return match (film, ball, plainly) {
                (true, true, false) => {
                    Some("The park on the table and the one outside are the same park.")
                }
                (true, true, true) => Some(
                    "Let go of the ball over the park on the table, and look out of the window.",
                ),
                (true, false, _) => None,
                (false, true, false) => {
                    Some("A ball, and a park under a sheet. In 1936 nobody has covered it yet.")
                }
                (false, true, true) => Some(
                    "Take the ball along into 1936, and let it fall onto the park on the table.",
                ),
                (false, false, false) => Some(
                    "The park on the table lies under a sheet, and outside there is nothing at all.",
                ),
                (false, false, true) => Some(
                    "Take the ball along into 1936, where the park is not covered, and let it fall there.",
                ),
            };
        }
        if !done(STEP_TREE) {
            return match (film, ball) {
                (true, true) if plainly => {
                    Some("Put the ball down on the track by the little tree, or let it roll there.")
                }
                (true, true) => {
                    Some("What lies across the track on the table lies across the one outside.")
                }
                (false, _) => Some(
                    "The tram is stuck in 1936: a little tree lies across its track, on the table.",
                ),
                _ => None,
            };
        }
        if film && matches!(self.tram, Tram::Stuck(_) | Tram::Climbs(..)) {
            return Some("The tram is free. It climbs to the window, and it brings something.");
        }
        // It runs by itself from here, and nothing else is to be done.
        if !done(STEP_COLOUR) && (self.pours > 0.7 || hung(facts, CAN)) {
            return Some(if film || self.pours > 0.7 {
                "The colour runs over the park, and over everything outside."
            } else {
                "The can hangs over the table, but it only runs in 1936."
            });
        }
        self.in_hand(facts).or_else(|| self.left(facts)).or_else(|| {
            (done(STEP_COLOUR) && !self.threaded()).then_some(if self.reel == Reel::Tiny {
                "One picture on the wall is still grey. Its projector has no reel: there is one on the tiny cinema."
            } else {
                "One picture on the wall is still grey. Put the reel on the projector."
            })
        })
    }

    /// What the thing in hand is good for: a hint at first, and before long the whole of it.
    fn in_hand(&self, facts: &Facts<'_>) -> Option<&'static str> {
        let plainly = |i: usize| self.lessons.had[i] > PLAINLY.0;
        if facts.holds(WHEEL) && self.reel == Reel::Tiny {
            return Some(match (self.film, facts.coloured(WHEEL)) {
                (false, _) => {
                    "Take the cartwheel along into 1936. The tiny reel on the park there looks just like it."
                }
                (true, false) if plainly(WHEEL) => {
                    "Hold the cartwheel up to the tiny reel, on the roof of the tiny cinema."
                }
                (true, false) => {
                    "Only a cartwheel. But something on the tiny cinema looks just like it."
                }
                (true, true) => {
                    "The tiny reel is grey, and the cartwheel is in colour. Put it down, and the colour runs out of it."
                }
            });
        }
        if facts.holds(CAN) && !facts.is_done(STEP_COLOUR) {
            return Some(match (self.film, plainly(CAN)) {
                (true, false) => {
                    "The can is full of colour, and the park on the table has none. Nor has the one outside."
                }
                (true, true) => {
                    "Pour the can over the park on the table, and look out of the window."
                }
                (false, _) => {
                    "Take the can along into 1936, and pour it over the park on the table."
                }
            });
        }
        (facts.holds(REEL) && !facts.is_done(STEP_THREAD)).then(|| {
            if plainly(REEL) {
                "A real reel. Put it on the projector."
            } else {
                "As big as the cartwheel, and a real reel. The projector has none."
            }
        })
    }

    /// Where the thing is that is wanted next, if it was left behind in today.
    fn left(&self, facts: &Facts<'_>) -> Option<&'static str> {
        let today = |index: usize| {
            facts
                .tints
                .get(index)
                .is_some_and(|tint| tint.year == Year::Today)
                && (facts.items.get(index))
                    .is_some_and(|item| matches!(item.place, Place::Loose(_) | Place::Elsewhen))
        };
        let film = self.film;
        if self.reel == Reel::Tiny && today(WHEEL) {
            return Some(if film {
                "The cartwheel was left behind in the loft of today."
            } else {
                "The cartwheel lies here today. Take it back along into 1936."
            });
        }
        if self.reel == Reel::Loose && today(REEL) {
            return film.then_some("The reel was left behind in the loft of today.");
        }
        if self.threaded() && !facts.is_done(STEP_COLOUR) && today(CAN) {
            return Some(if film {
                "The can of colour was left behind in the loft of today."
            } else {
                "The can of colour stands here today. Take it back along into 1936."
            });
        }
        None
    }

    /// The guest by the stands takes a ball down and throws it onto the park for whoever has not.
    pub(super) fn throw(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let homes = homes();
        if self.lessons.throw.is_none()
            && !facts.is_done(STEP_BALL)
            && !(0..COUNT).any(|index| facts.holds(index))
            && let Some(&(ball, after)) = THROWS.get(self.lessons.throws)
            && facts.stuck > after
        {
            self.lessons.throws += 1;
            let there = self.items[ball];
            let rests = there.0.position.distance(homes[ball].position) < 0.3;
            if there.1 && rests && !facts.holds(ball) {
                self.lessons.throw = Some((ball, 0.0));
            }
        }
        let Some((ball, t)) = self.lessons.throw else {
            return;
        };
        let now = t + dt;
        let guest = &mut self.guests[THROWER];
        let from = homes[ball];
        let held = guest.head() + Vec3::new(0.42, -0.42, 0.10);
        let k = |a: f32, b: f32| ((now - a) / (b - a)).clamp(0.0, 1.0);
        let at = if now < THROW[1] {
            let k = k(0.0, THROW[0]);
            let k = k * k * (3.0 - 2.0 * k);
            from.position.lerp(held, k) + Vec3::Y * (0.12 * (k * std::f32::consts::PI).sin())
        } else {
            // It slows down on its way, and comes to a halt over the table.
            let k = k(THROW[1], THROW[2]);
            let far = 1.0 - (1.0 - k) * (1.0 - k);
            held.lerp(LANDS_AT, far) + Vec3::Y * (0.45 * (k * std::f32::consts::PI).sin())
        };
        guest.act(if now < THROW[1] + 0.15 {
            Act::Offer(at - Vec3::Y * BALL_R)
        } else {
            Act::Point(LANDS_AT.with_y(TABLE_TOP + 0.1))
        });
        if t < THROW[1] && now >= THROW[1] {
            acts.cue("ball-thrown", held, 0.6);
        }
        if now >= THROW[2] {
            self.lessons.throw = None;
            acts.drives.push((ball, Drive::Free(Vec3::ZERO)));
            return;
        }
        self.lessons.throw = Some((ball, now));
        let turn = Quat::from_rotation_z(-2.2 * (now - THROW[1]).max(0.0)) * from.rotation;
        acts.drives.push((ball, Drive::To(Pose3::new(at, turn))));
    }

    /// Whether that guest has their hands full.
    pub(super) fn throws(&self, guest: usize) -> bool {
        guest == THROWER && self.lessons.throw.is_some()
    }
}

/// Whether a place on the level table is where its own rules hold.
pub(super) fn over_table(at: Vec3) -> bool {
    ground::over(at) && at.y > TABLE_TOP - 0.1 && at.y < CEILING
}

/// Whether the player stands at the table and looks at the sheet.
fn at_sheet(facts: &Facts<'_>) -> bool {
    let down = facts.look.y;
    if down > -0.15 {
        return false;
    }
    let far = (TABLE_TOP + 0.22 - facts.eye.y) / down;
    let at = facts.eye + facts.look * far;
    // Whoever aims at the handwheel does not mean what lies behind it.
    let wheel = WHEEL_AT - facts.eye;
    let past = wheel.distance(facts.look * wheel.dot(facts.look)) > 0.3;
    far < 3.4 && past && ground::over(at) && at.x < 0.6
}
