//! Loading: builds every zone and link, bakes or loads its light, and gets it ready to play.

use std::path::PathBuf;

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use crate::assets::Assets;
use crate::bake::{BakeQuality, LightStore, light_scene};
use crate::clock::Stopwatch;
use crate::files::Files;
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
    /// Where textures, sounds and shipped bakes are read from.
    pub files: Files,
    /// Also write every final bake here, for the web build (`--export-web`).
    pub export: Option<PathBuf>,
    /// Halve every texture over this many texels at load (a phone or tablet, see
    /// [`crate::assets::shrink`]); `None` loads them whole.
    pub max_texels: Option<u32>,
}

impl Default for LoadOptions {
    /// Everything, at draft quality, from `assets/`, cached in `cache/`.
    fn default() -> Self {
        Self {
            quality: BakeQuality::Draft,
            cache_dir: PathBuf::from("cache"),
            only_zone: None,
            only_link: None,
            files: Files::default(),
            export: None,
            max_texels: None,
        }
    }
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
        Builder::new(options.clone(), None).run()
    }

    /// Builds and lights only link `ride` and the two zones it joins, for looking at one ride
    /// from room to room. `only_zone` and `only_link` are ignored.
    pub fn load_ride(options: &LoadOptions, ride: usize) -> BuildResult<Self> {
        Builder::new(options.clone(), Some(ride)).run()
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

/// One scene of the world, in the order [`Builder`] builds them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    /// A zone, by registry index.
    Zone(usize),
    /// A link, by registry index. Links come after every zone: they join the zones at their
    /// ends.
    Link(usize),
}

impl Part {
    /// Every part, in build order.
    pub fn all() -> impl Iterator<Item = Self> {
        (0..ZONES.len())
            .map(Self::Zone)
            .chain((0..LINKS.len()).map(Self::Link))
    }

    /// The part's registry name, which is also its group in the web build's file list.
    pub fn name(self) -> &'static str {
        match self {
            Self::Zone(index) => ZONES[index].name,
            Self::Link(index) => LINKS[index].name,
        }
    }
}

/// Builds the world one scene at a time, so a caller can show progress between scenes (the
/// browser build does it between frames).
pub struct Builder {
    options: LoadOptions,
    ride: Option<usize>,
    assets: Assets,
    zones: Vec<Option<LoadedZone>>,
    links: Vec<Option<LoadedLink>>,
    /// Index into [`Part::all`] of the next part.
    next: usize,
}

impl Builder {
    /// A builder for what `options` asks for, or, with `ride`, for that link and the two zones
    /// it joins.
    pub fn new(options: LoadOptions, ride: Option<usize>) -> Self {
        Self {
            assets: Assets::with_files(options.files.clone()).with_max_texels(options.max_texels),
            options,
            ride,
            zones: Vec::new(),
            links: Vec::new(),
            next: 0,
        }
    }

    fn wanted(&self, part: Part) -> bool {
        let restricted = self.options.only_zone.is_some() || self.options.only_link.is_some();
        match (part, self.ride) {
            (Part::Zone(index), Some(link)) => index == link || index == (link + 1) % ZONES.len(),
            (Part::Link(index), Some(link)) => index == link,
            (Part::Zone(index), None) => !restricted || self.options.only_zone == Some(index),
            (Part::Link(index), None) => !restricted || self.options.only_link == Some(index),
        }
    }

