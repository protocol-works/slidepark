//! The third lap with two hands: every room ends as it does with mouse and keys, also for somebody
//! who sits.

mod comfort;
mod kept;

use std::path::PathBuf;

use slidepark::app::playthrough::{Playthrough, Route};
use slidepark::files::Files;
use slidepark::game::Mode;
use slidepark::route::Later;
use slidepark::zones::{GREENHOUSE, HOTEL, HOUSE, MINIATURE, PIER};

use super::{HandPlayer, Outcome};
use crate::hands::tests::load_zone_world;

/// How far the head of somebody who sits is below that of somebody who stands.
const SITS: f32 = 0.5;

fn player(zone: usize, later: Option<Later>, low: f32) -> HandPlayer<'static> {
    let assets = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../assets");
    let world = load_zone_world(zone);
    HandPlayer::new(world, &Files::disk(&assets), zone, later, low).expect("starts")
}

/// The room as mouse and keys leave it.
fn with_keys(zone: usize, later: Option<Later>) -> Outcome {
    let mut run = Playthrough::new(load_zone_world(zone), Route::Zone(zone))
        .expect("starts")
        .at_later(later);
    let late = run.game.route().is_late();
    let mut last = Outcome::default();
    loop {
        // After the last reel the lights go up, and the last lap begins.
        let over = run.game.route().is_late() != late;
        if matches!(run.game.mode(), Mode::Walk { .. }) && !over {
            last = Outcome::of(&run.game, zone);
        }
        if run.advance().expect("the script does not get stuck").done {
            break;
        }
    }
    assert!(run.warnings().is_empty(), "{:?}", run.warnings());
    last
}

/// Plays `zone` sitting down and compares it with the same visit by mouse and keys.
fn plays_as_with_keys(zone: usize, later: Option<Later>) {
    let mut player = player(zone, later, SITS);
    player.play_room();
    println!("| what | height | from the eyes | across | how |");
    for reach in &player.reaches {
        println!(
            "| {} | {:.2} | {:.2} | {:.2} | {:?} |",
            reach.what, reach.height, reach.away, reach.across, reach.how
        );
    }
    let keys = with_keys(zone, later);
    assert!(player.troubles.is_empty(), "{:#?}", player.troubles);
    assert!(player.over.is_some(), "the way out was not taken");
    assert_eq!(player.last, keys);
}

#[test]
fn the_picture_house_opens_with_two_hands() {
    plays_as_with_keys(HOUSE, Some(Later::Summer(0)));
}

#[test]
fn the_first_reel_is_brought_back_with_two_hands() {
    plays_as_with_keys(HOUSE, Some(Later::Summer(1)));
}

#[test]
fn the_second_reel_is_brought_back_with_two_hands() {
    plays_as_with_keys(HOUSE, Some(Later::Summer(2)));
}

#[test]
fn the_last_reel_is_brought_back_with_two_hands() {
    plays_as_with_keys(HOUSE, Some(Later::Summer(3)));
}

#[test]
fn the_pier_is_played_with_two_hands() {
    plays_as_with_keys(PIER, None);
}

#[test]
fn the_hotel_is_played_with_two_hands() {
    plays_as_with_keys(HOTEL, None);
}

#[test]
fn the_miniature_is_played_with_two_hands() {
    plays_as_with_keys(MINIATURE, None);
}

#[test]
fn the_lens_goes_into_the_goggles_with_two_hands() {
    plays_as_with_keys(GREENHOUSE, Some(Later::LapTwo(4)));
}
