//! The waltz: how long it is and how it runs down, and the conductor, who stands on door 3 and
//! nowhere else, except while there is something to dance to.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::cast::{CONDUCTOR, ON_STAGE};
use super::super::fall::{End, smooth};
use super::super::plan::Cell;
use super::{BAR, Hotel, Piano, STAGE, WALTZ};
use crate::interact::film::Year;

/// Seconds before its end from which on it runs down, and how fast it still is at the last.
pub(super) const TIRES: f32 = 3.0;
const CRAWLS: f32 = 0.3;
/// Beats for once round the stage, and for once round oneself.
const ROUND: f32 = 12.0;
const SPIN: f32 = 3.0;
/// How far round the piano he dances: to the sides, and to the front and the back.
const ORBIT: Vec2 = Vec2::new(1.62, 1.2);
/// Where on that way he steps off the stage to.
const ASIDE: f32 = -0.5;

/// Beats since the first, `t` seconds after it: even, and then slower and slower.
pub fn beats(t: f32) -> f32 {
    let even = WALTZ - TIRES;
    let late = (t - even).clamp(0.0, TIRES);
    (t.min(even) + late - (1.0 - CRAWLS) * 0.5 * late * late / TIRES) / BAR
}

/// Where he is, from the middle of the stage, `turn` round it.
fn orbit(turn: f32) -> Vec3 {
    Vec3::new(turn.cos() * ORBIT.x, 0.0, turn.sin() * ORBIT.y)
}

/// Where he stands who makes room for a piano.
pub fn aside() -> Vec3 {
    orbit(ASIDE)
}

impl Hotel {
    /// The waltz by its beats: how many there have been, and how much life there is in it.
    pub fn beat(&self) -> Option<(f32, f32)> {
        let t = self.waltz()?;
        let tired = smooth((t - WALTZ + TIRES) / TIRES);
        Some((beats(t), smooth(t / 0.4) * (1.0 - 0.75 * tired)))
    }

    /// The conductor stands on door 3. For a piano he makes way, and for a waltz he comes down and
    /// dances round it; and everybody else in the house sways where they are.
    pub(super) fn dance(&mut self, dt: f32) {
        let stage = Cell::Band.at(0.0, 0.7, 1.25);
        let near = self.piano_at.position.distance(stage) < 2.3;
        let comes = matches!(self.piano, Piano::Falls { t, end: End::Band, .. }
            if t > self.path(End::Band).seconds() - 2.6);
        let plays = matches!(self.piano, Piano::Rests { end: End::Band, .. });
        let off = near || comes || plays || self.doors[STAGE] > 0.02 || self.wish[STAGE];
        let to = f32::from(u8::from(off));
        self.aside += (to - self.aside).clamp(-dt / 0.8, dt / 0.55);
        let k = smooth(self.aside);
        let hop = Vec3::Y * (0.3 * (k * PI).sin() - ON_STAGE * k);
        let beat = self.beat();
        let mut spin = 0.0;
        if let Some((beat, _)) = beat {
            // From where he stands he falls into step, and ends facing the way he always does; and the
            // next one begins where the last one ended.
            let all = beats(WALTZ);
            let count = self.round().map_or(0, |(_, count)| count);
            self.stands = orbit(ASIDE + (beat + all * count as f32) / ROUND * TAU);
            spin = (all / SPIN).round() * TAU * beat / all;
        } else if self.aside <= 0.0 {
            self.stands = aside();
        }
        let step = beat.map_or(0.0, |(beat, life)| 0.09 * life * (beat * PI).sin().abs());
        let ducks = near && matches!(self.piano, Piano::Falls { .. });
        // A bow to the piano when it is over, before they start again.
        let over = plays && self.waltz().is_none_or(|t| t > WALTZ - 0.5) && self.aside >= 1.0;
        // Whoever wants him off his door hears his foot.
        let cross = self.jolts[STAGE];
        let stamps = if self.year == Year::Film && cross < 1.3 && self.aside <= 0.0 {
            // Up as the door goes from under him, and down on it with both feet.
            0.3 * (std::f32::consts::PI * (cross / 0.42).min(1.0)).sin()
                + 0.08
                    * (cross * 7.3).sin().abs()
                    * smooth((cross - 0.42) / 0.1)
                    * (1.0 - smooth(cross / 1.3))
        } else {
            0.0
        };
        for (index, guest) in self.guests.iter_mut().enumerate() {
            if index == CONDUCTOR {
                let by = self.stands * k + hop + Vec3::Y * (step * k + stamps);
                guest.stand(by, spin);
                let bow = if ducks || over { 0.9 } else { 0.0 };
                guest.manner.bow(if stamps > 0.0 { 0.16 } else { bow });
            } else {
                let sway = beat.map_or(0.0, |(beat, life)| 0.3 * life * (beat / 3.0 * PI).sin());
                guest.stand(Vec3::Y * (step * 0.6), sway);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_waltz_only_ever_gets_slower() {
        let step = 0.05;
        let rate = |t: f32| (beats(t + step) - beats(t)) / step;
        let mut last = rate(0.0);
        for k in 1..(WALTZ / step) as u32 {
            let now = rate(k as f32 * step);
            assert!(
                now > 0.0 && now < last + 1e-3,
                "{now} beats a second after {last}"
            );
            last = now;
        }
        assert!(last < 0.45 * rate(0.0), "it winds down");
    }

    /// He goes round the piano and stays in the room.
    #[test]
    fn he_dances_clear_of_the_piano_and_the_walls() {
        let middle = Cell::Band.at(0.0, 0.0, 1.25);
        let (low, high) = Cell::Band.air();
        for k in 0..64_u8 {
            let at = orbit(f32::from(k) / 64.0 * TAU);
            let clear = at.x.abs() > 0.74 + 0.2 || at.z.abs() > 0.76 + 0.2;
            assert!(clear, "{at}");
            let at = middle + at;
            assert!(at.x > low.x + 0.4 && at.x < high.x - 0.4 && at.z < high.z);
        }
    }
}
