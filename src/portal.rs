//! A look through a doorway into a room that is not behind it: with true depth, from wherever one
//! stands, and with nothing at all to be seen from the other side of the frame.
//!
//! The other room is filmed from where the eye would be if the two doorways were one, by a camera that
//! frames the doorway as closely as it can. The picture is laid over the doorway by where each point of
//! it was filmed, so it does not matter what the player's own camera is like.

pub mod hole;

use std::sync::Arc;

use relic::core::{Camera, RefreshPolicy, RenderTarget, RenderTargetId, ShaderMaterial};
use relic::prelude::*;

use crate::zone::{Door, Pose, yaw_towards};

/// Picture elements each way: from a step before the doorway on about as many as the picture round it has.
const FILM: u32 = 2048;
/// The widest the camera opens, from the middle to the edge: more than half of the player's own view
/// from corner to corner, for when they stand in the doorway.
const WIDEST: f32 = 1.05;

const PANE_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let film = mat4x4<f32>(model.custom[0], model.custom[1], model.custom[2], model.custom[3]);
    let at = film * vec4<f32>(in.world_pos, 1.0);
    let uv = at.xy / max(at.w, 1e-4) * vec2<f32>(0.5, -0.5) + 0.5;
    let seen = textureSampleLevel(tex0, tex_sampler, clamp(uv, vec2<f32>(0.001), vec2<f32>(0.999)), 0.0);
    return vec4<f32>(seen.rgb, 1.0);
}
";

/// A doorway of one room that shows another.
#[derive(Clone, Debug)]
pub struct Portal {
    pane: NodeId,
    film: RenderTargetId,
    door: Door,
    /// From this room into the other.
    carries: Mat4,
    /// The zone that is seen through it.
    pub zone: usize,
}

impl Portal {
    /// Hangs the picture of `zone` in the doorway `door`, whose sill is where `there` stands and
    /// looks. It is black until [`Self::show`].
    pub fn hang(scene: &mut Scene, door: Door, zone: usize, there: Pose) -> Self {
        let here = Quat::from_rotation_y(yaw_towards(Vec3::ZERO, door.through));
        let turn = Quat::from_rotation_y(there.yaw) * here.inverse();
        let carries = Mat4::from_translation(there.position)
            * Mat4::from_quat(turn)
            * Mat4::from_translation(-door.sill);
        let still = Camera::perspective(Vec3::Y, Vec3::ZERO, Vec3::X, 1.0, 1.0, 0.05, 400.0);
        let film = scene.add_render_target(
            RenderTarget::new(FILM, FILM, still)
                .with_scene(Scene::new())
                .with_refresh(RefreshPolicy::Once),
        );
        let glass = ShaderMaterial::from_fragment(PANE_WGSL).with_texture(0, film.texture());
        let middle = door.sill + Vec3::Y * door.size.y * 0.5;
        // The plane faces its own Y.
        let across = door.through.cross(Vec3::Y);
        let stands = Quat::from_mat3(&relic::glam::Mat3::from_cols(
            across,
            -door.through,
            Vec3::NEG_Y,
        ));
        let pane = scene.add(
            Mesh::from_shader(PlaneGeometry::new(door.size.x, door.size.y), glass)
                .with_name("portal")
                .with_position(middle)
                .with_rotation(stands),
        );
        Self {
            pane,
            film,
            door,
            carries,
            zone,
        }
    }

    /// Puts `room` behind the doorway.
    pub fn show(&self, scene: &mut Scene, room: Arc<Scene>) {
        if let Some(film) = scene.render_target_mut(self.film) {
            film.scene = Some(room);
            film.request_refresh();
        }
    }

    /// Shows its picture or not. While it does not, there is nothing in the doorway and nothing is filmed.
    pub fn set_shown(&self, scene: &mut Scene, shown: bool) {
        scene.set_visible(self.pane, shown);
    }

    /// From this room into the other: where somebody who walks through goes on.
    pub fn carries(&self) -> Mat4 {
        self.carries
    }

    /// Whether `eye` is before the doorway and not behind it.
    fn faces(&self, eye: Vec3) -> bool {
        (eye - self.door.sill).dot(self.door.through) < 0.0
    }

