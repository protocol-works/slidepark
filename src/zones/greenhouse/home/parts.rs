//! What of the house the sea moves, wets, lights and hides, and how all of it is put back.

use relic::prelude::*;

use super::super::SPRING_Y;
use super::course::{Swim, Tide, ease};
use super::whale::{self, GROWN};
use super::{bed, left, panes, shade};
use crate::game::CUE;

/// The level at which one sun is exchanged for the other, and neither is in the house.
pub const TURNS: f32 = 11.4;

/// What the house is lit by when no sea is over it, to be put back.
pub struct Dry {
    pub sun: DirectionalLight,
    pub sky: Option<HemisphereLight>,
    pub wind: WindConfig,
    pub probes: f32,
    pub water: Option<WaterSurface>,
}

/// The nodes it moves.
pub struct Parts {
    pub cue: Option<NodeId>,
    pub whale: Vec<NodeId>,
    pub core: Vec<(NodeId, whale::Piece)>,
    /// Her shadow where there is no more of her than that.
    pub glide: Vec<NodeId>,
    pub trail: Vec<NodeId>,
    pub bubbles: Vec<NodeId>,
    pub sea: Vec<NodeId>,
    /// The ground of the open sea, and the garden in the last of it.
    pub bed: Vec<NodeId>,
    pub drowned: Vec<NodeId>,
    pub net: Vec<NodeId>,
    /// What throws the shadow of the water.
    pub shade: Vec<NodeId>,
    /// The glass, and what says that the goggles are on.
    pub panes: Vec<NodeId>,
    pub then: Option<NodeId>,
    /// What the water leaves behind: what is there all the time, and what only matters when the
    /// water is against the glass.
    pub star: Vec<NodeId>,
    pub stranded: Vec<NodeId>,
    pub drips: Vec<NodeId>,
    /// The places it drips from.
    pub places: Vec<left::Drip>,
    /// What stands outside on an ordinary evening.
    pub outside: Vec<NodeId>,
    /// The glass the house was built with, which the sea takes the place of for the visit, and how
    /// it looks.
    pub built: Vec<(NodeId, StandardMaterial)>,
    /// Everything that grows in the house, and how it looks dry.
    pub leaves: Vec<(NodeId, StandardMaterial)>,
    /// The ivy in the vault that has its front to whoever stands by the pool.
    pub fronts: Vec<(NodeId, Vec<usize>)>,
    /// What the pool need not show while there is a sea to see in it.
    pub unseen: Vec<NodeId>,
    pub water: Option<NodeId>,
    pub baked: Vec<(NodeId, Lightmap)>,
}

/// Half a turn about a strand of ivy's own length.
const HALF_ROUND: Mat4 = Mat4::from_cols_array(&[
    -1.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0, 1.0,
]);

/// Which of these strands hang in the vault with their front to the pool.
fn fronts(strands: &[Mat4]) -> Vec<usize> {
    let pool = Vec3::new(0.0, 1.6, 0.0);
    let is_front = |strand: &Mat4| {
        let at = strand.w_axis.truncate();
        at.y > SPRING_Y + 0.5 && strand.z_axis.truncate().dot(pool - at) > 0.0
    };
    let all = strands.iter().enumerate();
    all.filter(|(_, strand)| is_front(strand))
        .map(|(i, _)| i)
        .collect()
}

/// Shows or hides `nodes`.
pub fn show(scene: &mut Scene, nodes: impl IntoIterator<Item = NodeId>, visible: bool) {
    for node in nodes {
        if scene.graph().world_visible(node) != visible {
            scene.set_visible(node, visible);
        }
    }
}

