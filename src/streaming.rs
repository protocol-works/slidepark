//! Resident-window zone and link streaming with background-threaded texture & lightmap
//! pre-decoding (`--features streaming`, non-`wasm32` only).
//!
//! Instead of holding all 21 scenes (`8` zones + `13` links, ~2.7 GB PSS on Quest 3) decoded in
//! RAM and VRAM simultaneously, [`ZoneStreamer`] keeps only the active scene's reachable window
//! (`3–4` scenes: current zone, outgoing link(s), destination zone(s)) resident in [`World`],
//! pre-decoding upcoming scene textures and shipped lightmaps on a background [`std::thread`].

mod boot;

use std::collections::{HashMap, HashSet};
use std::sync::mpsc::{self, Receiver, Sender};
use std::thread::{self, JoinHandle};

use crate::assets::Assets;
use crate::bake::{self, BakeQuality, BakedLight};
use crate::game::{Game, Stage};
use crate::links::LINKS;
use crate::links::seam::{self, Lining};
use crate::route::Route;
use crate::vr::VrConfig;
use crate::vr::bake::VrBakedTextures;
use crate::world::{LoadOptions, Part, World, build_link_single, build_zone_single};
use crate::zone::BuildResult;
use crate::zones::ZONES;

pub use boot::{StreamingBoot, desired_window};
use boot::lookahead_preheat;

/// Distance from a slide exit mouth within which an outgoing link and its destination zone are
/// guaranteed resident immediately so walking into a mouth never hits an unloaded slot.
const URGENT_EXIT_METERS: f32 = 7.5;

/// Frame interval between GPU warm keepalive touches (`< 240` `Renderer` `EVICT_AFTER_FRAMES`) so
/// pre-warmed resident scenes stay hot in VRAM before the player enters the slide.
pub const GPU_WARM_KEEPALIVE_FRAMES: u64 = 180;

enum WorkerReq {
    Preheat(Part),
    Stop,
}

struct PreheatedPart {
    part: Part,
    assets: Assets,
    shipped_bake: Option<BakedLight>,
}

/// Notification emitted when [`ZoneStreamer`] installs a new scene into [`Game::world`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum StreamEvent {
    /// `world.zones[zone]` was freshly built (or updated by `seam::join`) and rebound on `Game`.
    ZoneInstalled(usize),
    /// `world.links[link]` was freshly built, joined, and installed.
    LinkInstalled(usize),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum WarmStatus {
    /// Newly streamed-in scene needing incremental budgeted GPU upload/pipeline warming.
    Pending,
    /// Fully warmed at `frame`; re-ping every [`GPU_WARM_KEEPALIVE_FRAMES`].
    Warmed { frame: u64 },
}

/// Runtime resident-window scene streamer paired with a background asset pre-decoder thread.
pub struct ZoneStreamer {
    options: LoadOptions,
    vr: Option<VrConfig>,
    bakes: VrBakedTextures,
    assets: Assets,
    all_linings: Vec<Lining>,
    req_tx: Sender<WorkerReq>,
    res_rx: Receiver<PreheatedPart>,
    worker: Option<JoinHandle<()>>,
    in_flight: HashSet<Part>,
    preheated: HashMap<Part, Option<BakedLight>>,
    warm_state: HashMap<Part, WarmStatus>,
    events: Vec<StreamEvent>,
}

impl Drop for ZoneStreamer {
    fn drop(&mut self) {
        let _ = self.req_tx.send(WorkerReq::Stop);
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
    ) -> Self {
        let (req_tx, req_rx) = mpsc::channel::<WorkerReq>();
        let (res_tx, res_rx) = mpsc::channel::<PreheatedPart>();
        let worker_opts = options.clone();
        let handle = thread::spawn(move || worker_loop(worker_opts, req_rx, res_tx));
        Self {
            options,
            vr,
            bakes,
            assets,
            all_linings,
            req_tx,
            res_rx,
            worker: Some(handle),
            in_flight: HashSet::new(),
            preheated: HashMap::new(),
            warm_state,
            events: Vec::new(),
        }
    }

