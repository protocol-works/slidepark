//! The slides of the last lap: from Terminus to its rooms and back, and to the last door.
//!
//! They are all one tube at Terminus. Every course starts and ends with the same straight, and its ends
//! have the same colour and style ([`ENDS`], [`style`]), so that the hidden bend is the same whichever
//! ride it is, and Terminus needs one lining at each of its mouths. What a ride has of its own lies
//! between them.
//!
//! - `lucid/down.rs`: the star tube, down through the cloud into the sea; `lucid/through.rs`: the way
//!   back, through the whale; `lucid/kit.rs`: iron, gilt and lit glass for both; `lucid/strike.rs`: what
//!   rings under the rider's hand;
//! - `lucid/again.rs`: the last slide, down a river through mushrooms to the sea;
//! - `lucid/vortex.rs`: the film vortex, to the Cutting Room; `lucid/projector.rs`: the way
//!   back, on the film itself; `lucid/film.rs`: film with light behind it;
//! - `lucid/rope.rs`: to the Other Yous, in one of many tubes of glass wound round each other;
//!   `lucid/spiral.rs`: the way back, in a bore of tiles after a parade of robes; `lucid/crowd.rs`: the robes.

mod again;
mod crowd;
mod down;
pub mod ear;
mod film;
mod kit;
mod projector;
mod rope;
mod spiral;
pub mod strike;
mod through;
mod vortex;

use relic::prelude::*;

use super::cord::{Aboard, Cord};
use super::rail::{Pace, Rail, RideSpec};
use super::slides::course::Course;
use super::tube::{Form, Section, TubeStyle, Wear, add_tube, sections};
use super::{Bore, Link, RideMark};
use crate::interact::kit::{find, find_all};
use crate::shared::Shared;
use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};

/// The gelcoat at both ends of every one of them, sRGB.
const ENDS: u32 = 0x8f86b8;
/// That of the slide in the picture of the Cutting Room, and of the tube into its drum.
const CORAL: u32 = 0xe08a70;
const TEAL: u32 = 0x5f9c98;
/// How much of a plain ride at either end has that colour, as a fraction of its length. One with an open
/// stretch has its own colour where the roof stops, and nowhere else.
const END: f32 = 0.25;
/// The straight every course starts with, and the one it ends with: length and fall in metres.
const PLATFORM: (f32, f32) = (16.0, 1.6);
const RUN_IN: (f32, f32) = (10.0, 1.0);
/// The flumes are banked for a rider at this speed (metres per second), up to this angle.
const BANK: (f32, f32) = (7.5, 0.7);
const SLOW_BANK: (f32, f32) = (5.0, 0.45);

/// What their tubes look like.
fn style() -> TubeStyle {
    TubeStyle {
        sun_dir: Vec3::new(0.35, 1.0, 0.2).normalize(),
        wear: Wear::Clean,
        glow: 0.75,
        glow_warmth: 0.4,
        litter: 0.0,
        patches: 0.0,
        // Their ends are seen against the light: with fewer they have corners.
        radial_segments: 56,
        section_len: 3.0,
        sun_color: [1.0, 0.94, 0.88],
        lamps: true,
        ..TubeStyle::default()
    }
}

/// Builds what a ride has outside its tube, once that is there, and returns how it moves. A node called
/// [`kit::RIDER`], if there is one, goes with the rider. Nothing may come nearer to the ride than the
/// radius of the tube and a hand's width, nor stand round its closed ends. How the ride is going is in
/// the last of what it is given.
type Dress =
    fn(&mut Scene, &mut BuildCtx<'_>, &Rail, &Shared<Aboard>) -> BuildResult<Option<Animator>>;

/// What the rider can put a hand out to on the way.
struct Hand {
    verb: &'static str,
    object: &'static str,
    /// From where to where, and where the scripted player does it, as fractions of the ride's length.
    within: (f32, f32),
    scripted: &'static [f32],
}

/// One ride.
struct Ride {
    /// Its course between the two straights.
    middle: fn(Course) -> Course,
    /// The gelcoat in its middle, sRGB, and at its two ends, if the rooms there have another than [`ENDS`].
    color: u32,
    ends: (u32, u32),
    /// Pictures for the playthrough, as fractions of its length.
    marks: &'static [(f32, &'static str)],
    /// The stretch without a roof, as fractions of its length.
    open: Option<(f32, f32)>,
    /// Where its tube begins, as a fraction of its length, if the ride begins in the open: before that there is
    /// nothing round it but what [`Self::dress`] puts there, and it is taken through an opening of the room.
    begins: Option<f32>,
    /// The stretch without any tube at all, where what bears the rider comes from [`Self::dress`]. The way is
    /// straight at both ends of it.
    bare: Option<(f32, f32)>,
    /// How fast it goes where, if not by its fall alone.
    pace: &'static [Pace],
    bank: (f32, f32),
    /// How dark corners are: in vapour they show through what hides them.
    corners: f32,
    /// Whether the rider's eyes stay where they are however it bends.
    still: bool,
    /// Where the scripted eye looks: metres along the ride, yaw and pitch.
    gaze: &'static [(f32, f32, f32)],
    /// What there is to see from the open stretch, and to touch.
    dress: Option<Dress>,
    hand: Option<Hand>,
}

