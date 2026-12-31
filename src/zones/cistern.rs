//! The Cistern: the park's reservoir, a hundred years older than the park. Brick piers and groin
//! vaults go on past the railings until the dark takes them, and the water lies on the ceiling,
//! with the rowing boats floating on it, their keels to the sky. What the player lets go of
//! falls up. Only the player stands the usual way round.

mod beam;
mod boat;
mod ferry;
mod fittings;
mod foam;
mod fx;
mod gate;
mod geo;
mod glass;
mod hall;
mod knock;
mod lantern;
mod life;
mod liquid;
mod loose;
mod mouths;
mod pail;
mod penstock;
mod play;
mod puzzle;
mod rust;
mod signs;
mod splash;
mod streams;
mod swell;
#[cfg(test)]
mod tests;
mod then;
mod toll;
mod valves;
mod water;
mod wet;
mod winch;

use relic::prelude::*;

use crate::assets::detail::{Grain, Surface};
use crate::interact::kit;
use crate::interact::things::Stuff;
use crate::look;
use crate::zone::{
    BakeSpec, BakedLights, BuildCtx, BuildResult, Collider, Shot, Zone, blank_scene,
};

/// Distance between the piers, their width, and the clear span of the arches between them.
const PITCH: f32 = 4.5;
const PIER: f32 = 0.9;
const SPAN: f32 = PITCH - PIER;
/// Where the arches spring: 43 courses of brick up.
const SPRING: f32 = 3.628_125;
/// One repeat of the brickwork: twelve stretchers by thirty-two courses.
const BOND: Vec2 = Vec2::new(2.7, 2.4);
/// How far the ribs stand out of the vault.
const RIB: f32 = 0.12;
/// The lines of piers round the platform.
const WEST: f32 = -1.5 * PITCH;
const EAST: f32 = 1.5 * PITCH;
const SOUTH: f32 = 2.5 * PITCH;
const NORTH: f32 = -2.5 * PITCH;
/// The floor beyond the railings.
const PIT: f32 = -1.5;
/// Where the far bays end, past the fog.
const BEYOND_X: f32 = EAST + 8.0 * PITCH;
const BEYOND_Z: f32 = NORTH - 8.0 * PITCH;
/// The water's surface at rest, and let down. The second stays over the eyes of a player who
/// jumps.
const HIGH: f32 = 5.06;
const LOW: f32 = 2.78;
/// The notice about the boats, the first thing on the left.
const NOTICE: Vec3 = Vec3::new(-1.794, 1.62, 6.75);
/// The pin of the boatman's bell, on the pier across the nave from the outlet.
const BELL: Vec3 = Vec3::new(1.488, 2.92, -2.25);
/// The piers the streams run up beside, where the brick is green.
const GREEN: [Vec2; 3] = [
    Vec2::new(0.5 * PITCH, SOUTH - PITCH),
    Vec2::new(-0.5 * PITCH, SOUTH - 3.0 * PITCH),
    Vec2::new(-0.5 * PITCH, SOUTH - 2.0 * PITCH),
];
/// The light loose water catches.
const SPRAY: [f32; 3] = [0.42, 0.56, 0.58];
/// Seconds the water takes to come down.
const DESCENT: f32 = 9.0;
/// What the far end of everything looks like.
const DARK: u32 = 0x1b2829;

/// The materials most of the set is made of.
#[derive(Clone, Copy)]
struct Mats {
    brick: StandardMaterial,
    stone: StandardMaterial,
    flags: StandardMaterial,
    iron: StandardMaterial,
    gate: StandardMaterial,
    /// Iron that feet and water have kept bare of paint.
    worn: StandardMaterial,
    rust: StandardMaterial,
    steel: StandardMaterial,
    rubber: StandardMaterial,
    soot: StandardMaterial,
    brass: StandardMaterial,
    /// Red paint on cast iron, worn and new.
    red: StandardMaterial,
    red_new: StandardMaterial,
    skins: rust::Skins,
}

/// The zone while it is being built.
struct Set<'a, 'b> {
    ctx: &'a mut BuildCtx<'b>,
    scene: Scene,
    colliders: Vec<Collider>,
    baked: BakedLights,
    probe_lit: Vec<NodeId>,
    /// The skins of light off the water, and how strong each is.
    dapples: Vec<(NodeId, f32)>,
    /// The rust on whatever ironwork stands still.
    rust: rust::Rust,
    mats: Mats,
}

