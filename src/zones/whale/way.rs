//! Where the whale swims: her round of the hall, and the way along the deck that she takes when she
//! is called. The two are one over the right half of the hall, like a line and its siding, and
//! both are measured in laps from the far right: far side, left, near side.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::roof;

/// Middle of her round and the half axes of it.
pub const MIDDLE: Vec3 = Vec3::new(2.2, 5.75, 0.0);
pub const ROUND: (f32, f32) = (7.2, 5.8);
/// Where on the way along the deck she lies, in laps.
pub const BERTH: f32 = 0.551;
/// The last point where she can still turn in to it.
pub const TURNS_IN: f32 = 0.27;
/// Where the way along the deck leaves her round, and where it is one with it again.
pub const PARTS: (f32, f32) = (0.15, 0.86);
/// How far under the beams the rail of 1988 ran, which she hung from then.
pub const RAIL: f32 = 0.13;

/// How far the way along the deck is from her round, at even steps of a lap, as the control points
/// of a cubic spline. Fitted so that she lies straight beside the rail and bends nowhere more than
/// on her round.
const OFF: [Vec3; 20] = [
    Vec3::ZERO,
    Vec3::ZERO,
    Vec3::ZERO,
    Vec3::ZERO,
    Vec3::ZERO,
    Vec3::new(-0.17, 0.00, -0.36),
    Vec3::new(-1.40, 0.12, -0.67),
    Vec3::new(-2.62, 0.28, -0.56),
    Vec3::new(-3.37, 0.42, 0.11),
    Vec3::new(-3.38, 0.50, 0.83),
    Vec3::new(-3.15, 0.53, 0.91),
    Vec3::new(-3.64, 0.53, 1.17),
    Vec3::new(-4.17, 0.48, 1.28),
    Vec3::new(-4.31, 0.36, 2.22),
    Vec3::new(-3.27, 0.20, 2.99),
    Vec3::new(-1.45, 0.06, 2.60),
    Vec3::new(-0.11, 0.00, 1.17),
    Vec3::ZERO,
    Vec3::ZERO,
    Vec3::ZERO,
];

/// Her round, `lap` of the way along it.
fn round(lap: f32) -> Vec3 {
    let a = lap * TAU;
    // A little squarer than an ellipse, so it uses the corners; it dips on the near side.
    let square = 1.0 + 0.035 * (1.0 - (4.0 * a).cos()) * 0.5;
    MIDDLE
        + Vec3::new(
            ROUND.0 * a.cos() * square,
            0.16 * (a + 0.6).sin() + 0.10 * (2.0 * a + 1.0).sin(),
            -ROUND.1 * a.sin() * square,
        )
}

fn off(lap: f32) -> Vec3 {
    let f = lap.rem_euclid(1.0) * OFF.len() as f32;
    let (i, t) = (f as usize, f.fract());
    let at = |k: usize| OFF[(i + k + OFF.len() - 1) % OFF.len()];
    let (t2, t3) = (t * t, t * t * t);
    (at(0) * (1.0 - t).powi(3)
        + at(1) * (3.0 * t3 - 6.0 * t2 + 4.0)
        + at(2) * (3.0 * t2 - 3.0 * t3 + 3.0 * t + 1.0)
        + at(3) * t3)
        / 6.0
}

/// Where the rail is over `p`.
pub fn rail(p: Vec3) -> Vec3 {
    p.with_y(roof::soffit(p.x) - RAIL)
}

/// One of the ways between the two: her round at `0.0`, along the deck at `1.0`.
#[derive(Clone, Copy, Debug)]
pub struct Way(pub f32);

impl Way {
    /// The point `lap` of the way along it.
    pub fn at(self, lap: f32) -> Vec3 {
        round(lap) + off(lap) * self.0
    }

    /// How far it goes there, in metres per lap.
    pub fn slope(self, lap: f32) -> Vec3 {
        const H: f32 = 1.0 / 512.0;
        (self.at(lap + H) - self.at(lap - H)) / (2.0 * H)
    }

    /// `lap`, so many `metres` further on.
    pub fn on(self, lap: f32, metres: f32) -> f32 {
        let half = lap + 0.5 * metres / self.slope(lap).length().max(1.0);
        lap + metres / self.slope(half).length().max(1.0)
    }
}

const CUTS: usize = 128;

/// The way along the deck, measured out.
#[derive(Clone, Debug)]
pub struct Siding {
    gone: [f32; CUTS + 1],
}

impl Default for Siding {
    fn default() -> Self {
        let mut gone = [0.0; CUTS + 1];
        for k in 0..CUTS {
            let middle = (k as f32 + 0.5) / CUTS as f32;
            gone[k + 1] = gone[k] + Way(1.0).slope(middle).length() / CUTS as f32;
        }
        Self { gone }
    }
}

impl Siding {
    fn gone(&self, lap: f32) -> f32 {
        let f = lap.rem_euclid(1.0) * CUTS as f32;
        let i = (f as usize).min(CUTS - 1);
        self.gone[i] + (self.gone[i + 1] - self.gone[i]) * (f - i as f32)
    }

    /// Metres from `lap` to the berth: up to a whole lap, and a little less than none once there.
    pub fn left(&self, lap: f32) -> f32 {
        let left = self.gone(BERTH) - self.gone(lap);
        if left < -0.5 {
            left + self.gone[CUTS]
        } else {
            left
        }
    }
}

#[cfg(test)]
mod check {
    use super::*;

    /// On neither way, nor between them, does she have to bend more than on her round.
    #[test]
    fn no_way_is_sharper_than_her_round() {
        for aside in [0.0, 0.25, 0.5, 0.75, 1.0] {
            let way = Way(aside);
            for k in 0..400 {
                let lap = k as f32 / 400.0;
                let (a, b) = (way.slope(lap), way.slope(way.on(lap, 0.5)));
                let turn = a.normalize().angle_between(b.normalize()) / 0.5;
                assert!(turn < 1.0 / 4.0, "{turn} a metre at {lap}, {aside} aside");
            }
        }
    }

    #[test]
    fn the_siding_runs_beside_the_deck_and_joins_her_round() {
        for lap in [0.0, 0.1, 0.15, 0.9, 0.97] {
            assert_eq!(Way(1.0).at(lap), Way(0.0).at(lap));
        }
        let (at, on) = (Way(1.0).at(BERTH), Way(1.0).slope(BERTH).normalize());
        assert!(
            (at.x + 8.38).abs() < 0.03 && (at.z - 3.0).abs() < 0.1,
            "{at}"
        );
        assert!(on.z > 0.995, "{on}");
    }

    #[test]
    fn what_is_left_to_the_berth_runs_out() {
        let siding = Siding::default();
        let mut last = siding.left(BERTH + 0.05);
        assert!((45.0..52.0).contains(&last), "{last}");
        for k in 1..200 {
            let left = siding.left(BERTH + 0.05 + 0.95 * k as f32 / 200.0);
            assert!(left < last, "{left} after {last}");
            last = left;
        }
        assert!(siding.left(BERTH).abs() < 1e-3);
        assert!(siding.left(BERTH + 0.005) < 0.0);
    }
}
