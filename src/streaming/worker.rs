//! The streaming worker thread: builds whole zones and links off the game thread (their
//! procedural meshes, light, puzzle props, mesh optimisation, collision world and VR
//! adaptation) and frees what the game thread evicts, so that neither a build nor a drop of
//! hundreds of meshes and textures ever stalls a frame.

use std::collections::{HashMap, VecDeque};
use std::sync::mpsc::{Receiver, Sender};

use crate::assets::Assets;
use crate::bake::{self, BakeQuality, BakedLight};
use crate::links::LINKS;
use crate::links::seam::{self, Gates, Lining};
use crate::vr::VrConfig;
use crate::vr::bake::VrBakedTextures;
use crate::world::{
    LinkAlone, LoadOptions, LoadedZone, Part, SceneMark, build_link_alone, build_zone_single,
};
use crate::zone::BuildCtx;

/// What the game thread asks of the worker. Requests are handled in the order sent.
pub(super) enum Request {
    /// Build this part and send it back as a [`Built`].
    Build(Part),
    /// Adapt every part built from now on with this VR configuration.
    Vr(Option<VrConfig>),
    /// Forget cached textures outside these asset directories.
    Retain(Vec<&'static str>),
    /// Drop this here, off the game thread.
    Free(Box<dyn Send>),
    /// Finish.
    Stop,
}

/// What the worker sends back for a [`Request::Build`].
pub(super) enum Built {
    /// A zone, ready to install, with the number of its build.
    Zone(usize, Box<LoadedZone>, u64),
    /// A link, ready to be joined to the zones at its ends on the game thread, with the textures
    /// that joining reads.
    Link(usize, Box<ReadyLink>, Box<Assets>),
    /// The part could not be built.
    Failed(Part, String),
}

/// A link built on its own: its side of the joins laid when its zones' gates were known, and the
/// arriving zone's side too when that zone was built with it.
pub(super) struct ReadyLink {
    pub(super) alone: LinkAlone,
    /// The lining [`seam::join_into`] built into the arriving zone, for the game's list.
    pub(super) linings: Vec<Lining>,
    /// The build of the arriving zone it was joined into, if it was.
    pub(super) into_build: Option<u64>,
}

/// The worker's state: everything a build needs, owned by its thread.
pub(super) struct Worker {
    pub(super) options: LoadOptions,
    pub(super) vr: Option<VrConfig>,
    pub(super) bakes: VrBakedTextures,
    pub(super) assets: Assets,
    /// The gates of every zone built so far: they never change, and a link's own side of its
    /// joins is laid here with them.
    pub(super) gates: HashMap<usize, Gates>,
    /// Zones built and kept back for the link that arrives in them, asked for behind them.
    pub(super) held: HashMap<usize, (LoadedZone, u64)>,
    /// Number of the next zone build.
    pub(super) builds: u64,
}

impl Worker {
    /// Handles requests until [`Request::Stop`] or until either side of the channel is gone.
    pub(super) fn run(mut self, requests: Receiver<Request>, results: Sender<Built>) {
        let mut queue: VecDeque<Request> = VecDeque::new();
        loop {
            if queue.is_empty() {
                match requests.recv() {
                    Ok(request) => queue.push_back(request),
                    Err(_) => break,
                }
            }
            // Everything asked so far, so that a zone and the link into it go together.
            queue.extend(requests.try_iter());
            let Some(request) = queue.pop_front() else {
                continue;
            };
            let mut sent = Vec::new();
            match request {
                Request::Stop => break,
                Request::Vr(vr) => self.vr = vr,
                Request::Retain(dirs) => {
                    self.assets.retain_dirs(&dirs);
                    crate::links::clear_build_caches();
                }
                Request::Free(garbage) => drop(garbage),
                Request::Build(Part::Zone(z)) => {
                    let arriving = queue.iter().any(|r| arrives(r, z));
                    match self.build_zone(z) {
                        Ok(built) if arriving => {
                            self.held.insert(z, built);
                        }
                        Ok((loaded, build)) => sent.push(Built::Zone(z, Box::new(loaded), build)),
                        Err(e) => sent.push(Built::Failed(Part::Zone(z), e)),
                    }
                }
                Request::Build(Part::Link(l)) => sent.extend(self.build_link(l)),
            }
            // A zone kept back goes as soon as no link into it is waiting.
            let free: Vec<usize> = (self.held.keys().copied())
                .filter(|&z| !queue.iter().any(|r| arrives(r, z)))
                .collect();
            for z in free {
                if let Some((loaded, build)) = self.held.remove(&z) {
                    sent.push(Built::Zone(z, Box::new(loaded), build));
                }
            }
            for built in sent {
                if results.send(built).is_err() {
                    return;
                }
            }
        }
    }

