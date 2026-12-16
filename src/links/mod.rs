//! Links: the rides between buildings. Three waterslides and the tram back up the hill.
//!
//! A link is its own small scene: the player's camera is carried along a [`Rail`] by a
//! [`Rider`], and the zone on the far side is swapped in while both scenes show the same
//! picture: a hidden bend of tube built into both, or a door that fills the view (`seam.rs`).
//!
//! This whole directory belongs to the links agent. The shared game only depends on the items
//! re-exported here: [`Link`], [`LinkDef`], [`LINKS`], [`Rail`], [`Rider`] and [`RideSpec`].
//!
//! - `rail.rs`: the rail, the ride physics and the ride camera.
//! - `tube.rs`: the waterslide tube builder (`tube/` holds its parts and the distant version).
//! - `hill.rs`: the shared exterior set (`hill/`: terrain, sky, flora, buildings, towers).
//! - `meshkit.rs`: merged-mesh and noise helpers.
//! - `join.rs`, `door.rs`, `seam.rs`: how a ride meets the buildings at its ends, so that the
//!   change of scene cannot be seen.
//! - `slides.rs`: the three slide links, each a curve handed to the tube builder.
//! - `tram.rs`: the tram ride from the depot back to the observatory.

#[cfg(test)]
mod clearance_tests;
pub mod door;
mod hill;
pub mod join;
mod meshkit;
mod rail;
pub mod seam;
mod slides;
mod sweep;
mod tram;
pub mod tube;

use relic::prelude::*;

pub use rail::{Rail, RideSpec, Rider};

use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};

/// Drops temporary CPU caches retained across link builds once world loading finishes.
pub(crate) fn clear_build_caches() {
    hill::clear_build_caches();
}

/// A screenshot taken during the scripted playthrough when the ride passes a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideMark {
    /// Fraction of the rail's length, `0.0..=1.0`.
    pub at: f32,
    /// File-name-safe name; the image is written as `<link>-<name>.png`.
    pub name: &'static str,
}

/// One ride, as returned by its `build` function.
pub struct Link {
    /// The link's own scene: the tube or track and the view around it.
    pub scene: Scene,
    /// The path the camera rides.
    pub rail: Rail,
    /// How the ride moves and where the eye sits.
    pub ride: RideSpec,
    /// Post-processing for the ride. Start from [`crate::look::base`].
    pub post: PostProcessConfig,
    /// Named review cameras for `--shots`.
    pub shots: Vec<Shot>,
    /// Playthrough screenshots, by ride progress.
    pub marks: Vec<RideMark>,
    /// A node moved along the rail with the rider (the tram car), if any.
    pub carriage: Option<NodeId>,
    /// Lights that exist only in the bake (see [`crate::zone::BakedLights`]).
    pub baked: BakedLights,
    /// Bake settings; outdoor links usually use [`BakeSpec::disabled`].
    pub bake: BakeSpec,
    /// Optional per-frame animation hook.
    pub animate: Option<Animator>,
}

/// One entry of the link registry.
#[derive(Clone, Copy)]
pub struct LinkDef {
    /// Short lowercase name, used for `--link` and screenshot file names.
    pub name: &'static str,
    /// Builds the link. Its asset directory is `assets/links/`.
    pub build: fn(&mut BuildCtx<'_>) -> BuildResult<Link>,
}

/// The four rides, in route order: `LINKS[i]` leaves zone `i` and arrives in zone `i + 1`
/// (wrapping, so the last one returns to the observatory).
pub const LINKS: [LinkDef; 4] = [
    LinkDef {
        name: "slide-observatory-greenhouse",
        build: slides::observatory_to_greenhouse,
    },
    LinkDef {
        name: "slide-greenhouse-cinema",
        build: slides::greenhouse_to_cinema,
    },
    LinkDef {
        name: "slide-cinema-depot",
        build: slides::cinema_to_depot,
    },
    LinkDef {
        name: "tram-depot-observatory",
        build: tram::build,
    },
];
