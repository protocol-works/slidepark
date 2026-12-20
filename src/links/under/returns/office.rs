//! The office the door belongs to, behind a long pane of glass in the wall of the slide. The tube
//! bends past it, and it is a real room that stands still: the same one every time round, but for
//! one chair, and what is on it, and the door.
//!
//! `shell.rs` and `ceiling.rs` are the room, `desks.rs`, `things.rs` and `plant.rs` what stands in
//! it, `lamps.rs` what shines, `light.rs` the light of it all, `stock.rs` the stuffs and `glass.rs`
//! the pane.

mod ceiling;
mod desks;
mod glass;
mod lamps;
mod light;
mod plant;
mod shell;
mod stock;
mod things;

use relic::prelude::*;

pub(super) use self::glass::{glaze, pane};
use self::lamps::{FLICKERS, LAMP_GLOWS, SIGN, SIGN_GLOWS, Shining, lamp_at};
use self::light::Light;
use self::shell::at;
use self::stock::{MAT, Set, Stuff};
use super::super::to_cistern::stretch::moved;
use super::door;
use super::stretch::{Stretch, fixture, put};
use crate::interact::kit::plain;
use crate::links::meshkit::hash1;
use crate::links::rail::Rail;
use crate::zone::{Animator, BuildCtx, BuildResult};

/// Metres of glass, how far before the door it ends, and how high it reaches from the door's foot.
const GLASS: f32 = 5.4;
const GAP: f32 = 0.56;
const HIGH: (f32, f32) = (-0.04, 1.90);
/// How far under the middle of the tube the floor is, and how much of the tube's lean the room has:
/// as much as the rider's head, so that it stands level to them.
const FLOOR: f32 = 0.70;
const LEAN: f32 = 0.32;
/// The bend the slide makes past it, and the bore: metres.
const BEND: f32 = 8.0;
const BORE: f32 = 0.85;

/// The lamps in the ceiling: the first of the two tiles each takes the place of, along the slide
/// and away from it.
const LAMPS: [(i32, i32); 12] = [
    (1, 4),
    (1, 10),
    (6, 1),
    (6, 7),
    (6, 13),
    (11, 1),
    (11, 4),
    (11, 7),
    (11, 10),
    (16, 4),
    (16, 10),
    FLICKERS,
];

/// What there is to see at one time round.
#[derive(Clone, Copy, Debug)]
struct Round {
    /// The lamp that works.
    lamp: (i32, i32),
    /// Where the chair stands, along and away, and the way it is turned.
    chair: (f32, f32, f32),
    /// A towel on it, folded, and still wet.
    towel: bool,
    /// Whoever waits is asked in.
    called: bool,
    /// How much of the lamp's light stands in the air: less, the nearer one is to it.
    haze: f32,
}

/// The three times round: the chair comes nearer and its light with it.
const ROUNDS: [Round; 3] = [
    Round {
        lamp: (11, 10),
        chair: (2.55, 5.05, 2.75),
        towel: false,
        called: false,
        haze: 0.030,
    },
    Round {
        lamp: (11, 7),
        chair: (2.25, 2.95, 0.15),
        towel: true,
        called: false,
        haze: 0.020,
    },
    Round {
        lamp: (11, 4),
        chair: (1.95, 1.22, -0.35),
        towel: true,
        called: true,
        haze: 0.009,
    },
];

/// Where the rider has the sign before them, in metres on from the middle of the glass, and how
/// long it then takes to make up its mind.
pub(super) const CALLS: f32 = -1.7;
pub(super) const DARK: f32 = 0.28;

/// Where the middle of the glass is for a door at `s`.
pub(super) const fn middle(s: f32) -> f32 {
    s - GAP - GLASS * 0.5
}

/// Where the office stands that the door at `s` belongs to.
pub(super) fn stands(rail: &Rail, s: f32, side: f32) -> Mat4 {
    let here = Stretch::about(rail, middle(s));
    let (along, _, level) = rail.level_frame(middle(s));
    let up = level.lerp(here.up, LEAN);
    let up = (up - along * up.dot(along)).normalize_or(Vec3::Y);
    // Seen from the slide: on along it to the right, up, and back towards the rider.
    let right = along * -side;
    let back = right.cross(up);
    let origin = here.origin - back * here.radius - up * FLOOR;
    Mat4::from_cols(
        right.extend(0.0),
        up.extend(0.0),
        back.extend(0.0),
        origin.extend(1.0),
    )
}

/// `set` with its feet at `x` and `d` on the floor, turned by `turn`.
fn stand(set: &mut Set, thing: Set, (x, d, turn): (f32, f32, f32)) {
    let turn = Quat::from_rotation_y(turn);
    set.place(thing, Mat4::from_rotation_translation(turn, at(x, 0.0, d)));
}

