//! What there is to play with besides: the jug that floods the valley, the globe that makes it snow
//! on the hill, and the roof of the tiny loft, which somebody taps on ours.

use relic::prelude::*;

use super::drips::Drips;
use super::loose::{GLOBE, JUG};
use super::pour::Flow;
use super::scale::{inside, outside};
use super::state::{HOOK, POURS_AT, Stage, TOY_ROOF};
use crate::interact::film::{Acts, Facts, Year};
use crate::interact::spec::Pose3;

/// Seconds the valley takes to fill, and to run dry again.
const FILLS: f32 = 6.0;
const DRAINS: f32 = 40.0;
/// Boats in it.
pub const BOATS: usize = 5;
/// Where the skylight of the loft is, on the slope of its roof, and how that faces.
pub const SKYLIGHT: Vec3 = Vec3::new(1.35, 3.97, 1.15);
/// Seconds a tap takes, when in it the finger touches, and when it is first seen: its shadow comes
/// a good second before.
pub const TAP: f32 = 5.0;
pub const TOUCH: f32 = 2.5;
const COMES: f32 = 1.25;

/// The state of all three.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Sides {
    /// How high the water stands, `0.0..=1.0`, and whether the jug is running.
    pub flood: f32,
    pub pouring: bool,
    pub water: Flow,
    floods: u32,
    /// How far the boats have come, and how fast they go.
    pub sail: f32,
    /// How hard it snows, and how much lies.
    pub snow: f32,
    pub cover: f32,
    globe_was: Vec3,
    globe_speed: Vec3,
    /// How much the flakes in the globe whirl.
    pub whirl: f32,
    /// Seconds into the tap that is under way, and how many there have been.
    pub tap: Option<f32>,
    pub taps: u32,
    /// What falls from the can of colour.
    pub drips: Drips,
}

impl Sides {
    /// How far the finger is from the glass, in lengths of itself: `0.0` touches it.
    pub fn finger(&self) -> Option<f32> {
        let t = self.tap.filter(|t| *t > COMES)?;
        // The third time it knocks back: twice more, by itself.
        let knocks: &[f32] = if self.taps.is_multiple_of(3) {
            &[TOUCH, TOUCH + 0.34, TOUCH + 0.52]
        } else {
            &[TOUCH]
        };
        let near = knocks.iter().map(|k| (t - k).abs()).fold(9.0, f32::min);
        // It comes slowly, as one reaches into a doll's house, and goes slower still.
        let there = smooth(((t - COMES) / 0.95).min((TAP - 0.3 - t) / 1.1));
        Some((1.0 - there) * 1.6 + (near * 2.4).min(0.13))
    }

    /// How dark the shadow of the hand makes it, `0.0..=1.0`, and how far off to the side it still
    /// is, in metres.
    pub fn shade(&self) -> Option<(f32, f32)> {
        let t = self.tap?;
        let (comes, goes) = (smooth(t / 1.3), smooth((TAP - t) / 1.2));
        let near = comes.min(goes);
        Some((near, (1.0 - near) * 5.0))
    }

    /// One tick.
    pub fn step(
        &mut self,
        dt: f32,
        facts: &Facts<'_>,
        acts: &mut Acts,
        stage: &mut Stage,
        globe: (Pose3, bool),
    ) {
        let film = facts.year == Year::Film;
        // The jug on the hook runs out, and never runs dry.
        let pours = film && facts.cradled.get(HOOK).copied().flatten() == Some(JUG);
        if pours && !self.pouring {
            self.floods += 1;
            acts.cue("jug-pours", POURS_AT + Vec3::Y * 0.4, 0.8);
            acts.cue("jug-pours-giant", outside(POURS_AT), 1.0);
        }
        self.pouring = pours;
        if self.water.step(dt, pours) {
            acts.cue("water-lands", POURS_AT, 0.6);
            acts.cue("water-lands-giant", outside(POURS_AT), 0.9);
        }
        let rate = if pours { dt / FILLS } else { -dt / DRAINS };
        self.flood = (self.flood + rate).clamp(0.0, 1.0);
        if self.flood > 0.3 {
            self.sail += dt * (0.035 + 0.6 * stage.rocked.tilt).max(-0.02);
        }
        // Shaking the globe makes it snow on the hill, and the snow lies for a while.
        let speed = (globe.0.position - self.globe_was) / dt.max(1e-4);
        let jolt = (speed - self.globe_speed).length();
        self.globe_was = globe.0.position;
        self.globe_speed = speed;
        let shaken = facts.holds(GLOBE) && jolt > 0.07 && jolt < 60.0;
        let before = self.snow;
        if shaken {
            self.whirl = (self.whirl + jolt * 0.06).min(1.0);
        }
        self.whirl = (self.whirl - dt * 0.07).max(0.0);
        self.snow +=
            (f32::from(u8::from(self.whirl > 0.03)) - self.snow) * (1.0 - (-0.8 * dt).exp());
        if before < 0.2 && self.snow >= 0.2 {
            acts.cue("snow-hush", outside(POURS_AT), 0.7);
        }
        let lies = if self.snow > 0.3 {
            dt / 9.0
        } else {
            -dt / 90.0
        };
        self.cover = (self.cover + lies).clamp(0.0, 1.0);
        self.drips.step(dt, facts, acts, stage);
        self.knock(dt, facts, acts, stage);
    }

    fn knock(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts, stage: &mut Stage) {
        if facts.used == Some(TOY_ROOF) && self.tap.is_none() && facts.year == Year::Film {
            self.tap = Some(0.0);
            self.taps += 1;
        }
        let Some(t) = &mut self.tap else {
            return;
        };
        let was = *t;
        *t += dt;
        let now = *t;
        let again = self.taps.is_multiple_of(3);
        for (index, at) in [TOUCH, TOUCH + 0.34, TOUCH + 0.52].into_iter().enumerate() {
            if was < at && now >= at && (index == 0 || again) {
                acts.cue("roof-tap", SKYLIGHT, 1.0);
                acts.cue("tiny-tap", inside(SKYLIGHT), 0.3);
                stage.shake.y += 1.6;
                // It shakes the dust out of the frame.
                stage.kick(inside(SKYLIGHT - Vec3::Y * 0.25), 0.14);
            }
        }
        if now > TAP {
            self.tap = None;
        }
    }
}

fn smooth(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}