    /// The camera in the other room for an `eye` in this one that looks along `look`.
    fn camera(&self, eye: Vec3, look: Vec3) -> Camera {
        let Door {
            sill,
            through,
            size,
        } = self.door;
        let across = through.cross(Vec3::Y);
        let to = (sill + Vec3::Y * size.y * 0.5 - eye).normalize_or(through);
        // As wide as the farthest corner is from the middle, and a little to spare.
        let half = [(-0.5, 0.0), (0.5, 0.0), (-0.5, 1.0), (0.5, 1.0)]
            .into_iter()
            .map(|(x, y)| sill + across * x * size.x + Vec3::Y * y * size.y - eye)
            .map(|corner| corner.normalize_or(to).angle_between(to))
            .fold(0.0_f32, f32::max)
            + 0.03;
        let (way, half) = if half < WIDEST {
            (to, half)
        } else {
            (look.normalize_or(to), WIDEST)
        };
        let there = self.carries.transform_point3(eye);
        let way = self.carries.transform_vector3(way);
        let up = if way.y.abs() > 0.99 { Vec3::X } else { Vec3::Y };
        // Nothing of the other room that is on this side of its doorway.
        let ahead = self.carries.transform_vector3(through);
        let from = self.carries.transform_point3(sill);
        Camera::perspective(there, there + way, up, half * 2.0, 1.0, 0.05, 400.0)
            .with_clip_plane(Some(ahead.extend(-ahead.dot(from))))
    }

    /// Films what `eye` sees through the doorway when it looks along `look`. Not at all while it is
    /// behind it, or while the doorway is hidden.
    pub fn look(&self, scene: &mut Scene, eye: Vec3, look: Vec3) {
        let seen = self.faces(eye) && scene.graph().world_visible(self.pane);
        let camera = self.camera(eye, look);
        if let Some(film) = scene.render_target_mut(self.film) {
            if !seen {
                film.refresh = RefreshPolicy::Once;
                return;
            }
            film.refresh = RefreshPolicy::EveryFrame;
            film.camera = camera;
        }
        let onto = camera.view_proj() * self.carries;
        if let Some(glass) = scene.shader_mut(self.pane) {
            for (slot, column) in onto.to_cols_array_2d().into_iter().enumerate() {
                glass.uniforms[slot] = column;
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn portal() -> Portal {
        let mut door = Door::new(Vec3::new(2.0, 0.0, -5.0), Vec3::NEG_Z);
        door.size = Vec2::new(1.0, 2.1);
        let there = Pose::new(Vec3::new(40.0, 3.0, 7.0), 1.2);
        Portal::hang(&mut Scene::new(), door, 0, there)
    }

    #[test]
    fn walking_through_one_doorway_is_walking_out_of_the_other() {
        let portal = portal();
        let sill = portal.carries().transform_point3(portal.door.sill);
        assert!(sill.distance(Vec3::new(40.0, 3.0, 7.0)) < 1e-4);
        let ahead = portal.carries().transform_vector3(portal.door.through);
        assert!(ahead.distance(crate::zone::yaw_forward(1.2)) < 1e-4);
    }

    /// Every corner of the doorway is on the film, from everywhere before it that is not in it.
    #[test]
    fn the_film_covers_the_doorway() {
        let portal = portal();
        let Door { sill, size, .. } = portal.door;
        for eye in [
            Vec3::new(2.0, 1.6, 6.0),
            Vec3::new(-6.0, 1.6, -3.0),
            Vec3::new(2.4, 1.0, -3.8),
            Vec3::new(9.0, 8.0, 3.0),
        ] {
            assert!(portal.faces(eye));
            let camera = portal.camera(eye, Vec3::NEG_Z);
            for (x, y) in [(-0.5, 0.0), (0.5, 0.0), (-0.5, 1.0), (0.5, 1.0)] {
                let corner = sill + Vec3::new(x * size.x, y * size.y, 0.0);
                let at = camera.view_proj() * portal.carries() * corner.extend(1.0);
                let on = (at.truncate() / at.w).truncate();
                assert!(at.w > 0.0 && on.abs().max_element() <= 1.0, "{eye}: {on}");
            }
        }
        assert!(!portal.faces(Vec3::new(2.0, 1.6, -9.0)));
    }
}