/// Lays the tube of a ride that has none from `bare.0` to `bare.1`, fractions of `rail`: a length at either end
/// that is open towards the middle.
fn ends(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    style: &TubeStyle,
    bare: (f32, f32),
    colors: (u32, u32),
) -> BuildResult<()> {
    let length = rail.length();
    for (from, to, color) in [
        (0.0, bare.0 * length, colors.0),
        (bare.1 * length, length, colors.1),
    ] {
        const POINTS: u32 = 40;
        let points = (0..=POINTS)
            .map(|k| rail.position(from + (to - from) * k as f32 / POINTS as f32))
            .collect();
        let part = Rail::from_curve(&CatmullRomCurve::new(points), 0.3);
        add_tube(scene, ctx, &part, style, &|_, _| Section {
            color,
            form: Form::Closed,
        })?;
        // The tube builder shuts both ends of what it lays; this one is open.
        let (at, out) = if from == 0.0 {
            (rail.position(to), rail.tangent(to))
        } else {
            (rail.position(from), -rail.tangent(from))
        };
        let shut = find_all(scene, |name| matches!(name, "tube-sleeve" | "tube-end"));
        for node in shut {
            let beyond = scene.node_world_aabb(node).is_some_and(|b| {
                let off = (b.min + b.max) * 0.5 - at;
                let along = off.dot(out);
                (2.0..=9.5).contains(&along) && (off - out * along).length() < 2.5
            });
            if beyond {
                scene.remove_node(node);
            }
        }
    }
    Ok(())
}

fn build(ctx: &mut BuildCtx<'_>, ride: &Ride) -> BuildResult<Link> {
    let course = Course::start(Vec3::ZERO, 0.0).straight(PLATFORM.0, PLATFORM.1);
    let points = (ride.middle)(course).straight(RUN_IN.0, RUN_IN.1).finish();
    let rail =
        Rail::from_curve(&CatmullRomCurve::new(points), 0.3).banked(ride.bank.0, ride.bank.1);
    let length = rail.length();
    let style = TubeStyle {
        seen: ride.open.is_some() || ride.bare.is_some(),
        ..style()
    };
    let own = ride.open.unwrap_or((END, 1.0 - END));
    let mut scene = blank_scene(0x000000);
    scene.ambient_light = AmbientLight::new(0xf0e8ff, 0.05);
    let plan = |mid: f32| Section {
        color: if (own.0..own.1).contains(&(mid / length)) {
            ride.color
        } else if mid < 0.5 * length {
            ride.ends.0
        } else {
            ride.ends.1
        },
        form: match ride.open {
            Some((from, to)) if (from..to).contains(&(mid / length)) => Form::Open,
            _ => Form::Closed,
        },
    };
    if let Some(bare) = ride.bare {
        ends(&mut scene, ctx, &rail, &style, bare, ride.ends)?;
    } else if let Some(begins) = ride.begins {
        let (tube, from) = rail.rest(begins * length);
        let style = TubeStyle {
            begins_open: true,
            ..style
        };
        add_tube(&mut scene, ctx, &tube, &style, &|_, mid| plan(from + mid))?;
    } else {
        add_tube(&mut scene, ctx, &rail, &style, &|_, mid| plan(mid))?;
    }
    let aboard = Shared::<Aboard>::default();
    let animate = match ride.dress {
        Some(dress) => dress(&mut scene, ctx, &rail, &aboard)?,
        None => None,
    };
    let carriage = find(&scene, kit::RIDER).first().copied();
    let mut spec = RideSpec::slide(style.radius);
    // In the open there is a horizon, and it stays level.
    spec.level = style.seen;
    if ride.still {
        (spec.look_in, spec.bank) = (0.0, 0.0);
    }
    // Without contact shadows, as in the Deep Sky, for the same reason.
    let mut post = crate::vision::without_ghosts(crate::look::base())
        .with_exposure(1.05)
        .with_contact_shadows(ContactShadowConfig::disabled());
    post.ssao.intensity *= ride.corners;
    Ok(Link {
        scene,
        rail,
        ride: if ride.pace.is_empty() {
            spec
        } else {
            spec.with_pace(ride.pace)
        },
        post,
        shots: Vec::new(),
        marks: (ride.marks.iter())
            .map(|&(at, name)| RideMark { at, name })
            .collect(),
        bore: Some(Bore {
            style,
            colors: ride.ends,
            gaze: ride.gaze,
            open: (ride.begins.is_some(), false),
            signs: None,
        }),
        cord: ride.hand.as_ref().map(|hand| Cord {
            verb: hand.verb,
            object: hand.object,
            within: hand.within,
            scripted: hand.scripted.to_vec(),
            aboard,
        }),
        carriage,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate,
    })
}

