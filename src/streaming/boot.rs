//! Incremental startup boot builder (`StreamingBoot`) and reachable resident-window planning
//! (`desired_window`, `lookahead_preheat`) for [`super::ZoneStreamer`].

use std::collections::{HashMap, VecDeque};

use crate::assets::Assets;
use crate::game::{Mode, Stage};
use crate::links::seam::{self, Gates, Lining};
use crate::links::{EVENING, LINKS};
use crate::route::{Later, MOUTHS, REELS, Route};
use crate::vr::VrConfig;
use crate::vr::bake::VrBakedTextures;
use crate::world::{LoadOptions, Part, World, build_link_alone, build_zone_single, open_portals};
use crate::zone::BuildResult;
use crate::zones::{HOUSE, LAST_DOOR, OBSERVATORY, ZONES};

use super::{WarmStatus, ZoneStreamer};

/// Incremental startup builder for the initial `3–4` scene resident window, finishing into a
/// playable `(World, ZoneStreamer)`.
pub struct StreamingBoot {
    options: LoadOptions,
    vr: Option<VrConfig>,
    bakes: VrBakedTextures,
    assets: Assets,
    zones: Vec<Option<crate::world::LoadedZone>>,
    links: Vec<Option<crate::world::LoadedLink>>,
    all_linings: Vec<Lining>,
    plan: VecDeque<Part>,
    total_steps: u32,
    done_steps: u32,
}

impl StreamingBoot {
    /// Plans the initial resident window for starting at `start_zone` (or `start_link`), or where
    /// `later` starts.
    pub fn new(
        options: LoadOptions,
        vr: Option<VrConfig>,
        start_zone: Option<usize>,
        start_link: Option<usize>,
        later: Option<Later>,
    ) -> Self {
        let start = start_zone.unwrap_or(later.map_or(OBSERVATORY, Later::starts_in));
        let route = later.map_or_else(|| Route::starting(start), Route::later);
        let stage = match start_link {
            Some(l) => Stage::Link(l),
            None => Stage::Zone(start),
        };
        let desired = desired_window(stage, route);
        let total_steps = (desired.len() as u32).max(1);
        let mut assets = Assets::with_files(options.files.clone())
            .with_max_texels(options.max_texels)
            .with_data_max_texels(options.data_max_texels)
            .with_anisotropy(options.anisotropy);
        assets.predecode_dir("shared");
        let bakes = if vr.is_some() {
            VrBakedTextures::load_optional(&options.files)
        } else {
            VrBakedTextures::default()
        };
        Self {
            options,
            vr,
            bakes,
            assets,
            zones: (0..ZONES.len()).map(|_| None).collect(),
            links: (0..LINKS.len()).map(|_| None).collect(),
            all_linings: Vec::new(),
            plan: VecDeque::from(desired),
            total_steps,
            done_steps: 0,
        }
    }

    /// Total startup scene steps in the initial resident window.
    pub const fn total_steps(&self) -> u32 {
        self.total_steps
    }

    /// Completed startup scene steps so far.
    pub const fn done_steps(&self) -> u32 {
        self.done_steps
    }

    /// Builds one part of the initial resident window; returns `Ok(None)` when boot is complete.
    pub fn step(&mut self) -> BuildResult<Option<Part>> {
        let Some(part) = self.plan.pop_front() else {
            return Ok(None);
        };
        match part {
            Part::Zone(z) => {
                let mut loaded = build_zone_single(z, &self.options, &mut self.assets, None)?;
                if let Some(vr) = &self.vr {
                    vr.apply_to_scene_with_bakes(&mut loaded.zone.scene, loaded.name, &self.bakes);
                }
                self.zones[z] = Some(loaded);
            }
            Part::Link(l) => {
                let mut link = build_link_alone(l, &self.options, &mut self.assets, None, None)?;
                if let Some(vr) = &self.vr {
                    vr.apply_to_link(&mut link.link, LINKS[l].name, &self.bakes);
                }
                let loaded = super::join_and_adapt(
                    l,
                    link,
                    self.vr.as_ref(),
                    &mut self.assets,
                    &mut self.all_linings,
                    &mut self.zones,
                )?;
                self.links[l] = Some(loaded);
            }
        }
        self.done_steps += 1;
        Ok(Some(part))
    }

