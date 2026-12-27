//! Links: the rides between the rooms. The waterslides of both laps and the tram back up the hill.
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
//! - `under.rs`: the rides under the hill, closed from end to end.
//! - `reels.rs`: the rides of the third lap, which are pieces of film.
//! - `whale.rs`: the whale that keeps pace with one of them, and is met again.
//! - `tram.rs`: the tram ride from the depot back to the observatory.
//! - `late.rs`: the last tram, up into the sky; `lucid.rs`: the slides from its terminus and back.

#[cfg(test)]
mod clearance_tests;
pub mod cord;
pub mod door;
mod hill;
pub mod join;
pub(crate) mod late;
mod lucid;
mod meshkit;
mod rail;
mod reels;
pub mod seam;
mod slides;
mod sweep;
mod tram;
pub mod tube;
mod under;
pub(crate) mod whale;

pub(crate) use late::station;
pub use lucid::ear;
pub use lucid::strike::{IN_A_ROW as STRIKES_IN_A_ROW, PAUSE as STRIKE_PAUSE};
pub use under::{SIGN_DARK, called, heard, offices};

use relic::prelude::*;

pub use rail::{Own, Rail, RideSpec, Rider};

use crate::zone::{Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, Shot};
use crate::zones::{
    CINEMA, CISTERN, CUTTING, DEEP_END, DEEP_SKY, DEPOT, GREENHOUSE, HALL, HOTEL, HOUSE, LAST_DOOR,
    MINIATURE, OBSERVATORY, PIER, TERMINUS, WHALE, YOUS,
};

/// Drops temporary CPU caches retained across link builds once world loading finishes.
pub(crate) fn clear_build_caches() {
    hill::clear_build_caches();
}

/// Lets go of the pixels of every texture that is held for later rides and that `keep` keeps a
/// copy of elsewhere, releasing the handle it is given.
pub(crate) fn release_textures(keep: &mut dyn FnMut(&mut Texture2D) -> bool) {
    hill::release_textures(keep);
}

/// A screenshot taken during the scripted playthrough when the ride passes a point.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideMark {
    /// Fraction of the rail's length, `0.0..=1.0`.
    pub at: f32,
    /// File-name-safe name; the image is written as `<link>-<name>.png`.
    pub name: &'static str,
}

/// What joining a slide to the rooms at its ends needs to know about its tube.
#[derive(Clone, Copy, Debug)]
pub struct Bore {
    /// The slide's tube style, which the hidden tube at each end is built with.
    pub style: tube::TubeStyle,
    /// The slide's colour at the top and at the bottom, sRGB.
    pub colors: (u32, u32),
    /// The rider's scripted glances as `(metres along the course, yaw, pitch)`.
    pub gaze: &'static [(f32, f32, f32)],
    /// What there is of the ride in the closed tube on either side of it.
    pub(in crate::links) signs: Option<reels::Signs>,
    /// Whether the ride begins and whether it ends in the open: through an opening of the room
    /// ([`crate::zone::Gate::Open`]), without any tube.
    pub open: (bool, bool),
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
    /// The tube the rider slides down; `None` for the tram.
    pub bore: Option<Bore>,
    /// A node moved along the rail with the rider (the tram car), if any.
    pub carriage: Option<NodeId>,
    /// Lights that exist only in the bake (see [`crate::zone::BakedLights`]).
    pub baked: BakedLights,
    /// Bake settings; outdoor links usually use [`BakeSpec::disabled`].
    pub bake: BakeSpec,
    /// Optional per-frame animation hook.
    pub animate: Option<Animator>,
    /// The one thing to use on the way, if there is one.
    pub cord: Option<cord::Cord>,
}