/// A desk with what is on it.
fn workplace(
    set: &mut Set,
    mut desk: Set,
    things: impl IntoIterator<Item = (Set, f32, f32, f32)>,
    place: (f32, f32, f32),
) {
    for (thing, x, z, turn) in things {
        let on = Mat4::from_rotation_translation(
            Quat::from_rotation_y(turn),
            Vec3::new(x, desks::DESK, z),
        );
        desk.place(thing, on);
    }
    stand(set, desk, place);
}

/// Everything in the office at one time round, but for what shines.
fn everything(round: &Round) -> Set {
    let mut set = Set::new();
    shell::build(&mut set);
    lamps::hang(&mut set, round);

    // The place by the slide: a typewriter in front of the year planner, and nobody on the line.
    let place = (4.62, 1.72, -0.98);
    let edge = Vec3::new(-0.16, -0.46, 0.19);
    workplace(
        &mut set,
        desks::desk(1.0, [0.0, 0.26, 0.0], 3),
        [
            (things::typewriter(), -0.02, 0.06, 0.10),
            (things::telephone(edge), -0.56, 0.12, 0.35),
            (things::fan(), 0.54, -0.12, -0.35),
            (things::files(0, 4), -0.62, -0.20, 0.0),
            (things::mug(), 0.36, 0.20, 2.2),
            (things::papers(7, Vec2::new(0.9, 0.4), 23), 0.0, 0.05, 0.0),
        ],
        place,
    );
    let behind = Quat::from_rotation_y(place.2) * Vec3::new(0.05, 0.0, -0.52);
    stand(
        &mut set,
        desks::screen(1.64, true),
        (place.0 + behind.x, place.1 - behind.z, place.2),
    );

    // Two desks under the window.
    workplace(
        &mut set,
        desks::desk(-1.0, [0.16, 0.0, 0.33], 5),
        [
            (things::adding_machine(0.22, -desks::DESK), 0.12, 0.13, 0.0),
            (things::papers(6, Vec2::new(1.0, 0.4), 31), 0.1, 0.0, 0.0),
            (things::files(3, 3), -0.66, -0.16, 0.0),
        ],
        (0.75, 6.15, 0.10),
    );
    workplace(
        &mut set,
        desks::desk(1.0, [0.0, 0.0, 0.0], 8),
        [
            (things::papers(9, Vec2::new(1.1, 0.4), 37), 0.0, 0.0, 0.0),
            (things::files(1, 5), 0.20, -0.18, 0.0),
            (things::mug(), -0.50, 0.10, 0.4),
        ],
        (2.72, 6.10, -0.04),
    );
    // One pushed aside on the left, and one by the far wall.
    workplace(
        &mut set,
        desks::desk(1.0, [0.22, 0.0, 0.12], 11),
        [
            (things::carton(3), 0.30, -0.02, 0.35),
            (things::papers(5, Vec2::new(0.9, 0.4), 41), -0.2, 0.1, 0.0),
            (things::files(2, 3), -0.64, -0.16, 0.0),
        ],
        (-2.55, 4.35, 0.42),
    );
    workplace(
        &mut set,
        desks::desk(-1.0, [0.0; 3], 14),
        [
            (things::carton(6), -0.28, 0.0, -0.2),
            (things::fan(), 0.46, 0.02, 0.6),
        ],
        (6.55, 4.25, -1.35),
    );

    // Cabinets along the back wall, and what has become of the plant on them.
    for (k, out) in [
        [0.0, 0.0, 0.0, 0.0],
        [0.0, 0.30, 0.0, 0.0],
        [0.0; 4],
        [0.0, 0.0, 0.16, 0.0],
    ]
    .into_iter()
    .enumerate()
    {
        let x = -1.72 + 0.475 * k as f32;
        stand(&mut set, desks::cabinet(out, 17 + k as u32), (x, 7.27, 0.0));
    }
    let top = at(-0.28, 1.32, 7.18);
    set.place(plant::spider_plant(1.32), Mat4::from_translation(top));
    let crowd = [
        (things::carton(9), (-3.2, 6.9, 0.3)),
        (things::carton(12), (5.05, 4.95, 0.7)),
        (things::bin(), (3.85, 5.55, 0.0)),
        (things::queue_post(), (-0.35, 2.15, -0.35)),
        (desks::screen(1.4, false), (-3.6, 5.6, 0.75)),
    ];
    for (thing, place) in crowd {
        stand(&mut set, thing, place);
    }
    for (many, seed, x, d) in [(5, 51, 1.1, 4.6), (4, 53, 3.6, 3.4), (3, 57, -1.2, 5.3)] {
        let thing = things::papers(many, Vec2::new(1.1, 0.8), seed);
        stand(&mut set, thing, (x, d, 0.3));
    }
    set.picture(at(4.40, 1.98, 7.595), Vec3::X * 0.20, Vec3::Y * 0.26, MAT);

    let (mut foot, top) = desks::chair();
    foot.place(top, Mat4::IDENTITY);
    if round.towel {
        foot.place(desks::towel(), Mat4::IDENTITY);
    }
    stand(&mut set, foot, round.chair);
    set
}

