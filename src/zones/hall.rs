//! The Landing Hall: a low concrete basement where nine slides end and begin. It is always three
//! in the morning here. One of the nine mouths is right, and the room says which.
//!
//! The shell, the troughs and the ceiling are still; [`motion`] moves what moves by itself, and
//! [`clues`] says what each of the four choices looks like, today and through the goggles.

mod afloat;
mod air;
mod bars;
mod ceiling;
mod clues;
mod fallen;
mod fittings;
mod fixings;
mod gear;
mod geo;
mod histories;
mod junk;
mod keep;
mod level;
mod lost;
mod motion;
mod paint;
mod panes;
mod perch;
mod play;
mod pools;
mod shade;
mod shell;
mod shoes;
mod skins;
mod spray;
mod sun;
mod sunday;
mod tap;
mod tenth;
#[cfg(test)]
mod tests;
mod thrift;
mod tour;
mod toys;
mod trough;
mod visitor;
mod wet;

use std::f32::consts::TAU;

use relic::core::torus_mesh;
use relic::prelude::*;

use self::afloat::{Afloat, Moorings, RINGS};
use self::air::Air;
use self::ceiling::Health;
use self::clues::Kit;
use self::geo::Sheets;
use self::motion::{Cues, Moving};
use self::paint::{Fresh, Paint};
use self::visitor::Visitor;
pub use self::visitor::footfalls;
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::look;
use crate::route::MOUTHS;
use crate::zone::{BakeSpec, BuildCtx, BuildResult, Chute, Exit, Gate, Pose, Zone, blank_scene};

/// Distance between neighbouring mouths, and their height above the floor.
const PITCH: f32 = 3.0;
const MOUTH_HEIGHT: f32 = 1.25;
/// The room: half its width, its far wall, its near wall, and the slab above the ceiling.
const HALF_X: f32 = 14.0;
const BACK: f32 = -8.9;
const NEAR: f32 = 8.0;
const SLAB: f32 = 4.2;

/// Centre of mouth `index` on the far wall.
fn mouth(index: usize) -> Vec3 {
    Vec3::new((index as f32 - 4.0) * PITCH, MOUTH_HEIGHT, -8.0)
}

/// The tube the player arrives in, in ride order: from behind the near wall to its lip.
const ARRIVAL: [Vec3; 2] = [Vec3::new(0.0, 1.82, 9.9), Vec3::new(0.0, 1.48, 6.85)];

/// The tube the rides arrive in: a yellow bore in a worn collar on a steel trestle.
fn arrival(scene: &mut Scene, paint: &Paint) -> Vec<NodeId> {
    let way = (ARRIVAL[1] - ARRIVAL[0]).normalize();
    let line: Vec<Vec3> = (0..=12)
        .map(|k| ARRIVAL[0].lerp(ARRIVAL[1], k as f32 / 12.0))
        .collect();
    let all = geo::frames(&line, Vec3::Y);
    let mut bore = Sheets::new();
    bore.whole(
        &geo::tube(&all, trough::BORE, 40, Vec2::new(0.2, 2.0)),
        false,
    );
    bore.spawn(scene, paint.bore(), "hall-bore");
    let mut skin = Parts::new();
    let at = Vec3::new(0.0, 1.61, NEAR);
    // Wall-flush vertical mounting flange so it never pokes out of the near wall.
    let flange = [
        (1.15, 0.0),
        (1.15, 0.022),
        (1.138, 0.032),
        (0.99, 0.036),
        (0.96, 0.01),
    ];
    skin.turned(
        &flange,
        56,
        at,
        Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2),
    );
    // Sloped barrel and rolled lip following the arriving bore.
    let barrel = [
        (0.985, 0.0),
        (0.976, 0.08),
        (0.966, 1.0),
        (0.975, 1.04),
        (0.99, 1.07),
        (0.99, 1.1),
        (0.965, 1.135),
        (0.925, 1.145),
        (0.885, 1.135),
        (trough::BORE + 0.004, 1.09),
    ];
    skin.turned(&barrel, 56, at, Quat::from_rotation_arc(Vec3::Y, way));
    let mut nodes = vec![skin.spawn(
        scene,
        paint.gel.with_color_hex(0xcfa83a),
        "arrival-collar",
        crate::interact::spec::Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    )];
    let mut steel = Parts::new();
    let foot = Vec3::new(0.0, 0.0, 7.12);
    let r = 0.978;
    // Cradle hugs the underside of the sloped barrel (0.14..0.86 PI) so tips never poke out.
    let cradle: Vec<Vec3> = (0..=16)
        .map(|k| {
            let a = std::f32::consts::PI * (0.14 + 0.72 * k as f32 / 16.0);
            foot + Vec3::new(a.cos() * r, 1.50 - a.sin() * r, 0.0)
        })
        .collect();
    steel.strap(&cradle, Vec3::Z, 0.072, 0.009);
    // Saddle end-clamps at each tip of the cradle strap.
    for end in [cradle[0], cradle[cradle.len() - 1]] {
        steel.block(Vec3::new(0.036, 0.045, 0.088), 0.006, end, Quat::IDENTITY);
    }
    for s in [-1.0, 1.0] {
        let top = foot + Vec3::new(s * 0.80, 0.96, 0.0);
        let base = foot + Vec3::new(s * 1.0, 0.0, 0.0);
        steel
            .rod(base, top, 0.026, 12)
            .rod(
                foot + Vec3::new(s * 0.955, 0.28, 0.0),
                foot + Vec3::new(-s * 0.1, 0.5, 0.0),
                0.014,
                8,
            )
            .block(
                Vec3::new(0.16, 0.014, 0.14),
                0.004,
                base + Vec3::Y * 0.007,
                Quat::IDENTITY,
            );
    }
    // Lower horizontal tie-bar between trestle legs for structural rigidity.
    steel.rod(
        foot + Vec3::new(-0.96, 0.24, 0.0),
        foot + Vec3::new(0.96, 0.24, 0.0),
        0.014,
        8,
    );
    // Flange bolts seated squarely on the vertical wall flange.
    for k in 0..16 {
        let a = (k as f32 + 0.5) / 16.0 * TAU;
        let at = Vec3::new(1.07 * a.cos(), 1.61 + 1.07 * a.sin(), NEAR - 0.024);
        steel.rod(at, at - Vec3::Z * 0.016, 0.014, 8);
    }
    nodes.push(steel.spawn(
        scene,
        paint.rust.with_color_hex(0xb9aea0),
        "arrival-trestle",
        crate::interact::spec::Pose3::new(Vec3::ZERO, Quat::IDENTITY),
    ));
    nodes
}

