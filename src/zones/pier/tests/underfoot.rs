//! What there is to stand on in the dry tank, once the room has begun to move.

use relic::prelude::*;

use crate::bake::BakeQuality;
use crate::game::Game;
use crate::input::Input;
use crate::player::Player;
use crate::world::{LoadOptions, World};
use crate::zone::Pose;
use crate::zones::ZONES;
use crate::zones::pier::plan::{CLOTH, CRATE, EDGE, FLOOR, HALL};
use crate::zones::pier::waves::CLIMBS;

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
    let (mut stood, mut wrong) = (0, Vec::new());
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
            // What is higher than a jump and a step nobody gets onto from here.
            if feet.y > FLOOR + CLIMBS - 0.05 || !player.grounded {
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
    assert!(wrong.is_empty(), "{} of {stood}: {wrong:#?}", wrong.len());
}