impl Parts {
    pub fn of(scene: &Scene) -> Self {
        let called = |name: &str| crate::interact::kit::find(scene, name);
        let all = |names: &[&str]| names.iter().flat_map(|name| called(name)).collect();
        let look = |id: NodeId| {
            let own = scene.meshes().iter().find(|m| m.node == id)?;
            Some((id, own.material))
        };
        Self {
            cue: called(CUE).first().copied(),
            whale: called(whale::SKIN),
            core: (called(whale::CORE).into_iter())
                .zip(whale::PIECES)
                .collect(),
            glide: called(whale::GLIDE),
            trail: called(super::wake::TRAIL),
            bubbles: called(super::wake::BUBBLES),
            sea: called(super::SEA),
            bed: called(super::BED),
            drowned: called(bed::DROWNED),
            net: called(super::RIPPLES),
            shade: called(shade::SHADE),
            panes: called(panes::PANES),
            then: called(super::THEN).first().copied(),
            star: called(left::STAR),
            stranded: all(&[left::KELP, panes::SHADOWS]),
            drips: called(left::DRIPS),
            places: left::drips(scene),
            outside: all(&super::OUTSIDE),
            built: (panes::BUILT.iter())
                .flat_map(|name| called(name))
                .filter_map(look)
                .collect(),
            leaves: (scene.instanced_meshes().iter())
                .filter(|m| super::LEAVES.contains(&m.mesh.name.as_str()))
                .map(|m| (m.node, m.mesh.material))
                .collect(),
            fronts: (scene.instanced_meshes().iter())
                .filter(|m| m.mesh.name == "ivy-strands")
                .map(|m| (m.node, fronts(m.mesh.matrices())))
                .collect(),
            unseen: all(&super::UNSEEN),
            water: scene.waters().first().map(|w| w.node),
            baked: (scene.meshes().iter())
                .filter_map(|m| Some((m.node, m.lightmap?)))
                .collect(),
        }
    }

    /// All that is of the whale, and what hangs on her.
    pub fn hers(&self) -> impl Iterator<Item = NodeId> {
        (self.whale.iter().copied())
            .chain(self.core.iter().map(|(id, _)| *id))
            .chain(self.trail.iter().copied())
            .chain(self.bubbles.iter().copied())
    }

