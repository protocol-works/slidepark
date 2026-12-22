//! What can be played with and leads nowhere: the wind machine, the sheet of thunder and the crate of
//! plywood fish.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{FLOOR, POT, PUDDLE, TOWER, ease};

/// The wind machine: a slatted drum under a length of canvas. It is heavy, and runs on when the hand
/// has left it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wind {
    /// How far the drum has turned, and how fast it turns, in radians.
    pub angle: f32,
    pub spin: f32,
    /// How hard it blows, `0.0..=1.0`: it takes a while to get up and to calm down.
    pub blows: f32,
    /// What has become of the hat.
    pub hat: Hat,
}

/// The hat of the guest who stands most in the wind.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Hat {
    /// On, and held on to.
    #[default]
    On,
    /// Off for so many seconds, once round the room.
    Away(f32),
    /// Back on, and safe until the wind has died down.
    Back,
}

/// Seconds a hat that was blown off is away.
pub const HAT_AWAY: f32 = 7.0;
/// How hard it has to blow for that.
const GALE: f32 = 0.8;

impl Wind {
    /// Moves on by `dt`; the hand has turned the drum by `turned` in that time. Returns whether a
    /// gust begins.
    pub fn step(&mut self, dt: f32, turned: f32) -> bool {
        // The drum is geared up: it goes round faster than the hand.
        let hand = (turned / dt * 1.6).clamp(-15.0, 15.0);
        if hand.abs() > self.spin.abs() || hand * self.spin < 0.0 {
            self.spin += (hand - self.spin) * (1.0 - (-5.0 * dt).exp());
        }
        self.spin *= (-0.42 * dt).exp();
        self.angle = (self.angle + self.spin * dt) % (TAU * 64.0);
        let before = self.blows;
        let to = (self.spin.abs() / 8.0).min(1.0);
        self.blows += (to - self.blows) * (1.0 - (-1.6 * dt).exp());
        self.hat = match self.hat {
            Hat::On if self.blows > GALE => Hat::Away(0.0),
            Hat::Away(t) if t >= HAT_AWAY => Hat::Back,
            Hat::Away(t) => Hat::Away(t + dt),
            Hat::Back if self.blows < 0.2 => Hat::On,
            other => other,
        };
        before < 0.12 && self.blows >= 0.12
    }
}

/// The sheet of steel that is thunder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Thunder {
    /// Seconds since it was last shaken; it hangs still after a while.
    pub since: Option<f32>,
    /// Times it was shaken.
    pub times: u8,
    /// How far the storm cloud has come down on its wires, `0.0..=1.0`, and how fast it falls.
    pub low: f32,
    falls: f32,
}

/// Seconds a thunderstorm lasts.
pub const STORM: f32 = 9.0;

impl Thunder {
    /// Moves on by `dt`.
    pub fn step(&mut self, dt: f32, shaken: bool) {
        self.since = self.since.map(|t| t + dt).filter(|t| *t < STORM);
        if shaken {
            self.since = Some(0.0);
            self.times = self.times.saturating_add(1);
        }
        // Somebody up there lets the cloud go, and hauls it up again hand over hand.
        let storm = self.since.is_some_and(|t| t > 0.1 && t < STORM - 3.0);
        if storm {
            self.falls += 5.5 * dt;
            self.low += self.falls * dt;
            if self.low >= 1.0 {
                self.low = 1.0;
                self.falls *= -0.32;
            }
        } else {
            self.falls = 0.0;
            let hand = 0.5 + 0.5 * (self.low * 40.0).sin();
            self.low = (self.low - 0.55 * (0.25 + hand) * dt).max(0.0);
        }
    }

    /// How brightly the clouds glow.
    pub fn glow(&self) -> f32 {
        self.since.map_or(0.0, |t| {
            let flash = |at: f32, k: f32| k * (-(t - at).max(0.0) * 3.4).exp() * step(at, t);
            (flash(0.10, 0.8)
                + flash(0.34, 1.0)
                + flash(1.5, 0.7)
                + flash(2.3, 1.0)
                + flash(3.9, 0.7))
            .min(1.0)
        })
    }