/// Builds the office of one time round in `scene`, placed by `world`, and in `light` if it has
/// been traced. Like all that is outside a slide it has its place in its geometry, which is what
/// the test of the scenery looks at.
fn furnish(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    round: &Round,
    world: Mat4,
    light: Option<&Light>,
) -> BuildResult<Vec<(Stuff, NodeId)>> {
    let mut nodes = Vec::new();
    for (stuff, mesh) in everything(round).finish() {
        if mesh.indices.is_empty() {
            continue;
        }
        let (mesh, lightmap) = match light {
            Some(light) => {
                let (mesh, lightmap) = light.lay(stuff, mesh)?;
                (mesh, Some(lightmap))
            }
            None if stuff.mapped() => (light::mapped(stuff, mesh)?, None),
            None => (mesh, None),
        };
        let material = stock::material(ctx, scene, stuff)?;
        let mut add = |mesh: &MeshData, material: StandardMaterial, name: &str, shadow: bool| {
            let mut mesh = Mesh::new(Geometry::custom(moved(mesh, world)), material)
                .with_name(name)
                .with_cast_shadow(shadow)
                .with_pickable(false);
            mesh.lightmap = lightmap;
            scene.add(mesh)
        };
        if stuff == Stuff::Floor && light.is_some() {
            let worn = moved(&stock::worn(&mesh), world);
            let node = add(&mesh, material, stuff.name(), false);
            nodes.push((stuff, node));
            let dirt = stock::dirt(ctx, scene)?;
            let mut mesh = Mesh::new(Geometry::custom(worn), dirt)
                .with_name("outside-office-dirt")
                .with_cast_shadow(false)
                .with_pickable(false);
            mesh.lightmap = lightmap;
            scene.add(mesh);
            continue;
        }
        // Nothing here throws a shadow but in the light that was traced.
        let node = add(&mesh, material, stuff.name(), light.is_none());
        nodes.push((stuff, node));
    }
    Ok(nodes)
}

/// Adds the leaf of the slide's door, where it stands in the park, to the office at `world`: the
/// same veneer as the two that are shut, in the light of the room.
fn stand_open(scene: &mut Scene, light: &Light, world: Mat4, (rail, s, side): (&Rail, f32, f32)) {
    let leaf = door::ajar(rail, s, side, world.y_axis.truncate());
    let here = Stretch::about(rail, s);
    let into = world.inverse();
    let (mut low, mut high) = (Vec3::INFINITY, Vec3::NEG_INFINITY);
    for v in leaf.iter().flat_map(|mesh| &mesh.vertices) {
        let p = into.transform_point3(Vec3::from(v.pos));
        (low, high) = (low.min(p), high.max(p));
    }
    for (mesh, (hex, finish)) in leaf.into_iter().zip(door::MADE_OF) {
        let material = fixture(&here, (light::ROUND_IT_WGSL, [0.0; 4]), hex, finish);
        let material = light.tell(material, world, (low, high));
        put(scene, mesh, material, "outside-office-leaf");
    }
}

/// Adds what only shows past the open door, in the light of the room.
fn behind_it(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    light: &Light,
    world: Mat4,
) -> BuildResult<()> {
    for (stuff, mesh) in shell::soffit().finish() {
        if mesh.indices.is_empty() {
            continue;
        }
        let (mesh, lightmap) = light.small(mesh);
        let mut mesh = Mesh::new(
            Geometry::custom(moved(&mesh, world)),
            stock::material(ctx, scene, stuff)?,
        )
        .with_name("outside-office-soffit")
        .with_cast_shadow(false)
        .with_pickable(false);
        mesh.lightmap = Some(lightmap);
        scene.add(mesh);
    }
    Ok(())
}

/// What the sign says, and since when.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Says {
    Wait,
    /// Neither, for a moment.
    Nothing {
        since: f32,
    },
    Next {
        since: f32,
    },
}

impl Says {
    /// Goes on from here at `time`, for a rider `x` metres on from the middle of the glass.
    fn step(self, time: f32, x: f32) -> Self {
        match self {
            _ if x < CALLS - 2.0 => Self::Wait,
            Self::Wait if x > CALLS => Self::Nothing { since: time },
            Self::Nothing { since } if time - since > DARK => Self::Next { since: time },
            same => same,
        }
    }

