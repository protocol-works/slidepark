//! What must not break: today gives nothing away, the water stays over the player's eyes, and
//! the wheel is out of reach until the water is down.

use std::f32::consts::PI;

use super::*;
use crate::assets::Assets;
use crate::input::Input;
use crate::interact::runtime::ZoneRuntime;
use crate::interact::spec::{Effect, EffectKind, Gameplay, Pose3, Trigger};
use crate::player::{Player, collision_world};
use crate::script::Step;
use crate::zone::Pose;

/// Eye height of a player at the top of a jump, and how far they reach from there.
const JUMPING_EYE: f32 = 2.43;
const REACH: f32 = 2.2;

/// The cistern's walls, and what is in it to play with.
fn cistern_with_walls() -> (Vec<Collider>, Gameplay) {
    let mut assets = Assets::new().with_max_texels(Some(8));
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "cistern",
    };
    let mut zone = build(&mut ctx).expect("the cistern builds");
    let plan = zone.puzzle.take().expect("the cistern has a puzzle");
    let gameplay = plan(&mut zone.scene);
    (zone.colliders, gameplay)
}

/// The zone with its gauges wanting the bands `right`, its interactive things in place.
fn cistern(right: [u8; 2]) -> (Scene, Gameplay) {
    let mut assets = Assets::new().with_max_texels(Some(8));
    let mut ctx = BuildCtx {
        assets: &mut assets,
        dir: "cistern",
    };
    let mut zone = build_for(&mut ctx, right).expect("the cistern builds");
    let plan = zone.puzzle.take().expect("the cistern has a puzzle");
    let gameplay = plan(&mut zone.scene);
    (zone.scene, gameplay)
}

/// Whether `effect` shows its node today.
fn shows_now(effect: &Effect) -> Option<(NodeId, bool)> {
    match (effect.kind, effect.trigger) {
        (EffectKind::Show(node), Trigger::Now) => Some((node, true)),
        (EffectKind::Show(node), Trigger::Then) => Some((node, false)),
        _ => None,
    }
}

/// Every mesh that can be seen today, with its place.
fn seen_today(scene: &Scene, gameplay: &Gameplay) -> Vec<(String, String)> {
    let told: Vec<(NodeId, bool)> = gameplay.effects.iter().filter_map(shows_now).collect();
    scene
        .meshes()
        .iter()
        .filter(|mesh| {
            told.iter()
                .find(|(node, _)| *node == mesh.node)
                .map_or_else(|| scene.graph().world_visible(mesh.node), |(_, now)| *now)
        })
        .map(|mesh| {
            let name = scene
                .graph()
                .node(mesh.node)
                .map_or_else(String::new, |node| node.name.clone());
            (name, format!("{:?}", scene.world_matrix(mesh.node)))
        })
        .collect()
}

#[test]
fn today_looks_the_same_whatever_the_gauges_want() {
    let (scene, gameplay) = cistern(puzzle::RIGHT);
    let today = seen_today(&scene, &gameplay);
    assert!(today.len() > 50, "only {} meshes are seen", today.len());
    assert!(!today.iter().any(|(name, _)| name.starts_with("then-")));
    for right in [[0, 0], [5, 2], [2, 5]] {
        let (scene, gameplay) = cistern(right);
        assert_eq!(
            today,
            seen_today(&scene, &gameplay),
            "with the bands {right:?}"
        );
    }
}

#[test]
fn the_tags_hang_at_the_right_bands_then() {
    for right in [puzzle::RIGHT, [5, 0]] {
        let (scene, gameplay) = cistern(right);
        let tags = crate::interact::kit::find(&scene, "then-tag");
        assert_eq!(tags.len(), 4, "a face and a back for each gauge");
        for tag in &tags {
            let shown = gameplay
                .effects
                .iter()
                .filter(|e| e.kind == EffectKind::Show(*tag) && e.trigger == Trigger::Then)
                .count();
            assert_eq!(shown, 1);
        }
        assert_eq!(gameplay.codes[0].dials, [(0, right[0]), (1, right[1])]);
    }
}