/// The rings, and the cords they hung from once.
fn rings(scene: &mut Scene, paint: &Paint) -> ([NodeId; RINGS], [NodeId; RINGS]) {
    let mut ring = torus_mesh(0.34, 0.112, 18, 60);
    // Lying flat, its axis up; once round it is once across the bands of the picture.
    for v in &mut ring.vertices {
        let turn = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
        v.pos = (turn * Vec3::from(v.pos)).to_array();
        v.normal = (turn * Vec3::from(v.normal)).to_array();
        v.uv = [v.uv[0] * 0.498 + 0.001, v.uv[1]];
    }
    let ring = Geometry::custom(ring);
    let mut cord = Parts::new();
    cord.rod(Vec3::ZERO, Vec3::NEG_Y, 0.004, 6);
    let cord = Geometry::custom(cord.mesh());
    let skin = paint.cloth.with_roughness(0.34).with_clearcoat(0.5, 0.2);
    let rings = std::array::from_fn(|k| {
        let (at, turn) = afloat::ring_pose(k, None, 0.0);
        scene.add(
            Mesh::new(ring.clone(), skin)
                .with_name("hanging-ring")
                .with_position(at)
                .with_rotation(turn)
                .with_cast_shadow(false),
        )
    });
    let cords = std::array::from_fn(|_| {
        scene.add(
            Mesh::new(cord.clone(), paint.rubber.with_color_hex(0xcfc6b0))
                .with_name("ring-cord")
                .with_cast_shadow(false),
        )
    });
    (rings, cords)
}

