//! Terminus as it is seen from the tram that comes in: the setts, the waiting room, the arches with
//! what is in them and the banks of cloud. There is nobody and nothing in it that can be used, and it
//! stands wherever the line ends.

use relic::prelude::*;

use super::clouds::Clouds;
use super::niches::Niches;
use super::set::Set;
use super::{arches, ground, shelter, show};
use crate::zone::{BuildCtx, BuildResult};

/// How bright the banks are lit on the first visit, as in `show.rs`.
const LAMPS: f32 = 0.35;

/// The station, far off.
pub(crate) struct Distant {
    root: NodeId,
    /// From the scene to the station's own axes.
    home: Quat,
    niches: Niches,
    clouds: Clouds,
    /// The lamps, and how bright each burns.
    lamps: Vec<(usize, f32)>,
}

impl Distant {
    /// Builds it. `place` is where its origin is and how it is turned: the middle of the car at its
    /// stand, at the height of the setts.
    pub(crate) fn new(
        scene: &mut Scene,
        assets: &mut crate::assets::Assets,
        place: Transform,
    ) -> BuildResult<Self> {
        let ctx = &mut BuildCtx {
            assets,
            dir: "terminus",
        };
        let root = scene.add_group("terminus-from-the-line", place);
        let clouds = Clouds::new(scene);
        clouds.stand(scene, place);
        let mut set = Set::new(scene, ctx)?;
        ground::build(&mut set);
        arches::build(&mut set);
        shelter::build(&mut set);
        let niches = Niches::new(&mut set, ctx)?;
        let (since, overhead) = (set.since, set.overhead);
        for (visit, group) in since.into_iter().enumerate() {
            scene.graph_mut().set_parent(group, Some(root));
            scene.set_visible(group, visit == 0);
        }
        scene.graph_mut().set_parent(overhead, Some(root));
        scene.set_visible(overhead, false);
        let lamps = (show::lamps().into_iter())
            .filter(|(_, from)| *from == 0)
            .map(|(mut light, _)| {
                light.position = place.position + place.rotation * light.position;
                (scene.add_point_light(light), light.intensity)
            })
            .collect();
        Ok(Self {
            root,
            home: place.rotation.inverse(),
            niches,
            clouds,
            lamps,
        })
    }

    /// Shows it, or not. `burns` is how far its lamps are up, `west` where the last light is.
    pub(crate) fn show(
        &self,
        scene: &mut Scene,
        there: bool,
        burns: f32,
        (west, night): (Vec3, f32),
        time: f32,
    ) {
        scene.set_visible(self.root, there);
        self.clouds.there(scene, there);
        for (light, bright) in &self.lamps {
            if let Some(light) = scene.point_lights_mut().get_mut(*light) {
                light.intensity = if there { bright * burns } else { 0.0 };
            }
        }
        if there {
            self.niches.show(scene, None, time);
            self.clouds
                .show(scene, self.home * west, night, LAMPS * burns, time);
        }
    }
}
