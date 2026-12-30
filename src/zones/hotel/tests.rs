//! The fall and the rules of the house.

use std::sync::{Mutex, MutexGuard, PoisonError};

use relic::prelude::*;

use super::fall::{End, Path};
use super::plan::{BACK, Cell, FRONT, WIDE};

use crate::assets::Assets;
use crate::interact::film::Story;
use crate::interact::install;
use crate::zone::{BuildCtx, Zone};

mod lost;
mod story;

/// The room with its puzzle, as the player first finds it. One test at a time has one: it is big.
fn hall() -> (MutexGuard<'static, ()>, Zone) {
    static TURN: Mutex<()> = Mutex::new(());
    let turn = TURN.lock().unwrap_or_else(PoisonError::into_inner);
    let mut assets = Assets::new();
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "hotel",
    };
    let mut zone = super::build(&mut ctx).unwrap_or_else(|e| panic!("{e}"));
    install(&mut zone);
    (turn, zone)
}

const DT: f32 = 1.0 / 120.0;

#[test]
fn a_fall_never_jumps_and_stays_in_the_house() {
    for end in End::ALL {
        let path = Path::new(end);
        let long = path.seconds();
        assert!((3.5..14.0).contains(&long), "{end:?} takes {long} s");
        let mut last = path.at(0.0);
        for k in 1..(long / DT) as u32 {
            let now = path.at(k as f32 * DT);
            let far = now.at.distance(last.at);
            assert!(
                far < 11.0 * DT,
                "{end:?} is {} m/s fast at {}",
                far / DT,
                k as f32 * DT
            );
            let turned = now.turn.angle_between(last.turn);
            assert!(
                turned < 16.0 * DT,
                "{end:?} spins {} at {}",
                turned / DT,
                k as f32 * DT
            );
            assert!(now.at.x.abs() < WIDE - 0.5 && now.at.z > BACK + 0.5 && now.at.y > 0.6);
            last = now;
        }
    }
}

#[test]
fn a_piano_passes_every_wall_through_a_hole() {
    use super::plan::{ARCH_BC, ARCH_FE, DOOR_1, DOOR_2, DOOR_3, FLOORS, HOLE_CF, HOLE_DA, WALLS};
    let ways = End::ALL.map(|end| (end, Path::new(end)));
    for (end, path) in ways
        .into_iter()
        .chain([(End::Safe, Path::small(End::Safe))])
    {
        let mut last = path.at(0.0).at;
        for k in 1..(path.seconds() / DT) as u32 {
            let t = k as f32 * DT;
            let now = path.at(t).at;
            if now.z < FRONT + 0.3 {
                for (row, y) in FLOORS.into_iter().enumerate().skip(1) {
                    if (last.y - y) * (now.y - y) <= 0.0 && last.y != now.y {
                        let hole = match row {
                            1 => DOOR_3,
                            2 if now.x < 0.0 => HOLE_DA,
                            2 => HOLE_CF,
                            _ => DOOR_2,
                        };
                        let fits = now.x > hole.0 + 0.45 && now.x < hole.1 - 0.45;
                        assert!(fits, "{end:?} meets floor {row} at x {} after {t} s", now.x);
                    }
                }
                for x in [WALLS[1], WALLS[2]] {
                    if (last.x - x) * (now.x - x) <= 0.0 && last.x != now.x && now.y < FLOORS[3] {
                        let hole = match (x < 0.0, now.y > FLOORS[2]) {
                            (true, _) => DOOR_1,
                            (false, true) => ARCH_BC,
                            (false, false) => ARCH_FE,
                        };
                        let fits = now.y > hole.0 + 0.4 && now.y < hole.1 - 0.4;
                        assert!(fits, "{end:?} meets wall {x} at y {} after {t} s", now.y);
                    }
                }
            }
            last = now;
        }
    }
}

#[test]
fn it_lands_on_its_feet_by_the_down_of_the_room() {
    for (end, cell) in [(End::Bed, Cell::Bed), (End::Band, Cell::Band)] {
        let path = Path::new(end);
        let up = path.at(path.seconds()).turn * Vec3::Y;
        assert!(up.dot(-cell.down()) > 0.99, "{end:?} ends with {up} up");
    }
    let path = Path::new(End::Cloud);
    assert!((path.at(path.seconds()).turn * Vec3::Y).y > 0.99);
}

