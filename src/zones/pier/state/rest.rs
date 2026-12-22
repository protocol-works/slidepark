//! What the room does so that nobody has to guess: the moon stays where it is put down, the sea says why
//! it falls, the boat calls when it can go on, and the nearest wave takes on some colour.

use relic::prelude::*;

use super::*;
use crate::zones::pier::ferry::BRIDGE_UNTIL;
use crate::zones::pier::plan::{BOAT, BRIDGE, BRIDGE_SIZE, LANDINGS, STAIR};
use crate::zones::pier::tower::{STEPS, tread};

/// The slowest that still counts as thrown and not as put down, in metres a second, and how high over a
/// floor it may be let go to come to rest there.
const THROWN: f32 = 1.6;
const OVER: f32 = 1.35;
/// How high over the floor the middle of the moon lies.
const HALF: f32 = 0.21;
/// How far it has to be from where it was put for it not to lie there any more.
const TAKEN: f32 = 2.0;
/// How far out over a rail somebody holds it, and how high over the floor it gets over that.
const ARM: f32 = 0.75;
const RAIL: f32 = 1.24;
/// Seconds after which what has been let go has shown whether it was thrown.
const SURE: f32 = 0.05;
/// How far the sea falls, and how fast, before that is worth a word; and how far under the moon it has to
/// stay.
const FALLS: (f32, f32) = (0.5, 0.25);
pub const WAITS: f32 = 0.8;
/// Seconds from one pull of the boat at its rope to the next, and how many of them ring its bell.
const PULLS: f32 = 3.2;
const RINGS: u32 = 3;
/// Seconds one reads that the sky holds, and until a moon that was thrown at it has surely come down.
const READS: f32 = 2.6;
const LANDS: f32 = 20.0;
/// How near to a wave of plywood something has to be to lend it its colour: some, and all of it.
const LENDS: (f32, f32) = (4.0, 2.2);

/// What has been said once.
#[derive(Clone, Copy, Debug, Default)]
pub struct Told {
    /// That the boat goes by itself.
    sails: bool,
    /// That the sea goes down with the moon: with it out of the hand, and in it.
    falls: [bool; 2],
    /// That it makes way.
    waits: bool,
}

/// Where the moon has been put down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Rest {
    /// On a floor that stays where it is.
    Floor(Vec3),
    /// In the boat, so far from the middle of its deck: the sea that carries both leaves it at that.
    Aboard(Vec3),
}

/// A piece of floor: its middle, and half of its size.
type Ledge = (Vec3, Vec2);

/// The landings of the lighthouse above its rock.
fn balconies() -> impl Iterator<Item = Ledge> {
    let wide = (STAIR.1 - STAIR.0) * 0.5;
    (1..4).map(move |index| (landing(index), Vec2::splat(wide)))
}

/// The treads of its stairs, and the rock at their foot.
fn treads() -> impl Iterator<Item = Ledge> {
    let wide = (STAIR.1 - STAIR.0) * 0.5;
    let deep = STAIR.0 / f32::from(STEPS - 1);
    (0..3)
        .flat_map(move |flight| {
            (0..STEPS - 1).map(move |step| {
                let (mid, way) = tread(flight, step);
                let along = way.x.abs() > 0.5;
                let half = if along {
                    Vec2::new(deep, wide)
                } else {
                    Vec2::new(wide, deep)
                };
                // On the slope that is there to walk on.
                (
                    mid + Vec3::Y * (LANDINGS[1] / f32::from(STEPS) * 0.65),
                    half,
                )
            })
        })
        .chain([(landing(0), Vec2::splat(wide))])
}

