//! The door as it stands in the room behind it, once somebody has come through: shut, with the light of the
//! morning under it.

use relic::prelude::*;

use super::door::{LEAF, frame, hinges, knobs, leaf, paint, painted, polish};
use super::state::HINGE;
use super::{DOOR, OPENING};
use crate::interact::spec::Pose3;
use crate::zone::{BuildCtx, BuildResult};

/// Metres that the light reaches over the floor, and to either side of the door.
const REACH: f32 = 0.95;
const SPREADS: f32 = 0.35;

/// Light from under a door: strongest at the sill, and wider the farther it gets.
const UNDER_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let far = 1.0 - in.uv.y;
    let wide = 0.36 + 0.14 * far;
    let side = 1.0 - smoothstep(wide * 0.62, wide, abs(in.uv.x - 0.5));
    let c = mix(vec3<f32>(0.95, 0.88, 0.80), vec3<f32>(0.42, 0.50, 0.62), sqrt(far));
    return vec4<f32>(c * side * exp(-4.2 * far) * (1.0 - far) * 0.55, 1.0);
}
";

/// What it is made of, for a room to hang it in.
#[derive(Clone, Copy, Debug)]
pub struct Shut {
    paint: StandardMaterial,
    brass: StandardMaterial,
}

impl Shut {
    /// Loads its paint for `scene`.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let mut own = BuildCtx {
            assets: ctx.assets,
            dir: "last-door",
        };
        Ok(Self {
            paint: paint(&mut own, scene)?,
            brass: polish(),
        })
    }

    /// Hangs it with its sill at `at`, turned so that it faces along its own Z, and returns its parts.
    pub fn hang(&self, scene: &mut Scene, at: Pose3) -> Vec<NodeId> {
        let place = |off: Vec3| at.position + at.rotation * off;
        let mut parts = Vec::new();
        // The wall it stands against is dark right round it.
        let large = Vec3::new(1.022, 1.008, 1.0);
        let joint = StandardMaterial::new([0.018, 0.013, 0.010], 0.0, 0.95).with_rim(0.0);
        let joint = Mesh::new(Geometry::custom(painted(frame())), joint)
            .with_name("way-back-part")
            .with_position(place(Vec3::Z * -0.022))
            .with_rotation(at.rotation)
            .with_scale(large)
            .with_cast_shadow(false);
        parts.push(scene.add(joint));
        let hinge = HINGE - DOOR;
        for (mesh, stuff, off) in [
            (painted(frame()), self.paint, Vec3::ZERO),
            (painted(leaf()), self.paint, hinge),
            (knobs(), self.brass, hinge),
            (hinges(), self.brass, hinge),
        ] {
            let part = Mesh::new(Geometry::custom(mesh), stuff)
                .with_name("way-back-part")
                .with_position(place(off))
                .with_rotation(at.rotation);
            parts.push(scene.add(part));
        }
        // The morning behind it is low over the water: it comes through under the leaf. The strip lies on the crack,
        // since what is behind a crack of a few millimetres is less than a pixel wide.
        let light = StandardMaterial::new([1.0, 0.90, 0.78], 0.0, 1.0)
            .with_rim(0.0)
            .with_emissive(0.8);
        let wide = OPENING.x;
        let front = HINGE.z - DOOR.z + LEAF * 0.5 + 0.001;
        let crack = Mesh::new(BoxGeometry::new(wide, 0.014, 0.002), light)
            .with_name("way-back-part")
            .with_position(place(Vec3::new(0.0, 0.007, front)))
            .with_rotation(at.rotation)
            .with_cast_shadow(false);
        parts.push(scene.add(crack));
        let under = ShaderMaterial::from_fragment(UNDER_WGSL)
            .with_blend_mode(BlendMode::Additive)
            .with_depth_write(false);
        let under = Mesh::from_shader(PlaneGeometry::new(wide + SPREADS * 2.0, REACH), under)
            .with_name("way-back-part")
            .with_position(place(Vec3::new(0.0, 0.006, front + REACH * 0.5)))
            .with_rotation(at.rotation)
            .with_cast_shadow(false)
            .with_pickable(false);
        parts.push(scene.add(under));
        parts
    }
}
