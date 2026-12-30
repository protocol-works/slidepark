//! Loading: builds every zone and link, bakes or loads its light, and gets it ready to play.

use std::path::PathBuf;
use std::sync::Arc;

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use crate::assets::{Assets, TexKind};
use crate::bake::{
    BakeQuality, BakedLight, FilmLight, LightStore, SecondLight, light_model,
    light_scene_with_predecoded,
};
use crate::clock::Stopwatch;
use crate::files::Files;
use crate::links::seam::{self, Ends, Gates, Laid, Lining};
use crate::links::{LINKS, Link};
use crate::player::collision_world;
use crate::zone::{BuildCtx, BuildResult, Zone};
use crate::zones::{LAST_DOOR, OBSERVATORY, ZONES};

mod meshes;
mod textures;
#[cfg(test)]
mod shape_tests;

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
    /// The light of 1936, when [`LoadOptions::second_light`] asks for one and the room has it.
    pub film_light: Option<FilmLight>,
}

// The streaming worker builds zones and links off the game thread and hands them over whole.
const _: fn() = || {
    fn is_send<T: Send>() {}
    is_send::<LoadedZone>();
    is_send::<LoadedLink>();
};

impl LoadedZone {
    /// The scenes to keep on the GPU while this zone may be entered: its own, and what stands for the
    /// light of the year that is not shown.
    pub fn scenes(&self) -> impl Iterator<Item = &Scene> {
        let hidden = self.film_light.iter().flat_map(FilmLight::hidden);
        std::iter::once(&self.zone.scene).chain(hidden)
    }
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
    /// Whether rooms get the lamps of their 1936 as a second bake, as on a headset.
    pub second_light: SecondLight,
    /// Halve every texture over this many texels at load (a phone or tablet, see
    /// [`crate::assets::shrink`]); `None` loads them whole.
    pub max_texels: Option<u32>,
    /// Optional tighter texel budget for non-color data maps (`_normal`, `_roughness`, `_ao`,
    /// `_height`); falls back to `max_texels` when `None`.
    pub data_max_texels: Option<u32>,
    /// Whether colour with nothing fine in it is halved once more, as on a phone or tablet.
    pub plain_halved: bool,
    /// Anisotropic filtering ratio applied to loaded textures (`1..=16`, default `8`).
    pub anisotropy: u8,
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
            second_light: SecondLight::Off,
            max_texels: None,
            data_max_texels: None,
            plain_halved: false,
            anisotropy: 8,
        }
    }
}

/// Everything that is loaded. Entries skipped by [`LoadOptions`] are `None`.
pub struct World {
    /// Zones by registry index.
    pub zones: Vec<Option<LoadedZone>>,
    /// Links by registry index.
    pub links: Vec<Option<LoadedLink>>,
    /// The tube linings that take turns behind one opening, because the rides through it look
    /// different.
    pub linings: Vec<Lining>,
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
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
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
    /// Every tube lining the links have built into the zones so far.
    linings: Vec<Lining>,
    /// The meshes of the scenes built so far.
    meshes: meshes::SharedMeshes,
    /// Their textures.
    textures: textures::SharedTextures,
    /// Index into [`Part::all`] of the next part.
    next: usize,
}

impl Builder {
    /// A builder for what `options` asks for, or, with `ride`, for that link and the two zones
    /// it joins.
    pub fn new(options: LoadOptions, ride: Option<usize>) -> Self {
        Self {
            assets: Assets::with_files(options.files.clone())
                .with_max_texels(options.max_texels)
                .with_data_max_texels(options.data_max_texels)
                .with_plain_halved(options.plain_halved)
                .with_anisotropy(options.anisotropy),
            options,
            ride,
            zones: Vec::new(),
            links: Vec::new(),
            linings: Vec::new(),
            meshes: meshes::SharedMeshes::default(),
            textures: textures::SharedTextures::default(),
            next: 0,
        }
    }

