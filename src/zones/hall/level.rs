//! How high the surface in the air stands. Every right slide changes it, while nobody is there to
//! see it happen: twice it is at the hip, then the hall is full to over the player's head, and at
//! last there is hardly any of it left.
//!
//! The surface that is drawn goes by [`of_visit`]. What floats in it goes by the same heights
//! through the game's own waters, with a [`Current`] that lets things up and down gently.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use relic::prelude::*;

pub(super) use super::air::AIR;
use super::geo::smooth;
use super::motion::Cues;
use super::shell::{BASIN, BASIN_FLOOR, WATER};
use super::{BACK, HALF_X, NEAR};
use crate::interact::Gameplay;
use crate::interact::current::{Current, Flow};
use crate::interact::spec::{Effect, EffectKind, Item, Trigger, Water};

/// Height of the surface at each of the four visits.
pub(super) const STAND: [f32; 4] = [AIR, AIR, 2.32, 0.3];
/// The visits at which it is over the player's head, and at which it has almost gone.
pub(super) const FULL: usize = 2;
pub(super) const LOW: usize = 3;

/// Where the water that fills the hall is kept while it does not: under the floor.
const KEPT: f32 = -3.0;
/// A thing slower than this, in metres per second, is carried; a faster one was thrown, and flies.
const CARRIED: f32 = 0.78;
/// The share of its resting depth to which a thing is held while it goes up, and down.
const UP: f32 = 1.12;
const DOWN: f32 = 0.85;
/// Nearer than this to its place, in metres in plan, a thing is still where it was left.
const AT_HOME: f32 = 0.3;
/// What is let go under the surface does not go up like a lift: the water it parts pushes it round
/// as it climbs, at so many metres and radians per second, this many radians to the metre.
const SWAY: f32 = 0.34;
const TURN: f32 = 1.7;
const SCREW: f32 = 6.5;
/// Nothing floats in this: far over the surface.
const DRY: Flow = Flow {
    along: Vec3::ZERO,
    turning: 0.0,
    lift: -100.0,
    slope: Vec2::ZERO,
};

/// The surface at visit `visit`, from `0`.
pub(super) fn of_visit(visit: usize) -> f32 {
    STAND[visit.min(STAND.len() - 1)]
}

/// What the waters have to know of a loose thing.
#[derive(Clone, Copy, Debug)]
struct Body {
    home: Vec3,
    /// Its radius in plan, by which it is told from the others, and half its height.
    wide: f32,
    tall: f32,
    density: f32,
}

impl Body {
    fn of(item: &Item) -> Self {
        let half = item.half.abs();
        let tall = if item.nature.ball {
            half.x
        } else {
            let up = item.home.rotation.inverse() * Vec3::Y;
            (up.abs() * half).element_sum()
        };
        Self {
            home: item.home.position,
            wide: half.x.max(half.z),
            tall,
            density: item.nature.density,
        }
    }

    /// The height of a surface in which it is `share` of its resting depth deep at `y`.
    fn held(&self, y: f32, share: f32) -> f32 {
        let deep = if (y - self.home.y).abs() < 2e-4 {
            // Asleep where it was left: it takes a push to wake it.
            self.density + 0.15
        } else {
            self.density * share
        };
        y - self.tall + 2.0 * self.tall * deep
    }
}

/// The loose things, and where each was a tick ago.
#[derive(Debug)]
struct Bodies {
    all: Vec<Body>,
    were: Mutex<Vec<Vec3>>,
    /// Whether the hall is full.
    full: AtomicBool,
}

impl Bodies {
    /// The thing `wide` in radius whose home is nearest to `at` in plan.
    fn find(&self, at: Vec3, wide: f32) -> Option<&Body> {
        let far = |body: &Body| (body.home - at).with_y(0.0).length_squared();
        self.all
            .iter()
            .filter(|body| body.wide == wide)
            .min_by(|a, b| far(a).total_cmp(&far(b)))
    }

