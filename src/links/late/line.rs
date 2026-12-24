//! The way of the last tram, and its clock.
//!
//! It leaves the shed in the direction of the first lap, but not from the ground: the shed hangs among the
//! stars by then, and where the tunnel lets go of the car (`passage.rs`) the valley is far below. So it goes
//! round to the left over the edge of the valley, past the greenhouse and the observatory, which both
//! lie on the passenger's side, into the cloud over the summit and on along the top of it.
//!
//! What happens on the way goes by the [`Clock`]: seconds since the car began to move, worked out
//! from how far it has come. So it comes to the same at 60 pictures a second and at 120, and is all
//! there again if the ride is started over.

use std::sync::LazyLock;

use relic::prelude::*;

use crate::input::Input;
use crate::links::rail::{Rail, RideSpec, Rider};
use crate::links::slides::course::Course;
use crate::links::tram;

/// Metres per second, once it goes.
pub(super) const CRUISE: f32 = 10.0;

/// Metres straight on, as on the first lap.
const STRAIGHT: f32 = 25.0;

/// Where there are rails again: where the mouth of the tunnel stays behind.
pub(super) const RAILS: f32 = 116.0;

/// How high the rails are over the yard after so many metres, joined by straight grades that
/// [`eased`] rounds off.
const HEIGHTS: [(f32, f32); 11] = [
    (0.0, 28.0),
    (70.0, 28.0),
    (110.0, 30.0),
    (150.0, 37.5),
    (190.0, 50.5),
    (230.0, 65.0),
    (262.0, 71.0),
    (290.0, 73.5),
    (318.0, 77.0),
    (398.0, TOP),
    (2000.0, TOP),
];

/// How high over the yard it runs along the top of the cloud.
const TOP: f32 = 107.0;

/// Its whole length, metres.
const LONG: f32 = 936.0;

/// The height `s` metres on, with grades that change over some forty metres.
fn eased(s: f32) -> f32 {
    let straight = |s: f32| {
        let s = s.max(0.0);
        let pair = HEIGHTS
            .windows(2)
            .find(|pair| s <= pair[1].0)
            .unwrap_or(&HEIGHTS[HEIGHTS.len() - 2..]);
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        from + (to - from) * ((s - a) / (b - a)).clamp(0.0, 1.0)
    };
    // The mean over a hat: twice as smooth as the mean over a box.
    const REACH: i32 = 10;
    let (mut sum, mut weight) = (0.0, 0.0);
    for k in -REACH..=REACH {
        let w = (REACH + 1 - k.abs()) as f32;
        sum += w * straight(s + k as f32 * 2.0);
        weight += w;
    }
    sum / weight
}

/// The middle of the track, about a metre between two points.
fn track() -> Vec<Vec3> {
    let start = tram::rail().position(0.0) - Vec3::Z * tram::SEAT;
    let plan = Course::start(start, 0.0)
        .straight(STRAIGHT, 0.0)
        // Out over the edge of the valley and back round it, first gently, then more.
        .arc(60.0, -20.0, 0.0)
        .arc(46.0, -110.0, 0.0)
        .arc(70.0, -24.0, 0.0)
        // Past the greenhouse, and the other way round past the observatory.
        .straight(30.0, 0.0)
        .arc(75.0, 30.0, 0.0)
        .straight(700.0, 0.0)
        .finish();
    let mut points = Vec::new();
    let mut s = 0.0;
    for (index, p) in plan.iter().enumerate() {
        if index > 0 {
            s += plan[index - 1].distance(*p);
        }
        if s > LONG {
            break;
        }
        points.push(p.with_y(start.y + eased(s)));
    }
    points
}

/// The middle of the track.
pub(super) fn middle() -> &'static Rail {
    static RAIL: LazyLock<Rail> =
        LazyLock::new(|| Rail::from_curve(&CatmullRomCurve::new(track()), 0.5).upright());
    &RAIL
}

/// The way of the passenger's seat.
pub(super) fn seat() -> &'static Rail {
    static RAIL: LazyLock<Rail> = LazyLock::new(|| {
        let track = track();
        let last = track.len() - 1;
        let seat = (0..=last)
            .map(|i| {
                let along = track[(i + 1).min(last)] - track[i.saturating_sub(1)];
                let right = along.with_y(0.0).cross(Vec3::Y).normalize_or(Vec3::Z);
                track[i] + right * tram::SEAT
            })
            .collect();
        Rail::from_curve(&CatmullRomCurve::new(seat), 0.5).upright()
    });
    &RAIL
}

/// The middle of the car on the rails for a passenger who has come as far as `progress`, and the way
/// it goes, which is level.
pub(super) fn car(progress: f32) -> (Vec3, Vec3) {
    let rail = seat();
    let s = progress.clamp(0.0, 1.0) * rail.length();
    let (_, right, _) = rail.level_frame(s);
    (
        rail.position(s) - right * tram::SEAT,
        Vec3::Y.cross(right).normalize_or(Vec3::NEG_Z),
    )
}

/// How far about `Y` something turned by `turn` is from looking along `-Z`.
pub(super) fn heading(turn: Quat) -> f32 {
    let way = turn * Vec3::NEG_Z;
    (-way.x).atan2(-way.z)
}

