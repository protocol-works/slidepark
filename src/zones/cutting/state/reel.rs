//! The time of one part of the picture, which goes forwards and backwards with its wheel.

use super::super::plan::Bay;
use super::super::take::LONG;

/// How much slower time goes by at a moment that is worth stopping at, and for how long.
const DWELLS: (f32, f32) = (0.8, 0.6);
/// Slower than this, in seconds of the take per second, it stands still, once it has done so for a moment.
const STILL: f32 = 0.012;
const SETS: f32 = 0.10;
/// Where a wheel is left near a moment at which something bears whoever climbs it, it settles there by
/// itself, so long after the last touch and so fast: nobody is left standing before a stair that only
/// looks like one. Anywhere else it stays where it is left. How near that is says [`Bay::pulls`].
const AFTER: f32 = 0.12;
const DRAWS: f32 = 3.6;

/// The moment a wheel shows that has been turned by `turned` seconds of the take. It goes by more
/// slowly at `moments`, those that are worth stopping at.
pub fn moment(turned: f32, moments: &[f32]) -> f32 {
    let (slow, wide) = DWELLS;
    let dwell = |at: &f32| {
        let u = (turned - at) / wide;
        slow * wide * u * (-u * u).exp()
    };
    turned - moments.iter().map(dwell).sum::<f32>()
}

/// How far a wheel has to be turned to show the moment `t`, in seconds of the take.
pub fn wound_to(t: f32, moments: &[f32]) -> f32 {
    let (mut low, mut high) = (0.0, LONG);
    for _ in 0..24 {
        let middle = 0.5 * (low + high);
        if moment(middle, moments) < t {
            low = middle;
        } else {
            high = middle;
        }
    }
    0.5 * (low + high)
}

/// A take and how far it has been wound.
#[derive(Clone, Copy, Debug)]
pub struct Reel {
    /// How far its wheel has been turned, in seconds of the take.
    turned: f32,
    /// How far the hand has turned it altogether, when last seen.
    hand: Option<f32>,
    /// Seconds since the hand last moved it.
    idle: f32,
    /// Seconds for which time has stood still.
    rests: f32,
    /// How many of the moments worth stopping at have gone by.
    past: usize,
}

impl Reel {
    /// One that stands at `turned`.
    pub const fn at(turned: f32) -> Self {
        Self {
            turned,
            hand: None,
            idle: 1.0,
            rests: 1.0,
            past: 0,
        }
    }

    /// The moment on show.
    pub fn t(&self, moments: &[f32]) -> f32 {
        moment(self.turned, moments)
    }

    /// How far its wheel has been turned, in seconds of the take.
    pub const fn turned(&self) -> f32 {
        self.turned
    }

    /// Whether time stands still.
    pub fn stands(&self) -> bool {
        self.rests >= SETS
    }

    /// How far time has set, `0.0..=1.0`.
    pub fn set(&self) -> f32 {
        ((self.rests - SETS) * 4.0).clamp(0.0, 1.0)
    }

    /// How far the hand has turned the wheel since it was last asked, where it stands at `turns` now.
    pub fn moved(&mut self, turns: f32) -> f32 {
        let was = self.hand.replace(turns);
        was.map_or(0.0, |was| turns - was)
    }

    /// Moves time on by `hand`, or by `own` if it goes by itself. Returns how fast it went.
    pub fn step(&mut self, dt: f32, hand: f32, own: f32, bay: Bay) -> f32 {
        let moments = bay.moments();
        let was = self.t(moments);
        // The take has two ends, and the hand feels the way back at once.
        self.turned = (self.turned + hand + own).clamp(0.0, LONG);
        self.idle = if hand.abs() + own.abs() > 1e-6 {
            0.0
        } else {
            self.idle + dt
        };
        if self.idle > AFTER {
            let near = |(at, pull): &(&f32, &f32)| (**at - self.turned).abs() < **pull;
            if let Some((at, _)) = moments.iter().zip(bay.pulls()).find(near) {
                self.turned += (at - self.turned) * (1.0 - (-DRAWS * dt).exp());
                if (at - self.turned).abs() < 0.004 {
                    self.turned = *at;
                }
            }
        }
        let speed = (self.t(moments) - was) / dt;
        self.rests = if speed.abs() > STILL {
            0.0
        } else {
            self.rests + dt
        };
        speed
    }

    /// Whether it has just gone past one of `moments`.
    pub fn passes(&mut self, moments: &[f32]) -> bool {
        let t = self.t(moments);
        let past = moments.iter().filter(|at| **at <= t + 1e-3).count();
        std::mem::replace(&mut self.past, past) != past
    }
}
