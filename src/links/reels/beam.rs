//! The beam, back to the picture house: three times, each time with the reel just found.
//!
//! The tube opens like a gilded horn, and that is the frame of a screen: the ride comes out of the
//! picture into a dark house, against the light, and goes up the beam towards the lens. The audience
//! sits below on both sides, hats and all, and what is on stands in the beam as pieces of scenery,
//! one behind the other. The Pier's sway like water, the Hotel's turn round the rider, the
//! Miniature's draw apart like flats. The lens is a disc of light that grows from the start; behind
//! it a brass barrel narrows to the teal slide of the house.
//!
//! The third time the film jams. The picture, a frame as large as the house, jumps and stands, and the
//! ride comes to rest before it, as gently as it can. It blisters and burns open, and through the
//! hole one sees those behind it, on their feet, hats raised, and the ride goes on between them.
//!
//! - `hall.rs`: the house as one sheet with the tubes, and the lens.
//! - `audience.rs`: who came, or their hats.
//! - `cuts.rs`: the pieces of scenery and how they move.
//! - `jam.rs`: the frame that sticks, and what is left of it.

use relic::prelude::*;

use super::super::Link;
use super::line::{Follow, Line};
use super::trace::Trace;
use super::trolley::Trolley;
use super::{LAPPED, Reel, TEAL, TUBE, YELLOW, build, look};
use crate::assets::TexKind;
use crate::zone::{Animator, BuildCtx, BuildResult};

mod audience;
mod cuts;
mod dust;
mod hall;
mod jam;

pub(in crate::links) fn pier_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let reel = runs(
        |scene, ctx, line| dress(scene, ctx, line, Show::Pier),
        (1.0, 1.0),
        Trace::Sea,
    );
    build(ctx, &reel)
}

pub(in crate::links) fn hotel_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let reel = runs(
        |scene, ctx, line| dress(scene, ctx, line, Show::Hotel),
        (-1.0, 1.0),
        Trace::Shaft,
    );
    build(ctx, &reel)
}

pub(in crate::links) fn miniature_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let reel = runs(
        |scene, ctx, line| dress(scene, ctx, line, Show::Miniature),
        (1.0, -1.0),
        Trace::Soot,
    );
    build(
        ctx,
        &Reel {
            straight: &[(57.0, 3.0)],
            // To a rest of a breath or two before the frame, and on through the hole.
            pace: &[
                (0.0, TUBE),
                (9.0, 5.8),
                (15.0, 5.6),
                (23.6, 2.3),
                (25.5, 0.22),
                (25.6, 0.22),
                (26.4, 1.7),
                (30.5, 3.2),
                (35.0, 5.4),
                (50.0, TUBE),
            ],
            marks: &[
                (6.0, "screen"),
                (14.0, "plays"),
                (22.0, "jumps"),
                (25.0, "blisters"),
                (25.6, "hole"),
                (28.6, "through"),
                (36.0, "scraps"),
                (44.0, "lens"),
            ],
            ..reel
        },
    )
}

fn runs(dress: super::Dress, bends: (f32, f32), after: Trace) -> Reel {
    Reel {
        straight: &[(63.0, 3.3)],
        bends,
        colors: (YELLOW, TEAL),
        marks: &[
            (6.0, "screen"),
            (14.0, "plays"),
            (25.0, "layers"),
            (38.0, "hats"),
            (48.0, "lens"),
        ],
        gaze: &[],
        exposure: 1.05,
        pace: &[(0.0, TUBE), (10.0, 5.2), (42.0, 5.0), (54.0, TUBE)],
        traces: (Trace::Shaft, after),
        dress,
    }
}

/// What is on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Show {
    Pier,
    Hotel,
    Miniature,
}

impl Show {
    /// The film, and the pieces of scenery it falls apart into.
    fn pictures(self) -> (&'static str, &'static str) {
        match self {
            Self::Pier => ("reel_pier.jpg", "reel_cut_pier"),
            Self::Hotel => ("reel_hotel.jpg", "reel_cut_hotel"),
            Self::Miniature => ("reel_miniature.jpg", "reel_cut_miniature"),
        }
    }

    /// Where the lens is, in metres along the straight.
    fn glass(self) -> f32 {
        match self {
            Self::Pier | Self::Hotel => 52.0,
            Self::Miniature => 46.0,
        }
    }

    /// Where the film jams, if it does.
    fn jam(self) -> Option<f32> {
        (self == Self::Miniature).then_some(30.0)
    }
}

/// Radius of the lens, and how high its middle is over that of the tube.
const LENS: f32 = 2.6;
const LENS_HIGH: f32 = 0.3;
/// The floor and the ceiling of the house, from the middle of the tube, and half its width.
const PIT: f32 = -2.1;
const TOP: f32 = 4.5;
const HALF: f32 = 6.5;

fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    line: &Line,
    show: Show,
) -> BuildResult<Animator> {
    let long = line.length();
    let (film, cut) = show.pictures();
    let film = look::picture(scene, ctx, film, TexKind::Color)?;
    let art = look::picture(scene, ctx, &format!("{cut}.jpg"), TexKind::Color)?;
    let mask = look::picture(scene, ctx, &format!("{cut}_cut.png"), TexKind::Data)?;
    let shared = |body: &str| {
        look::shader(line, &format!("{}{body}", include_str!("beam/light.wgsl")))
            .with_uniform(4, [LAPPED, long - LAPPED, show.glass(), show as u32 as f32])
            .with_uniform(5, [LENS_HIGH, LENS, PIT, TOP])
            .with_uniform(6, [show.jam().unwrap_or(1e3), 0.0, 0.0, 0.0])
            .with_texture(0, film)
    };
    let mut nodes = Vec::new();
    hall::build(scene, line, show, &shared, &mut nodes);
    let cuts = cuts::build(scene, line, show, &shared, (art, mask), &mut nodes);
    let jammed = show
        .jam()
        .map(|at| jam::build(scene, line, at, &shared, &mut nodes));
    nodes.push(dust::add(scene, line, &shared(""), show.glass()));
    let mut house = audience::Audience::new(scene, ctx, line, show, &cuts);
    let trolley = Trolley::new(scene, ctx, (1.5, long - 1.5))?.lit(scene, 0xfff0d6, 1.6);
    let (line, mut follow) = (line.clone(), Follow::default());
    let mut heat = jam::Heat::default();
    Ok(Box::new(move |scene: &mut Scene, time| {
        follow.step(scene, &line, time);
        trolley.step(scene, &line, &follow);
        look::colours(scene, &line, follow.x);
        cuts::step(scene, &line, &cuts, follow.x, time);
        house.step(scene, &line, follow.x, time);
        let clock = if show.jam().is_some_and(|at| follow.x > at - 14.0) {
            0.0
        } else {
            time
        };
        look::tell(
            scene,
            &nodes,
            [follow.x, clock, line.height(follow.x), time],
        );
        if let (Some(frame), Some(at)) = (jammed, show.jam()) {
            let off = heat.step(at - follow.x, time);
            look::tell(
                scene,
                &[frame],
                [follow.x, off, line.height(follow.x), time],
            );
        }
    }))
}
