//! The flooded Victorian greenhouse: an iron-and-glass palm house on low brick walls, ankle
//! deep in still water, at golden hour. The coral slide from the observatory comes in through
//! a broken roof panel, winds down a rusted lattice tower and ends in a tiled splash pool; the
//! teal slide to the cinema leaves through the far gable, up a few steps past stepping stones.
//!
//! Local coordinates: the nave runs along `Z` (`+Z` is the near gable, `-Z` the far one with
//! the exit), `X` is across, the floor is `y = 0` and the water stands at [`WATER_Y`]. The sun
//! is low in the west, on the `+X` side.

mod clutter;
mod fittings;
mod flora;
mod frame;
mod geo;
mod glass;
mod home;
mod lens;
mod loose;
mod outside;
mod pond;
mod props;
mod puzzle;
mod shell;
mod slides;
mod vines;
mod water;

pub use lens::away;

use relic::prelude::*;

use crate::assets::detail::Surface;
use crate::assets::{TexKind, register};
use crate::interact::things::Stuff;
use crate::look;
use crate::script::Step;
use crate::shared::Shared;
use crate::zone::{BakeSpec, BuildCtx, BuildResult, Collider, Exit, Pose, Shot, Zone, blank_scene};

use geo::Rng;

/// Half the inner width of the building (across `X`).
const HALF_W: f32 = 8.0;
/// Half the inner length of the building (along `Z`).
const HALF_L: f32 = 15.0;
/// Distance of the two column rows from the centre line.
const COL_X: f32 = 5.0;
/// Spacing of the columns and arch ribs along the nave.
const BAY: f32 = 3.0;
/// Number of bays along the nave.
const BAYS: i32 = 10;
/// Height of the brick dwarf wall.
const WALL_H: f32 = 1.1;
/// Height of the eaves of the side aisles.
const EAVE_Y: f32 = 3.6;
/// Height at which the aisle roofs meet the column rows.
const AISLE_TOP_Y: f32 = 4.85;
/// Height at which the vault springs from the columns.
const SPRING_Y: f32 = 5.2;
/// Radius of the barrel vault over the nave.
const VAULT_R: f32 = 5.0;
/// Height of the still water over the floor.
const WATER_Y: f32 = 0.14;
/// Spacing of the glazing bars.
const PANE: f32 = 0.6;

/// Direction towards the low western sun.
fn sun_direction() -> Vec3 {
    let elevation = 21.0_f32.to_radians();
    let flat = Vec3::new(0.94, 0.0, -0.34).normalize();
    (flat * elevation.cos() + Vec3::Y * elevation.sin()).normalize()
}

/// What the builders of the greenhouse share.
struct Gh<'a, 'b> {
    ctx: &'a mut BuildCtx<'b>,
    scene: Scene,
    colliders: Vec<Collider>,
    probe_lit: Vec<NodeId>,
    rng: Rng,
}

impl Gh<'_, '_> {
    /// A textured material from the greenhouse's asset directory.
    fn material(&mut self, name: &str, tile_m: f32) -> BuildResult<StandardMaterial> {
        self.ctx.material(&mut self.scene, name, tile_m)
    }

    /// [`Self::material`] with surface detail.
    fn material_with(
        &mut self,
        name: &str,
        tile_m: f32,
        surface: Surface,
    ) -> BuildResult<StandardMaterial> {
        self.ctx
            .material_with(&mut self.scene, name, tile_m, surface)
    }

    /// Adds masonry: meshes that receive a lightmap.
    fn add_baked(&mut self, name: &str, meshes: Vec<MeshData>, material: StandardMaterial) {
        for mesh in meshes {
            self.scene
                .add(Mesh::new(Geometry::custom(mesh), material).with_name(name));
        }
    }

