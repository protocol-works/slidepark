//! What there is to stand on in the dry tank, once the room has begun to move.

use relic::prelude::*;

use crate::bake::BakeQuality;
use crate::game::Game;
use crate::input::Input;
use crate::player::{HEIGHT, Player, RADIUS};
use crate::world::{LoadOptions, World};
use crate::zone::Pose;
use crate::zones::ZONES;
use crate::zones::pier::plan::{CLOTH, CRATE, EDGE, FLOOR, HALL};

const TICK: f32 = 1.0 / 60.0;
/// How far what bears one may be off what one sees: as in the test of all the rooms.
const OFF: f32 = 0.5;

/// Today nothing in the tank bears the player that they cannot see: the walls of the waves of 1936
/// are out of the way from the first tick on.
#[test]
fn nothing_unseen_bears_one_in_the_dry_tank() {
    let zone = ZONES.iter().position(|zone| zone.name == "pier");
    let zone = zone.expect("the pier is a zone");
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(zone),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the zone builds");
    let mut game = Game::start_in_zone(world, zone).expect("starts");
    for _ in 0..30 {
        game.step(TICK, &Input::default());
    }
    game.prepare_frame();
    let loaded = game.world.zone(zone).expect("loaded");
    let seen = loaded.zone.scene.raycaster();
    let (mut stood, mut stuck, mut wrong) = (0, 0, Vec::new());
    for i in 0..44 {
        for k in 0..50 {
            let x = -HALL + 1.2 + i as f32 * 0.45;
            let z = CLOTH + 1.0 + k as f32 * 0.45;
            if x > HALL - 1.2 || z > EDGE - 0.5 {
                continue;
            }
            let mut player = Player::at(Pose::new(Vec3::new(x, FLOOR + 1.6, z), 0.0));
            for _ in 0..90 {
                player.step(TICK, &Input::default(), &loaded.physics);
            }
            let feet = player.feet;
            if !player.grounded {
                continue;
            }
            // Put into the foot of the lighthouse under the landing of its stairs, where nobody has room
            // to stand and so nobody gets on foot: still in the stone, and not on anything.
            let foot = feet + Vec3::Y * RADIUS;
            let within = (loaded.physics).sweep_sphere(foot, RADIUS * 0.9, Vec3::NEG_Y, 0.01, None);
            if within.is_some_and(|hit| hit.distance <= 0.0) {
                stuck += 1;
                continue;
            }
            stood += 1;
            // From knee height, under the foot and round it.
            let under = |aside: Vec3| {
                let from = feet + aside + Vec3::Y * 0.45;
                (seen.cast(&Ray::new(from, Vec3::NEG_Y))).map_or(f32::INFINITY, |hit| hit.distance)
            };
            let round = (0..8).map(|n| Quat::from_rotation_y(n as f32 * 0.785) * Vec3::X * 0.28);
            let gap = round.map(under).fold(under(Vec3::ZERO), f32::min) - 0.45;
            if gap > OFF {
                wrong.push(format!("{feet:.2}: {gap:.2} m of air"));
            }
        }
    }
    // Nor on the floor in front of it, where the crate of fish is in 1936.
    let mut player = Player::at(Pose::new(CRATE + Vec3::Y * 0.5, 0.0));
    for _ in 0..90 {
        player.step(TICK, &Input::default(), &loaded.physics);
    }
    assert!(
        player.feet.y < 0.05,
        "the crate is still there: {}",
        player.feet
    );
    assert!(stood > 300, "only {stood} places");
    assert!(stuck <= 8, "{stuck} places are within something");
    assert!(wrong.is_empty(), "{} of {stood}: {wrong:#?}", wrong.len());
}

/// Under the landing of the lighthouse's stairs there is no room for a player, and from no side do they get
/// into the stone below it.
#[test]
fn nobody_gets_under_the_landing_of_the_lighthouse() {
    let zone = ZONES.iter().position(|zone| zone.name == "pier");
    let zone = zone.expect("the pier is a zone");
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(zone),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the zone builds");
    let physics = &world.zone(zone).expect("loaded").physics;
    let under = Vec3::new(6.26, 0.0, -1.99);
    let ahead = Input {
        forward: 1.0,
        sprint: true,
        ..Input::default()
    };
    let mut tried = 0;
    for n in 0..24 {
        let away = Quat::from_rotation_y(n as f32 * std::f32::consts::TAU / 24.0) * Vec3::Z * 2.2;
        for height in [0.05, FLOOR + 0.05] {
            let from = (under + away).with_y(height);
            // Only from where there is room to stand.
            let foot = from + Vec3::Y * RADIUS;
            let rise = HEIGHT - 2.0 * RADIUS;
            if (physics.sweep_sphere(foot, RADIUS, Vec3::Y, rise, None)).is_some() {
                continue;
            }
            tried += 1;
            // Facing the place: a player looks along -Z turned by their yaw.
            let mut player = Player::at(Pose::new(from, away.x.atan2(away.z)));
            for k in 0..120 {
                let jump = k % 40 == 20;
                player.step(TICK, &Input { jump, ..ahead }, physics);
            }
            let foot = player.feet + Vec3::Y * RADIUS;
            let within = physics.sweep_sphere(foot, RADIUS * 0.9, Vec3::NEG_Y, 0.01, None);
            assert!(
                within.is_none_or(|hit| hit.distance > 0.0),
                "from {from:.2} into the stone at {:.2}",
                player.feet
            );
        }
    }
    assert!(tried > 20, "only {tried} ways");
}
