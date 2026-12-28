//! The way of the last slide, and how fast it goes where.
//!
//! It is laid out in plan as straights and arcs like the slides of the first lap, and its height is
//! given for itself: from the height of the clouds down a hillside to the sea. Everything on the way is told by metres
//! along it: [`way`] has the [`Stops`].

use std::sync::LazyLock;

use relic::prelude::*;

use super::mist::{HIDES, MISSES};
#[cfg(test)]
use crate::input::Input;
use crate::interact::spec::Pose3;
use crate::links::meshkit::smooth;
#[cfg(test)]
use crate::links::rail::Rider;
use crate::links::rail::{Pace, Rail, RideSpec};
use crate::links::slides::course::Course;
use crate::zones::{landing, sun_from_there};

/// A piece of the way in plan.
#[derive(Clone, Copy, Debug)]
enum Leg {
    /// So many metres straight on.
    On(f32),
    /// Round an arc of this radius by so many degrees, to the right if more than nothing.
    Round(f32, f32),
}

use Leg::{On, Round};

impl Leg {
    fn long(self) -> f32 {
        match self {
            On(metres) => metres,
            Round(radius, turn) => radius * turn.abs().to_radians(),
        }
    }
}

/// Everything, in plan, and what each leg ends at.
const LEGS: [Leg; 9] = [
    On(20.0), // the mouth of the tube
    On(22.0), // the first bend
    // Down through the mushrooms, from one side of the valley to the other and back.
    Round(60.0, 44.0),
    Round(60.0, -88.0),
    Round(60.0, 88.0),
    Round(60.0, -44.0),
    On(72.0), // the river has gone over into the sea
    On(10.0), // out on the open sea
    On(22.0), // the shallows, and there one gets up
];

/// How far it is in plan to the end of leg `n`.
fn end(n: usize) -> f32 {
    LEGS[..=n].iter().map(|leg| leg.long()).sum()
}

/// Places along the way, in metres along the rail.
#[derive(Clone, Copy, Debug)]
pub struct Stops {
    pub mouth: f32,
    /// Where the bends begin; where the river has gone furthest to the one side and to the other; where it
    /// goes over into the last of them; and where they end.
    pub bends: [f32; 5],
    /// Where the river has gone over into the sea; from where on it is the sea of the last door; and where one gets
    /// into the room of that.
    pub sea: f32,
    pub tail: f32,
    pub end: f32,
}

impl Stops {
    fn plan() -> Self {
        Self {
            mouth: end(0),
            bends: [
                end(1),
                0.5 * (end(2) + end(3)),
                0.5 * (end(3) + end(4)),
                end(4),
                end(5),
            ],
            sea: end(6),
            tail: end(7),
            end: end(8),
        }
    }

    fn map(self, to: impl Fn(f32) -> f32) -> Self {
        Self {
            mouth: to(self.mouth),
            bends: self.bends.map(&to),
            sea: to(self.sea),
            tail: to(self.tail),
            end: to(self.end),
        }
    }
}

/// What `keys` say at `at`: straight from one to the next.
pub fn along(keys: &[(f32, f32)], at: f32) -> f32 {
    let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
        return 0.0;
    };
    if at <= first.0 {
        return first.1;
    }
    (keys.windows(2))
        .find(|pair| at <= pair[1].0)
        .map_or(last.1, |pair| {
            let ((a, from), (b, to)) = (pair[0], pair[1]);
            from + (to - from) * ((at - a) / (b - a).max(1e-4)).clamp(0.0, 1.0)
        })
}

/// How far a change of the gradient reaches to either side, metres in plan.
const EASES: f32 = 22.0;
/// The fall of the tube at the start: every ride out of Terminus begins with the same straight.
const FALL: f32 = 0.1;

/// How high it starts: so high that the whole river lies below, down to the sea.
const HIGH: f32 = 74.0;
/// How high the way is over the sea, and that over nothing.
pub const LEVEL: f32 = 3.0;

/// How high the way is, by metres in plan.
fn heights(stops: &Stops) -> [(f32, f32); 8] {
    // Steep at first and then less and less, or the river would hide itself.
    let level = 30.0;
    [
        (-100.0, HIGH + 100.0 * FALL),
        (level, HIGH - level * FALL),
        (level + 54.0, 48.5),
        (stops.bends[1], 37.0),
        (stops.bends[2], 22.0),
        (stops.bends[3], 12.5),
        (stops.bends[4], 6.0),
        // Its last metres are as level as the sea is.
        (stops.sea - EASES - 20.0, LEVEL),
    ]
}