    fn shipped(&self, part: Part) -> Option<BakedLight> {
        (self.options.quality == BakeQuality::Shipped)
            .then(|| bake::predecode_shipped(&self.options.files, part.name()))
            .flatten()
    }

    fn build_zone(&mut self, z: usize) -> Result<(LoadedZone, u64), String> {
        let shipped = self.shipped(Part::Zone(z));
        let mut loaded = build_zone_single(z, &self.options, &mut self.assets, shipped)
            .map_err(|e| e.to_string())?;
        self.gates.insert(z, Gates::of(loaded.name, &loaded.zone));
        if let Some(vr) = &self.vr {
            vr.apply_to_scene_with_bakes(&mut loaded.zone.scene, loaded.name, &self.bakes);
        }
        self.builds += 1;
        Ok((loaded, self.builds))
    }

    /// Builds link `l` and, when the zone it arrives in is kept back here, that zone's side of the
    /// join; returns the zone (if kept back) followed by the link.
    fn build_link(&mut self, l: usize) -> Vec<Built> {
        // Joining reads the links' own textures on the game thread: have them all.
        self.assets.predecode_dir("links");
        let shipped = self.shipped(Part::Link(l));
        let gates = (self.gates.get(&LINKS[l].from)).zip(self.gates.get(&LINKS[l].to));
        let mut alone = match build_link_alone(l, &self.options, &mut self.assets, shipped, gates) {
            Ok(alone) => alone,
            Err(e) => return vec![Built::Failed(Part::Link(l), e.to_string())],
        };
        if let Some(vr) = &self.vr {
            vr.apply_to_scene_with_bakes(&mut alone.link.scene, LINKS[l].name, &self.bakes);
        }
        crate::links::clear_build_caches();
        let mut sent = Vec::new();
        let mut linings = Vec::new();
        let mut into_build = None;
        let to = LINKS[l].to;
        if let Some((mut zone, build)) = self.held.remove(&to) {
            if let (Some(laid), Some(bore)) = (&mut alone.laid, alone.link.bore) {
                let mark = SceneMark::of(&zone.zone.scene);
                let mut ctx = BuildCtx {
                    assets: &mut self.assets,
                    dir: "links",
                };
                if let Err(e) = seam::join_into(&mut ctx, &mut linings, l, &bore, laid, &mut zone) {
                    sent.push(Built::Zone(to, Box::new(zone), build));
                    sent.push(Built::Failed(Part::Link(l), e.to_string()));
                    return sent;
                }
                if let Some(vr) = &self.vr {
                    vr.apply_to_new_meshes(&mut zone.zone.scene, zone.name, mark);
                }
                into_build = laid.joined_into().then_some(build);
            }
            sent.push(Built::Zone(to, Box::new(zone), build));
        }
        let ready = ReadyLink {
            alone,
            linings,
            into_build,
        };
        let assets = self.assets.share_dirs(&["links"]);
        sent.push(Built::Link(l, Box::new(ready), Box::new(assets)));
        sent
    }
}

/// Whether `request` asks for a link that arrives in zone `z` from another zone.
fn arrives(request: &Request, z: usize) -> bool {
    matches!(request, Request::Build(Part::Link(l)) if LINKS[*l].to == z && LINKS[*l].from != z)
}
