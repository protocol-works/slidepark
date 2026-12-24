//! What the diamond does to whoever is in the picture: it leaves alone who stands on something, and
//! takes along who stands where water or an airbed goes up.

use super::*;

/// A tick with the goggles pressed.
fn press(game: &mut Game) {
    let input = Input {
        goggles: true,
        ..Input::default()
    };
    game.step(DT, &input);
}

#[test]
fn whoever_opens_the_chain_from_close_by_stays_and_sees_what_comes_of_it() {
    let mut game = game();
    let mut steps = until("padlock");
    steps.extend([
        Step::WalkTo(WAY_OUT + Vec3::new(-0.1, 0.0, 0.70)),
        Step::LookAt(tower::PADLOCK),
        Step::Interact,
        Step::Wait(8.0),
    ]);
    play(&mut game, steps);
    assert!(matches!(game.mode(), Mode::Walk { .. }));
    assert!((game.player().feet - WAY_OUT).length() < 1.0);
}

#[test]
fn a_take_does_not_run_back_under_whoever_stands_on_it() {
    for shot in ["climb-2", "climb-4", "climb-6", "gust-4", "gust-6"] {
        let mut game = game();
        play(&mut game, until(shot));
        let from = *game.player();
        press(&mut game);
        for _ in 0..600 {
            game.step(DT, &Input::default());
            let now = game.player();
            assert!(now.feet.distance(from.feet) < 0.03, "{shot}: {}", now.feet);
        }
        assert_eq!(
            (from.yaw, from.pitch),
            (game.player().yaw, game.player().pitch)
        );
        press(&mut game);
    }
}

#[test]
fn whoever_stands_where_water_falls_back_up_is_lifted_and_stands_there() {
    for index in take::RIM..take::CLOTS {
        let top = take::clot(index, SPRING).expect("it is up");
        let from = take::lump(index, take::lands(index)).with_y(0.0);
        for off in [Vec3::ZERO, Vec3::X * 0.3, Vec3::Z * -0.3] {
            let mut game = game();
            let mut steps = until("calm");
            steps.extend([
                Step::WalkTo(Vec3::new(-1.2, 0.0, 2.4)),
                Step::WalkTo(Vec3::new(-2.1, 0.0, 0.0)),
                Step::WalkTo(from + off),
                Step::Wait(0.3),
            ]);
            play(&mut game, steps);
            let was = *game.player();
            assert!(was.feet.y.abs() < 0.03, "the water bears: {}", was.feet);
            press(&mut game);
            let mut last = was.feet;
            for _ in 0..900 {
                game.step(DT, &Input::default());
                let now = game.player().feet;
                assert!(now.y > last.y - 0.012, "it only goes up: {last} {now}");
                assert!(
                    now.distance(last) / DT < 4.0,
                    "{} m/s",
                    now.distance(last) / DT
                );
                last = now;
            }
            assert!((last.y - top.y).abs() < 0.08, "{index}: {last} {top}");
            let now = game.player();
            assert!(now.grounded && (was.yaw, was.pitch) == (now.yaw, now.pitch));
            // And there it stands, with the goggles off as well.
            press(&mut game);
            play(&mut game, vec![Step::Wait(1.0)]);
            assert!((game.player().feet.y - top.y).abs() < 0.08);
        }
    }
}

#[test]
fn with_the_diamond_on_the_splash_does_not_let_one_wait() {
    let mut room = wound(&[LONG / ROUND]).0;
    let mut acts = Acts::default();
    let on_the_water = Vec3::new(-1.0, 0.0, -1.0);
    let mut ticks = 0;
    while room.t(Bay::Pool) > SPRING {
        tick(
            &mut room,
            &mut acts,
            LONG / ROUND,
            Some(on_the_water),
            Year::Beside,
        );
        ticks += 1;
        assert!(ticks < 9 * 120, "it takes too long: {}", room.t(Bay::Pool));
    }
}

#[test]
fn time_runs_back_under_whoever_walks_on_the_water_and_the_water_bears_them() {
    let mut game = game();
    let mut steps = until("calm");
    steps.extend([
        Step::WalkTo(Vec3::new(-1.2, 0.0, 2.4)),
        Step::WalkTo(Vec3::new(-2.1, 0.0, 0.0)),
        Step::WalkTo(Vec3::new(-1.0, 0.0, -1.0)),
        Step::Goggles,
    ]);
    play(&mut game, steps);
    for feet in play(&mut game, vec![Step::Wait(4.0)]) {
        assert!(feet.y.abs() < 0.05, "it bears: {feet}");
    }
    press(&mut game);
    play(&mut game, vec![Step::Wait(1.0)]);
    assert!(game.player().feet.y.abs() < 0.05);
}