/// The height `s` metres on in plan.
fn high(keys: &[(f32, f32)], s: f32) -> f32 {
    // The mean over a hat: the gradient changes softly, and so does how fast it does.
    const STEPS: i32 = 14;
    let (mut sum, mut weight) = (0.0, 0.0);
    for k in -STEPS..=STEPS {
        let w = (STEPS + 1 - k.abs()) as f32;
        sum += w * along(keys, s + k as f32 * EASES / STEPS as f32);
        weight += w;
    }
    sum / weight
}

/// The whole way.
pub struct Way {
    pub rail: Rail,
    pub stops: Stops,
}

/// How fast it goes where: metres along the rail, metres per second.
fn paces(stops: &Stops) -> [(f32, f32); 8] {
    [
        (0.0, 4.5),
        (stops.mouth + 20.0, 8.0),
        (stops.bends[0] + 50.0, 12.5),
        (stops.bends[2], 12.5),
        (stops.bends[4], 11.0),
        (stops.sea - 8.0, 7.5),
        // Slower and slower, until one stands.
        (stops.tail, 5.0),
        (stops.end, 1.6),
    ]
}

/// How it is ridden.
pub fn spec(way: (&Rail, &Stops), radius: f32) -> RideSpec {
    let (rail, stops) = way;
    let length = rail.length();
    let pace = paces(stops).map(|(at, speed)| Pace {
        at: at / length,
        speed,
    });
    let mut spec = RideSpec::slide(radius).with_pace(&pace);
    spec.level = true;
    // One comes to rest as one's feet do, and there is no pool to fall into.
    spec.min_speed = 1.0;
    spec.splash = 4.0;
    // On a river nothing shakes.
    spec.sway = 0.008;
    spec.bank = 0.5;
    spec
}

/// See [`Way`].
pub fn way() -> &'static Way {
    static WAY: LazyLock<Way> = LazyLock::new(|| {
        let plan = Stops::plan();
        let mut course = Course::start(Vec3::ZERO, 90.0);
        for leg in LEGS {
            course = match leg {
                On(metres) => course.straight(metres, 0.0),
                Round(radius, turn) => course.arc(radius, turn, 0.0),
            };
        }
        let flat = course.finish();
        let keys = heights(&plan);
        let mut points = Vec::with_capacity(flat.len());
        // How far each of them is in plan, and along the rail.
        let mut far: Vec<(f32, f32)> = Vec::with_capacity(flat.len());
        for (i, p) in flat.iter().enumerate() {
            let at = p.with_y(high(&keys, far.last().map_or(0.0, |f| f.0)));
            let (on, up) = match i.checked_sub(1) {
                Some(before) => {
                    let on = far[before].0 + flat[before].distance(*p);
                    (on, at.with_y(high(&keys, on)))
                }
                None => (0.0, at),
            };
            let run = (points.last()).map_or(0.0, |last: &Vec3| far[i - 1].1 + last.distance(up));
            points.push(up);
            far.push((on, run));
        }
        let to = |s: f32| along(&far, s);
        let stops = plan.map(to);
        // The middle of the bends is the middle of the scene.
        let middle = {
            let rail = Rail::from_curve(&CatmullRomCurve::new(points.clone()), 0.3);
            rail.position(stops.bends[2])
        };
        for p in &mut points {
            *p -= middle.with_y(0.0);
        }
        let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3).upright();
        Way { rail, stops }
    });
    &WAY
}

impl Way {
    /// Half the width of the water at `s`.
    pub fn half(&self, s: f32) -> f32 {
        let stops = &self.stops;
        along(
            &[
                (stops.mouth, 0.95),
                (stops.mouth + 26.0, 1.6),
                (stops.bends[0] + 50.0, 2.9),
                (stops.bends[4] - 10.0, 3.2),
                (stops.sea - 52.0, 4.1),
                (stops.sea - 36.0, 6.0),
                (stops.sea - 22.0, 8.8),
                (stops.sea, 14.0),
            ],
            s,
        )
    }

    /// How far everything has lost its colours at `s`: nothing at first, and all of it before the door. It takes nearly
    /// all of the way, so that there is no moment at which one could see it happen.
    pub fn pale(&self, s: f32) -> f32 {
        let stops = &self.stops;
        along(
            &[
                (stops.bends[0] + 30.0, 0.0),
                (stops.bends[2], 0.26),
                (stops.bends[4], 0.56),
                (stops.sea - 20.0, 0.80),
                (stops.tail, 0.95),
                (stops.end - 7.0, 1.0),
            ],
            s,
        )
    }

    /// Where the last door stands, so far beyond the end of the ride that this is where one comes into its room.
    pub fn door(&self) -> Pose3 {
        let gate = landing();
        let end = self.rail.length();
        let angle = |way: Vec3| way.x.atan2(way.z);
        let turn = Quat::from_rotation_y(angle(self.rail.tangent(end)) - angle(gate.through));
        Pose3::new(self.rail.position(end) - turn * gate.middle, turn)
    }

