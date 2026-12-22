//! What the room does so that nobody has to guess: the moon stays where it is put down, the sea says why
//! it falls, the boat calls when it can go on, and the nearest wave takes on some colour.

use relic::prelude::*;

use super::*;
use crate::zones::pier::ferry::BRIDGE_UNTIL;
use crate::zones::pier::plan::{BRIDGE, BRIDGE_SIZE, STAIR};
use crate::zones::pier::tower::{STEPS, tread};

/// The slowest that still counts as thrown and not as put down, in metres a second, and how high over a
/// floor it may be let go to come to rest there.
const THROWN: f32 = 1.6;
const OVER: f32 = 1.35;
/// How high over the floor the middle of the moon lies.
const HALF: f32 = 0.21;
/// How far it has to be from where it was put for it not to lie there any more.
const TAKEN: f32 = 0.8;
/// How far the sea falls, and how fast, before that is worth a word; and how far under the moon it has to
/// stay.
const FALLS: (f32, f32) = (0.5, 0.25);
pub const WAITS: f32 = 0.8;
/// Seconds from one pull of the boat at its rope to the next, and how many of them ring its bell.
const PULLS: f32 = 3.2;
const RINGS: u32 = 3;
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

/// The floor under `at` on which something stays where it is put: where it comes to rest there. The
/// landings and the treads of the lighthouse, and the bridge once it is no longer a throw at the sky.
fn ledge(at: Vec3, bridge: bool) -> Option<Vec3> {
    let wide = (STAIR.1 - STAIR.0) * 0.5;
    let deep = STAIR.0 / f32::from(STEPS - 1);
    let landings = (0..4).map(|index| (landing(index), Vec2::splat(wide)));
    let treads = (0..3).flat_map(|flight| {
        (0..STEPS - 1).map(move |step| {
            let (mid, way) = tread(flight, step);
            let along = way.x.abs() > 0.5;
            let half = if along {
                Vec2::new(deep, wide)
            } else {
                Vec2::new(wide, deep)
            };
            (mid, half)
        })
    });
    let under = (BRIDGE, Vec2::new(BRIDGE_SIZE.x, BRIDGE_SIZE.z) * 0.5);
    landings
        .chain(treads)
        .chain(bridge.then_some(under))
        .filter(|(mid, half)| {
            let off = at - *mid;
            off.x.abs() <= half.x && off.z.abs() <= half.y && (0.0..OVER).contains(&off.y)
        })
        .max_by(|a, b| a.0.y.total_cmp(&b.0.y))
        .map(|(mid, half)| {
            let room = (half - Vec2::splat(HALF + 0.06)).max(Vec2::ZERO);
            let off = at - mid;
            mid + Vec3::new(
                off.x.clamp(-room.x, room.x),
                HALF,
                off.z.clamp(-room.y, room.y),
            )
        })
}

impl Pier {
    /// Whether the boat gets to the sky.
    pub(super) fn reaches(&self, facts: &Facts<'_>) -> bool {
        facts.is_done(STEP_TIDE) && self.tide.level > BRIDGE_UNTIL
    }

    /// Keeps the moon where somebody has put it down: it weighs nothing, and would roll off with the sea
    /// after it.
    pub(super) fn lay_down(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let moon = &facts.items[PAPER_MOON];
        let at = moon.pose.position;
        let loose = matches!(moon.place, Place::Loose(_)) && self.sky == Sky::Whole;
        let speed = (at - self.moon) / dt;
        self.rests = match self.rests {
            _ if !loose => None,
            Some(spot) if at.distance(spot) < TAKEN + OVER * 0.5 => Some(spot),
            _ if speed.length() < THROWN => ledge(at, self.toss.is_none()),
            _ => None,
        };
        if let Some(spot) = self.rests {
            let way = ((spot - at) * 5.0).clamp_length_max(1.1);
            acts.drives.push((PAPER_MOON, Drive::Free(way)));
        }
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
