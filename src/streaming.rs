//! Resident-window zone and link streaming with a background build thread (`--features
//! streaming`, non-`wasm32` only).
//!
//! Instead of holding all 21 scenes (`8` zones + `13` links, ~2.7 GB PSS on Quest 3) decoded in
//! RAM and VRAM simultaneously, [`ZoneStreamer`] keeps only the active scene's reachable window
//! (`3–4` scenes: current zone, outgoing link(s), destination zone(s)) resident in [`World`].
//!
//! Upcoming scenes are built whole on a worker thread (`worker.rs`) and installed by moving
//! them into the world; scenes that leave the window are sent back to the worker to be freed.
//! All the game thread does at a change of scene is that move and joining a ride's tube into
//! the rooms at its ends, one join per frame. It waits for the worker only when the scene the
//! player is in, or is about to enter, is not built yet.

mod boot;
mod worker;

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use relic::prelude::*;

use crate::assets::Assets;
use crate::bake::FilmLight;
use crate::game::{Game, Mode, Stage};
use crate::links::LINKS;
use crate::links::seam::{self, End, Gates, Lining};
use crate::vr::VrConfig;
use crate::vr::bake::VrBakedTextures;
use crate::world::{LinkAlone, LoadOptions, LoadedLink, LoadedZone, Part, World, join_link};
use crate::zone::BuildResult;
use crate::zones::ZONES;

use boot::windows_for_mode;
pub use boot::{StreamingBoot, desired_window};
use worker::{Built, ReadyLink, Request, Worker};

/// Distance from a slide exit mouth within which an outgoing link and its destination zone are
/// guaranteed resident immediately so walking into a mouth never hits an unloaded slot.
const URGENT_EXIT_METERS: f32 = 7.5;

/// Frame interval between GPU warm keepalive touches (well under the `240`-frame
/// `Renderer` `EVICT_AFTER_FRAMES`) so pre-warmed resident scenes stay hot in VRAM before the
/// player enters the slide, even with every resident scene of the nine-mouth hall taking turns.
pub const GPU_WARM_KEEPALIVE_FRAMES: u64 = 90;

