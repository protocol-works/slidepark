//! The wall of the drum as one sees it from inside the picture: a film as wide as the wall, of which the
//! gate is one frame, and which fades away into the sky.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::mats::{Works, glows, slab};
use super::plan::GATE;
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::zone::{BuildCtx, BuildResult};

/// How high the wall of the drum goes: as high as the sun must not look over it.
const TALL: f32 = 58.0;
/// The film: from where to where it goes along X, how high its picture is, and how wide its edges are.
const FILM: (f32, f32) = (-8.6, 10.6);
const HIGH: f32 = 26.0;
/// Where it bends forward over the gate, as the inside of the wall is round, and how far.
const BENDS: (f32, f32) = (6.0, 8.0);
const OUT: f32 = 2.24;

/// Where the painted sky shows what somebody in the picture sees in the direction of `at`.
pub fn sky_uv(at: Vec3) -> [f32; 2] {
    let way = (at - Vec3::new(2.0, 4.2, -5.0)).normalize_or(Vec3::Z);
    // The sky is painted once over the half with the lawn, and this half is its mirror image.
    let round = way.x.atan2(way.z.abs().max(1e-4)) / PI + 0.5;
    let v = ((way.y.clamp(-1.0, 1.0).asin() + 0.16) / 1.72).clamp(0.0, 1.0);
    // Only clouds: the hills would be in the wrong place for whoever stands somewhere else.
    const HILLS: f32 = 0.19;
    let v = if v < HILLS {
        HILLS + 0.3 * (HILLS - v)
    } else {
        v
    };
    let u = 0.5 + 0.5 * (2.0 * (0.11 + 0.78 * round) - 1.0);
    let across = 1.0 - (2.0 * u - 1.0).abs();
    [
        0.02 + 0.96 * across,
        (1.0 - 0.99 * ((v - 0.055) / 0.945)).min(0.998),
    ]
}

/// How far in front of the wall the film is at height `y`.
fn bend(y: f32) -> f32 {
    let k = ((y - BENDS.0) / (BENDS.1 - BENDS.0)).clamp(0.0, 1.0);
    -0.27 - OUT * k * k * (3.0 - 2.0 * k)
}

/// Builds it.
pub fn build(works: &mut Works<'_>, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    // What keeps the sun out.
    let mut wall = Parts::new();
    let over = GATE.2 + 0.75;
    let (left, right) = (GATE.0 - 0.7, GATE.1 + 0.7);
    for (a, b) in [
        (Vec3::new(-34.0, -0.5, -0.24), Vec3::new(left, TALL, 0.25)),
        (Vec3::new(right, -0.5, -0.24), Vec3::new(36.0, TALL, 0.25)),
        (
            Vec3::new(left - 0.01, over, -2.42),
            Vec3::new(right + 0.01, TALL, -1.95),
        ),
        (
            Vec3::new(left - 0.01, over, -2.0),
            Vec3::new(right + 0.01, over + 0.08, 0.25),
        ),
        // Between the two that the sun would look in between.
        (
            Vec3::new(left - 0.03, over, -2.42),
            Vec3::new(left + 0.02, TALL, 0.25),
        ),
    ] {
        slab(&mut wall, a, b);
    }
    works.fix(wall, works.m.dark, "cutting-outside");

    // The sky goes on in front of it, down to the hedge.
    let sky = ctx.texture(works.scene, "sky.jpg", TexKind::Color)?;
    let mut goes_on = Parts::new();
    // Farther than the wall itself: its end would stand against the lawn like a slab.
    for (from, to, z) in [
        (-68.0, left, -0.25),
        (right, 70.0, -0.25),
        (left - 0.01, right + 0.01, -2.43),
    ] {
        goes_on.sheet(30, 40, |u, v| {
            let low = if z < -1.0 { over + 0.6 } else { -0.4 };
            let at = Vec3::new(to + (from - to) * u, low + (TALL - low) * v.powf(1.5), z);
            (at, sky_uv(at))
        });
    }
    let painted = glows(works.scene, sky, 1.05).with_roughness(1.0);
    let goes_on = works.trinket(goes_on, painted, "cutting-sky-on-the-wall");
    works.unshaded(goes_on);

    // The film. Its picture is alone in the middle above the gate, its two edges go down to the ground.
    let map = ctx.texture(works.scene, "strip.jpg", TexKind::Color)?;
    let mut film = Parts::new();
    let wide = FILM.1 - FILM.0;
    for (from, to, low, rows) in [
        (FILM.0, left, 0.0, 60),
        (left, right, over + 0.03, 24),
        (right, FILM.1, 0.0, 60),
    ] {
        film.sheet(6, rows, |u, v| {
            let x = to + (from - to) * u;
            let y = low + (HIGH - low) * v;
            // It is curved a little across, as film is.
            let across = (TAU * 0.5 * (x - FILM.0) / wide).sin();
            (
                Vec3::new(x, y, bend(y) - 0.02 - 0.05 * across),
                // From in there left is right, and so the picture is the right way round.
                [(FILM.1 - x) / wide, 1.0 - y / HIGH],
            )
        });
    }
    // Black, and thinner and thinner on its way up.
    let fades = ctx.texture(works.scene, "strip_fades.png", TexKind::Color)?;
    let look = glows(works.scene, map, 0.62)
        .with_albedo_map(fades)
        .with_roughness(0.32)
        .transparent(1.0);
    let film = works.trinket(film, look, "cutting-back-of-the-film");
    works.unshaded(film);
    Ok(())
}