    /// The parts still to build, in order, skipping those not asked for.
    pub fn remaining(&self) -> impl Iterator<Item = Part> + '_ {
        Part::all().skip(self.next).filter(|p| self.wanted(*p))
    }

    /// Builds the next part (and skips any not asked for before it). Returns the part built,
    /// or `None` when everything is built.
    pub fn step(&mut self) -> BuildResult<Option<Part>> {
        while let Some(part) = Part::all().nth(self.next) {
            self.next += 1;
            let wanted = self.wanted(part);
            match part {
                Part::Zone(_) if !wanted => self.zones.push(None),
                Part::Link(_) if !wanted => self.links.push(None),
                Part::Zone(index) => {
                    let zone = self.build_zone(index)?;
                    self.zones.push(Some(zone));
                    return Ok(Some(part));
                }
                Part::Link(index) => {
                    let link = self.build_link(index)?;
                    self.links.push(Some(link));
                    return Ok(Some(part));
                }
            }
        }
        Ok(None)
    }

    /// Hands off the initial [`World`] once `Part::Zone(0)` (the observatory) has been built,
    /// leaving the remaining zones and links to be streamed into that world via
    /// [`Self::step_into_world`].
    pub fn take_initial_world(&mut self) -> World {
        let mut zones = std::mem::take(&mut self.zones);
        zones.resize_with(ZONES.len(), || None);
        let mut links = std::mem::take(&mut self.links);
        links.resize_with(LINKS.len(), || None);
        World { zones, links }
    }

    /// Builds the next remaining part directly into `world` (used during progressive web boot
    /// after [`Self::take_initial_world`]). Returns the part built, or `None` once complete.
    pub fn step_into_world(&mut self, world: &mut World) -> BuildResult<Option<Part>> {
        while let Some(part) = Part::all().nth(self.next) {
            self.next += 1;
            if !self.wanted(part) {
                continue;
            }
            match part {
                Part::Zone(index) => {
                    let zone = self.build_zone(index)?;
                    if index >= world.zones.len() {
                        world.zones.resize_with(index + 1, || None);
                    }
                    world.zones[index] = Some(zone);
                    return Ok(Some(part));
                }
                Part::Link(index) => {
                    let link = self.build_link_with_zones(index, &mut world.zones)?;
                    if index >= world.links.len() {
                        world.links.resize_with(index + 1, || None);
                    }
                    world.links[index] = Some(link);
                    return Ok(Some(part));
                }
            }
        }
        crate::links::clear_build_caches();
        Ok(None)
    }

    /// The world, once [`Self::step`] has returned `None`.
    pub fn finish(self) -> World {
        crate::links::clear_build_caches();
        World {
            zones: self.zones,
            links: self.links,
        }
    }

    /// Builds everything.
    pub fn run(mut self) -> BuildResult<World> {
        while self.step()?.is_some() {}
        Ok(self.finish())
    }

    fn build_zone(&mut self, index: usize) -> BuildResult<LoadedZone> {
        let def = &ZONES[index];
        let started = Stopwatch::start();
        self.options.files.set_group(def.name);
        let mut ctx = BuildCtx {
            assets: &mut self.assets,
            dir: def.name,
        };
        let mut zone = (def.build)(&mut ctx).map_err(|e| format!("zone '{}': {e}", def.name))?;
        let report = light_scene(
            def.name,
            &mut zone.scene,
            &zone.baked,
            &zone.bake,
            self.options.quality,
            &self.store(),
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
        optimize_scene_meshes(&mut zone.scene);
        let physics = collision_world(&zone.colliders);
        println!(
            "zone {:<12} {:>4} meshes  {:>3} colliders  lightmap {}x{}{}  {:.1}s",
            def.name,
            zone.scene.meshes().len(),
            zone.colliders.len(),
            report.atlas[0],
            report.atlas[1],
            if report.cached { " (cached)" } else { "" },
            started.seconds(),
        );
        Ok(LoadedZone {
            name: def.name,
            zone,
            physics,
            flashlight,
        })
    }

    fn store(&self) -> LightStore<'_> {
        LightStore {
            export: self.options.export.as_deref(),
            ..LightStore::new(&self.options.cache_dir, &self.options.files)
        }
    }

    fn build_link(&mut self, index: usize) -> BuildResult<LoadedLink> {
        let mut zones = std::mem::take(&mut self.zones);
        let result = self.build_link_with_zones(index, &mut zones);
        self.zones = zones;
        result
    }

    fn build_link_with_zones(
        &mut self,
        index: usize,
        zones: &mut [Option<LoadedZone>],
    ) -> BuildResult<LoadedLink> {
        let def = &LINKS[index];
        let started = Stopwatch::start();
        self.options.files.set_group(def.name);
        let mut ctx = BuildCtx {
            assets: &mut self.assets,
            dir: "links",
        };
        let mut link = (def.build)(&mut ctx).map_err(|e| format!("link '{}': {e}", def.name))?;
        let store = LightStore {
            export: self.options.export.as_deref(),
            ..LightStore::new(&self.options.cache_dir, &self.options.files)
        };
        light_scene(
            def.name,
            &mut link.scene,
            &link.baked,
            &link.bake,
            self.options.quality,
            &store,
        )
        .map_err(|e| format!("link '{}': {e}", def.name))?;
        println!(
            "link {:<30} {:>4} meshes  {:.0} m  {:.1}s",
            def.name,
            link.scene.meshes().len(),
            link.rail.length(),
            started.seconds(),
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
        optimize_scene_meshes(&mut link.scene);
        println!(
            "link {:<30} joined  {:.0} m  {:.1}s",
            def.name,
            link.rail.length(),
            started.seconds(),
        );
        Ok(LoadedLink {
            name: def.name,
            link,
            ends: ends?,
        })
    }
}

/// Reorders triangle indices on large custom meshes (`> 256` triangles) with Forsyth's
/// post-transform vertex-cache optimizer. Runs after lightmap baking so UV2 unwrapping and
/// cache keys remain bit-identical.
fn optimize_scene_meshes(scene: &mut Scene) {
    let nodes: Vec<NodeId> = scene
        .meshes()
        .iter()
        .filter_map(|m| match &m.geometry {
            Geometry::Custom(mesh) if mesh.indices.len() > 256 * 3 => Some(m.node),
            _ => None,
        })
        .collect();
    for node in nodes {
        if let Some(entry) = scene.mesh_mut(node)
            && let Geometry::Custom(mesh) = &mut entry.geometry
        {
            std::sync::Arc::make_mut(mesh).optimize_vertex_cache();
        }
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