    /// Towards where the sun of the last door has just come up, a little to the right of the way one goes there.
    pub fn dawn(&self) -> Vec3 {
        self.door().rotation * sun_from_there()
    }

    /// How far everything is as it is before the last door, `0.0..=1.0`.
    pub fn near(&self, s: f32) -> f32 {
        smooth(self.stops.bends[4] - 22.0, self.stops.end - 7.0, s)
    }

    /// How much of the river there still is in the sea, `0.0..=1.0`: it goes while one comes to where it ends.
    pub fn runs_on(&self, s: f32) -> f32 {
        smooth(self.stops.tail + 9.0, self.stops.tail + 1.0, s)
    }

    /// How much one sees of what the water does about whoever it carries, `0.0..=1.0`: all of it once there is nothing
    /// else to be seen of the river, and nothing any more when one has come to rest.
    pub fn ripples(&self, s: f32) -> f32 {
        let stops = &self.stops;
        smooth(stops.sea - 40.0, stops.sea - 14.0, s) * smooth(stops.end - 4.5, stops.tail + 3.0, s)
    }

    /// How fast one goes at `s`, in metres per second.
    pub fn speed(&self, s: f32) -> f32 {
        along(&paces(&self.stops), s)
    }

    /// How far the mist has taken the valley, `0.0..=1.0`.
    pub fn leaves(&self, s: f32) -> f32 {
        let stops = &self.stops;
        // It rises where one has just been, and slowly at first.
        along(
            &[
                (stops.sea - MISSES - 0.01, 0.0),
                (stops.sea - MISSES, 0.06),
                (stops.tail + 2.0, 0.66),
                (stops.tail + 9.0, HIDES),
                (stops.end - 7.0, 1.0),
            ],
            s,
        )
    }

    /// The river at `s`: its middle on the water, the way it goes in plan, and what is to the right of
    /// that.
    pub fn water(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let on = self.rail.tangent(s).with_y(0.0).normalize_or(Vec3::Z);
        (
            self.rail.position(s) - Vec3::Y * UNDER,
            on,
            on.cross(Vec3::Y),
        )
    }
}

/// How far the water lies under the rail, which is the middle of the tube.
pub const UNDER: f32 = 0.79;

/// The rider's looks: metres on, radians to the left, radians up.
pub fn looks() -> &'static [(f32, f32, f32)] {
    static LOOKS: LazyLock<Vec<(f32, f32, f32)>> = LazyLock::new(|| {
        let s = way().stops;
        let [first, left, right, last, out] = s.bends;
        vec![
            (0.0, 0.0, 0.0),
            // One look says it all.
            (s.mouth - 4.0, 0.0, 0.0),
            (s.mouth + 14.0, -0.03, -0.24),
            (first + 12.0, 0.03, -0.20),
            // Wherever the river goes, one looks a little to where the sun is, and up under the caps.
            (first + 46.0, 0.38, 0.02),
            (left + 4.0, -0.02, 0.12),
            (0.5 * (left + right) + 4.0, -0.36, 0.03),
            (right + 4.0, 0.02, 0.12),
            (last, 0.34, 0.04),
            (out, 0.02, 0.05),
            (s.sea, 0.0, 0.0),
        ]
    });
    &LOOKS
}