    /// How bright its two faces are at `time`.
    fn glow(self, time: f32) -> (f32, f32) {
        match self {
            Self::Wait => (1.0, 0.0),
            Self::Nothing { .. } => (0.0, 0.0),
            // It starts as a tube does.
            Self::Next { since } => {
                let on = time - since;
                let caught = on > 0.34 || (0.05..0.11).contains(&on) || (0.2..0.25).contains(&on);
                (0.0, if caught { 1.0 } else { 0.12 })
            }
        }
    }
}

/// How bright the lamp with the bad starter is at `time`, from 0 to 1.
fn flicker(time: f32) -> f32 {
    // In bouts: a few seconds of trying, then a few of a dull glow at its ends.
    let bout = (time / 2.6).floor();
    let tries = hash1(bout as u32, 3) < 0.7;
    let beat = hash1((time * 13.0) as u32, 4);
    match (tries, beat) {
        (true, b) if b > 0.62 => 0.75 + 0.25 * b,
        (true, b) if b > 0.5 => 0.35,
        _ => 0.10,
    }
}

/// One office as it plays.
struct Office {
    /// From the park to the room.
    into: Mat4,
    shining: Shining,
    says: Says,
    called: bool,
}

/// What has run out of the towel on to the floor under the chair.
fn puddle(round: &Round, world: Mat4) -> Mesh {
    let (x, d, _) = round.chair;
    let wet = plain(0x0b0c09, 0.05, 0.0)
        .transparent(0.5)
        .with_clearcoat(1.0, 0.04);
    let mesh = desks::puddle(at(x + 0.10, 0.0022, d - 0.12));
    Mesh::new(Geometry::custom(moved(&mesh, world)), wet)
        .with_name("outside-office-puddle")
        .with_cast_shadow(false)
        .with_pickable(false)
}

/// Builds the offices that belong to `doors` along `rail`, and returns how they play for whoever
/// is where the node `rider` is.
pub(super) fn open(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    rail: &Rail,
    doors: &[(f32, f32)],
    rider: NodeId,
) -> BuildResult<Animator> {
    let mut offices = Vec::with_capacity(doors.len());
    for (k, (&(s, side), round)) in doors.iter().zip(&ROUNDS).enumerate() {
        let world = stands(rail, s, side);
        let light = Light::load(ctx, scene, k)?;
        furnish(scene, ctx, round, world, Some(&light))?;
        if round.towel {
            scene.add(puddle(round, world));
        }
        if round.called {
            stand_open(scene, &light, world, (rail, s, side));
            behind_it(scene, ctx, &light, world)?;
        }
        offices.push(Office {
            into: world.inverse(),
            shining: lamps::shine(scene, ctx, round, world)?,
            says: Says::Wait,
            called: round.called,
        });
    }
    scene.set_environment(Some(light::reflections()));
    scene.fog = Some(Fog::new(0x23261d, 3.0, 60.0));
    // One light for the lamp that flickers and one for the sign, in whichever room one passes.
    let starter = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xeaffea, 0.0, 5.5));
    let called = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xff5a30, 0.0, 3.4));
    Ok(Box::new(move |scene: &mut Scene, time| {
        let at = scene
            .transform_mut(rider)
            .map_or(Vec3::ZERO, |t| t.position);
        let beat = flicker(time);
        for office in &mut offices {
            let here = office.into.transform_point3(at);
            if here.z.abs() > 6.5 || here.x.abs() > 9.0 {
                continue;
            }
            if office.called {
                office.says = office.says.step(time, here.x);
            }
            let (wait, next) = office.says.glow(time);
            let Shining {
                flickers,
                wait: upper,
                next: lower,
                ..
            } = office.shining;
            for (node, glows) in [
                (flickers, LAMP_GLOWS * beat),
                (upper, SIGN_GLOWS * wait),
                (lower, SIGN_GLOWS * next),
            ] {
                if let Some(material) = scene.material_mut(node) {
                    material.emissive = glows;
                }
            }
            let out = office.into.inverse();
            let lights = scene.point_lights_mut();
            if let Some(light) = lights.get_mut(starter) {
                light.position = out.transform_point3(lamp_at(FLICKERS) - Vec3::Y * 0.35);
                light.intensity = 1.5 * beat;
            }
            if let Some(light) = lights.get_mut(called) {
                light.position = out.transform_point3(SIGN + Vec3::new(-0.30, -0.05, 0.42));
                light.color = if wait > 0.0 {
                    [1.0, 0.13, 0.04]
                } else {
                    [0.12, 1.0, 0.30]
                };
                light.intensity = 0.55 * wait.max(next);
            }
        }
    }))
}

#[cfg(test)]
mod tests;