/// Where something let go at `at` comes to rest on `ledge`, and how far it is out over its edge.
fn lands((mid, half): Ledge, at: Vec3) -> (Vec3, f32) {
    let room = (half - Vec2::splat(HALF + 0.06)).max(Vec2::ZERO);
    let off = at - mid;
    let out = Vec2::new(off.x.abs() - half.x, off.z.abs() - half.y).max(Vec2::ZERO);
    let spot = Vec3::new(
        off.x.clamp(-room.x, room.x),
        HALF,
        off.z.clamp(-room.y, room.y),
    );
    let level = (0.0..OVER).contains(&off.y);
    (mid + spot, if level { out.length() } else { f32::INFINITY })
}

/// The floor under `at` on which something stays where it is put. `out` is how far out over the rail of a
/// landing it may have been held, and `bridge` whether it can lie on that.
fn ledge(at: Vec3, out: f32, bridge: bool) -> Option<Vec3> {
    let under = (BRIDGE, Vec2::new(BRIDGE_SIZE.x, BRIDGE_SIZE.z) * 0.5);
    let on = (balconies().chain(treads()))
        .chain(bridge.then_some(under))
        .map(|ledge| lands(ledge, at))
        .filter(|(_, off)| *off <= 0.0)
        .max_by(|a, b| a.0.y.total_cmp(&b.0.y));
    let near = || {
        (balconies().map(|ledge| lands(ledge, at)))
            .filter(|(_, off)| *off < out)
            .min_by(|a, b| a.1.total_cmp(&b.1))
    };
    on.or_else(near).map(|(spot, _)| spot)
}

impl Rest {
    /// Where that is, with the deck of the boat at `deck`.
    fn spot(self, deck: Vec3) -> Vec3 {
        match self {
            Self::Floor(at) => at,
            Self::Aboard(off) => deck + off,
        }
    }
}

impl Pier {
    /// Whether the boat gets to the sky.
    pub(super) fn reaches(&self, facts: &Facts<'_>) -> bool {
        facts.is_done(STEP_TIDE) && self.tide.level > BRIDGE_UNTIL
    }

    /// Keeps the moon where somebody has put it down: it weighs nothing, and would roll off with the sea
    /// after it. Held out over a rail it comes back over that.
    pub(super) fn lay_down(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let moon = &facts.items[PAPER_MOON];
        let at = moon.pose.position;
        let loose = matches!(moon.place, Place::Loose(_)) && self.sky == Sky::Whole;
        // In the first moment nobody can tell a throw from letting go.
        let since = self.toss.map(|(_, t)| t);
        let slow = ((at - self.moon) / dt).length() < THROWN && since.is_none_or(|t| t > SURE);
        let deck = self.ferry.deck(self.tide.level);
        self.rests = match self.rests {
            _ if !loose => None,
            Some(rest) if at.distance(rest.spot(deck)) < TAKEN => Some(rest),
            _ if slow => {
                let let_go = since.is_some_and(|t| t < 5.0 * SURE);
                let arm = |so: bool| if let_go && so { ARM } else { 0.0 };
                let deck_half = BOAT + Vec2::splat(0.05);
                let (spot, out) = lands((deck, deck_half), at);
                // Whoever stands in the boat means the boat, and whoever stands on the stairs those.
                let manned =
                    (facts.feet).is_some_and(|feet| self.ferry.carries(feet, self.tide.level));
                if self.ferry.afloat() && out <= arm(manned) {
                    Some(Rest::Aboard(spot - deck))
                } else {
                    ledge(at, arm(!manned), self.toss.is_none()).map(Rest::Floor)
                }
            }
            _ => None,
        };
        let Some(rest) = self.rests else {
            return;
        };
        let off = rest.spot(deck) - at;
        let across = off.with_y(0.0);
        let way = if across.length() > 0.3 && off.y > -RAIL {
            // Up over the rail first.
            Vec3::Y * 1.3
        } else if across.length() > 0.3 {
            across * 5.0
        } else {
            off * 5.0
        };
        acts.drives
            .push((PAPER_MOON, Drive::Free(way.clamp_length_max(1.4))));
    }