/// Notification emitted when [`ZoneStreamer`] changes what [`Game::world`] holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamEvent {
    /// `world.zones[zone]` holds a freshly built scene, rebound on `Game`.
    ZoneInstalled(usize),
    /// `world.links[link]` holds a freshly built and joined scene.
    LinkInstalled(usize),
    /// `world.zones[zone]` was emptied.
    ZoneEvicted(usize),
    /// `world.links[link]` was emptied.
    LinkEvicted(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WarmStatus {
    /// Newly streamed-in scene needing incremental budgeted GPU upload/pipeline warming.
    Pending,
    /// Fully warmed at `frame`; re-ping every [`GPU_WARM_KEEPALIVE_FRAMES`].
    Warmed { frame: u64 },
}

/// Runtime resident-window scene streamer paired with a background build thread.
pub struct ZoneStreamer {
    vr: Option<VrConfig>,
    /// The links' textures, for joining a ride's tube into its rooms on the game thread.
    join_assets: Assets,
    all_linings: Vec<Lining>,
    req_tx: Sender<Request>,
    res_rx: Receiver<Built>,
    worker: Option<JoinHandle<()>>,
    in_flight: HashSet<Part>,
    ready_zones: HashMap<usize, (Box<LoadedZone>, u64)>,
    ready_links: HashMap<usize, Box<ReadyLink>>,
    /// The worker's number of the build of every resident zone it built.
    installed: HashMap<usize, u64>,
    warm_state: HashMap<Part, WarmStatus>,
    events: Vec<StreamEvent>,
}

impl Drop for ZoneStreamer {
    fn drop(&mut self) {
        let _ = self.req_tx.send(Request::Stop);
        if let Some(handle) = self.worker.take() {
            let _ = handle.join();
        }
    }
}

impl ZoneStreamer {
    pub(super) fn spawn(
        options: LoadOptions,
        vr: Option<VrConfig>,
        bakes: VrBakedTextures,
        assets: Assets,
        all_linings: Vec<Lining>,
        warm_state: HashMap<Part, WarmStatus>,
        gates: HashMap<usize, Gates>,
    ) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<Request>();
        let (res_tx, res_rx) = mpsc::channel::<Built>();
        let join_assets = assets.share_dirs(&["links"]);
        let worker = Worker {
            options,
            vr,
            bakes,
            assets,
            gates,
            held: HashMap::new(),
            builds: 0,
        };
        let handle = thread::spawn(move || worker.run(req_rx, res_tx));
        Self {
            vr,
            join_assets,
            all_linings,
            req_tx,
            res_rx,
            worker: Some(handle),
            in_flight: HashSet::new(),
            ready_zones: HashMap::new(),
            ready_links: HashMap::new(),
            installed: HashMap::new(),
            warm_state,
            events: Vec::new(),
        }
    }

    /// Updates the active [`VrConfig`] applied to newly streamed-in scenes (e.g. after a live VR
    /// Settings Menu preset switch).
    pub fn set_vr_config(&mut self, vr: Option<VrConfig>) {
        self.vr = vr;
        let _ = self.req_tx.send(Request::Vr(vr));
    }

    /// Number of currently resident scenes (`zones + links`) in `world`.
    pub fn resident_count(world: &World) -> usize {
        world.zones.iter().filter(|z| z.is_some()).count()
            + world.links.iter().filter(|l| l.is_some()).count()
    }

    /// Advances streaming for the current frame: takes in what the worker has built, evicts
    /// scenes outside the reachable resident window, asks the worker for upcoming scenes, and
    /// installs ready ones (at most one tube join per frame unless the player needs it now).
    pub fn step(&mut self, game: &mut Game) -> BuildResult<&[StreamEvent]> {
        self.events.clear();
        self.drain_worker()?;

        let (desired, preheat) = windows_for_mode(game.mode(), game.route());

        self.evict_outside(game, &desired, &preheat);
        for &part in desired.iter().chain(&preheat) {
            if !is_resident(&game.world, part) {
                self.request(part);
            }
        }

        let urgent = is_exit_urgent(game);
        let mut joined_this_frame = false;
        for &part in &desired {
            if is_resident(&game.world, part) || !ends_resident(&game.world, part) {
                continue;
            }
            let now = is_required_now(game, part) || urgent;
            if now {
                self.wait_for(part)?;
            }
            if part_is_link(part) && joined_this_frame && !now {
                continue;
            }
            if self.install(part, game)? && part_is_link(part) {
                joined_this_frame = true;
            }
        }
        Ok(&self.events)
    }

    /// Synchronously loads `zone` (and its outgoing resident window) so an immediate VR Settings
    /// Menu `JumpZone(zone)` always lands in a fully built, rebound room.
    pub fn ensure_zone_ready(
        &mut self,
        zone: usize,
        game: &mut Game,
    ) -> BuildResult<&[StreamEvent]> {
        self.events.clear();
        self.drain_worker()?;
        let route = game.route().moved_to(zone);
        let desired = desired_window(Stage::Zone(zone), route);
        for &part in &desired {
            if !is_resident(&game.world, part) {
                self.request(part);
            }
        }
        for part in desired {
            if !is_resident(&game.world, part) && ends_resident(&game.world, part) {
                self.wait_for(part)?;
                self.install(part, game)?;
            }
        }
        Ok(&self.events)
    }

    /// Selects up to one non-active resident [`Part`] needing a keepalive ping or incremental GPU
    /// warming on `frame_index`. Returns `Some((part, is_initial_budgeted))`.
    ///
    /// An overdue keepalive (the oldest first) goes before a newly streamed scene: warming new
    /// scenes within the per-frame budget can take hundreds of frames, and a warm scene left
    /// alone that long would be evicted from VRAM. A ping only stamps what is resident.
    pub fn next_gpu_warm_part(&self, frame_index: u64, active: Stage) -> Option<(Part, bool)> {
        let is_active = |part: Part| {
            matches!((active, part), (Stage::Zone(a), Part::Zone(b)) if a == b)
                || matches!((active, part), (Stage::Link(a), Part::Link(b)) if a == b)
        };
        let overdue = (self.warm_state.iter())
            .filter(|(part, _)| !is_active(**part))
            .filter_map(|(&part, &status)| match status {
                WarmStatus::Warmed { frame }
                    if frame_index.saturating_sub(frame) >= GPU_WARM_KEEPALIVE_FRAMES =>
                {
                    Some((part, frame))
                }
                _ => None,
            })
            .min_by_key(|&(_, frame)| frame);
        if let Some((part, _)) = overdue {
            return Some((part, false));
        }
        (self.warm_state.iter())
            .find(|(part, status)| !is_active(**part) && **status == WarmStatus::Pending)
            .map(|(&part, _)| (part, true))
    }

    /// Marks `part` as completely warmed on the GPU at `frame_index`.
    pub fn mark_gpu_warmed(&mut self, part: Part, frame_index: u64) {
        if let Some(slot) = self.warm_state.get_mut(&part) {
            *slot = WarmStatus::Warmed { frame: frame_index };
        }
    }

    /// Asks the worker for `part` unless it is built, being built or resident.
    fn request(&mut self, part: Part) {
        if !self.is_ready(part)
            && self.in_flight.insert(part)
            && self.req_tx.send(Request::Build(part)).is_err()
        {
            self.in_flight.remove(&part);
        }
    }

    fn is_ready(&self, part: Part) -> bool {
        match part {
            Part::Zone(z) => self.ready_zones.contains_key(&z),
            Part::Link(l) => self.ready_links.contains_key(&l),
        }
    }

    /// Takes in everything the worker has finished, without waiting.
    fn drain_worker(&mut self) -> BuildResult<()> {
        while let Ok(built) = self.res_rx.try_recv() {
            self.accept(built)?;
        }
        Ok(())
    }

    /// Waits until the worker has built `part`.
    fn wait_for(&mut self, part: Part) -> BuildResult<()> {
        while !self.is_ready(part) {
            self.request(part);
            let built = self
                .res_rx
                .recv()
                .map_err(|_| format!("the streaming worker stopped before building {part:?}"))?;
            self.accept(built)?;
        }
        Ok(())
    }

    fn accept(&mut self, built: Built) -> BuildResult<()> {
        match built {
            Built::Zone(z, loaded, build) => {
                self.in_flight.remove(&Part::Zone(z));
                self.ready_zones.insert(z, (loaded, build));
            }
            Built::Link(l, link, assets) => {
                self.in_flight.remove(&Part::Link(l));
                self.join_assets.absorb(*assets);
                self.ready_links.insert(l, link);
            }
            Built::Failed(part, error) => {
                self.in_flight.remove(&part);
                return Err(format!("streaming {}: {error}", part.name()).into());
            }
        }
        Ok(())
    }

    /// Moves a built `part` into the world. Returns whether there was one to install.
    fn install(&mut self, part: Part, game: &mut Game) -> BuildResult<bool> {
        match part {
            Part::Zone(z) => {
                let Some((loaded, build)) = self.ready_zones.remove(&z) else {
                    return Ok(false);
                };
                if game.world.zones.len() <= z {
                    game.world.zones.resize_with(z + 1, || None);
                }
                game.world.zones[z] = Some(*loaded);
                self.installed.insert(z, build);
                game.refresh_streamed_zone(z);
                self.warm_state.insert(part, WarmStatus::Pending);
                self.events.push(StreamEvent::ZoneInstalled(z));
            }
            Part::Link(l) => {
                let Some(ready) = self.ready_links.remove(&l) else {
                    return Ok(false);
                };
                let ReadyLink {
                    mut alone,
                    linings,
                    into_build,
                } = *ready;
                // The arriving zone's side was built with the zone that is resident there now,
                // or it is built again here.
                let to = LINKS[l].to;
                if into_build.is_some() && self.installed.get(&to) == into_build.as_ref() {
                    self.all_linings.extend(linings);
                } else if let Some(laid) = &mut alone.laid {
                    laid.forget_join_into();
                }
                let loaded = join_and_adapt(
                    l,
                    alone,
                    self.vr.as_ref(),
                    &mut self.join_assets,
                    &mut self.all_linings,
                    &mut game.world.zones,
                )?;
                if game.world.links.len() <= l {
                    game.world.links.resize_with(l + 1, || None);
                }
                game.world.links[l] = Some(loaded);
                game.world.linings = seam::contested(self.all_linings.clone());
                game.refresh_streamed_peeks();
                self.warm_state.insert(part, WarmStatus::Pending);
                // The tube joined into each end is new to the GPU too.
                for z in [LINKS[l].from, LINKS[l].to] {
                    if let Some(status) = self.warm_state.get_mut(&Part::Zone(z)) {
                        *status = WarmStatus::Pending;
                    }
                }
                self.events.push(StreamEvent::LinkInstalled(l));
            }
        }
        Ok(true)
    }

    /// Hands `garbage` to the worker to drop, or drops it here when the worker is gone.
    fn free(&self, garbage: Box<dyn Send>) {
        let _ = self.req_tx.send(Request::Free(garbage));
    }

    /// Lets go of the pixels, in main memory, of all textures of `part` that `keep` keeps a copy of on
    /// the GPU, releasing the handle it is given: they take three times the room of that copy. Call
    /// it once the part is on the GPU. The textures that later parts are built with stay.
    pub fn release_pixels(
        &mut self,
        game: &mut Game,
        part: Part,
        mut keep: impl FnMut(&mut Texture2D) -> bool,
    ) {
        let world = &mut game.world;
        let mut scenes: Vec<&mut Scene> = Vec::new();
        match part {
            Part::Zone(z) => {
                if let Some(zone) = world.zones.get_mut(z).and_then(Option::as_mut) {
                    scenes.push(&mut zone.zone.scene);
                    scenes.extend(zone.film_light.iter_mut().flat_map(FilmLight::samples_mut));
                }
            }
            Part::Link(l) => {
                let link = world.links.get_mut(l).and_then(Option::as_mut);
                scenes.extend(link.map(|link| &mut link.link.scene));
            }
        }
        let shared = self.join_assets.content();
        // Freeing hundreds of megabytes takes longer than a frame has: the worker does it.
        let mut garbage: Vec<Texture2D> = Vec::new();
        for scene in scenes {
            for at in 0..scene.textures().len() {
                let texture = &scene.textures()[at];
                if !texture.has_pixels() || shared.contains(&texture.content_id()) {
                    continue;
                }
                let full = texture.clone();
                let mut light = full.clone();
                if keep(&mut light) && scene.replace_texture(TextureId::from_raw(at as u32), light)
                {
                    garbage.push(full);
                }
            }
        }
        if !garbage.is_empty() {
            self.free(Box::new(garbage));
        }
    }

    fn evict_outside(&mut self, game: &mut Game, desired: &[Part], preheat: &[Part]) {
        let wanted = |part: Part| desired.contains(&part) || preheat.contains(&part);
        let mut changed = false;
        for l in 0..game.world.links.len() {
            if game.world.links[l].is_some() && !desired.contains(&Part::Link(l)) {
                if let Some(old) = game.world.links[l].take() {
                    reset_evicted_link_seams(l, &old, &mut game.world.zones);
                    self.free(Box::new(old));
                }
                self.warm_state.remove(&Part::Link(l));
                self.events.push(StreamEvent::LinkEvicted(l));
                changed = true;
            }
        }
        for z in 0..game.world.zones.len() {
            if game.world.zones[z].is_some() && !desired.contains(&Part::Zone(z)) {
                let pinned_by_link =
                    game.world.links.iter().enumerate().any(|(l, slot)| {
                        slot.is_some() && (LINKS[l].from == z || LINKS[l].to == z)
                    });
                if !pinned_by_link {
                    let old = game.world.zones[z].take();
                    self.free(Box::new(old));
                    self.installed.remove(&z);
                    self.warm_state.remove(&Part::Zone(z));
                    self.all_linings.retain(|lining| lining.zone != z);
                    game.refresh_streamed_zone(z);
                    self.events.push(StreamEvent::ZoneEvicted(z));
                    changed = true;
                }
            }
        }
        let stale_zones: Vec<usize> = (self.ready_zones.keys().copied())
            .filter(|&z| !wanted(Part::Zone(z)))
            .collect();
        for z in stale_zones {
            let old = self.ready_zones.remove(&z);
            self.free(Box::new(old));
        }
        let stale_links: Vec<usize> = (self.ready_links.keys().copied())
            .filter(|&l| !wanted(Part::Link(l)))
            .collect();
        for l in stale_links {
            let old = self.ready_links.remove(&l);
            self.free(Box::new(old));
        }
        if changed {
            game.world.linings = seam::contested(self.all_linings.clone());
            let keep_dirs = self.keep_dirs(&game.world, desired, preheat);
            let outside = self.join_assets.take_outside(&keep_dirs);
            self.free(Box::new(outside));
            let _ = self.req_tx.send(Request::Retain(keep_dirs));
        }
    }

    /// The asset directories of everything that is still to be built, and of the rides. A zone that is
    /// built has its textures itself.
    fn keep_dirs(&self, world: &World, desired: &[Part], preheat: &[Part]) -> Vec<&'static str> {
        let pending = (self.ready_zones.keys().map(|&z| Part::Zone(z)))
            .chain(self.ready_links.keys().map(|&l| Part::Link(l)))
            .chain(self.in_flight.iter().copied());
        let mut dirs = vec!["links"];
        let wanted = (desired.iter().chain(preheat)).copied();
        for part in pending.chain(wanted.filter(|part| !is_resident(world, *part))) {
            let dir = match part {
                Part::Zone(z) => ZONES[z].name,
                Part::Link(_) => "links",
            };
            if !dirs.contains(&dir) {
                dirs.push(dir);
            }
        }
        dirs
    }
}

