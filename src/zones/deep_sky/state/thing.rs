//! What lies about in the Deep Sky, the stars first of all. A star that has the sea in it goes home to her by
//! itself when it is let go of at night; any other sails back to where it lay. The other things go on falling as
//! they did in the world they were last taken hold of in, and what gets lost comes back.

use relic::prelude::*;

use super::super::plan::{
    self, BED, CAUGHT, CLOUD, DRAWS, FALLS, FUNNEL, FUNNEL_RADIUS, GLOWS, STREAK, SURFACE,
};
use super::hull::Hull;
use super::show::ease;
use super::way::Way;
use super::{FALLING, STARS, home, lies};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts};
use crate::interact::spec::Pose3;

/// How heavily things rise that are of the sea, and fall that are of the air, in the air and in the
/// water.
const RISES: f32 = 0.2;
const FALLS_BY: f32 = 0.42;
const SINKS: f32 = 0.12;
/// How fast water takes the speed out of them, per second.
const DRAG: f32 = 1.3;
/// Seconds between one falling star and the next.
pub const SOON: f32 = 2.5;
/// How fast it sinks in the sea, a fifth of a swimmer's speed, and how much of that is left right before
/// somebody who comes for it, from how near on.
pub const DRIFTS: f32 = 0.5;
const SHY: (f32, f32) = (0.35, 5.0);
/// From how near a star in its flight can be snatched.
const SNATCHED: f32 = 5.0;
/// Seconds a star goes its own wrong way before it sails back, and what else is lost takes to come back.
const SHOWS: f32 = 1.1;
const COMES_BACK: f32 = 2.6;
/// Seconds from one note to the next with which the star that sinks says where it is, and how high over the
/// bed it comes to rest.
const RINGS: f32 = 3.0;
const RESTS: f32 = 0.9;

/// What a thing is at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// The star is still hers, for whoever has just come: in its hole for as many seconds as this is less
    /// than nothing, and from there on its way to where it is found.
    Leaves(f32),
    /// Where it belongs.
    Home,
    /// The falling star by night, since so many seconds, or due in as many: down the sky into the net, there
    /// for a while, and on down ([`plan::streak`]).
    Falls(f32),
    /// The falling star in the sea, and seconds until it rings again.
    Sinks(f32),
    /// In a hand.
    Held,
    /// Let go, and a star for how many seconds.
    Loose(f32),
    /// A star on its way home to her, into a place that is kept for it.
    Goes { hole: usize, way: Way, t: f32 },
    /// In a hole, for good.
    Shines(usize),
    /// Lost, and on its way back to where it lay.
    Returns { way: Way, t: f32 },
}

/// Why a star does not go home that was let go of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Wrong {
    /// In the sea, where she sleeps.
    Asleep,
    /// It has never been in the sea.
    Heavy,
}

/// One thing.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub at: At,
    /// Whether it was last taken hold of in the sea; of a star, whether it was in the sea in a hand.
    pub wet: bool,
    /// Where it is and how fast it goes.
    pub pose: Pose3,
    pub velocity: Vec3,
    /// The hole it is held out to in the sea.
    pub knocks: Option<usize>,
    /// How often it was let go of in vain, and why, in the tick that happens.
    pub losses: u8,
    pub wrong: Option<Wrong>,
}

/// How far round the hole in the beach the sand slides, and how fast it takes a thing along.
const SLIDES: f32 = 2.4;
const SLIDE_SPEED: f32 = 1.1;

/// What a thing has to know of the rest.
#[derive(Clone, Copy, Debug)]
pub struct Around {
    /// This is the sea, and whether it has just become so or ceased to be.
    pub wet: bool,
    pub crossed: bool,
    /// Her, and whether she hangs still: only then she takes a star, and nothing goes through her.
    pub hull: Hull,
    pub hangs: bool,
    /// Which holes are taken.
    pub filled: [bool; STARS],
    /// Seconds since the room was new.
    pub time: f32,
}

impl Around {
    /// The open place on her that is nearest to `at`.
    pub fn nearest(&self, at: Vec3) -> Option<usize> {
        let far = |hole: &usize| self.hull.place(plan::hole(*hole).0).distance(at);
        (0..STARS)
            .filter(|hole| !self.filled[*hole])
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }
}

/// Where a thing is when somebody comes for the first time: the stars are still hers.
fn starts(index: usize) -> Vec3 {
    match plan::LEAVES.get(index) {
        Some(leaves) => plan::ROOST.place(plan::hole(leaves.hole).0),
        None => home(index),
    }
}

