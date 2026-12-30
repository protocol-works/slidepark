//! The cinema: a small Art Deco auditorium, abandoned for decades with its projector still
//! running. The player arrives from the teal slide that broke through the wall beside the
//! stage, walks up the raked stalls under the projector beam and leaves through the coral
//! slide set into the side exit.
//!
//! Local coordinates: the screen is at `-Z`, the projection booth at `+Z`, the stalls floor
//! is `y = 0` at the front and rises towards the back.

mod balcony;
mod bays;
mod decay;
mod dressing;
mod exitway;
mod growth;
mod lamps;
mod loose;
mod meshkit;
mod puzzle;
pub(super) mod reel;
pub(super) mod seats;
mod shell;
mod slide;
mod stage;
mod tears;
mod wreckage;

pub(super) use exitway::fallen_leaf;
pub(super) use loose::{Fresh, RUIN, as_new};
pub(super) use meshkit::{hash, shash, sheet};

use relic::prelude::*;

use crate::assets::detail::{Grain, Surface};
use crate::interact::things::Stuff;
use crate::look;
use crate::script::Step;
use crate::zone::{
    BakeSpec, BakedLights, BuildCtx, BuildResult, Collider, Exit, Pose, Shot, Zone, blank_scene,
};

/// Half the inner width of the auditorium.
const HW: f32 = 7.0;
/// The back wall of the stage house.
const Z_STAGE_BACK: f32 = -11.0;
/// The auditorium face of the proscenium wall.
const Z_PROS: f32 = -7.5;
/// The front edge of the stage apron.
const Z_APRON: f32 = -6.2;
/// Where the raked floor starts rising and where it levels out again.
const Z_RAKE: (f32, f32) = (-4.2, 8.2);
/// Total rise of the rake.
const RISE: f32 = 1.5;
/// The back wall of the auditorium.
const Z_BACK: f32 = 11.0;
/// Ceiling height above the front of the stalls.
const CEIL: f32 = 9.0;
/// Height of the stage floor.
pub(super) const STAGE_Y: f32 = 1.1;
/// Half the width and the top of the proscenium opening.
const OPEN: (f32, f32) = (4.4, 5.9);
/// The front edge of the balcony and its soffit height.
const BALCONY: (f32, f32) = (6.5, 4.05);
/// The auditorium face of the projection booth wall.
const Z_BOOTH: f32 = 9.0;
/// Centre of the hole in the ceiling.
const HOLE: Vec3 = Vec3::new(-2.8, CEIL, -0.62);
/// The projector lens behind its port.
const LENS: Vec3 = Vec3::new(1.2, 6.5, 8.93);
/// Centre of the screen.
const SCREEN: Vec3 = Vec3::new(0.0, 3.72, -10.3);
/// Where the sun through the hole lands in the stalls.
const SUN_TARGET: Vec3 = Vec3::new(-1.45, 0.6, 1.7);
/// Where the ceiling came down on the seats, as `(x, z)`.
const FALL: Vec2 = Vec2::new(-2.45, 0.45);
/// Centre of the side exit door on the left wall.
const DOOR_Z: f32 = -5.3;
/// The walls' plaster.
const PLASTER: Surface = Surface::grain(Grain::Stone, 0.57, 0.3, 0.5);
/// The stage boards: fibre along the planks.
const BOARDS: Surface = Surface::grain(Grain::Wood, 0.83, 0.35, 0.5);
/// The bare floor.
const CONCRETE: Surface = Surface::grain(Grain::Stone, 0.61, 0.35, 0.6);

/// Height of the stalls floor at `z`.
pub(super) fn floor_y(z: f32) -> f32 {
    ((z - Z_RAKE.0) / (Z_RAKE.1 - Z_RAKE.0)).clamp(0.0, 1.0) * RISE
}

/// The materials shared by the cinema's parts.
struct Mats {
    plaster: StandardMaterial,
    panel: StandardMaterial,
    wood: StandardMaterial,
    boards: StandardMaterial,
    concrete: StandardMaterial,
    carpet: StandardMaterial,
    velvet: StandardMaterial,
    curtain: StandardMaterial,
    gilt: StandardMaterial,
    coffer: StandardMaterial,
    brick: StandardMaterial,
    rust: StandardMaterial,
    rubble: StandardMaterial,
    leather: StandardMaterial,
    mat: StandardMaterial,
    tile: StandardMaterial,
    black: StandardMaterial,
    brass: StandardMaterial,
}

