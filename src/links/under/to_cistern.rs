//! The ride to the Cistern. Half way, the trough runs without a roof through a long brick
//! culvert whose water hangs on the ceiling: the rule of the room it leads to.

mod afloat;
pub(super) mod boat;
mod culvert;
mod ironwork;
pub(super) mod stretch;

use relic::prelude::*;

use self::culvert::{DARK, Plan};
use self::stretch::Stretch;
use super::super::Link;
use super::super::meshkit::smooth;
use super::super::rail::Rail;
use super::make::Make;
use super::make::iron::{ports, trolley};
use super::returns::stretch::whereabouts;
use super::{Ride, SICKLY, build};
use crate::interact::kit::find;
use crate::zone::{Animator, BuildCtx, BuildResult};

/// Where the trough has no roof, as fractions of the ride.
const OPEN: (f32, f32) = (0.3313, 0.6626);
/// From where to where it is iron: from the second length on, to the sleeve.
const IRON: (f32, f32) = (0.163, 0.945);
/// How high the water hangs over the trough's centre where the culvert starts.
const OVER: f32 = 1.75;
/// A node that goes with the rider, by which what is round a ride knows where that is.
const RIDER: &str = "rider";

/// From the hall to the Cistern.
pub(in crate::links) fn hall_to_cistern(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let mut link = build(
        ctx,
        &Ride {
            middle: |c| {
                c.arc(9.0, -120.0, 3.4)
                    .straight(46.0, 1.3)
                    .arc(9.0, 160.0, 4.6)
            },
            // Yellow at the mouth, as every mouth of the hall is, then iron, as the works are.
            color: |_| SICKLY,
            made: &[(IRON, Make::Iron)],
            marks: &[
                (0.150, "lights-of-their-own"),
                (OPEN.0 + 0.0315, "further-in"),
                (0.690, "iron"),
                (0.860, "overtaken"),
            ],
            open: Some(OPEN),
            glazed: None,
            dress: Some(dress),
        },
    )?;
    link.carriage = find(&link.scene, RIDER).first().copied();
    Ok(link)
}

fn dress(scene: &mut Scene, ctx: &mut BuildCtx<'_>, rail: &Rail) -> BuildResult<Option<Animator>> {
    let stretch = Stretch::find(rail)?;
    let length = stretch.length();
    // The tube's own lamps shine every six metres of the ride; the culvert's are in step.
    let lamp = (0..12)
        .map(|k| stretch.along(rail.position(3.0 + 6.0 * k as f32)))
        .find(|x| (2.0..8.0).contains(x))
        .unwrap_or(4.0);
    let plan = Plan {
        length,
        lamp,
        eyes: [lamp + 9.0, lamp + 27.0],
        start: OVER,
        fall: stretch.fall,
        boat: lamp + 20.5,
        lanterns: [lamp + 3.4, lamp + 12.6, lamp + 23.2, lamp + 32.8],
    };
    let level = stretch.origin.y + OVER;
    let open = (OPEN.0 * rail.length(), OPEN.1 * rail.length());
    culvert::build(scene, ctx, rail, &stretch, &plan, level)?;
    let afloat = afloat::build(scene, ctx, (rail, open), &stretch, &plan, level)?;
    let rider = scene.add_group(RIDER, Transform::from_translation(rail.position(0.0)));
    let trolley = trolley::run_ahead(scene, ctx, rail, (IRON.0, OPEN.0))?;
    let ports = ports::look_out(scene, ctx, rail, (OPEN.1, IRON.1))?;
    let line = rail.clone();

    let right = stretch.along.cross(Vec3::Y);
    Ok(Some(Box::new(move |scene: &mut Scene, time: f32| {
        afloat.sway(scene, time);
        let at = scene
            .transform_mut(rider)
            .map_or(Vec3::ZERO, |t| t.position);
        trolley.run(scene, at, time);
        ports(scene, whereabouts(&line, at).0);
        let x = stretch.along(at);
        let aside = (at - stretch.origin).dot(right).abs();
        // The culvert's air is not the tube's: it thickens as the rider comes out into it.
        let inside =
            smooth(-8.0, 3.0, x) * smooth(length + 6.0, length - 3.0, x) * smooth(6.0, 1.0, aside);
        scene.fog = (inside > 0.02).then(|| Fog::new(DARK, 4.0 / inside, 44.0 / inside));
    })))
}
