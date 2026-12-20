//! What must hold of the baths whatever they look like.

mod afloat;
mod behind;
mod shaders;

use std::collections::BTreeMap;

use super::puzzle::Built;
use super::*;
use crate::assets::Assets;
use crate::interact::spec::{EffectKind, Gameplay, Pose3, Trigger};

/// The puzzle's things in an empty scene, for the valve states in `answer`.
fn puzzle(answer: [u8; 3]) -> (Scene, Gameplay) {
    let mut assets = Assets::new();
    let mut scene = blank_scene(0);
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "deep-end",
    };
    let mats = Mats::load(&mut ctx, &mut scene).expect("the materials load");
    let stuff = Stuff::new(&mut ctx, &mut scene);
    let Built { game, .. } = puzzle::build(&mut scene, &mats, &stuff, answer);
    (scene, game)
}

/// Name, place and shape of every mesh that is there with the goggles off.
fn seen_today(scene: &Scene, game: &Gameplay) -> Vec<String> {
    let mut shown: BTreeMap<NodeId, bool> = BTreeMap::new();
    for effect in &game.effects {
        if let EffectKind::Show(node) = effect.kind {
            let twice = shown.insert(node, effect.trigger == Trigger::Now);
            assert!(twice.is_none(), "two effects show one node");
        }
    }
    scene
        .meshes()
        .iter()
        .filter(|mesh| shown.get(&mesh.node).copied().unwrap_or(true))
        .filter(|mesh| {
            // Who sees this one has been through a door that is not there today.
            let node = scene.graph().node(mesh.node);
            node.is_some_and(|n| n.name != marks::SEALED)
        })
        .map(|mesh| {
            let name = scene
                .graph()
                .node(mesh.node)
                .map_or("", |n| n.name.as_str());
            format!(
                "{name} {:?} {:?}",
                scene.world_matrix(mesh.node),
                mesh.geometry
            )
        })
        .collect()
}

#[test]
fn today_gives_nothing_away() {
    let (scene, game) = puzzle(puzzle::ANSWER);
    let today = seen_today(&scene, &game);
    assert!(today.len() > 20);
    for other in [[1, 0, 0], [3, 5, 1], [4, 1, 3]] {
        let (scene, game) = puzzle(other);
        assert!(
            today == seen_today(&scene, &game),
            "{other:?} looks different today"
        );
    }
}

#[test]
fn the_plates_of_1988_differ_with_the_answer() {
    let plates = |answer| {
        let (scene, _) = puzzle(answer);
        let shapes: Vec<String> = scene
            .meshes()
            .iter()
            .filter(|m| {
                scene
                    .graph()
                    .node(m.node)
                    .is_some_and(|n| [marks::SEALED, "depth-then"].contains(&n.name.as_str()))
            })
            .map(|m| format!("{:?}", m.geometry))
            .collect();
        shapes
    };
    let right = plates(puzzle::ANSWER);
    assert_eq!(right.len(), 3);
    assert!(right != plates([1, 0, 0]));
}

/// A figure in metres anywhere else in the baths would be taken for one of the three.
#[test]
fn no_depth_is_shown_but_those_of_the_marks() {
    let zone = baths();
    let mut seen: BTreeMap<String, usize> = BTreeMap::new();
    for mesh in zone.scene.meshes() {
        let name = zone
            .scene
            .graph()
            .node(mesh.node)
            .map_or("", |n| n.name.as_str());
        let on_signs = [
            "depth-then",
            marks::SEALED,
            "plates",
            "plant-number",
            "plant-papers",
            "plant-plate",
            "dials",
            "locker-numbers",
        ];
        let Geometry::Custom(data) = &mesh.geometry else {
            continue;
        };
        if !on_signs.contains(&name) {
            continue;
        }
        if data.vertices.iter().any(|v| v.uv[1] < signs::DEPTH_ROWS) {
            *seen.entry(name.to_owned()).or_default() += 1;
        }
    }
    let seen: Vec<_> = seen.into_iter().collect();
    assert_eq!(
        seen,
        [(marks::SEALED.to_owned(), 1), ("depth-then".to_owned(), 2)]
    );
}