/// From where to where the tube along `rail` has no roof, metres: it is `open` in whole sections only.
fn roofless(rail: &Rail, open: (f32, f32)) -> (f32, f32) {
    let (count, step) = sections(rail, &style());
    let is_open =
        |i: &usize| (open.0..open.1).contains(&((*i as f32 + 0.5) * step / rail.length()));
    let first = (0..count).find(is_open).unwrap_or(0);
    let many = (first..count).take_while(is_open).count();
    (first as f32 * step, (first + many) as f32 * step)
}

/// To the Deep Sky.
pub(super) fn terminus_to_deep_sky(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| {
            course
                .arc(13.0, 150.0, 4.2)
                .arc(13.0, -70.0, 1.4)
                // Under the cloud, up again and along over it, and down for good.
                .straight(9.0, 3.6)
                .arc(13.0, 45.0, 0.2)
                .straight(9.0, -3.8)
                .arc(13.0, -45.0, -0.3)
                .straight(14.0, 6.0)
                .arc(13.0, -170.0, 3.2)
                .arc(14.0, 60.0, 1.4)
        },
        color: 0x3f5f9c,
        ends: (ENDS, ENDS),
        marks: &[
            (0.120, "star-tube"),
            (0.196, "it-rings"),
            (0.275, "star-lamps"),
            (0.342, "into-the-cloud"),
            (0.370, "in-the-cloud"),
            (0.384, "it-is-the-sea"),
            (0.435, "under-the-cloud"),
            (0.492, "up-again"),
            (0.524, "they-leap"),
            (0.556, "over-the-cloud"),
            (0.588, "in-again"),
            (0.625, "down-for-good"),
            (0.705, "the-shoal"),
            (0.790, "round-the-trough"),
            (0.872, "into-the-mouth"),
            (0.908, "the-sea-in-it"),
        ],
        open: Some(down::OPEN),
        begins: None,
        bare: None,
        pace: &[
            Pace {
                at: 0.0,
                speed: 4.0,
            },
            Pace {
                at: 0.1,
                speed: 5.0,
            },
            Pace {
                at: 0.33,
                speed: 4.0,
            },
            Pace {
                at: 0.362,
                speed: 3.0,
            },
            Pace {
                at: 0.392,
                speed: 3.0,
            },
            Pace {
                at: 0.43,
                speed: 4.8,
            },
            Pace {
                at: 0.49,
                speed: 3.0,
            },
            Pace {
                at: 0.54,
                speed: 3.5,
            },
            Pace {
                at: 0.595,
                speed: 3.0,
            },
            Pace {
                at: 0.625,
                speed: 4.4,
            },
            Pace {
                at: 0.89,
                speed: 4.0,
            },
            Pace {
                at: 1.0,
                speed: 6.0,
            },
        ],
        bank: BANK,
        corners: 0.0,
        still: false,
        gaze: &[],
        dress: Some(down::dress),
        hand: Some(Hand {
            verb: "Ring",
            object: "glass rod",
            within: down::REACH,
            scripted: &[0.163, 0.188, 0.212, 0.690, 0.775],
        }),
    };
    build(ctx, &ride)
}

