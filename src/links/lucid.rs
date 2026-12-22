//! The slides of the last lap: from Terminus to its rooms and back, and to the last door.
//!
//! They are all one tube at Terminus. Every course starts and ends with the same straight, and its ends
//! have the same colour and style ([`ENDS`], [`style`]), so that the hidden bend is the same whichever
//! ride it is, and Terminus needs one lining at each of its mouths. What a ride has of its own lies
//! between them.
//!
//! Plain closed tubes for now.

use relic::prelude::*;

use super::rail::{Rail, RideSpec};
use super::slides::course::Course;
use super::tube::{Form, Section, TubeStyle, Wear, add_tube};
use super::{Bore, Link, RideMark};
use crate::zone::{BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};

/// The gelcoat at both ends of every one of them, sRGB.
const ENDS: u32 = 0x8f86b8;
/// How much of a ride at either end has that colour, as a fraction of its length.
const END: f32 = 0.25;
/// The straight every course starts with, and the one it ends with: length and fall in metres.
const PLATFORM: (f32, f32) = (16.0, 1.6);
const RUN_IN: (f32, f32) = (10.0, 1.0);
/// The flumes are banked for a rider at this speed (metres per second), up to this angle.
const BANK: (f32, f32) = (7.5, 0.7);

/// What their tubes look like.
fn style() -> TubeStyle {
    TubeStyle {
        sun_dir: Vec3::new(0.35, 1.0, 0.2).normalize(),
        wear: Wear::Clean,
        glow: 0.75,
        glow_warmth: 0.4,
        litter: 0.0,
        patches: 0.0,
        radial_segments: 28,
        section_len: 3.0,
        sun_color: [1.0, 0.94, 0.88],
        lamps: true,
        ..TubeStyle::default()
    }
}

/// One ride.
struct Ride {
    /// Its course between the two straights.
    middle: fn(Course) -> Course,
    /// The gelcoat in its middle, sRGB.
    color: u32,
    /// Pictures for the playthrough, as fractions of its length.
    marks: &'static [(f32, &'static str)],
}

fn build(ctx: &mut BuildCtx<'_>, ride: &Ride) -> BuildResult<Link> {
    let course = Course::start(Vec3::ZERO, 0.0).straight(PLATFORM.0, PLATFORM.1);
    let points = (ride.middle)(course).straight(RUN_IN.0, RUN_IN.1).finish();
    let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3).banked(BANK.0, BANK.1);
    let length = rail.length();
    let style = style();
    let mut scene = blank_scene(0x000000);
    scene.ambient_light = AmbientLight::new(0xf0e8ff, 0.05);
    add_tube(&mut scene, ctx, &rail, &style, &|_, mid| Section {
        color: if (END..1.0 - END).contains(&(mid / length)) {
            ride.color
        } else {
            ENDS
        },
        form: Form::Closed,
    })?;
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
            colors: (ENDS, ENDS),
            gaze: &[],
            signs: None,
        }),
        cord: None,
        carriage: None,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: None,
    })
}

/// To the Deep Sky.
pub(super) fn terminus_to_deep_sky(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.arc(9.0, 120.0, 4.0).arc(11.0, -90.0, 3.6),
        color: 0x3f5f9c,
        marks: &[(0.5, "half-way")],
    };
    build(ctx, &ride)
}

/// And back.
pub(super) fn deep_sky_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.arc(10.0, -130.0, 4.6),
        color: 0x3f7f9c,
        marks: &[(0.5, "half-way")],
    };
    build(ctx, &ride)
}

/// To the Cutting Room.
pub(super) fn terminus_to_cutting(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.arc(9.0, -110.0, 4.0).arc(9.0, -80.0, 3.0),
        color: 0xb8704a,
        marks: &[(0.5, "half-way")],
    };
    build(ctx, &ride)
}

/// And back.
pub(super) fn cutting_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.arc(10.0, 130.0, 4.6),
        color: 0xc8904a,
        marks: &[(0.5, "half-way")],
    };
    build(ctx, &ride)
}

/// To the Other Yous.
pub(super) fn terminus_to_yous(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.arc(9.0, 100.0, 3.6).arc(9.0, 100.0, 3.6),
        color: 0x4f9c74,
        marks: &[(0.5, "half-way")],
    };
    build(ctx, &ride)
}

/// And back.
pub(super) fn yous_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.arc(12.0, -120.0, 5.0),
        color: 0x74ac64,
        marks: &[(0.5, "half-way")],
    };
    build(ctx, &ride)
}

/// To the last door.
pub(super) fn terminus_to_last_door(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.arc(9.0, 150.0, 5.4).arc(9.0, -150.0, 5.4),
        color: 0xc86a94,
        marks: &[(0.5, "half-way")],
    };
    build(ctx, &ride)
}