    /// Adds lightmapped meshes that sit underwater or inside beds and do not need planar
    /// water reflection passes.
    fn add_baked_unreflected(
        &mut self,
        name: &str,
        meshes: Vec<MeshData>,
        material: StandardMaterial,
    ) {
        for mesh in meshes {
            self.scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_reflect_in_mirrors(false),
            );
        }
    }

    /// Adds detail meshes that are lit by the irradiance volume instead of a lightmap.
    fn add_probe_lit(
        &mut self,
        name: &str,
        meshes: Vec<MeshData>,
        material: StandardMaterial,
        cast_shadow: bool,
    ) {
        for mesh in meshes {
            let node = self.scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(cast_shadow),
            );
            self.probe_lit.push(node);
        }
    }

    /// Adds probe-lit detail meshes omitted from planar water reflections (surface clutter,
    /// tiny bolts, underwater/water-level details).
    fn add_probe_lit_unreflected(
        &mut self,
        name: &str,
        meshes: Vec<MeshData>,
        material: StandardMaterial,
        cast_shadow: bool,
    ) {
        for mesh in meshes {
            let node = self.scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(cast_shadow)
                    .with_reflect_in_mirrors(false),
            );
            self.probe_lit.push(node);
        }
    }

    /// A solid axis-aligned box the player cannot enter.
    fn block(&mut self, min: Vec3, max: Vec3) {
        self.colliders.push(Collider::aabb(min, max));
    }
}

