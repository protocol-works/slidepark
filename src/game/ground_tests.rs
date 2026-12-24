//! What looks like floor is floor: wherever the player can get to on foot, they stand on what
//! they see. It finds holes nobody meant and invisible ledges alike.

use std::collections::{HashMap, VecDeque};

use relic::core::plane_mesh;
use relic::physics::{PhysicsShape, PhysicsWorld, RigidBody};
use relic::prelude::*;

use super::Game;
use crate::bake::BakeQuality;
use crate::input::Input;
use crate::player::{Player, RADIUS};
use crate::world::{LoadOptions, World};
use crate::zone::{Collider, Exit, Pose};
use crate::zones::deep_sky::plan::CLOUD;
use crate::zones::{DEEP_END, DEEP_SKY, ZONES};

const TICK: f32 = 1.0 / 60.0;
/// How far apart the places are that are tried.
const PACE: f32 = 0.45;
/// How far the floor one stands on may be off the floor one sees. A heap, a bench or a drum is
/// solid as the box round it, and at its edge there is a little air under the player; half a
/// metre of it is a step that is not there.
const OFF: f32 = 0.5;

/// Everything visible in `scene`, to be looked down at.
fn seen(scene: &Scene) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    for mesh in scene.meshes() {
        if !scene.graph().world_visible(mesh.node) {
            continue;
        }
        let (scale, rotation, position) = scene
            .world_matrix(mesh.node)
            .to_scale_rotation_translation();
        let data = std::sync::Arc::new(mesh.geometry.to_mesh_data());
        world.add_body(
            RigidBody::fixed(PhysicsShape::trimesh_scaled(data, scale))
                .with_position(position)
                .with_rotation(rotation),
        );
    }
    // Water is a floor to whoever it bears.
    for water in scene.waters() {
        if !scene.graph().world_visible(water.node) {
            continue;
        }
        let (scale, rotation, position) = scene
            .world_matrix(water.node)
            .to_scale_rotation_translation();
        let data = std::sync::Arc::new(plane_mesh(water.size.x, water.size.y));
        world.add_body(
            RigidBody::fixed(PhysicsShape::trimesh_scaled(data, scale))
                .with_position(position)
                .with_rotation(rotation),
        );
    }
    let posed = scene.graph().world_matrices();
    for bent in scene.skinned_meshes() {
        if scene.graph().world_visible(bent.node) {
            let data = std::sync::Arc::new(bent.deformed_world_mesh(&posed));
            world.add_body(RigidBody::fixed(PhysicsShape::trimesh_scaled(
                data,
                Vec3::ONE,
            )));
        }
    }
    world
}

/// The boxes of `zone` right under `feet`, to name what is wrong.
fn underfoot(feet: Vec3, colliders: &[Collider]) -> String {
    let near = colliders.iter().filter_map(|collider| match collider {
        Collider::Box {
            center,
            half_extents,
            rotation,
        } => {
            let q = (rotation.inverse() * (feet - *center)).abs();
            let reach = *half_extents + Vec3::new(RADIUS, 0.1, RADIUS);
            (q.cmple(reach).all()).then(|| format!("{center:.2} of half {half_extents:.2}"))
        }
        Collider::Mesh { .. } => None,
    });
    near.collect::<Vec<_>>().join(", ")
}

/// What comes of a pace.
enum Walked {
    /// The player stands here.
    To(Player),
    /// A ride has them.
    Away,
    /// There is nothing to stand on.
    Falls,
}

/// A pace of `player` towards `yaw`, and the landing after it.
fn pace(mut player: Player, yaw: f32, world: &PhysicsWorld, exits: &[Exit]) -> Walked {
    let walk = Input {
        forward: 1.0,
        ..Input::default()
    };
    let from = player.feet;
    player.yaw = yaw;
    let mut walking = true;
    for tick in 0..200 {
        let input = if walking { walk } else { Input::default() };
        player.step(TICK, &input, world);
        walking &= tick < 12 && (player.feet - from).with_y(0.0).length() < PACE;
        if exits.iter().any(|exit| exit.triggered_by(player.feet)) {
            return Walked::Away;
        }
        if !walking && player.grounded && player.velocity.length() < 0.05 {
            return Walked::To(player);
        }
    }
    Walked::Falls
}