/// Tells the seconds of the ride from how far it has come, and the other way round.
#[derive(Clone, Debug)]
pub(super) struct Clock {
    /// How far it has come after each quarter of a second, as fractions of the ride.
    at: Vec<f32>,
}

impl Clock {
    /// Seconds between two entries.
    const EVERY: f32 = 0.25;

    /// Rides along `rail` once and looks at the watch.
    pub(super) fn of(rail: &Rail, spec: &RideSpec) -> Self {
        const STEPS: u32 = 30;
        let mut rider = Rider::new(spec);
        let mut at = vec![0.0];
        while !rider.finished(rail) && at.len() < 2000 {
            for _ in 0..STEPS {
                let dt = Self::EVERY / STEPS as f32;
                rider.step(dt, &Input::default(), rail, spec);
            }
            at.push(rider.progress(rail));
        }
        Self { at }
    }

    /// Seconds since the start for somebody who has come as far as `progress`.
    pub(super) fn seconds(&self, progress: f32) -> f32 {
        let next = self.at.partition_point(|at| *at < progress);
        if next == 0 {
            return 0.0;
        }
        let Some(after) = self.at.get(next) else {
            return self.lasts();
        };
        let before = self.at[next - 1];
        let part = (progress - before) / (after - before).max(1e-7);
        (next as f32 - 1.0 + part) * Self::EVERY
    }

    /// How far the ride has come after so many `seconds`, `0.0..=1.0`.
    pub(super) fn progress(&self, seconds: f32) -> f32 {
        let k = (seconds / Self::EVERY).clamp(0.0, (self.at.len() - 1) as f32);
        let (a, part) = (k as usize, k.fract());
        let before = self.at[a];
        before + (self.at.get(a + 1).unwrap_or(&before) - before) * part
    }

    /// Seconds from the first moment to the last.
    pub(super) fn lasts(&self) -> f32 {
        (self.at.len() - 1) as f32 * Self::EVERY
    }
}

/// The clock of the ride as it is.
pub(super) fn clock() -> &'static Clock {
    static CLOCK: LazyLock<Clock> = LazyLock::new(|| Clock::of(seat(), &super::spec()));
    &CLOCK
}

/// What `keys` say at `t`: pairs of a second and a value, in order, eased from one to the next.
pub(in crate::links) fn along(keys: &[(f32, f32)], t: f32) -> f32 {
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
        return 0.0;
    };
    if t <= first.0 {
        return first.1;
    }
    for pair in keys.windows(2) {
        let ((a, from), (b, to)) = (pair[0], pair[1]);
        if t <= b {
            return from + (to - from) * crate::links::meshkit::smooth(a, b, t);
        }
    }
    last.1
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::links::hill::{self, OBSERVATORY};

    fn clock() -> Clock {
        Clock::of(seat(), &super::super::spec())
    }

    #[test]
    fn it_starts_over_the_rails_of_the_first_lap_and_is_level_at_both_ends() {
        let (new, old) = (seat(), tram::rail());
        for s in [0.0, 5.0, 12.0] {
            let off = (new.position(s) - old.position(s)).with_y(0.0).length();
            assert!(off < 0.06, "{off} m off after {s} m");
        }
        assert!(new.tangent(2.0).y.abs() < 1e-3);
        assert!(new.tangent(new.length() - 60.0).y.abs() < 1e-3);
    }

    /// Nobody has to hold on: neither a jerk upwards nor a sharp bend.
    #[test]
    fn it_is_a_soft_ride() {
        let rail = seat();
        for k in 4..(rail.length() / 2.0) as u32 - 4 {
            let s = k as f32 * 2.0;
            let grade = |s: f32| rail.tangent(s).y;
            // Metres per second squared at full speed.
            let lift = (grade(s + 2.0) - grade(s - 2.0)) / 4.0 * CRUISE * CRUISE;
            assert!(lift.abs() < 1.6, "{lift} m/s² upwards after {s} m");
            let turn = (rail.turn(s) * CRUISE).to_degrees();
            assert!(turn.abs() < 14.0, "{turn}°/s after {s} m");
        }
    }

    #[test]
    fn it_lasts_about_a_hundred_seconds_and_the_clock_runs_both_ways() {
        let clock = clock();
        assert!((95.0..105.0).contains(&clock.lasts()), "{}", clock.lasts());
        for t in [0.0, 3.1, 20.0, 47.3, 80.0] {
            let back = clock.seconds(clock.progress(t));
            assert!((back - t).abs() < 0.02, "{t} came back as {back}");
        }
    }

    /// Clear of the ground and of everything that stands on it.
    #[test]
    fn it_flies_over_the_hill_and_by_the_dome() {
        let rail = middle();
        let mut nearest = f32::MAX;
        for k in 0..(rail.length() / 2.0) as u32 {
            let s = k as f32 * 2.0;
            let p = rail.position(s);
            let over = p.y - hill::ground(p.x, p.z);
            assert!(over > 0.1, "{over} m over the ground after {s} m");
            if s > 140.0 && s < 380.0 {
                assert!(over > 12.0, "{over} m over the ground after {s} m");
            }
            let aside = (p - OBSERVATORY).with_y(0.0).length();
            nearest = nearest.min(aside);
        }
        assert!((16.0..30.0).contains(&nearest), "{nearest} m from the dome");
    }
}
