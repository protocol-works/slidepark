//! The other Terminus. It hangs upside down in the sky over this one, with its own tram, its own lantern
//! and its own arches. On the first visit it is a star, on every one after that it is nearer, and on the
//! last it comes down like the lid of a jar and is the other end of the hall.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::plan::{MIDDLE, OVER};
use super::state::ease;
use super::vault::GROWS;

/// How everything stands is one number: seconds into which visit.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hangs {
    /// How high its setts are over these.
    pub high: f32,
    /// How far it is turned round the middle.
    pub turn: f32,
}

/// Seconds it takes to go round once while it is far off.
const ROUND: f32 = 240.0;
/// How far it still has to turn as it comes down for good.
const LEFT: f32 = 1.9;

impl Hangs {
    /// `since` seconds after visit `lit` began.
    pub fn on(lit: u8, since: f32) -> Self {
        let visit = usize::from(lit).min(3);
        if visit < 3 {
            return Self {
                high: OVER[visit],
                turn: since / ROUND * TAU,
            };
        }
        let k = ease((since - 0.8) / GROWS);
        Self {
            high: OVER[2] + (OVER[3] - OVER[2]) * k,
            turn: LEFT * (1.0 - k),
        }
    }

    fn rotation(self) -> Quat {
        Quat::from_rotation_y(self.turn)
    }

    /// Where a place of this Terminus is in the one overhead.
    pub fn over(self, at: Vec3) -> Vec3 {
        let off = at - MIDDLE;
        MIDDLE + Vec3::Y * self.high + self.rotation() * Vec3::new(off.x, -off.y, -off.z)
    }

    /// Where somebody up there sees `at`, in their own Terminus.
    pub fn back(self, at: Vec3) -> Vec3 {
        let off = self.rotation().inverse() * (at - MIDDLE - Vec3::Y * self.high);
        MIDDLE + Vec3::new(off.x, -off.y, -off.z)
    }

    fn place(self) -> Transform {
        Transform::from_translation(self.over(Vec3::ZERO))
            .with_rotation(self.rotation() * Quat::from_rotation_x(PI))
    }
}

/// The one overhead.
pub struct Double {
    group: NodeId,
    /// Its lamps: which light, how bright, from which visit on, and where it is over there.
    lamps: Vec<(usize, f32, u8, Vec3)>,
}

impl Double {
    /// Puts a copy of everything in `scene` that stands still, all but `leave`, into `group`, with
    /// `lamps` of its own. What is under one of the groups `since` goes to the same one of `over`.
    pub fn new(
        scene: &mut Scene,
        (group, over): (NodeId, [NodeId; 4]),
        since: [NodeId; 4],
        leave: impl Fn(&str) -> bool,
        lamps: &[(PointLight, u8)],
    ) -> Self {
        let there: Vec<(NodeId, usize, StandardMaterial)> = scene
            .meshes()
            .iter()
            .filter(|mesh| mesh.shader.is_none())
            .filter_map(|mesh| {
                let graph = scene.graph();
                if leave(&graph.node(mesh.node)?.name) {
                    return None;
                }
                let mut up = Some(mesh.node);
                while let Some(at) = up {
                    if at == group {
                        return None;
                    }
                    if let Some(k) = since.iter().position(|group| *group == at) {
                        return Some((mesh.node, k, mesh.material));
                    }
                    up = graph.node(at).and_then(|node| node.parent);
                }
                Some((mesh.node, 0, mesh.material))
            })
            .collect();
        for (node, k, material) in there {
            let name = scene.graph().node(node).map(|n| n.name.as_str());
            // The far end of the landing lies in no lamp's light; from here it would be a black plank.
            let material = match (name, material.albedo_map) {
                // The star in the middle of the setts is what one looks at through the whole hall.
                (Some("terminus-star"), _) => material.with_color_hex(0xffc98a).with_emissive(1.3),
                (Some("late-setts" | "late-kerb"), Some(map)) => {
                    material.with_emissive_map(map).with_emissive(0.10)
                }
                _ => material,
            };
            let Some(copy) = crate::interact::kit::twin(scene, node, material) else {
                continue;
            };
            scene.graph_mut().set_parent(copy, Some(over[k]));
            if let Some(mesh) = scene.mesh_mut(copy) {
                // The last light comes from under it.
                (mesh.cast_shadow, mesh.pickable) = (false, false);
            }
        }
        let lamps = lamps
            .iter()
            .map(|(light, from)| {
                let index = scene.add_point_light(*light);
                (index, light.intensity, *from, light.position)
            })
            .collect();
        Self { group, lamps }
    }

    pub fn hide(&self, scene: &mut Scene) {
        scene.set_visible(self.group, false);
        for (light, ..) in &self.lamps {
            if let Some(light) = scene.point_lights_mut().get_mut(*light) {
                light.intensity = 0.0;
            }
        }
    }

    /// Lets it hang where it does.
    pub fn show(&self, scene: &mut Scene, lit: u8, hangs: Hangs) {
        if let Some(place) = scene.transform_mut(self.group) {
            *place = hangs.place();
        }
        for (light, bright, from, at) in &self.lamps {
            if let Some(light) = scene.point_lights_mut().get_mut(*light) {
                light.intensity = if lit >= *from { *bright } else { 0.0 };
                light.position = hangs.over(*at);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn overhead_is_there_and_back() {
        for since in [0.0, 5.0, 30.0] {
            for lit in 0..4 {
                let hangs = Hangs::on(lit, since);
                let at = Vec3::new(-3.0, 1.7, 4.0);
                assert!(hangs.back(hangs.over(at)).distance(at) < 1e-3);
                assert!(hangs.over(MIDDLE).distance(MIDDLE + Vec3::Y * hangs.high) < 1e-3);
            }
        }
    }
}
