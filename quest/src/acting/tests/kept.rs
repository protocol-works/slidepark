//! What the player changed in a room of the film is still so after the room was unloaded.

use relic::glam::Vec3;
use slidepark::interact::Target;
use slidepark::route::Later;
use slidepark::script::Step;
use slidepark::zones::{HOTEL, HOUSE, MINIATURE, PIER};

use super::{player, with_keys};
use crate::acting::{HandPlayer, Outcome};
use crate::hands::tests::load_zone_world;

/// Items, spots and cradles of the picture house.
const BALL: usize = 0;
const BAGS: Target = Target::Spot(0);

fn ball(player: &HandPlayer<'_>) -> Vec3 {
    player.game().item_at(BALL).expect("the ball is there")
}

/// The first visit to the picture house, up to the picture called `shot`.
fn house_until(shot: &str) -> HandPlayer<'static> {
    let mut player = player(HOUSE, Some(Later::Summer(0)), 0.0);
    let steps = player.script();
    let until = place_of(&steps, shot);
    player.play(&steps[..=until]);
    assert!(player.troubles.is_empty(), "{:#?}", player.troubles);
    player
}

/// Where in `steps` the picture called `shot` is taken.
fn place_of(steps: &[Step], shot: &str) -> usize {
    (steps.iter())
        .position(|step| matches!(step, Step::Shot(name) if *name == shot))
        .unwrap_or_else(|| panic!("there is no picture '{shot}'"))
}

#[test]
fn colour_that_was_given_stays() {
    let mut player = house_until("bags-real");
    let before = Outcome::of(player.game(), HOUSE);
    assert!(before.given[0], "the bags have the colour");
    assert!(!before.items.contains(&("beach ball", true, true)), "and the ball has none");
    player.unload(load_zone_world(HOUSE));
    assert_eq!(Outcome::of(player.game(), HOUSE), before);
    player.wait(1.0);
    assert_eq!(Outcome::of(player.game(), HOUSE), before);
    let bags = player.game().play().vr_focus(HOUSE, &player.game().world, BAGS);
    let film = player.game().play().film(HOUSE).expect("a film set");
    assert!(film.colour_at(bags.expect("the bags").0) > 0.5, "they show it");
}

#[test]
fn a_thing_lies_where_it_was_left() {
    let mut player = house_until("ball-floats");
    player.wait(4.0);
    let before = ball(&player);
    player.unload(load_zone_world(HOUSE));
    assert!(ball(&player).distance(before) < 1e-3);
    player.wait(3.0);
    // It weighs nothing, and drifts a little.
    assert!(ball(&player).distance(before) < 0.35, "{before} to {}", ball(&player));
}

#[test]
fn what_was_in_a_hand_lies_where_the_hand_was() {
    let mut player = house_until("ball-in-film");
    let (_, item) = player.held().expect("the ball is in the hand");
    assert_eq!(item, BALL);
    let before = ball(&player);
    player.unload(load_zone_world(HOUSE));
    assert!(player.held().is_none());
    assert!(player.game().play().vr_item_is_loose(HOUSE, BALL));
    assert!(ball(&player).distance(before) < 0.05);
    let film = player.game().play().film(HOUSE).expect("a film set");
    assert!(film.has_colour(BALL), "it came along with its colour");
}

#[test]
fn a_door_that_was_opened_stays_open() {
    let mut player = house_until("door-open");
    let open = |player: &HandPlayer| {
        let film = player.game().play().film(HOUSE).expect("a film set");
        (film.acts.open, film.acts.flags)
    };
    let before = open(&player);
    assert_ne!(before.0, 0, "something is open");
    player.unload(load_zone_world(HOUSE));
    assert_eq!(open(&player), before);
    player.wait(0.5);
    assert_eq!(open(&player), before);
}

/// Plays `zone` to its end, but unloads it once just before the picture called `shot`.
fn goes_on_after(zone: usize, shot: &str) {
    let mut player = player(zone, None, 0.0);
    let steps = player.script();
    let away = place_of(&steps, shot);
    player.play(&steps[..away]);
    player.unload(load_zone_world(zone));
    player.play(&steps[away..]);
    player.leave();
    assert!(player.troubles.is_empty(), "{:#?}", player.troubles);
    assert!(player.over.is_some(), "the way out was not taken");
    assert_eq!(player.last, with_keys(zone, None));
}

#[test]
fn the_palm_is_as_high_as_it_was_and_can_be_climbed() {
    goes_on_after(HOTEL, "palm");
}

#[test]
fn the_pier_goes_on_after_the_flood() {
    goes_on_after(PIER, "fish-swims");
}

#[test]
fn the_miniature_goes_on_after_the_film_has_been_threaded() {
    goes_on_after(MINIATURE, "picture-runs");
}
