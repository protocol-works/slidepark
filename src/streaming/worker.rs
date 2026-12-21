//! The streaming worker thread: builds whole zones and links off the game thread (their
//! procedural meshes, light, puzzle props, mesh optimisation, collision world and VR
//! adaptation) and frees what the game thread evicts, so that neither a build nor a drop of
//! hundreds of meshes and textures ever stalls a frame.

use std::collections::HashMap;
use std::sync::mpsc::{Receiver, Sender};

use crate::assets::Assets;
use crate::bake::{self, BakeQuality};
use crate::links::LINKS;
use crate::links::seam::Gates;
use crate::vr::VrConfig;
use crate::vr::bake::VrBakedTextures;
use crate::world::{LinkAlone, LoadOptions, LoadedZone, Part, build_link_alone, build_zone_single};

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
    /// A zone, ready to install.
    Zone(usize, Box<LoadedZone>),
    /// A link built on its own (its side of the joins laid when its zones' gates were known),
    /// ready to be joined to the zones at its ends on the game thread, with the textures that
    /// joining reads.
    Link(usize, Box<LinkAlone>, Box<Assets>),
    /// The part could not be built.
    Failed(Part, String),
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
}

impl Worker {
    /// Handles requests until [`Request::Stop`] or until either side of the channel is gone.
    pub(super) fn run(mut self, requests: Receiver<Request>, results: Sender<Built>) {
        while let Ok(request) = requests.recv() {
            match request {
                Request::Stop => break,
                Request::Vr(vr) => self.vr = vr,
                Request::Retain(dirs) => {
                    self.assets.retain_dirs(&dirs);
                    crate::links::clear_build_caches();
                }
                Request::Free(garbage) => drop(garbage),
                Request::Build(part) => {
                    if results.send(self.build(part)).is_err() {
                        break;
                    }
                }
            }
        }
    }

    fn build(&mut self, part: Part) -> Built {
        let shipped = (self.options.quality == BakeQuality::Shipped)
            .then(|| bake::predecode_shipped(&self.options.files, part.name()))
            .flatten();
        match part {
            Part::Zone(z) => match build_zone_single(z, &self.options, &mut self.assets, shipped) {
                Ok(mut loaded) => {
                    (self.gates).insert(z, Gates::of(loaded.name, &loaded.zone));
                    if let Some(vr) = &self.vr {
                        vr.apply_to_scene_with_bakes(
                            &mut loaded.zone.scene,
                            loaded.name,
                            &self.bakes,
                        );
                    }
                    Built::Zone(z, Box::new(loaded))
                }
                Err(e) => Built::Failed(part, e.to_string()),
            },
            Part::Link(l) => {
                // Joining reads the links' own textures on the game thread: have them all.
                self.assets.predecode_dir("links");
                let gates = (self.gates.get(&LINKS[l].from)).zip(self.gates.get(&LINKS[l].to));
                match build_link_alone(l, &self.options, &mut self.assets, shipped, gates) {
                    Ok(mut link) => {
                        if let Some(vr) = &self.vr {
                            let scene = &mut link.link.scene;
                            vr.apply_to_scene_with_bakes(scene, LINKS[l].name, &self.bakes);
                        }
                        crate::links::clear_build_caches();
                        Built::Link(
                            l,
                            Box::new(link),
                            Box::new(self.assets.share_dirs(&["links"])),
                        )
                    }
                    Err(e) => Built::Failed(part, e.to_string()),
                }
            }
        }
    }
}