    /// Says where the moon has come down that the sky has held against.
    pub(super) fn comes_down(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let Some(since) = self.voice.missed else {
            return;
        };
        let lies = match self.rests {
            Some(Rest::Aboard(_)) => Some("The moon has come down in the boat"),
            Some(Rest::Floor(_)) => Some("The moon has come down on the lighthouse"),
            None if self.floats() => Some("The moon has come down on the sea. It drifts your way"),
            None => None,
        };
        self.voice.missed = if facts.holds(PAPER_MOON) || facts.year != Year::Film || since > LANDS
        {
            None
        } else if let (Some(lies), true) = (lies, since > READS) {
            acts.toast = Some(lies);
            None
        } else {
            Some(since + dt)
        };
    }

    /// Whether the moon lies in the boat.
    pub fn moon_aboard(&self) -> bool {
        matches!(self.rests, Some(Rest::Aboard(_)))
    }

    /// Lets the boat call from the top of the lighthouse once it can go to the sky: it pulls at its rope,
    /// and rings. Returns how far it pulls now, `0.0..=1.0`.
    pub(super) fn call(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) -> f32 {
        let calls = facts.year == Year::Film
            && self.sky == Sky::Whole
            && self.reaches(facts)
            && self.ferry.waits_at_the_top();
        if !calls {
            return 0.0;
        }
        let was = self.calls;
        self.calls += dt;
        let (before, now) = ((was / PULLS) as u32, (self.calls / PULLS) as u32);
        if was == 0.0 || before != now && (now < RINGS || now.is_multiple_of(4)) {
            let gain = if now < RINGS { 0.9 } else { 0.45 };
            acts.cue("pier-boat-bell", self.ferry.deck(self.tide.level), gain);
        }
        let k = (self.calls / PULLS).fract();
        ease(0.0, 0.18, k) * (1.0 - ease(0.3, 0.75, k))
    }

    /// Says a few things once, when they happen. `off` is whether the boat has just left with somebody.
    pub(super) fn tell(&mut self, off: bool, facts: &Facts<'_>, acts: &mut Acts) {
        if facts.year != Year::Film || self.through() {
            return;
        }
        if off && !self.told.sails {
            self.told.sails = true;
            acts.toast = Some("It sails by itself");
        }
        let Tide { level, speed } = self.tide;
        let held = usize::from(facts.holds(PAPER_MOON));
        if !self.swapped || speed > FALLS.1 {
            self.crest = level;
        }
        self.crest = self.crest.max(level);
        if self.waits > WAITS && speed < 0.0 {
            // It does not go after the moon now, but after them.
            if !self.told.waits {
                self.told.waits = true;
                acts.toast = Some("The sea makes way for you");
            }
            self.crest = level;
        } else if self.crest - level > FALLS.0 && speed < -FALLS.1 && !self.told.falls[held] {
            self.told.falls[held] = true;
            acts.toast = Some("The sea goes down with the moon");
        }
    }

    /// Lets what has its colour lend some to the wave of plywood it is nearest to, for as long as that is
    /// all the sea there is. What has been left in today shines through as well, as its trace does.
    pub(super) fn tinge(&self, facts: &Facts<'_>, acts: &mut Acts) {
        if self.sea != Sea::Painted || facts.year != Year::Film {
            return;
        }
        for item in [LIFEBUOY, BEACH_BALL] {
            if !facts.tints.get(item).is_some_and(|t| t.colour) {
                continue;
            }
            let at = facts.items[item].pose.position;
            let wave = |(z, from, to): &(f32, f32, f32)| {
                Vec3::new(at.x.clamp(from + 0.7, to - 0.7), -0.5, *z)
            };
            let nearest =
                (ROWS.iter().map(wave)).min_by(|a, b| a.distance(at).total_cmp(&b.distance(at)));
            if let Some(wave) = nearest {
                let near = 1.0 - ease(LENDS.1, LENDS.0, wave.distance(at));
                if near > 0.02 {
                    acts.leaks.push(Leak::new(wave, 1.6).with_strength(near));
                }
            }
        }
    }
}