    fn wanted(&self, part: Part) -> bool {
        let restricted = self.options.only_zone.is_some() || self.options.only_link.is_some();
        match (part, self.ride) {
            (Part::Zone(index), Some(link)) => index == LINKS[link].from || index == LINKS[link].to,
            (Part::Link(index), Some(link)) => index == link,
            (Part::Zone(index), None) => {
                let only = self.options.only_zone;
                // The observatory is what one sees through the last door.
                !restricted
                    || only == Some(index)
                    || (only == Some(LAST_DOOR) && index == OBSERVATORY)
            }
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

    /// The scene of `part`, once it is built.
    pub fn scene_mut(&mut self, part: Part) -> Option<&mut Scene> {
        match part {
            Part::Zone(index) => {
                let zone = self.zones.get_mut(index)?.as_mut()?;
                Some(&mut zone.zone.scene)
            }
            Part::Link(index) => {
                let link = self.links.get_mut(index)?.as_mut()?;
                Some(&mut link.link.scene)
            }
        }
    }

    /// See [`is_filmed`].
    pub fn is_filmed(&self, part: Part) -> bool {
        is_filmed(part, &self.links)
    }

    /// Lets go of the pixels of every texture that is held for later scenes and that `keep` keeps
    /// a copy of elsewhere ([`Assets::release`]). What the rides paint themselves they hold for
    /// every world there is: [`crate::links::release_textures`].
    pub fn release_textures(&mut self, mut keep: impl FnMut(&mut Texture2D) -> bool) {
        self.assets.release(&mut keep);
        self.textures.release(keep);
    }

    /// The world, once [`Self::step`] has returned `None`.
    pub fn finish(mut self) -> World {
        crate::links::clear_build_caches();
        open_portals(&mut self.zones);
        World {
            zones: self.zones,
            links: self.links,
            linings: seam::contested(self.linings),
        }
    }

    /// Builds everything.
    pub fn run(mut self) -> BuildResult<World> {
        while self.step()?.is_some() {}
        Ok(self.finish())
    }

    fn build_zone(&mut self, index: usize) -> BuildResult<LoadedZone> {
        let mut loaded = build_zone_single(index, &self.options, &mut self.assets, None)?;
        self.share(&mut loaded.zone.scene, index == OBSERVATORY);
        Ok(loaded)
    }

    fn build_link(&mut self, index: usize) -> BuildResult<LoadedLink> {
        let mut loaded = build_link_single(
            index,
            &self.options,
            &mut self.assets,
            &mut self.linings,
            &mut self.zones,
            None,
        )?;
        let filmed = loaded.link.bore.is_some_and(|bore| bore.open.0);
        self.share(&mut loaded.link.scene, filmed);
        // Joining the ride has added to the zones at its ends.
        for end in [LINKS[index].from, LINKS[index].to] {
            if let Some(mut zone) = self.zones.get_mut(end).and_then(Option::take) {
                self.share(&mut zone.zone.scene, end == OBSERVATORY);
                self.zones[end] = Some(zone);
            }
        }
        Ok(loaded)
    }

    /// Makes `scene` hold what an earlier one has too only once. See [`is_filmed`] for `filmed`.
    fn share(&mut self, scene: &mut Scene, filmed: bool) {
        self.meshes.share(scene);
        let budget = [TexKind::Color, TexKind::Data].map(|kind| self.assets.max_texels(kind));
        self.textures.share(scene, budget.into(), filmed);
    }
}

/// Whether the scene of `part` is also filmed for an opening of a room ([`crate::portal`]): what films it
/// fetches its textures anew, and needs their pixels. `links` are those that are loaded.
pub(crate) fn is_filmed(part: Part, links: &[Option<LoadedLink>]) -> bool {
    match part {
        // One looks into it through the last door.
        Part::Zone(index) => index == OBSERVATORY,
        Part::Link(index) => (links.get(index).and_then(Option::as_ref))
            .and_then(|loaded| loaded.link.bore)
            .is_some_and(|bore| bore.open.0),
    }
}

/// Puts the rooms of `zones` behind the doorways that show them, as they are now that they are lit. A copy of a room
/// shares its meshes and textures, so this is cheap enough for a room that comes in during play.
pub(crate) fn open_portals(zones: &mut [Option<LoadedZone>]) {
    let mut seen = Vec::new();
    for (at, zone) in zones.iter().enumerate() {
        let portals = zone.iter().flat_map(|zone| zone.zone.portals.iter());
        for (i, portal) in portals.enumerate() {
            if let Some(Some(other)) = zones.get(portal.zone) {
                seen.push((at, i, Arc::new(other.zone.scene.clone())));
            }
        }
    }
    for (at, i, room) in seen {
        if let Some(Some(zone)) = zones.get_mut(at) {
            let zone = &mut zone.zone;
            if let Some(portal) = zone.portals.get(i) {
                portal.show(&mut zone.scene, room);
            }
        }
    }
}

pub(crate) fn build_zone_single(
    index: usize,
    options: &LoadOptions,
    assets: &mut Assets,
    predecoded: Option<BakedLight>,
) -> BuildResult<LoadedZone> {
    let def = &ZONES[index];
    let started = Stopwatch::start();
    options.files.set_group(def.name);
    let mut ctx = BuildCtx {
        assets,
        dir: def.name,
    };
    let mut zone = (def.build)(&mut ctx).map_err(|e| format!("zone '{}': {e}", def.name))?;
    let store = LightStore {
        export: options.export.as_deref(),
        second: &options.second_light,
        ..LightStore::new(&options.cache_dir, &options.files)
    };
    let (report, mut film_light) = light_scene_with_predecoded(
        def.name,
        &mut zone.scene,
        &zone.baked,
        &zone.bake,
        options.quality,
        &store,
        predecoded,
    )
    .map_err(|e| format!("zone '{}': {e}", def.name))?;
    // The flashlight is added after the bake so it is never baked.
    let flashlight = zone.scene.add_spot_light(
        SpotLight::new(Vec3::ZERO, Vec3::NEG_Z, 0xfff1d6, 0.0, 22.0, 0.42).with_angles(0.2, 0.42),
    );
    // Puzzle props are added after the bake too: they move, and the bake cache stays
    // valid whatever the puzzle looks like.
    crate::interact::install(&mut zone);
    if let Some(light) = &mut film_light {
        let how = (&zone.baked, &zone.bake);
        light_model(
            def.name,
            &mut zone.scene,
            how,
            light,
            options.quality,
            &store,
        )
        .map_err(|e| format!("zone '{}': {e}", def.name))?;
    }
    meshes::settle(&mut zone.scene, SceneMark::default());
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
        film_light,
    })
}