impl Thing {
    pub fn new(index: usize) -> Self {
        Self {
            at: match plan::LEAVES.get(index) {
                Some(leaves) => At::Leaves(-leaves.after),
                None => At::Home,
            },
            wet: false,
            pose: Pose3::new(starts(index), lies(index)),
            velocity: Vec3::ZERO,
            knocks: None,
            losses: 0,
            wrong: None,
        }
    }

    /// Where it is found, once it has left her.
    pub fn left(&mut self, index: usize) {
        self.pose.position = home(index);
        self.at = if index == FALLING {
            At::Falls(-SOON)
        } else {
            At::Home
        };
    }

    /// Whether it lies where it fell when it left her.
    pub fn untouched(&self) -> bool {
        self.at == At::Home
    }

    /// Whether it is on its way from her.
    pub fn leaves(&self) -> bool {
        matches!(self.at, At::Leaves(_))
    }

    /// Whether it is on its way home to her.
    pub fn goes(&self) -> bool {
        matches!(self.at, At::Goes { .. })
    }

    /// The way it is on, and how much of it is behind it.
    pub fn way(&self) -> Option<(Way, f32)> {
        match self.at {
            At::Goes { way, t, .. } | At::Returns { way, t } => Some((way, ease(t))),
            _ => None,
        }
    }

    /// Whether a hand could take it here and now.
    pub fn waits(&self) -> bool {
        match self.at {
            At::Home | At::Sinks(_) => true,
            At::Falls(_) => self.netted(),
            _ => false,
        }
    }

    /// Whether it lies in the net.
    pub fn netted(&self) -> bool {
        matches!(self.at, At::Falls(t) if (STREAK..STREAK + GLOWS).contains(&t))
    }

    /// Whether there is anything of it to be seen: the falling star is not always there.
    pub fn seen(&self, wet: bool) -> bool {
        match self.at {
            At::Falls(t) => !wet && (0.0..FALLS).contains(&t),
            _ => true,
        }
    }

    /// How far past the falling star is, in seconds since it could be seen first; from one time to the
    /// next, so that what it leaves behind can fade.
    pub fn passed(&self) -> Option<f32> {
        match self.at {
            At::Falls(t) if t >= 0.0 => Some(t),
            _ => None,
        }
    }

    /// Whether it is in a hole.
    pub fn shines(&self) -> bool {
        matches!(self.at, At::Shines(_))
    }

    /// The hole that `star` has not left yet.
    pub fn still(&self, star: usize) -> Option<usize> {
        match self.at {
            At::Leaves(t) if t < 0.0 => Some(plan::LEAVES[star.min(STARS - 1)].hole),
            _ => None,
        }
    }

    /// The hole it is in or on its way into.
    pub fn hole(&self) -> Option<usize> {
        match self.at {
            At::Shines(hole) | At::Goes { hole, .. } => Some(hole),
            _ => None,
        }
    }

    /// Puts it in `hole` for good.
    pub fn shine(&mut self, hole: usize) {
        self.at = At::Shines(hole);
    }

