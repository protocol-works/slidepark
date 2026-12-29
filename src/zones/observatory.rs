//! The observatory: a round stone tower room under a riveted slit dome, with a brass refractor
//! on its pier, a curved desk, a stair well and the mouth of the first slide. It is golden hour:
//! the setting sun shines in through the open slit.
//!
//! The room is built in parts, one submodule each: the [`shell`] (floor, wall, dome, sky), the
//! [`telescope`], the [`desk`] and what stands on it ([`desktop`]), the [`slide`] mouth, and the
//! [`props`] (railings, pipes, litter, signs). [`kit`] holds the modelling helpers they share.

mod desk;
mod desktop;
mod dome;
mod growth;
mod kit;
mod props;
mod puzzle;
mod shell;
mod sky;

mod slide;
mod telescope;

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::assets::detail::{Grain, Surface};
use crate::interact::things::Stuff;
use crate::look;
use crate::script::Step;
use crate::zone::{
    Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, Collider, Pose, Shot, Zone, blank_scene,
};
use crate::zones::last_door::Shut;

pub use puzzle::{SKY_BALL, WAY_BACK};

use kit::Batch;

/// Inner radius of the round room, in metres.
const ROOM_RADIUS: f32 = 5.0;
/// Height of the coursed stone wall, up to the underside of its cornice.
const WALL_TOP: f32 = 3.0;
/// Height of the top of the cornice, where the dome's ring girder sits.
const CORNICE_TOP: f32 = 3.34;
/// Height of the dome's equator (the centre of its sphere).
const DOME_BASE: f32 = 3.6;
/// Radius of the dome's inner skin.
const DOME_RADIUS: f32 = 5.12;
/// Columns the wall and dome are divided into around the room.
const AROUND: u32 = 96;
/// Angle around the room where the slide leaves through the wall (on a wall column edge).
const SLIDE_ANGLE: f32 = 54.0 / AROUND as f32 * TAU;
/// Angle around the room of the middle of the dome slit (in the middle of a dome column).
const SLIT_ANGLE: f32 = 47.5 / AROUND as f32 * TAU;
/// Width of the slit in metres; its sides are parallel.
const SLIT_WIDTH: f32 = 1.5;
/// Height of the slide mouth's centre above the floor.
const MOUTH_HEIGHT: f32 = 1.25;
/// Elevation of the sun above the horizon, in radians.
const SUN_ELEVATION: f32 = 0.5;

/// Where the player's eye is when the game starts.
const SPAWN_EYE: Vec3 = Vec3::new(2.6, 1.62, -3.6);
/// And what it looks at, on the floor.
const SPAWN_LOOK: Vec3 = Vec3::new(1.04, 0.0, 0.08);
/// The dusk sky colour behind everything.
const NIGHT: u32 = 0x04060b;

/// The horizontal unit vector at `angle` around the room.
fn dir(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0.0, angle.sin())
}

/// The wall's surface detail: stone grain, and joints a centimetre deep.
pub(crate) const ASHLAR: Surface =
    Surface::grain(Grain::Stone, 0.73, 0.35, 0.55).with_relief(0.012);
/// The floor's: stone grain, and joints recessed by most of a centimetre.
pub(crate) const FLAGS: Surface = Surface::grain(Grain::Stone, 0.61, 0.4, 0.6).with_relief(0.008);
/// The wet patches': the floor's grain and joints, with slightly softened bumps so the transition
/// from dry flagstones to damp puddles reads seamlessly without a rectangular border.
pub(crate) const WET_FLAGS: Surface =
    Surface::grain(Grain::Stone, 0.61, 0.4, 0.45).with_relief(0.008);

/// The point at `angle` around the room, `radius` from the axis and `y` above the floor.
fn wall_point(angle: f32, radius: f32, y: f32) -> Vec3 {
    dir(angle) * radius + Vec3::Y * y
}

/// The unit vector from the room towards the sun, which stands square in the slit.
fn sun_dir() -> Vec3 {
    (dir(SLIT_ANGLE) * SUN_ELEVATION.cos() + Vec3::Y * SUN_ELEVATION.sin()).normalize()
}