/// Every place in `zone` the player can walk to from its arrival, and what is wrong there. The
/// walk ends where a ride takes over.
fn walked(zone: usize, finished: bool) -> (usize, Vec<String>) {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(zone),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the zone builds");
    let mut game = Game::start_in_zone(world, zone).expect("starts");
    if finished {
        game.play.finish(zone, &mut game.world);
    }
    game.settle();
    // The machine of a room of the film moves its walls in the first tick.
    game.step(TICK, &Input::default());
    game.prepare_frame();
    let loaded = game.world.zone(zone).expect("loaded");
    let (solid, seen) = (&loaded.physics, seen(&loaded.zone.scene));
    let key = |p: Vec3| {
        let cell = (p / Vec3::new(PACE, 0.5, PACE)).round();
        (cell.x as i32, cell.y as i32, cell.z as i32)
    };
    let mut known: HashMap<(i32, i32, i32), Vec3> = HashMap::new();
    let mut open = VecDeque::new();
    for pose in [loaded.zone.arrival, loaded.zone.spawn] {
        let mut player = Player::at(Pose::new(pose.position, pose.yaw));
        for _ in 0..60 {
            player.step(TICK, &Input::default(), solid);
        }
        if known.insert(key(player.feet), player.feet).is_none() {
            open.push_back(player);
        }
    }
    let mut wrong = Vec::new();
    while let Some(player) = open.pop_front() {
        for k in 0..8 {
            let yaw = k as f32 * std::f32::consts::FRAC_PI_4;
            let next = match pace(player, yaw, solid, &loaded.zone.exits) {
                // Under that cloud is the bed of the sea, which nobody comes to by night: this walk
                // knows nothing of the cloud, which throws one back in
                // `whoever_falls_is_thrown_back_to_an_island`.
                Walked::To(next) if zone == DEEP_SKY && next.feet.y < CLOUD => continue,
                Walked::To(next) => next,
                Walked::Away => continue,
                // There the cloud below throws back whoever falls: that has a test of its own.
                Walked::Falls if zone == DEEP_SKY => continue,
                Walked::Falls => {
                    wrong.push(format!(
                        "{:.2} towards {yaw:.1} falls for good",
                        player.feet
                    ));
                    continue;
                }
            };
            if known.insert(key(next.feet), next.feet).is_some() {
                continue;
            }
            open.push_back(next);
            // Treading water there is nothing underfoot.
            let treads = !finished
                && (loaded.zone.gameplay.treads.iter()).any(|tread| {
                    matches!(tread.floor, Collider::Box { center, half_extents, .. }
                        if (next.feet.y - center.y - half_extents.y).abs() < 0.05)
                });
            // The player's own round foot, set down on what is seen from knee height.
            const KNEE: f32 = 0.45;
            let foot = next.feet + Vec3::Y * (RADIUS + KNEE);
            let under = |aside: Vec3| {
                (seen.sweep_sphere(foot + aside, RADIUS - 0.01, Vec3::NEG_Y, 4.0, None))
                    .filter(|hit| aside == Vec3::ZERO || hit.distance > 1e-3)
                    .map_or(f32::INFINITY, |hit| hit.distance - KNEE)
            };
            let gap = under(Vec3::ZERO);
            // On the very edge of something a little wider than it looks, the foot slips past it:
            // then there is something a hand's width to one side.
            let edge = || {
                (0..8).any(|k| under(Quat::from_rotation_y(k as f32 * 0.785) * Vec3::X * 0.1) < OFF)
            };
            if gap > OFF && !treads && !edge() {
                let feet = next.feet;
                let on = underfoot(feet, &loaded.zone.colliders);
                wrong.push(format!(
                    "at {feet:.2} what is seen is {gap:.2} m below; on {on}"
                ));
            }
        }
    }
    (known.len(), wrong)
}

#[test]
fn the_player_stands_on_what_they_see() {
    let mut all = Vec::new();
    for (zone, entry) in ZONES.iter().enumerate() {
        // Only the Deep End has another floor before its puzzle is solved: the water.
        let states: &[bool] = if zone == DEEP_END {
            &[false, true]
        } else {
            &[true]
        };
        for &finished in states {
            let clock = std::time::Instant::now();
            let (places, wrong) = walked(zone, finished);
            println!(
                "{} {}: {places} places, {} wrong, {:.1} s",
                entry.name,
                if finished { "solved" } else { "unsolved" },
                wrong.len(),
                clock.elapsed().as_secs_f32()
            );
            for line in wrong.iter().take(400) {
                println!("  {line}");
            }
            assert!(places > 30, "{} was not walked", entry.name);
            all.extend(wrong.into_iter().map(|w| format!("{}: {w}", entry.name)));
        }
    }
    assert!(all.is_empty(), "{} places: {}", all.len(), all.join("\n"));
}
