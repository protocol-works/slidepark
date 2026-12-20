//! The staff door that only 1988 has, and the room behind it: it can be found, it is what it looks
//! like, what hangs there can be had, and nobody is ever shut in.

use super::*;
use crate::input::Input;
use crate::interact::kit::find;
use crate::interact::runtime::ZoneRuntime;
use crate::player::{Player, collision_world};

const DT: f32 = 1.0 / 60.0;

/// The corners of everything called `name`.
fn bounds(zone: &Zone, name: &str) -> (Vec3, Vec3) {
    let nodes = find(&zone.scene, name);
    let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
    for mesh in zone
        .scene
        .meshes()
        .iter()
        .filter(|m| nodes.contains(&m.node))
    {
        let Geometry::Custom(data) = &mesh.geometry else {
            continue;
        };
        let place = zone.scene.world_matrix(mesh.node);
        for vertex in &data.vertices {
            let p = place.transform_point3(Vec3::from_array(vertex.pos));
            (low, high) = (low.min(p), high.max(p));
        }
    }
    assert!(low.x <= high.x, "there is no {name}");
    (low, high)
}

/// What is drawn in the doorway today and what stops the player and what they throw are the same
/// wall to a centimetre, and in 1988 nothing drawn bars it.
#[test]
fn the_wall_in_the_doorway_is_where_it_looks_to_be() {
    let zone = baths();
    let game = &zone.gameplay;
    assert_eq!(game.passages.len(), 1);
    let Collider::Box {
        center,
        half_extents,
        ..
    } = &game.passages[0]
    else {
        panic!("the passage is a box");
    };
    let (low, high) = (*center - *half_extents, *center + *half_extents);
    let tiles = bounds(&zone, "plant-door-tiles");
    let blocks = bounds(&zone, "plant-door-blocks");
    for (drawn, solid, what) in [
        (tiles.0.x, low.x, "its left"),
        (tiles.1.x, high.x, "its right"),
        (tiles.0.y, low.y, "its foot"),
        (tiles.1.y, high.y, "its top"),
        (tiles.1.z, high.z, "its face"),
        (blocks.0.z, low.z, "its back"),
    ] {
        assert!(
            (drawn - solid).abs() < 0.01,
            "{what}: {drawn} is drawn, {solid} is solid"
        );
    }
    // And it fills the opening that the frame leaves.
    let (a, b) = door::OPENING;
    assert!((low.x - a).abs() < 1e-3 && (high.x - b).abs() < 1e-3);
    assert!((high.y - door::TOP).abs() < 1e-3);
}

/// What one treads on from the door down to the room is drawn where the feet find it.
#[test]
fn there_is_a_floor_all_the_way_down() {
    let zone = baths();
    let nodes = find(&zone.scene, "plant-floor");
    let drawn = |x: f32, z: f32, y: f32| {
        zone.scene.meshes().iter().any(|mesh| {
            let Geometry::Custom(data) = &mesh.geometry else {
                return false;
            };
            nodes.contains(&mesh.node)
                && data.indices.as_chunks::<3>().0.iter().any(|three| {
                    let [a, b, c] =
                        [0, 1, 2].map(|k| Vec3::from_array(data.vertices[three[k] as usize].pos));
                    let side = |p: Vec3, q: Vec3| (q.x - p.x) * (z - p.z) - (q.z - p.z) * (x - p.x);
                    let sides = [side(a, b), side(b, c), side(c, a)];
                    [a, b, c].iter().all(|p| (p.y - y).abs() < 0.01)
                        && (sides.iter().all(|s| *s >= 0.0) || sides.iter().all(|s| *s <= 0.0))
                })
        })
    };
    let ((x0, x1), (z0, z1), _) = plant::LOBBY;
    let mut floors = plant::treads();
    floors.push(((x0, x1), (z0, z1), 0.0));
    for (x, z, y) in floors {
        for (s, t) in [(0.5, 0.5), (0.1, 0.1), (0.9, 0.9)] {
            let (x, z) = (x.0 + (x.1 - x.0) * s, z.0 + (z.1 - z.0) * t);
            assert!(
                drawn(x, z, y),
                "nothing is drawn under the feet at {x}, {y}, {z}"
            );
        }
    }
    let game = &zone.gameplay;
    let mut world = collision_world(&zone.colliders);
    let mut now = ZoneRuntime::new(game, &mut world);
    let mut player = Player::at(Pose::new(at(3.5, 8.6), 0.0));
    now.pass(game, &mut world, true, player.feet);
    let lobby = walk(&mut player, &world, &DOWN[..1]);
    assert!(lobby.y.abs() < 0.02, "the lobby is trodden at {}", lobby.y);
    let landing = walk(&mut player, &world, &DOWN[1..3]);
    assert!(
        (landing.y - plant::LANDING_Y).abs() < 0.02,
        "the landing is trodden at {}",
        landing.y
    );
}

