//! What lies about in the Deep Sky, the stars first of all: it goes on falling as things did in the
//! world it was last taken hold of in, and what gets lost comes back.

use relic::prelude::*;

use super::super::plan::{
    self, BED, BELLY, CLOUD, DRAWS, EDGE, EYE, FUNNEL, FUNNEL_RADIUS, MIDDLE, STREAK, SURFACE,
};
use super::hull::Hull;
use super::show::ease;
use super::{FALLING, STARS, home, lies};
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts};
use crate::interact::spec::Pose3;

/// How heavily things rise that are of the sea, and fall that are of the air, in the air and in the
/// water.
const RISES: f32 = 0.2;
const FALLS: f32 = 0.42;
const SINKS: f32 = 0.12;
/// How fast water takes the speed out of them, per second.
const DRAG: f32 = 1.3;
/// Seconds from one falling star to the next, and to the first in the night.
const EVERY: f32 = 6.0;
pub const SOON: f32 = 2.5;
/// How fast it sinks in the sea.
const DRIFTS: f32 = 0.75;
/// Seconds a star takes to go into a hole, and what is lost to come back.
const GOES_IN: f32 = 1.1;
const COMES_BACK: f32 = 2.6;
/// Seconds a star goes on for that was let go of and gets to no place of hers, until it is lost: in the
/// sea it would take a minute to the top.
const GOES_ON: f32 = 11.0;
/// Seconds from one note to the next with which the star that was caught says where it is, and how high
/// over the bed it comes to rest.
const RINGS: f32 = 3.0;
const RESTS: f32 = 0.9;
/// From how near somebody knows that it was slow, and is no longer.
const SEEN: f32 = 12.0;
/// How far from the middle of the hole in the beach, and how high over it, a star that rises is taken down
/// with the sand all the same, and how fast.
const WELL: (f32, f32) = (FUNNEL_RADIUS + 0.45, 2.1);
const WELL_SPEED: f32 = 2.2;

/// What a thing is at.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum At {
    /// The star is still hers, for whoever has just come: in its hole for as many seconds as this is less
    /// than nothing, and from there on its way to where it is found.
    Leaves(f32),
    /// Where it belongs.
    Home,
    /// The falling star: on its way down the sky since so many seconds, or due in as many.
    Falls(f32),
    /// The falling star in the sea, and seconds until it rings again.
    Sinks(f32),
    /// In a hand.
    Held,
    /// Let go, and for how many seconds it has been going somewhere since.
    Loose(f32),
    /// On its way into a hole.
    Drawn { hole: usize, from: Vec3, t: f32 },
    /// In a hole, for good.
    Shines(usize),
    /// Lost, and on its way home.
    Returns { from: Vec3, t: f32 },
}

/// One thing.
#[derive(Clone, Copy, Debug)]
pub struct Thing {
    pub at: At,
    /// Whether it was last taken hold of in the sea.
    pub wet: bool,
    /// Where it is and how fast it goes.
    pub pose: Pose3,
    pub velocity: Vec3,
    /// The hole it has just come to from the wrong side.
    pub knocks: Option<usize>,
    /// How often it was let go and lost.
    pub losses: u8,
    /// Where it waits instead of where it started, since it was lost.
    pub waits: Option<Vec3>,
    /// Whether it was in the sea a moment ago and has gone back up to where it falls from.
    pub slipped: bool,
}

/// How far round the hole in the beach the sand slides, and how fast it takes a thing along.
const SLIDES: f32 = 2.4;
const SLIDE_SPEED: f32 = 1.1;

/// The funnel under her belly: how wide it is, how far down it reaches, and how fast it draws in.
const FUNNELS: (f32, f32, f32) = (4.5, 9.0, 1.6);