impl Set<'_, '_> {
    /// Masonry: lit by the lightmap.
    fn solid(&mut self, mesh: MeshData, material: StandardMaterial, name: &str) -> NodeId {
        self.scene
            .add(Mesh::new(Geometry::custom(mesh), material).with_name(name))
    }

    /// Ironwork and other thin things: lit by the probes.
    fn detail(&mut self, mesh: MeshData, material: StandardMaterial, name: &str) -> NodeId {
        let node = self.solid(mesh, material, name);
        self.probe_lit.push(node);
        node
    }
}

fn mats(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Mats> {
    let stone = |metres, albedo, normal| Surface::grain(Grain::Stone, metres, albedo, normal);
    let brick = ctx
        .material_with(
            scene,
            "brick",
            BOND.x,
            stone(0.4, 0.3, 0.35).with_relief(0.005),
        )?
        .with_uv_scale(1.0 / BOND.x, 1.0 / BOND.y)
        .with_wetness(0.22);
    let flags = ctx
        .material_with(scene, "floor", 2.4, stone(0.5, 0.3, 0.3).with_relief(0.008))?
        .with_wetness(0.62);
    let cut = ctx
        .material_with(scene, "stone", 0.9, stone(0.3, 0.3, 0.3))?
        .with_normal_scale(0.55)
        .with_color_hex(0x9a9d99)
        .with_wetness(0.3);
    let iron = ctx
        .material(scene, "iron", 0.8)?
        .with_normal_scale(0.55)
        .with_metallic(0.28)
        .with_wetness(0.28)
        .with_rim(0.08);
    let rust = ctx
        .assets
        .material(scene, "links", "rust_steel", 0.8)?
        .with_normal_scale(0.35);
    let mut glossy = iron
        .with_color_hex(0xc23a2a)
        .with_roughness(0.5)
        .with_clearcoat(0.7, 0.15);
    glossy.albedo_map = None;
    Ok(Mats {
        brick,
        stone: cut,
        flags,
        iron,
        gate: iron.with_uv_scale(0.9, 0.9),
        worn: iron
            .with_color_hex(0xaea498)
            .with_metallic(0.1)
            .with_wetness(0.3),
        rust: iron.with_color_hex(0xc08a68).with_roughness(1.0),
        steel: iron
            .with_color_hex(0xe0dcd4)
            .with_normal_scale(0.35)
            .with_metallic(0.35)
            .with_roughness(0.8),
        rubber: stone(0.12, 0.5, 0.5).fit(
            StandardMaterial::from_hex(0x1d1e1e)
                .with_roughness(0.8)
                .with_rim(0.0),
            Some(ctx.assets.grain(scene, Grain::Stone)),
        ),
        soot: StandardMaterial::from_hex(0x14110f).with_roughness(1.0),
        brass: rust
            .with_color_hex(0xc49c52)
            .with_metallic(0.85)
            .with_roughness(0.42),
        red: ctx
            .material(scene, "paint", 0.6)?
            .with_color_hex(0x8f4034)
            .with_normal_scale(0.25)
            .with_roughness(0.8),
        red_new: glossy,
        skins: rust::skins(ctx, scene)?,
    })
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    build_for(ctx, puzzle::RIGHT)
}

/// Builds the zone with its gauges wanting the bands `right`.
fn build_for(ctx: &mut BuildCtx<'_>, right: [u8; 2]) -> BuildResult<Zone> {
    let mut scene = blank_scene(DARK);
    scene.fog = Some(Fog::new(DARK, water::FOG.0, water::FOG.1));
    let mats = mats(ctx, &mut scene)?;
    let mut set = Set {
        ctx,
        scene,
        colliders: Vec::new(),
        baked: BakedLights::default(),
        probe_lit: Vec::new(),
        dapples: Vec::new(),
        rust: rust::Rust::new(),
        mats,
    };
    let stuff = Stuff::new(set.ctx, &mut set.scene);
    hall::build(&mut set)?;
    let mouths = mouths::build(&mut set)?;
    let bulbs = fittings::build(&mut set);
    let water = water::build(&mut set);
    let boats = boat::build(&mut set)?;
    lights(&mut set);
    let valves = [
        valves::build(
            &mut set,
            Vec3::new(1.8, 0.0, SOUTH - PITCH),
            Vec3::NEG_X,
            signs::INLET,
        )?,
        valves::build(
            &mut set,
            Vec3::new(-1.8, 0.0, SOUTH - 3.0 * PITCH),
            Vec3::X,
            signs::OUTLET,
        )?,
    ];
    let pail = pail::build(&mut set, SPRAY);
    let timber = set
        .ctx
        .material(&mut set.scene, "timber", 0.55)?
        .with_normal_scale(0.5);
    play::rack(&mut set, timber);
    play::chains(&mut set);
    let box_at = Vec3::new(-2.25, 1.36, NORTH + PIER * 0.5);
    let lever = play::switch(&mut set, box_at);
    notices(&mut set)?;
    let mut afloat = then::build(&mut set, &stuff)?;
    afloat.push(beam::eye(&mut set));
    for valve in &valves {
        let at = valve.spout();
        afloat.push(fx::boil(&mut set, Vec2::new(at.x, at.z), 0.085, SPRAY));
    }
    rust::lay(&mut set);
    let dust = beam::dust(&mut set);
    let weed = kit::find(&set.scene, "eye-weed");
    let drips = fx::drips(&mut set, SPRAY);
    for k in 0..splash::MOST {
        splash::crown(&mut set, k);
    }
    let enamel = signs::enamel(&mut set, "then")?;
    let notice = signs::notice(&mut set)?;
    let tag = signs::tag(&mut set)?;
    let paint = loose::paint(set.ctx, &mut set.scene)?;
    // The water's own light, for when it comes down.
    let glow = set.scene.add_rect_area_light(RectAreaLight::look_at(
        Vec3::new(0.0, HIGH, 0.0),
        Vec3::ZERO,
        0x8fd0cc,
        0.0,
        EAST - WEST,
        SOUTH - NORTH,
    ));
    let signals = life::Signals::new(&mut set.scene);

    let mut zone = Zone::new(set.scene, mouths.arrival, mouths.exit);
    zone.arrival = mouths.arrival;
    zone.ways_out = vec![mouths.way_out];
    zone.way_in = Some(mouths.way_in);
    zone.colliders = set.colliders;
    zone.baked = set.baked;
    // Bounds that put no probe beside a lamp, where it would blind whatever is near, nor in the
    // brick behind the gauges, the rack or the gate, where it would be dark.
    zone.bake = BakeSpec::default().with_texels_per_unit(12.0).with_volume(
        Vec3::new(WEST + 0.7, 0.55, NORTH - 0.35),
        Vec3::new(EAST + 0.95, 4.95, SOUTH - 0.35),
    );
    zone.bake.probe_lit = set.probe_lit;
    zone.bake.fog_takes_probe_light = false;
    zone.post = look::with_wet_reflections(
        look::with_shafts(look::base().with_exposure(1.0), 0.62, 0.03),
        0.4,
    );
    zone.post.exposure = 1.45;
    zone.post.lens_flare.intensity = 0.0;
    let lever_at = box_at + Vec3::new(0.15, 0.06, 0.07);
    let footprints = boats.iter().map(|b| (b.at, b.reach())).collect();
    let ferry = boats[1].parts.clone();
    let lamps = bulbs.clone();
    let mut life = life::Life::new(life::Parts {
        water,
        boats,
        valves,
        pail,
        bulbs,
        dapples: set.dapples,
        drips,
        afloat,
        dust,
        weed,
        glow,
        signals,
        gear: mouths.gear,
    });
    zone.puzzle = Some(puzzle::plan(
        puzzle::Plan {
            mats,
            stuff,
            paint,
            enamel,
            notice,
            tag,
            water,
            valves,
            boats: footprints,
            tap: life.pail.handle,
            pail: life.pail.stream,
            lever: (lever, lever_at),
            signals,
            lamps,
            ferry,
            inbox: life.inbox.clone(),
        },
        right,
    ));
    zone.animate = Some(Box::new(move |scene: &mut Scene, time: f32| {
        life.step(scene, time);
    }));
    zone.shots = shots();
    zone.script = puzzle::tour(&valves, lever_at, mouths.exit.trigger_center);
    Ok(zone)
}

/// The notices of the boating days.
fn notices(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let across = |z: f32| Vec3::new(1.794, 0.0, z);
    for (sign, at, out, wide) in [
        (signs::BOATS, NOTICE, Vec3::X, 0.56),
        (signs::KEEPER, NOTICE.with_y(1.12), Vec3::X, 0.46),
        (
            signs::MIND,
            across(2.25) + Vec3::Y * 2.05,
            Vec3::NEG_X,
            0.62,
        ),
        (
            signs::RING,
            BELL.with_x(1.794) - Vec3::Y * 0.72,
            Vec3::NEG_X,
            0.5,
        ),
        (signs::HOLD, Vec3::new(2.25, 1.65, -6.294), Vec3::Z, 0.56),
        (
            signs::WAY_OUT,
            Vec3::new(-6.294, 1.95, -2.25),
            Vec3::X,
            0.52,
        ),
        (
            signs::NUMBER,
            Vec3::new(-2.25, 2.02, NORTH + 0.456),
            Vec3::Z,
            0.5,
        ),
    ] {
        signs::put(set, sign, at, out, wide)?;
    }
    Ok(())
}

fn lights(set: &mut Set<'_, '_>) {
    // Daylight down the shaft.
    let top = Vec3::new(hall::OCULUS.x, beam::HIGH_UP, hall::OCULUS.y);
    set.scene.add_spot_light(
        SpotLight::new(top, Vec3::NEG_Y, 0xcfeaea, 300.0, 14.0, 0.165)
            .with_cast_shadow(true)
            .with_shadow_light_radius(0.02)
            .with_angles(0.05, 0.172),
    );
    // What little the water gives back, over the whole hall.
    for i in 0..4 {
        for j in 0..4 {
            let at = Vec3::new(
                WEST + PITCH * (i as f32 * 3.0 + 1.5),
                HIGH - 0.06,
                SOUTH - PITCH * (j as f32 * 3.0 + 1.5),
            );
            set.baked.rects.push(RectAreaLight::look_at(
                at,
                at - Vec3::Y,
                0x9fd0cf,
                1.25,
                12.0,
                12.0,
            ));
        }
    }
    // The light that is in the water itself, on the vaults over it.
    for i in 0..5 {
        for j in 0..7 {
            let at = Vec3::new(
                WEST + PITCH * (i as f32 + 0.5),
                HIGH - 0.02,
                SOUTH - PITCH * (j as f32 + 0.5),
            );
            let near = (Vec2::new(at.x, at.z) - hall::OCULUS).length() < 5.0;
            set.baked.rects.push(RectAreaLight::look_at(
                at,
                at + Vec3::Y,
                0x8fd8d2,
                if near { 0.8 } else { 0.4 },
                3.0,
                3.0,
            ));
        }
    }
}

/// The review cameras.
fn shots() -> Vec<Shot> {
    vec![
        Shot::new(
            "arrive",
            Vec3::new(0.3, 1.62, 9.4),
            Vec3::new(-0.2, 2.6, -6.0),
        ),
        Shot::new(
            "gauge",
            Vec3::new(-0.2, 1.62, 5.0),
            Vec3::new(1.75, 1.95, 6.75),
        ),
        Shot::new("boat", Vec3::new(1.3, 1.62, 2.2), Vec3::new(-0.1, 5.0, 0.3)).with_fov(50.0),
        Shot::new(
            "bucket",
            Vec3::new(0.55, 1.5, 4.0),
            Vec3::new(-1.5, 2.1, 2.1),
        ),
        Shot::new(
            "rack",
            Vec3::new(-5.1, 1.62, 5.9),
            Vec3::new(-6.8, 1.75, 4.2),
        ),
        Shot::new(
            "exit",
            Vec3::new(-2.9, 1.62, -1.6),
            Vec3::new(-7.0, 1.7, -4.4),
        ),
        Shot::new(
            "east",
            Vec3::new(-5.6, 1.62, 9.6),
            Vec3::new(8.0, 2.4, -6.0),
        ),
    ]
}
