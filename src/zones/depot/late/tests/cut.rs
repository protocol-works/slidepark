//! Pictures of the change from the finished finale to the ride, as the player sees it from the car.

use super::*;

/// Plays the evening as somebody who gets in when they are asked to, and writes what they see from the bell until some
/// seconds into the ride: `out/cut/shed-*.png` and `out/cut/ride-*.png`. `FINAL` bakes the light for good.
/// `cargo test the_cut -- --ignored`
#[test]
#[ignore = "writes pictures"]
fn the_cut() {
    use crate::game::{Game, Stage};
    use crate::input::Input;
    use crate::links::LATE_TRAM;
    use crate::quality::{QualityPreset, Rendering, TemporalAa};
    use crate::render::Headless;
    use crate::route::Later;
    use crate::script::ScriptRunner;
    use crate::world::{LoadOptions, World};
    use crate::zone::Visit;
    let options = LoadOptions {
        only_zone: crate::world::zone_index("depot"),
        only_link: Some(LATE_TRAM),
        quality: if std::env::var_os("FINAL").is_some() {
            crate::bake::BakeQuality::Final
        } else {
            crate::bake::BakeQuality::Draft
        },
        ..LoadOptions::default()
    };
    let depot = options.only_zone.expect("there is a depot");
    let world = World::load(&options).expect("the depot and the ride load");
    let mut game = Game::start_in_zone(world, depot)
        .expect("it starts there")
        .at_later(Later::Late(1));
    let late = LATEST.with(|latest| latest.borrow().clone()).expect("joined");
    let visit = Visit { clue: None, reels: 0, lit: Some(1), take: 0 };
    let mut walk = ScriptRunner::new(walk::revisit(&visit));
    let rendering = Rendering::of(QualityPreset::High, TemporalAa::Native);
    let mut headless = Headless::new(1600, 900, rendering).expect("a GPU");
    let out = std::path::Path::new("out/cut");
    let (mut shed, mut ride, mut rides) = (0, 0, 0_u32);
    for _ in 0..60 * 400 {
        let mut input = Input::default();
        let there = game.stage() == Stage::Zone(depot);
        if there && !walk.finished() {
            let mut view = game.player().view();
            view.item = walk.seeks().and_then(|item| game.item_at(item));
            input = walk.tick(1.0 / 60.0, &view).input;
        }
        game.step(1.0 / 60.0, &input);
        let ends = (late.borrow().night()).is_some_and(|(night, _)| night.risen() > state::SEEN - 1.0);
        let leaves = matches!(game.mode(), crate::game::Mode::Enter { .. });
        let sees = (late.borrow().night()).is_some_and(|(_, year)| year == Year::Then);
        assert!(!there || sees || !leaves, "1988 is gone before they have left");
        let name = if there && ends {
            shed += 1;
            (shed % 30 == 1).then(|| format!("shed-{:02}", shed / 30))
        } else if !there {
            ride += 1;
            rides += 1;
            (ride % 30 == 1).then(|| format!("ride-{:02}", ride / 30))
        } else {
            None
        };
        if let Some(name) = name {
            game.prepare_frame();
            let view = game.view(headless.aspect()).expect("a view");
            headless.capture_to(&view, &out.join(format!("{name}.png"))).expect("written");
        }
        if rides > 60 * 6 {
            break;
        }
    }
    assert!(walk.stuck().is_empty(), "{:?}", walk.stuck());
    assert!(rides > 0, "they never got to the ride");
}
