//! The rides that come back to the Landing Hall: short, and each a little further wrong than the
//! one before. Nothing about them is explained, and all of it is lit as if it were in order.
//!
//! Each is the plain tube with one stretch in it that is something else: `returns/stretch.rs` has
//! what they share, `cut.rs` opens its wall, `door.rs` has the door, `office.rs` what is behind it,
//! `site.rs` the building site, `bore.rs` and `stream.rs` the brick with the water on its ceiling,
//! and `toys.rs` what comes along through the tiles. `arrivals.rs` has what each ends with.

pub(super) mod arrivals;
mod bore;
mod cut;
mod door;
mod office;
mod sheeting;
mod site;
mod stream;
pub(super) mod stretch;
pub(super) mod toys;

use relic::prelude::*;

use super::super::Link;
use super::super::rail::Rail;
use super::make::Make;
use super::make::iron::crown;
use super::{Ride, SICKLY, build};
use crate::interact::kit::find;
use crate::zone::{Animator, BuildCtx, BuildResult};
use stream::Stream;
use stretch::Stretch;

/// The stretches that are something else, as fractions of their rides.
const SITE: (f32, f32) = (0.4864, 0.8324);
const BRICK: (f32, f32) = (0.4864, 0.8324);
const TILES: (f32, f32) = (0.4743, 0.92);
/// What is iron before the brick.
const IRON: (f32, f32) = (0.238, BRICK.0);
/// What is left of the two rides of one length after that, up to the sleeve the hall lines.
const LAST: (f32, f32) = (0.8324, 0.92);

/// Where the water of the brick stretch leaves the floor and comes back to it.
const CEILING_STREAM: Stream = Stream {
    up: (1.0, 8.0),
    down: (17.5, 24.5),
};

/// Where along the first ride the door is, in metres from its start; the last one is open.
const DOORS: [f32; 3] = [25.0, 37.0, 49.0];

/// Where the rider looks on the building site, in metres from where it starts: how far round to the
/// left, and up.
const SITE_GLANCES: [(f32, f32, f32); 6] = [
    (-3.0, 0.0, 0.0),
    (2.5, 0.12, 0.16),
    (8.0, 0.08, 0.24),
    (15.0, 0.02, 0.24),
    (20.0, -0.04, 0.14),
    (26.0, 0.0, 0.0),
];

/// How the rider turns to each office, in metres from its door: how far round to the outside, and
/// up.
const DOOR_GLANCES: [(f32, f32, f32); 4] = [
    (-9.4, 0.25, 0.0),
    (-6.2, 0.80, 0.0),
    (-2.6, 1.15, 0.0),
    (0.6, 0.45, 0.0),
];
/// And after the last one to the feet on the ceiling, in metres from the start.
const CEILING_GLANCES: [(f32, f32, f32); 3] =
    [(52.5, 0.0, 0.27), (60.0, 0.0, 0.27), (63.5, 0.0, 0.0)];
/// How much the water holds them back on the way past.
const LINGERS: f32 = 0.17;

/// How far along the slide called `link` the middles of the lit office's panes are.
pub fn offices(link: &str) -> &'static [f32] {
    const PANES: [f32; 3] = [
        office::middle(DOORS[0]),
        office::middle(DOORS[1]),
        office::middle(DOORS[2]),
    ];
    if link == "slide-hall-hall" {
        &PANES
    } else {
        &[]
    }
}

/// Seconds for which the sign in the last office is dark, before it asks whoever waits to come in.
pub const SIGN_DARK: f32 = office::DARK;

/// Whether the sign in the last office of the slide called `link` has gone out for a rider `s`
/// metres along it.
pub fn called(link: &str, s: f32) -> bool {
    offices(link)
        .last()
        .is_some_and(|at| s > at + office::CALLS)
}

/// The node that goes where the rider is, for the offices to know when somebody is there.
const RIDER: &str = "rider";