/// Joins a link built on its own into the loaded zones at its ends and adapts what the join
/// added to every scene with `vr`, leaving what was adapted already alone.
fn join_and_adapt(
    index: usize,
    link: LinkAlone,
    vr: Option<&VrConfig>,
    assets: &mut Assets,
    linings: &mut Vec<Lining>,
    zones: &mut [Option<LoadedZone>],
) -> BuildResult<LoadedLink> {
    let (mut loaded, joined) = join_link(index, assets, linings, zones, link)?;
    if let Some(vr) = vr {
        vr.apply_to_new_meshes(&mut loaded.link.scene, loaded.name, joined.link);
        let (from, to) = (LINKS[index].from, LINKS[index].to);
        let ends = [(from, joined.from), (to, joined.to.filter(|_| to != from))];
        for (z, mark) in ends {
            if let (Some(mark), Some(zone)) = (mark, zones.get_mut(z).and_then(Option::as_mut)) {
                vr.apply_to_new_meshes(&mut zone.zone.scene, zone.name, mark);
            }
        }
    }
    Ok(loaded)
}

const fn part_is_link(part: Part) -> bool {
    matches!(part, Part::Link(_))
}

fn is_resident(world: &World, part: Part) -> bool {
    match part {
        Part::Zone(z) => world.zone(z).is_some(),
        Part::Link(l) => world.link(l).is_some(),
    }
}