#[cfg(test)]
impl Way {
    /// The seconds after which the rider is `s` metres on.
    pub fn when(&self, s: f32) -> f32 {
        /// Seconds and metres of every tenth of a second.
        static CLOCK: LazyLock<Vec<(f32, f32)>> = LazyLock::new(|| {
            let way = way();
            let ride = spec((&way.rail, &way.stops), 0.85);
            let mut rider = Rider::new(&ride);
            let mut clock = vec![(0.0, 0.0)];
            for tick in 1..36_000 {
                rider.step(1.0 / 60.0, &Input::default(), &way.rail, &ride);
                if tick % 6 == 0 {
                    clock.push((tick as f32 / 60.0, rider.s));
                }
                if rider.finished(&way.rail) {
                    break;
                }
            }
            clock
        });
        let after = CLOCK.partition_point(|(_, at)| *at < s);
        CLOCK.get(after).or(CLOCK.last()).map_or(0.0, |c| c.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Not quite a minute, and each act in its time.
    #[test]
    fn every_act_has_its_time() {
        let way = way();
        let s = way.stops;
        for (what, at) in [
            ("mouth", s.mouth),
            ("bends", s.bends[0]),
            ("one side", s.bends[1]),
            ("the other", s.bends[2]),
            ("last bend", s.bends[3]),
            ("out", s.bends[4]),
            ("sea", s.sea),
            ("tail", s.tail),
            ("end", s.end),
        ] {
            let p = way.rail.position(at);
            println!("{what:>12} {at:7.1} m {:6.1} s   {p:.0}", way.when(at));
        }
        assert!((way.rail.length() - s.end).abs() < 2.0);
        assert!((48.0..58.0).contains(&way.when(s.end)));
        let down = way.when(s.bends[4]) - way.when(s.bends[0]);
        assert!((20.0..27.0).contains(&down), "{down}");
        // Nothing but water, but not for long: from where the rims have left the picture.
        let still = way.when(s.end) - way.when(s.sea);
        assert!((9.0..14.0).contains(&still), "{still}");
        assert!((way.rail.position(s.sea).y - way.rail.position(s.tail).y).abs() < 0.02);
        // The river only ever goes down.
        for k in 0..way.rail.length() as u32 {
            let (a, b) = (
                way.rail.position(k as f32),
                way.rail.position(k as f32 + 1.0),
            );
            assert!(b.y <= a.y + 1e-3, "it goes up at {k}");
        }
    }

    /// Nobody has to hold on: neither in the bends nor over the brows, and the view turns slowly.
    #[test]
    fn it_is_a_soft_ride() {
        let way = way();
        let ride = spec((&way.rail, &way.stops), 0.85);
        let mut rider = Rider::new(&ride);
        let dt = 1.0 / 60.0;
        let mut last: Option<(Vec3, f32)> = None;
        let mut worst = (0.0_f32, 0.0_f32, 0.0_f32);
        while !rider.finished(&way.rail) {
            rider.step(dt, &Input::default(), &way.rail, &ride);
            // Over half a metre: the rail itself is of straight pieces.
            let climbs = (way.rail.position(rider.s + 1.0).y - way.rail.position(rider.s - 1.0).y)
                * 0.5
                * rider.speed;
            let on = (way.rail.position(rider.s + 1.0) - way.rail.position(rider.s - 1.0))
                .with_y(0.0)
                .normalize();
            if let Some((was, climbed)) = last {
                worst.0 = worst.0.max(on.angle_between(was) / dt);
                worst.1 = worst.1.max((climbs - climbed).abs() / dt);
                worst.2 = worst.2.max(rider.speed);
            }
            last = Some((on, climbs));
        }
        println!(
            "turn {} deg/s, lift {} m/s2, {} m/s",
            worst.0.to_degrees(),
            worst.1,
            worst.2
        );
        assert!(worst.0.to_degrees() < 24.0, "{worst:?}");
        assert!(worst.1 < 2.6, "{worst:?}");
    }

    /// When one comes into the room of the door, everything is as it is there, and the valley is gone.
    #[test]
    fn in_the_end_there_is_only_the_sea() {
        let way = way();
        let s = &way.stops;
        assert_eq!((way.near(s.bends[3]), way.leaves(s.sea - 20.0)), (0.0, 0.0));
        assert_eq!((way.near(s.end - 7.0), way.leaves(s.end - 7.0)), (1.0, 1.0));
        assert_eq!(
            (way.runs_on(s.end - 5.0), way.ripples(s.end - 4.0)),
            (0.0, 0.0)
        );
        let door = way.door();
        let (at, on) = (way.rail.position(s.end), way.rail.tangent(s.end));
        let ahead = door.position - at;
        assert!(ahead.with_y(0.0).normalize().dot(on) > 0.999, "{ahead}");
        assert!((17.0..20.0).contains(&ahead.length()), "{ahead}");
    }

    /// The evening turns into that morning so slowly that there is no moment at which one could see it.
    #[test]
    fn the_light_goes_over_unseen() {
        let way = way();
        let s = &way.stops;
        let (mut most, mut all) = ([0.0_f32; 2], 0);
        for from in s.mouth as u32..s.end as u32 {
            let from = from as f32;
            let time = (way.when(from + 6.0) - way.when(from)).max(0.1);
            let gone =
                [Way::pale, Way::near].map(|of| (of(way, from + 6.0) - of(way, from)) / time);
            most = [0, 1].map(|k| most[k].max(gone[k]));
            all += 1;
        }
        println!("at most {most:?} a second, over {all} m");
        assert!(most[0] < 0.06 && most[1] < 0.13, "{most:?}");
    }

    /// The eye is looked after for, not thrown about.
    #[test]
    fn the_looks_are_slow() {
        let way = way();
        for pair in looks().windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let time = way.when(b.0) - way.when(a.0);
            assert!(time > 0.0, "{pair:?}");
            let turns = (b.1 - a.1).hypot(b.2 - a.2) * 1.5 / time;
            assert!(turns.to_degrees() < 62.0, "{pair:?} {}", turns.to_degrees());
        }
    }
}