/// And back, through the whale.
pub(super) fn deep_sky_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: |course| {
            course
                // Down her throat, and aside to where the round about her heart begins.
                .straight(14.5, 1.0)
                .arc(8.4, -35.0, 0.2)
                .arc(8.4, 35.0, 0.2)
                // Once and a half round it.
                .arc(4.9, 540.0, 3.9)
                // Up and out by the blowhole.
                .straight(6.5, -0.3)
                .arc(8.4, 45.0, -3.0)
                .arc(8.4, -45.0, -4.4)
                .straight(13.0, -2.6)
                // Over her brow, back towards her, along her side and away.
                .arc(13.0, 214.0, 3.1)
                .straight(12.0, 1.4)
                .arc(12.0, -124.0, 1.6)
                .straight(7.0, 0.6)
        },
        color: 0x3f7f9c,
        ends: (ENDS, ENDS),
        marks: &[
            (0.095, "her-throat"),
            (0.135, "her-heart"),
            (0.225, "round-her-heart"),
            (0.300, "it-answers"),
            (0.445, "up-to-the-light"),
            (0.480, "blowhole"),
            (0.547, "over-the-cloud"),
            (0.755, "she-blows"),
            (0.815, "her-side"),
        ],
        open: Some(through::OPEN),
        begins: Some(through::OPEN.0),
        bare: None,
        pace: &[
            Pace {
                at: 0.0,
                speed: 4e+00,
            },
            Pace {
                at: 0.08,
                speed: 3e+00,
            },
            Pace {
                at: 0.13,
                speed: 3e+00,
            },
            Pace {
                at: 0.41,
                speed: 3e+00,
            },
            Pace {
                at: 0.47,
                speed: 5e+00,
            },
            Pace {
                at: 0.55,
                speed: 6e+00,
            },
            Pace {
                at: 0.7,
                speed: 5e+00,
            },
            Pace {
                at: 0.84,
                speed: 6e+00,
            },
            Pace {
                at: 0.95,
                speed: 6e+00,
            },
            Pace {
                at: 1.0,
                speed: 6e+00,
            },
        ],
        bank: SLOW_BANK,
        corners: 1.0,
        still: false,
        gaze: &[],
        dress: Some(through::dress),
        hand: Some(Hand {
            verb: "Strike",
            object: "rib",
            within: through::REACH,
            scripted: &[0.215, 0.240, 0.262],
        }),
    };
    build(ctx, &ride)
}

/// To the Cutting Room.
pub(super) fn terminus_to_cutting(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: vortex::course,
        color: 0x5b5682,
        // The tube that one comes out of into the drum.
        ends: (ENDS, TEAL),
        marks: vortex::MARKS,
        open: Some(vortex::OPEN),
        begins: None,
        bare: None,
        pace: vortex::PACE,
        bank: BANK,
        corners: 1.0,
        still: false,
        gaze: &[],
        dress: Some(vortex::dress),
        hand: Some(Hand {
            verb: "Turn over",
            object: "slide",
            within: vortex::REACH,
            scripted: vortex::TOUCHES,
        }),
    };
    build(ctx, &ride)
}

/// And back, on the film itself.
pub(super) fn cutting_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: projector::course,
        color: ENDS,
        // The slide of the afternoon that one gets into.
        ends: (CORAL, ENDS),
        marks: projector::MARKS,
        open: None,
        begins: None,
        bare: Some(projector::BARE),
        pace: projector::PACE,
        bank: BANK,
        corners: 1.0,
        still: false,
        gaze: &[],
        dress: Some(projector::dress),
        hand: Some(Hand {
            verb: "Slap",
            object: "film",
            within: projector::REACH,
            scripted: projector::TOUCHES,
        }),
    };
    build(ctx, &ride)
}

/// To the Other Yous.
pub(super) fn terminus_to_yous(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: rope::course,
        color: ENDS,
        ends: (ENDS, ENDS),
        marks: rope::MARKS,
        open: None,
        begins: None,
        bare: Some(rope::BARE),
        pace: rope::PACE,
        bank: (5.0, 0.0),
        corners: 0.0,
        still: true,
        gaze: rope::GAZE,
        dress: Some(rope::dress),
        hand: Some(Hand {
            verb: "Wave",
            object: "bathrobe",
            within: rope::REACH,
            scripted: rope::TOUCHES,
        }),
    };
    build(ctx, &ride)
}

/// And back, down the drain after everybody else.
pub(super) fn yous_to_terminus(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let ride = Ride {
        middle: spiral::course,
        color: ENDS,
        ends: (ENDS, ENDS),
        marks: spiral::MARKS,
        open: None,
        begins: None,
        bare: Some(spiral::BARE),
        pace: spiral::PACE,
        bank: (5.0, 0.0),
        corners: 1.0,
        still: true,
        gaze: &[],
        dress: Some(spiral::dress),
        hand: None,
    };
    build(ctx, &ride)
}

/// To the last door: lap one again.
pub(super) fn terminus_to_last_door(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    again::build(ctx)
}