/// Whatever the gauges want, the script turns each wheel to its band: the inlet's first but for
/// one, so that the water comes down as that one is turned.
#[test]
fn the_script_finds_every_pair_of_bands() {
    for right in [puzzle::RIGHT, [0, 0], [5, 5], [2, 4], [1, 3]] {
        let (_, gameplay) = cistern(right);
        let wheels = &gameplay.toys[..2];
        let mut stand: Vec<f32> = wheels.iter().map(|w| f32::from(w.start)).collect();
        let (mut hand, mut last) = (None, None);
        for step in &gameplay.solve {
            match step {
                Step::LookAt(at) => {
                    hand = wheels.iter().position(|w| w.focus.distance(*at) < w.radius);
                }
                Step::Wind { turns, .. } => {
                    let Some(n) = hand else { continue };
                    stand[n] += turns * std::f32::consts::TAU / valves::TURN.travel;
                    last = Some(n);
                }
                _ => {}
            }
        }
        let ends = stand
            .iter()
            .map(|s| (s.round() as i32).rem_euclid(i32::from(valves::BANDS)) as u8);
        assert!(ends.eq(right), "{right:?} and not {stand:?}");
        assert!(last == Some(0) || right[0] == wheels[0].start);
    }
}

#[test]
fn no_node_is_told_twice_whether_to_show() {
    let (_, gameplay) = cistern(puzzle::RIGHT);
    let mut nodes: Vec<String> = gameplay
        .effects
        .iter()
        .filter_map(|e| match e.kind {
            EffectKind::Show(node) => Some(format!("{node:?}")),
            _ => None,
        })
        .collect();
    let all = nodes.len();
    nodes.sort();
    nodes.dedup();
    assert_eq!(all, nodes.len());
}

#[test]
fn the_wheel_comes_within_reach_only_with_the_water() {
    let (_, gameplay) = cistern(puzzle::RIGHT);
    let wheel = &gameplay.items[0];
    let pick = (wheel.half.length() * 0.9).max(0.2);
    let high = wheel.home.position.y;
    assert!(
        high - JUMPING_EYE > REACH + pick,
        "the wheel at {high} can be snatched by jumping"
    );
    let down = high - (HIGH - LOW);
    assert!(
        down - 1.62 < REACH - 0.6,
        "the wheel at {down} is still out of reach"
    );
}

#[test]
fn the_water_never_reaches_the_player() {
    const { assert!(LOW > JUMPING_EYE + 0.2) };
    let (_, gameplay) = cistern(puzzle::RIGHT);
    for water in &gameplay.waters {
        assert!(water.flipped);
        assert_eq!(water.follows, Some(0), "every water comes down together");
        assert!(water.min.y - (HIGH - LOW) > JUMPING_EYE);
    }
    assert!(matches!(gameplay.effects[0].kind, EffectKind::Move { to, .. } if to.y == LOW));
}

#[test]
fn nothing_falls_down() {
    let (_, gameplay) = cistern(puzzle::RIGHT);
    assert!(gameplay.items.len() >= 12);
    assert!(!gameplay.marks.is_empty(), "there is something to throw at");
    for item in &gameplay.items {
        assert!(item.nature.gravity <= 0.0, "the {} falls down", item.name);
    }
}

#[test]
fn no_mesh_is_heavier_than_it_needs_to_be() {
    let (scene, _) = cistern(puzzle::RIGHT);
    let mut heavy: Vec<(usize, String)> = Vec::new();
    for mesh in scene.meshes() {
        let data = mesh.geometry.to_mesh_data();
        let name = scene
            .graph()
            .node(mesh.node)
            .map_or_else(String::new, |node| node.name.clone());
        let vertices = data.vertices.len();
        assert!(vertices < 65_535, "{name} has {vertices} vertices");
        let triangles = data.indices.len() / 3;
        match heavy.iter_mut().find(|(_, n)| *n == name) {
            Some((sum, _)) => *sum += triangles,
            None => heavy.push((triangles, name)),
        }
    }
    heavy.sort_by(|a, b| b.cmp(a));
    for (triangles, name) in heavy.iter().take(24) {
        println!("{triangles:>8}  {name}");
    }
}

#[test]
fn whatever_is_thrown_at_the_bell_rings_it() {
    let (zone, gameplay) = cistern_with_walls();
    let hand = Vec3::new(-0.3, 1.4, -0.3);
    let mut missed = Vec::new();
    for (index, item) in gameplay.items.iter().enumerate() {
        let mut walkers = collision_world(&zone);
        let mut runtime = ZoneRuntime::new(&gameplay, &mut walkers);
        runtime.pick_up(index);
        let to = gameplay.marks[0].centre;
        // The arc the game gives a throw at a mark.
        let seconds = ((to - hand).length() / 9.5).clamp(0.22, 1.5);
        let throw = (to - hand) / seconds + Vec3::Y * (0.5 * 9.81 * item.nature.gravity * seconds);
        let pose = Pose3::new(hand, Quat::IDENTITY);
        runtime.release(&gameplay, index, pose, throw, Vec3::ZERO);
        let mut rang = false;
        for _ in 0..180 {
            rang |= runtime.step(1.0 / 60.0, &gameplay, None).struck == Some(0);
        }
        if !rang {
            missed.push(item.name);
        }
    }
    assert!(missed.is_empty(), "these miss the bell: {missed:?}");
}