    /// Moves on by `dt` seconds. `index` is which it is.
    pub fn step(
        &mut self,
        dt: f32,
        index: usize,
        facts: &Facts<'_>,
        acts: &mut Acts,
        around: &Around,
    ) {
        let Some(item) = facts.items.get(index) else {
            return;
        };
        self.wrong = None;
        if item.is_held() {
            if self.at != At::Held {
                self.at = At::Held;
                self.wet = around.wet;
                let name = if self.wet { "sky-take-wet" } else { "sky-take" };
                acts.cue(name, item.pose.position, 0.7);
            }
            if index < STARS && around.wet && !self.wet {
                // The sea gets into it, also in a hand.
                self.wet = true;
                acts.cue("sky-take-wet", item.pose.position, 0.7);
            }
            acts.fall(index, self.weight(around.wet));
            (self.pose, self.velocity) = (item.pose, Vec3::ZERO);
            // In the sea they are shut, and say so to whoever holds a star out to them.
            if around.wet && around.hangs && index < STARS {
                let at = item.pose.position;
                self.knocks = (0..STARS).find(|hole| {
                    let near = around.hull.place(plan::hole(*hole).0).distance(at) < DRAWS;
                    near && !around.filled[*hole]
                });
            }
            return;
        }
        let was = self.at;
        // What the sea has, the night has too, and the other way round.
        let elsewhere = item.gone() || around.crossed;
        let bring = |acts: &mut Acts, pose: Pose3, velocity: Option<Vec3>| {
            if elsewhere {
                acts.drives.push((index, Drive::Away));
                acts.drives.push((index, Drive::To(pose)));
            }
            if let Some(velocity) = velocity {
                acts.drives.push((index, Drive::Free(velocity)));
            }
        };
        match self.at {
            At::Leaves(t) => {
                // It waits for somebody who sees it.
                let t = if facts.feet.is_some() { t + dt } else { t };
                let Some(leaves) = plan::LEAVES.get(index) else {
                    self.left(index);
                    return;
                };
                let to = if index == FALLING {
                    plan::streak(0.0)
                } else {
                    home(index)
                };
                let at = plan::leaving(index, to, t / leaves.takes);
                if (t - dt..t).contains(&0.0) {
                    acts.cue("sky-falls", at, 1.0);
                }
                if !around.wet && (at.y < CLOUD) != (self.pose.position.y < CLOUD) {
                    acts.cue("sky-caught", at, 0.5);
                }
                self.velocity = if t > 0.0 {
                    (at - self.pose.position) / dt.max(1e-4)
                } else {
                    Vec3::ZERO
                };
                self.pose = Pose3::new(at, lies(index));
                self.at = At::Leaves(t);
                if t < leaves.takes {
                    bring(acts, self.pose, None);
                    acts.drives.push((index, Drive::To(self.pose)));
                    return;
                }
                self.left(index);
                self.velocity = Vec3::ZERO;
                if index != FALLING {
                    acts.cue("sky-back", to, 0.8);
                    acts.drives.push((index, Drive::To(self.pose)));
                    acts.drives.push((index, Drive::Free(Vec3::ZERO)));
                    return;
                }
                if !around.wet {
                    // It falls at once, before the eyes of whoever saw it go up.
                    self.at = At::Falls(0.0);
                }
                acts.drives.push((index, Drive::Away));
            }
            At::Home => {
                if index < STARS {
                    // It hangs where it is until a hand takes it, and turns.
                    let turns = Quat::from_rotation_y(around.time * 0.35);
                    self.pose = Pose3::new(home(index), turns * lies(index));
                    if elsewhere {
                        acts.drives.push((index, Drive::Away));
                    }
                    acts.drives.push((index, Drive::Offer(self.pose)));
                    return;
                }
                // It may have been kicked about.
                self.pose = item.pose;
                if self.is_lost(around.wet) {
                    self.sails(index, around);
                } else if elsewhere {
                    bring(acts, self.pose, Some(Vec3::ZERO));
                }
            }
            At::Held if index < STARS => {
                self.pose = item.pose;
                self.lets_go(item.went, around);
                // Up or down: one hears which way it falls before one sees it.
                let name = if self.wet { "sky-rises" } else { "sky-falls" };
                acts.cue(name, self.pose.position, 1.0);
                if self.goes() {
                    acts.cue("sky-drawn", self.pose.position, 0.9);
                    acts.drives.push((index, Drive::To(self.pose)));
                } else {
                    acts.fall(index, self.weight(around.wet));
                }
            }
            At::Held | At::Loose(_) => {
                let gone = if let At::Loose(t) = was { t + dt } else { 0.0 };
                self.at = At::Loose(gone);
                if !item.gone() {
                    let moved = (item.pose.position - self.pose.position) / dt.max(1e-4);
                    // In the tick it was let go it has only just left the hand.
                    if was != At::Held && moved.length() < 40.0 {
                        self.velocity = moved;
                    }
                    self.pose = item.pose;
                }
                acts.fall(index, self.weight(around.wet));
                if index < STARS {
                    self.strays(dt, index, gone, acts, around);
                } else {
                    self.flies(dt, index, acts, around, was == At::Held);
                }
                if matches!(self.at, At::Loose(_)) && elsewhere {
                    bring(acts, self.pose, Some(self.velocity));
                }
            }
            At::Falls(t) => {
                if around.wet {
                    // It is slow there, and by the net, unless one has just seen it somewhere near that.
                    let seen = (0.0..FALLS).contains(&t) && plan::streak(t).distance(CAUGHT) < 9.0;
                    let at = if seen { plan::streak(t) } else { CAUGHT };
                    self.at = At::Sinks(0.6);
                    self.pose = Pose3::new(at, Quat::IDENTITY);
                    self.velocity = Vec3::ZERO;
                    acts.cue("sky-caught", at, 0.8);
                    acts.drives.push((index, Drive::Offer(self.pose)));
                    return;
                }
                let next = t + dt;
                // It takes a breath to come, and is there when that is loudest.
                if (t..next).contains(&(STREAK - 1.1)) {
                    acts.cue("sky-streak", CAUGHT, 0.9);
                }
                if (t..next).contains(&STREAK) {
                    acts.cue("sky-back", CAUGHT, 0.7);
                }
                if (t..next).contains(&(STREAK + GLOWS)) {
                    acts.cue("sky-falls", CAUGHT, 0.8);
                }
                self.at = At::Falls(if next >= FALLS { -SOON } else { next });
                if !(0.0..FALLS).contains(&next) {
                    acts.drives.push((index, Drive::Away));
                    return;
                }
                self.pose.position = plan::streak(next);
                self.pose.rotation = Quat::from_rotation_y(next * 0.8);
                // Out of the net it can be taken, and out of the air by whoever is quick.
                if self.netted() || self.pose.position.distance(CAUGHT) < SNATCHED {
                    acts.drives.push((index, Drive::Offer(self.pose)));
                } else {
                    bring(acts, self.pose, None);
                    acts.drives.push((index, Drive::To(self.pose)));
                }
            }
            At::Sinks(rings) => {
                if !around.wet {
                    // By night it lies in the net again.
                    self.rests(index, false);
                    acts.drives.push((index, Drive::Offer(self.pose)));
                    return;
                }
                // One hears where it is.
                self.at = At::Sinks(if rings > dt {
                    rings - dt
                } else {
                    acts.cue("sky-tink", self.pose.position, 0.7);
                    RINGS
                });
                let high = self.pose.position.y;
                let sways = Vec3::X * (high * 0.9).sin();
                // On the bed it lies and waits.
                let sinks = ((high - BED - RESTS) * 1.5).clamp(0.0, 1.0);
                let near = facts.eye.distance(self.pose.position) / SHY.1;
                let waits = SHY.0 + (1.0 - SHY.0) * near.clamp(0.0, 1.0);
                self.velocity = (Vec3::NEG_Y + sways * 0.3) * (DRIFTS * sinks * waits);
                self.pose.position += self.velocity * dt;
                self.pose.rotation = Quat::from_rotation_y(around.time * 0.35);
                acts.drives.push((index, Drive::Offer(self.pose)));
            }
            At::Goes { hole, way, t } => {
                let t = t + dt / way.takes();
                self.moves(&way, t, dt);
                self.at = if t >= 1.0 {
                    acts.cue("sky-lit", way.to, 1.0);
                    At::Shines(hole)
                } else {
                    At::Goes { hole, way, t }
                };
                bring(acts, self.pose, None);
                acts.drives.push((index, Drive::To(self.pose)));
            }
            At::Shines(hole) => {
                // She takes it along: it is drawn with her, wherever she goes.
                self.pose.position = around.hull.place(plan::hole(hole).0);
                if !item.gone() {
                    acts.drives.push((index, Drive::Away));
                }
            }
            At::Returns { way, t } => {
                let takes = if index < STARS {
                    way.takes()
                } else {
                    COMES_BACK
                };
                let t = t + dt / takes;
                self.moves(&way, t, dt);
                // It turns once on its way, and comes down as it lay.
                let turns = Quat::from_rotation_y((1.0 - ease(t)) * 5.0);
                self.pose.rotation = turns * lies(index);
                if t < 1.0 {
                    self.at = At::Returns { way, t };
                    bring(acts, self.pose, None);
                    acts.drives.push((index, Drive::To(self.pose)));
                    return;
                }
                self.rests(index, around.wet);
                acts.cue("sky-back", way.to, 0.8);
                acts.falls.push((index, None));
                if index < STARS {
                    acts.drives.push((index, Drive::Offer(self.pose)));
                } else {
                    acts.drives.push((index, Drive::To(self.pose)));
                    acts.drives.push((index, Drive::Free(Vec3::ZERO)));
                }
            }
        }
    }

