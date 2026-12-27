//! The rides of the third lap: pieces of film to slide through, out of the picture house to where a
//! reel was shot and back up the beam of the projector.
//!
//! They all start and end as a slide: a closed tube with the same bends as every other ride, so
//! that the change of scene stays hidden. In between lies one long straight, and there the wall of
//! the tube turns into something else, always as one sheet that is bent another way (`sheet.rs`),
//! never at a joint. The rider sits on a luggage trolley (`trolley.rs`) and stays level: the walls
//! do the turning, the view never does.
//!
//! - `strip.rs`, `strip/`: the film strip, to the Pier.
//! - `corridor.rs`, `corridor/`: the hotel corridor, to the Hotel.
//! - `hillside.rs`, `hillside/`: lap one's hillside as a model, to the Miniature.
//! - `beam.rs`, `beam/`: the beam, three times back to the house; the third time the film jams.
//! - `trace.rs`: what there is of a ride in the tubes before and after it.
//! - `line.rs`: the axes of the straight, and where on it the rider is.
//! - `look.rs`: what the shaders of all of them share.
//! - `trolley.rs`, `luggage.rs`: what the rider sits on, and what somebody left on it.

mod beam;
mod corridor;
mod hillside;
mod line;
mod look;
mod luggage;
mod sheet;
mod strip;
mod trace;
mod trolley;

#[cfg(test)]
mod tests;

use relic::prelude::*;

use line::Line;
pub(in crate::links) use trace::{Signs, Trace};

use super::rail::{Pace, Rail, RideSpec};
use super::slides::course::Course;
use super::tube::{Form, Section, TubeStyle, Wear, add_tube};
use super::{Bore, Link, RideMark};
use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, blank_scene};

pub(super) use beam::{hotel_to_house, miniature_to_house, pier_to_house};
pub(super) use corridor::house_to_hotel;
pub(super) use hillside::house_to_miniature;
pub(super) use strip::house_to_pier;

/// The gelcoat at the doors of the picture house, sRGB: the coral of its old side exit and the teal
/// of the slide one arrives by.
const CORAL: u32 = 0xea7550;
const TEAL: u32 = 0x45ae9c;
/// The yellow of the slides under the hill, which the film sets are reached and left by.
const YELLOW: u32 = 0xc9b04a;

/// Radius of the slides.
const RADIUS: f32 = 0.85;
/// The straights a ride starts and ends with: length and fall in metres.
const PLATFORM: (f32, f32) = (2.5, 0.3);
const RUN_IN: (f32, f32) = (2.5, 0.3);
/// How fast it goes through the closed ends, in metres per second.
const TUBE: f32 = 7.6;
/// The bends between them and the long straight: radius, degrees and fall. They are nearly flat: the
/// camera, which stands square to the slope, tilts when it looks round a steep bend.
const BEND_IN: (f32, f32, f32) = (7.0, 46.0, 0.7);
const BEND_OUT: (f32, f32, f32) = (7.0, 58.0, 0.7);
/// Where the tube of the first bend ends and that of the last one starts, in metres from the ends
/// of the long straight.
const LAPPED: f32 = 2.5;

/// What the closed ends of these rides look like: the tubes under the hill, a little brighter.
fn style() -> TubeStyle {
    TubeStyle {
        radius: RADIUS,
        sun_dir: Vec3::new(0.35, 1.0, 0.2).normalize(),
        wear: Wear::Worn,
        glow: 0.75,
        glow_warmth: 1.0,
        litter: 0.0,
        patches: 0.0,
        radial_segments: 28,
        section_len: 3.0,
        // The course starts and ends inside the lining of the rooms, which goes on through it.
        sleeve: 0.0,
        sun_color: [1.0, 0.94, 0.78],
        lamps: true,
        ..TubeStyle::default()
    }
}

/// How a rider moves in the picture: level, never shaken about, and as fast as `pace` has it, which
/// counts metres along a course of `length` metres whose open part starts at `from`.
fn ride(pace: &[(f32, f32)], from: f32, length: f32) -> RideSpec {
    let mut ride = RideSpec::slide(RADIUS);
    // The film that jams all but stops the ride.
    ride.min_speed = 0.1;
    ride.sway = 0.0;
    ride.bank = 0.0;
    ride.level = true;
    let pace: Vec<Pace> = (pace.iter())
        .map(|&(x, speed)| Pace {
            at: (from + x) / length,
            speed,
        })
        .collect();
    ride.with_pace(&pace)
}

