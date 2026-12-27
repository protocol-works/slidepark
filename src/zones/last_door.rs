//! The last door: a plain white one that stands in shallow water. The first look at it through the diamond puts a
//! tunnel round the way there, of frames within frames. Whoever walks on sees all of it go by, while the door hardly
//! comes any nearer, and then all at once it is there. Once the goggles lie on the table beside it the tunnel fades,
//! and there is only a door on an empty sea at dawn; one can open it, and go through into the room where it all began.

mod band;
mod diamond;
mod door;
mod frames;
mod heard;
mod nest;
mod path;
mod sea;
mod shut;
mod state;
mod wade;

use relic::prelude::*;

use crate::interact::film::{FilmSet, run_by};
use crate::interact::spec::{Fixture, Gameplay};
use crate::portal::Portal;
use crate::puzzle::{PuzzleDef, StepDef};
use crate::script::Step;
use crate::shared::Shared;
use crate::vision::{Stuff, without_ghosts};
use crate::zone::{
    BakeSpec, BuildCtx, BuildResult, Collider, Door, Exit, Gap, Gate, Pose, Shot, Zone, blank_scene,
};
use crate::zones::OBSERVATORY;

use door::Threshold;
use nest::Nest;
use sea::Sea;
pub(crate) use sea::{DAWN_WGSL, SUN};
pub use shut::Shut;
use state::{HANDLE, LAY, LastDoor, OPEN, SWINGS};

/// Where the door stands, with its sill at the height of the water.
const DOOR: Vec3 = Vec3::ZERO;
/// Clear width and height of it.
const OPENING: Vec2 = Vec2::new(0.88, 2.04);
/// The ground under the water.
const FLOOR: f32 = -0.12;
/// How far away it is at first.
const FAR: f32 = 16.0;
/// How far behind it the frames run together.
const BEHIND: f32 = 9.0;
/// Where the goggles come to lie: the middle of the table's top.
const TABLE: Vec3 = Vec3::new(1.18, 0.7, 0.42);

/// Times the other room is drawn as soon as one comes in, behind the light in the doorway, where nobody sees it: the first
/// time is a slow one, and is not to be when the door swings open.
const WARMS: u8 = 3;

/// Everything there is to use.
fn gameplay(machine: &Shared<LastDoor>, uses: &door::Uses) -> Gameplay {
    let shut = Vec3::new(OPENING.x, OPENING.y, 0.1);
    Gameplay {
        display_name: "The last door",
        fixtures: vec![
            Fixture {
                name: "goggles",
                verb: "Lay down",
                focus: TABLE + Vec3::Y * 0.05,
                radius: 0.3,
                step: LAY,
                hold: 0.0,
                wheel: None,
                parts: uses.table.clone(),
            },
            Fixture {
                name: "door",
                verb: "Open",
                focus: DOOR + Vec3::new(0.16, 1.05, 0.1),
                radius: 0.5,
                step: OPEN,
                hold: 0.0,
                wheel: None,
                parts: uses.leaf.clone(),
            },
        ],
        puzzle: PuzzleDef {
            steps: vec![
                StepDef::new("A door.")
                    .plainly("Look at it through the goggles.")
                    .within(45),
                StepDef::new("A door.").plainly("Keep walking.").within(45),
                StepDef::new("A door.")
                    .plainly("There is a clean patch on the table.")
                    .within(40),
                StepDef::new("It is ajar.")
                    .after(1 << LAY, "Not with those on you. There is a table."),
            ],
            ..PuzzleDef::default()
        },
        film: Some(FilmSet {
            machine: Some(run_by(machine)),
            apart: true,
            stays_grey: true,
            barriers: vec![Collider::cuboid(DOOR + Vec3::Y * OPENING.y * 0.5, shut)],
            ..FilmSet::default()
        }),
        bounds: Some((Vec3::new(-60.0, -4.0, -60.0), Vec3::new(60.0, 20.0, 60.0))),
        ..Gameplay::default()
    }
}

