//! The tram depot: the last building, and the way back up the hill.
//!
//! A long brick car shed at golden hour. The low sun comes down the length of the shed from
//! the open doors, through the broken skylights and the round window, and rakes in through the
//! side windows. The player arrives from the coral slide into a run-out trough at the far end
//! and leaves by boarding the one tram that still has power.
//!
//! Local axes: `+Y` up, the shed runs along `Z` with the big doors at `-Z` and the arrival end
//! at `+Z`; the two tracks are at `x = -3.2` and `x = 3.2`.

mod board;
mod clutter;
mod cracks;
mod floor;
mod furniture;
mod gear;
mod glazing;
mod ground;
mod kit;
mod landing;
mod late;
pub(crate) use late::{CAP_SITS, conductors_cap};
pub(crate) use late::sheet::SKY as SKY_SIGN;
mod nature;
mod props;
mod puzzle;
mod roof;
mod saloon;
mod shell;
mod tram;
mod yard;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::assets::detail::{Grain, Surface};
use crate::interact::things::Stuff;
use crate::look;
use crate::script::Step;
use crate::zone::{BakeSpec, BuildCtx, BuildResult, Exit, Pose, Shot, Zone, blank_scene};

use kit::Stage;

/// Half the inside width of the shed.
const HALF_W: f32 = 7.0;
/// Half its inside length.
const HALF_L: f32 = 20.0;
/// Height of the wall plate, where the trusses sit.
const EAVES: f32 = 8.0;
/// Height of the ridge.
const RIDGE: f32 = 11.2;
/// Thickness of the brick walls.
const WALL_T: f32 = 0.6;
/// Centre lines of the two tracks.
const TRACKS: [f32; 2] = [-3.2, 3.2];
/// Half the track gauge.
const HALF_GAUGE: f32 = 0.7175;
/// Half the width of a doorway, and the height its arch springs from.
const DOOR_HALF: f32 = 1.9;
const DOOR_SPRING: f32 = 4.3;
/// Where the centre of the working tram stands on the east track.
const TRAM_Z: f32 = -12.2;
/// Where the wreck stands on the west track.
const WRECK_Z: f32 = -1.2;
/// The walls: stone grain, and mortar joints a centimetre deep.
const BRICK: Surface = Surface::grain(Grain::Stone, 0.66, 0.3, 0.55).with_relief(0.01);
/// The concrete floor.
const FLOOR: Surface = Surface::grain(Grain::Stone, 0.71, 0.4, 0.6);
/// The yard's setts, whose joints are deep and open.
const SETTS: Surface = Surface::NONE.with_relief(0.025);
/// Boards: fibre along the planks.
const BOARDS: Surface = Surface::grain(Grain::Wood, 0.83, 0.3, 0.5);
/// The painted sides of the car that stays: what rust does to paint, which its sheet is too coarse for.
const SKIN: Surface = Surface::grain(Grain::Stone, 0.37, 0.42, 0.75);

/// Direction towards the sun: low, down the length of the shed, a little from the east.
fn sun_dir() -> Vec3 {
    Vec3::new(0.35, 0.4, -0.85).normalize()
}