    /// Puts the sea over the house, lit from `sun`.
    pub fn flood(&self, scene: &mut Scene, sun: Vec3) {
        self.turn(scene);
        show(scene, self.sea.iter().copied(), true);
        let lit = (self.sea.iter())
            .chain(&self.bed)
            .chain(&self.net)
            .chain(&self.whale)
            .chain(&self.trail);
        self.unglaze(scene);
        for id in lit {
            if let Some(shader) = scene.shader_mut(*id) {
                shader.uniforms[0][..3].copy_from_slice(&sun.to_array());
            }
        }
        for id in &self.unseen {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                node.set_reflect_in_mirrors(false);
            }
        }
        if let Some(entry) = self.water.and_then(|id| scene.water_mut(id)) {
            // The reflection is kept while nobody moves, and here it is the sky that does.
            // A turn of seven degrees from one picture to the next draws it anew at once.
            entry.surface.cache_motion_threshold = Some((-1.0, 0.025));
            // And the skin of the sea is far ahead by its node, see `line_up`.
            entry.surface.max_draw_distance = None;
        }
    }

    /// Turns the ivy in the vault round, or back again. A leaf's front leans up to the light, which
    /// is right on an ordinary evening; with the sun straight behind it, it is all shine and no leaf.
    pub fn turn(&self, scene: &mut Scene) {
        for (id, strands) in &self.fronts {
            let Some(mesh) = scene.instanced_mesh_mut(*id) else {
                continue;
            };
            for strand in strands {
                if let Some(own) = mesh.matrix_at(*strand) {
                    mesh.set_matrix_at(*strand, own * HALF_ROUND);
                }
            }
        }
    }

    /// Makes the leaves as wet as `wet` says, from `0.0` to `1.0`.
    pub fn soak(&self, scene: &mut Scene, wet: f32) {
        let of = |dry: f32, soaked: f32| dry + (soaked - dry) * wet;
        // Leaves are cards with the normals of a whole plant, so a high sun behind them shines
        // off them white, whatever their colour. Here they are matt, and under the water darker:
        // none of the evening comes through them or off them.
        for (id, own) in &self.leaves {
            if let Some(mesh) = scene.instanced_mesh_mut(*id) {
                let [r, g, b] = own.color;
                // Some of the ivy hangs with its front to the light whichever way it is turned.
                let dark = of(
                    1.0,
                    if mesh.name == "ivy-strands" {
                        0.55
                    } else {
                        1.0
                    },
                );
                mesh.material.color = [
                    r * of(1.0, 0.48) * dark,
                    g * of(1.0, 0.66) * dark,
                    b * of(1.0, 0.52) * dark,
                ];
                mesh.material.roughness = of(own.roughness.max(0.92), 1.0);
                mesh.material.translucency = own.translucency * of(1.0, 0.12);
                mesh.material.emissive = own.emissive * of(1.0, 0.1);
            }
        }
    }

    /// Lays the water's shadow at its height, once it is the evening sun that it keeps out.
    pub fn shadow(&self, scene: &mut Scene, tide: &Tide) {
        let lies = (tide.level < TURNS).then(|| shade::lies(tide.level));
        let lies = lies.flatten();
        show(scene, self.shade.iter().copied(), lies.is_some());
        for (id, (at, size)) in self.shade.iter().zip(lies.into_iter().flatten()) {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                node.set_position(at).set_scale(size);
            }
        }
    }

    /// Sees to it that the skin of water is drawn before what stands in it, and that before
    /// everything in the house. The engine goes by how far ahead of the eye a node is; these are
    /// drawn where their points say, wherever the node is.
    pub fn line_up(&self, scene: &mut Scene) {
        let Some((eye, looks)) = (scene.spot_lights().first()).map(|l| (l.position, l.direction))
        else {
            return;
        };
        let ahead = Vec3::new(looks.x, 0.0, looks.z).normalize_or(Vec3::NEG_Z);
        for id in self.sea.iter().chain(&self.drowned) {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                let far = node.shader_mut().map_or(0.0, |shader| bed::turn_of(shader));
                node.set_position(eye + ahead * far);
            }
        }
    }

    /// Takes the glass the house was built with out of sight: from now on it is drawn wet.
    pub fn unglaze(&self, scene: &mut Scene) {
        for (id, own) in &self.built {
            if let Some(material) = scene.material_mut(*id) {
                *material = (own.with_blend_mode(BlendMode::Alpha)).with_depth_write(false);
                material.opacity = 0.0;
            }
        }
    }

    /// Draws the glass as wet as the water leaves it; `sea` is whether there is any.
    pub fn glaze(&self, scene: &mut Scene, tide: &Tide, sea: bool) {
        show(scene, self.panes.iter().copied(), true);
        let clean = (self.then).is_some_and(|id| scene.graph().world_visible(id));
        for id in &self.panes {
            if let Some(shader) = scene.shader_mut(*id) {
                panes::set_tide(shader, tide, sea, clean);
            }
        }
    }

    /// Puts the glass back that the house was built with.
    pub fn reglaze(&self, scene: &mut Scene) {
        let all = (self.panes.iter()).chain(&self.star).chain(&self.stranded);
        show(scene, all.chain(&self.drips).copied(), false);
        for (id, own) in &self.built {
            if let Some(material) = scene.material_mut(*id) {
                *material = *own;
            }
        }
    }

    /// Puts all that swims where it is after `t` seconds.
    pub fn place(&self, scene: &mut Scene, swim: &Swim, t: f32, way: f32) {
        let pose = whale::Pose::of(swim, t, way);
        // She comes out of the murk and goes back into it.
        let there = 1.0 - ease(60.0, 74.0, swim.along.abs());
        for id in self.whale.iter().chain(&self.trail) {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                node.set_position(swim.at).set_rotation(swim.turn);
                if let Some(shader) = node.shader_mut() {
                    whale::hold(shader, &pose, swim.along, there);
                }
            }
        }
        self.pieces(scene, swim, &pose);
        for id in &self.bubbles {
            if let Some(shader) = scene.shader_mut(*id) {
                // Metres along the house its jaw has come.
                shader.uniforms[super::wake::STATE] =
                    [t, way, swim.along + whale::HALF, swim.speed];
            }
        }
    }

    /// Puts what throws her shadow there. The stiff fins are a little further away than her own, and
    /// as much larger: drawn so about the eye they look the same, and stay behind those.
    pub fn pieces(&self, scene: &mut Scene, swim: &Swim, pose: &whale::Pose) {
        const BEHIND: f32 = 1.3;
        // The player's lamp is where their eye is.
        let eye = scene.spot_lights().first().map(|lamp| lamp.position);
        for (id, piece) in &self.core {
            let (at, turn) = piece.posed(pose);
            let at = swim.at + swim.turn * (at * GROWN);
            let (at, larger) = match (piece, eye) {
                (whale::Piece::Body(..), _) | (_, None) => (at, 1.0),
                (_, Some(eye)) => {
                    let larger = 1.0 + BEHIND / eye.distance(at).max(BEHIND);
                    (eye + (at - eye) * larger, larger)
                }
            };
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                node.set_position(at)
                    .set_rotation(swim.turn * turn)
                    .set_scale(Vec3::splat(GROWN * larger));
            }
        }
    }

    /// Sets what was baked to the share of it that is `left`.
    pub fn shade(&self, scene: &mut Scene, left: f32, dry: &Dry) {
        for (id, lightmap) in &self.baked {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                node.set_lightmap(Some(lightmap.with_intensity(lightmap.intensity * left)));
            }
        }
        if let Some(volume) = &mut scene.irradiance_volume {
            volume.intensity = dry.probes * left;
        }
    }
}

