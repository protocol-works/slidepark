//! The second lap as the player meets it, without riding anywhere.

use super::{CUE, EBB, Event, Game};
use crate::bake::BakeQuality;
use crate::goggles::{Goggles, View};
use crate::hud_state::Chapter;
use crate::input::Input;
use crate::player::Player;
use crate::world::{LoadOptions, World};
use crate::zone::Pose;
use crate::zones::{GREENHOUSE, OBSERVATORY};

const TICK: f32 = 1.0 / 60.0;

/// On the second lap the slide that was open is shut again, for feet and on the HUD, and it opens
/// for a player who has picked up the goggles.
#[test]
fn the_goggles_open_the_observatorys_slide_again() {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(OBSERVATORY),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the zone builds");
    let mut game = Game::start_in_zone(world, OBSERVATORY)
        .expect("starts")
        .on_lap_two(0);
    let exit = game.world.zone(OBSERVATORY).expect("loaded").zone.exits[0];
    let before = (exit.mouth - exit.direction * 2.2).with_y(0.0);
    let run = Input {
        forward: 1.0,
        ..Input::default()
    };
    let rides = |game: &mut Game, seconds: f32| {
        game.player = Player::at(Pose::facing(before, exit.mouth.with_y(0.0)));
        (0..(seconds / TICK) as u32)
            .any(|_| matches!(game.step(TICK, &run), Some(Event::ZoneCompleted(_))))
    };
    assert!(
        !rides(&mut game, 4.0),
        "the slide is open without the goggles"
    );
    let prompt = game.hud().prompt.expect("the slide is in reach");
    assert_eq!((prompt.object, prompt.available), ("slide", false));
    assert!(game.hud().objective.contains("desk"));
    game.goggles = Goggles::put_on(View::Then);
    assert!(rides(&mut game, 8.0), "the slide stays shut with them");
}

/// As many of the hall's right mouths found as there are.
const HOME: u8 = 4;

/// Back home in the greenhouse, with the goggles and nothing left to find.
fn at_home() -> Game {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(GREENHOUSE),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the zone builds");
    let game = Game::start_in_zone(world, GREENHOUSE).expect("starts");
    let game = game.on_lap_two(HOME);
    assert!(game.route.home());
    game
}

/// The way out is shut from the moment the player is home until the lens of 1936 is in the
/// goggles, for feet and on the HUD, and opens by itself after it.
#[test]
fn the_greenhouses_slide_waits_for_the_last_look() {
    let mut game = at_home();
    let exit = game.world.zone(GREENHOUSE).expect("loaded").zone.exits[0];
    let before = exit.trigger_center - exit.direction.with_y(0.0).normalize() * 1.6;
    let run = Input {
        forward: 1.0,
        ..Input::default()
    };
    let rides = |game: &mut Game| {
        game.player = Player::at(Pose::facing(before, exit.mouth.with_y(before.y)));
        (0..(4.0 / TICK) as u32)
            .any(|_| matches!(game.step(TICK, &run), Some(Event::ZoneCompleted(_))))
    };
    assert!(!rides(&mut game), "open before the last look");
    let prompt = game.hud().prompt.expect("the slide is in reach");
    assert!(!prompt.available && prompt.reason.contains("goggles"));
    assert!(game.hud().objective.contains("goggles"));
    let card = until_the_card(&mut game, 80.0, 0.0, |tick, _| tick == 30);
    assert!(card.is_some());
    assert!(game.hud().toasts.is_empty(), "nothing over the last card");
    assert!(!rides(&mut game), "open before the lens is found");
    // It glints, falls, comes up again and hangs there to be taken.
    let lens = game.world.zone(GREENHOUSE).expect("loaded");
    let lens = lens.zone.gameplay.film.as_ref().and_then(|film| film.lens);
    let lens = lens.expect("the lens is in the greenhouse");
    // Nobody looks up here, and it does not wait for ever.
    let falls = (0..(40.0 / TICK) as u32).any(|_| {
        game.step(TICK, &Input::default());
        game.hud().objective.contains("pool")
    });
    assert!(falls, "the lens comes by itself");
    for _ in 0..(6.0 / TICK) as u32 {
        game.step(TICK, &Input::default());
    }
    let at = game.play.item_at(GREENHOUSE, lens).expect("it is there");
    assert!((0.8..1.6).contains(&at.y), "it hangs over the water: {at}");
    let feet = at.with_y(0.0) + relic::glam::Vec3::new(0.9, 0.0, 1.0);
    game.player = Player::at(Pose::facing(feet, at));
    for _ in 0..30 {
        let to = game.play.item_at(GREENHOUSE, lens).expect("there") - game.player.eye();
        game.player.yaw = (-to.x).atan2(-to.z);
        game.player.pitch = to.y.atan2(to.with_y(0.0).length());
        game.step(TICK, &Input::default());
    }
    game.step(
        TICK,
        &Input {
            interact: true,
            ..Input::default()
        },
    );
    for _ in 0..(4.0 / TICK) as u32 {
        game.step(TICK, &Input::default());
    }
    assert!(game.route.summer(), "the lens is in the goggles");
    assert!(rides(&mut game), "still shut after the goodbye");
}

/// Plays `seconds`, pressing the goggles' key when `press` says so and turning by `turn` radians
/// a second; returns when the last card came.
fn until_the_card(
    game: &mut Game,
    seconds: f32,
    turn: f32,
    press: impl Fn(u32, &Game) -> bool,
) -> Option<f32> {
    for tick in 0..(seconds / TICK) as u32 {
        let input = Input {
            goggles: press(tick, game),
            look_yaw: turn * TICK,
            ..Input::default()
        };
        game.step(TICK, &input);
        // Every room must follow, whatever the order.
        if tick % 20 == 0 {
            game.prepare_frame();
        }
        if game.hud().chapter == Chapter::Farewell {
            return Some(tick as f32 * TICK);
        }
    }
    None
}

/// However the goggles are used after the first look, the sea comes once, goes again, and the
/// game says goodbye; and without that look nothing hurries the player.
#[test]
fn the_last_card_comes_whatever_is_done_with_the_goggles() {
    let mut game = at_home();
    assert_eq!(until_the_card(&mut game, 70.0, 0.0, |_, _| false), None);
    type Press = fn(u32, &Game) -> bool;
    let ways: [(&str, Press); 6] = [
        ("put on and left on", |tick, _| tick == 30),
        ("on and off at once", |tick, _| tick == 30 || tick == 33),
        ("taken off in the middle", |tick, _| {
            tick == 30 || tick == 700
        }),
        ("put on again whenever they are off", |tick, game| {
            tick >= 30 && !game.goggles.on()
        }),
        ("switched all the time", |tick, _| {
            tick >= 30 && tick % 17 == 0
        }),
        ("switched in every step", |tick, _| tick >= 30),
    ];
    for turn in [0.0_f32, 0.8] {
        for (way, press) in ways {
            game.restart();
            game = game.on_lap_two(HOME);
            let card = until_the_card(&mut game, 80.0, turn, press)
                .unwrap_or_else(|| panic!("no card: {way}, turning by {turn}"));
            assert!((EBB.1..EBB.1 + 10.0).contains(&card), "{way}: {card}");
        }
    }
    // Nothing of the sea is left in the house.
    game.prepare_frame();
    let scene = &game.world.zone(GREENHOUSE).expect("loaded").zone.scene;
    for (_, node) in scene.graph().iter() {
        let sea = node.name.starts_with("home-") && node.name != CUE;
        assert!(
            !(sea && node.transform.visible),
            "{} is still there",
            node.name
        );
    }
}