/// Every material of the zone.
struct Mats {
    brick: StandardMaterial,
    brickw: StandardMaterial,
    stone: StandardMaterial,
    floor: StandardMaterial,
    rail: StandardMaterial,
    black: StandardMaterial,
    boards: StandardMaterial,
    corrugated: StandardMaterial,
    wood: StandardMaterial,
    wood_dark: StandardMaterial,
    joinery: StandardMaterial,
    door: StandardMaterial,
    rust: StandardMaterial,
    rust_plain: StandardMaterial,
    iron: StandardMaterial,
    wire: StandardMaterial,
    chain: StandardMaterial,
    enamel: StandardMaterial,
    porcelain: StandardMaterial,
    glass: StandardMaterial,
    glassb: StandardMaterial,
    pane: StandardMaterial,
    pane_dim: StandardMaterial,
    pane_dirty: StandardMaterial,
    canvas: StandardMaterial,
    brass: StandardMaterial,
    brass_dull: StandardMaterial,
    bulb: StandardMaterial,
    blind: StandardMaterial,
    livery_wreck: StandardMaterial,
    livery_run: StandardMaterial,
    livery_run_end: StandardMaterial,
    coral: StandardMaterial,
    coral_pale: StandardMaterial,
    water: StandardMaterial,
    plaster: StandardMaterial,
    notices: StandardMaterial,
    paper: StandardMaterial,
    cloth: StandardMaterial,
    drum: StandardMaterial,
    tin: StandardMaterial,
    red: StandardMaterial,
    sign: StandardMaterial,
    waysign: StandardMaterial,
    ivy: StandardMaterial,
    weeds: StandardMaterial,
    shrub: StandardMaterial,
    marks: StandardMaterial,
    leaves: StandardMaterial,
    stain: StandardMaterial,
    setts: StandardMaterial,
    valley: StandardMaterial,
    varnish: StandardMaterial,
    puddles: StandardMaterial,
    deck: StandardMaterial,
    slat: StandardMaterial,
    leather: StandardMaterial,
    globe: StandardMaterial,
    tram_glass: StandardMaterial,
    tram_glass_dead: StandardMaterial,
    gear: StandardMaterial,
}