/// Builds the greenhouse.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0xd9c6a0);
    let sun = sun_direction();
    // Sky light through the glass: baked with occlusion, then switched off.
    scene.hemisphere_light = Some(HemisphereLight::new(0x9db8e6, 0x3a3a28, 0.5));
    // The sun stays a runtime light: its shadow map forms the shafts and the dappled floor.
    scene.directional_light = DirectionalLight::new(sun, 7.5)
        .with_color_hex(0xffc086)
        .with_cast_shadow(true)
        .with_shadow_bias(0.002)
        .with_csm(3, 42.0);
    scene.fog = Some(Fog::new(0xc9bfae, 14.0, 520.0));

    let mut gh = Gh {
        ctx,
        scene,
        colliders: Vec::new(),
        probe_lit: Vec::new(),
        rng: Rng::new(1887),
    };

    outside::build(&mut gh, sun)?;
    shell::build(&mut gh)?;
    frame::build(&mut gh)?;
    glass::build(&mut gh)?;
    let slide = slides::build(&mut gh)?;
    water::build(&mut gh)?;
    props::build(&mut gh)?;
    flora::build(&mut gh)?;
    pond::build(&mut gh)?;

    let puzzle_mats = puzzle::Mats {
        rust: gh.material("rust", 1.0)?,
        iron: gh.material("iron", 1.0)?,
        clay: gh.material("terracotta", 0.6)?,
        foam: gh.ctx.texture(&mut gh.scene, "foam.png", TexKind::Color)?,
        stuff: Stuff::new(gh.ctx, &mut gh.scene),
        home: home::Maps {
            ground: (
                gh.ctx
                    .texture(&mut gh.scene, "grass_albedo.jpg", TexKind::Color)?,
                gh.ctx
                    .texture(&mut gh.scene, "grass_roughness.jpg", TexKind::Data)?,
            ),
            hide: {
                let mut shared = |file: &str, kind| -> BuildResult<TextureId> {
                    let map = gh.ctx.assets.texture(file, kind)?;
                    Ok(register(&mut gh.scene, &map))
                };
                (
                    shared("links/first_whale_albedo.jpg", TexKind::Color)?,
                    shared("links/first_skin_height.jpg", TexKind::Data)?,
                )
            },
            weed: {
                let map = (gh.ctx.assets).texture("links/first_kelp.webp", TexKind::Color)?;
                register(&mut gh.scene, &map)
            },
        },
    };

    let Gh {
        scene,
        colliders,
        probe_lit,
        ..
    } = gh;

    let scene = scene.with_wind(
        WindConfig::new()
            .with_strength(0.06)
            .with_gust_speed(1.4)
            .with_gust_frequency(0.35)
            .with_turbulence(0.45),
    );
    let spawn = Pose::facing(Vec3::new(2.2, 0.0, 12.0), Vec3::new(0.0, 0.0, 0.0));
    let exit = Exit::new(slide.exit_mouth, Vec3::NEG_Z, shell::PLATFORM_Y);
    let mut zone = Zone::new(scene, spawn, exit);
    zone.arrival = Pose::new(slide.arrival, 0.0);
    zone.colliders = colliders;

    zone.bake = BakeSpec::default().with_texels_per_unit(18.0).with_volume(
        Vec3::new(-HALF_W + 0.5, 0.35, -HALF_L + 0.5),
        Vec3::new(HALF_W - 0.5, 9.4, HALF_L - 0.5),
    );
    zone.bake.probe_spacing = 1.2;
    zone.bake.probe_lit = probe_lit;

    // Beams only as deep as the house is wide, so the sunlit air outside does not veil the
    // view through the glass. Restrained intensity + sky masking preserves contrast on the
    // sunside foliage and unoccluded sky panes.
    zone.post = look::with_contact_shadows(
        look::base().with_exposure(1.0).with_light_shafts(
            LightShaftConfig::new()
                .with_intensity(0.115)
                .with_density(0.017)
                .with_max_distance(13.0)
                .with_steps(24)
                .with_temporal(true)
                .with_anisotropy(0.66)
                .with_sky_mask(true)
                .with_bounds(
                    [-HALF_W, 0.0, -HALF_L],
                    [HALF_W, SPRING_Y + VAULT_R, HALF_L],
                ),
        ),
    );

    let mouth = slide.exit_mouth;
    zone.shots = vec![
        Shot::new(
            "nave",
            Vec3::new(1.6, 1.7, 13.6),
            Vec3::new(-0.6, 3.4, -6.0),
        )
        .with_fov(72.0),
        Shot::new(
            "arrival-pool",
            Vec3::new(3.9, 1.5, -1.6),
            Vec3::new(-1.6, 2.6, 5.2),
        )
        .with_fov(68.0),
        Shot::new(
            "reflection",
            Vec3::new(-0.6, 0.5, -3.75),
            Vec3::new(0.3, 2.5, 9.0),
        )
        .with_fov(60.0),
        Shot::new(
            "ironwork",
            Vec3::new(-2.6, 1.55, -5.6),
            Vec3::new(-5.6, 2.9, -9.2),
        )
        .with_fov(50.0),
        Shot::new(
            "back",
            Vec3::new(0.0, 1.7, -11.2),
            Vec3::new(-0.9, 3.4, 3.0),
        )
        .with_fov(70.0),
        Shot::new("exit", Vec3::new(2.4, 1.7, -7.4), mouth + Vec3::Y * 0.4).with_fov(58.0),
        Shot::new(
            "sunside",
            Vec3::new(1.9, 1.7, 3.2),
            Vec3::new(8.5, 3.0, -8.0),
        )
        .with_fov(70.0),
        // A close-up for surface detail: along a dwarf wall and its sill.
        Shot::new(
            "close-wall",
            Vec3::new(6.6, 1.6, 2.0),
            Vec3::new(8.0, 0.6, 4.5),
        ),
    ];

    let stones = shell::stepping_stones();
    // Made with the puzzle, once the light is baked, and drawn from here.
    let lens: Shared<Option<lens::Scenery>> = Shared::new(None);
    let plan = puzzle::plan(puzzle_mats, mouth, stones.clone(), lens.clone());
    zone.puzzle = Some(plan);
    zone.revisit = Some(loose::homecoming);

    // Zero-allocation animator: keeps the teal slide bore dry until the sluice lever sends
    // water down the flume, then ramps `NodeMut::set_wetness` from 0.0 to 0.75 over 0.85 s
    // while shimmering the splash froth.
    let mut cached = false;
    let mut film_node: Option<NodeId> = None;
    let mut froth_node: Option<NodeId> = None;
    let mut wet_targets: [Option<NodeId>; 6] = [None; 6];
    let mut wet_start: Option<f32> = None;
    let mut next_drip_step: u32 = 0;
    let mut passing = home::passing();
    let mut last = 0.0_f32;
    zone.animate = Some(Box::new(move |scene: &mut Scene, time: f32| {
        if let Some(lens) = &*lens.borrow() {
            lens.draw(scene);
        }
        if !cached {
            let mut slot = 0;
            for (id, node) in scene.graph().iter() {
                match node.name.as_str() {
                    "flume-film" => film_node = Some(id),
                    "flume-froth" => froth_node = Some(id),
                    "teal-bore" | "teal-tube" if slot < wet_targets.len() => {
                        wet_targets[slot] = Some(id);
                        slot += 1;
                    }
                    _ => {}
                }
            }
            cached = true;
        }
        passing.step(scene, (time - last).clamp(0.0, 0.1));
        last = time;
        // Gentle deterministic condensation drips from the ironwork into the flooded nave.
        let step = (time / 0.65).floor().max(0.0) as u32;
        if step >= next_drip_step {
            next_drip_step = step.saturating_add(1);
            let h1 = (step.wrapping_mul(2_654_435_761) as f32) / (u32::MAX as f32);
            let h2 = (step.wrapping_mul(2_246_822_519).wrapping_add(1_013_904_223) as f32)
                / (u32::MAX as f32);
            let x = -5.5 + h1 * 11.0;
            let z = -11.0 + h2 * 22.0;
            scene.push_water_ripple(WaterRippleImpulse::new([x, z], 0.24, -0.32));
        }
        let running =
            film_node.is_some_and(|id| scene.graph().node(id).is_some_and(|n| n.transform.visible));
        let wetness = if running {
            let t0 = *wet_start.get_or_insert(time);
            ((time - t0) / 0.85).clamp(0.0, 1.0) * 0.75
        } else {
            wet_start = None;
            0.0
        };
        for id in wet_targets.into_iter().flatten() {
            if let Some(mut node) = scene.node_mut_by_id(id) {
                node.set_wetness(wetness);
            }
        }
        if running
            && let Some(froth) = froth_node
            && let Some(mat) = scene.material_mut(froth)
        {
            mat.uv_offset = [0.0, -(time * 0.55).fract()];
        }
    }));
    // Out of the pool and up to the near gable for the long view, back past the slide, then
    // along the stones to the exit.
    let mut script = vec![
        Step::Wait(0.4),
        Step::WalkTo(Vec3::new(1.75, 0.0, 1.9)),
        Step::WalkTo(Vec3::new(1.7, 0.0, 13.4)),
        Step::LookAt(Vec3::new(-0.6, 3.4, -6.0)),
        Step::Shot("nave"),
        Step::WalkTo(Vec3::new(1.9, 0.0, 3.2)),
        Step::LookAt(Vec3::new(8.5, 3.0, -8.0)),
        Step::Shot("sunside"),
        Step::WalkTo(Vec3::new(1.6, 0.0, -3.0)),
        Step::LookAt(Vec3::new(-1.4, 2.4, 5.4)),
        Step::Shot("pool"),
        Step::WalkTo(Vec3::new(0.4, 0.0, -2.9)),
        Step::WalkTo(Vec3::new(0.2, 0.0, -4.4)),
        Step::WalkTo(Vec3::new(1.75, 0.0, -7.7)),
        Step::LookAt(mouth + Vec3::new(0.4, 0.3, 0.0)),
        Step::Shot("exit"),
    ];
    for stone in &stones {
        script.push(Step::WalkTo(*stone));
    }
    script.extend([
        Step::WalkTo(Vec3::new(0.0, 0.0, -11.2)),
        Step::LookAt(Vec3::new(-0.9, 3.4, 3.0)),
        Step::Shot("back"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -12.1)),
        Step::WalkTo(exit.trigger_center),
    ]);
    zone.script = script;
    // The ironwork is white in 1936, in the sun: a softer film keeps its paint.
    zone.film_contrast = 1.18;
    Ok(zone)
}