/// Everything the part builders add to.
struct Set {
    scene: Scene,
    colliders: Vec<Collider>,
    probe_lit: Vec<NodeId>,
    baked: BakedLights,
    /// Emissive surfaces and their strength. They are dark during the bake (their light comes
    /// from baked lamps, which is far less noisy) and switched on by the per-frame hook.
    glows: Vec<(NodeId, f32)>,
    mats: Mats,
}

impl Set {
    /// Adds a mesh that is lit by the irradiance volume instead of a lightmap.
    fn add_probe_lit(&mut self, mesh: Mesh) -> NodeId {
        let node = self.scene.add(mesh);
        self.probe_lit.push(node);
        node
    }

    /// Registers `nodes` to glow with emissive `strength` once the bake is done.
    fn glow(&mut self, nodes: impl IntoIterator<Item = NodeId>, strength: f32) {
        self.glows.extend(nodes.into_iter().map(|n| (n, strength)));
    }
}

/// A texture set from `assets/cinema/` without the engine's stylised rim glow.
fn material(
    ctx: &mut BuildCtx<'_>,
    scene: &mut Scene,
    name: &str,
    tile_m: f32,
) -> BuildResult<StandardMaterial> {
    Ok(ctx.material(scene, name, tile_m)?.with_rim(0.0))
}

/// [`material`] with surface detail.
fn detailed(
    ctx: &mut BuildCtx<'_>,
    scene: &mut Scene,
    name: &str,
    tile_m: f32,
    surface: Surface,
) -> BuildResult<StandardMaterial> {
    Ok(ctx
        .material_with(scene, name, tile_m, surface)?
        .with_rim(0.0))
}

/// A plain colour without the rim glow.
fn plain(hex: u32, roughness: f32) -> StandardMaterial {
    StandardMaterial::from_hex(hex)
        .with_roughness(roughness)
        .with_rim(0.0)
}

/// Nodes and light indices the per-frame hook drives.
struct Projection {
    image: NodeId,
    lens: NodeId,
    spot: usize,
    spot_intensity: f32,
    sun: usize,
    sun_intensity: f32,
    image_glow: f32,
    lens_glow: f32,
    glows: Vec<(NodeId, f32)>,
}

impl Projection {
    /// The projector at game time `t`: twelve frames a second with a flickering lamp, and a new
    /// scene of the reel every few seconds.
    fn animate(&self, scene: &mut Scene, t: f32) {
        let frame = (t * 12.0).floor().max(0.0) as u32;
        let (first, count) = [(0, 3), (3, 3), (6, 2)][((t / 5.0).floor().max(0.0) as usize) % 3];
        let cell = first + frame % count;
        let flicker = 0.86 + 0.14 * meshkit::hash(frame, 17);
        // Every so often the lamp dips for a frame, as a worn arc does.
        let dip = if meshkit::hash(frame, 91) > 0.93 {
            0.55
        } else {
            1.0
        };
        let level = flicker * dip;
        if let Some(material) = scene.material_mut(self.image) {
            material.uv_offset = [
                (cell % 4) as f32 * 0.25,
                (cell / 4) as f32 * 0.5 + 0.004 * meshkit::shash(frame, 5),
            ];
            material.emissive = self.image_glow * level;
        }
        if let Some(material) = scene.material_mut(self.lens) {
            material.emissive = self.lens_glow * level;
        }
        for (node, strength) in &self.glows {
            if let Some(material) = scene.material_mut(*node) {
                material.emissive = *strength;
            }
        }
        if let Some(spot) = scene.spot_lights_mut().get_mut(self.spot) {
            spot.intensity = self.spot_intensity * level;
        }
        if let Some(sun) = scene.spot_lights_mut().get_mut(self.sun) {
            sun.intensity = self.sun_intensity;
        }
    }
}

