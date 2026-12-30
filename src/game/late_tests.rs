//! The last lap as the player meets it.

use relic::glam::Vec3;

use super::later::Behind;
use super::{Game, Mode};
use crate::bake::BakeQuality;
use crate::goggles::View;
use crate::input::Input;
use crate::links::door::LEAF;
use crate::links::{LINKS, Rider};
use crate::player::Player;
use crate::route::Later;
use crate::script::ScriptRunner;
use crate::world::{LoadOptions, World};
use crate::zone::Pose;
use crate::zones::{DEPOT, HOUSE, OBSERVATORY, TERMINUS, WAY_BACK};

const TICK: f32 = 1.0 / 60.0;

/// Terminus alone, with `lit` constellations.
fn terminus(lit: u8) -> Game {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(TERMINUS),
        ..LoadOptions::default()
    })
    .expect("the zone builds");
    Game::start_in_zone(world, TERMINUS)
        .expect("starts")
        .at_later(Later::Late(lit))
}

/// Whoever begins with the film has not played the first lap. When the film is over the gate of the tram that lap
/// opens is out of the way all the same, or they would stand before the late one for ever.
#[test]
fn the_gate_of_the_first_lap_is_open_on_the_last() {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(DEPOT),
        ..LoadOptions::default()
    })
    .expect("the zone builds");
    let mut game = Game::start_in_zone(world, DEPOT)
        .expect("starts")
        .at_later(Later::Summer(3));
    assert!(!game.play.solved(DEPOT, &game.world));
    game.lights_up(HOUSE);
    assert!(game.play.solved(DEPOT, &game.world));
}

/// The tram and the last door end in the same place of the first room's wall. Only the one that somebody has come
/// through is there, or one of them shows through the other, or stands in the way of who gets out of the tram.
#[test]
fn one_door_at_a_time_is_behind_whoever_arrives() {
    let ride = (LINKS.iter())
        .position(|link| link.to == OBSERVATORY)
        .expect("a ride to the first room");
    let options = LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        ..LoadOptions::default()
    };
    let world = World::load_ride(&options, ride).expect("the tram and its two rooms build");
    let mut game = Game::start_at_exit(world, ride).expect("its rooms are there");
    let there = |game: &Game, name: &str| {
        let scene = &game.world.zone(OBSERVATORY).expect("loaded").zone.scene;
        let shown: Vec<bool> = (scene.graph().iter())
            .filter(|(_, node)| node.name == name)
            .map(|(id, _)| scene.graph().world_visible(id))
            .collect();
        assert!(!shown.is_empty(), "no {name}");
        assert!(shown.iter().all(|one| *one == shown[0]), "half a {name}");
        shown[0]
    };
    let doors = |game: &Game| (there(game, LEAF), there(game, WAY_BACK));
    assert_eq!(doors(&game), (true, false), "at first");
    game.hang_behind(Behind::Last);
    assert_eq!(doors(&game), (false, true), "through the last door");
    // Round once more, and up the hill with the tram.
    let rider = Rider::new(&game.world.link(ride).expect("loaded").link.ride);
    game.mode = Mode::Rise { link: ride, rider, t: 1e3 };
    game.step(TICK, &Input::default());
    assert!(matches!(game.mode(), Mode::Alight { .. }), "{:?}", game.mode());
    assert_eq!(doors(&game), (true, false), "out of the tram");
    game.hang_behind(Behind::Last);
    game.restart();
    assert_eq!(doors(&game), (true, false), "from the start");
}

/// Half a second in which nobody does anything.
fn wait(game: &mut Game) {
    for _ in 0..30 {
        game.step(TICK, &Input::default());
    }
}

/// The game a moment after the player was put at `feet`.
fn put(game: &mut Game, feet: Vec3) {
    game.player = Player::at(Pose::new(feet, 0.0));
    game.step(TICK, &Input::default());
}

/// Follows the script of the first visit until the goggles show anything.
fn walk_until_it_shows(game: &mut Game) {
    let script = game
        .world
        .zone(TERMINUS)
        .expect("loaded")
        .zone
        .script
        .clone();
    let mut walk = ScriptRunner::new(script);
    for _ in 0..60 * 60 {
        if game.goggles.shows().is_some() {
            return;
        }
        let mut view = game.player().view();
        view.item = walk.seeks().and_then(|item| game.item_at(item));
        let input = walk.tick(TICK, &view).input;
        game.step(TICK, &input);
    }
}

/// Of the four mouths only the one whose turn it is takes anybody, and the clock nobody before it has opened.
#[test]
fn one_way_out_of_terminus_is_open_at_a_time() {
    for lit in 0..4 {
        let mut game = terminus(lit);
        wait(&mut game);
        let exits = game
            .world
            .zone(TERMINUS)
            .expect("loaded")
            .zone
            .exits
            .clone();
        assert_eq!(exits.len(), 4);
        for (index, exit) in exits.iter().enumerate() {
            put(&mut game, exit.trigger_center);
            let inside = matches!(game.mode(), Mode::Enter { .. });
            let open = index == usize::from(lit) && index != 3;
            assert_eq!(inside, open, "{lit} lit, exit {index}");
            if inside {
                break;
            }
        }
    }
}

/// The switch has nothing to show before the diamond is found; it then comes on by itself.
#[test]
fn the_diamond_is_found_once_and_shows_the_world_next_door() {
    let mut game = terminus(0);
    let press = Input {
        goggles: true,
        ..Input::default()
    };
    game.step(TICK, &press);
    assert_eq!(game.goggles.shows(), None);
    walk_until_it_shows(&mut game);
    assert_eq!(game.goggles.shows(), Some(View::Beside));
    game.step(TICK, &press);
    wait(&mut game);
    assert_eq!(game.goggles.shows(), None, "it can be switched off there");
    game.step(TICK, &press);
    assert_eq!(game.goggles.shows(), Some(View::Beside));
}

/// Whoever gets out of a room with bounds, whichever way, is back at its spawn.
#[test]
fn a_room_with_bounds_takes_the_player_back_from_every_side() {
    let mut game = terminus(1);
    let zone = &game.world.zone(TERMINUS).expect("loaded").zone;
    let spawn = zone.spawn.position;
    let (low, high) = zone.gameplay.bounds.expect("it has bounds");
    for out in [low - Vec3::X, low - Vec3::Y, high + Vec3::Y, high + Vec3::Z] {
        let middle = (low + high) * 0.5;
        let cut = game.cuts();
        // One side at a time.
        let feet = Vec3::select(out.cmplt(low) | out.cmpgt(high), out, middle);
        put(&mut game, feet);
        assert!(game.player.feet.distance(spawn) < 0.1, "from {feet}");
        assert!(game.cuts() > cut);
    }
}
