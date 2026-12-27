//! The rides under the hill: no hillside to look at, only the wall of the tube, the lamps going by
//! behind it, and half way, what each ride has of its own: one module to a ride, or to a kind.
//!
//! They are all one tube. Every course starts with the same long straight and ends with the same
//! short one, so the hidden bend that joins a ride to a room is the same whichever ride it is, and
//! the rooms share one lining at each mouth (see `seam.rs`). Every mouth of the Landing Hall is the same tube moved
//! and turned, so a ride that leaves the hall can be taken from any of them.

mod first;
mod heard;
mod home;
mod make;
mod returns;
mod seabed;
mod to_cistern;
mod to_deep_end;
mod to_whale;

use relic::prelude::*;

use make::Made;

use super::rail::{Rail, RideSpec};
use super::slides::course::Course;
use super::tube::{Form, Section, TubeStyle, Wear, add_tube};
use super::{Bore, Link, RideMark};
use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};

pub(super) use first::observatory_to_hall;
pub use heard::heard;
pub(super) use home::hall_to_greenhouse;
pub use returns::{SIGN_DARK, called, offices};
pub(super) use returns::{cistern_to_hall, deep_end_to_hall, hall_to_hall, whale_to_hall};
pub(super) use to_cistern::hall_to_cistern;
pub(super) use to_deep_end::hall_to_deep_end;
pub(super) use to_whale::hall_to_whale;

/// The gelcoat down here, sRGB: the yellow of an office wall nobody has repainted.
const SICKLY: u32 = 0xc9b04a;
/// The same with the sea behind it.
const DRENCHED: u32 = 0x7a8a50;
/// The park's own teal.
const TEAL: u32 = 0x2f8f86;
/// The park's own coral, where the last ride comes up into the greenhouse.
const CORAL: u32 = 0xea7550;

/// The straight every course starts with, and the one it ends with: length and fall in metres. The
/// second is no longer than the sleeve in it needs: whatever a ride shows last is followed by the
/// hall's own lining and the hidden bend, and those are plain enough.
const PLATFORM: (f32, f32) = (16.0, 1.6);
const RUN_IN: (f32, f32) = (10.0, 1.0);
/// The flumes are banked for a rider at this speed (metres per second), up to this angle.
const BANK: (f32, f32) = (7.5, 0.7);

/// What the tubes under the hill look like.
fn style() -> TubeStyle {
    TubeStyle {
        sun_dir: Vec3::new(0.35, 1.0, 0.2).normalize(),
        wear: Wear::Worn,
        glow: 0.75,
        glow_warmth: 1.0,
        litter: 0.0,
        patches: 0.0,
        radial_segments: 28,
        section_len: 3.0,
        sun_color: [0.95, 1.0, 0.72],
        lamps: true,
        ..TubeStyle::default()
    }
}

/// Builds what a ride has outside its tube, or inside it, once the tube is there, and returns how
/// it moves. `length` metres of `Rail` are the ride; nothing may come nearer to its line than the
/// tube's radius and a hand's width where the rider looks, or within the sleeve at either end.
type Dress = fn(&mut Scene, &mut BuildCtx<'_>, &Rail) -> BuildResult<Option<Animator>>;

/// One ride: its course between the two platforms, its colour by fraction of its length and the
/// name of the picture taken half way.
struct Ride {
    middle: fn(Course) -> Course,
    color: fn(f32) -> u32,
    /// The stretches whose tube is not gelcoat but something else, which have its colour.
    made: &'static [Made],
    /// Pictures for the playthrough, as fractions of its length.
    marks: &'static [(f32, &'static str)],
    /// The stretch without a roof, as fractions of its length.
    open: Option<(f32, f32)>,
    /// The stretch with windows on the sea.
    glazed: Option<(f32, f32)>,
    /// What else there is to see.
    dress: Option<Dress>,
}

fn build(ctx: &mut BuildCtx<'_>, ride: &Ride) -> BuildResult<Link> {
    let course = Course::start(Vec3::ZERO, 0.0).straight(PLATFORM.0, PLATFORM.1);
    let points = (ride.middle)(course).straight(RUN_IN.0, RUN_IN.1).finish();
    let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3).banked(BANK.0, BANK.1);
    let length = rail.length();
    let style = style();
    let mut scene = blank_scene(0x000000);
    scene.ambient_light = AmbientLight::new(0xfff3c4, 0.05);
    let within = |stretch: Option<(f32, f32)>, at: f32| {
        stretch.is_some_and(|(from, to)| (from..to).contains(&at))
    };
    let color = |at: f32| {
        (ride.made.iter())
            .find(|made| within(Some(made.0), at))
            .map_or_else(|| (ride.color)(at), |made| made.1.hoops())
    };
    add_tube(&mut scene, ctx, &rail, &style, &|_, mid| Section {
        color: color(mid / length),
        form: if within(ride.open, mid / length) {
            Form::Open
        } else if within(ride.glazed, mid / length) {
            Form::Glazed
        } else {
            Form::Closed
        },
    })?;
    for made in ride.made {
        make::relay(&mut scene, ctx, &rail, *made, ride.open)?;
    }
    let animate = match ride.dress {
        Some(dress) => dress(&mut scene, ctx, &rail)?,
        None => None,
    };
    Ok(Link {
        scene,
        rail,
        ride: RideSpec::slide(style.radius),
        post: crate::look::base().with_exposure(1.05),
        shots: Vec::new(),
        marks: (ride.marks.iter())
            .map(|&(at, name)| RideMark { at, name })
            .collect(),
        bore: Some(Bore {
            style,
            colors: ((ride.color)(0.0), (ride.color)(1.0)),
            gaze: &[],
            open: (false, false),
            signs: None,
        }),
        cord: None,
        carriage: None,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate,
    })
}

#[cfg(test)]
mod tests;
