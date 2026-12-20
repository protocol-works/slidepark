//! What a hand on one of the two gauges' wheels does to the water at once, long before the gauges
//! are right: a lump goes up the pipe at every band, and the whole ceiling shivers with the wheel.

use relic::core::WaterRippleImpulse;
use relic::prelude::*;

use super::valves::{self, BANDS, Valve};

/// Seconds between a turn of the wheel and the lump of water that comes up the pipe after it.
const LAG: f32 = 0.10;
/// Bands a second at which the ceiling is as restless as a wheel makes it.
const BRISK: f32 = 1.5;

/// What a turn of a wheel sends up its pipe: a lump of water that rides the stream to the ceiling.
#[derive(Clone, Copy)]
pub(super) struct Knock {
    /// The band the wheel was last at rest at, once that is known, and the one it is on its way to.
    rest: Option<f32>,
    towards: Option<f32>,
    /// When the last lump left the pipe, and whether it is still on its way.
    pub(super) left: f32,
    flies: bool,
    /// Where the wheel was a frame ago, and how fast it goes, `0.0..=1.0`, dying down slowly.
    was: Option<f32>,
    pub(super) fast: f32,
    /// When the ceiling is next pushed.
    next: f32,
}

impl Default for Knock {
    fn default() -> Self {
        Self {
            rest: None,
            towards: None,
            left: -1e3,
            flies: false,
            was: None,
            fast: 0.0,
            next: 0.0,
        }
    }
}

/// How far it is from `a` to `b` round the gauge, the shorter way.
fn way(a: f32, b: f32) -> f32 {
    let all = f32::from(BANDS);
    (b - a + all * 0.5).rem_euclid(all) - all * 0.5
}

impl Knock {
    /// Looks at the wheel of `valve` at `time`, with the water at `level`. Returns where the lump
    /// hits the water in the frame in which it does.
    pub(super) fn step(
        &mut self,
        scene: &mut Scene,
        valve: &Valve,
        (time, dt): (f32, f32),
        level: f32,
    ) -> Option<Vec2> {
        let turns = valves::turned(scene, valve);
        self.shiver(scene, valve, turns, (time, dt), level);
        if self.leaves(turns) {
            self.left = time + LAG;
            self.flies = true;
        }
        let (flight, at) = valve.flight(level);
        if self.flies && time >= self.left + flight {
            self.flies = false;
            return Some(at);
        }
        None
    }

    /// Whether the wheel, now at `turns`, has just set out for another band, either way.
    fn leaves(&mut self, turns: f32) -> bool {
        let rest = *self.rest.get_or_insert(turns.round());
        let gone = way(rest, turns);
        match self.towards {
            None if (0.2..0.9).contains(&gone.abs()) => {
                self.towards = Some(rest + gone.signum());
                return true;
            }
            // It was not turned but put there.
            None if gone.abs() >= 0.9 => self.rest = Some(turns.round()),
            None => {}
            Some(to) => {
                let off = way(to, turns).abs();
                if off < 0.2 || off > 1.4 {
                    self.rest = Some(turns.round());
                    self.towards = None;
                } else if gone.abs() < 0.1 {
                    self.towards = None;
                }
            }
        }
        false
    }

    /// The ceiling feels the wheel as it moves: rings run out from where this stream goes in.
    fn shiver(
        &mut self,
        scene: &mut Scene,
        valve: &Valve,
        turns: f32,
        (time, dt): (f32, f32),
        level: f32,
    ) {
        let was = self.was.replace(turns).unwrap_or(turns);
        if dt <= 0.0 {
            return;
        }
        let rate = way(was, turns).abs() / dt;
        // What jumps was not turned by anybody.
        let now = if rate > 40.0 {
            0.0
        } else {
            (rate / BRISK).min(1.0)
        };
        let quick = if now > self.fast { 14.0 } else { 0.9 };
        self.fast += (now - self.fast) * (1.0 - (-dt * quick).exp());
        if self.fast > 0.05 && time > self.next {
            self.next = time + 0.21;
            let at = valve.lands(level).to_array();
            scene.push_water_ripple(WaterRippleImpulse::new(
                at,
                0.45 + 0.35 * self.fast,
                2.4 * self.fast,
            ));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// One lump for every band the wheel is wound past, up or down, and none for a wheel that only
    /// trembles.
    #[test]
    fn every_band_sends_one_lump_up_either_way() {
        for (from, by) in [(1.0_f32, 4.0_f32), (4.0, -3.0), (5.0, 2.0)] {
            let mut knock = Knock::default();
            let lumps = (0..=400)
                .filter(|k| {
                    let at = from + by * *k as f32 / 400.0;
                    knock.leaves(at.rem_euclid(f32::from(BANDS)))
                })
                .count();
            assert_eq!(lumps, by.abs() as usize, "from {from} by {by}");
        }
        let mut knock = Knock::default();
        let restless = (0..400).any(|k| knock.leaves(2.0 + 0.1 * (k as f32 * 0.3).sin()));
        assert!(!restless);
    }
}