    /// Updates the active [`VrConfig`] applied to newly streamed-in scenes (e.g. after a live VR
    /// Settings Menu preset switch).
    pub fn set_vr_config(&mut self, vr: Option<VrConfig>) {
        self.vr = vr;
    }

    /// Number of currently resident scenes (`zones + links`) in `world`.
    pub fn resident_count(world: &World) -> usize {
        world.zones.iter().filter(|z| z.is_some()).count()
            + world.links.iter().filter(|l| l.is_some()).count()
    }

    /// Advances streaming for the current frame: drains preheated assets, evicts scenes outside the
    /// reachable resident window, requests background pre-decoding for upcoming scenes, and builds
    /// ready or urgent scenes onto `game`.
    pub fn step(&mut self, game: &mut Game) -> BuildResult<&[StreamEvent]> {
        self.events.clear();
        self.drain_worker();

        let stage = game.stage();
        let route = game.route();
        let desired = desired_window(stage, route);
        let preheat = lookahead_preheat(stage, route, &desired);

        self.evict_outside(game, &desired);

        for &part in desired.iter().chain(&preheat) {
            if !is_resident(&game.world, part)
                && !self.preheated.contains_key(&part)
                && self.in_flight.insert(part)
            {
                let _ = self.req_tx.send(WorkerReq::Preheat(part));
            }
        }

        let urgent = is_exit_urgent(game);
        let mut built_this_frame = false;
        for &part in &desired {
            if is_resident(&game.world, part) {
                continue;
            }
            if let Part::Link(l) = part
                && (game.world.zone(LINKS[l].from).is_none()
                    || game.world.zone(LINKS[l].to).is_none())
            {
                continue;
            }
            let part_is_active = matches!(
                (stage, part),
                (Stage::Zone(sz), Part::Zone(pz)) if sz == pz
            ) || matches!(
                (stage, part),
                (Stage::Link(sl), Part::Link(pl)) if sl == pl
            );
            let ready = self.preheated.contains_key(&part) || self.worker.is_none();
            if part_is_active || urgent || (!built_this_frame && ready) {
                self.build_and_install(part, game)?;
                built_this_frame = true;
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
        self.drain_worker();
        let route = if zone >= crate::hud_state::STOP_COUNT && matches!(game.route(), Route::Park) {
            Route::starting(true)
        } else {
            game.route()
        };
        let desired = desired_window(Stage::Zone(zone), route);
        for part in desired {
            if !is_resident(&game.world, part) {
                self.build_and_install(part, game)?;
            }
        }
        Ok(&self.events)
    }

    /// Selects up to one non-active resident [`Part`] needing incremental GPU warming or a
    /// `180`-frame keepalive ping on `frame_index`. Returns `Some((part, is_initial_budgeted))`.
    pub fn next_gpu_warm_part(&self, frame_index: u64, active: Stage) -> Option<(Part, bool)> {
        let is_active = |part: Part| {
            matches!((active, part), (Stage::Zone(a), Part::Zone(b)) if a == b)
                || matches!((active, part), (Stage::Link(a), Part::Link(b)) if a == b)
        };
        for (&part, &status) in &self.warm_state {
            if !is_active(part) && status == WarmStatus::Pending {
                return Some((part, true));
            }
        }
        for (&part, &status) in &self.warm_state {
            if !is_active(part)
                && let WarmStatus::Warmed { frame } = status
                && frame_index.saturating_sub(frame) >= GPU_WARM_KEEPALIVE_FRAMES
            {
                return Some((part, false));
            }
        }
        None
    }

    /// Marks `part` as completely warmed on the GPU at `frame_index`.
    pub fn mark_gpu_warmed(&mut self, part: Part, frame_index: u64) {
        if let Some(slot) = self.warm_state.get_mut(&part) {
            *slot = WarmStatus::Warmed { frame: frame_index };
        }
    }

    fn drain_worker(&mut self) {
        while let Ok(done) = self.res_rx.try_recv() {
            self.in_flight.remove(&done.part);
            self.assets.absorb(done.assets);
            self.preheated.insert(done.part, done.shipped_bake);
        }
    }

    fn evict_outside(&mut self, game: &mut Game, desired: &[Part]) {
        let mut changed_linings = false;
        for l in 0..game.world.links.len() {
            if game.world.links[l].is_some() && !desired.contains(&Part::Link(l)) {
                game.world.links[l] = None;
                self.warm_state.remove(&Part::Link(l));
                for lining in &mut self.all_linings {
                    lining.links.retain(|&id| id != l);
                }
                changed_linings = true;
            }
        }
        for z in 0..game.world.zones.len() {
            if game.world.zones[z].is_some() && !desired.contains(&Part::Zone(z)) {
                let pinned_by_link = game.world.links.iter().enumerate().any(|(l, slot)| {
                    slot.is_some() && (LINKS[l].from == z || LINKS[l].to == z)
                });
                if !pinned_by_link {
                    game.world.zones[z] = None;
                    self.warm_state.remove(&Part::Zone(z));
                    self.all_linings.retain(|lining| lining.zone != z);
                    game.refresh_streamed_zone(z);
                    changed_linings = true;
                }
            }
        }
        if changed_linings {
            game.world.linings = seam::contested(self.all_linings.clone());
            crate::links::clear_build_caches();
            let mut keep_dirs: Vec<&str> = game
                .world
                .zones
                .iter()
                .enumerate()
                .filter_map(|(z, s)| s.as_ref().map(|_| ZONES[z].name))
                .collect();
            if game.world.links.iter().any(Option::is_some)
                || desired.iter().any(|p| matches!(p, Part::Link(_)))
            {
                keep_dirs.push("links");
            }
            for &part in self.preheated.keys() {
                if let Part::Zone(z) = part {
                    keep_dirs.push(ZONES[z].name);
                } else {
                    keep_dirs.push("links");
                }
            }
            self.assets.retain_dirs(&keep_dirs);
        }
    }

    fn build_and_install(&mut self, part: Part, game: &mut Game) -> BuildResult<()> {
        let predecoded = self.preheated.remove(&part).flatten();
        match part {
            Part::Zone(z) => {
                let mut loaded =
                    build_zone_single(z, &self.options, &mut self.assets, predecoded)?;
                if let Some(vr) = &self.vr {
                    vr.apply_to_scene_with_bakes(&mut loaded.zone.scene, loaded.name, &self.bakes);
                }
                if game.world.zones.len() <= z {
                    game.world.zones.resize_with(z + 1, || None);
                }
                game.world.zones[z] = Some(loaded);
                game.refresh_streamed_zone(z);
                self.warm_state.insert(Part::Zone(z), WarmStatus::Pending);
                self.events.push(StreamEvent::ZoneInstalled(z));
            }
            Part::Link(l) => {
                let mut loaded = build_link_single(
                    l,
                    &self.options,
                    &mut self.assets,
                    &mut self.all_linings,
                    &mut game.world.zones,
                    predecoded,
                )?;
                if let Some(vr) = &self.vr {
                    vr.apply_to_scene(&mut loaded.link.scene, loaded.name);
                    for end_z in [LINKS[l].from, LINKS[l].to] {
                        if let Some(z) =
                            game.world.zones.get_mut(end_z).and_then(Option::as_mut)
                        {
                            vr.apply_to_scene(&mut z.zone.scene, z.name);
                        }
                    }
                }
                if game.world.links.len() <= l {
                    game.world.links.resize_with(l + 1, || None);
                }
                game.world.links[l] = Some(loaded);
                game.world.linings = seam::contested(self.all_linings.clone());
                game.refresh_streamed_peeks();
                crate::links::clear_build_caches();
                self.warm_state.insert(Part::Link(l), WarmStatus::Pending);
                self.events.push(StreamEvent::LinkInstalled(l));
                self.events.push(StreamEvent::ZoneInstalled(LINKS[l].from));
                if LINKS[l].to != LINKS[l].from {
                    self.events.push(StreamEvent::ZoneInstalled(LINKS[l].to));
                }
            }
        }
        Ok(())
    }
}

fn worker_loop(
    options: LoadOptions,
    req_rx: Receiver<WorkerReq>,
    res_tx: Sender<PreheatedPart>,
) {
    while let Ok(req) = req_rx.recv() {
        match req {
            WorkerReq::Stop => break,
            WorkerReq::Preheat(part) => {
                let mut assets = Assets::with_files(options.files.clone())
                    .with_max_texels(options.max_texels)
                    .with_data_max_texels(options.data_max_texels)
                    .with_anisotropy(options.anisotropy);
                let dir = match part {
                    Part::Zone(z) => ZONES[z].name,
                    Part::Link(_) => "links",
                };
                assets.predecode_dir(dir);
                let shipped_bake = (options.quality == BakeQuality::Shipped)
                    .then(|| bake::predecode_shipped(&options.files, part.name()))
                    .flatten();
                if res_tx
                    .send(PreheatedPart {
                        part,
                        assets,
                        shipped_bake,
                    })
                    .is_err()
                {
                    break;
                }
            }
        }
    }
}

fn is_resident(world: &World, part: Part) -> bool {
    match part {
        Part::Zone(z) => world.zone(z).is_some(),
        Part::Link(l) => world.link(l).is_some(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vr::VrPreset;
    use crate::zones::{CINEMA, GREENHOUSE, HALL, OBSERVATORY};

    #[test]
    fn desired_window_stays_bounded_across_park_and_nine_mouth_hall() {
        let obs = desired_window(Stage::Zone(OBSERVATORY), Route::Park);
        assert_eq!(
            obs,
            vec![
                Part::Zone(OBSERVATORY),
                Part::Zone(GREENHOUSE),
                Part::Link(0),
            ]
        );
        // Even in the 9-mouth Landing Hall, at most 2 zones and 2 links are needed at once!
        let hall = desired_window(Stage::Zone(HALL), Route::lap_two(0));
        assert!(hall.len() <= 4, "hall resident window = {hall:?}");
    }

    #[test]
    fn streaming_evicts_past_zones_and_preserves_solved_puzzle_state_on_reload() {
        let mut opts = LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-stream-test"),
            ..LoadOptions::default()
        };
        let vr = VrPreset::Quest3Crisp.config();
        vr.apply_to_load_options(&mut opts);

        let mut boot = StreamingBoot::new(opts, Some(vr), Some(OBSERVATORY), None, None);
        while boot.step().expect("boot step").is_some() {}
        let (world, mut streamer) = boot.finish();
        assert_eq!(ZoneStreamer::resident_count(&world), 3);

        let mut game = Game::start_in_zone(world, OBSERVATORY).expect("start in observatory");
        // Solve Observatory's puzzle and confirm progress is recorded in Session.
        {
            let (play, world) = game.split_mut();
            play.finish(OBSERVATORY, world);
        }
        game.step(0.01, &crate::input::Input::default());
        assert!(game.hud().puzzles[OBSERVATORY].solved);

        // Jump to Cinema: Observatory is evicted once streamer steps in Cinema!
        streamer
            .ensure_zone_ready(CINEMA, &mut game)
            .expect("stream cinema");
        assert!(game.jump_to_zone(CINEMA));
        streamer.step(&mut game).expect("evict observatory");
        assert!(
            game.world.zone(OBSERVATORY).is_none(),
            "Observatory should be evicted while walking in Cinema"
        );
        assert!(ZoneStreamer::resident_count(&game.world) <= 4);

        // Stream Observatory back in and jump back: puzzle remains solved and rebound!
        streamer
            .ensure_zone_ready(OBSERVATORY, &mut game)
            .expect("reload observatory");
        assert!(game.jump_to_zone(OBSERVATORY));
        assert!(game.world.zone(OBSERVATORY).is_some());
        assert!(
            game.hud().puzzles[OBSERVATORY].solved,
            "Observatory puzzle state must persist across eviction and reload"
        );
    }
}
