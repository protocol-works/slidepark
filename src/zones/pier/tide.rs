//! The sea: how high it stands, and why.

use relic::prelude::*;

use super::plan::{HIGH, REST};

/// How far under the moon the sea likes to be: a hand's breadth below the floor one carries it
/// over.
pub const UNDER: f32 = 1.55;
/// How far over their feet somebody carries the moon when they do nothing about it, and how far
/// from that it takes a wish.
const CARRIED: f32 = 1.24;
const WISH: f32 = 0.2;
/// How far under and over that a tracked hand may hang or swing before it means anything by it: from
/// beside a chair to the chin of somebody who stands.
const HANGS: (f32, f32) = (0.85, 0.35);
/// How far the sea comes up over the floor somebody stands on.
pub const WASH: f32 = 0.25;
/// How fast it gets out of the way of whoever comes down into it.
const YIELDS: f32 = 2.0;
/// How deep somebody wades in it who has fallen in, wherever that was.
pub const WADES: f32 = 0.66;
/// How fast it rises and falls, at most.
const FASTEST: (f32, f32) = (1.15, 1.5);
/// The spring it hangs on: how stiff, and how quickly it calms down.
const SPRING: (f32, f32) = (5.0, 3.6);

/// Where the moon is, as far as the sea is concerned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pull {
    /// On its wire, too high for any sea.
    None,
    /// At this height.
    Moon(f32),
    /// In the hands of somebody afloat, whose feet are at the first height and the moon at the second:
    /// they rise with the sea, so what counts is how they hold it.
    Afloat(f32, f32),
    /// In the boat to the bridge, or the sky is torn: it stays up.
    Through,
}

/// The height of the sea.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tide {
    /// Where it stands.
    pub level: f32,
    /// How fast it rises.
    pub speed: f32,
}

impl Default for Tide {
    fn default() -> Self {
        Self {
            level: REST,
            speed: 0.0,
        }
    }
}

impl Tide {
    /// Puts it at `level`, while the tank fills.
    pub fn fill(&mut self, dt: f32, level: f32) {
        self.speed = (level - self.level) / dt;
        self.level = level;
    }

    /// Moves on by `dt`. `floor` is what the player stands on, unless that floats.
    pub fn step(&mut self, dt: f32, pull: Pull, floor: Option<f32>) {
        let to = match pull {
            Pull::None => REST,
            Pull::Moon(at) => at - UNDER,
            Pull::Afloat(feet, moon) => {
                let up = moon - feet - CARRIED;
                let wish = up - up.clamp(-WISH, WISH);
                self.level + (wish * 1.6).clamp(-0.36, 0.36)
            }
            Pull::Through => HIGH,
        }
        .clamp(REST, HIGH);
        let pull = (to - self.level) * SPRING.0 - self.speed * SPRING.1;
        self.speed = (self.speed + pull * dt).clamp(-FASTEST.1, FASTEST.0);
        let before = self.level;
        self.level += self.speed * dt;
        // It makes way for whoever walks down into it.
        let most = floor.map_or(HIGH + 0.1, |floor| (floor + WASH).max(REST));
        let least = REST - 0.06;
        if self.level > most {
            self.level = most.max(before - YIELDS * dt);
            self.speed = self.speed.min(0.0);
        } else if self.level < least {
            self.level = least;
            self.speed = self.speed.max(0.0);
        }
    }
}

/// How high the moon counts, given where it is: what hangs in the air is at the height of a hand, and
/// what has its weight lies on the floor under that.
pub fn height(at: Vec3, weightless: bool) -> f32 {
    if weightless { at.y } else { at.y + 0.95 }
}

/// How high the moon counts that a tracked hand holds at `at`, over feet at `feet`.
pub fn in_hand(at: f32, feet: f32) -> f32 {
    let up = at - feet - CARRIED;
    at - up.clamp(-HANGS.0, HANGS.1)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(tide: &mut Tide, seconds: f32, rate: f32, pull: Pull, floor: Option<f32>) {
        for _ in 0..(seconds * rate) as u32 {
            tide.step(1.0 / rate, pull, floor);
        }
    }

    #[test]
    fn a_hand_that_hangs_down_does_not_pull_the_sea_down() {
        for at in [0.45, 0.65, 0.80, 1.24, 1.55] {
            assert!(
                (in_hand(2.0 + at, 2.0) - (2.0 + CARRIED)).abs() < 1e-4,
                "{at}"
            );
        }
        assert!(in_hand(4.0, 2.0) > 2.0 + CARRIED + 0.3);
        assert!(in_hand(2.1, 2.0) < 2.0 + CARRIED - 0.2);
    }

    #[test]
    fn it_climbs_after_the_moon_and_stops_under_the_landing() {
        for rate in [60.0, 120.0] {
            let mut tide = Tide::default();
            let feet = 2.8;
            run(&mut tide, 8.0, rate, Pull::Moon(feet + CARRIED), Some(feet));
            assert!((tide.level - (feet + CARRIED - UNDER)).abs() < 0.02);
            assert!(tide.level < feet, "the landing stays dry");
        }
    }

    #[test]
    fn it_never_comes_up_to_anybodys_waist() {
        let mut tide = Tide::default();
        run(&mut tide, 9.0, 60.0, Pull::Moon(9.0), None);
        assert!(tide.level > HIGH - 0.05);
        // Down the stairs and into the tank with it.
        for step in 0..200 {
            let feet = 4.2 - 5.5 * step as f32 / 200.0;
            tide.step(1.0 / 60.0, Pull::Moon(9.0), Some(feet));
            assert!(tide.level <= (feet + WASH).max(REST) + 0.05);
        }
    }

    #[test]
    fn afloat_it_stays_until_the_moon_is_held_high_or_low() {
        let mut tide = Tide::default();
        for (hold, up) in [(0.05, 0.0), (0.7, 1.0), (0.0, 0.0), (-0.6, -1.0)] {
            let before = tide.level;
            for _ in 0..180 {
                let feet = tide.level + 0.15;
                tide.step(1.0 / 60.0, Pull::Afloat(feet, feet + CARRIED + hold), None);
            }
            let by = tide.level - before;
            if up == 0.0 {
                assert!(by.abs() < 0.25, "{hold}: {by}");
            } else {
                assert!(by * up > 0.4, "{hold}: {by}");
            }
        }
    }
}