/// Today both that are gone have left the same behind, each where its plate was.
#[test]
fn every_mark_has_left_its_trace() {
    let traces = skin::traces();
    for (trace, (frame, u, v)) in traces.iter().zip(marks::places().into_iter().skip(1)) {
        let at = frame.at(u, v, 0.0);
        let middle = match trace[0] {
            code if code >= 24.0 => Vec3::new(trace[1], HALL_H, trace[2]),
            _ => Vec3::new(-ROOM_C.0, trace[2], trace[1]),
        };
        assert!(middle.distance(at) < 1e-3, "{trace:?} is not at {at}");
        for gone in skin::GONE.iter().filter(|gone| gone[0] == trace[0]) {
            let off = Vec2::new(gone[1] - trace[1], gone[2] - trace[2]).length();
            assert!(off > gone[3] * 1.4 + 0.25, "{gone:?} has taken {trace:?}");
        }
    }
}

#[test]
fn what_floats_goes_round_faster_the_nearer_it_is() {
    let turns = whirl::angular_speeds();
    for pair in turns.windows(2) {
        assert!(pair[0].1 > pair[1].1, "{turns:?}");
    }
    // It is all down before the way out opens.
    let (from, long, _) = whirl::GULPS[whirl::GULPS.len() - 1];
    assert!(from + long < whirl::SECONDS);
    assert!(whirl::level(from) < POOL_Y.1);
}

/// Everything afloat goes round the drain, comes to lie on the tiles one after another, and leaves
/// the way to the slide and the grate free; but for the duck, which the last of it plays with.
#[test]
fn what_floats_lies_down_one_by_one_and_out_of_the_way() {
    let mut assets = Assets::new();
    let mut scene = blank_scene(0);
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "deep-end",
    };
    let mats = Mats::load(&mut ctx, &mut scene).expect("the materials load");
    let stuff = Stuff::new(&mut ctx, &mut scene);
    let mut baths = Baths {
        ctx: &mut ctx,
        scene,
        colliders: Vec::new(),
        probe_lit: Vec::new(),
        baked: crate::zone::BakedLights::default(),
        mats,
        stuff,
    };
    let mut things = flotsam::build(&mut baths);
    assert_eq!(things.len(), flotsam::OWN);
    things.extend(flotsam::thrown_in(&mut baths.scene, &baths.mats).0);
    let whirl = whirl::Whirl::new(&things);
    let (ends, rounds) = (whirl.ends(), whirl.rounds());
    for (k, ((at, dry), rounds)) in ends.iter().zip(&rounds).enumerate() {
        println!("{k}: dry at {dry:.1} s, {at:.2}, {rounds:.1} times round");
        assert!(
            at.x.abs() < POOL_X && at.z > POOL_Z.0 && at.z < POOL_Z.1,
            "{k} left the pool"
        );
        assert!(*dry < whirl::SECONDS, "{k} is still afloat");
    }
    // The bed and the tube circle it plainly, and end up on either side of the way to the slide.
    assert!(rounds[0] > 1.5 && rounds[1] > 3.0);
    let yaw = whirl.last_yaw(0);
    for k in -4..=4 {
        let x = ends[0].0.x + yaw.sin() * 0.21 * k as f32;
        assert!(x.abs() > 0.3 + 0.35, "the bed lies in the way");
    }
    assert!(ends[1].0.x.abs() > 0.48 + 0.35, "the tube lies in the way");
    // The duck is the last to go round, over the grate.
    let duck = flotsam::OWN + 2;
    assert!(rounds[duck] > 4.0);
    assert!(ends[duck].0.distance(DRAIN) < 0.6);
    // They come aground at different times, over half of the while the pool takes.
    let mut dry: Vec<f32> = ends.iter().map(|(_, t)| *t).collect();
    dry.sort_by(f32::total_cmp);
    assert!(dry[dry.len() - 1] - dry[0] > 10.0, "{dry:?}");
}

#[test]
fn the_leak_falls_into_the_long_pool() {
    let foot = leak::foot();
    assert!(foot.x.abs() < POOL_X - 0.3);
    assert!(foot.z > POOL_Z.0 + 0.3 && foot.z < POOL_Z.1 - 1.4);
    assert!((foot.y - pool_floor(foot.z)).abs() < 1e-4);
}

#[test]
fn fallen_tiles_lie_on_the_deck() {
    for gone in &skin::GONE {
        let Some(place) = skin::below(gone) else {
            continue;
        };
        let at = place.foot + place.out * 0.5;
        assert!(at.x.abs() < HALL_X, "{gone:?}");
        for pool in [pools::LONG, pools::SPLASH, pools::PLUNGE] {
            let over = at.x > pool.x.0 && at.x < pool.x.1 && at.z > pool.z.0 && at.z < pool.z.1;
            assert!(!over, "{gone:?} drops its tiles into a pool");
        }
    }
}

