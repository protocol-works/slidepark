//! The slides of the last lap: from Terminus to its rooms and back, and to the last door.
//!
//! They are all one tube at Terminus. Every course starts and ends with the same straight, and its ends
//! have the same colour and style ([`ENDS`], [`style`]), so that the hidden bend is the same whichever
//! ride it is, and Terminus needs one lining at each of its mouths. What a ride has of its own lies
//! between them.
//!
//! - `lucid/down.rs`: the star tube, down through the cloud into the sea; `lucid/through.rs`: the way
//!   back, through the whale; `lucid/kit.rs`: iron, gilt and lit glass for both.
//!
//! The others are plain closed tubes for now.

mod down;
mod kit;
mod through;

use relic::prelude::*;

use super::rail::{Pace, Rail, RideSpec};
use super::slides::course::Course;
use super::tube::{Form, Section, TubeStyle, Wear, add_tube};
use super::{Bore, Link, RideMark};
use crate::interact::kit::find;
use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};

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

/// Builds what a ride has outside its tube, once that is there, and returns how it moves. A node called
/// [`kit::RIDER`], if there is one, goes with the rider. Nothing may come nearer to the ride than the
/// radius of the tube and a hand's width, nor stand round its closed ends.
type Dress = fn(&mut Scene, &mut BuildCtx<'_>, &Rail) -> BuildResult<Option<Animator>>;

/// One ride.
struct Ride {
    /// Its course between the two straights.
    middle: fn(Course) -> Course,
    /// The gelcoat in its middle, sRGB.
    color: u32,
    /// Pictures for the playthrough, as fractions of its length.
    marks: &'static [(f32, &'static str)],
    /// The stretch without a roof, as fractions of its length.
    open: Option<(f32, f32)>,
    /// How fast it goes where, if not by its fall alone.
    pace: &'static [Pace],
    /// What there is to see from the open stretch.
    dress: Option<Dress>,
}

/// A plain closed tube of `color` along `middle`.
const fn plain(middle: fn(Course) -> Course, color: u32) -> Ride {
    Ride {
        middle,
        color,
        marks: &[(0.5, "half-way")],
        open: None,
        pace: &[],
        dress: None,
    }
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
        form: match ride.open {
            Some((from, to)) if (from..to).contains(&(mid / length)) => Form::Open,
            _ => Form::Closed,
        },
    })?;
    let animate = match ride.dress {
        Some(dress) => dress(&mut scene, ctx, &rail)?,
        None => None,
    };
    let carriage = find(&scene, kit::RIDER).first().copied();
    let spec = RideSpec::slide(style.radius);
    Ok(Link {
        scene,
        rail,
        ride: if ride.pace.is_empty() {
            spec
        } else {
            spec.with_pace(ride.pace)
        },
        post: crate::vision::without_ghosts(crate::look::base()).with_exposure(1.05),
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
        carriage,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate,
    })
}

/// To the Deep Sky.
pub(super) fn terminus_to_deep_sky(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| {
            course
                .arc(11.0, 120.0, 4.4)
                .straight(18.0, 7.4)
                .arc(12.0, -90.0, 2.6)
        },
        color: 0x3f5f9c,
        marks: &[
            (0.27, "star-tube"),
            (0.38, "star-lamps"),
            (0.475, "into-the-cloud"),
            (0.56, "under-the-cloud"),
            (0.68, "the-shoal"),
        ],
        open: Some(down::OPEN),
        pace: &[
            Pace {
                at: 0.0,
                speed: 4.0,
            },
            Pace {
                at: 0.20,
                speed: 6.4,
            },
            Pace {
                at: 0.42,
                speed: 6.2,
            },
            Pace {
                at: 0.52,
                speed: 9.0,
            },
            Pace {
                at: 0.62,
                speed: 6.0,
            },
            Pace {
                at: 1.0,
                speed: 6.4,
            },
        ],
        dress: Some(down::dress),
    };
    build(ctx, &ride)
}

/// And back, through the whale.
pub(super) fn deep_sky_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| course.straight(26.0, 2.2).arc(17.0, -130.0, 4.4),
        color: 0x3f7f9c,
        marks: &[
            (0.235, "her-throat"),
            (0.33, "her-ribs"),
            (0.40, "her-heart"),
            (0.55, "behind-her-heart"),
            (0.635, "blowhole"),
            (0.672, "she-blows"),
        ],
        open: Some(through::OPEN),
        pace: &[
            Pace {
                at: 0.0,
                speed: 4.0,
            },
            Pace {
                at: 0.20,
                speed: 4.8,
            },
            Pace {
                at: 0.50,
                speed: 4.8,
            },
            Pace {
                at: 0.66,
                speed: 10.0,
            },
            Pace {
                at: 0.80,
                speed: 8.0,
            },
            Pace {
                at: 1.0,
                speed: 6.4,
            },
        ],
        dress: Some(through::dress),
    };
    build(ctx, &ride)
}

/// To the Cutting Room.
pub(super) fn terminus_to_cutting(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &plain(
            |course| course.arc(9.0, -110.0, 4.0).arc(9.0, -80.0, 3.0),
            0xb8704a,
        ),
    )
}

/// And back.
pub(super) fn cutting_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(ctx, &plain(|course| course.arc(10.0, 130.0, 4.6), 0xc8904a))
}

/// To the Other Yous.
pub(super) fn terminus_to_yous(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &plain(
            |course| course.arc(9.0, 100.0, 3.6).arc(9.0, 100.0, 3.6),
            0x4f9c74,
        ),
    )
}

/// And back.
pub(super) fn yous_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &plain(|course| course.arc(12.0, -120.0, 5.0), 0x74ac64),
    )
}

/// To the last door.
pub(super) fn terminus_to_last_door(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &plain(
            |course| course.arc(9.0, 150.0, 5.4).arc(9.0, -150.0, 5.4),
            0xc86a94,
        ),
    )
}