/// The materials the parts share. Texture sets live in `assets/observatory/`.
#[derive(Clone, Copy)]
struct Mats {
    /// Coursed ashlar of the wall.
    stone: StandardMaterial,
    /// Flagstones.
    floor: StandardMaterial,
    /// Flaking painted plate of the dome.
    dome: StandardMaterial,
    /// Tarnished brass.
    brass: StandardMaterial,
    /// Cast iron under chipped enamel.
    iron: StandardMaterial,
    /// Old oak.
    wood: StandardMaterial,
    /// Rusted steel.
    rust: StandardMaterial,
    /// Bare dark steel (rods, bolts, wire).
    steel: StandardMaterial,
    /// The atlas of loose sheets: charts, notes, drawings (see [`desk::sheet`]).
    paper: StandardMaterial,
    /// The atlas of book spines, page edges and boards.
    books: StandardMaterial,
}

/// Everything the part builders add to.
struct Set<'a, 'b> {
    ctx: &'a mut BuildCtx<'b>,
    scene: Scene,
    colliders: Vec<Collider>,
    probe_lit: Vec<NodeId>,
    baked: BakedLights,
    /// Per-frame hooks; all of them run each frame.
    animators: Vec<Animator>,
    mats: Mats,
}

impl Set<'_, '_> {
    /// Adds a merged batch as lightmapped, shadow-casting meshes.
    fn solid(&mut self, batch: Batch, material: StandardMaterial, name: &str) -> Vec<NodeId> {
        batch.spawn(&mut self.scene, material, name, true)
    }

    /// Adds a merged batch lit by the irradiance volume (small, thin or detailed parts).
    fn detail(&mut self, batch: Batch, material: StandardMaterial, name: &str) -> Vec<NodeId> {
        let nodes = batch.spawn(&mut self.scene, material, name, true);
        self.probe_lit.extend(&nodes);
        nodes
    }

    /// Adds a merged batch that neither casts shadows nor takes a lightmap (decals, glows).
    fn overlay(&mut self, batch: Batch, material: StandardMaterial, name: &str) -> Vec<NodeId> {
        let nodes = batch.spawn(&mut self.scene, material, name, false);
        self.probe_lit.extend(&nodes);
        nodes
    }
}

fn materials(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Mats> {
    let sheets = ctx.texture(scene, "sheets.jpg", TexKind::Color)?;
    let books = ctx.texture(scene, "books.jpg", TexKind::Color)?;
    Ok(Mats {
        paper: StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.9)
            .with_albedo_map(sheets),
        books: StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.72)
            .with_albedo_map(books),
        stone: ASHLAR.refit(
            ctx.material_with(scene, "ashlar", 1.0, ASHLAR)?
                // One repeat is an eighth of the way round and the wall's full height.
                .with_uv_scale(8.0 / (TAU * ROOM_RADIUS), 1.0 / 3.2)
                .with_color_hex(0xfff0dc),
        ),
        floor: ctx
            .material_with(scene, "flags", 10.4, FLAGS)?
            .with_color_hex(0xfff0de)
            .with_wetness(0.18),
        dome: ctx
            .material(scene, "dome", 1.8)?
            .with_metallic(0.28)
            .with_roughness(0.78)
            .with_normal_scale(0.65),
        brass: ctx
            .material(scene, "brass", 0.5)?
            .with_metallic(0.88)
            .with_roughness(0.42)
            .with_normal_scale(0.32),
        iron: ctx
            .material(scene, "iron", 1.0)?
            .with_color_hex(0xb8bec4)
            .with_metallic(0.58)
            .with_roughness(0.52)
            .with_normal_scale(0.38)
            .with_clearcoat(0.22, 0.36),
        wood: ctx
            .material(scene, "wood", 1.5)?
            .with_normal_scale(0.32)
            .with_roughness(0.72)
            .with_clearcoat(0.25, 0.38),
        rust: ctx.material(scene, "rust", 1.0)?.with_normal_scale(0.75),
        steel: ctx
            .material(scene, "rust", 0.7)?
            .with_color_hex(0x787e86)
            .with_metallic(0.78)
            .with_roughness(0.58),
    })
}