    /// Finishes the initial boot window into `(World, ZoneStreamer)` and spawns the background
    /// texture/lightmap pre-decoder thread.
    pub fn finish(mut self) -> (World, ZoneStreamer) {
        crate::links::clear_build_caches();
        open_portals(&mut self.zones);
        let mut warm_state = HashMap::new();
        for (z, slot) in self.zones.iter().enumerate() {
            if slot.is_some() {
                warm_state.insert(Part::Zone(z), WarmStatus::Pending);
            }
        }
        for (l, slot) in self.links.iter().enumerate() {
            if slot.is_some() {
                warm_state.insert(Part::Link(l), WarmStatus::Pending);
            }
        }
        let gates = (self.zones.iter().enumerate())
            .filter_map(|(z, slot)| slot.as_ref().map(|l| (z, Gates::of(l.name, &l.zone))))
            .collect();
        let world = World {
            zones: self.zones,
            links: self.links,
            linings: seam::contested(self.all_linings.clone()),
        };
        let streamer = ZoneStreamer::spawn(
            self.options,
            self.vr,
            self.bakes,
            self.assets,
            self.all_linings,
            warm_state,
            gates,
        );
        (world, streamer)
    }
}

pub(super) fn outgoing_links(zone: usize, route: Route) -> Vec<usize> {
    let mut links = Vec::new();
    for exit in 0..MOUTHS {
        if let Some(l) = route.leads(zone, exit)
            && !links.contains(&l)
        {
            links.push(l);
        }
    }
    links
}

/// Ordered resident window (`Zone`s always precede `Link`s so both endpoints of every link are
/// resident before `seam::join` runs).
pub fn desired_window(stage: Stage, route: Route) -> Vec<Part> {
    let mut zones = Vec::new();
    let mut links = Vec::new();
    let mut push_zone = |z: usize| {
        if !zones.contains(&z) {
            zones.push(z);
        }
    };
    let mut push_link = |l: usize| {
        if !links.contains(&l) {
            links.push(l);
        }
    };

    match stage {
        Stage::Zone(z) => {
            push_zone(z);
            for l in outgoing_links(z, route) {
                push_zone(LINKS[l].to);
                push_link(l);
            }
        }
        Stage::Link(l) => {
            push_zone(LINKS[l].from);
            push_zone(LINKS[l].to);
            push_link(l);
        }
    }
    // The last door opens on the room where everything began, without a ride.
    if zones.contains(&LAST_DOOR) && !zones.contains(&OBSERVATORY) {
        zones.push(OBSERVATORY);
    }

    zones
        .into_iter()
        .map(Part::Zone)
        .chain(links.into_iter().map(Part::Link))
        .collect()
}

pub(super) fn lookahead_preheat(stage: Stage, route: Route, desired: &[Part]) -> Vec<Part> {
    let mut zones = Vec::new();
    let mut links = Vec::new();
    if let Stage::Link(l) = stage {
        let next_z = LINKS[l].to;
        for next_l in outgoing_links(next_z, route) {
            let to_part = Part::Zone(LINKS[next_l].to);
            if !desired.contains(&to_part) && !zones.contains(&to_part) {
                zones.push(to_part);
            }
            let link_part = Part::Link(next_l);
            if !desired.contains(&link_part) && !links.contains(&link_part) {
                links.push(link_part);
            }
        }
    }
    // After the last reel the lights go up, and the way on leads to the depot.
    if stage == Stage::Zone(HOUSE) && route.summer() && usize::from(route.reels()) >= REELS {
        zones.push(Part::Zone(LINKS[EVENING].to));
        links.push(Part::Link(EVENING));
    }
    zones.into_iter().chain(links).collect()
}

/// Computes `(desired, preheat)` for `mode` on `route`, pinning any active transition link and
/// both of its endpoint zones in `desired` until the player settles into [`Mode::Walk`].
pub(super) fn windows_for_mode(mode: Mode, route: Route) -> (Vec<Part>, Vec<Part>) {
    match mode {
        Mode::Walk { zone } => {
            let stage = Stage::Zone(zone);
            let desired = desired_window(stage, route);
            let preheat = lookahead_preheat(stage, route, &desired);
            (desired, preheat)
        }
        Mode::Enter { zone, link, .. } => {
            let mut desired = desired_window(Stage::Zone(zone), route);
            pin_link_in_desired(&mut desired, link);
            let preheat = lookahead_preheat(Stage::Link(link), route, &desired);
            (desired, preheat)
        }
        Mode::Settle { link, .. }
        | Mode::Ride { link, .. }
        | Mode::Rise { link, .. }
        | Mode::Alight { link, .. } => {
            let focus = Stage::Link(link);
            let desired = desired_window(focus, route);
            let preheat = lookahead_preheat(focus, route, &desired);
            (desired, preheat)
        }
    }
}

fn pin_link_in_desired(desired: &mut Vec<Part>, link: usize) {
    let first_link = desired
        .iter()
        .position(|p| matches!(p, Part::Link(_)))
        .unwrap_or(desired.len());
    let mut insert_at = first_link;
    for z in [LINKS[link].from, LINKS[link].to] {
        let part = Part::Zone(z);
        if !desired.contains(&part) {
            desired.insert(insert_at, part);
            insert_at += 1;
        }
    }
    let link_part = Part::Link(link);
    if !desired.contains(&link_part) {
        desired.push(link_part);
    }
}
