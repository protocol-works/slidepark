//! The zone registry: the four buildings in route order.
//!
//! Each zone lives in its own file and its own `assets/<name>/` directory, and is owned by one
//! agent. To work on a zone, edit only its file (and add files under its asset directory); this
//! registry and everything outside `src/zones/<name>.rs` stays as it is.

mod cinema;
mod depot;
mod greenhouse;
mod observatory;
#[allow(
    dead_code,
    reason = "the placeholder room is unused once every stub zone is replaced"
)]
mod stub;
#[cfg(test)]
mod surface_tests;

use crate::zone::ZoneDef;

/// The buildings in the order the route visits them. `crate::links::LINKS[i]` leaves `ZONES[i]`.
pub const ZONES: [ZoneDef; 4] = [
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
];