/// Builds the cinema.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x000000);

    let mats = Mats {
        // Stone grain over the plaster and concrete and fibre over the boards, at scales
        // unrelated to their textures', so the repeats do not show up close.
        plaster: detailed(ctx, &mut scene, "plaster", 3.2, PLASTER)?.with_color_hex(0xb4c6dc),
        panel: material(ctx, &mut scene, "panel", 3.0)?,
        wood: material(ctx, &mut scene, "wood", 1.5)?.with_color_hex(0xb0a090),
        boards: detailed(ctx, &mut scene, "boards", 2.0, BOARDS)?.with_wetness(0.38),
        concrete: detailed(ctx, &mut scene, "concrete", 2.2, CONCRETE)?.with_color_hex(0xa09a94),
        carpet: material(ctx, &mut scene, "carpet", 1.6)?.with_color_hex(0xa89c90),
        velvet: material(ctx, &mut scene, "velvet", 0.5)?
            .with_color_hex(0x8c7068)
            .with_roughness(1.0)
            .with_sheen(0.3, 0.55, 0xa85a50),
        curtain: material(ctx, &mut scene, "curtain", 2.0)?
            .with_double_sided(true)
            .with_sheen(0.35, 0.5, 0xc06858),
        gilt: material(ctx, &mut scene, "gilt", 1.0)?
            .with_color_hex(0xf4d898)
            .with_metallic(0.45),
        coffer: material(ctx, &mut scene, "coffer", 1.0)?,
        brick: material(ctx, &mut scene, "brick", 1.5)?.with_color_hex(0x8a8078),
        rust: material(ctx, &mut scene, "rust", 1.0)?.with_metallic(0.3),
        rubble: material(ctx, &mut scene, "rubble", 1.5)?,
        leather: material(ctx, &mut scene, "leather", 0.5)?.with_color_hex(0x8a7a70),
        mat: material(ctx, &mut scene, "mat", 1.0)?,
        // Grout lines a few millimetres deep.
        tile: detailed(
            ctx,
            &mut scene,
            "tile",
            1.0,
            Surface::NONE.with_relief(0.004),
        )?
        .with_color_hex(0x9aa8a4),
        black: plain(0x050505, 1.0),
        brass: plain(0xc29846, 0.34).with_metallic(0.62),
    };
    let mut set = Set {
        scene,
        colliders: Vec::new(),
        probe_lit: Vec::new(),
        baked: BakedLights::default(),
        glows: Vec::new(),
        mats,
    };

    shell::build(&mut set, ctx)?;
    let image = stage::build(&mut set, ctx)?;
    tears::build(&mut set, ctx)?;
    seats::build(&mut set);
    wreckage::build(&mut set);
    let lens = dressing::build(&mut set, ctx)?;
    decay::build(&mut set, ctx)?;
    growth::build(&mut set, ctx)?;
    let stuff = Stuff::new(ctx, &mut set.scene);

    // Crop the hero frame (cell 0,0) from the 4x2 film atlas as a projected gobo texture for
    // the projector beam so the breaching teal slide, curtains, and stage catch patterned light.
    let atlas = ctx
        .assets
        .pixels("cinema/film_atlas.jpg", crate::assets::TexKind::Color)?;
    let (aw, ah) = (atlas.width() as usize, atlas.height() as usize);
    let (gw, gh) = ((aw / 4).max(1), (ah / 2).max(1));
    let src = atlas.rgba();
    let mut gobo_rgba = Vec::with_capacity(gw * gh * 4);
    for y in 0..gh {
        let row = y * aw * 4;
        gobo_rgba.extend_from_slice(&src[row..row + gw * 4]);
    }
    let gobo = set
        .scene
        .add_texture(Texture2D::from_rgba8(gw as u32, gh as u32, gobo_rgba));

    // The two runtime lights: the projector beam and the sun through the roof. Both cast a
    // shadow map, so both form shafts in the dusty air. They are dark while the zone is baked
    // and lit by the per-frame hook: their bounce off one small bright patch is the noisiest
    // thing a lightmap can hold, so smooth baked panels stand in for it.
    let spot = set.scene.add_spot_light(
        SpotLight::look_at(LENS, SCREEN, 0xfff0dc, 0.0, 23.0, 0.22)
            .with_angles(0.08, 0.22)
            .with_gobo(gobo)
            .with_cast_shadow(true),
    );
    let sun_dir = (SUN_TARGET - HOLE).normalize();
    let sun = set.scene.add_spot_light(
        SpotLight::new(HOLE - sun_dir * 9.0, sun_dir, 0xffb866, 0.0, 45.0, 0.056)
            .with_angles(0.04, 0.056)
            .with_cast_shadow(true),
    );
    // The screen's glow on the front rows, and the sun patch's on the stalls around it.
    set.baked.rects.push(RectAreaLight::look_at(
        SCREEN + Vec3::Z * 0.1,
        SCREEN + Vec3::Z * 4.0,
        0xd8d4cc,
        1.9,
        6.6,
        3.6,
    ));
    // What little daylight the roof void and the cracked ceiling let down: a cool, even fill
    // that keeps the stalls readable.
    set.baked.rects.push(
        RectAreaLight::new(Vec3::new(0.0, 7.6, 0.5), 0x9eaccc, 1.0, 10.0, 13.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );
    set.baked.points.push(PointLight::new(
        SUN_TARGET + Vec3::Y * 1.0,
        0xffac5a,
        2.6,
        9.0,
    ));
    // Warm bounce across the stalls so the velvet seats and carpet read clearly without losing
    // the auditorium's moody golden-hour contrast.
    set.baked.points.push(PointLight::new(
        Vec3::new(3.5, 1.6, -1.2),
        0xe4c6a4,
        1.35,
        9.5,
    ));
    set.baked.points.push(PointLight::new(
        Vec3::new(3.6, 2.2, 4.4),
        0xe2bc92,
        1.25,
        9.5,
    ));
    set.baked.points.push(PointLight::new(
        Vec3::new(-3.4, 1.5, -1.6),
        0xdcb894,
        0.85,
        7.5,
    ));

    let (rust, brass) = (set.mats.rust, set.mats.brass);
    let Set {
        scene,
        colliders,
        probe_lit,
        baked,
        glows,
        ..
    } = set;

    let mouth = Vec3::new(-HW - 0.25, 1.0, DOOR_Z);
    let arrival = Pose::facing(
        Vec3::new(2.1, STAGE_Y + 0.36, -8.45),
        Vec3::new(-6.5, 1.4, -4.6),
    );
    let exit = Exit::new(mouth, Vec3::NEG_X, 0.0);
    let mut zone = Zone::new(scene, arrival, exit);
    zone.colliders = colliders;
    zone.baked = baked;
    let print = ctx
        .material(&mut zone.scene, "reel", 1.0)?
        .with_rim(0.0)
        .with_roughness(0.55);
    let fresh = Fresh::load(ctx, &mut zone.scene)?;
    zone.puzzle = Some(puzzle::plan(puzzle::Projector {
        rust,
        brass,
        image,
        lens,
        spot,
        print,
        stuff,
        fresh,
    }));
    zone.bake = BakeSpec::default().with_texels_per_unit(6.5).with_volume(
        Vec3::new(-HW + 0.5, 1.62, Z_STAGE_BACK + 0.6),
        Vec3::new(HW - 0.5, CEIL - 0.5, Z_BOOTH - 0.4),
    );
    zone.bake.probe_spacing = 1.5;
    zone.bake.probe_lit = probe_lit;

    zone.then_gain = 1.9;
    zone.post = look::base()
        .with_exposure(2.6)
        .with_bloom(
            BloomConfig::default()
                .with_threshold(1.0)
                .with_knee(0.6)
                .with_intensity(0.2),
        )
        .with_light_shafts(
            LightShaftConfig::new()
                .with_intensity(0.23)
                .with_density(0.032)
                .with_max_distance(34.0)
                .with_steps(24)
                .with_temporal(true)
                .with_anisotropy(0.36)
                .with_bounds([-HW, 0.0, Z_STAGE_BACK], [HW, CEIL, Z_BACK]),
        );

    let projection = Projection {
        image,
        lens,
        spot,
        spot_intensity: 540.0,
        sun,
        sun_intensity: 1220.0,
        image_glow: 1.9,
        lens_glow: 44.0,
        glows,
    };
    projection.animate(&mut zone.scene, 0.0);
    zone.animate = Some(Box::new(move |scene, t| projection.animate(scene, t)));

    let back_y = RISE;
    zone.shots = vec![
        Shot::new(
            "stalls-wide",
            Vec3::new(-0.45, floor_y(5.6) + 1.66, 5.6),
            Vec3::new(0.5, 3.6, -8.0),
        )
        .with_fov(70.0),
        Shot::new(
            "from-stage",
            Vec3::new(-4.1, STAGE_Y + 1.65, -6.75),
            Vec3::new(1.6, 3.4, 8.0),
        )
        .with_fov(68.0),
        Shot::new(
            "seat-row",
            Vec3::new(0.45, floor_y(2.9) + 1.3, 2.9),
            Vec3::new(-3.6, floor_y(0.6) + 0.5, 0.2),
        )
        .with_fov(50.0),
        Shot::new(
            "proscenium",
            Vec3::new(-3.3, 1.62, -4.4),
            Vec3::new(2.2, 3.6, -9.6),
        )
        .with_fov(68.0),
        Shot::new(
            "sun-shaft",
            Vec3::new(0.35, floor_y(4.3) + 1.64, 4.3),
            Vec3::new(-2.7, 1.9, 0.0),
        )
        .with_fov(66.0),
        Shot::new(
            "exit",
            Vec3::new(-3.9, 1.62, -4.3),
            Vec3::new(-7.3, 1.3, DOOR_Z - 0.1),
        )
        .with_fov(58.0),
        Shot::new(
            "arrival-tube",
            Vec3::new(-2.2, 1.55, -4.6),
            Vec3::new(4.4, 3.3, -8.4),
        )
        .with_fov(60.0),
        // Close-ups for surface detail: along the side wall, down at the stage boards, and
        // across them.
        Shot::new(
            "close-wall",
            Vec3::new(-5.8, 1.62, -3.6),
            Vec3::new(-7.0, 2.0, -1.0),
        ),
        Shot::new(
            "close-floor",
            Vec3::new(-2.6, STAGE_Y + 1.62, -6.6),
            Vec3::new(-1.9, STAGE_Y, -7.7),
        ),
        Shot::new(
            "graze-floor",
            Vec3::new(-3.6, STAGE_Y + 1.62, -6.5),
            Vec3::new(1.5, STAGE_Y, -9.0),
        ),
    ];

    let aisle = |z: f32| Vec3::new(0.0, floor_y(z), z);
    zone.script = vec![
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(-6.8, 1.9, -4.3)),
        Step::Shot("arrival"),
        Step::WalkTo(Vec3::new(-1.6, STAGE_Y, -7.3)),
        Step::WalkTo(Vec3::new(-4.1, STAGE_Y, -6.75)),
        Step::LookAt(Vec3::new(1.6, 3.4, 8.0)),
        Step::Shot("from-stage"),
        Step::WalkTo(Vec3::new(-4.2, 0.0, -4.85)),
        Step::WalkTo(Vec3::new(-3.3, 0.0, -4.4)),
        Step::LookAt(Vec3::new(2.2, 3.6, -9.6)),
        Step::Shot("proscenium"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -4.8)),
        Step::WalkTo(aisle(4.3)),
        Step::LookAt(Vec3::new(-2.7, 1.9, 0.0)),
        Step::Shot("sun-shaft"),
        Step::WalkTo(aisle(5.6)),
        Step::LookAt(Vec3::new(0.5, 3.6, -8.0)),
        Step::Wait(0.4),
        Step::Shot("stalls-wide"),
        Step::WalkTo(aisle(9.3)),
        Step::WalkTo(Vec3::new(-6.2, back_y, 9.2)),
        Step::WalkTo(Vec3::new(-6.2, 0.0, -4.1)),
        Step::WalkTo(Vec3::new(-3.9, 0.0, -4.3)),
        Step::LookAt(Vec3::new(-7.3, 1.3, DOOR_Z - 0.1)),
        Step::Shot("exit"),
        Step::WalkTo(Vec3::new(-5.6, 0.0, -4.7)),
        Step::WalkTo(exit.trigger_center),
    ];
    Ok(zone)
}