#[test]
fn the_valves_do_not_start_at_the_answer() {
    let (_, game) = puzzle(puzzle::ANSWER);
    for (toy, state) in &game.codes[0].dials {
        assert_ne!(game.toys[*toy].start, *state);
        assert!(*state < game.toys[*toy].states);
    }
}

#[test]
fn the_level_can_be_read_back_as_a_time() {
    for k in 0..=120 {
        let t = whirl::SECONDS * k as f32 / 120.0;
        let back = whirl::time_of(whirl::level(t));
        assert!((back - t).abs() < 0.02, "{t} came back as {back}");
    }
}

#[test]
fn every_pool_can_be_climbed_out_of() {
    use pools::{LONG_STEPS, PLUNGE_STEPS, SPLASH_STEPS};
    for flight in [LONG_STEPS, SPLASH_STEPS, PLUNGE_STEPS] {
        let rise = -flight.floor / flight.risers as f32;
        assert!(rise < 0.42, "a riser of {rise} m");
    }
    // Treading water, the eye stays above it.
    const { assert!(TREAD_Y + 1.62 > WATER_Y + 0.2) };
    // And the slope to the deep end can be walked up.
    let slope = (POOL_Y.0 - POOL_Y.1) / (SLOPE_Z.0 - SLOPE_Z.1);
    assert!(slope.atan().to_degrees() < 30.0);
}

/// The baths as they are played, unbaked.
fn baths() -> Zone {
    let mut assets = Assets::new();
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "deep-end",
    };
    let mut zone = build(&mut ctx).expect("the baths build");
    crate::interact::install(&mut zone);
    zone
}

/// Triangles of everything that is shown at once; the two years never are.
fn shown(zone: &Zone) -> usize {
    let there = |node| zone.scene.graph().world_visible(node);
    let meshes = zone.scene.meshes().iter().filter(|m| there(m.node));
    meshes
        .map(|mesh| match &mesh.geometry {
            Geometry::Custom(data) => data.indices.len() / 3,
            _ => 0,
        })
        .sum()
}

#[test]
fn stays_within_its_budget() {
    let mut zone = baths();
    let mut by_name: BTreeMap<String, (usize, usize)> = BTreeMap::new();
    for mesh in zone.scene.meshes() {
        let name = zone
            .scene
            .graph()
            .node(mesh.node)
            .map_or("", |n| n.name.as_str());
        let entry = by_name.entry(name.to_owned()).or_default();
        entry.0 += 1;
        if let Geometry::Custom(data) = &mesh.geometry {
            assert!(data.vertices.len() < 65_535, "{name}");
            entry.1 += data.indices.len() / 3;
        }
    }
    let mut rows: Vec<_> = by_name.into_iter().collect();
    rows.sort_by_key(|(_, (_, triangles))| std::cmp::Reverse(*triangles));
    let total: usize = rows.iter().map(|(_, (_, triangles))| triangles).sum();
    let list: Vec<String> = rows
        .iter()
        .take(40)
        .map(|(n, (m, t))| format!("{n}: {m} meshes, {t}"))
        .collect();
    println!("{total} triangles in both years\n{}", list.join("\n"));
    let shadows = zone.scene.meshes().iter().filter(|m| m.cast_shadow).count();
    println!(
        "{} meshes, {shadows} with shadows",
        zone.scene.meshes().len()
    );
    let mut casters: BTreeMap<&str, usize> = BTreeMap::new();
    for mesh in zone.scene.meshes().iter().filter(|m| m.cast_shadow) {
        if zone.scene.graph().world_visible(mesh.node) {
            let name = zone.scene.graph().node(mesh.node);
            *casters
                .entry(name.map_or("", |n| n.name.as_str()))
                .or_default() += 1;
        }
    }
    println!("casting shadows today: {casters:?}");
    let today = shown(&zone);
    crate::interact::show_then(&mut zone);
    let then = shown(&zone);
    println!("{today} triangles today, {then} in 1988");
    assert!(today < 620_000, "{today} triangles today");
    assert!(then < 640_000, "{then} triangles in 1988");
}

/// How near a triangle comes to the axis through `at` along `z`.
fn off_axis(corners: [Vec3; 3], at: Vec3) -> f32 {
    let p = corners.map(|c| (c - at).truncate());
    let sides = [(p[0], p[1]), (p[1], p[2]), (p[2], p[0])];
    let turns = sides.map(|(a, b)| a.perp_dot(b));
    if turns.iter().all(|t| *t > 0.0) || turns.iter().all(|t| *t < 0.0) {
        return 0.0;
    }
    sides
        .map(|(a, b)| {
            let way = b - a;
            let t = (-a.dot(way) / way.length_squared().max(1e-12)).clamp(0.0, 1.0);
            (a + way * t).length()
        })
        .into_iter()
        .fold(f32::MAX, f32::min)
}