/// Who looks today can tell that there is something: tiles of another batch, a step that leads
/// nowhere, light in one joint, and a lane that runs under the wall.
#[test]
fn today_hints_at_the_door() {
    let zone = baths();
    let shown = |name: &str| {
        let nodes = find(&zone.scene, name);
        !nodes.is_empty() && nodes.iter().all(|n| zone.scene.graph().world_visible(*n))
    };
    for name in [
        "plant-door-tiles",
        "plant-door-film",
        "plant-door-light",
        "plant-door-sill",
    ] {
        assert!(shown(name), "{name} is not to be seen today");
    }
    for name in ["plant-door-frame", "plant-plate"] {
        assert!(!shown(name), "{name} gives the door away");
    }
    // The sill stands out of the wall, and the lane reaches it.
    let sill = bounds(&zone, "plant-door-sill");
    assert!(sill.1.z > plant::FRONT + 0.03);
    let nodes = find(&zone.scene, "lane");
    let reaches = zone.scene.meshes().iter().any(|mesh| {
        let Geometry::Custom(data) = &mesh.geometry else {
            return false;
        };
        nodes.contains(&mesh.node)
            && data.vertices.iter().any(|v| {
                let p = Vec3::from_array(v.pos);
                p.y.abs() < 0.02
                    && p.x > door::OPENING.0
                    && p.x < door::OPENING.1
                    && (p.z - plant::FRONT).abs() < 0.02
            })
    });
    assert!(reaches, "the lane does not lead under the wall");
    // The tiles are of another colour than the wall they are in.
    let colour = |name: &str| {
        let node = find(&zone.scene, name)[0];
        let mesh = zone.scene.meshes().iter().find(|m| m.node == node);
        mesh.map(|m| m.material.color)
    };
    assert_ne!(colour("plant-door-tiles"), colour("walls"));
}

/// Walks `player` along `way` as far as the solid world lets it, and gives its feet.
fn walk(player: &mut Player, world: &PhysicsWorld, way: &[Vec3]) -> Vec3 {
    for to in way {
        for _ in 0..420 {
            let off = (*to - player.feet).with_y(0.0);
            if off.length() < 0.1 {
                break;
            }
            let ahead = (-off.x).atan2(-off.z);
            let input = Input {
                forward: 1.0,
                look_yaw: crate::script::wrap_angle(ahead - player.yaw),
                ..Input::default()
            };
            player.step(DT, &input, world);
        }
    }
    player.feet
}

const fn at(x: f32, z: f32) -> Vec3 {
    Vec3::new(x, 0.0, z)
}

/// Down from before the door, and back up.
const DOWN: [Vec3; 5] = [
    at(3.5, 6.45),
    at(4.5, 6.45),
    at(6.8, 6.45),
    at(6.8, 4.5),
    at(5.4, 3.9),
];
const UP: [Vec3; 5] = [
    at(6.8, 4.5),
    at(6.8, 6.45),
    at(4.5, 6.45),
    at(3.5, 6.45),
    at(3.5, 8.6),
];