    /// How fast the thing at `at` goes: it is the one that was nearest to there a tick ago.
    fn speed(&self, at: Vec3) -> f32 {
        let mut were = self.were.lock().unwrap_or_else(PoisonError::into_inner);
        let near = were.iter_mut().min_by(|a, b| {
            (**a - at)
                .length_squared()
                .total_cmp(&(**b - at).length_squared())
        });
        near.map_or(0.0, |was| std::mem::replace(was, at).distance(at) * 60.0)
    }

    /// The water that fills the hall: what is let go in it rises, unless it was thrown.
    fn rise(&self, at: Vec3, wide: f32, tide: f32) -> Flow {
        self.full.store(tide > 0.0, Ordering::Relaxed);
        if tide <= 0.0 {
            return Flow::default();
        }
        let Some(body) = self.find(at, wide) else {
            return Flow::default();
        };
        if self.speed(at) > CARRIED {
            return DRY;
        }
        let top = KEPT + tide;
        let sway = if (at - body.home).with_y(0.0).length() > AT_HOME {
            smooth(0.04, 0.4, top - at.y)
        } else {
            0.0
        };
        let round = Vec3::new((at.y * SCREW).cos(), 0.0, (at.y * SCREW).sin());
        Flow {
            along: round * (SWAY * sway),
            turning: TURN * sway,
            lift: (body.held(at.y, UP) - top).min(0.0),
            ..Flow::default()
        }
    }

    /// The water at the hip, or at the shins: what hung where the surface was is let down to it.
    fn sink(&self, at: Vec3, wide: f32, tide: f32) -> Flow {
        if self.full.load(Ordering::Relaxed) {
            return DRY;
        }
        if tide >= 0.0 {
            return Flow::default();
        }
        let Some(body) = self.find(at, wide) else {
            return Flow::default();
        };
        let off = at - body.home;
        let rest = AIR + tide + body.tall * (1.0 - 2.0 * body.density);
        if off.with_y(0.0).length() > AT_HOME || off.y > 0.06 || at.y < rest + 0.01 {
            return Flow::default();
        }
        Flow {
            lift: body.held(at.y, DOWN) - (AIR + tide),
            ..Flow::default()
        }
    }
}

/// Adds the basin and the air to the waters of `play`, whose items are all there.
pub(super) fn waters(play: &mut Gameplay, cues: &Cues) {
    let (lo, hi) = BASIN;
    play.waters.push(Water {
        min: Vec3::new(lo.x, BASIN_FLOOR, lo.y),
        max: Vec3::new(hi.x, WATER, hi.y),
        flipped: false,
        follows: None,
    });
    let bodies = Arc::new(Bodies {
        all: play.items.iter().map(Body::of).collect(),
        were: Mutex::new(play.items.iter().map(|item| item.home.position).collect()),
        full: AtomicBool::new(false),
    });
    let mut water = |low: f32, high: f32, visit: usize, node: NodeId| {
        let by = Vec3::Y * (STAND[visit] - high);
        let go = EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: by,
        };
        play.waters.push(Water {
            min: Vec3::new(-HALF_X, low, BACK - 3.0),
            max: Vec3::new(HALF_X, high, NEAR),
            flipped: false,
            follows: Some(play.effects.len()),
        });
        play.effects
            .push(Effect::new(Trigger::Pick(visit), 0.0, go));
        play.waters.len() - 1
    };
    let full = water(KEPT - 1.0, KEPT, FULL, cues.tides[0]);
    let hall = water(0.0, AIR, LOW, cues.tides[1]);
    let things = Arc::clone(&bodies);
    play.currents.extend([
        Current {
            water: full,
            flow: Arc::new(move |at, wide, tide| things.rise(at, wide, tide)),
        },
        Current {
            water: hall,
            flow: Arc::new(move |at, wide, tide| bodies.sink(at, wide, tide)),
        },
    ]);
}
