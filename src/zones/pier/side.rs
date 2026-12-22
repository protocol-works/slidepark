//! What can be played with and leads nowhere: the wind machine, the sheet of thunder and the crate of
//! plywood fish.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::plan::{FLOOR, TOWER};

/// The wind machine: a slatted drum under a length of canvas.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wind {
    /// How far the drum has turned, and how fast it turns.
    pub angle: f32,
    pub spin: f32,
    /// How hard it blows, `0.0..=1.0`: it takes a while to get up and to calm down.
    pub blows: f32,
    /// Times it was set going.
    pub times: u8,
    /// Seconds a hat has been off, if the wind has taken one.
    pub hat: Option<f32>,
}

/// Seconds a hat that was blown off is away.
pub const HAT_AWAY: f32 = 7.0;

impl Wind {
    /// Moves on by `dt`; `pushed` when somebody has just turned the drum on. Returns whether a gust
    /// begins.
    pub fn step(&mut self, dt: f32, pushed: bool) -> bool {
        let before = self.blows;
        if pushed {
            if self.spin < 1.2 {
                self.times = self.times.saturating_add(1);
            }
            self.spin = (self.spin + 5.5).min(13.0);
            if self.times >= 3 && self.hat.is_none() {
                self.hat = Some(0.0);
            }
        }
        self.spin *= (-0.42 * dt).exp();
        self.angle = (self.angle + self.spin * dt) % (TAU * 64.0);
        let to = (self.spin / 9.0).min(1.0);
        self.blows += (to - self.blows) * (1.0 - (-1.3 * dt).exp());
        self.hat = self.hat.map(|t| t + dt).filter(|t| *t < HAT_AWAY);
        pushed && before < 0.2
    }
}

/// The sheet of steel that is thunder.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Thunder {
    /// Seconds since it was last shaken; it hangs still after a while.
    pub since: Option<f32>,
    /// Times it was shaken.
    pub times: u8,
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
    }

    /// How brightly the clouds glow.
    pub fn glow(&self) -> f32 {
        self.since.map_or(0.0, |t| {
            let flash = |at: f32, k: f32| k * (-(t - at).max(0.0) * 3.4).exp() * step(at, t);
            (flash(0.12, 1.0) + flash(0.55, 0.7) + flash(1.9, 0.5)).min(1.0)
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
    /// Swimming, for so many seconds.
    Swimming(f32),
}

/// Seconds from the splash to the first round.
const DIVE: f32 = 1.4;

impl Fish {
    /// Moves on by `dt`.
    pub fn step(&mut self, dt: f32) {
        *self = match *self {
            Self::Flat => Self::Flat,
            Self::Diving(from, t) if t < DIVE => Self::Diving(from, t + dt),
            Self::Diving(..) => Self::Swimming(0.0),
            Self::Swimming(t) => Self::Swimming(t + dt),
        };
    }

    /// Where fish `index` is, and which way it swims, with the sea at `level`.
    pub fn pose(&self, index: usize, level: f32) -> Option<(Vec3, f32)> {
        match *self {
            Self::Flat => None,
            Self::Swimming(t) => Some(round(index, t, level)),
            Self::Diving(from, t) => {
                let (to, yaw) = round(index, 0.0, level);
                let k = (t / DIVE).clamp(0.0, 1.0);
                let k = k * k * (3.0 - 2.0 * k);
                let dip = Vec3::NEG_Y * (0.25 * (k * std::f32::consts::PI).sin());
                Some((from.lerp(to, k) + dip, yaw))
            }
        }
    }
}

/// A round of the sea, with a leap out of it now and then.
fn round(index: usize, t: f32, level: f32) -> (Vec3, f32) {
    let n = index as f32;
    let turn = t * (0.34 + 0.05 * n) + n * 1.9 + 1.2;
    let (wide, long) = (2.5 + 0.35 * n, 3.4 + 0.5 * n);
    let mid = Vec3::new(-5.4, 0.0, TOWER.z + 6.0);
    let at = mid + Vec3::new(turn.cos() * wide, 0.0, turn.sin() * long);
    let way = Vec3::new(-turn.sin() * wide, 0.0, turn.cos() * long);
    let leap = (t * 0.55 + n * 2.1).sin();
    let up = if t > 1.0 { (leap - 0.86).max(0.0) * 4.6 } else { 0.0 };
    let y = (level - 0.1 + up).max(FLOOR + 0.2);
    (at.with_y(y), (-way.x).atan2(-way.z))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_wind_gets_up_and_dies_down_and_takes_a_hat_the_third_time() {
        let mut wind = Wind::default();
        for time in 1..=3_u8 {
            for k in 0..60 {
                wind.step(1.0 / 60.0, k % 20 == 0);
            }
            assert!(wind.blows > 0.3);
            assert_eq!(wind.hat.is_some(), time == 3);
            for _ in 0..60 * 14 {
                wind.step(1.0 / 60.0, false);
            }
            assert!(wind.blows < 0.1 && wind.hat.is_none());
        }
    }

    #[test]
    fn a_storm_passes() {
        let mut thunder = Thunder::default();
        thunder.step(0.1, true);
        thunder.step(0.15, false);
        assert!(thunder.glow() > 0.5);
        for _ in 0..60 * 10 {
            thunder.step(1.0 / 60.0, false);
        }
        assert_eq!((thunder.glow(), thunder.rain(), thunder.bolt()), (0.0, 0.0, 0.0));
    }

    #[test]
    fn a_fish_swims_without_a_jump_from_the_splash_on() {
        let mut fish = Fish::Diving(Vec3::new(3.0, 0.1, 9.0), 0.0);
        let mut last = fish.pose(1, -0.45).expect("it is there").0;
        for _ in 0..60 * 40 {
            fish.step(1.0 / 60.0);
            let now = fish.pose(1, -0.45).expect("it is there").0;
            assert!(now.distance(last) < 0.25, "{last} to {now}");
            assert!(now.x.abs() < 9.0 && now.z < 11.5 && now.z > -12.0);
            last = now;
        }
    }
}