pub(crate) fn build_link_single(
    index: usize,
    options: &LoadOptions,
    assets: &mut Assets,
    linings: &mut Vec<Lining>,
    zones: &mut [Option<LoadedZone>],
    predecoded: Option<BakedLight>,
) -> BuildResult<LoadedLink> {
    let link = build_link_alone(index, options, assets, predecoded, None)?;
    let (loaded, joined) = join_link(index, assets, linings, zones, link)?;
    for (end, from) in [
        (LINKS[index].from, joined.from),
        (LINKS[index].to, joined.to),
    ] {
        if let (Some(Some(zone)), Some(from)) = (zones.get_mut(end), from) {
            meshes::settle(&mut zone.zone.scene, from);
        }
    }
    Ok(loaded)
}

/// A link built and lit on its own, perhaps with its own side of the joins laid.
pub(crate) struct LinkAlone {
    /// The link.
    pub link: Link,
    /// Its side of the joins, when the gates of both its zones were known at build time.
    pub laid: Option<Laid>,
}

/// How many meshes and instanced meshes a scene held before a step added more, so that a later
/// pass can treat only what was added.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct SceneMark {
    /// Number of entries in [`Scene::meshes`].
    pub meshes: usize,
    /// Number of entries in [`Scene::instanced_meshes`].
    pub instanced: usize,
}

impl SceneMark {
    /// What `scene` holds now.
    pub fn of(scene: &Scene) -> Self {
        Self {
            meshes: scene.meshes().len(),
            instanced: scene.instanced_meshes().len(),
        }
    }
}