/// What polished metal sees around the room: the sunset in the slit, the sunlit wall opposite,
/// the lamps over the desk and the glow of the slide, on a dim blue room.
fn reflections() -> EnvironmentMap {
    const W: u32 = 96;
    const H: u32 = 48;
    let glow = |d: Vec3, towards: Vec3, tight: f32| d.dot(towards).max(0.0).powf(tight);
    let slit = sun_dir();
    let wall = (dir(SLIT_ANGLE + TAU / 2.0) + Vec3::Y * 0.1).normalize();
    let lamps = (dir(0.66) - Vec3::Y * 0.12).normalize();
    let tube = (dir(SLIDE_ANGLE) - Vec3::Y * 0.1).normalize();
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for row in 0..H {
        let polar = (row as f32 + 0.5) / H as f32 * TAU / 2.0;
        for column in 0..W {
            let angle = ((column as f32 + 0.5) / W as f32 - 0.5) * TAU;
            let d = dir(angle) * polar.sin() + Vec3::Y * polar.cos();
            let base = if d.y > 0.0 { 0.03 } else { 0.012 };
            let sun = 3.0 * glow(d, slit, 22.0) + 0.9 * glow(d, wall, 10.0);
            let warm = 1.3 * glow(d, lamps, 30.0);
            let teal = 0.5 * glow(d, tube, 40.0);
            pixels.push([
                base + sun + warm + 0.15 * teal,
                base * 1.2 + 0.62 * sun + 0.62 * warm + 0.8 * teal,
                base * 1.8 + 0.3 * sun + 0.28 * warm + 0.7 * teal,
            ]);
        }
    }
    EnvironmentMap::from_rgb_f32(W, H, pixels)
}

/// Where the player stands when the game starts, and which way they look: the first picture there is.
pub(super) fn first_look() -> Pose {
    Pose::facing(SPAWN_EYE.with_y(0.0), SPAWN_LOOK)
}