/// Today the door is a wall from either side. With the goggles on one walks through it, down, and
/// out again, and wherever the goggles come off inside, they go on again.
#[test]
fn nobody_can_be_shut_in() {
    let zone = baths();
    let game = &zone.gameplay;
    let mut world = collision_world(&zone.colliders);
    let mut now = ZoneRuntime::new(game, &mut world);
    let mut player = Player::at(Pose::new(at(3.5, 8.6), 0.0));
    let outside = walk(&mut player, &world, &DOWN[..1]);
    assert!(outside.z > plant::FRONT, "through the wall at {outside}");
    assert!(!now.in_passage(outside), "up against the wall is not in it");

    now.pass(game, &mut world, true, player.feet);
    let inside = walk(&mut player, &world, &DOWN);
    assert!(
        (inside.y - plant::ROOM.2.0).abs() < 0.05,
        "the way down ends at {inside}"
    );
    now.pass(game, &mut world, false, player.feet);
    let back = walk(&mut player, &world, &UP);
    assert!(
        back.z < plant::LOBBY.1.1 && back.y.abs() < 0.05,
        "through the wall, or stuck, at {back}"
    );
    assert!(
        !now.in_passage(back),
        "the goggles would not go on at {back}"
    );
    now.pass(game, &mut world, true, player.feet);
    let out = walk(&mut player, &world, &UP[3..]);
    assert!(out.z > plant::FRONT + 0.5, "still inside at {out}");
}

/// Wherever one goes in there without the goggles, one never leaves the room, and nowhere but in the
/// doorway would the goggles refuse to go on.
#[test]
fn a_restless_player_stays_in_the_plant_room() {
    let zone = baths();
    let game = &zone.gameplay;
    let mut world = collision_world(&zone.colliders);
    let now = ZoneRuntime::new(game, &mut world);
    let start = at(5.4, 3.9).with_y(plant::ROOM.2.0);
    let mut player = Player::at(Pose::new(start, 0.0));
    let roll = |k: u32| {
        let x = (k as f32 * 12.9898).sin() * 43_758.547;
        x - x.floor()
    };
    let mut seen = std::collections::HashSet::new();
    for leg in 0..700_u32 {
        for frame in 0..48_u32 {
            let input = Input {
                forward: 1.0,
                look_yaw: if frame == 0 {
                    (roll(leg * 3) - 0.5) * std::f32::consts::TAU
                } else {
                    0.0
                },
                sprint: roll(leg * 3 + 1) > 0.5,
                jump: roll(leg * 3 + 2) > 0.4,
                ..Input::default()
            };
            player.step(DT, &input, &world);
            let (feet, eye) = (player.feet, player.eye());
            assert!(plant::holds(eye), "the eye is at {eye}");
            assert!(feet.y > plant::ROOM.2.0 - 0.1, "fell to {feet}");
            assert!(!now.in_passage(feet), "in the wall at {feet}");
        }
        seen.insert((
            (player.feet.x * 2.0).floor() as i32,
            (player.feet.z * 2.0).floor() as i32,
        ));
    }
    println!("{} quarters of a square metre", seen.len());
    assert!(seen.len() > 45, "only {} places can be reached", seen.len());
}

