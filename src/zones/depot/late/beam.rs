//! The sun that the lifeguard holds both hands up against: one beam of it, in through the far windows and onto where
//! his face would be.

use relic::prelude::*;

use super::super::sun_dir;
use super::queue::Queue;
use crate::interact::kit::Parts;

/// How wide and how long it is, and how far it goes on behind him.
const WIDE: f32 = 0.95;
const LONG: f32 = 8.4;
const BEYOND: f32 = 0.55;

/// Soft at both edges, out of nothing at the end where it comes in, and gone behind him.
const BEAM_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let along = 1.0 - in.uv.y;
    let side = exp(-pow((in.uv.x - 0.5) / 0.20, 2.0)) * smoothstep(0.0, 0.12, 0.5 - abs(in.uv.x - 0.5));
    let comes = pow(smoothstep(0.0, 0.62, along), 1.5);
    let goes = 1.0 - smoothstep(0.87, 1.0, along);
    return vec4<f32>(vec3<f32>(1.0, 0.72, 0.42) * side * comes * goes * 0.42, 1.0);
}
";

pub struct Beam {
    node: NodeId,
    /// Where he has it in the face.
    face: Vec3,
}

/// Where somebody whose collar is at `head` has the sun, and holds their hands up against it.
pub fn against(head: Vec3) -> Vec3 {
    head + sun_dir() * 0.34 + Vec3::Y * 0.04
}

impl Beam {
    pub fn new(scene: &mut Scene) -> Self {
        let mut card = Parts::new();
        card.card(Vec3::ZERO, Vec3::X * WIDE, Vec3::Y * LONG, [0.0, 0.0, 1.0, 1.0]);
        let light = ShaderMaterial::from_fragment(BEAM_WGSL)
            .with_blend_mode(BlendMode::Additive)
            .with_depth_write(false);
        let beam = Mesh::from_shader(Geometry::custom(card.mesh()), light)
            .with_name("late-sunbeam")
            .with_cast_shadow(false)
            .with_pickable(false);
        let node = scene.add(beam);
        scene.set_visible(node, false);
        let face = Queue::default().all[super::queue::LIFEGUARD].head() + Vec3::Y * 0.06;
        Self { node, face }
    }

    /// Draws it for somebody at `eye`, to whom it turns its broad side. `sun` is what is left of that.
    pub fn draw(&self, scene: &mut Scene, eye: Vec3, sun: f32) {
        scene.set_visible(self.node, sun > 0.0);
        let up = sun_dir();
        let middle = self.face + up * (LONG * 0.5 - BEYOND);
        let right = up.cross(eye - middle).normalize_or(Vec3::X);
        if let Some(place) = scene.transform_mut(self.node) {
            place.position = middle;
            let tilt = Quat::from_rotation_arc(Vec3::Y, up);
            let from = tilt * Vec3::X;
            let round = from.cross(right).dot(up).atan2(from.dot(right));
            place.rotation = Quat::from_axis_angle(up, round) * tilt;
            // It gets thinner as the sun goes down.
            place.scale = Vec3::new(sun.max(1e-3), 1.0, 1.0);
        }
    }
}
