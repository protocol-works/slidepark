//! The film strip, to the Pier.
//!
//! The wall of the tube turns to film: pictures along its floor, sprocket holes up its sides and
//! the light of the projector behind them. The film runs along with the trolley, a little slower: its
//! holes stand sharp beside the rider and go by too slowly to flash. Its crown opens and it unrolls into a channel through a
//! street at night. At a splice the pictures change over to the right side, which lifts into a
//! breaking wave while the houses go soft and hang in pleats, and the street swells into a sea of
//! cloth. The wave closes overhead, and is the tube again. In 1936 two stagehands crank it
//! (`crew.rs`).

use relic::prelude::*;

use super::super::Link;
use super::line::{Follow, Line};
use super::sheet::{Side, Slice, corner, round, sheet, stations};
use super::trace::Trace;
use super::trolley::Trolley;
use super::{CORAL, LAPPED, Reel, TUBE, YELLOW, build, look};
use crate::assets::TexKind;
use crate::links::meshkit::smooth;
use crate::zone::{Animator, BuildCtx, BuildResult};

mod crew;
mod street;

pub(in crate::links) fn house_to_pier(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &Reel {
            straight: &[(70.0, 4.0)],
            bends: (1.0, -1.0),
            colors: (CORAL, YELLOW),
            marks: &[
                (6.0, "film"),
                (17.0, "unrolled"),
                (28.0, "street"),
                (43.0, "splice"),
                (52.0, "wave"),
                (61.0, "barrel"),
            ],
            gaze: &[],
            exposure: 1.05,
            pace: &[
                (0.0, TUBE),
                (9.0, 6.2),
                (32.0, 6.0),
                (44.0, 5.2),
                (56.0, 5.6),
                (68.0, TUBE),
            ],
            traces: (Trace::Holes, Trace::Sea),
            dress,
        },
    )
}

/// The half width of the film in the tube, and of the wave to the left and to the right.
const WIDE: f32 = std::f32::consts::PI * 0.79;
const WAVE: (f32, f32) = (2.9, 5.6);
/// Where the crown opens, the wave lifts, and it closes again, in metres along the straight.
const OPENS: (f32, f32) = (8.0, 17.0);
const LIFTS: (f32, f32) = (38.0, 51.0);
const CLOSES: (f32, f32) = (56.0, 65.0);
/// Where the film is spliced.
const SPLICE: f32 = 37.0;

/// How wide the film is on each side at `x`.
fn wide(x: f32) -> (f32, f32) {
    let k = smooth(LIFTS.0, LIFTS.1, x) * (1.0 - smooth(CLOSES.0, CLOSES.1, x));
    (WIDE + (WAVE.0 - WIDE) * k, WIDE + (WAVE.1 - WIDE) * k)
}

/// The cross-section of the film at `x`.
fn film(x: f32) -> Slice {
    let open = smooth(OPENS.0, OPENS.1, x);
    let lift = smooth(LIFTS.0, LIFTS.1, x);
    let close = smooth(CLOSES.0, CLOSES.1, x);
    let tube = round(0.79);
    let bend = |u: f32, right: bool| {
        let channel = corner(u, 1.1, 0.34);
        let wave = if right {
            // Up from the rail in one long curl, tighter towards its lip.
            smooth(0.75, 1.6, u) * (0.56 + 0.06 * (u - 1.6).max(0.0))
        } else {
            0.12 * smooth(1.0, 2.0, u)
        };
        let shape = channel + (wave - channel) * lift;
        let shape = tube(u) + (shape - tube(u)) * open;
        shape + (tube(u) - shape) * close
    };
    let (left, right) = wide(x);
    Slice::new(
        &Side {
            wide: left,
            turn: &|u| bend(u, false),
        },
        &Side {
            wide: right,
            turn: &|u| bend(u, true),
        },
        44,
        0.06,
    )
}

/// The folds of the film once it is cloth.
fn folds(x: f32, u: f32) -> f32 {
    let cloth = smooth(46.0, 54.0, x) * (1.0 - smooth(58.0, 64.0, x)) * smooth(0.9, 2.2, u.abs());
    cloth * 0.055 * ((u * 5.0 + (x * 0.5).sin() * 1.3).sin() + 0.5 * (u * 11.0 - x * 0.8).sin())
}

fn dress(scene: &mut Scene, ctx: &mut BuildCtx<'_>, line: &Line) -> BuildResult<Animator> {
    let diver = look::picture(scene, ctx, "reel_diver.jpg", TexKind::Color)?;
    let long = line.length();
    let skin = look::shader(line, include_str!("strip/film.wgsl"))
        .with_uniform(4, [LAPPED, long - LAPPED, SPLICE, 0.0])
        .with_uniform(5, [LIFTS.0, LIFTS.1, CLOSES.0, CLOSES.1])
        .with_uniform(6, [WIDE, WAVE.0, WAVE.1, 0.0])
        .with_uniform(7, [OPENS.0, OPENS.1, 0.0, 0.0])
        .with_texture(0, diver)
        .with_double_sided(true);
    let mut nodes = Vec::new();
    for mesh in sheet(
        &stations(LAPPED - 5.0, long - LAPPED + 5.0, |_| 0.25),
        film,
        folds,
    ) {
        nodes.push(line.put(scene, mesh, skin.clone(), "film"));
    }
    nodes.extend(street::build(scene, ctx, line)?);
    let mut crew = crew::Crew::new(scene, ctx, line);
    let trolley = Trolley::new(scene, ctx, (1.5, long - 1.5))?.lit(scene, 0xdfe6ff, 1.5);
    let (line, mut follow) = (line.clone(), Follow::default());
    let mut film = Projector::default();
    Ok(Box::new(move |scene: &mut Scene, time| {
        follow.step(scene, &line, time);
        trolley.step(scene, &line, &follow);
        look::colours(scene, &line, follow.x);
        crew.step(scene, time);
        let frame = film.step(follow.x, follow.pace);
        look::tell(scene, &nodes, [follow.x, frame, follow.pace, time]);
    }))
}

/// What makes the pictures move: the rider does, a frame to the metre. Whoever is slow sees stills.
#[derive(Clone, Copy, Debug, Default)]
struct Projector {
    seen: f32,
    frame: f32,
}

impl Projector {
    /// The frame that is shown with the rider at `x`, moving at `pace`.
    fn step(&mut self, x: f32, pace: f32) -> f32 {
        let moved = (x - self.seen).clamp(0.0, 1.0);
        self.seen = x;
        self.frame += moved * smooth(4.2, 5.4, pace);
        self.frame
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn slow_is_still_and_fast_is_alive() {
        let mut film = Projector::default();
        for i in 0..60 {
            film.step(i as f32 * 0.05, 3.0);
        }
        assert_eq!(film.frame, 0.0);
        let still = film.frame;
        for i in 60..160 {
            film.step(i as f32 * 0.13, 7.8);
        }
        assert!(film.frame - still > 10.0);
    }
}