impl Mats {
    fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let plain = |hex: u32, rough: f32| {
            StandardMaterial::from_hex(hex)
                .with_roughness(rough)
                .with_rim(0.0)
        };
        let glass = ctx.material(scene, "glass", 1.0)?;
        let panes = ctx.material(scene, "panes", 1.0)?.with_rim(0.0);
        let rust = ctx.material(scene, "rust", 1.0)?.with_rim(0.0);
        let iron = ctx.material(scene, "iron", 1.0)?.with_rim(0.0);
        let wood = ctx.material(scene, "wood", 1.5)?.with_rim(0.0);
        // Stone grain over the concrete at a scale unrelated to its texture, so the 8 m repeat
        // does not show up close; light wetness gives damp sheen around the puddles without
        // crushing the dark concrete floor.
        let floor = ctx
            .material_with(scene, "floor", 8.0, FLOOR)?
            .with_wetness(0.24)
            .with_glints(0.22, 112.0)
            .with_hex_tiling(true)
            .with_rim(0.0);
        let valley = ctx.texture(scene, "valley_albedo.png", TexKind::Color)?;
        let shrub = ctx.texture(scene, "shrub_albedo.png", TexKind::Color)?;
        let cutout = |m: StandardMaterial| {
            m.with_alpha_cutoff(0.5)
                .with_alpha_to_coverage(true)
                .with_cutout_mip_coverage(true)
                .with_double_sided(true)
                .with_rim(0.0)
                .with_roughness(0.75)
        };
        Ok(Self {
            brick: ctx.material_with(scene, "brick", 4.0, BRICK)?.with_rim(0.0),
            brickw: ctx
                .material_with(scene, "brickw", 4.0, BRICK)?
                .with_rim(0.0),
            stone: ctx
                .material_with(scene, "floor", 3.0, FLOOR)?
                .with_color_hex(0xb9ad98)
                .with_rim(0.0),
            floor,
            rail: rust
                .with_color_hex(0xbca898)
                .with_metallic(0.9)
                .with_roughness(0.34),
            black: plain(0x050505, 0.95),
            boards: ctx
                .material_with(scene, "boards", 2.0, BOARDS)?
                .with_rim(0.0),
            corrugated: ctx
                .material(scene, "corrugated", 1.0)?
                .with_rim(0.0)
                .with_double_sided(true),
            wood,
            wood_dark: wood.with_color_hex(0xc0b094),
            joinery: wood.with_color_hex(0xa7b79c),
            door: wood.with_color_hex(0x9bb3a2).with_emissive(0.025),
            rust,
            rust_plain: plain(0x4a2f22, 0.85),
            iron,
            wire: plain(0x1c1a18, 0.7),
            chain: plain(0x2a211b, 0.6).with_metallic(0.6),
            enamel: plain(0x3d4a41, 0.45).with_double_sided(true),
            porcelain: plain(0x8a8272, 0.4),
            glass: glass.with_emissive(2.1),
            glassb: ctx.material(scene, "glassb", 1.0)?.with_emissive(1.6),
            pane: panes.with_emissive(2.0),
            pane_dim: panes.with_emissive(0.75),
            pane_dirty: glass
                .with_emissive(0.0)
                .with_color_hex(0x9c9a86)
                .with_blend_mode(BlendMode::Alpha)
                .with_opacity(0.32)
                .with_depth_write(false)
                .with_double_sided(true)
                .with_roughness(0.5),
            canvas: iron
                .with_color_hex(0xb7b0a2)
                .with_roughness(0.95)
                .with_double_sided(true),
            brass: plain(0xc99c46, 0.28).with_metallic(1.0),
            brass_dull: plain(0x5e5136, 0.7).with_metallic(0.6),
            bulb: StandardMaterial::emissive_hex(0xffc37a, 9.0),
            blind: ctx.material(scene, "blind", 1.0)?.with_emissive(3.2),
            // The sheet is a third of a centimetre to the pixel, and one stands before it at arm's length.
            livery_wreck: SKIN.fit_to(
                ctx.material_with(scene, "liverywreck", 1.0, SKIN)?.with_rim(0.0),
                tram::SHEET,
                [0.0, 0.0],
            ),
            livery_run: ctx
                .material(scene, "liveryrun", 1.0)?
                .with_rim(0.0)
                .with_clearcoat(0.25, 0.3),
            livery_run_end: ctx
                .material(scene, "liveryrunend", 1.0)?
                .with_rim(0.0)
                .with_clearcoat(0.25, 0.3),
            // The tube comes in from outside: daylight carried down the plastic makes it glow.
            coral: plain(0xc9765f, 0.32)
                .with_double_sided(true)
                .transparent(0.86)
                .with_emissive(0.07)
                .with_clearcoat(0.4, 0.25),
            coral_pale: plain(0xd69a84, 0.38)
                .with_double_sided(true)
                .transparent(0.8)
                .with_emissive(0.07)
                .with_clearcoat(0.4, 0.3),
            water: plain(0x10160f, 0.42),
            plaster: ctx.material(scene, "plaster", 2.0)?.with_rim(0.0),
            notices: ctx
                .material(scene, "notices", 1.0)?
                .with_rim(0.0)
                .with_color_hex(0xe4dccb)
                .with_roughness(0.85),
            paper: plain(0x8f8468, 0.9),
            cloth: plain(0x2b2c2a, 0.95),
            drum: ctx
                .material(scene, "drum", 1.0)?
                .with_uv_scale(1.0 / 1.82, -1.0 / 0.88)
                .with_rim(0.0),
            tin: rust.with_color_hex(0x9aa39a).with_roughness(0.7),
            red: rust.with_color_hex(0xc2574a).with_roughness(0.8),
            sign: ctx.material(scene, "sign", 1.0)?.with_rim(0.0),
            waysign: ctx
                .material(scene, "waysign", 1.0)?
                .with_rim(0.0)
                .with_color_hex(0xd8d4cc),
            ivy: cutout(ctx.material(scene, "ivy", 1.0)?).with_translucency(0.45, 0xc4dc6a),
            weeds: cutout(ctx.material(scene, "weeds", 1.0)?)
                .with_color_hex(0xc4be9c)
                .with_translucency(0.3, 0xa8b468),
            // The scrub outside is seen against the light: a little of its own picture as glow
            // stands in for the sun coming through the leaves.
            shrub: cutout(ctx.material(scene, "shrub", 1.0)?)
                .with_translucency(0.4, 0xc4dc6a)
                .with_color_hex(0x8a846a)
                .with_emissive_map(shrub)
                .with_emissive(0.22),
            marks: ctx
                .material(scene, "marks", 1.0)?
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false)
                .with_rim(0.0)
                .with_roughness(0.62),
            leaves: ctx
                .material(scene, "leaves", 1.0)?
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false)
                .with_rim(0.0)
                .with_roughness(0.8),
            stain: ctx
                .material(scene, "stain", 1.0)?
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false)
                .with_rim(0.0)
                .with_roughness(1.0),
            setts: ctx
                .material_with(scene, "setts", 3.0, SETTS)?
                .with_rim(0.0)
                .with_color_hex(0x6c675b),
            gear: rust.with_color_hex(0x7d6f66).with_roughness(0.6),
            puddles: ctx
                .material(scene, "puddles", 1.0)?
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false)
                .with_rim(0.0)
                .with_roughness(0.72),
            deck: ctx
                .material_with(scene, "boards", 2.0, BOARDS)?
                .with_rim(0.0)
                .with_color_hex(0x8a796a),
            slat: wood
                .with_uv_scale(1.0, 1.0)
                .with_color_hex(0xd9ae7c)
                .with_clearcoat(0.35, 0.35),
            leather: plain(0x2e1c12, 0.6),
            globe: StandardMaterial::emissive_hex(0xffd6a0, 2.6),
            tram_glass: ctx
                .material(scene, "tramglass", 1.0)?
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false)
                .with_double_sided(true)
                .with_rim(0.0)
                .with_roughness(0.22),
            tram_glass_dead: ctx
                .material(scene, "tramglassw", 1.0)?
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false)
                .with_double_sided(true)
                .with_rim(0.0)
                .with_roughness(0.5),
            // Coach joinery is narrow matchboard: the same timber at a finer scale.
            varnish: ctx
                .material(scene, "wood", 0.55)?
                .with_rim(0.0)
                .with_color_hex(0xb9794c)
                .with_clearcoat(0.45, 0.35),
            valley: StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 1.0)
                .with_albedo_map(valley)
                .with_emissive_map(valley)
                .with_emissive(1.05)
                .with_rim(0.0)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false),
        })
    }
}

