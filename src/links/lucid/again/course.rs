//! The way of the last slide, and how fast it goes where.
//!
//! It is laid out in plan as straights and arcs like the slides of the first lap, and its height is
//! given for itself: where the river lies on the hill, where it stands on arches, and where it leaves
//! the ground and climbs. Everything on the way is told by metres along it: [`way`] has the [`Stops`].

use std::sync::LazyLock;

use relic::prelude::*;

#[cfg(test)]
use crate::input::Input;
use crate::links::meshkit::smooth;
#[cfg(test)]
use crate::links::rail::Rider;
use crate::links::rail::{Pace, Rail, RideSpec};
use crate::links::slides::course::Course;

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
const LEGS: [Leg; 22] = [
    On(20.0), // the mouth of the tube
    Round(70.0, 60.0),
    On(40.0), // the slit of the dome
    On(38.0), // out of it by the other side
    On(6.0),
    // Back again, all across the valley.
    Round(42.0, -150.0),
    On(6.0),  // the west gable of the greenhouse
    On(90.0), // its east gable
    On(8.0),
    Round(45.0, -32.0),
    Round(45.0, 32.0),
    On(4.0),  // the west wall of the cinema
    On(42.0), // its east wall
    On(6.0),
    Round(40.0, 125.0), // where the river is widest
    On(135.0),          // where it leaves the ground
    // Through the air it swings, so that one sees it ahead.
    Round(110.0, -55.0),
    Round(110.0, 40.0),
    Round(110.0, -20.0),
    On(44.0), // the rose
    On(36.0), // the mouth of the last tube
    On(15.0),
];

/// How far it is in plan to the end of leg `n`.
fn end(n: usize) -> f32 {
    LEGS[..=n].iter().map(|leg| leg.long()).sum()
}

/// Places along the way, in metres along the rail.
#[derive(Clone, Copy, Debug)]
pub struct Stops {
    pub mouth: f32,
    pub dome: (f32, f32),
    pub nave: (f32, f32),
    pub hall: (f32, f32),
    pub wide: f32,
    pub lift: f32,
    pub rose: f32,
    pub tail: f32,
    pub end: f32,
}

impl Stops {
    fn plan() -> Self {
        Self {
            mouth: end(0),
            dome: (end(2), end(3)),
            nave: (end(6), end(7)),
            hall: (end(11), end(12)),
            wide: end(14),
            lift: end(15),
            rose: end(19),
            tail: end(20),
            end: end(21),
        }
    }