    /// How hard it rains.
    pub fn rain(&self) -> f32 {
        self.since.map_or(0.0, |t| {
            let up = ((t - 0.9) / 0.8).clamp(0.0, 1.0);
            let down = ((STORM - 0.5 - t) / 2.2).clamp(0.0, 1.0);
            up * down
        })
    }

    /// How far the plywood bolt has come down on its string, from the second time on.
    pub fn bolt(&self) -> f32 {
        let Some(t) = self.since.filter(|_| self.times >= 2) else {
            return 0.0;
        };
        let down = ((t - 0.1) / 0.18).clamp(0.0, 1.0);
        let up = ((t - 4.0) / 3.0).clamp(0.0, 1.0);
        down - up * up * (3.0 - 2.0 * up)
    }

    /// How the sheet swings, in radians.
    pub fn sway(&self) -> f32 {
        self.since
            .map_or(0.0, |t| 0.16 * (t * 17.0).sin() * (-t * 1.1).exp())
    }
}

fn step(edge: f32, x: f32) -> f32 {
    f32::from(u8::from(x >= edge))
}

/// A flat plywood fish.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Fish {
    /// A piece of plywood.
    #[default]
    Flat,
    /// Going under where it fell in, for so many seconds.
    Diving(Vec3, f32),
    /// Swimming: for so many seconds, and how far it has got from the paint pot's puddle out into the
    /// open sea, `0.0..=1.0`.
    Swimming(f32, f32),
}

/// Seconds from the splash to the first round, and from the puddle to the open sea.
const DIVE: f32 = 1.4;
const SWIM: f32 = 9.0;

impl Fish {
    /// Moves on by `dt`; `sea` when there is more of it than a puddle.
    pub fn step(&mut self, dt: f32, sea: bool) {
        *self = match *self {
            Self::Flat => Self::Flat,
            Self::Diving(from, t) if t < DIVE => Self::Diving(from, t + dt),
            Self::Diving(..) => Self::Swimming(0.0, 0.0),
            Self::Swimming(t, out) => {
                let on = if sea { dt / SWIM } else { 0.0 };
                Self::Swimming(t + dt, (out + on).min(1.0))
            }
        };
    }

    /// Where fish `index` is, which way it swims, and how far its nose is up, with the sea at `level`.
    pub fn pose(&self, index: usize, level: f32) -> Option<(Vec3, f32, f32)> {
        match *self {
            Self::Flat => None,
            Self::Swimming(t, out) => Some(round(index, t, ease(0.0, 1.0, out), level)),
            Self::Diving(from, t) => {
                let (to, yaw, _) = round(index, 0.0, 0.0, level);
                let k = (t / DIVE).clamp(0.0, 1.0);
                // In a bow over the first wave, and head first into the water.
                let bow = Vec3::Y * (3.4 * k * (1.0 - k));
                Some((from.lerp(to, k) + bow, yaw, 0.9 * (1.0 - 2.0 * k)))
            }
        }
    }

    /// Whether fish `index` is in the air.
    pub fn leaps(&self, index: usize) -> bool {
        match *self {
            Self::Swimming(t, _) => leap(index, t).is_some(),
            _ => false,
        }
    }

    /// Whether fish `index` has gone through the water in the last `dt`, either way.
    pub fn breaks(&self, index: usize, dt: f32) -> bool {
        match *self {
            Self::Swimming(t, _) => leap(index, t).is_some() != leap(index, t - dt).is_some(),
            _ => false,
        }
    }
}

/// How often a fish leaps, how long it is in the air, and how high it gets: a head over the edge of the
/// tank, from the puddle.
const LEAPS: (f32, f32, f32) = (4.6, 0.98, 1.55);