/// The wheel of the sluice hangs still on its hooks, can be thrown out through the open door, and
/// wherever else it is thrown it lies where somebody gets to, or hangs on its hooks again.
#[test]
fn the_wheel_cannot_be_lost() {
    let zone = baths();
    let game = &zone.gameplay;
    let mut world = collision_world(&zone.colliders);
    let mut now = ZoneRuntime::new(game, &mut world);
    let wheel = loose::WHEEL;
    let home = game.items[wheel].home;
    assert!(game.items[wheel].name.starts_with("wheel"));
    let throw = |now: &mut ZoneRuntime, from: Vec3, way: Vec3, spin: Vec3| {
        now.pick_up(wheel).expect("it is loose");
        let pose = Pose3::new(from, home.rotation);
        now.release(game, wheel, pose, way, spin);
        for _ in 0..60 * 16 {
            now.step(DT, game, None);
        }
        now.items[wheel].pose.position
    };
    let rests = throw(&mut now, home.position, Vec3::ZERO, Vec3::ZERO);
    assert!(
        rests.distance(home.position) < 0.03,
        "it falls off its hooks to {rests}, from {}",
        home.position
    );
    let spin = Vec3::new(0.0, 2.0, 1.0);
    now.pass(game, &mut world, true, at(3.5, 6.2));
    let from = Vec3::new(3.5, 1.4, 6.3);
    let out = throw(&mut now, from, Vec3::new(0.0, 1.5, 6.0), spin);
    assert!(out.z > plant::FRONT, "it lies at {out}");
    now.pass(game, &mut world, false, at(3.5, 8.2));

    let stands = [
        at(0.6, 9.2),
        at(3.4, 8.6),
        at(3.6, 3.0),
        at(3.7, -5.0),
        at(0.0, -10.8),
        at(-3.8, -2.0),
        at(0.0, -13.2),
        at(3.4, -19.0),
        at(5.4, 0.5).with_y(plant::ROOM.2.0),
        at(6.8, 6.4).with_y(plant::LANDING_Y),
    ];
    let mut lost = Vec::new();
    for (k, feet) in stands.into_iter().enumerate() {
        for j in 0..8 {
            let yaw = (j as f32 + 0.13 * k as f32) / 8.0 * std::f32::consts::TAU;
            let way = Vec3::new(yaw.cos(), 0.15 + 0.2 * (j % 3) as f32, yaw.sin());
            let end = throw(&mut now, feet + Vec3::Y * 1.35 + way * 0.2, way * 7.0, spin);
            let over =
                |p: &pools::Basin| end.x > p.x.0 && end.x < p.x.1 && end.z > p.z.0 && end.z < p.z.1;
            let pool = [pools::LONG, pools::SPLASH, pools::PLUNGE].iter().any(over);
            // On the water one swims or wades to it, on the deck one walks, and an arm is long
            // enough for what lies on the lockers.
            let afloat = pool && end.y > WATER_Y - 0.15;
            let deck = !pool && (-0.05..2.4).contains(&end.y) && end.z > ROOM_C.1.0;
            let hung = end.distance(home.position) < 0.05;
            if !(hung || plant::holds(end) || afloat || deck) {
                lost.push(format!(
                    "thrown from {feet} along {way:.1} it lies at {end:.2}"
                ));
            }
        }
    }
    assert!(lost.is_empty(), "{lost:#?}");
}

/// The valves as the marks say, the wheel on its spindle, and only then the sluice. The wheel is in
/// the room that has no door today, and in reach of whoever stands before it there.
#[test]
fn the_sluice_asks_for_the_valves_and_for_its_wheel() {
    let zone = baths();
    let game = &zone.gameplay;
    assert_eq!(game.puzzle.steps.len(), 3);
    assert_eq!(game.sockets[0].accepts, [loose::WHEEL]);
    assert_eq!(game.sockets[0].step, puzzle::FITTED);
    assert_eq!(game.fixtures[0].step, puzzle::OPENED);
    let home = game.items[loose::WHEEL].home.position;
    assert!(plant::holds(home));
    assert!(home.distance(game.sockets[0].rest.position) > 1.0);
    let eye = home.with_y(plant::ROOM.2.0 + 1.62) + Vec3::NEG_X * 1.2;
    assert!(eye.distance(home) < 2.0);
}

/// What swims beyond the window never swims into the window, the walls or the steps.
#[test]
fn the_turtle_keeps_clear_of_the_walls() {
    assert!(turtle::keeps_clear());
}