/// Hangs the same door in the wall three times, and builds the office behind it.
fn doors(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Option<Animator>> {
    let mut hung = Vec::with_capacity(DOORS.len());
    for (i, s) in DOORS.into_iter().enumerate() {
        // On the outside of the bend.
        let side = if rail.turn(s) > 0.0 { -1.0 } else { 1.0 };
        door::hang(scene, ctx, rail, (s, side), (i, i + 1 == DOORS.len()))?;
        hung.push((s, side));
    }
    arrivals::prints::leave(scene, rail, DOORS[2]);
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    office::open(scene, ctx, rail, &hung, rider).map(Some)
}

fn unfinished(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
) -> BuildResult<Option<Animator>> {
    site::open_up(scene, ctx, rail, &Stretch::of(rail, SITE))?;
    arrivals::lantern::hang(scene, rail, &Stretch::of(rail, LAST))?;
    Ok(None)
}

fn bricked(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
) -> BuildResult<Option<Animator>> {
    let stretch = Stretch::of(rail, BRICK);
    let bed = bore::brick(scene, ctx, rail, &stretch, &CEILING_STREAM)?;
    stream::run(scene, rail, &stretch, &CEILING_STREAM, bed);
    arrivals::hatch::open(scene, ctx, rail, &Stretch::of(rail, LAST))?;
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let crown = crown::wet(scene, ctx, rail, IRON)?;
    Ok(Some(Box::new(move |scene: &mut Scene, _| {
        let at = (scene.transform_mut(rider)).map_or(Vec3::ZERO, |t| t.position);
        crown.run(scene, at);
    })))
}

fn tiled(scene: &mut Scene, _: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Option<Animator>> {
    let stretch = Stretch::of(rail, TILES);
    bore::tiles(scene, rail, &stretch);
    toys::set_off(scene, &stretch);
    arrivals::ducklings::set_off(scene, &stretch);
    Ok(None)
}

/// A wrong mouth: round once, past a door, and back where you were.
pub(in crate::links) fn hall_to_hall(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| c.arc(8.0, 270.0, 2.15),
            color: |_| SICKLY,
            made: &[],
            marks: &[
                (0.312, "the-door"),
                (0.500, "round-again"),
                (0.688, "and-again"),
                (0.870, "overhead"),
            ],
            open: None,
            glazed: None,
            dress: Some(doors),
        },
    )?;
    link.ride.drag = LINGERS;
    link.carriage = find(&link.scene, RIDER).first().copied();
    if let Some(bore) = &mut link.bore {
        // The bend turns right, so its outside is on the left, which is where positive is.
        let gaze: Vec<_> = (DOORS.iter())
            .flat_map(|door| DOOR_GLANCES.map(|(s, side, pitch)| (door + s, side, pitch)))
            .chain(CEILING_GLANCES)
            .collect();
        bore.gaze = Vec::leak(gaze);
    }
    Ok(link)
}

/// From the building site back to the hall, through a length of tube that is not finished.
pub(in crate::links) fn whale_to_hall(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| c.arc(8.0, 130.0, 2.2).straight(30.0, 3.0),
            color: |at| within(SITE, at, 0xa9a573),
            made: &[((0.238, SITE.0), Make::Boards)],
            marks: &[
                (0.2486, "somebody"),
                (SITE.0 - 0.065, "unfinished"),
                (SITE.0 + 0.2325, "overhead"),
                (0.835, "still-swinging"),
            ],
            open: None,
            glazed: None,
            dress: Some(unfinished),
        },
    )?;
    if let Some(bore) = &mut link.bore {
        let from = Stretch::of(&link.rail, SITE).from;
        let gaze: Vec<_> = (SITE_GLANCES.iter())
            .map(|&(s, yaw, pitch)| (from + s, yaw, pitch))
            .collect();
        bore.gaze = Vec::leak(gaze);
    }
    Ok(link)
}

/// From the Cistern back to the hall, under the water.
pub(in crate::links) fn cistern_to_hall(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| c.arc(8.0, 130.0, 2.2).straight(30.0, 3.0),
            color: |at| within(BRICK, at, 0x5c4a3c),
            made: &[(IRON, Make::Iron)],
            marks: &[
                (0.2486, "iron"),
                (BRICK.0 - 0.065, "brick"),
                (BRICK.0 + 0.2325, "falling-up"),
                (0.845, "left-open"),
            ],
            open: None,
            glazed: None,
            dress: Some(bricked),
        },
    )?;
    link.carriage = find(&link.scene, RIDER).first().copied();
    Ok(link)
}

/// From the Deep End back to the hall, in company.
pub(in crate::links) fn deep_end_to_hall(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &Ride {
            middle: |c| c.arc(8.0, 130.0, 2.2).straight(33.0, 3.3),
            color: |at| within(TILES, at, 0xc9cfc4),
            made: &[((0.237, TILES.0), Make::Drowned)],
            marks: &[
                (0.248, "overhead"),
                (TILES.0 - 0.054, "tiles"),
                (TILES.0 + 0.232, "company"),
                (0.830, "late"),
            ],
            open: None,
            glazed: None,
            dress: Some(tiled),
        },
    )
}

/// `color` in the stretch `part` of a ride, and the yellow of all of them before and after.
fn within(part: (f32, f32), at: f32, color: u32) -> u32 {
    if (part.0..part.1).contains(&at) {
        color
    } else {
        SICKLY
    }
}
