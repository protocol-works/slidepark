//! Terminus as it is seen from the tram that comes in, or from a slide on a later visit: the setts, the
//! waiting room, the arches with what is in them, the hall as it stands by then and the banks of cloud.
//! There is nobody and nothing in it that can be used, and it stands wherever the line ends.

use relic::prelude::*;

use super::clouds::Clouds;
use super::niches::Niches;
use super::set::Set;
use super::{arches, ground, hall, plan, shelter, show, tower, vault};
use crate::zone::{BuildCtx, BuildResult};

/// How bright the banks are lit on the first visit, and how much more on every other, as in `show.rs`.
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
    /// How bright the banks are lit.
    banks: f32,
}

impl Distant {
    /// Builds it. `place` is where its origin is and how it is turned: the middle of the car at its
    /// stand, at the height of the setts. It is as on `visit`, the first of which is 0.
    pub(crate) fn new(
        scene: &mut Scene,
        assets: &mut crate::assets::Assets,
        place: Transform,
        visit: usize,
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
        if visit > 0 {
            tower::build(&mut set);
            hall::build(&mut set);
            vault::Vault::distant(&mut set, root, visit);
        }
        let niches = Niches::new(&mut set, ctx)?;
        let (since, overhead) = (set.since, set.overhead);
        for (from, group) in since.into_iter().enumerate() {
            scene.graph_mut().set_parent(group, Some(root));
            scene.set_visible(group, from <= visit);
        }
        scene.graph_mut().set_parent(overhead, Some(root));
        scene.set_visible(overhead, false);
        let lamps = (show::lamps().into_iter())
            .filter(|(_, from)| usize::from(*from) <= visit)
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
            banks: LAMPS * (1.0 + visit as f32),
        })
    }

    /// Where whoever comes out of a slide stands, and which way they look, in the station's own axes.
    pub(crate) fn landing() -> (Vec3, Vec3) {
        let lands = plan::arrival();
        (lands.position, crate::zone::yaw_forward(lands.yaw))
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
            self.niches.show(scene, Err(1.2), time);
            self.clouds
                .show(scene, self.home * west, night, self.banks * burns, time);
        }
    }
}
