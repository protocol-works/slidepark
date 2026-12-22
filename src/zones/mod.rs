//! The zone registry: the four buildings in route order, then the rooms under the hill, then those
//! of the film.
//!
//! Each zone lives in its own file and its own `assets/<name>/` directory, and is owned by one
//! agent. To work on a zone, edit only its file (and add files under its asset directory); this
//! registry and everything outside `src/zones/<name>.rs` stays as it is.

mod cinema;
mod cistern;
mod deep_end;
mod depot;
mod greenhouse;
mod guests;
mod hall;
mod hotel;
mod house;
mod miniature;
mod observatory;
mod pier;
mod stand_in;
#[cfg(test)]
mod surface_tests;
pub(crate) mod whale;

pub use greenhouse::away as to_the_matinee;
pub use observatory::SKY_BALL;

use relic::prelude::Vec3;

use crate::zone::ZoneDef;

pub use hall::footfalls;
pub use whale::GAPS as WHALE_GAPS;

/// What somebody treads on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tread {
    /// Bare concrete.
    Floor,
    /// Shallow water.
    Water,
    /// A slide that hangs free, and gives.
    Slide,
}

/// One step of somebody who can only be heard, and seen by the prints.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footfall {
    /// Seconds after they were counted.
    pub after: f32,
    /// Where the foot comes down.
    pub at: Vec3,
    /// On what.
    pub on: Tread,
}

/// Registry index of the observatory, where the game starts.
pub const OBSERVATORY: usize = 0;
/// Registry index of the greenhouse.
pub const GREENHOUSE: usize = 1;
/// Registry index of the cinema.
pub const CINEMA: usize = 2;
/// Registry index of the tram depot.
pub const DEPOT: usize = 3;
/// Registry index of the Landing Hall, the first room under the hill.
pub const HALL: usize = 4;
/// Registry index of Phase Two, the unfinished hall with the whale.
pub const WHALE: usize = 5;
/// Registry index of the cistern.
pub const CISTERN: usize = 6;
/// Registry index of the Deep End.
pub const DEEP_END: usize = 7;
/// Registry index of the picture house of the third lap: the cinema, and the summer of 1936.
pub const HOUSE: usize = 8;
/// Registry index of the Pier, a sea painted on plywood.
pub const PIER: usize = 9;
/// Registry index of the Hotel, where every room has its own down.
pub const HOTEL: usize = 10;
/// Registry index of the Miniature, a model of the park and the park of the model.
pub const MINIATURE: usize = 11;

/// The four buildings on the park's map, in the order its route visits them, then the rooms under
/// the hill, then those of the third lap. Each entry of [`crate::links::LINKS`] names the two it joins.
pub const ZONES: [ZoneDef; 12] = [
    ZoneDef {
        name: "observatory",
        build: observatory::build,
    },
    ZoneDef {
        name: "greenhouse",
        build: greenhouse::build,
    },
    ZoneDef {
        name: "cinema",
        build: cinema::build,
    },
    ZoneDef {
        name: "depot",
        build: depot::build,
    },
    ZoneDef {
        name: "hall",
        build: hall::build,
    },
    ZoneDef {
        name: "whale",
        build: whale::build,
    },
    ZoneDef {
        name: "cistern",
        build: cistern::build,
    },
    ZoneDef {
        name: "deep-end",
        build: deep_end::build,
    },
    ZoneDef {
        name: "house",
        build: house::build,
    },
    ZoneDef {
        name: "pier",
        build: pier::build,
    },
    ZoneDef {
        name: "hotel",
        build: hotel::build,
    },
    ZoneDef {
        name: "miniature",
        build: miniature::build,
    },
];