#[test]
fn nothing_tiled_crosses_a_mouth() {
    let zone = baths();
    let mouths = [Vec3::new(0.0, slide::IN_Y, ROOM_A.1.1), MOUTH];
    let mut near = [f32::MAX; 2];
    for mesh in zone.scene.meshes() {
        let name = zone
            .scene
            .graph()
            .node(mesh.node)
            .map_or("", |n| n.name.as_str());
        let (Geometry::Custom(data), false) = (
            &mesh.geometry,
            ["tube", "slot", "grating"]
                .iter()
                .any(|own| name.starts_with(own)),
        ) else {
            continue;
        };
        let place = zone.scene.world_matrix(mesh.node);
        for corners in data.indices.as_chunks::<3>().0 {
            let corners = corners.map(|k| {
                let at = data.vertices[usize::from(k)].pos;
                place.transform_point3(Vec3::from_array(at))
            });
            for (mouth, near) in mouths.iter().zip(&mut near) {
                let z = corners.map(|c| c.z - mouth.z);
                if z.iter().all(|z| *z > 0.3) || z.iter().all(|z| *z < -0.3) {
                    continue;
                }
                let off = off_axis(corners, *mouth);
                // The holes in the tiles are polygons, a little inside their circles.
                assert!(
                    off > slide::COLLAR - 0.01,
                    "{name} comes within {off} m of the axis of the mouth at {mouth}"
                );
                *near = near.min(off);
            }
        }
    }
    assert!(
        near.iter().all(|near| *near < slide::COLLAR + 0.1),
        "the walls round the mouths were not looked at: {near:?}"
    );
}

/// Walls and ceilings have one side only, so some things are there to stop the sun.
#[test]
fn nothing_lets_the_sun_in() {
    let zone = baths();
    for name in [
        "earth",
        "walls",
        "far-walls",
        "plunge-walls",
        "deck",
        "pools",
        "dado",
        "coping",
        "kerb",
        "ribs",
        "purlins",
    ] {
        let nodes = crate::interact::kit::find(&zone.scene, name);
        let shown = |node| zone.scene.graph().world_visible(node);
        let mut casts = zone
            .scene
            .meshes()
            .iter()
            .filter(|m| nodes.contains(&m.node));
        assert!(
            casts.any(|m| m.cast_shadow && shown(m.node)),
            "the sun shines through {name}"
        );
    }
}

/// What is in a wall on purpose: the pool there with all that is in it, the boat, the diving
/// board and the lounger. Nothing else may reach into a wall, or out of it in the next room.
#[test]
fn nothing_else_is_stuck_in_a_wall() {
    const MEANT: [&str; 10] = [
        "basin",
        "boat",
        "diving-board",
        "duck",
        "lane",
        "lounger",
        "mouldings",
        "plant-",
        "upright",
        "wall-rings",
    ];
    let zone = baths();
    for mesh in zone.scene.meshes() {
        let graph = zone.scene.graph();
        let name = graph.node(mesh.node).map_or("", |n| n.name.as_str());
        let Geometry::Custom(data) = &mesh.geometry else {
            continue;
        };
        if MEANT.iter().any(|meant| name.starts_with(meant)) {
            continue;
        }
        let place = zone.scene.world_matrix(mesh.node);
        for vertex in &data.vertices {
            let p = place.transform_point3(Vec3::from_array(vertex.pos));
            if p.y < 0.05 || p.y > ROOM_A.2 {
                continue;
            }
            let way = p.x.abs() < ARCH.0 + 0.1 && p.y < ARCH.1 + 0.1;
            let near = p.z > HALL_Z.1 + 0.03 && p.z < ROOM_A.1.0 - 0.03;
            let far = p.z < HALL_Z.0 - 0.03 && p.z > ROOM_C.1.1 + 0.03;
            assert!(way || !(near || far), "{name} is in a wall at {p}");
            let half = match p.z {
                z if z > HALL_Z.1 + 0.1 => ROOM_A.0,
                z if z > HALL_Z.0 - 0.1 => HALL_X,
                _ => ROOM_C.0,
            };
            assert!(p.x.abs() < half + 0.03, "{name} is in a wall at {p}");
        }
    }
}
