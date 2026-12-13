//! Loading: builds every zone and link, bakes or loads its light, and gets it ready to play.

use std::path::PathBuf;
use std::time::Instant;

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use crate::assets::Assets;
use crate::bake::{BakeQuality, light_scene};
use crate::links::seam::{self, Ends};
use crate::links::{LINKS, Link};
use crate::player::collision_world;
use crate::zone::{BuildCtx, BuildResult, Zone};
use crate::zones::ZONES;

/// A zone that is ready to play.
pub struct LoadedZone {
    /// Its registry name.
    pub name: &'static str,
    /// The zone as built, with its light baked.
    pub zone: Zone,
    /// The static collision world made from its colliders.
    pub physics: PhysicsWorld,
    /// Index of the player's flashlight among the scene's spot lights.
    pub flashlight: usize,
}

/// A link that is ready to ride.
pub struct LoadedLink {
    /// Its registry name.
    pub name: &'static str,
    /// The link as built, its rail lengthened to run from room to room.
    pub link: Link,
    /// How the ride meets the zones at its two ends.
    pub ends: Ends,
}

/// What to load and how.
#[derive(Clone, Debug)]
pub struct LoadOptions {
    /// Bake quality.
    pub quality: BakeQuality,
    /// Where bakes are cached.
    pub cache_dir: PathBuf,
    /// Load only this zone (by registry index); `None` loads all.
    pub only_zone: Option<usize>,
    /// Load only this link; `None` loads all (or none when `only_zone` is set).
    pub only_link: Option<usize>,
}

/// Everything that is loaded. Entries skipped by [`LoadOptions`] are `None`.
pub struct World {
    /// Zones by registry index.
    pub zones: Vec<Option<LoadedZone>>,
    /// Links by registry index.
    pub links: Vec<Option<LoadedLink>>,
}

impl World {
    /// Builds and lights what `options` asks for, logging one line per scene.
    pub fn load(options: &LoadOptions) -> BuildResult<Self> {
        Self::load_some(options, None)
    }

    /// Builds and lights only link `ride` and the two zones it joins, for looking at one ride
    /// from room to room. `only_zone` and `only_link` are ignored.
    pub fn load_ride(options: &LoadOptions, ride: usize) -> BuildResult<Self> {
        Self::load_some(options, Some(ride))
    }

    fn load_some(options: &LoadOptions, ride: Option<usize>) -> BuildResult<Self> {
        let mut assets = Assets::new();
        let restricted = options.only_zone.is_some() || options.only_link.is_some();
        let wanted_zone = |index: usize| match ride {
            Some(link) => index == link || index == (link + 1) % ZONES.len(),
            None => !restricted || options.only_zone == Some(index),
        };
        let wanted_link = |index: usize| match ride {
            Some(link) => index == link,
            None => !restricted || options.only_link == Some(index),
        };
        let mut zones = Vec::new();
        for (index, def) in ZONES.iter().enumerate() {
            if !wanted_zone(index) {
                zones.push(None);
                continue;
            }
            let started = Instant::now();
            let mut ctx = BuildCtx {
                assets: &mut assets,
                dir: def.name,
            };
            let mut zone =
                (def.build)(&mut ctx).map_err(|e| format!("zone '{}': {e}", def.name))?;
            let report = light_scene(
                def.name,
                &mut zone.scene,
                &zone.baked,
                &zone.bake,
                options.quality,
                &options.cache_dir,
            )
            .map_err(|e| format!("zone '{}': {e}", def.name))?;
            // The flashlight is added after the bake so it is never baked.
            let flashlight = zone.scene.add_spot_light(
                SpotLight::new(Vec3::ZERO, Vec3::NEG_Z, 0xfff1d6, 0.0, 22.0, 0.42)
                    .with_angles(0.2, 0.42),
            );
            // Puzzle props are added after the bake too: they move, and the bake cache stays
            // valid whatever the puzzle looks like.
            crate::interact::install(&mut zone);
            let physics = collision_world(&zone.colliders);
            println!(
                "zone {:<12} {:>4} meshes  {:>3} colliders  lightmap {}x{}{}  {:.1}s",
                def.name,
                zone.scene.meshes().len(),
                zone.colliders.len(),
                report.atlas[0],
                report.atlas[1],
                if report.cached { " (cached)" } else { "" },
                started.elapsed().as_secs_f32(),
            );
            zones.push(Some(LoadedZone {
                name: def.name,
                zone,
                physics,
                flashlight,
            }));
        }

        let mut links = Vec::new();
        for (index, def) in LINKS.iter().enumerate() {
            if !wanted_link(index) {
                links.push(None);
                continue;
            }
            let started = Instant::now();
            let mut ctx = BuildCtx {
                assets: &mut assets,
                dir: "links",
            };
            let mut link =
                (def.build)(&mut ctx).map_err(|e| format!("link '{}': {e}", def.name))?;
            light_scene(
                def.name,
                &mut link.scene,
                &link.baked,
                &link.bake,
                options.quality,
                &options.cache_dir,
            )
            .map_err(|e| format!("link '{}': {e}", def.name))?;
            println!(
                "link {:<30} {:>4} meshes  {:.0} m  {:.1}s",
                def.name,
                link.scene.meshes().len(),
                link.rail.length(),
                started.elapsed().as_secs_f32(),
            );
            // Join the ride to the rooms at its ends. This comes after the bakes, which it
            // leaves alone: everything it adds is lit by itself.
            let count = zones.len();
            let (a, b) = (index % count, (index + 1) % count);
            let (mut from, mut to) = (zones[a].take(), None);
            if b != a {
                to = zones[b].take();
            }
            let ends = seam::join(
                &mut ctx,
                index,
                &mut link,
                from.as_mut().map(|z| (z.name, &mut z.zone)),
                to.as_mut().map(|z| (z.name, &mut z.zone)),
            )
            .map_err(|e| format!("link '{}': {e}", def.name));
            zones[a] = from;
            if b != a {
                zones[b] = to;
            }
            println!(
                "link {:<30} joined  {:.0} m  {:.1}s",
                def.name,
                link.rail.length(),
                started.elapsed().as_secs_f32(),
            );
            links.push(Some(LoadedLink {
                name: def.name,
                link,
                ends: ends?,
            }));
        }
        Ok(Self { zones, links })
    }

    /// The zone at `index`, if it is loaded.
    pub fn zone(&self, index: usize) -> Option<&LoadedZone> {
        self.zones.get(index).and_then(Option::as_ref)
    }

    /// The link at `index`, if it is loaded.
    pub fn link(&self, index: usize) -> Option<&LoadedLink> {
        self.links.get(index).and_then(Option::as_ref)
    }
}

/// The registry index of the zone called `name`.
pub fn zone_index(name: &str) -> Option<usize> {
    ZONES.iter().position(|z| z.name == name)
}

/// The registry index of the link called `name`.
pub fn link_index(name: &str) -> Option<usize> {
    LINKS.iter().position(|l| l.name == name)
}
