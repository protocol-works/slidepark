//! The observatory: a round stone tower room under a riveted slit dome, with a brass refractor
//! on its pier, a curved desk, a stair well and the mouth of the first slide. It is dusk; the
//! rising moon shines through the open slit.
//!
//! The room is built in parts, one submodule each: the [`shell`] (floor, wall, dome, sky), the
//! [`telescope`], the [`desk`] and what stands on it ([`desktop`]), the [`slide`] mouth, and the
//! [`props`] (railings, pipes, litter, signs). [`kit`] holds the modelling helpers they share.

mod desk;
mod desktop;
mod dome;
mod kit;
mod props;
mod shell;
mod slide;
mod telescope;

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::look;
use crate::script::Step;
use crate::zone::{
    Animator, BakeSpec, BakedLights, BuildCtx, BuildResult, Collider, Pose, Shot, Zone, blank_scene,
};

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
/// Elevation of the moon above the horizon, in radians.
const MOON_ELEVATION: f32 = 1.00;

/// The dusk sky colour behind everything.
const NIGHT: u32 = 0x04060b;

/// The horizontal unit vector at `angle` around the room.
fn dir(angle: f32) -> Vec3 {
    Vec3::new(angle.cos(), 0.0, angle.sin())
}

/// The point at `angle` around the room, `radius` from the axis and `y` above the floor.
fn wall_point(angle: f32, radius: f32, y: f32) -> Vec3 {
    dir(angle) * radius + Vec3::Y * y
}

/// The unit vector from the room towards the moon.
fn moon_dir() -> Vec3 {
    (dir(SLIT_ANGLE - 0.06) * MOON_ELEVATION.cos() + Vec3::Y * MOON_ELEVATION.sin()).normalize()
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
        stone: ctx.material(scene, "stone", 3.0)?,
        floor: ctx.material(scene, "floor", 3.5)?,
        dome: ctx.material(scene, "dome", 1.8)?.with_normal_scale(0.8),
        brass: ctx
            .material(scene, "brass", 0.5)?
            .with_metallic(0.92)
            .with_normal_scale(0.5),
        iron: ctx
            .material(scene, "iron", 1.0)?
            .with_metallic(0.1)
            .with_normal_scale(0.45),
        wood: ctx.material(scene, "wood", 1.5)?,
        rust: ctx.material(scene, "rust", 1.0)?,
        steel: ctx
            .material(scene, "rust", 0.7)?
            .with_color_hex(0x6b6f76)
            .with_metallic(0.7)
            .with_roughness(0.75),
    })
}

/// What polished metal sees around the room: the slit's cold sky, the moonlit wall opposite,
/// the lamps over the desk and the glow of the slide, on near black.
fn reflections() -> EnvironmentMap {
    const W: u32 = 96;
    const H: u32 = 48;
    let glow = |d: Vec3, towards: Vec3, tight: f32| d.dot(towards).max(0.0).powf(tight);
    let slit = (dir(SLIT_ANGLE) * 0.45 + Vec3::Y).normalize();
    let wall = (dir(SLIT_ANGLE + TAU / 2.0) + Vec3::Y * 0.1).normalize();
    let lamps = (dir(0.66) - Vec3::Y * 0.12).normalize();
    let tube = (dir(SLIDE_ANGLE) - Vec3::Y * 0.1).normalize();
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for row in 0..H {
        let polar = (row as f32 + 0.5) / H as f32 * TAU / 2.0;
        for column in 0..W {
            let angle = ((column as f32 + 0.5) / W as f32 - 0.5) * TAU;
            let d = dir(angle) * polar.sin() + Vec3::Y * polar.cos();
            let base = if d.y > 0.0 { 0.012 } else { 0.006 };
            let cold = 2.6 * glow(d, slit, 22.0) + 0.5 * glow(d, wall, 14.0);
            let warm = 1.3 * glow(d, lamps, 30.0);
            let teal = 0.5 * glow(d, tube, 40.0);
            pixels.push([
                base + 0.55 * cold + warm + 0.15 * teal,
                base + 0.7 * cold + 0.62 * warm + 0.8 * teal,
                base * 1.4 + cold + 0.28 * warm + 0.7 * teal,
            ]);
        }
    }
    EnvironmentMap::from_rgb_f32(W, H, pixels)
}