#[test]
fn small_things_touch_what_the_piano_lands_on() {
    for end in End::ALL {
        let path = Path::small(end);
        for (_, there) in path.hits(0.0, path.seconds()) {
            let nut = there.small(super::fittings::NUT);
            assert!((nut - there.at).dot(there.lean) > 0.3);
        }
    }
}

/// Prints what the room is made of, the heaviest first.
#[test]
fn nothing_is_there_twice() {
    let (_turn, zone) = hall();
    let mut places = std::collections::BTreeMap::new();
    for mesh in zone.scene.meshes() {
        let name = zone.scene.graph().node(mesh.node).map(|n| n.name.clone());
        let name = name.unwrap_or_default().to_string();
        if !name.contains("hotel-Both") {
            continue;
        }
        // Once today and once in 1936.
        let data = mesh.geometry.to_mesh_data();
        let first = data.vertices.first().map(|v| v.pos.map(f32::to_bits));
        let count = places
            .entry((name.clone(), first, data.vertices.len()))
            .or_insert(0);
        *count += 1;
        assert!(*count <= 2, "{name}");
    }
}

#[test]
#[ignore = "a measurement"]
fn weigh() {
    use std::collections::BTreeMap;
    let (_turn, zone) = hall();
    let mut sums: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for mesh in zone.scene.meshes() {
        let name = zone.scene.graph().node(mesh.node).map(|n| n.name.clone());
        let entry = sums
            .entry(name.unwrap_or_default().to_string())
            .or_default();
        entry.0 += 1;
        entry.1 += mesh.geometry.to_mesh_data().triangle_count();
    }
    let mut sums: Vec<_> = sums.into_iter().collect();
    sums.sort_by_key(|(_, (_, tris))| std::cmp::Reverse(*tris));
    for (name, (count, tris)) in sums {
        println!("{tris:>8} in {count:>3} {name}");
    }
}

#[test]
fn the_last_fall_comes_close_to_the_gallery_but_not_into_anybody() {
    use super::fall::Hit;
    use super::plan::{EDGE, GALLERY, RAIL};
    use crate::player::EYE_HEIGHT;
    let path = Path::new(End::Safe);
    let who = Vec3::new(0.6, GALLERY + EYE_HEIGHT, EDGE + 0.62);
    let mut near = f32::MAX;
    for k in 0..(path.seconds() / DT) as u32 {
        let now = path.at(k as f32 * DT);
        near = near.min(now.at.distance(who));
        // No corner of it reaches the rail.
        for x in [-0.75_f32, 0.75] {
            for (y, z) in [
                (-0.5_f32, 0.55_f32),
                (0.42, 0.55),
                (0.2, 0.78),
                (0.42, -0.8),
            ] {
                let corner = now.at + now.turn * Vec3::new(x, y, z);
                assert!(corner.z < EDGE - 0.25, "{corner} at {}", k as f32 * DT);
            }
        }
    }
    assert!((2.0..3.0).contains(&near), "{near} m");
    assert!(path.at(path.seconds()).at.y < RAIL);
    let order = [Hit::Crash, Hit::Caught, Hit::Torn, Hit::Smash].map(|hit| path.when(hit));
    assert!(order.is_sorted() && order[0].is_some(), "{order:?}");
}

