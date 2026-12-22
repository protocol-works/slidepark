//! The beam, back to the picture house: three times, each time with the reel just found.
//!
//! The tube opens into the beam of a projector, and the ride goes up it towards the lens. Every ray
//! carries its part of the picture, so the haze has the colours of the film, and where it hangs
//! in veils the whole picture stands there and is ridden through. Along the lower edge the hats of
//! the audience keep some of the rays to themselves. In the lens the light is left behind: a dark
//! barrel, then the teal slide of the house.
//!
//! The third time the film jams. The ride slows down, the picture sticks and turns brown, and a
//! hole burns open in it to go through.

use relic::prelude::*;

use super::super::Link;
use super::line::{FLOOR, Follow, Line};
use super::sheet::{Side, Slice, round, sheet, stations};
use super::trolley::Trolley;
use super::{DRAG, LAPPED, Reel, TEAL, YELLOW, build, look};
use crate::assets::TexKind;
use crate::links::meshkit::smooth;
use crate::zone::{Animator, BuildCtx, BuildResult};

mod dust;

pub(in crate::links) fn pier_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &runs(
            |scene, ctx, line| dress(scene, ctx, line, Show::Pier),
            (1.0, 1.0),
        ),
    )
}

pub(in crate::links) fn hotel_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    build(
        ctx,
        &runs(
            |scene, ctx, line| dress(scene, ctx, line, Show::Hotel),
            (-1.0, 1.0),
        ),
    )
}

pub(in crate::links) fn miniature_to_house(ctx: &mut BuildCtx<'_>) -> BuildResult<Link> {
    let reel = runs(
        |scene, ctx, line| dress(scene, ctx, line, Show::Miniature),
        (1.0, -1.0),
    );
    build(
        ctx,
        &Reel {
            // Steep, then level: with more water in it that is a gentle brake.
            straight: &[(33.0, 4.9), (14.0, 0.0), (25.0, 2.6)],
            drag: 0.10,
            marks: &[
                (6.0, "beam"),
                (17.0, "plays"),
                (30.0, "sticks"),
                (38.5, "burns"),
                (42.5, "hole"),
                (58.0, "lens"),
            ],
            ..reel
        },
    )
}

fn runs(dress: super::Dress, bends: (f32, f32)) -> Reel {
    Reel {
        straight: &[(50.0, 3.5), (22.0, 1.0)],
        bends,
        colors: (YELLOW, TEAL),
        marks: &[
            (6.0, "beam"),
            (18.0, "plays"),
            (30.0, "veil"),
            (44.0, "hats"),
            (58.0, "lens"),
        ],
        gaze: &[],
        exposure: 1.05,
        drag: DRAG,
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
    fn picture(self) -> &'static str {
        match self {
            Self::Pier => "reel_pier.jpg",
            Self::Hotel => "reel_hotel.jpg",
            Self::Miniature => "reel_miniature.jpg",
        }
    }
}

/// Radius of the lens and the tube, and of the beam where it is widest.
const LENS: f32 = 0.79;
const WIDE: f32 = 2.9;
/// Where the beam has opened, and where the lens is, in metres along the straight.
const OPEN: (f32, f32) = (1.0, 12.0);
const GLASS: f32 = 60.0;
/// Where the film jams.
const JAM: f32 = 44.0;

/// How wide the beam is at `x`.
fn radius(x: f32) -> f32 {
    let cone = LENS + (WIDE - LENS) * ((GLASS - x) / (GLASS - OPEN.1)).clamp(0.0, 1.4);
    LENS + (cone - LENS) * smooth(OPEN.0, OPEN.1, x)
}