/// How far from her eye a star that comes towards it feels it, and how fast it is drawn on then.
const FEELS: (f32, f32) = (7.5, 4.2);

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
            waits: None,
            slipped: false,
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
        self.at == At::Home && self.waits.is_none()
    }

    /// Whether it is on its way from her.
    pub fn leaves(&self) -> bool {
        matches!(self.at, At::Leaves(_))
    }

    /// Whether there is anything of it to be seen: the falling star is a streak by night, and nothing
    /// in the sea until it is caught.
    pub fn seen(&self, wet: bool) -> bool {
        match self.at {
            At::Falls(t) => !wet && (0.0..STREAK).contains(&t),
            _ => true,
        }
    }

    /// How far past the falling star is, in seconds since it could be seen first; from one time to the
    /// next, so that what it leaves behind can fade.
    pub fn passed(&self) -> Option<f32> {
        match self.at {
            At::Falls(t) if t >= 0.0 => Some(t),
            At::Falls(t) if t >= STREAK - EVERY => Some(t + EVERY),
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
            At::Shines(hole) | At::Drawn { hole, .. } => Some(hole),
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
        if item.is_held() {
            if self.at != At::Held {
                self.at = At::Held;
                self.wet = around.wet;
                let name = if self.wet { "sky-take-wet" } else { "sky-take" };
                acts.cue(name, item.pose.position, 0.7);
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
        self.slipped = false;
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
                    // It hangs where it is until a hand takes it: nothing else moves it.
                    let at = self.waits.unwrap_or_else(|| home(index));
                    self.pose = Pose3::new(at, lies(index));
                    if elsewhere {
                        acts.drives.push((index, Drive::Away));
                    }
                    acts.drives.push((index, Drive::Offer(self.pose)));
                    return;
                }
                // It may have been kicked about.
                self.pose = item.pose;
                if self.is_lost(around.wet) {
                    self.at = At::Returns {
                        from: self.pose.position,
                        t: 0.0,
                    };
                } else if elsewhere {
                    bring(acts, self.pose, Some(Vec3::ZERO));
                }
            }
            At::Held | At::Loose(_) => {
                let gone = if let At::Loose(t) = was { t } else { 0.0 };
                let moves = index < STARS && self.velocity.length() > 0.2;
                self.at = At::Loose(if moves { gone + dt } else { gone });
                if !item.gone() {
                    let moved = (item.pose.position - self.pose.position) / dt.max(1e-4);
                    // In the tick it was let go it has only just left the hand.
                    if was != At::Held && moved.length() < 40.0 {
                        self.velocity = moved;
                    }
                    self.pose = item.pose;
                }
                acts.fall(index, self.weight(around.wet));
                if was == At::Held && index < STARS {
                    self.waits = Some(plan::waits_at(index, self.pose.position));
                    // Up or down: one hears which way it falls before one sees it.
                    let name = if self.wet { "sky-rises" } else { "sky-falls" };
                    acts.cue(name, self.pose.position, 1.0);
                }
                self.flies(dt, index, acts, around, was == At::Held);
                if matches!(self.at, At::Loose(_)) && elsewhere {
                    bring(acts, self.pose, Some(self.velocity));
                }
            }
            At::Falls(t) => {
                let t = t + dt;
                if around.wet {
                    let caught = around.crossed && (0.35..STREAK - 0.1).contains(&t);
                    if caught {
                        self.at = At::Sinks(0.6);
                        // Where one can swim to, wherever the sea came upon it.
                        let off = plan::streak(t) - MIDDLE;
                        let near = off.with_y(0.0).clamp_length_max(EDGE - 4.0);
                        let at = MIDDLE + near + Vec3::Y * off.y;
                        self.pose = Pose3::new(at, Quat::IDENTITY);
                        self.velocity = plan::streak_way() * 5.0;
                        acts.cue("sky-caught", self.pose.position, 0.8);
                        bring(acts, self.pose, Some(self.velocity));
                    } else {
                        self.at = At::Falls(-SOON);
                        acts.drives.push((index, Drive::Away));
                    }
                } else if (0.0..STREAK).contains(&t) {
                    // It takes a breath to come, and is nearest when that is loudest.
                    if (t - dt..t).contains(&(plan::NEAREST - 0.7)) {
                        acts.cue("sky-streak", plan::streak(plan::NEAREST), 0.9);
                    }
                    self.at = At::Falls(t);
                    self.pose.position = plan::streak(t);
                    acts.drives.push((index, Drive::Away));
                    acts.drives.push((index, Drive::To(self.pose)));
                } else {
                    self.at = At::Falls(if t >= STREAK { STREAK - EVERY } else { t });
                    acts.drives.push((index, Drive::Away));
                }
            }
            At::Sinks(rings) => {
                if !around.wet {
                    self.at = At::Falls(-SOON);
                    // Often somebody has caught it without having seen it: they are not told.
                    self.slipped = facts.eye.distance(self.pose.position) < SEEN;
                    acts.drives.push((index, Drive::Away));
                    return;
                }
                self.pose = item.pose;
                // One hears where it is.
                self.at = At::Sinks(if rings > dt {
                    rings - dt
                } else {
                    acts.cue("sky-tink", self.pose.position, 0.7);
                    RINGS
                });
                let sways = Vec3::X * (self.pose.position.y * 0.9).sin();
                // On the bed it lies and waits.
                let sinks = ((self.pose.position.y - BED - RESTS) * 1.5).clamp(0.0, 1.0);
                let wish = (Vec3::NEG_Y * DRIFTS + sways * 0.25) * sinks;
                self.velocity = wish + (self.velocity - wish) * (-1.8 * dt).exp();
                acts.fall(index, Fall::nowhere());
                acts.drives.push((index, Drive::Free(self.velocity)));
            }
            At::Drawn { hole, from, t } => {
                let t = t + dt / GOES_IN;
                let (own, out) = plan::hole(hole);
                let (to, out) = (around.hull.place(own), around.hull.berth.turn * out);
                // It goes round once on its way in.
                let side = out.any_orthonormal_vector();
                let round = Quat::from_axis_angle(out, t * 7.0) * side;
                let off = round * (1.0 - t).max(0.0) * t.min(0.4) * 1.3;
                self.pose.position = from.lerp(to, ease(t)) + off;
                self.at = if t >= 1.0 {
                    acts.cue("sky-lit", to, 1.0);
                    At::Shines(hole)
                } else {
                    At::Drawn { hole, from, t }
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
            At::Returns { from, t } => {
                let t = t + dt / COMES_BACK;
                let to = self.waits.unwrap_or_else(|| home(index));
                let k = ease(t);
                let high = 5.0 + from.distance(to) * 0.12;
                let rises = Vec3::Y * high * 4.0 * k * (1.0 - k);
                // It turns once on its way, and comes down as it lay.
                let turns = Quat::from_rotation_y((1.0 - k) * 5.0) * lies(index);
                self.pose = Pose3::new(from.lerp(to, k) + rises, turns);
                self.velocity = Vec3::ZERO;
                if t < 1.0 {
                    self.at = At::Returns { from, t };
                    bring(acts, self.pose, None);
                    acts.drives.push((index, Drive::To(self.pose)));
                } else {
                    self.at = At::Home;
                    self.pose = Pose3::new(to, lies(index));
                    acts.cue("sky-back", to, 0.6);
                    acts.falls.push((index, None));
                    acts.drives.push((index, Drive::To(self.pose)));
                    acts.drives.push((index, Drive::Free(Vec3::ZERO)));
                }
            }
        }
    }

    /// How it falls.
    fn weight(&self, wet: bool) -> Fall {
        match (self.wet, wet) {
            (true, _) => Fall::up(RISES),
            (false, false) => Fall::down(FALLS),
            (false, true) => Fall::down(SINKS),
        }
    }

    /// One tick on its own in the air or the water: into a hole, off her skin, or away for good.
    fn flies(&mut self, dt: f32, index: usize, acts: &mut Acts, around: &Around, first: bool) {
        let at = self.pose.position;
        let mut funnelled = None;
        if around.hangs {
            for (hole, taken) in around.filled.iter().enumerate() {
                let (own, out) = plan::hole(hole);
                let (to, out) = (around.hull.place(own), around.hull.berth.turn * out);
                let off = at - to;
                // Only a star, from the one side only, not from the hand that passes by; and in the sea
                // they are all shut.
                let comes = index < STARS
                    && !around.wet
                    && off.dot(out) > 0.1
                    && self.velocity.dot(out) < 0.2;
                let aside = off.with_y(0.0).length();
                if hole == BELLY
                    && !taken
                    && index < STARS
                    && self.wet
                    && !around.wet
                    && (-FUNNELS.1..-0.1).contains(&off.y)
                    && aside < FUNNELS.0
                {
                    let to = -off.with_y(0.0).clamp_length_max(1.0) * FUNNELS.2;
                    funnelled = Some(to.with_y(self.velocity.y));
                }
                // Her eye is far from where anybody can stand: what is thrown well finds its way.
                if hole == EYE
                    && !taken
                    && !around.wet
                    && index < STARS
                    && off.dot(out) > 0.1
                    && self.velocity.dot(off) < 0.0
                    && off.length() < FEELS.0
                {
                    funnelled = Some(-off.normalize_or_zero() * FEELS.1);
                }
                if !*taken && !first && comes && off.length() < DRAWS {
                    acts.cue("sky-drawn", at, 0.9);
                    self.at = At::Drawn {
                        hole,
                        from: at,
                        t: 0.0,
                    };
                    return;
                }
                if !*taken && !first && !comes && off.length() < DRAWS * 1.4 {
                    self.knocks = Some(hole);
                }
            }
        }
        let off = (at - FUNNEL).with_y(0.0);
        // The sand takes down whatever is let go over the hole itself, also what would rise.
        let sinks = index < STARS
            && self.wet
            && around.hangs
            && !around.filled[plan::BACK]
            && off.length() < WELL.0
            && (FUNNEL.y - 9.0..FUNNEL.y + WELL.1).contains(&at.y);
        if let Some(wish) = funnelled.filter(|_| !first) {
            // It winds in towards the place that waits for it.
            self.velocity = wish + (self.velocity - wish) * (-3.0 * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        } else if !around.wet && !first && sinks {
            let wish = (-off * 2.0).with_y(-WELL_SPEED);
            self.velocity = wish + (self.velocity - wish) * (-9.0 * dt).exp();
            acts.drives.push((index, Drive::Free(self.velocity)));
        } else if !around.wet
            && !first
            && off.length() < SLIDES
            && (at.y - FUNNEL.y) < 0.7
            && at.y > FUNNEL.y - 9.0
        {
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
        let late = matches!(self.at, At::Loose(t) if t > GOES_ON);
        if late || self.is_lost(around.wet) {
            acts.cue("sky-lost", at, 0.6);
            self.losses = self.losses.saturating_add(1);
            self.at = At::Returns { from: at, t: 0.0 };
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