/// Builds what is on the long straight and returns what moves there.
type Dress = fn(&mut Scene, &mut BuildCtx<'_>, &Line) -> BuildResult<Animator>;

/// One ride.
struct Reel {
    /// The long straight: pieces of so many metres that fall so much.
    straight: &'static [(f32, f32)],
    /// Which way the two bends go: `1.0` right, `-1.0` left.
    bends: (f32, f32),
    /// The gelcoat where it starts and where it ends, sRGB.
    colors: (u32, u32),
    /// Pictures for the playthrough, in metres along the straight.
    marks: &'static [(f32, &'static str)],
    /// Where the rider glances on the straight: metres along it, radians to the left and up.
    gaze: &'static [(f32, f32, f32)],
    exposure: f32,
    /// How fast the ride is: metres along the straight, and metres per second there.
    pace: &'static [(f32, f32)],
    /// What there is of it in the tube before it, and in the one after it.
    traces: (Trace, Trace),
    dress: Dress,
}

fn course(reel: &Reel) -> Vec<Vec3> {
    let mut course = Course::start(Vec3::ZERO, 0.0)
        .straight(PLATFORM.0, PLATFORM.1)
        .arc(BEND_IN.0, BEND_IN.1 * reel.bends.0, BEND_IN.2);
    for (length, fall) in reel.straight {
        course = course.straight(*length, *fall);
    }
    course
        .arc(BEND_OUT.0, BEND_OUT.1 * reel.bends.1, BEND_OUT.2)
        .straight(RUN_IN.0, RUN_IN.1)
        .finish()
}

/// The piece of `rail` between two distances along it.
fn piece(rail: &Rail, (from, to): (f32, f32)) -> Rail {
    let steps = ((to - from) / 0.5).ceil().max(2.0) as u32;
    let points = (0..=steps)
        .map(|i| rail.position(from + (to - from) * i as f32 / steps as f32))
        .collect();
    Rail::from_curve(&CatmullRomCurve::new(points), 0.3)
}

/// A closed tube along the piece of `rail` between the two distances `span`. Where the ride goes
/// on in the open, at its end or at its start, it is just cut off.
fn closed(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    span: (f32, f32),
    color: u32,
    open_at_end: bool,
) -> BuildResult<()> {
    let before = scene.meshes().len();
    add_tube(scene, ctx, &piece(rail, span), &style(), &|_, _| Section {
        color,
        form: Form::Closed,
    })?;
    // The builder plugs both ends of a tube with a dark length; one of them is a way through here.
    let cut = rail.position(if open_at_end { span.1 } else { span.0 });
    let away = rail.tangent(if open_at_end { span.1 } else { span.0 });
    let away = if open_at_end { away } else { -away };
    let plugs: Vec<NodeId> = scene.meshes()[before..]
        .iter()
        .map(|mesh| mesh.node)
        .filter(|node| {
            let name = scene.graph().node(*node).map(|n| n.name.as_str());
            matches!(name, Some("tube-sleeve" | "tube-end"))
                && scene.node_world_aabb(*node).is_some_and(|aabb| {
                    let off = (aabb.min + aabb.max) * 0.5 - cut;
                    off.dot(away) > 1.0 && off.length() < 9.0
                })
        })
        .collect();
    for node in plugs {
        scene.remove_node(node);
    }
    Ok(())
}

fn build(ctx: &mut BuildCtx<'_>, reel: &Reel) -> BuildResult<Link> {
    let rail = Rail::from_curve(&CatmullRomCurve::new(course(reel)), 0.3);
    let length = rail.length();
    let line = Line::find(&rail, reel.straight.iter().map(|(long, _)| long).sum());
    let mut scene = blank_scene(0x000000);
    let (from, to) = (line.from + LAPPED, line.to - LAPPED);
    closed(&mut scene, ctx, &rail, (0.0, from), reel.colors.0, true)?;
    closed(&mut scene, ctx, &rail, (to, length), reel.colors.1, false)?;
    let mut line = line;
    let rider = scene.add_group(line::RIDER, Transform::from_translation(rail.position(0.0)));
    line.rider = Some(rider);
    let animate = (reel.dress)(&mut scene, ctx, &line)?;
    let style = style();
    Ok(Link {
        ride: ride(reel.pace, line.from, length),
        post: crate::look::base().with_exposure(reel.exposure),
        shots: Vec::new(),
        marks: (reel.marks.iter())
            .map(|&(x, name)| RideMark {
                at: (line.from + x) / length,
                name,
            })
            .collect(),
        bore: Some(Bore {
            style,
            colors: reel.colors,
            gaze: reel.gaze,
            open: (false, false),
            signs: Some(Signs {
                traces: reel.traces,
                closed: (from, to),
            }),
        }),
        cord: None,
        carriage: line.rider,
        baked: BakedLights::default(),
        bake: BakeSpec::disabled(),
        animate: Some(animate),
        scene,
        rail,
    })
}