#[test]
fn the_airbed_flies_back_up_with_whoever_stands_on_it() {
    let mut game = game();
    let bed = gust::flyer(gust::CARPET, LONG).position;
    let mut steps = until("calm");
    steps.push(Step::WalkTo(super::super::plan::stand(Bay::Deck)));
    steps.push(Step::LookAt(
        super::super::plan::HUBS[1] + Vec3::new(0.0, 1.8, -3.0),
    ));
    steps.extend(super::super::play::wind(Bay::Deck, 0.0, LONG));
    steps.extend([
        Step::Wait(1.0),
        Step::WalkTo(Vec3::new(-0.2, 0.0, 2.4)),
        Step::WalkTo(Vec3::new(-1.6, 0.0, 0.0)),
        Step::WalkTo(Vec3::new(-1.3, 0.0, -2.0)),
        Step::WalkTo(bed.with_y(0.0)),
        Step::Wait(0.4),
    ]);
    play(&mut game, steps);
    let there = game.player().feet;
    assert!((there - bed).length() < 0.35, "{there} {bed}");
    // It does not go without them.
    play(
        &mut game,
        vec![Step::WalkTo(bed.with_y(0.0) + Vec3::Z * 1.7)],
    );
    press(&mut game);
    play(&mut game, vec![Step::Wait(4.0)]);
    press(&mut game);
    play(
        &mut game,
        vec![
            Step::Wait(0.5),
            Step::WalkTo(bed.with_y(0.0)),
            Step::Wait(0.4),
        ],
    );
    let was = *game.player();
    assert!((was.feet - bed).length() < 0.35, "{} {bed}", was.feet);
    press(&mut game);
    let mut last = was.feet;
    for _ in 0..1200 {
        game.step(DT, &Input::default());
        let now = game.player().feet;
        assert!(
            now.distance(last) / DT < 4.0,
            "{} m/s at {now}",
            now.distance(last) / DT
        );
        last = now;
    }
    let top = gust::flyer(gust::CARPET, gust::GUST).position;
    assert!((last - top).length() < 0.45, "{last} {top}");
    assert_eq!(
        (was.yaw, was.pitch),
        (game.player().yaw, game.player().pitch)
    );
    // And it is but a step from there to the deck.
    press(&mut game);
    play(
        &mut game,
        vec![Step::Wait(0.5), Step::WalkTo(Vec3::new(0.3, LEDGE, -2.4))],
    );
    assert!((game.player().feet.y - LEDGE).abs() < 0.05);
}

#[test]
fn whoever_steps_off_the_water_that_rises_is_let_down_and_walks_out() {
    let index = take::CLOTS - 1;
    let from = take::lump(index, take::lands(index)).with_y(0.0);
    let mut game = game();
    let mut steps = until("calm");
    steps.extend([
        Step::WalkTo(Vec3::new(-1.2, 0.0, 2.4)),
        Step::WalkTo(Vec3::new(-2.1, 0.0, 0.0)),
        Step::WalkTo(from),
        Step::Goggles,
    ]);
    play(&mut game, steps);
    // Until it has them up in the air, and off it to the side.
    let mut ticks = 0;
    while game.player().feet.y < 0.5 {
        game.step(DT, &Input::default());
        ticks += 1;
        assert!(ticks < 1200, "it does not lift them");
    }
    let aside = game.player().feet.with_y(0.0) + Vec3::Z * 1.6;
    // Over a tenth of a second, as a step down is taken in one tick.
    let way = play(&mut game, vec![Step::WalkTo(aside), Step::Wait(2.0)]);
    for pair in way.windows(13) {
        let fast = pair[0].distance(pair[12]) / (12.0 * DT);
        assert!(fast < 6.0, "{fast} m/s from {} to {}", pair[0], pair[12]);
    }
    // Time stands still again, before anybody has dived: they get to the steps and out.
    let foot = Vec3::new(POOL.1.x - 0.55, 0.0, POOL.1.z - 1.6);
    play(
        &mut game,
        vec![
            Step::Wait(6.0),
            Step::Goggles,
            Step::Wait(1.0),
            Step::WalkTo(foot),
            Step::WalkTo(foot.with_z(0.6)),
        ],
    );
    let out = game.player().feet;
    assert!(out.y.abs() < 0.02, "{out}");
    // And the water bears again.
    play(&mut game, vec![Step::WalkTo(ENTRY), Step::Wait(0.3)]);
    assert!(game.player().feet.y.abs() < 0.02);
}
