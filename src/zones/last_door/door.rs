//! The door, plain and white, with nothing round it; the small table beside it; and what becomes of the
//! goggles and the diamond.

mod meshes;

use std::f32::consts::PI;

use relic::prelude::*;

pub(super) use meshes::{frame, hinges, knobs, leaf, painted};
use meshes::{patch, table, wet_cuffs};

use super::diamond::Diamond;
use super::state::{HINGE, LastDoor, smooth};
use super::{DOOR, OPENING, TABLE};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::viewer;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// How wide the frame is, how far it stands out of the wall there is not, and how thick the leaf is.
const JAMB: f32 = 0.095;
const DEEP: f32 = 0.16;
pub(super) const LEAF: f32 = 0.042;
/// The top of the table, and its height.
const TOP: Vec3 = Vec3::new(0.62, 0.028, 0.44);

/// How bright the light out of the doorway is by day, and the one in it.
const BY_DAY: f32 = 13.0;
const WARM: f32 = 1.5;

/// What of it moves.
#[derive(Clone, Copy, Debug)]
pub(super) struct Threshold {
    whole: NodeId,
    leaf: NodeId,
    /// The dust on the table.
    dust: NodeId,
    goggles: NodeId,
    /// The tube of the goggles.
    screen: Option<NodeId>,
    diamond: Diamond,
    light: usize,
    /// In the doorway, on the inner sides of the posts and of the leaf.
    warm: usize,
    /// At night: before the leaf, so that it is white among all the colours and one sees its panels; and over the table.
    white: usize,
    lamp: usize,
}

/// What the player can use: the parts of the table and of the leaf.
#[derive(Clone, Debug, Default)]
pub(super) struct Uses {
    pub table: Vec<NodeId>,
    pub leaf: Vec<NodeId>,
}

/// What is solid of the posts. They stand with an edge to the front: whoever walks at one slides past it, and is not
/// stopped by it.
pub(super) fn posts() -> [Collider; 2] {
    [-1.0_f32, 1.0].map(|side| Collider::Box {
        center: DOOR + Vec3::new(side * (OPENING.x * 0.5 + 0.07), OPENING.y * 0.5, 0.0),
        half_extents: Vec3::new(0.05, OPENING.y * 0.5, 0.05),
        rotation: Quat::from_rotation_y(PI * 0.25),
    })
}

/// The dust on the table, with a clean place in it the shape of the goggles.
fn dust() -> Texture2D {
    let (wide, high) = (512_u32, 364_u32);
    let mut texels = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        for x in 0..wide {
            let at = Vec2::new(
                (x as f32 / wide as f32 - 0.5) * TOP.x,
                (y as f32 / high as f32 - 0.5) * TOP.z,
            );
            // The shell of the goggles, turned as they are to lie.
            let own = Vec2::from_angle(-0.3).rotate(at);
            let from = (own.abs() - Vec2::new(0.1, 0.038)).max(Vec2::ZERO).length();
            // And the two eyecups behind it.
            let cup = Vec2::new(own.x.abs() - 0.034, own.y + 0.052).length() - 0.027;
            let off = from.min(cup.max(0.0));
            let clean = smooth((off - 0.002) / 0.026);
            // It lies thickest right round where something has stood.
            let rim = 0.08 * (-((off - 0.022) / 0.012).powi(2)).exp();
            let edge = (Vec2::new(TOP.x, TOP.z) * 0.5 - at.abs()).min_element();
            // Finer and coarser patches, as it falls.
            let speck = |size: u32, seed: u32| {
                let cell =
                    (x / size).wrapping_mul(0x9e37_79b1) ^ (y / size).wrapping_mul(0x85eb_ca77);
                let mixed = (cell ^ seed).wrapping_mul(0xc2b2_ae3d);
                ((mixed ^ (mixed >> 15)) % 1024) as f32 / 1024.0
            };
            // And where it has been blown about.
            let drift = 0.06
                * ((at.x * 31.0 + 1.9 * (at.y * 23.0).sin()).sin()
                    + (at.y * 43.0 - 1.4 * (at.x * 37.0 + 0.7).sin()).sin())
                * 0.5;
            let fine = 0.09 * speck(1, 3) + 0.05 * speck(2, 5) + 0.03 * speck(5, 7);
            let cover = 0.13 + drift + fine + rim;
            let alpha = cover * clean * (0.20 + 0.80 * smooth(edge / 0.13)) * smooth(edge / 0.03);
            texels.extend([196, 186, 170, (alpha.clamp(0.0, 1.0) * 255.0) as u8]);
        }
    }
    Texture2D::from_rgba8(wide, high, texels)
}

