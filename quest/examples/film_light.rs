//! Bakes the lamps of 1936 that never move into a second light for the rooms named, and writes it
//! to where `quest/run.sh` takes it from. Do it again when a room's shape or lamps have changed.
//!
//! usage: cargo run --release --example film_light -- [ROOM...], from the root of the repository

use std::path::PathBuf;

use slidepark::bake::{BakeQuality, SecondLight};
use slidepark::world::{LoadOptions, World, zone_index};
use slidepark::zone::BuildResult;

fn main() -> BuildResult<()> {
    for room in std::env::args().skip(1) {
        let zone = zone_index(&room).ok_or_else(|| format!("unknown room '{room}'"))?;
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Final,
            only_zone: Some(zone),
            second_light: SecondLight::Export(PathBuf::from("quest/light")),
            ..LoadOptions::default()
        })?;
        let lit = (world.zones.get(zone).and_then(Option::as_ref))
            .is_some_and(|loaded| loaded.film_light.is_some());
        println!("{room}: {}", if lit { "written" } else { "has no 1936" });
    }
    Ok(())
}