fn dress(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    line: &Line,
    show: Show,
) -> BuildResult<Animator> {
    let long = line.length();
    let picture = look::picture(scene, ctx, show.picture(), TexKind::Color)?;
    let jam = if show == Show::Miniature { JAM } else { 1e3 };
    let shared = |body: &str| {
        look::shader(line, &format!("{}{body}", include_str!("beam/light.wgsl")))
            .with_uniform(4, [LAPPED, long - LAPPED, GLASS, show as u32 as f32])
            .with_uniform(5, [LENS, WIDE, OPEN.0, OPEN.1])
            .with_uniform(6, [jam, 0.0, 0.0, 0.0])
            .with_texture(0, picture)
    };
    let mut nodes = Vec::new();
    let haze = shared(include_str!("beam/haze.wgsl"));
    // Near the ends it lies in the tube, which follows the rail; the beam itself is straight.
    let lies =
        |x: f32| line.height(x) * (1.0 - smooth(OPEN.0, OPEN.1, x) + smooth(GLASS - 9.0, GLASS, x));
    for mesh in sheet(
        &stations(LAPPED - 5.0, long - LAPPED + 5.0, |_| 0.4),
        |x| {
            let r = radius(x);
            let turn = round(r);
            let side = || Side {
                wide: std::f32::consts::PI * r,
                turn: &turn,
            };
            Slice::new(&side(), &side(), 32, lies(x) - r - FLOOR)
        },
        |_, _| 0.0,
    ) {
        nodes.push(line.put(scene, mesh, haze.clone(), "light-beam"));
    }
    nodes.push(dust::add(scene, line, &shared("")));
    if show == Show::Miniature {
        let look = shared(include_str!("beam/burn.wgsl")).transparent();
        nodes.push(line.put(scene, frame(), look, "film-burns"));
    }
    let trolley = Trolley::new(scene, ctx, (1.5, long - 1.5)).lit(scene, 0xfff0d6, 1.6);
    let (line, mut follow) = (line.clone(), Follow::default());
    let mut film = Film::default();
    Ok(Box::new(move |scene: &mut Scene, time| {
        follow.step(scene, &line, time);
        trolley.step(scene, &line, &follow);
        look::colours(scene, &line, follow.x);
        let clock = film.step(time, JAM - follow.x, show == Show::Miniature);
        look::tell(
            scene,
            &nodes,
            [follow.x, clock, line.height(follow.x), time],
        );
    }))
}

/// One frame of film across the whole beam.
fn frame() -> MeshData {
    let mut parts = crate::interact::kit::Parts::new();
    let r = radius(JAM) + 0.4;
    parts.card(
        Vec3::X * JAM,
        Vec3::Z * 2.0 * r,
        Vec3::Y * 2.0 * r,
        [0.0, 0.0, 1.0, 1.0],
    );
    parts.mesh()
}

/// The clock of the picture. It runs, until the film jams: then it slows, catches twice, and stands.
#[derive(Clone, Copy, Debug, Default)]
struct Film {
    then: f32,
    clock: f32,
}

impl Film {
    /// The clock at `time`, with the jam still `ahead` metres off, if there is one.
    fn step(&mut self, time: f32, ahead: f32, jams: bool) -> f32 {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let runs = if jams { Self::pace(ahead) } else { 1.0 };
        self.clock += dt * runs;
        self.clock
    }

    fn pace(ahead: f32) -> f32 {
        let slowing = smooth(12.5, 22.0, ahead);
        // Catching: it stands for a moment and lets go again, twice.
        let caught = |at: f32| 1.0 - (1.0 - ((ahead - at) / 1.1).abs()).max(0.0);
        slowing * caught(19.5).min(caught(16.0)).max(0.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_beam_narrows_to_the_lens() {
        let mut last = radius(OPEN.1);
        assert!((last - WIDE).abs() < 0.01);
        for x in 16..=72 {
            let r = radius(x as f32);
            assert!(r <= last && r >= LENS);
            last = r;
        }
        assert_eq!(last, LENS);
    }

    #[test]
    fn a_jammed_film_stands() {
        assert_eq!(Film::pace(30.0), 1.0);
        assert_eq!(Film::pace(10.0), 0.0);
        assert!(Film::pace(19.5) < 0.05 && Film::pace(17.8) > 0.3);
    }
}