/// What is solid at the door for good: the posts, the table, the sill and the ground.
fn solids() -> Vec<Collider> {
    let table = Vec3::new(0.62, TABLE.y - FLOOR, 0.44);
    let sill = Vec3::new(OPENING.x, -FLOOR, 0.3);
    let mut all = door::posts().to_vec();
    all.extend([
        Collider::cuboid(TABLE.with_y((TABLE.y + FLOOR) * 0.5), table),
        Collider::cuboid(DOOR + Vec3::Y * FLOOR * 0.5, sill),
        Collider::cuboid(DOOR + Vec3::Y * (FLOOR - 0.5), Vec3::new(120.0, 1.0, 120.0)),
    ]);
    all
}

/// Builds the zone.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(0x0a_06_12);
    scene.set_environment(Some(
        EnvironmentConfig::new(sea::around())
            .with_intensity(0.5)
            .with_background_intensity(0.0),
    ));
    let stuff = Stuff::new(ctx, &mut scene)?;
    let mut old = BuildCtx {
        assets: ctx.assets,
        dir: "observatory",
    };
    // Leaf gold, with the wear of the old brass but not its stains.
    let mut gilt = (old.material(&mut scene, "brass", 0.4)?)
        .with_normal_scale(0.18)
        .with_rim(0.0);
    gilt.albedo_map = None;
    // Its wear is about half as rough as the number says.
    (gilt.metallic, gilt.roughness) = (1.0, 0.52);
    gilt.color = [0.94, 0.56, 0.19];
    gilt.uv_scale = gilt.uv_scale.map(|scale| scale * 15.0);
    // Beaten by hand: it repeats nowhere.
    gilt.hex_tiling = true;
    let mut sand = (ctx
        .assets
        .material(&mut scene, "links", "beach_sand", 1.4)?)
    .with_normal_scale(0.4)
    .with_rim(0.0);
    sand.hex_tiling = true;
    let sea = Sea::new(&mut scene, sand, FLOOR);
    let (threshold, uses) = Threshold::new(ctx, &mut scene)?;
    let path = path::Path::new(&mut scene);
    let rings = wade::Sheet::new(&mut scene);
    let mut nest = Nest::new(&mut scene, &stuff, gilt);

    let machine = Shared::new(LastDoor::default());
    let arrival = Pose::new(DOOR + Vec3::new(0.0, FLOOR, FAR), 0.0);
    let mut zone = Zone::new(scene, arrival, Exit::new(Vec3::Y, Vec3::NEG_Z, 0.0));
    zone.exits = Vec::new();
    zone.bake = BakeSpec::disabled();
    zone.post = without_ghosts(zone.post);
    zone.colliders = solids();
    // One comes over the water, as high as the ride is over its own, and nothing is to be seen of a slide.
    let lands = arrival.position.with_y(0.84) + Vec3::Z * 1.2;
    zone.way_in = Some(Gate::Open(Gap::new(lands + Vec3::Z * 1.5, Vec3::NEG_Z).with_within(1.5)));
    // The sea ends nowhere, but nobody gets that far.
    const WALLS: usize = 20;
    for k in 0..WALLS {
        let turn = Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / WALLS as f32);
        let wall = Vec3::new(9.0, 6.0, 1.0);
        zone.colliders.push(Collider::Box {
            center: DOOR + turn * Vec3::Z * (state::OUT + 1.6),
            half_extents: wall * 0.5,
            rotation: turn,
        });
    }

    let mut door = Door::new(DOOR, Vec3::NEG_Z);
    door.size = OPENING;
    // Into the observatory, from where the first lap begins.
    let there = super::observatory::first_look();
    let portal = Portal::hang(&mut zone.scene, door, OBSERVATORY, there);
    let room = portal.clone();
    zone.portals.push(portal);

    let read = machine.clone();
    let mut warms = WARMS;
    zone.animate = Some(Box::new(move |scene: &mut Scene, time| {
        let now = *read.borrow();
        let star = threshold.draw(scene, &now, time);
        // There is nothing but light to be seen in the doorway before that.
        room.set_shown(scene, now.shows() || warms > 0);
        warms = warms.saturating_sub(1);
        path.draw(scene, &now, time);
        nest.draw(scene, &now);
        let night = now.night();
        let gone = Vec2::new(now.drifted, now.walked);
        sea.light(scene, night, star, time, gone);
        rings.draw(scene, &now.wade, night, time);
    }));
    let shared = machine.clone();
    zone.puzzle = Some(Box::new(move |_: &mut Scene| gameplay(&shared, &uses)));
    let eye = arrival.position + Vec3::Y * 1.62;
    zone.shots = vec![Shot::new("arrival", eye, DOOR + Vec3::Y * 1.5)];
    zone.script = script();
    Ok(zone)
}