/// Builds the observatory.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(NIGHT);
    // Dusk sky through the slit: baked as occluded sky light, then switched off.
    scene.ambient_light = AmbientLight::new(0x5a7fd0, 3.0);
    // The moon stays a runtime light: it casts the shadow map that forms the light shafts.
    scene.directional_light = DirectionalLight::new(moon_dir(), 1.65)
        .with_color_hex(0x9dbcff)
        .with_cast_shadow(true)
        .with_shadow_extent(10.0);
    scene.fog = Some(Fog::new(0x2a3850, 2.0, 120.0));
    // Reflections only: the scene-wide factor stays tiny because it also drives a fill light.
    scene.set_environment(Some(
        EnvironmentConfig::new(reflections())
            .with_intensity(14.0)
            .with_skybox(false),
    ));
    scene.environment_intensity = 0.02;

    let mats = materials(ctx, &mut scene)?;
    let mut set = Set {
        ctx,
        scene,
        colliders: Vec::new(),
        probe_lit: Vec::new(),
        baked: BakedLights::default(),
        animators: Vec::new(),
        mats,
    };

    // The moonlit floor throws cold light back up into the room.
    set.baked.rects.push(RectAreaLight::look_at(
        Vec3::new(1.2, 0.06, -0.1),
        Vec3::new(1.2, 4.0, -0.1),
        0x9db8e8,
        0.9,
        5.0,
        1.4,
    ));

    shell::build(&mut set)?;
    let scope = telescope::build(&mut set);
    let desk = desk::build(&mut set)?;
    let exit = slide::build(&mut set)?;
    props::build(&mut set, &scope)?;

    let Set {
        scene,
        colliders,
        probe_lit,
        baked,
        mut animators,
        ..
    } = set;

    let spawn_at = Vec3::new(-1.25, 0.0, 3.45);
    let spawn = Pose::facing(spawn_at, Vec3::new(0.2, 0.0, 0.0));
    let mut zone = Zone::new(scene, spawn, exit);
    zone.colliders = colliders;
    zone.baked = baked;
    zone.animate = Some(Box::new(move |scene: &mut Scene, time: f32| {
        for animate in &mut animators {
            animate(scene, time);
        }
    }));

    let mouth = zone.exit.mouth;
    zone.shots = vec![
        Shot::new(
            "wide",
            Vec3::new(-1.7, 1.85, 4.2),
            Vec3::new(0.5, 1.75, 0.4),
        )
        .with_fov(84.0),
        Shot::new("telescope", Vec3::new(2.3, 1.2, 2.5), scope.pivot).with_fov(58.0),
        Shot::new("desk", desk.view_from, desk.view_at).with_fov(50.0),
        Shot::new(
            "slide-mouth",
            mouth - dir(SLIDE_ANGLE) * 3.1 + dir(SLIDE_ANGLE + TAU / 4.0) * 1.0 + Vec3::Y * 0.2,
            mouth - Vec3::Y * 0.15,
        )
        .with_fov(56.0),
        Shot::new(
            "dome",
            Vec3::new(1.4, 1.5, 2.8),
            wall_point(SLIT_ANGLE, 2.6, 7.6),
        )
        .with_fov(78.0),
        Shot::new("puddle", Vec3::new(-1.05, 0.2, 0.3), mouth - Vec3::Y * 0.45).with_fov(58.0),
    ];
    zone.post = look::base().with_exposure(1.7).with_light_shafts(
        // Short reach: the moonlit air outside the slit must not add up to a white veil.
        LightShaftConfig::new()
            .with_intensity(0.13)
            .with_density(0.035)
            .with_max_distance(9.5)
            .with_steps(48)
            .with_anisotropy(0.35),
    );
    zone.bake = BakeSpec::default()
        .with_texels_per_unit(20.0)
        .with_volume(Vec3::new(-3.1, 0.3, -3.1), Vec3::new(3.1, 6.2, 3.1));
    zone.bake.probe_lit = probe_lit;

    let before_mouth = mouth - dir(SLIDE_ANGLE) * 2.7;
    zone.script = vec![
        Step::Wait(0.5),
        Step::Shot("start"),
        Step::LookAt(scope.pivot),
        Step::Shot("telescope"),
        Step::WalkTo(Vec3::new(0.9, 0.0, 2.7)),
        Step::WalkTo(desk.stand_at),
        Step::LookAt(desk.view_at),
        Step::Shot("desk"),
        Step::WalkTo(Vec3::new(2.5, 0.0, -1.5)),
        Step::LookAt(scope.eyepiece),
        Step::Wait(0.4),
        Step::LookAt(wall_point(SLIT_ANGLE, 2.2, 7.4)),
        Step::Shot("dome"),
        Step::WalkTo(Vec3::new(0.5, 0.0, -2.8)),
        Step::WalkTo(before_mouth),
        Step::LookAt(mouth - Vec3::Y * 0.2),
        Step::Shot("slide-mouth"),
        Step::WalkTo(zone.exit.trigger_center),
    ];
    Ok(zone)
}