impl Dry {
    pub fn of(scene: &Scene) -> Self {
        Self {
            sun: scene.directional_light,
            sky: scene.hemisphere_light,
            wind: scene.wind,
            probes: (scene.irradiance_volume.as_ref()).map_or(1.0, |v| v.intensity),
            water: scene.waters().first().map(|w| w.surface),
        }
    }

    pub fn restore(self, scene: &mut Scene, parts: &Parts) {
        parts.turn(scene);
        let wet = (parts.sea.iter())
            .chain(&parts.bed)
            .chain(&parts.drowned)
            .chain(&parts.shade)
            .chain(&parts.net);
        show(
            scene,
            parts.hers().chain(wet.chain(&parts.glide).copied()),
            false,
        );
        show(scene, parts.outside.iter().copied(), true);
        scene.directional_light = self.sun;
        scene.hemisphere_light = self.sky;
        scene.wind = self.wind;
        if let Some(volume) = &mut scene.irradiance_volume {
            volume.intensity = self.probes;
        }
        for (id, lightmap) in &parts.baked {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                node.set_lightmap(Some(*lightmap));
            }
        }
        for (id, own) in &parts.leaves {
            if let Some(mesh) = scene.instanced_mesh_mut(*id) {
                mesh.material = *own;
            }
        }
        for id in &parts.unseen {
            if let Some(mut node) = scene.node_mut_by_id(*id) {
                node.set_reflect_in_mirrors(true);
            }
        }
        if let (Some(entry), Some(own)) =
            (parts.water.and_then(|id| scene.water_mut(id)), self.water)
        {
            entry.surface = own;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_the_vaults_ivy_turns_and_twice_round_is_as_it_was() {
        let hang = |at: Vec3, yaw: f32| {
            Mat4::from_scale_rotation_translation(
                Vec3::new(0.4, 2.0, 2.0),
                Quat::from_rotation_y(yaw),
                at,
            )
        };
        let strands = [
            hang(Vec3::new(0.0, 12.0, -6.0), 0.0),
            hang(Vec3::new(0.0, 12.0, -6.0), std::f32::consts::PI),
            hang(Vec3::new(0.0, SPRING_Y, -6.0), 0.0),
        ];
        assert_eq!(fronts(&strands), [0]);
        let turned = strands[0] * HALF_ROUND;
        assert!(fronts(&[turned]).is_empty());
        assert!((turned * HALF_ROUND).abs_diff_eq(strands[0], 1e-5));
    }
}