#[test]
fn a_restless_player_stays_in_and_under_the_water() {
    let (walls, gameplay) = cistern_with_walls();
    let mut walkers = collision_world(&walls);
    // The gate is shut: this is the hall as it is found.
    let _runtime = ZoneRuntime::new(&gameplay, &mut walkers);
    let mut player = Player::at(Pose::new(Vec3::new(0.3, 0.0, 9.0), 0.0));
    let dt = 1.0 / 60.0;
    let mut seen = std::collections::HashSet::new();
    let mut highest = 0.0_f32;
    for leg in 0..1500_u32 {
        let way = geo::between(leg * 4, -PI, PI);
        for frame in 0..54_u32 {
            let input = Input {
                forward: 1.0,
                look_yaw: if frame == 0 { way } else { 0.0 },
                sprint: geo::hash(leg * 4 + 1) > 0.4,
                jump: geo::hash(leg * 4 + 2) > 0.35,
                ..Input::default()
            };
            player.step(dt, &input, &walkers);
            let (feet, eye) = (player.feet, player.eye());
            assert!(eye.y < LOW - 0.02, "eyes in the water at {eye}");
            assert!(
                feet.x > WEST - 0.3
                    && feet.x < EAST + 0.3
                    && feet.z > NORTH - 0.3
                    && feet.z < SOUTH + 0.3,
                "out of the hall at {feet}"
            );
            assert!(feet.y > -0.3, "fell through at {feet}");
            highest = highest.max(feet.y);
        }
        seen.insert((player.feet.x.floor() as i32, player.feet.z.floor() as i32));
    }
    println!(
        "reached {} square metres, {highest:.2} m up at most",
        seen.len()
    );
    assert!(
        seen.len() > 180,
        "only {} square metres can be reached",
        seen.len()
    );
}

/// What floats lies in the open water: nothing has to come out of the brick first.
#[test]
fn what_floats_lies_still_where_it_was_put() {
    let (walls, gameplay) = cistern_with_walls();
    let mut walkers = collision_world(&walls);
    let mut runtime = ZoneRuntime::new(&gameplay, &mut walkers);
    for (index, item) in gameplay.items.iter().enumerate() {
        runtime.pick_up(index);
        runtime.release(&gameplay, index, item.home, Vec3::ZERO, Vec3::ZERO);
    }
    for _ in 0..600 {
        runtime.step(1.0 / 60.0, &gameplay, None);
    }
    for (item, state) in gameplay.items.iter().zip(&runtime.items) {
        let now = state.pose.position;
        let moved = now.distance(item.home.position);
        assert!(
            moved < 0.35,
            "{} went {moved:.2} m, from {} to {now}",
            item.name,
            item.home.position
        );
    }
}

/// Whatever goes up into the water throws up a crown as it does, however hard it was thrown.
#[test]
fn a_hard_throw_splashes_the_moment_it_goes_in() {
    for speed in [2.0, 8.0, 14.0, 20.0] {
        let mut assets = Assets::new().with_max_texels(Some(8));
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "cistern",
        };
        let mut zone = build(&mut ctx).expect("the cistern builds");
        let plan = zone.puzzle.take().expect("the cistern has a puzzle");
        let gameplay = plan(&mut zone.scene);
        let mut animate = zone.animate.take().expect("the cistern moves");
        let node = gameplay.items[0].parts[0];
        let (x, z) = (-1.2, -0.9);
        let dt = 1.0 / 60.0;
        let shown = |scene: &Scene| {
            (crate::interact::kit::find_all(scene, |name| name == "splash").into_iter()).any(|id| {
                scene
                    .graph()
                    .node(id)
                    .is_some_and(|node| node.transform.visible)
            })
        };
        let mut y = HIGH - 0.4;
        for tick in 0..90 {
            if let Some(t) = zone.scene.transform_mut(node) {
                t.position = Vec3::new(x, y, z);
            }
            animate(&mut zone.scene, tick as f32 * dt);
            assert_eq!(shown(&zone.scene), y >= HIGH, "at {speed} m/s, {y:.2} m up");
            if y >= HIGH {
                break;
            }
            y += speed * dt;
        }
        assert!(y >= HIGH, "it never got there");
    }
}