/// Whether what `part` joins is loaded: always for a zone, both end zones for a link.
fn ends_resident(world: &World, part: Part) -> bool {
    match part {
        Part::Zone(_) => true,
        Part::Link(l) => world.zone(LINKS[l].from).is_some() && world.zone(LINKS[l].to).is_some(),
    }
}

fn is_exit_urgent(game: &Game) -> bool {
    let Stage::Zone(z) = game.stage() else {
        return false;
    };
    let Some(loaded) = game.world.zone(z) else {
        return false;
    };
    let feet = game.player().feet;
    loaded
        .zone
        .exits
        .iter()
        .any(|exit| exit.mouth.distance(feet) <= URGENT_EXIT_METERS)
}

fn is_required_now(game: &Game, part: Part) -> bool {
    let stage = game.stage();
    if matches!((stage, part), (Stage::Zone(s), Part::Zone(p)) if s == p)
        || matches!((stage, part), (Stage::Link(s), Part::Link(p)) if s == p)
    {
        return true;
    }
    match game.mode() {
        Mode::Enter { link, .. }
        | Mode::Settle { link, .. }
        | Mode::Ride { link, .. }
        | Mode::Rise { link, .. }
        | Mode::Alight { link, .. } => {
            part == Part::Link(link)
                || part == Part::Zone(LINKS[link].from)
                || part == Part::Zone(LINKS[link].to)
        }
        Mode::Walk { .. } => false,
    }
}