/// Builds the depot.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x1a1512);
    let groups = late::Groups::new(&mut scene);
    let sun = sun_dir();
    // The evening sky seen through every opening; balanced studio fill keeps shadows rich
    // without crushing the probe-lit wrecked tram, workbench tools, or enamel signs.
    scene.set_environment(Some(
        EnvironmentConfig::new(EnvironmentMap::sunset_sky(512, 256, sun))
            .with_intensity(0.24)
            .with_background_intensity(0.46),
    ));
    scene.set_studio_fill_intensity(0.46);
    // Sky light through the skylights, windows and doors: baked, then switched off.
    scene.hemisphere_light = Some(HemisphereLight::new(0x9fb4d8, 0x6a5a48, 1.5));
    // The sun stays live for its shadows, highlights and shafts.
    scene.directional_light = DirectionalLight::new(sun, 3.4)
        .with_color_hex(0xffb56a)
        .with_cast_shadow(true)
        .with_csm(2, 44.0)
        .with_shadow_bias(0.0022);
    scene.fog = Some(Fog::new(0xb89670, 10.0, 150.0));

    let mats = Mats::load(ctx, &mut scene)?;
    let mut stage = Stage::new(scene);
    let [floor, rails] = floor::build(&mut stage, &mats);
    let openings = shell::walls(&mut stage, &mats);
    let [panes, bars] = glazing::windows(&mut stage, &mats, &openings);
    let (leaves, solids) = glazing::doors(&mut stage, &mats);
    let mut roof = roof::deck(&mut stage, &mats);
    [roof.steel, roof.hung] = roof::trusses(&mut stage, &mats);
    let mut pale = roof.panes.clone();
    let (bulbs, hung) = roof::overhead(&mut stage, &mats);
    roof.hung.extend(hung);
    props::arrival(&mut stage, &mats);
    landing::build(&mut stage, &mats);
    props::office(&mut stage, &mats);
    let drums = clutter::build(&mut stage, &mats);

    // The two cars. The wreck has settled on one side.
    let wreck_at = Mat4::from_rotation_translation(
        Quat::from_rotation_z(0.022) * Quat::from_rotation_y(0.006),
        Vec3::new(TRACKS[0], 0.0, WRECK_Z),
    );
    let tram_origin = Vec3::new(TRACKS[1], 0.012, TRAM_Z);
    let running = tram::build(
        &mut stage,
        &mats,
        &[
            tram::Car {
                at: wreck_at,
                wreck: true,
                seed: 7,
            },
            tram::Car {
                at: Mat4::from_translation(tram_origin),
                wreck: false,
                seed: 19,
            },
        ],
    );
    let car_solids = saloon::boardable(tram_origin);
    // The wreck is not for boarding: one solid body down to the rails.
    for (from, to) in late::wreck_solids() {
        stage.solid(from, to);
    }
    nature::growth(&mut stage, &mats, &openings);
    ground::marks(&mut stage, &mats);
    let [valley, scrub, yard] = yard::build(&mut stage, &mats);
    let land = [&valley, &scrub, &yard].map(|part| part.clone()).concat();
    pale.extend(scrub);

    let Stage {
        scene,
        colliders,
        probe_lit,
        overgrowth,
    } = stage;

    // Arrival: beside the trough, looking down the shed at the doors.
    let arrival = Pose::facing(Vec3::new(-0.3, 0.0, 10.9), Vec3::new(0.2, 0.0, -20.0));
    // The exit is the rear platform of the working tram: step up through the doorway on the
    // aisle side, and the ride begins looking forward through the saloon.
    let platform_z = TRAM_Z + (tram::DOORWAY.0 + tram::DOORWAY.1) * 0.5;
    let floor_y = tram::FLOOR + 0.012;
    let mouth = Vec3::new(TRACKS[1], floor_y + 1.56, TRAM_Z + tram::BULKHEAD - 0.5);
    let mut exit = Exit::new(mouth, Vec3::NEG_Z, floor_y);
    exit.trigger_center = Vec3::new(TRACKS[1] - 0.3, floor_y + 0.6, platform_z);
    exit.trigger_half = Vec3::new(0.5, 0.75, 0.42);
    exit.interact_radius = 1.7;

    let mut zone = Zone::new(scene, arrival, exit);
    zone.colliders = colliders;
    let stuff = Stuff::new(ctx, &mut zone.scene);
    let print = ctx.material(&mut zone.scene, "switchboard", 1.0)?;
    let plan = puzzle::plan(puzzle::Power {
        iron: mats.iron,
        porcelain: mats.porcelain,
        print: print.with_rim(0.0).with_roughness(0.5),
        lamps: running.lamps.clone(),
        stuff,
        overgrowth,
        as_new: puzzle::AsNew {
            painted: vec![
                (mats.floor, 0x9c968a, 0.75),
                (mats.corrugated, 0xb4bab2, 0.6),
                (mats.rust, 0x55685c, 0.5),
                (mats.plaster, 0xdcd2ba, 0.8),
                (mats.livery_wreck, 0x6f9a86, 0.35),
            ],
            cleaned: vec![
                (mats.brick, 1.5),
                (mats.brickw, 1.5),
                (mats.boards, 1.5),
                (mats.setts, 1.4),
                (mats.door, 1.5),
                (mats.joinery, 1.4),
            ],
            // The puddles stay: that roof always leaked.
            gone: vec![mats.marks, mats.leaves, mats.stain, mats.weeds],
        },
    });
    let then = late::Today {
        car: running.parts,
        lid: running.lid,
        car_solids,
        drums,
        wreck: wreck_at,
        panes,
        windows: openings.windows.clone(),
        built: late::Built {
            groups,
            brick: openings.brick,
            roof,
            floor,
            rails,
            bars,
            windows: openings.windows,
        },
        leaves,
        valley,
        land,
        pale,
        yard,
        solids,
    };
    late::join(ctx, &mut zone, &mats, plan, then, &bulbs)?;
    zone.then_gain = 2.2;

    // Baked-only light: the tram's saloon lamps, its headlamps, and the foreman's desk lamp.
    for k in 0..7 {
        let z = TRAM_Z - 4.5 + k as f32 * 1.5;
        zone.baked.points.push(PointLight::new(
            Vec3::new(TRACKS[1], 2.5, z),
            0xffb866,
            2.6,
            6.0,
        ));
    }
    // And the lamp under each platform roof.
    for end in [-1.0_f32, 1.0] {
        zone.baked.points.push(PointLight::new(
            Vec3::new(TRACKS[1], 2.45, TRAM_Z + end * (tram::BULKHEAD + 0.6)),
            0xffb866,
            2.2,
            4.5,
        ));
    }
    for end in [-1.0_f32, 1.0] {
        let lamp = Vec3::new(TRACKS[1], 1.2, TRAM_Z + end * (tram::HALF_LEN + 0.25));
        zone.baked.spots.push(SpotLight::look_at(
            lamp,
            lamp + Vec3::new(0.0, -0.35, end),
            0xffd9a0,
            5.0,
            16.0,
            0.6,
        ));
    }
    // The evening sun through the two doorways. The real sun is screened off there (see
    // `yard::build`), so its pools on the floor are baked from a lamp far out along each ray.
    for track in TRACKS {
        let sill = Vec3::new(track, 2.6, -HALF_L - WALL_T * 0.5);
        const REACH: f32 = 23.0;
        zone.baked.spots.push(SpotLight::look_at(
            sill + sun * REACH,
            sill - sun * 6.0,
            0xffb56a,
            3.4 * (REACH + 5.0) * (REACH + 5.0),
            90.0,
            0.3,
        ));
    }
    zone.baked
        .points
        .push(PointLight::new(clutter::WORK_LAMP, 0xffb060, 5.0, 8.0));
    // The lamp over the trough: the one lit thing at the far end of the shed.
    zone.baked.points.push(PointLight::new(
        landing::LAMP - Vec3::Y * 0.15,
        0xffb066,
        15.0,
        13.0,
    ));
    zone.baked.points.push(PointLight::new(
        props::DESK_LAMP - Vec3::Y * 0.16,
        0xffa24a,
        9.0,
        9.0,
    ));

    zone.post = look::with_wet_reflections(
        look::base()
            .with_exposure(1.34)
            .with_light_shafts(
                LightShaftConfig::new()
                    .with_intensity(0.34)
                    .with_density(0.017)
                    .with_max_distance(26.0)
                    .with_steps(24)
                    .with_temporal(true)
                    .with_anisotropy(0.52)
                    .with_sky_mask(true)
                    .with_bounds([-HALF_W, -0.5, -HALF_L], [HALF_W, RIDGE, HALF_L]),
            )
            .with_bloom(
                BloomConfig::default()
                    .with_threshold(1.0)
                    .with_knee(0.6)
                    .with_intensity(0.22),
            ),
        0.35,
    );
    zone.bake = BakeSpec::default().with_texels_per_unit(9.0).with_volume(
        Vec3::new(-HALF_W + 0.4, 0.3, -HALF_L + 0.4),
        Vec3::new(HALF_W - 0.4, EAVES + 2.4, HALF_L - 0.4),
    );
    zone.bake.probe_spacing = 1.3;
    zone.bake.probe_lit = probe_lit;

    let wreck_mid = Vec3::new(TRACKS[0], 1.9, WRECK_Z);
    let tram_rear = Vec3::new(TRACKS[1], 2.0, TRAM_Z + tram::HALF_LEN);
    zone.shots = vec![
        // From inside the foreman's office, out through its doorway into the shed.
        Shot::new(
            "office-door",
            Vec3::new(5.9, 1.6, 15.6),
            Vec3::new(4.7, 1.2, 10.0),
        )
        .with_fov(68.0),
        // Its desk, with the fuse on it, and all of it from outside.
        Shot::new(
            "office-desk",
            Vec3::new(5.45, 1.62, 15.7),
            Vec3::new(6.2, 0.83, 16.0),
        ),
        Shot::new(
            "office",
            Vec3::new(1.6, 1.62, 10.4),
            Vec3::new(5.4, 1.3, 14.6),
        )
        .with_fov(68.0),
        Shot::new(
            "shed",
            Vec3::new(0.1, 1.7, 11.0),
            Vec3::new(-0.6, 3.4, -20.0),
        )
        .with_fov(68.0),
        Shot::new(
            "wreck",
            Vec3::new(0.6, 1.25, 7.4),
            wreck_mid + Vec3::new(0.0, 0.2, 1.5),
        )
        .with_fov(54.0),
        Shot::new(
            "back",
            Vec3::new(-0.2, 1.7, -17.2),
            Vec3::new(-1.2, 3.2, 20.0),
        )
        .with_fov(62.0),
        Shot::new(
            "doors",
            Vec3::new(-2.4, 1.62, -11.8),
            Vec3::new(-3.4, 2.6, -30.0),
        )
        .with_fov(58.0),
        Shot::new(
            "puddle",
            Vec3::new(-0.2, 0.28, 9.6),
            Vec3::new(-1.2, 1.5, -4.0),
        )
        .with_fov(50.0),
        Shot::new(
            "tram",
            Vec3::new(-0.4, 1.6, -3.2),
            tram_rear + Vec3::new(0.0, 0.0, -2.0),
        )
        .with_fov(58.0),
        Shot::new(
            "slide",
            Vec3::new(-2.2, 1.55, 9.4),
            Vec3::new(-0.5, 3.3, 17.5),
        )
        .with_fov(64.0),
        // Close-ups for surface detail: along the side wall, down at the floor, and across it.
        Shot::new(
            "close-wall",
            Vec3::new(5.0, 1.62, 3.0),
            Vec3::new(7.0, 1.4, 6.0),
        ),
        Shot::new(
            "close-floor",
            Vec3::new(1.2, 1.62, 4.0),
            Vec3::new(1.8, 0.0, 2.8),
        ),
        Shot::new(
            "graze-floor",
            Vec3::new(0.0, 1.62, 6.0),
            Vec3::new(0.3, 0.0, 0.0),
        ),
    ];

    let step_foot = Vec3::new(TRACKS[1] - tram::HALF_WID - 0.9, 0.0, platform_z);
    zone.script = vec![
        Step::Wait(0.6),
        Step::LookAt(Vec3::new(-0.8, 3.0, -20.0)),
        Step::Shot("arrival"),
        Step::WalkTo(Vec3::new(0.8, 0.0, 8.6)),
        Step::LookAt(wreck_mid + Vec3::new(0.0, 0.3, 1.0)),
        Step::Shot("wreck"),
        Step::WalkTo(Vec3::new(1.2, 0.0, -3.0)),
        Step::LookAt(Vec3::new(3.0, 1.6, -7.2)),
        Step::Shot("headlamp"),
        Step::WalkTo(Vec3::new(-0.6, 0.0, -6.4)),
        Step::LookAt(tram_rear + Vec3::new(0.0, 0.2, -2.0)),
        Step::Shot("tram"),
        Step::WalkTo(Vec3::new(-2.4, 0.0, -11.8)),
        Step::LookAt(Vec3::new(-3.4, 2.6, -30.0)),
        Step::Shot("doors"),
        Step::WalkTo(Vec3::new(-0.2, 0.0, -17.2)),
        Step::LookAt(Vec3::new(-1.2, 3.2, 20.0)),
        Step::Shot("back"),
        Step::WalkTo(Vec3::new(0.9, 0.0, platform_z + 0.6)),
        Step::WalkTo(step_foot),
        Step::LookAt(Vec3::new(TRACKS[1] + 0.5, 1.7, platform_z - 2.6)),
        Step::Shot("boarding"),
        Step::WalkTo(exit.trigger_center),
    ];
    Ok(zone)
}
