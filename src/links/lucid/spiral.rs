//! The ride back from the Other Yous: down the drain, after the parade. The tube comes out in the end wall
//! of a bore of white tiles, nine metres wide, and crosses it on a bridge of its own. One stream of water in
//! it becomes three, and they wind round the bore, each with its own down; whoever is in them glides on the
//! floor, up the wall and over the ceiling, and only the rider stays level. The bore ends like a horn, in the
//! evening over the cloud: the water falls off its rim, and the robes sail down beside one, towards Terminus.
//!
//! - `spiral/bore.rs`: the walls, the horn, the cradle one rides in and what it stands on; `spiral/dapple.rs`: the
//!   light that the water throws on them;
//! - `spiral/streams.rs`: which way each stream winds, and its water;
//! - `spiral/robes.rs`: who is in them; `spiral/heavens.rs`: the evening outside.

mod bore;
mod dapple;
mod heavens;
mod robes;
mod streams;

use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::rail::{Pace, Rail};
use super::super::slides::course::Course;
use super::kit::{RIDER, along, light_mouths};
use crate::links::meshkit::smooth;
use crate::shared::Shared;
use crate::zone::{Animator, BuildCtx, BuildResult};
use bore::Lamps;
use dapple::Dapple;
use heavens::Evening;
use robes::Parade;
use streams::Streams;

pub use streams::noisy;

/// Where everything begins, in metres along the ride: the bore and in it the bend, the straight after it, the
/// horn, its rim, and the tube at the end.
const MOUTH: f32 = 16.08;
const BEND: f32 = 30.15;
const PAST: f32 = 88.6;
const HORN: f32 = 106.8;
const RIM: f32 = 114.9;
const SHUT: f32 = 139.2;
const WHOLE: f32 = 149.2;
/// The bend: its radius, and how far it goes round, in degrees.
const BENDS: (f32, f32) = (13.0, 255.0);

/// The bore: its radius, and how high its middle is over the way. The gutter is a bridge in it: whoever is on
/// the floor goes through under it.
const WIDE: f32 = 4.5;
const OVER: f32 = 1.9;

pub const BARE: (f32, f32) = (MOUTH / WHOLE, SHUT / WHOLE);

/// Where the bore begins, where its three streams part, where the horn begins, and the tube at the end.
pub const STOPS: [f32; 4] = [MOUTH, 50.0, HORN, SHUT];

pub fn course(course: Course) -> Course {
    course
        .straight(14.0, 1.4)
        .arc(BENDS.0, BENDS.1, 8.2)
        .straight(18.0, 2.4)
        .straight(8.0, 1.1)
        .straight(24.0, 3.5)
}

/// `s` metres along the ride as a fraction of it.
const fn at(s: f32) -> f32 {
    s / WHOLE
}

const fn pace(s: f32, speed: f32) -> Pace {
    Pace { at: at(s), speed }
}

pub const PACE: &[Pace] = &[
    pace(0.0, 4.0),
    pace(MOUTH, 4.0),
    pace(BEND + 6.0, 5.0),
    pace(PAST, 5.0),
    pace(HORN, 4.6),
    pace(SHUT - 6.0, 4.8),
    pace(WHOLE, 6.0),
];

pub const MARKS: &[(f32, &str)] = &[
    (at(MOUTH + 2.0), "the-tail-of-the-parade"),
    (at(27.0), "they-step-in"),
    (at(40.0), "it-unbraids"),
    (at(50.0), "three-ways-down"),
    (at(62.0), "green-overhead"),
    (at(77.0), "blue-goes-under"),
    (at(89.0), "it-opens"),
    (at(100.0), "the-sky"),
    (at(HORN + 5.0), "the-horn"),
    (at(RIM + 5.0), "they-sail"),
    (at(RIM + 11.0), "terminus-below"),
    (at(SHUT - 7.0), "beside-one"),
];

/// Where the bore is at `s`: its middle, the way on, to the right and up.
fn axis(rail: &Rail, s: f32) -> (Vec3, Vec3, Vec3, Vec3) {
    let (on, right, up) = rail.level_frame(s);
    (rail.position(s) + up * OVER, on, right, up)
}

/// How wide the bore is at `s`: like the bell of a horn at its end.
fn wide(s: f32) -> f32 {
    WIDE + 3.0 * ((s - HORN) / (RIM - HORN)).clamp(0.0, 1.05).powi(2)
}

/// A place in the bore: `angle` radians round it from the floor over the left wall, `off` metres from it.
/// Returns the way from the wall to the middle as well.
fn on_wall(rail: &Rail, s: f32, angle: f32, off: f32) -> (Vec3, Vec3) {
    let (middle, _, right, up) = axis(rail, s);
    let out = -up * angle.cos() - right * angle.sin();
    (middle + out * (wide(s) - off), -out)
}

pub fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    _: &Shared<Aboard>,
) -> BuildResult<Option<Animator>> {
    light_mouths(scene, [MOUTH, SHUT].map(|s| rail.position(s)));
    let evening = Evening::new(scene, ctx, rail)?;
    bore::build(scene, rail);
    let light = Dapple::new(scene, rail);
    let lamps = Lamps::new(scene, rail);
    let streams = Streams::new(scene, rail);
    let mut parade = Parade::new(scene, ctx)?;
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let rail = rail.clone();
    let mut s = 0.0;
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        s = along(&rail, s, at);
        // How much of the sky there is where one is.
        let out = smooth(92.0, RIM, s);
        evening.show(scene, s, out, time);
        lamps.show(scene, s);
        light.show(scene, out, time);
        streams.show(scene, out, time);
        parade.show(scene, &rail, s);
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

    /// How long it takes to `s`.
    fn when(s: f32) -> f32 {
        let mut time = 0.0;
        for k in 0..(s * 4.0) as u32 {
            let here = (k as f32 + 0.5) / 4.0 / WHOLE;
            let speed = PACE.windows(2).find(|p| here <= p[1].at).map_or(6.0, |p| {
                p[0].speed + (p[1].speed - p[0].speed) * (here - p[0].at) / (p[1].at - p[0].at)
            });
            time += 0.25 / speed;
        }
        time
    }

    #[test]
    fn everything_is_where_the_way_goes() {
        let rail = rail();
        assert!((rail.length() - WHOLE).abs() < 0.6, "{}", rail.length());
        println!(
            "the bore {:.1} s, the rim {:.1} s, whole {:.1} s",
            when(MOUTH),
            when(RIM),
            when(WHOLE)
        );
        assert!((27.0..34.0).contains(&when(WHOLE)), "{}", when(WHOLE));
        // The bore does not come near itself, nor the open stretch near the bore.
        for a in (17..149).step_by(2) {
            for b in (17..RIM as i32).step_by(2) {
                let apart = axis(&rail, a as f32).0.distance(axis(&rail, b as f32).0);
                assert!(
                    (a - b).abs() < 22 || apart > 2.0 * WIDE + 0.6,
                    "{a} {b}: {apart}"
                );
            }
        }
    }

    /// Whoever rides here never turns fast.
    #[test]
    fn it_turns_slowly() {
        let rail = rail();
        let most = (0..1480).map(|k| {
            let s = k as f32 * 0.1;
            let speed = 0.25 / (when(s + 0.25) - when(s)).max(1e-3);
            (rail.turn(s) * speed.min(6.0)).abs().to_degrees()
        });
        let most = most.fold(0.0, f32::max);
        println!("turns {most} degrees a second at most");
        assert!(most < 24.0, "{most}");
    }
}