/// Builds the observatory.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(NIGHT);
    // Blue sky light through the slit fills the shadows: baked as occluded sky light.
    scene.ambient_light = AmbientLight::new(0xb4bcd2, 2.2);
    // The sun stays a runtime light (shadow map, highlights); the bake adds its bounce.
    scene.directional_light = DirectionalLight::new(sun_dir(), 7.5)
        .with_color_hex(0xffa85a)
        .with_cast_shadow(true)
        .with_shadow_extent(10.0);
    // No distance fog: it would veil the additive beam and the sky backdrop evenly.
    scene.fog = None;
    // Reflections only: the scene-wide factor stays tiny because it also drives a fill light.
    scene.set_environment(Some(
        EnvironmentConfig::new(reflections())
            .with_intensity(14.0)
            .with_skybox(false),
    ));
    scene.environment_intensity = 0.02;

    let mats = materials(ctx, &mut scene)?;
    let stuff = Stuff::new(ctx, &mut scene);
    let grime = ctx.material(&mut scene, "plastic", 1.6)?;
    let way_back = Shut::new(ctx, &mut scene)?;
    let mut set = Set {
        ctx,
        scene,
        colliders: Vec::new(),
        probe_lit: Vec::new(),
        baked: BakedLights::default(),
        animators: Vec::new(),
        mats,
    };

    shell::build(&mut set)?;
    let scope = telescope::build(&mut set);
    let desk = desk::build(&mut set)?;
    let exit = slide::build(&mut set)?;
    props::build(&mut set, &scope)?;
    growth::build(&mut set)?;

    // Fill the bake cannot find on its own: the sky seen through the slit, and the second and
    // later bounces off the sunlit wall and floor.
    set.baked.rects.push(RectAreaLight::look_at(
        -dir(SLIT_ANGLE) * 4.7 + Vec3::Y * 1.6,
        Vec3::Y * 1.4,
        0xffa860,
        5.0,
        1.3,
        2.8,
    ));

    // The floor and wall where the beam lands throw warm light back up into the dome and onto
    // the telescope: the bake's own bounce, helped along.
    set.baked.rects.push(RectAreaLight::look_at(
        -dir(SLIT_ANGLE) * 3.6 + Vec3::Y * 0.12,
        Vec3::new(-0.5, 6.0, 0.0),
        0xffa050,
        3.0,
        1.2,
        2.4,
    ));
    // Its highlights on the brass and the iron (baked light has none).
    set.scene.add_point_light(PointLight::new(
        -dir(SLIT_ANGLE) * 3.4 + Vec3::new(0.0, 1.3, -1.2),
        0xffa860,
        1.6,
        7.0,
    ));
    // What the desk lamps throw under the desk off the floor.
    set.baked.points.push(PointLight::new(
        desk.stand_at.with_y(0.25),
        0xffb070,
        0.35,
        2.5,
    ));
    // Sky light falling through the slit onto the wall and floor below it, by the slide.
    set.baked.rects.push(RectAreaLight::look_at(
        dir(SLIT_ANGLE) * 3.4 + Vec3::Y * 4.6,
        dir(SLIDE_ANGLE) * 3.6,
        0xd8c8c0,
        3.5,
        1.2,
        2.4,
    ));

    // Only the goggles show it.
    let signs = set
        .ctx
        .texture(&mut set.scene, "paint_new.png", TexKind::Color)?;
    let Set {
        scene,
        colliders,
        probe_lit,
        baked,
        mut animators,
        ..
    } = set;

    // The first frame of the game: the desk and its lamps on the left, the telescope in the
    // sunbeam, the slit and the low sun on the right.
    let spawn_at = SPAWN_EYE.with_y(0.0);
    let spawn_look = SPAWN_LOOK;
    let spawn = first_look();
    let mut zone = Zone::new(scene, spawn, exit);
    zone.colliders = colliders;
    zone.baked = baked;
    zone.puzzle = Some(puzzle::plan(
        mats,
        scope.pivot,
        spawn,
        spawn_look,
        puzzle::Extras {
            stuff,
            desk: desk.clear,
            signs,
            grime,
            way_back,
        },
    ));
    zone.revisit = Some(puzzle::second_lap);
    zone.animate = Some(Box::new(move |scene: &mut Scene, time: f32| {
        for animate in &mut animators {
            animate(scene, time);
        }
    }));

    let mouth = exit.mouth;
    let eye = Vec3::Y * 1.62;
    let side_on = Vec3::new(-1.3, 0.0, -3.4);
    let scope_view = scope.pivot + Vec3::new(1.2, 0.0, 0.6);
    let by_desk = Vec3::new(1.9, 0.0, 1.9);
    let dome_view = Vec3::new(-2.0, 3.2, -0.5);
    let before_mouth =
        mouth.with_y(0.0) - dir(SLIDE_ANGLE) * 2.9 + dir(SLIDE_ANGLE + TAU / 4.0) * 0.9;
    let mouth_view = mouth + dir(SLIDE_ANGLE) * 1.5 - Vec3::Y * 0.3;
    zone.shots = vec![
        Shot::new("wide", spawn_at + eye, spawn_look + eye).with_fov(62.0),
        Shot::new("telescope", side_on + eye, scope_view).with_fov(62.0),
        Shot::new("desk", desk.view_from, desk.view_at).with_fov(50.0),
        Shot::new("room", by_desk + eye, dome_view).with_fov(62.0),
        Shot::new("slide-mouth", before_mouth + eye, mouth_view).with_fov(62.0),
        Shot::new("puddle", Vec3::new(-1.05, 0.2, 0.3), mouth - Vec3::Y * 0.45).with_fov(58.0),
        // Close-ups for surface detail: along the ashlar at a grazing angle, down at the flags
        // where they meet the wet patch, and across the floor.
        Shot::new(
            "close-wall",
            Vec3::new(2.93, 1.62, -2.73),
            Vec3::new(4.78, 1.2, -1.48),
        ),
        Shot::new(
            "close-floor",
            Vec3::new(3.2, 1.62, -0.4),
            Vec3::new(2.4, 0.0, -1.5),
        ),
        Shot::new(
            "graze-floor",
            Vec3::new(3.4, 1.62, 1.2),
            Vec3::new(-1.0, 0.0, -2.4),
        ),
    ];
    zone.post = look::with_wet_reflections(
        look::base().with_exposure(1.45).with_bloom(
            // The sun in the slit flares; nothing else in the room is that bright.
            BloomConfig::default()
                .with_threshold(1.6)
                .with_knee(0.6)
                .with_intensity(0.55),
        ),
        0.35,
    );
    zone.bake = BakeSpec::default()
        .with_texels_per_unit(20.0)
        .with_volume(Vec3::new(-3.1, 0.3, -3.1), Vec3::new(3.1, 6.2, 3.1));
    zone.bake.probe_lit = probe_lit;

    zone.script = vec![
        Step::Wait(0.5),
        Step::Shot("start"),
        Step::WalkTo(side_on),
        Step::LookAt(scope_view),
        Step::Shot("telescope"),
        Step::WalkTo(Vec3::new(2.4, 0.0, -1.9)),
        Step::WalkTo(desk.stand_at),
        Step::LookAt(desk.view_at),
        Step::Shot("desk"),
        Step::WalkTo(by_desk),
        Step::LookAt(scope.eyepiece),
        Step::Wait(0.2),
        Step::LookAt(dome_view),
        Step::Shot("room"),
        Step::WalkTo(Vec3::new(2.2, 0.0, -1.4)),
        Step::WalkTo(before_mouth),
        Step::LookAt(mouth_view),
        Step::Shot("slide-mouth"),
        Step::WalkTo(exit.trigger_center),
    ];
    Ok(zone)
}
