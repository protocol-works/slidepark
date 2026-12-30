//! The zone registry: the four buildings in route order, then the rooms under the hill, then those
//! of the film and those the tram goes on to.
//!
//! Each zone lives in its own file and its own `assets/<name>/` directory, and is owned by one
//! agent. To work on a zone, edit only its file (and add files under its asset directory); this
//! registry and everything outside `src/zones/<name>.rs` stays as it is.

mod cinema;
mod cistern;
mod cutting;
mod deep_end;
pub(crate) mod deep_sky;
mod depot;
pub(crate) use depot::{CAP_SITS, SKY_SIGN, conductors_cap};
mod greenhouse;
pub(crate) mod guests;
mod hall;
mod hotel;
mod house;
mod last_door;
#[cfg(test)]
pub(crate) use last_door::clarity;
pub(crate) use last_door::{
    Afar, DAWN_WGSL, DAY, LEAST, SUN, dawn_there, landing, sees_into, sun_from_there, surface,
};
mod miniature;
mod observatory;
mod pier;
#[cfg(test)]
mod surface_tests;
pub(crate) mod terminus;
pub(crate) mod whale;
mod yous;

pub use greenhouse::away as to_the_matinee;
pub use observatory::{SKY_BALL, WAY_BACK};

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
/// Registry index of Terminus, the last stop of the tram on the last lap, on a cloud.
pub const TERMINUS: usize = 12;
/// Registry index of the Deep Sky, night air and sea in one.
pub const DEEP_SKY: usize = 13;
/// Registry index of the Cutting Room, where time goes both ways.
pub const CUTTING: usize = 14;
/// Registry index of the Other Yous, one room with a floor for everybody one might be.
pub const YOUS: usize = 15;
/// Registry index of the last door.
pub const LAST_DOOR: usize = 16;

/// The four buildings on the park's map, in the order its route visits them, then the rooms under
/// the hill, then those of the third lap and of the last. Each entry of [`crate::links::LINKS`] names the two it joins.
pub const ZONES: [ZoneDef; 17] = [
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
    ZoneDef {
        name: "terminus",
        build: terminus::build,
    },
    ZoneDef {
        name: "deep-sky",
        build: deep_sky::build,
    },
    ZoneDef {
        name: "cutting",
        build: cutting::build,
    },
    ZoneDef {
        name: "yous",
        build: yous::build,
    },
    ZoneDef {
        name: "last-door",
        build: last_door::build,
    },
];
