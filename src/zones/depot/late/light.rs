//! The light of the shed on the last evening, as it fades, and that of the car, which goes with it.

use relic::prelude::*;

use super::super::{TRACKS, TRAM_Z, tram};
use super::state::ease;
use crate::interact::film::Year;

/// The light of the shed: what there is of it, and what lets it in.
pub struct Light {
    sun: f32,
    /// How far its shadows are off what throws them.
    bias: f32,
    /// Its colour.
    gold: [f32; 3],
    fill: f32,
    sky: f32,
    volume: f32,
    haze: [f32; 3],
    beyond: f32,
    /// How bright the light is that was baked for each mesh, how much of it stays, and whether it is of the car.
    baked: Vec<(NodeId, f32, f32, bool)>,
    /// What glows by itself.
    pale: Vec<(NodeId, f32)>,
    /// The glass of its lamps, and how bright that is.
    globes: Vec<(NodeId, f32)>,
    /// The lamps the first lap lights in the car, where they are, and their colour.
    lamps: Vec<(usize, Vec3, [f32; 3])>,
    /// How much of the sun there was when it was last set, how far the rest had faded, and how far somebody was in the car.
    faded: [f32; 4],
}

/// How far they are off it in 1988.
const CLOSE: f32 = 0.0008;

/// How far an eye at `eye` is in the car, `0.0..=1.0`, when that is so far from where it stood: in there one looks out of the
/// light of seven lamps, and sees them as one does who has got used to them.
pub fn within(eye: Vec3, moved: Vec3) -> f32 {
    let half = Vec3::new(tram::HALF_WID, 1.3, tram::HALF_LEN);
    let off = (eye - Vec3::new(TRACKS[1], 2.1, TRAM_Z) - moved).abs() - half;
    1.0 - ease((off.max_element() + 0.25) / 0.7)
}

impl Light {
    /// The lamps in the car hang in it, wherever that is, and burn as bright as `burns` says.
    pub fn carry(&self, scene: &mut Scene, moved: Vec3, aboard: f32, burns: f32) {
        for &(i, at, colour) in &self.lamps {
            if let Some(lamp) = scene.point_lights_mut().get_mut(i) {
                lamp.position = at + moved;
                // How bright they are is the first lap's to say.
                lamp.color = colour.map(|c| c * (1.0 - 0.87 * aboard) * burns);
            }
        }
    }

    pub fn of(scene: &Scene, pale: &[NodeId], [yard, floor, wreck]: [&[NodeId]; 3], car: &[NodeId]) -> Self {
        let stays = |node: &NodeId| match node {
            node if yard.contains(node) => 0.03,
            node if floor.contains(node) => 0.08,
            // Its long side is all there is on the left, and it is far from any lamp.
            node if wreck.contains(node) => 0.38,
            _ => 0.20,
        };
        // The opal glass of them hardly glows by itself.
        let named = |node: NodeId| scene.graph().node(node).is_some_and(|node| node.name.starts_with("tram-lamp"));
        Self {
            sun: scene.directional_light.intensity,
            bias: scene.directional_light.shadow_bias,
            gold: scene.directional_light.color,
            fill: scene.studio_fill_intensity,
            sky: scene.environment_intensity,
            volume: (scene.irradiance_volume.as_ref()).map_or(1.0, |volume| volume.intensity),
            haze: scene.fog.map_or([0.0; 3], |fog| fog.color),
            beyond: (scene.environment.as_ref()).map_or(1.0, |sky| sky.background_intensity),
            baked: (scene.meshes().iter())
                .filter_map(|mesh| Some((mesh.node, mesh.lightmap?.intensity, stays(&mesh.node), car.contains(&mesh.node))))
                .collect(),
            pale: (scene.meshes().iter())
                .filter(|mesh| pale.contains(&mesh.node))
                .map(|mesh| (mesh.node, mesh.material.emissive))
                .collect(),
            globes: (scene.meshes().iter())
                .filter(|mesh| car.contains(&mesh.node))
                .filter(|mesh| mesh.material.emissive > 2.0 || named(mesh.node))
                .map(|mesh| (mesh.node, mesh.material.emissive))
                .collect(),
            lamps: (scene.point_lights().iter().enumerate())
                .filter(|(_, lamp)| {
                    let off = (lamp.position - Vec3::new(TRACKS[1], 2.45, TRAM_Z)).abs();
                    off.x < 0.01 && off.y < 0.01 && off.z < tram::HALF_LEN
                })
                .map(|(i, lamp)| (i, lamp.position, lamp.color))
                .collect(),
            faded: [1.0, 0.0, 0.0, 1.0],
        }
    }

    /// Lets the night in: what is left is a little of what the walls remember, and the lamps.
    /// Whoever is `aboard` looks out of the bright car, `0.0..=1.0`, whose lamps burn as bright as `burns` says.
    /// On film the beams of the sun are as white as everything else.
    pub fn fade(&mut self, scene: &mut Scene, [sun, dark, aboard, burns]: [f32; 4], year: Option<Year>) {
        scene.directional_light.color = if year == Some(Year::Film) { [self.gold.iter().sum::<f32>() / 3.0; 3] } else { self.gold };
        // Its shadows keep closer to what throws them than in the other years, or the last of it comes in along the
        // edge of the ceiling of the office.
        scene.directional_light.shadow_bias = if year == Some(Year::Then) { CLOSE } else { self.bias };
        if self.faded == [sun, dark, aboard, burns] {
            return;
        }
        self.faded = [sun, dark, aboard, burns];
        let keeps = |share: f32| 1.0 - (1.0 - share) * dark;
        scene.directional_light.intensity = self.sun * sun;
        // What is in the dark round somebody in the car is dark for them: only the lamps and the glass light it.
        let within = (1.0 - 0.62 * aboard * dark) * (0.25 + 0.75 * burns);
        scene.studio_fill_intensity = self.fill * keeps(0.20) * within;
        scene.environment_intensity = self.sky * keeps(0.22) * within;
        if let Some(sky) = &mut scene.environment {
            sky.background_intensity = self.beyond * keeps(0.015);
        }
        if let Some(fog) = &mut scene.fog {
            // The haze over the hill turns to night too.
            let night = [0.020, 0.012, 0.048];
            for ((now, own), night) in fog.color.iter_mut().zip(self.haze).zip(night) {
                *now = own + (night - own) * dark;
            }
        }
        if let Some(volume) = &mut scene.irradiance_volume {
            volume.intensity = self.volume * keeps(0.20) * (1.0 - 0.55 * aboard);
        }
        for &(node, own) in &self.pale {
            if let Some(material) = scene.material_mut(node) {
                material.emissive = own * keeps(0.02);
            }
        }
        for &(node, own) in &self.globes {
            if let Some(material) = scene.material_mut(node) {
                material.emissive = own * (1.0 - 0.80 * aboard * dark) * burns;
            }
        }
        for &(node, own, stays, car) in &self.baked {
            let used = if car { (1.0 - 0.84 * aboard) * burns } else { 1.0 };
            if let Some(map) = scene.mesh_mut(node).and_then(|mesh| mesh.lightmap.as_mut()) {
                map.intensity = own * keeps(stays) * used;
            }
        }
    }
}