/// What [`join_link`] added to each scene: the marks taken just before it ran.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Joined {
    /// The link's own scene.
    pub link: SceneMark,
    /// The zone the link leaves, if it was loaded.
    pub from: Option<SceneMark>,
    /// The zone the link arrives in, if it was loaded.
    pub to: Option<SceneMark>,
}

/// Builds and lights link `index` on its own, not yet joined to the zones at its ends, and with
/// `gates` (those of the zone it leaves and the zone it arrives in) lays its own side of the
/// joins too. Touches no zone, so the streaming worker runs it off the game thread.
pub(crate) fn build_link_alone(
    index: usize,
    options: &LoadOptions,
    assets: &mut Assets,
    predecoded: Option<BakedLight>,
    gates: Option<(&Gates, &Gates)>,
) -> BuildResult<LinkAlone> {
    let def = &LINKS[index];
    let started = Stopwatch::start();
    options.files.set_group(def.name);
    let mut ctx = BuildCtx {
        assets,
        dir: "links",
    };
    let mut link = (def.build)(&mut ctx).map_err(|e| format!("link '{}': {e}", def.name))?;
    let store = LightStore {
        export: options.export.as_deref(),
        ..LightStore::new(&options.cache_dir, &options.files)
    };
    light_scene_with_predecoded(
        def.name,
        &mut link.scene,
        &link.baked,
        &link.bake,
        options.quality,
        &store,
        predecoded,
    )
    .map_err(|e| format!("link '{}': {e}", def.name))?;
    let laid = gates
        .map(|(from, to)| seam::lay(&mut ctx, &mut link, Some(from), Some(to)))
        .transpose()
        .map_err(|e| format!("link '{}': {e}", def.name))?;
    meshes::settle(&mut link.scene, SceneMark::default());
    println!(
        "link {:<30} {:>4} meshes  {:.0} m  {:.1}s{}",
        def.name,
        link.scene.meshes().len(),
        link.rail.length(),
        started.seconds(),
        if laid.is_some() { "  (laid)" } else { "" },
    );
    Ok(LinkAlone { link, laid })
}

/// Joins a link built by [`build_link_alone`] to the rooms at its ends that are loaded in
/// `zones`. This comes after the bakes, which it leaves alone: everything it adds is lit by
/// itself. Returns the loaded link and what was added where.
pub(crate) fn join_link(
    index: usize,
    assets: &mut Assets,
    linings: &mut Vec<Lining>,
    zones: &mut [Option<LoadedZone>],
    alone: LinkAlone,
) -> BuildResult<(LoadedLink, Joined)> {
    let LinkAlone { mut link, laid } = alone;
    let def = &LINKS[index];
    let started = Stopwatch::start();
    let mark = |zones: &[Option<LoadedZone>], z: usize| {
        (zones.get(z).and_then(Option::as_ref)).map(|l| SceneMark::of(&l.zone.scene))
    };
    let joined = Joined {
        link: SceneMark::of(&link.scene),
        from: mark(zones, def.from),
        to: mark(zones, def.to),
    };
    let mut ctx = BuildCtx {
        assets,
        dir: "links",
    };
    let ends = match laid {
        Some(laid) => seam::join_laid(&mut ctx, linings, index, def, &mut link, laid, zones),
        None => seam::join(&mut ctx, linings, index, def, &mut link, zones),
    }
    .map_err(|e| format!("link '{}': {e}", def.name))?;
    meshes::settle(&mut link.scene, joined.link);
    println!(
        "link {:<30} joined  {:.0} m  {:.3}s",
        def.name,
        link.rail.length(),
        started.seconds(),
    );
    let loaded = LoadedLink {
        name: def.name,
        link,
        ends,
    };
    Ok((loaded, joined))
}

/// The registry index of the zone called `name`.
pub fn zone_index(name: &str) -> Option<usize> {
    ZONES.iter().position(|z| z.name == name)
}

/// The registry index of the link called `name`.
pub fn link_index(name: &str) -> Option<usize> {
    LINKS.iter().position(|l| l.name == name)
}