/// Light: the battens, each by its own health, and the warm lamps of the near wall.
fn light(zone: &mut Zone, battens: &[ceiling::Batten]) -> usize {
    const COOL: u32 = 0xe2f4ea;
    /// What is left of it in the last of them.
    const GREEN: u32 = 0x9fe8b4;
    const SKY: u32 = 0xc6d6e4;
    let first = zone.scene.point_lights().len();
    for batten in &battens[..MOUTHS] {
        let at = batten.at - Vec3::Y * 0.42;
        let strength = match batten.health {
            Health::Good => motion::MOUTH_LIGHT,
            _ => 0.0,
        };
        let live = PointLight::new(at, GREEN, strength, 6.0);
        zone.scene.add_point_light(live);
    }
    for x in [-7.2, 2.6] {
        let at = Vec3::new(x, 2.6, 6.2);
        zone.scene
            .add_point_light(PointLight::new(at, COOL, 0.0, 9.0));
    }
    for (k, batten) in battens.iter().enumerate() {
        let on = batten.health == Health::Good && k < battens.len() - 3;
        if on {
            // Down, through the diffuse width of the fitting, and a little up at the tiles.
            let at = batten.at - Vec3::Y * 0.02;
            let down = at - Vec3::Y;
            zone.baked
                .rects
                .push(RectAreaLight::look_at(at, down, GREEN, 42.0, 0.22, 1.45));
            let glow = PointLight::new(batten.at - Vec3::Y * 0.3, GREEN, 1.3, 6.0);
            zone.baked.points.push(glow);
        }
    }
    // The sky in the windows: from one side, and soft.
    for k in 0..panes::COUNT {
        let (a, b) = panes::span(k);
        let high = panes::HEAD - panes::SILL - 0.1;
        let at = Vec3::new(-HALF_X - 0.26, panes::HEAD - high * 0.5, (a + b) * 0.5);
        let into = at + Vec3::new(1.0, -0.12, 0.0);
        zone.baked.rects.push(RectAreaLight::look_at(
            at,
            into,
            SKY,
            10.0,
            b - a - 0.06,
            high - 0.04,
        ));
    }
    // The pale ceiling hands a little of all this on to the near half, where its own lamps are
    // off until somebody finds the switch.
    zone.baked.rects.push(
        RectAreaLight::new(Vec3::new(0.0, 3.0, 5.2), 0xc6dcdc, 0.04, 26.0, 5.0)
            .with_rotation(Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2)),
    );
    // What comes back up each bore from the lit tube it is joined to.
    for index in 0..MOUTHS {
        let at = trough::chute(index)[0] + trough::WAY * 0.35;
        // The last two have no other light to be seen by.
        let dark = if index > 6 { 1.8 } else { 1.0 };
        let light = PointLight::new(at, 0xf2dcb0, 1.7 * dark, 6.0);
        zone.baked.points.push(light);
        let lip = mouth(index) + Vec3::new(0.0, 0.35, -0.9);
        let spill = PointLight::new(lip, 0xe8e0cc, 0.5 * dark, 6.0);
        zone.baked.points.push(spill);
        if index > 6 {
            // What comes out of them lies on the chute, or its water could not be seen.
            let out = mouth(index) + Vec3::new(0.0, 0.75, 1.5);
            let glow = PointLight::new(out, 0xf0dcb4, 0.75, 5.0);
            zone.baked.points.push(glow);
        }
    }
    // The little that the numbers are read by.
    for (x, wide, level) in [(-4.5, 18.0, 0.16), (9.0, 9.0, 0.34)] {
        let at = Vec3::new(x, 3.1, -6.3);
        let to = Vec3::new(x, 1.9, BACK);
        zone.baked
            .rects
            .push(RectAreaLight::look_at(at, to, 0xb8cdd0, level, wide, 0.8));
    }
    zone.baked.points.push(PointLight::new(
        fittings::EXIT - Vec3::X * 0.3,
        0x58e0a0,
        1.5,
        6.0,
    ));
    zone.baked.points.push(PointLight::new(
        fittings::DOOR_LAMP + Vec3::X * 0.25,
        0xffd9a0,
        3.4,
        7.0,
    ));
    // After the eleven lights the animation counts: the two picture lamps, and the work lamp.
    for (lamp, off, strength) in [(fittings::BOARD_LAMP, 0.12, 1.35), (lost::LAMP, 0.18, 1.25)] {
        let at = lamp - Vec3::Z * off;
        zone.scene
            .add_point_light(PointLight::new(at, 0xffd9a0, strength, 5.0));
    }
    let way = (fittings::WORK_TARGET - fittings::WORK_LAMP).normalize();
    let mut work = SpotLight::look_at(
        fittings::WORK_LAMP + way * 0.06,
        fittings::WORK_TARGET,
        0xffbd73,
        150.0,
        24.0,
        0.62,
    )
    // Bright in its middle and soft all the way out: no edge to the beam in the haze.
    .with_angles(0.04, 0.62)
    .with_shadow_light_radius(0.08);
    work.cast_shadow = true;
    zone.scene.add_spot_light(work);
    first
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x000000);
    scene.ambient_light = AmbientLight::new(0xcfe0e4, 0.0);
    let stuff = Stuff::new(ctx, &mut scene);
    let paint = Paint::load(ctx, &mut scene, &stuff)?;
    let fresh = Fresh::load(ctx, &mut scene, &paint)?;
    let mut solid = Vec::new();

    // What gets no lightmap: small, thin or moving things, lit by the probes.
    let mut small = shell::build(&mut scene, &paint, &mut solid);
    let picture = ctx.texture(&mut scene, "panes.jpg", TexKind::Data)?;
    let panes = panes::build(&mut scene, &paint, picture);
    small.extend(panes.small);
    let (battens, nodes) = ceiling::build(&mut scene, &paint);
    small.extend(nodes);
    small.extend(trough::build(&mut scene, &paint, &mut solid));
    small.extend(arrival(&mut scene, &paint));
    small.extend(junk::build(&mut scene, &paint, &stuff, &mut solid));
    let (tenth, nodes) = tenth::build(&mut scene, &paint, &mut solid);
    small.extend(nodes);
    let cues = Cues::add(&mut scene);
    let moorings = Moorings::new(&mut scene, 20);
    let (rings, cords) = rings(&mut scene, &paint);
    small.extend(rings.into_iter().chain(cords));
    let slabs = fallen::slabs(&mut scene, &paint);
    small.extend(slabs.iter().map(|slab| slab.node));
    let skins = [paint.slab, paint.shutter, paint.dado].map(|skin| skin.albedo_map);
    let air = Air::build(&mut scene, skins);
    small.extend(air.nodes());
    let visitor = Visitor::build(&mut scene, cues.counted);
    small.push(visitor.node());
    let (puddles, lights, basin) = pools::build(&mut scene);
    small.extend(puddles.into_iter().chain(lights));
    let brim = pools::Brim::build(&mut scene, basin, level::STAND[level::FULL]);
    small.extend(crate::interact::kit::find(&scene, "hall-brim-edge"));
    for name in [
        "hall-grating",
        "hall-gully",
        "hall-coping",
        "hall-line",
        "hall-skirt",
    ] {
        small.extend(crate::interact::kit::find(&scene, name));
    }

    // The lip of the arriving tube is out of reach; nothing thrown into it is lost.
    solid.push(crate::zone::Collider::cuboid(
        Vec3::new(0.0, 1.55, 7.6),
        Vec3::new(1.96, 1.96, 1.0),
    ));

    let exits: Vec<Exit> = (0..MOUTHS)
        .map(|index| Exit::new(mouth(index), Vec3::NEG_Z, 0.0))
        .collect();
    let spawn = Pose::new(Vec3::new(0.0, 0.0, 4.0), 0.0);
    let mut zone = Zone::new(scene, spawn, exits[0]);
    // The rides begin at the joint behind each mouth, where the slide's own colour ends.
    zone.ways_out = (0..MOUTHS)
        .map(|index| Gate::Chute(Chute::new(trough::chute(index))))
        .collect();
    zone.exits = exits;
    let way_in = Chute::new(ARRIVAL.to_vec()).without_windows();
    zone.way_in = Some(Gate::Chute(way_in));
    zone.colliders = solid;
    zone.shots = tour::shots();
    zone.scene.fog = Some(motion::haze(false));
    let lights = light(&mut zone, &battens);
    let sun = sun::Sun::build(&mut zone.scene, panes.glass, puddles);
    let post = look::base().with_exposure(1.06).with_lens_flare(
        LensFlareConfig::new()
            .with_intensity(0.02)
            .with_threshold(4.0)
            .with_ghost_count(2),
    );
    zone.post = look::with_shafts(post, 0.16, 0.026);
    zone.bake = BakeSpec {
        probe_lit: small,
        ..BakeSpec::default()
            .with_texels_per_unit(18.0)
            .with_volume(Vec3::new(-13.6, 0.25, -7.7), Vec3::new(13.6, 2.85, 7.6))
    };
    let moving = Moving {
        cues,
        battens,
        lights,
        tenth: tenth.clone(),
        fall: tenth::fall(),
        afloat: Afloat::new(air, moorings.clone(), rings, cords, slabs),
        visitor,
        sun,
        brim,
    };
    zone.animate = Some(motion::animator(moving));
    zone.revisit = Some(tour::script);
    let kit = Kit {
        moorings,
        paint,
        fresh,
        stuff,
        cues,
        tenth,
    };
    zone.puzzle = Some(Box::new(move |scene| {
        // What drifts must leave no mark in the baked light, but the work lamp throws its shadow.
        for node in [rings[4], rings[6]] {
            if let Some(mesh) = scene.mesh_mut(node) {
                mesh.cast_shadow = true;
            }
        }
        // The bake knows the slab as damp as it looks. Its live lamps are points, and in the
        // mirror of a whole film of water a point is a cloud: what shines there are the pools.
        for node in crate::interact::kit::find(scene, "hall-floor") {
            if let Some(material) = scene.material_mut(node) {
                *material = material.with_wetness(0.08);
            }
        }
        sun::sheen(scene);
        clues::build(scene, &kit)
    }));
    Ok(zone)
}