    /// A star that has just left a hand at `speed`: with the sea in it, and at night, it goes home to the
    /// open place that is nearest, from wherever that was.
    pub fn lets_go(&mut self, speed: Vec3, around: &Around) {
        let from = self.pose.position;
        self.velocity = speed;
        self.wrong = match (around.wet, self.wet) {
            (true, _) => Some(Wrong::Asleep),
            (false, false) => Some(Wrong::Heavy),
            (false, true) => None,
        };
        let place = around
            .nearest(from)
            .filter(|_| self.wrong.is_none() && around.hangs);
        self.at = match place {
            Some(hole) => {
                let (own, out) = plan::hole(hole);
                let (to, out) = (around.hull.place(own), around.hull.berth.turn * out);
                let way = Way::round(from, speed, to, out, &around.hull);
                At::Goes { hole, way, t: 0.0 }
            }
            None => At::Loose(0.0),
        };
    }

    /// Puts it `t` of the way along `way`.
    fn moves(&mut self, way: &Way, t: f32, dt: f32) {
        let at = way.at(ease(t));
        self.velocity = (at - self.pose.position) / dt.max(1e-4);
        self.pose.position = at;
    }

    /// Back where it is found.
    fn rests(&mut self, index: usize, wet: bool) {
        self.pose = Pose3::new(home(index), lies(index));
        self.velocity = Vec3::ZERO;
        self.at = match (index, wet) {
            (FALLING, true) => At::Sinks(RINGS),
            (FALLING, false) => At::Falls(STREAK),
            _ => At::Home,
        };
    }