/// Restores the resting `Walk` visibility/position of any tube screens, bend water, or tram door
/// leaf in resident endpoint zones before `old` is evicted.
fn reset_evicted_link_seams(index: usize, old: &LoadedLink, zones: &mut [Option<LoadedZone>]) {
    let reset_end = |end: &End, zone_idx: usize, zones: &mut [Option<LoadedZone>]| {
        let Some(loaded) = zones.get_mut(zone_idx).and_then(Option::as_mut) else {
            return;
        };
        let scene = &mut loaded.zone.scene;
        match end {
            End::Tube(tube) => {
                for mouth in &tube.mouths {
                    for &(node, _) in &mouth.screens {
                        if !loaded.zone.gameplay.shows(node) && !scene.graph().world_visible(node) {
                            scene.set_visible(node, true);
                        }
                    }
                    for &node in &mouth.water {
                        if scene.graph().world_visible(node) {
                            scene.set_visible(node, false);
                        }
                    }
                }
            }
            End::Door(door) => {
                door.zone_leaf.set(scene, 0.0);
            }
            End::Open => {}
        }
    };
    reset_end(&old.ends.out, LINKS[index].from, zones);
    reset_end(&old.ends.into, LINKS[index].to, zones);
}

#[cfg(test)]
mod tests;