/// Its white paint.
pub(super) fn paint(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<StandardMaterial> {
    let paint = (ctx.material(scene, "paint", 0.55)?)
        .with_normal_scale(0.13)
        .with_rim(0.0)
        .with_color_hex(0xe6_e2_d8);
    // It has been painted over so often that only the brushstrokes and fine cracks remain.
    Ok(StandardMaterial {
        albedo_map: None,
        ..paint
    })
}

/// What its knobs and hinges are of.
pub(super) fn polish() -> StandardMaterial {
    StandardMaterial::new([0.72, 0.50, 0.22], 1.0, 0.36).with_rim(0.0)
}

impl Threshold {
    /// Builds all of it.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<(Self, Uses)> {
        let paint = paint(ctx, scene)?;
        let mut old = BuildCtx {
            assets: ctx.assets,
            dir: "observatory",
        };
        let brass_stuff = polish();
        let wood = (old.material(scene, "wood", 1.3)?)
            .with_color_hex(0xb9_a4_8c)
            .with_normal_scale(0.06)
            .with_rim(0.0);
        let mut uses = Uses::default();
        let whole = scene.add_group("last-door", Transform::IDENTITY);
        let hang = |scene: &mut Scene, mesh, stuff, name: &str, at: Vec3, on: NodeId| {
            let node = scene.add(
                Mesh::new(Geometry::custom(mesh), stuff)
                    .with_name(name)
                    .with_position(at),
            );
            scene.graph_mut().set_parent(node, Some(on));
            node
        };
        hang(scene, painted(frame()), paint, "door-frame", DOOR, whole);
        let sill = {
            let mut parts = Parts::new();
            let size = Vec3::new(OPENING.x + 0.12, 0.16, DEEP + 0.12);
            parts.block(size, 0.012, Vec3::Y * -0.075, Quat::IDENTITY);
            parts.mesh()
        };
        hang(scene, sill, wood, "door-sill", DOOR, whole);
        let turns = hang(scene, painted(leaf()), paint, "door-leaf", HINGE, whole);
        hang(
            scene,
            hinges(),
            brass_stuff,
            "door-hinges",
            Vec3::ZERO,
            turns,
        );
        // Only its knobs are outlined, or there would be a bright line all round the leaf.
        uses.leaf = vec![hang(
            scene,
            knobs(),
            brass_stuff,
            "door-knobs",
            Vec3::ZERO,
            turns,
        )];

        // As far as the sea wets it, it is darker and shines.
        let [wet, dark] = wet_cuffs();
        let soaked = StandardMaterial::new([0.30, 0.31, 0.27], 0.0, 0.14).with_rim(0.0);
        hang(scene, wet, soaked, "door-wet", DOOR, whole);
        let black = StandardMaterial::new([0.045, 0.026, 0.017], 0.0, 0.12).with_rim(0.0);
        hang(scene, dark, black, "table-wet", Vec3::ZERO, whole);

        let desk = hang(scene, table(), wood, "table", TABLE, whole);
        // Where there is no dust the wood still has its polish.
        let patch = scene.add(
            Mesh::new(
                Geometry::custom(patch()),
                wood.with_color_hex(0xdc_be_98)
                    .with_roughness(0.34)
                    .with_clearcoat(0.35, 0.22),
            )
            .with_name("table-patch")
            .with_position(TABLE + Vec3::Y * 0.0004)
            .with_rotation(Quat::from_rotation_y(0.3))
            .with_cast_shadow(false),
        );
        scene.graph_mut().set_parent(patch, Some(whole));
        let film = StandardMaterial::new([1.0; 3], 0.0, 0.95)
            .with_albedo_map(crate::assets::register(scene, &dust()))
            .with_blend_mode(BlendMode::Alpha)
            .with_depth_write(false)
            .with_rim(0.0);
        let film = scene.add(
            Mesh::new(PlaneGeometry::new(TOP.x, TOP.z), film)
                .with_name("table-dust")
                .with_position(TABLE + Vec3::Y * 0.0008)
                .with_cast_shadow(false),
        );
        scene.graph_mut().set_parent(film, Some(whole));
        let _ = desk;
        uses.table = vec![patch];

        // The goggles, on their clean place, turned to whoever comes.
        let lie = Pose3::new(TABLE + Vec3::Y * viewer::REST, Quat::from_rotation_y(0.3));
        let goggles = scene.add_group("laid-goggles", Transform::IDENTITY);
        let mut screen = None;
        for part in viewer::spawn(scene, lie).parts {
            scene.graph_mut().set_parent(part, Some(goggles));
            screen = screen.or(scene.shader_mut(part).map(|_| part));
        }
        let diamond = Diamond::new(scene);
        // The evening of the other room falls out over the water.
        // It is as narrow as the doorway, for there is no wall beside that.
        let from = DOOR + Vec3::new(0.0, 1.6, -1.0);
        let to = DOOR + Vec3::new(0.0, 0.0, 1.6);
        let light = SpotLight::new(from, (to - from).normalize(), 0xff_b4_68, 0.0, 16.0, 0.4)
            // Soft over most of its width, or its edge stands on the post.
            .with_angles(0.10, 0.42)
            .with_cast_shadow(true);
        let light = scene.add_spot_light(light);

        let [warm, white, lamp] = [
            (DOOR + Vec3::new(0.0, 1.15, -0.30), 0xff_a0_50, 1.7),
            (DOOR + Vec3::new(-1.6, 2.4, 2.7), 0xd6_de_ff, 6.0),
            (TABLE + Vec3::new(-0.16, 0.6, 0.10), 0xff_e0_c4, 1.6),
        ]
        .map(|(at, hex, far)| scene.add_point_light(PointLight::new(at, hex, 0.0, far)));
        Ok((
            Self {
                whole,
                leaf: turns,
                dust: film,
                goggles,
                screen,
                diamond,
                light,
                warm,
                white,
                lamp,
            },
            uses,
        ))
    }

    /// Takes all of it to where the door is to stand, once and for all.
    pub fn stand(&self, scene: &mut Scene, at: &Pose3) {
        if let Some(whole) = scene.transform_mut(self.whole) {
            (whole.position, whole.rotation) = (at.position, at.rotation);
        }
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            light.position = at.position + at.rotation * light.position;
            light.direction = at.rotation * light.direction;
        }
        for light in [self.warm, self.white, self.lamp] {
            if let Some(light) = scene.point_lights_mut().get_mut(light) {
                light.position = at.position + at.rotation * light.position;
            }
        }
    }

    /// Leaves out what is too fine for whoever stays far away: there the top of the table is no deeper than a pixel, and
    /// its dust would only twinkle.
    pub fn stay_afar(&self, scene: &mut Scene) {
        scene.set_visible(self.dust, false);
    }

    /// How bright its own light is, as a share of what it is there.
    pub fn dim(&self, scene: &mut Scene, share: f32) {
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            light.intensity = share * BY_DAY;
        }
        if let Some(light) = scene.point_lights_mut().get_mut(self.warm) {
            light.intensity = share * WARM;
        }
    }

    /// Draws it as `door` has it, and returns how much of a star the diamond is.
    pub fn draw(&self, scene: &mut Scene, door: &LastDoor, time: f32) -> f32 {
        if let Some(leaf) = scene.transform_mut(self.leaf) {
            // It opens towards whoever stands before it.
            leaf.rotation = Quat::from_rotation_y(-door.leaf());
        }
        scene.set_visible(self.whole, true);
        let laid = door.laid();
        scene.set_visible(self.goggles, laid.is_some());
        if let Some(light) = scene.spot_lights_mut().get_mut(self.light) {
            // By day the sky outshines it, until the door opens.
            let night = door.night();
            let calm = BY_DAY + 17.0 * night + 9.0 * door.stirs();
            light.intensity = door.lights() * (calm + 40.0 * door.flood());
        }
        let (night, lamps) = (door.night(), door.lamps());
        for (light, bright) in [
            (self.warm, WARM * door.lights() * door.glare()),
            // The edge of the leaf comes very near it as that swings open.
            (
                self.white,
                2.1 * lamps * (1.0 - 0.7 * smooth((door.leaf() - 0.44) / 0.22)),
            ),
            (self.lamp, 1.2 * lamps),
        ] {
            if let Some(light) = scene.point_lights_mut().get_mut(light) {
                light.intensity = bright;
            }
        }
        // Without its diamond there is nothing on.
        if let Some(tube) = self.screen.and_then(|screen| scene.shader_mut(screen)) {
            tube.uniforms[0][0] = laid.map_or(0.0, |t| ((t - 2.2) / 0.9).clamp(0.0, 1.0));
        }
        self.diamond.draw(scene, laid, night, time)
    }
}
