//! The sliding door a tram ride begins and ends behind.
//!
//! The same leaf hangs in the zone and in the link and is drawn unlit, so that neither
//! scene's light touches it. While the shut leaf fills the view the two scenes give the same
//! picture; the scene is changed, and the leaf then slides open on the new one. The passenger
//! walks up to a door and through it.

use relic::prelude::*;

use crate::assets::{TexKind, register, uv};
use crate::zone::{BuildCtx, BuildResult, Door};

/// How far in front of the leaf the eye is when the scene changes, in metres: close enough
/// that the leaf covers the whole view up to a 21:9 screen, and no closer, so that the leaf
/// fills the view for as short a time as it can.
pub const STAND_OFF: f32 = 0.34;
/// Thickness of the leaf.
const THICK: f32 = 0.04;
/// Seconds the leaf takes to slide open or shut: quick enough to clear the eye of someone
/// walking on through it.
pub const SLIDE_SECONDS: f32 = 0.35;
/// Width and height of every leaf in metres: the same everywhere, so that any two can stand
/// in for one another.
const SIZE: Vec2 = Vec2::new(1.02, 2.11);

/// The name of every part of a leaf, wherever it hangs.
pub const LEAF: &str = "door-leaf";

/// The leaf's shader: varnished wood that glows by itself, the same in every scene.
const LEAF_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let wood = textureSample(tex0, tex_sampler, in.uv * model.custom[0].w).rgb;
    return vec4<f32>(wood * model.custom[0].rgb, 1.0);
}
"#;

/// A door leaf in one scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Leaf {
    /// The leaf's node.
    pub node: NodeId,
    /// The middle of its foot when shut, in its parent's coordinates.
    pub sill: Vec3,
    /// Its orientation: local `+Z` is the direction it was hung to be walked through.
    pub rotation: Quat,
    /// How far and which way it slides to open, in its parent's coordinates.
    pub slide: Vec3,
}

impl Leaf {
    /// How much higher its room has hung it than it was: a car may come off the ground.
    pub fn raised(&self, scene: &Scene) -> f32 {
        (scene.graph().node(self.node)).map_or(0.0, |node| node.transform.position.y - self.sill.y)
    }

    /// Moves the leaf: `open` is `0.0` shut, `1.0` fully open. How high it hangs is its room's business.
    pub fn set(&self, scene: &mut Scene, open: f32) {
        let k = open.clamp(0.0, 1.0);
        let eased = k * k * (3.0 - 2.0 * k);
        if let Some(transform) = scene.transform_mut(self.node) {
            let high = transform.position.y;
            transform.position = (self.sill + self.slide * eased).with_y(high);
        }
    }

    /// Where an eye stands when the shut leaf fills its view, in the parent's coordinates:
    /// `(eye, forward)`, `height` above the sill. `side` is `1.0` for someone about to walk
    /// through the way the leaf was hung, `-1.0` for someone coming the other way.
    pub fn stand(&self, height: f32, side: f32) -> (Vec3, Vec3) {
        let through = self.rotation * Vec3::Z * side;
        (
            self.sill + Vec3::Y * height - through * (THICK * 0.5 + STAND_OFF),
            through,
        )
    }
}

/// Hangs a shut leaf at `door.sill`, to be walked through along `door.through`, as a child of
/// `parent` when one is given (the door is then in the parent's coordinates).
pub fn add_leaf(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    parent: Option<NodeId>,
    door: &Door,
) -> BuildResult<Leaf> {
    let rotation = Quat::from_rotation_y(door.through.x.atan2(door.through.z));
    let slide = rotation * Vec3::X * (SIZE.x + 0.04);
    let existing = parent
        .is_none()
        .then(|| {
            scene
                .graph()
                .iter()
                .find(|(_, n)| {
                    n.parent.is_none()
                        && n.name == LEAF
                        && n.transform.position.distance_squared(door.sill) < 1e-4
                })
                .map(|(id, _)| id)
        })
        .flatten();
    if let Some(existing) = existing {
        let leaf = Leaf {
            node: existing,
            sill: door.sill,
            rotation,
            slide,
        };
        leaf.set(scene, 0.0);
        return Ok(leaf);
    }
    let wood = ctx
        .assets
        .texture("links/tram_varnish_albedo.jpg", TexKind::Color)?;
    let wood = register(scene, &wood);
    // Drawn by a shader of its own that takes nothing from the scene: no light, no shadow,
    // no fog. The texture times a gain is the brightness, wherever the leaf hangs.
    let panel = |gain: f32| {
        ShaderMaterial::from_fragment(LEAF_WGSL)
            .with_uniform(0, [gain, gain * 0.93, gain * 0.84, 0.9])
            .with_texture(0, wood)
    };
    let transform = Transform::from_translation(door.sill).with_rotation(rotation);
    let group = match parent {
        Some(parent) => scene.add_group_to(parent, LEAF, transform),
        None => scene.add_group(LEAF, transform),
    };
    let mid = Vec3::Y * (SIZE.y * 0.5);
    let mut part = |size: Vec3, at: Vec3, gain: f32| {
        scene.add_mesh_to(
            group,
            Mesh::new(
                Geometry::custom(uv::box_m(size)),
                StandardMaterial::default(),
            )
            .with_shader(panel(gain))
            .with_name(LEAF)
            .with_position(mid + at)
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
        );
    };
    part(Vec3::new(SIZE.x, SIZE.y, THICK), Vec3::ZERO, 0.5);
    // Rails and stiles standing a little proud, on both faces.
    for face in [-1.0_f32, 1.0] {
        let z = face * (THICK * 0.5 + 0.006);
        for y in [-SIZE.y * 0.5 + 0.09, -0.05, SIZE.y * 0.5 - 0.09] {
            part(Vec3::new(SIZE.x, 0.16, 0.012), Vec3::new(0.0, y, z), 0.36);
        }
        for x in [-SIZE.x * 0.5 + 0.07, SIZE.x * 0.5 - 0.07] {
            part(Vec3::new(0.14, SIZE.y, 0.012), Vec3::new(x, 0.0, z), 0.36);
        }
    }
    Ok(Leaf {
        node: group,
        sill: door.sill,
        rotation,
        slide,
    })
}