    /// Sets out for where it is found.
    fn sails(&mut self, index: usize, around: &Around) {
        let (from, to) = (self.pose.position, home(index));
        let way = if index < STARS {
            Way::round(from, self.velocity, to, Vec3::Y, &around.hull)
        } else {
            Way::over(from, to)
        };
        self.at = At::Returns { way, t: 0.0 };
    }

    /// One tick of a star that does not go home: for a moment one sees which way it wants to go, and then it
    /// sails back.
    fn strays(&mut self, dt: f32, index: usize, gone: f32, acts: &mut Acts, around: &Around) {
        if around.wet {
            self.velocity *= (-DRAG * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        }
        if gone > SHOWS || self.is_lost(around.wet) {
            acts.cue("sky-lost", self.pose.position, 0.6);
            self.losses = self.losses.saturating_add(1);
            self.sails(index, around);
        }
    }

    /// How it falls.
    fn weight(&self, wet: bool) -> Fall {
        match (self.wet, wet) {
            (true, _) => Fall::up(RISES),
            (false, false) => Fall::down(FALLS_BY),
            (false, true) => Fall::down(SINKS),
        }
    }

    /// One tick of anything else on its own in the air or the water: off her skin, down with the sand, or away.
    fn flies(&mut self, dt: f32, index: usize, acts: &mut Acts, around: &Around, first: bool) {
        let at = self.pose.position;
        let off = (at - FUNNEL).with_y(0.0);
        let sand = !around.wet && (FUNNEL.y - 9.0..FUNNEL.y + 0.7).contains(&at.y);
        if !first && sand && off.length() < SLIDES {
            // The sand of the beach runs into its hole and takes along what lies on it; in there a
            // thing falls down the middle.
            let to = if off.length() < FUNNEL_RADIUS * 0.6 {
                -off * 2.0
            } else {
                -off.normalize_or_zero() * SLIDE_SPEED
            };
            let wish = Vec3::new(to.x, self.velocity.y, to.z);
            self.velocity = wish + (self.velocity - wish) * (-7.0 * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        } else if around.hangs
            && let Some((deep, out)) = around.hull.against(at, 0.18)
        {
            let into = self.velocity.dot(out);
            if into < 0.0 || deep > 0.3 {
                if into < -1.2 {
                    acts.cue("sky-tink", at, 0.6);
                }
                self.velocity += out * ((-into).max(0.0) * 1.35 + deep.min(1.0) * 2.0);
                acts.drives.push((index, Drive::Free(self.velocity)));
            }
        } else if around.wet && self.velocity.length() > 0.05 {
            self.velocity *= (-DRAG * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        }
        if self.is_lost(around.wet) {
            acts.cue("sky-lost", at, 0.6);
            self.sails(index, around);
        }
    }

    /// Whether nobody can fetch it from where it is.
    fn is_lost(&self, wet: bool) -> bool {
        let at = self.pose.position;
        let off = (at - plan::MIDDLE).with_y(0.0).length();
        let deep = if wet { BED - 0.2 } else { CLOUD - 0.6 };
        at.y < deep || at.y > SURFACE - 0.5 || off > plan::EDGE + 6.0
    }
}