/// Whether any part of the triangle `corners` is nearer than `radius` to the line through `path`.
fn stands_in(corners: [Vec3; 3], path: &[Vec3], radius: f32) -> bool {
    let [a, b, c] = corners;
    let (low, high) = (a.min(b).min(c) - radius, a.max(b).max(c) + radius);
    let near: Vec<_> = (path.windows(2))
        .filter(|pair| {
            let (p, q) = (pair[0], pair[1]);
            p.min(q).cmple(high).all() && p.max(q).cmpge(low).all()
        })
        .collect();
    if near.is_empty() {
        return false;
    }
    let long = a.distance(b).max(a.distance(c)).max(b.distance(c));
    let cells = (long / 0.12).ceil().clamp(1.0, 200.0) as u32;
    (0..=cells).any(|i| {
        (0..=cells - i).any(|j| {
            let (u, v) = (i as f32 / cells as f32, j as f32 / cells as f32);
            let at = a + (b - a) * u + (c - a) * v;
            near.iter().any(|pair| {
                let way = pair[1] - pair[0];
                let k = ((at - pair[0]).dot(way) / way.length_squared()).clamp(0.0, 1.0);
                (pair[0] + way * k).distance(at) < radius
            })
        })
    })
}

/// The rides hide what stands in their way, but this room shows its things of either year anew with
/// every frame: so nothing of it may stand there, seen or unseen.
#[test]
fn nothing_of_the_room_stands_in_the_tubes_of_the_rides() {
    use crate::links::join::{arrive, leave};
    use crate::zone::Gate;
    let (_turn, mut zone) = hall();
    let ahead = Vec3::new(0.0, -0.2, -1.0).normalize();
    let mut ways = Vec::new();
    for (gate, leaves) in [(zone.ways_out.first(), true), (zone.way_in.as_ref(), false)] {
        let Some(Gate::Chute(chute)) = gate else {
            panic!("the room has no slide there");
        };
        let way = if leaves {
            leave(chute, Vec3::ZERO, ahead, 2.0)
        } else {
            arrive(chute, Vec3::ZERO, ahead, 2.0)
        };
        // Right up to the lining: a centimetre of anything there is a hole in its wall.
        ways.push((way.bend().to_vec(), way.radius - 0.002));
    }
    let machine = zone.gameplay.film.as_ref().and_then(|f| f.machine.clone());
    let machine = machine.expect("somebody runs the house");
    for done in [0_u8, 0b11, 0b11_1111] {
        machine.borrow_mut().reset();
        machine.borrow_mut().restore(done, Story::default());
        if let Some(animate) = &mut zone.animate {
            animate(&mut zone.scene, 1.0 / 60.0);
        }
        for mesh in zone.scene.meshes() {
            let world = zone.scene.world_matrix(mesh.node);
            let data = mesh.geometry.to_mesh_data();
            let at = |i: u16| world.transform_point3(Vec3::from(data.vertices[usize::from(i)].pos));
            for (path, radius) in &ways {
                let inside = (data.indices.as_chunks::<3>().0.iter())
                    .find(|corners| stands_in(corners.map(at), path, *radius));
                let name = zone.scene.graph().node(mesh.node).map(|n| n.name.clone());
                assert!(
                    inside.is_none(),
                    "{name:?} stands in a tube at {} with {done:b} done",
                    inside.map_or(Vec3::ZERO, |corners| at(corners[0]))
                );
            }
        }
    }
}

/// The runner of the gallery lies with its face up, and what goes up the wall faces the room: from
/// behind one would see nothing of it but the black it leaves in the light.
#[test]
fn the_runner_shows_its_face() {
    use super::plan::{EDGE, GALLERY};
    let (_turn, zone) = hall();
    let graph = zone.scene.graph();
    let (mut floor, mut wall) = (0.0_f32, 0.0_f32);
    for mesh in zone.scene.meshes() {
        let named = graph.node(mesh.node).map(|n| n.name.contains("Carpet"));
        if named != Some(true) {
            continue;
        }
        let world = graph.world_matrix(mesh.node);
        let data = mesh.geometry.to_mesh_data();
        for face in data.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| {
                let vertex = &data.vertices[usize::from(face[k])];
                world.transform_point3(Vec3::from(vertex.pos))
            });
            let faces = (b - a).cross(c - a);
            let middle = (a + b + c) / 3.0;
            if middle.z < EDGE || middle.y < GALLERY {
                continue;
            }
            if middle.y < GALLERY + 0.04 {
                floor += faces.y;
            } else if middle.x < 0.1 - WIDE {
                wall += faces.x;
            }
        }
    }
    assert!(floor > 1.0 && wall > 1.0, "{floor} up, {wall} to the room");
}