/// How far through its leap fish `index` is after swimming for `t` seconds, if it is in one.
fn leap(index: usize, t: f32) -> Option<f32> {
    // The first comes soon after the splash.
    let t = t - 0.9 - 1.1 * index as f32;
    let k = t.rem_euclid(LEAPS.0) / LEAPS.1;
    (t > 0.0 && k < 1.0).then_some(k)
}

/// A round of the puddle, or of the sea when it is `out`, with a leap now and then.
fn round(index: usize, t: f32, out: f32, level: f32) -> (Vec3, f32, f32) {
    let n = index as f32;
    let ring = |mid: Vec3, wide: f32, long: f32, pace: f32| {
        let turn = t * pace + n * 2.09 + 1.2;
        (
            mid + Vec3::new(turn.cos() * wide, 0.0, turn.sin() * long),
            Vec3::new(-turn.sin() * wide, 0.0, turn.cos() * long) * pace,
        )
    };
    let small = ring(POT, 0.36, 0.36, 0.9);
    let wide = ring(
        Vec3::new(-5.4, 0.0, TOWER.z + 6.0),
        2.5 - 0.3 * n,
        3.4 + 0.5 * n,
        0.34 + 0.05 * n,
    );
    let (at, way) = (small.0.lerp(wide.0, out), small.1.lerp(wide.1, out));
    let level = level.max(PUDDLE);
    let swims = (level - 0.1).max(FLOOR + 0.2);
    let (up, nose) = leap(index, t).map_or((0.0, 0.0), |k| {
        let high = LEAPS.2 * (1.0 - 0.28 * out);
        (high * 4.0 * k * (1.0 - k), 1.15 * (1.0 - 2.0 * k))
    });
    (at.with_y(swims + up), (-way.x).atan2(-way.z), nose)
}

/// The reel, in the room behind the sky.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reel {
    /// Standing in front of the slide.
    Lying,
    /// Off down the slide, for so many seconds, ahead of whoever came for it.
    Rolling(f32),
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_gets_up_and_dies_down_and_takes_a_hat_with_it() {
        for rate in [60.0, 120.0] {
            let mut wind = Wind::default();
            let run = |wind: &mut Wind, seconds: f32, pace: f32| {
                let mut gusts = 0;
                for _ in 0..(seconds * rate) as u32 {
                    gusts += u32::from(wind.step(1.0 / rate, pace / rate));
                }
                gusts
            };
            // Turned idly it is a breeze.
            assert_eq!(run(&mut wind, 3.0, 2.5), 1);
            assert!(wind.blows > 0.2 && wind.hat == Hat::On);
            run(&mut wind, 4.0, 7.0);
            assert!(wind.blows > 0.8 && matches!(wind.hat, Hat::Away(_)));
            run(&mut wind, 16.0, 0.0);
            assert!(wind.blows < 0.1 && wind.hat == Hat::On);
        }
    }

    #[test]
    fn a_storm_passes() {
        let mut thunder = Thunder::default();
        thunder.step(0.1, true);
        thunder.step(0.15, false);
        assert!(thunder.glow() > 0.5);
        let mut low = 0.0_f32;
        for _ in 0..60 * 14 {
            thunder.step(1.0 / 60.0, false);
            low = low.max(thunder.low);
        }
        assert_eq!(low, 1.0, "the cloud came down");
        assert_eq!(
            (thunder.glow(), thunder.rain(), thunder.bolt(), thunder.low),
            (0.0, 0.0, 0.0, 0.0)
        );
    }

    #[test]
    fn a_fish_swims_without_a_jump_from_the_splash_on() {
        let mut fish = Fish::Diving(Vec3::new(3.0, 0.1, 9.0), 0.0);
        let mut last = fish.pose(1, -0.45).expect("it is there").0;
        for k in 0..60 * 60 {
            fish.step(1.0 / 60.0, k > 60 * 20);
            let now = fish.pose(1, -0.45).expect("it is there").0;
            assert!(now.distance(last) < 0.25, "{last} to {now}");
            assert!(now.x.abs() < 9.0 && now.z < 11.5 && now.z > -12.0);
            last = now;
        }
    }
}
