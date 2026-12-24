//! The ride to the Other Yous: a tube of clear glass through bright mist over the sea. Beside it there is
//! another, and in that a bathrobe with nobody in it, stiff as a board, which waves when one has waved. Then
//! there are four of them, and then sixteen, wound round one's own like the strands of a rope, and a wave
//! runs through them all and comes back. At the end they fray, the mist takes them, and the robe that was
//! there from the beginning waves first.
//!
//! - `rope/strands.rs`: where each tube is, and their glass and steel;
//! - `rope/waves.rs`: who waves when; `rope/robes.rs`: how they lie there and do it;
//! - `rope/mist.rs`: the mist, the sea in it and the sun.

mod mist;
mod robes;
mod strands;
mod waves;

use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::rail::{Pace, Rail};
use super::super::slides::course::Course;
use super::kit::{RIDER, along, light_mouths};
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult};
use mist::Mist;
use robes::Robes;
use strands::Glass;
use waves::Waves;

/// Where the glass begins and ends, in metres along the ride, and how long that is.
const MOUTH: f32 = 16.08;
const SHUT: f32 = 195.66;
const WHOLE: f32 = 205.7;

pub const BARE: (f32, f32) = (MOUTH / WHOLE, SHUT / WHOLE);

/// Where they wave by themselves, in metres along the ride.
pub const WAVES: [f32; 5] = waves::BY_THEMSELVES;
/// From where on there are four of them, and from where on there is the rope.
pub const MANY: (f32, f32) = (waves::FOUR, waves::ROPE);

pub fn course(course: Course) -> Course {
    course
        .straight(46.0, 3.6)
        .arc(40.0, -50.0, 1.4)
        .straight(18.0, 2.7)
        .arc(60.0, 35.0, 2.9)
        .straight(43.4, 3.5)
}

/// `s` metres along the ride as a fraction of it.
const fn at(s: f32) -> f32 {
    s / WHOLE
}

const fn pace(s: f32, speed: f32) -> Pace {
    Pace { at: at(s), speed }
}

pub const PACE: &[Pace] = &[
    pace(0.0, 4.2),
    pace(MOUTH, 4.6),
    pace(96.0, 4.6),
    pace(110.0, 4.2),
    pace(160.0, 4.2),
    pace(172.0, 4.6),
    pace(SHUT, 4.8),
    pace(WHOLE, 6.0),
];

pub const MARKS: &[(f32, &str)] = &[
    (at(26.0), "white"),
    (at(36.0), "a-robe-beside-one"),
    (at(37.6), "it-waves-back"),
    (at(58.0), "the-sea"),
    (at(75.0), "one-above"),
    (at(90.0), "four"),
    (at(101.0), "the-funnel"),
    (at(114.0), "the-rope"),
    (at(118.0), "it-runs"),
    (at(134.0), "it-comes-back"),
    (at(152.0), "the-cable"),
    (at(168.0), "it-frays"),
    (at(176.0), "it-waves-first"),
    (at(188.0), "dew"),
];

/// Where a hand can wave, and where the scripted player does.
pub const REACH: (f32, f32) = (at(30.0), at(186.0));
pub const TOUCHES: &[f32] = &[at(35.0), at(44.0), at(89.0), at(113.0), at(182.5)];

/// Where the scripted eye looks, as metres along the ride, yaw and pitch: at the robe beside one, down the rope, and at the robe again.
pub const GAZE: &[(f32, f32, f32)] = &[
    (0.0, 0.0, 0.0),
    (22.0, 0.0, 0.0),
    (34.0, 0.30, -0.04),
    (56.0, 0.22, 0.0),
    (72.0, 0.12, 0.10),
    (96.0, 0.12, 0.02),
    (110.0, 0.0, 0.02),
    (159.0, 0.0, 0.0),
    (172.0, -0.40, -0.03),
    (183.0, -0.36, -0.02),
    (195.6, 0.0, 0.0),
];

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    aboard: &Shared<Aboard>,
) -> BuildResult<Option<Animator>> {
    light_mouths(scene, [MOUTH, SHUT].map(|s| rail.position(s)));
    let mist = Mist::new(scene, ctx);
    let glass = Glass::new(scene, rail);
    let mut robes = Robes::new(scene, ctx)?;
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let rail = rail.clone();
    let aboard = aboard.clone();
    let mut waves = Waves::default();
    let mut s = 0.0;
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&rail, s, at);
        waves.step(time, s, aboard.borrow().pulls);
        let far = mist::far(s);
        mist.show(scene, at, s, time);
        glass.show(scene, far, robes::first(s), time);
        robes.show(scene, &rail, s, &waves);
    })))
}

#[cfg(test)]
mod tests {
    use super::*;

    pub(super) fn rail() -> Rail {
        let start = Course::start(Vec3::ZERO, 0.0).straight(16.0, 1.6);
        let points = course(start).straight(10.0, 1.0).finish();
        Rail::from_curve(&CatmullRomCurve::new(points), 0.3).banked(5.0, 0.0)
    }

    /// How fast it is at `s`, and how long it takes to there.
    pub(super) fn when(s: f32) -> f32 {
        let speed = |s: f32| {
            (PACE.windows(2))
                .find(|p| at(s) <= p[1].at)
                .map_or(5.0, |p| {
                    let k = (at(s) - p[0].at) / (p[1].at - p[0].at);
                    p[0].speed + (p[1].speed - p[0].speed) * k
                })
        };
        (0..(s * 4.0) as u32)
            .map(|k| 0.25 / speed((k as f32 + 0.5) / 4.0))
            .sum()
    }

    #[test]
    fn everything_is_where_the_way_goes() {
        let rail = rail();
        assert!((rail.length() - WHOLE).abs() < 0.6, "{}", rail.length());
        for (at, name) in MARKS {
            println!("{:5.1} s  {:5.1} m  {name}", when(at * WHOLE), at * WHOLE);
        }
        println!("whole {:.1} s", when(WHOLE));
        assert!((42.0..50.0).contains(&when(WHOLE)));
        assert!(GAZE.len() <= 16 && PACE.len() <= 12);
    }

    /// Eyes and way together never turn fast.
    #[test]
    fn it_turns_slowly() {
        let rail = rail();
        for pair in GAZE.windows(2) {
            let takes = when(pair[1].0) - when(pair[0].0);
            let turned = (pair[1].1 - pair[0].1).hypot(pair[1].2 - pair[0].2);
            let fast = 1.5 * turned.to_degrees() / takes;
            assert!(fast < 14.0, "{fast} degrees a second at {}", pair[0].0);
        }
        let most = (0..2050).map(|k| rail.turn(k as f32 * 0.1).abs());
        assert!((most.fold(0.0, f32::max) * 4.8).to_degrees() < 10.0);
    }
}