/// Through all of the tunnel; without the goggles; and through the door.
fn script() -> Vec<Step> {
    let look = DOOR + Vec3::Y * 1.5;
    vec![
        Step::Wait(2.0),
        Step::Shot("plain"),
        Step::Goggles,
        Step::Wait(3.6),
        Step::Shot("frames"),
        Step::Stride(7.0),
        Step::Shot("no-nearer"),
        // Without the diamond it is all still there.
        Step::Goggles,
        Step::Wait(1.2),
        Step::Shot("stays"),
        Step::Goggles,
        Step::Wait(1.2),
        Step::Stride(4.0),
        Step::Shot("wound"),
        Step::Stride(4.5),
        Step::Shot("wild"),
        Step::Stride(4.0),
        Step::Shot("lines"),
        Step::Stride(3.5),
        Step::Shot("light"),
        Step::LookAt(DOOR + Vec3::new(14.0, 5.0, 10.0)),
        Step::Shot("aside"),
        Step::LookAt(look),
        Step::Stride(6.1),
        Step::Shot("morning"),
        Step::Stride(3.8),
        Step::Shot("gives"),
        Step::Stride(0.9),
        Step::Shot("rushes"),
        Step::Stride(0.7),
        Step::LookAt(look),
        Step::Shot("there"),
        Step::WalkTo(TABLE + Vec3::new(0.1, 0.0, 1.0)),
        Step::LookAt(TABLE),
        Step::Shot("table"),
        Step::Interact,
        Step::LookAt(look),
        Step::Shot("laid"),
        Step::Wait(0.7),
        Step::Shot("fades"),
        Step::LookAt(DOOR + Vec3::new(2.6, 2.6, 16.0)),
        Step::Shot("behind-one"),
        Step::LookAt(look),
        Step::Shot("fading"),
        Step::Wait(0.8),
        Step::Shot("faint"),
        Step::LookAt(TABLE + Vec3::Y * 0.8),
        Step::Shot("diamond"),
        Step::LookAt(DOOR + Vec3::new(0.6, 1.4, 0.0)),
        Step::Shot("leaves"),
        Step::Wait(6.0),
        Step::WalkTo(DOOR + Vec3::new(2.4, 0.0, 0.4)),
        Step::WalkTo(DOOR + Vec3::new(2.2, 0.0, -2.4)),
        Step::WalkTo(DOOR + Vec3::new(0.7, 0.0, -3.2)),
        Step::LookAt(look),
        Step::Shot("behind"),
        Step::WalkTo(DOOR + Vec3::new(2.2, 0.0, -2.4)),
        Step::WalkTo(DOOR + Vec3::new(2.4, 0.0, 0.4)),
        Step::WalkTo(DOOR + Vec3::new(1.9, 0.0, 2.6)),
        Step::WalkTo(DOOR + Vec3::new(0.42, 0.0, 4.5)),
        Step::LookAt(look),
        Step::Shot("star"),
        Step::WalkTo(DOOR + Vec3::new(0.0, 0.0, 1.5)),
        Step::LookAt(DOOR + Vec3::new(0.16, 1.05, 0.1)),
        Step::Interact,
        Step::Wait(HANDLE + SWINGS * 0.35),
        Step::LookAt(look),
        Step::Shot("opens"),
        Step::Wait(SWINGS * 0.65 + 0.4),
        Step::Shot("open"),
        Step::WalkTo(DOOR + Vec3::NEG_Z * 0.6),
        Step::Wait(1.0),
    ]
}

#[cfg(test)]
mod tests;