/// One entry of the link registry.
#[derive(Clone, Copy)]
pub struct LinkDef {
    /// Short lowercase name, used for `--link` and screenshot file names.
    pub name: &'static str,
    /// Registry index of the zone it leaves.
    pub from: usize,
    /// Registry index of the zone it arrives in.
    pub to: usize,
    /// Builds the link. Its asset directory is `assets/links/`.
    pub build: fn(&mut BuildCtx<'_>) -> BuildResult<Link>,
}

/// The rides. The first to leave each zone is the one on the park's own map, so the first four
/// are the park's loop; [`crate::route`] decides when a way out leads anywhere else.
pub const LINKS: [LinkDef; 29] = [
    LinkDef {
        name: "slide-observatory-greenhouse",
        from: OBSERVATORY,
        to: GREENHOUSE,
        build: slides::observatory_to_greenhouse,
    },
    LinkDef {
        name: "slide-greenhouse-cinema",
        from: GREENHOUSE,
        to: CINEMA,
        build: slides::greenhouse_to_cinema,
    },
    LinkDef {
        name: "slide-cinema-depot",
        from: CINEMA,
        to: DEPOT,
        build: slides::cinema_to_depot,
    },
    LinkDef {
        name: "tram-depot-observatory",
        from: DEPOT,
        to: OBSERVATORY,
        build: tram::build,
    },
    LinkDef {
        name: "slide-observatory-hall",
        from: OBSERVATORY,
        to: HALL,
        build: under::observatory_to_hall,
    },
    LinkDef {
        name: "slide-hall-hall",
        from: HALL,
        to: HALL,
        build: under::hall_to_hall,
    },
    LinkDef {
        name: "slide-hall-whale",
        from: HALL,
        to: WHALE,
        build: under::hall_to_whale,
    },
    LinkDef {
        name: "slide-whale-hall",
        from: WHALE,
        to: HALL,
        build: under::whale_to_hall,
    },
    LinkDef {
        name: "slide-hall-cistern",
        from: HALL,
        to: CISTERN,
        build: under::hall_to_cistern,
    },
    LinkDef {
        name: "slide-cistern-hall",
        from: CISTERN,
        to: HALL,
        build: under::cistern_to_hall,
    },
    LinkDef {
        name: "slide-hall-deep-end",
        from: HALL,
        to: DEEP_END,
        build: under::hall_to_deep_end,
    },
    LinkDef {
        name: "slide-deep-end-hall",
        from: DEEP_END,
        to: HALL,
        build: under::deep_end_to_hall,
    },
    LinkDef {
        name: "slide-hall-greenhouse",
        from: HALL,
        to: GREENHOUSE,
        build: under::hall_to_greenhouse,
    },
    LinkDef {
        name: "slide-greenhouse-house",
        from: GREENHOUSE,
        to: HOUSE,
        build: slides::greenhouse_to_cinema,
    },
    LinkDef {
        name: "film-house-pier",
        from: HOUSE,
        to: PIER,
        build: reels::house_to_pier,
    },
    LinkDef {
        name: "beam-pier-house",
        from: PIER,
        to: HOUSE,
        build: reels::pier_to_house,
    },
    LinkDef {
        name: "corridor-house-hotel",
        from: HOUSE,
        to: HOTEL,
        build: reels::house_to_hotel,
    },
    LinkDef {
        name: "beam-hotel-house",
        from: HOTEL,
        to: HOUSE,
        build: reels::hotel_to_house,
    },
    LinkDef {
        name: "model-house-miniature",
        from: HOUSE,
        to: MINIATURE,
        build: reels::house_to_miniature,
    },
    LinkDef {
        name: "beam-miniature-house",
        from: MINIATURE,
        to: HOUSE,
        build: reels::miniature_to_house,
    },
    LinkDef {
        name: "slide-house-depot",
        from: HOUSE,
        to: DEPOT,
        build: slides::cinema_to_depot,
    },
    LinkDef {
        name: "tram-depot-terminus",
        from: DEPOT,
        to: TERMINUS,
        build: late::build,
    },
    LinkDef {
        name: "slide-terminus-deep-sky",
        from: TERMINUS,
        to: DEEP_SKY,
        build: lucid::terminus_to_deep_sky,
    },
    LinkDef {
        name: "slide-deep-sky-terminus",
        from: DEEP_SKY,
        to: TERMINUS,
        build: lucid::deep_sky_to_terminus,
    },
    LinkDef {
        name: "slide-terminus-cutting",
        from: TERMINUS,
        to: CUTTING,
        build: lucid::terminus_to_cutting,
    },
    LinkDef {
        name: "slide-cutting-terminus",
        from: CUTTING,
        to: TERMINUS,
        build: lucid::cutting_to_terminus,
    },
    LinkDef {
        name: "slide-terminus-yous",
        from: TERMINUS,
        to: YOUS,
        build: lucid::terminus_to_yous,
    },
    LinkDef {
        name: "slide-yous-terminus",
        from: YOUS,
        to: TERMINUS,
        build: lucid::yous_to_terminus,
    },
    LinkDef {
        name: "slide-terminus-last-door",
        from: TERMINUS,
        to: LAST_DOOR,
        build: lucid::terminus_to_last_door,
    },
];

/// Registry index of the slide out of the greenhouse on the third lap.
pub const MATINEE: usize = 13;
/// Registry indices of the rides out of the picture house, by reels brought back, and of those
/// that bring a reel back.
pub const AWAY: [usize; 3] = [14, 16, 18];
/// See [`AWAY`].
pub const BACK: [usize; 3] = [15, 17, 19];

/// Registry index of the slide out of the picture house once the film is over.
pub const EVENING: usize = 20;
/// Registry index of the last tram, which goes on up into the sky.
pub const LATE_TRAM: usize = 21;
/// Registry indices of the rides out of Terminus, by constellations lit, and of those that lead back
/// there from a room whose own is lit.
pub const ONWARD: [usize; 4] = [22, 24, 26, 28];
/// See [`ONWARD`].
pub const RETURN: [usize; 3] = [23, 25, 27];

/// Registry index of the tram.
pub const TRAM: usize = 3;
/// Registry index of the slide that leaves the observatory on the second lap.
pub const DOWN: usize = 4;
/// Registry index of the ride from the Landing Hall back to itself: a wrong mouth.
pub const ROUND: usize = 5;
/// Registry indices of the rides the hall's right mouths lead to, in the order they are found.
pub const RIGHT: [usize; 4] = [6, 8, 10, 12];