    fn map(self, to: impl Fn(f32) -> f32) -> Self {
        let both = |(a, b)| (to(a), to(b));
        Self {
            mouth: to(self.mouth),
            dome: both(self.dome),
            nave: both(self.nave),
            hall: both(self.hall),
            wide: to(self.wide),
            lift: to(self.lift),
            rose: to(self.rose),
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
const EASES: f32 = 28.0;
/// The fall of the tube at the start: every ride out of Terminus begins with the same straight.
const FALL: f32 = 0.1;

/// How high it starts: so high that one looks out over the dome at all that is to come.
const HIGH: f32 = 118.0;

/// How high the way is, by metres in plan.
fn heights(stops: &Stops) -> [(f32, f32); 12] {
    let level = 44.0;
    [
        (-100.0, HIGH + 100.0 * FALL),
        (level, HIGH - level * FALL),
        // Nearly level all through the dome, whatever the river does before it and after.
        (stops.dome.0 - 14.0, 80.5),
        (stops.dome.0, 80.0),
        (stops.dome.1, 78.0),
        (stops.dome.1 + 14.0, 77.0),
        (stops.nave.0, 45.5),
        (stops.nave.1, 45.0),
        (stops.hall.0, 33.5),
        (stops.hall.1, 33.2),
        (stops.wide, 17.5),
        (stops.lift, 11.5),
    ]
}

/// How high the rose stands: the river comes in on this level, and stays on it.
pub const LEVEL: f32 = 92.0;

/// The height `s` metres on in plan.
fn high(keys: &[(f32, f32)], stops: &Stops, s: f32) -> f32 {
    let straight = |s: f32| {
        if s <= stops.lift {
            along(keys, s)
        } else {
            // It is up in time: the still water in the rose is as high as the river there.
            along(&[(stops.lift, 11.5), (stops.rose - EASES - 2.0, LEVEL)], s)
        }
    };
    // The mean over a hat: the gradient changes softly, and so does how fast it does.
    const STEPS: i32 = 14;
    let (mut sum, mut weight) = (0.0, 0.0);
    for k in -STEPS..=STEPS {
        let w = (STEPS + 1 - k.abs()) as f32;
        sum += w * straight(s + k as f32 * EASES / STEPS as f32);
        weight += w;
    }
    sum / weight
}

/// The whole way.
pub struct Way {
    pub rail: Rail,
    pub stops: Stops,
}

/// How fast it goes where: metres along the rail, metres per second. The ride has no room for more.
fn paces(stops: &Stops) -> [(f32, f32); 12] {
    [
        (0.0, 4.5),
        (stops.mouth + 35.0, 10.0),
        (stops.dome.0, 9.0),
        (0.5 * (stops.dome.1 + stops.nave.0), 14.0),
        (stops.hall.0, 10.5),
        (stops.hall.1 + 4.0, 11.0),
        (stops.hall.1 + 36.0, 13.5),
        (stops.wide, 9.0),
        (stops.lift, 8.5),
        (stops.lift + 60.0, 13.5),
        (stops.rose - 45.0, 12.0),
        (stops.rose + 10.0, 6.2),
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
            let at = p.with_y(high(&keys, &plan, far.last().map_or(0.0, |f| f.0)));
            let (on, up) = match i.checked_sub(1) {
                Some(before) => {
                    let on = far[before].0 + flat[before].distance(*p);
                    (on, at.with_y(high(&keys, &plan, on)))
                }
                None => (0.0, at),
            };
            let run = (points.last()).map_or(0.0, |last: &Vec3| far[i - 1].1 + last.distance(up));
            points.push(up);
            far.push((on, run));
        }
        let to = |s: f32| along(&far, s);
        let stops = plan.map(to);
        // The observatory stands in the middle of the scene.
        let middle = {
            let rail = Rail::from_curve(&CatmullRomCurve::new(points.clone()), 0.3);
            rail.position(0.5 * (stops.dome.0 + stops.dome.1))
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
                // Narrow up there: one looks down past it.
                (stops.dome.0 - 40.0, 1.15),
                (stops.dome.0 - 8.0, 2.2),
                (stops.dome.1 + 10.0, 2.4),
                (stops.nave.0 - 15.0, 4.0),
                (stops.nave.1 + 12.0, 4.0),
                (stops.hall.0 - 5.0, 2.0),
                (stops.hall.1 + 5.0, 2.0),
                (stops.wide, 6.0),
                (stops.rose, 6.0),
            ],
            s,
        )
    }

    /// How far the river lies on the hill at `s`, and does not stand on arches or in the air.
    pub fn grounded(&self, s: f32) -> f32 {
        let stops = &self.stops;
        smooth(stops.nave.0 - 50.0, stops.nave.0 - 22.0, s)
            * smooth(stops.lift + 45.0, stops.lift + 12.0, s)
            * (1.0
                - smooth(stops.hall.0 - 12.0, stops.hall.0 - 1.0, s)
                    * smooth(stops.hall.1 + 12.0, stops.hall.1 + 1.0, s))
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

    /// The place on the river `ahead` metres on from `s` and `aside` to the right.
    pub fn afloat(&self, s: f32, ahead: f32, aside: f32) -> (Vec3, Vec3) {
        let (at, on, right) = self.water(s + ahead);
        (at + right * aside, on)
    }
}

/// How far the water lies under the rail, which is the middle of the tube.
pub const UNDER: f32 = 0.79;

/// The rider's looks: metres on, radians to the left, radians up.
pub fn looks() -> &'static [(f32, f32, f32)] {
    static LOOKS: LazyLock<Vec<(f32, f32, f32)>> = LazyLock::new(|| {
        let s = way().stops;
        vec![
            (0.0, 0.0, 0.0),
            // The rose is ahead and the whole way to it lies below, to the left.
            (s.mouth - 4.0, 0.0, 0.0),
            (s.mouth + 14.0, 0.44, -0.20),
            (s.mouth + 58.0, 0.62, -0.20),
            (s.dome.0 - 6.0, 0.0, 0.08),
            (s.dome.0 + 16.0, -0.25, 0.34),
            (s.dome.1 + 2.0, 0.10, 0.0),
            // Round the valley: the river's next loops, and the rose behind them.
            (s.dome.1 + 34.0, 0.55, -0.12),
            (s.dome.1 + 72.0, 0.12, -0.04),
            (s.nave.0 - 10.0, 0.0, 0.14),
            (s.nave.0 + 40.0, 0.0, 0.26),
            (s.nave.1 + 6.0, 0.0, 0.0),
            (s.hall.0 - 4.0, 0.0, 0.08),
            (s.hall.0 + 16.0, 1.10, 0.14),
            (s.hall.1 - 6.0, 0.90, 0.12),
            (s.hall.1 + 26.0, -0.60, -0.02),
            (s.wide + 4.0, -0.22, 0.03),
            (s.wide + 40.0, 0.06, 0.06),
            (s.wide + 78.0, 0.12, 0.36),
            (s.lift + 30.0, 0.24, 0.18),
            (s.lift + 100.0, -0.10, 0.16),
            (s.rose - 90.0, 0.10, 0.12),
            (s.rose - 25.0, 0.0, 0.04),
            (s.rose + 10.0, 0.0, 0.0),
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

    /// About a minute and a half, and each act in its time.
    #[test]
    fn every_act_has_its_time() {
        let way = way();
        let s = way.stops;
        for (what, at) in [
            ("mouth", s.mouth),
            ("dome", s.dome.0),
            ("out of it", s.dome.1),
            ("greenhouse", s.nave.0),
            ("out of it", s.nave.1),
            ("cinema", s.hall.0),
            ("out of it", s.hall.1),
            ("wide", s.wide),
            ("lift", s.lift),
            ("rose", s.rose),
            ("tail", s.tail),
            ("end", s.end),
        ] {
            println!("{what:>12} {at:7.1} m {:6.1} s", way.when(at));
        }
        for k in 0..=(s.end / 20.0) as u32 {
            let p = way.rail.position(k as f32 * 20.0);
            println!("at {:4} {:6.0} {:5.0} {:6.0}", k * 20, p.x, p.y, p.z);
        }
        assert!((way.rail.length() - s.end).abs() < 2.0);
        assert!((85.0..110.0).contains(&way.when(s.end)));
        assert!(way.when(s.mouth) < 6.0);
        assert!((10.0..18.0).contains(&way.when(s.dome.0)));
        assert!(way.when(s.rose) - way.when(s.lift) > 18.0);
        // The river comes in on the level of the still water.
        assert!((way.rail.position(s.rose).y - way.rail.position(s.tail).y).abs() < 0.02);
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
