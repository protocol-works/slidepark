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
    for shot in ["climb-2", "climb-4", "gust-4", "gust-6", "gust-9"] {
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
                Step::WalkTo(Vec3::new(-3.1, 0.0, 1.7)),
                Step::WalkTo(Vec3::new(-3.1, 0.0, 0.0)),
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
        Step::WalkTo(Vec3::new(-3.1, 0.0, 1.7)),
        Step::WalkTo(Vec3::new(-3.1, 0.0, 0.0)),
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
    let bed = lies(CROWN);
    play(&mut game, until("climb-6"));
    play(&mut game, vec![Step::Wait(0.4)]);
    let there = game.player().feet;
    assert!((there - bed).length() < 0.35, "{there} {bed}");
    // It does not go without them, who are back on the last lump that is not under it.
    let lump = take::clot(take::RIM - 3, CROWN).expect("it is up");
    play(&mut game, vec![Step::WalkTo(lump), Step::Wait(0.4)]);
    press(&mut game);
    play(&mut game, vec![Step::Wait(4.0)]);
    press(&mut game);
    play(
        &mut game,
        vec![
            Step::Wait(0.5),
            Step::Jump,
            Step::WalkTo(bed),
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
        Step::WalkTo(Vec3::new(-3.1, 0.0, 1.7)),
        Step::WalkTo(Vec3::new(-3.1, 0.0, 0.0)),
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

/// The room with its three takes wound to `at`, in seconds of their wheels, and how far these have been
/// turned for that.
fn set_to(at: [f32; 3]) -> (Cutting, Acts, [f32; 3]) {
    let (mut room, mut acts) = (Cutting::default(), Acts::default());
    let to: [f32; 3] = std::array::from_fn(|k| (at[k] - Bay::ALL[k].start()) / ROUND);
    for k in 0..=400 {
        let turns = to.map(|to| to * (k as f32 / 400.0));
        turn(&mut room, &mut acts, turns, None, Year::Today);
    }
    for _ in 0..240 {
        turn(&mut room, &mut acts, to, None, Year::Today);
    }
    (room, acts, to)
}

/// Lets time run back for `seconds` with somebody in the room who is at `feet` of it.
fn look_back(
    (room, acts, turns): &mut (Cutting, Acts, [f32; 3]),
    seconds: f32,
    feet: impl Fn(&Cutting) -> Vec3,
) -> [f32; 3] {
    for _ in 0..(seconds / DT) as u32 {
        let feet = feet(room);
        turn(room, acts, *turns, Some(feet), Year::Beside);
    }
    Bay::ALL.map(|bay| room.t(bay))
}

/// Whether `now` is `then`, by the takes.
fn same(now: f32, then: f32) -> bool {
    (now - then).abs() < 0.03
}

#[test]
fn whoever_rides_flies_or_climbs_finds_the_other_takes_as_they_were() {
    let index = take::CLOTS - 1;
    let up = |room: &Cutting| {
        let at = take::lump(index, room.t(Bay::Pool).min(take::lands(index)));
        at.with_y(at.y.max(0.0))
    };
    // Up with the water.
    let mut all = set_to([11.4, gust::GUST, tower::WATER]);
    let [pool, deck, slide] = look_back(&mut all, 5.0, up);
    assert!(same(pool, SPRING), "{pool}");
    assert!(
        same(deck, gust::GUST) && same(slide, tower::WATER),
        "{deck} {slide}"
    );
    // On to the ledge with the goggles on: what hangs there goes on hanging.
    let ledge = Vec3::new(0.15, LEDGE, -2.5);
    let [pool, deck, slide] = look_back(&mut all, 6.0, |_| ledge);
    assert!(same(pool, SPRING), "{pool}");
    assert!(
        same(deck, gust::GUST) && same(slide, tower::WATER),
        "{deck} {slide}"
    );
    // Up on it, and on the platform.
    for feet in [
        gust::flyer(gust::TOWEL, gust::GUST).position,
        Vec3::new(4.8, TOP, -6.5),
    ] {
        let now = look_back(&mut all, 6.0, |_| feet);
        assert!(same(now[0], SPRING) && same(now[1], gust::GUST), "{now:?}");
        assert!(same(now[2], tower::WATER), "{now:?}");
    }

    // With the airbed, from the water up to where it hangs as a step.
    let mut all = set_to([CROWN, gust::DOWN, tower::WATER]);
    let bed = |room: &Cutting| room.bed().position;
    let now = look_back(&mut all, 9.0, bed);
    assert!(same(now[0], CROWN) && same(now[1], gust::GUST), "{now:?}");
    assert!(same(now[2], tower::WATER), "{now:?}");

    // On a lump of the crown nothing goes back at all.
    let mut all = set_to([CROWN, gust::DOWN, tower::REACHED]);
    let lump = take::clot(2, CROWN).expect("it is up");
    let now = look_back(&mut all, 4.0, |_| lump);
    assert!(same(now[0], CROWN) && same(now[1], gust::DOWN), "{now:?}");
    assert!(same(now[2], tower::REACHED), "{now:?}");
}

#[test]
fn on_the_ground_of_the_picture_all_three_go_back_and_up_there_only_to_what_takes_one_on() {
    let mut all = set_to([12.0, 14.0, 12.0]);
    let now = look_back(&mut all, 24.0, |_| Vec3::new(1.5, 0.0, -0.3));
    assert!(now.iter().all(|t| *t < 0.1), "{now:?}");
    // And from the floor of the drum nothing runs at all.
    let mut all = set_to([12.0, 14.0, 12.0]);
    let now = look_back(&mut all, 6.0, |_| Vec3::new(0.0, 0.0, 4.0));
    assert!(now.iter().all(|t| *t > 11.9), "{now:?}");
    // A gust that has gone by hangs again for whoever looks back on the deck.
    let mut all = set_to([12.0, 13.0, 12.0]);
    let now = look_back(&mut all, 12.0, |_| Vec3::new(0.15, LEDGE, -2.5));
    assert!(same(now[1], gust::GUST), "{now:?}");
    assert!(now[0] > 11.5 && now[2] > 11.5, "{now:?}");
    // And up by the slide its water runs again.
    let mut all = set_to([12.0, gust::GUST, 12.0]);
    let now = look_back(&mut all, 14.0, |_| Vec3::new(4.8, TOP, -6.5));
    assert!(same(now[2], tower::WATER), "{now:?}");
}

#[test]
fn both_ways_up_go_all_the_way_from_the_floor_to_the_slide() {
    // On the water, up with it, and by what hangs in the wind, all of it with the goggles on.
    let mut game = game();
    let mut steps = until("calm");
    steps.push(Step::WalkTo(super::super::plan::stand(Bay::Deck)));
    steps.push(Step::LookAt(
        super::super::plan::HUBS[1] + Vec3::new(0.0, 1.8, -3.0),
    ));
    steps.extend(super::super::play::wind(
        Bay::Deck,
        gust::MOMENTS[0],
        gust::GUST,
    ));
    let index = take::CLOTS - 1;
    let ball = take::ball(SPRING).position;
    steps.extend([
        Step::WalkTo(Vec3::new(-0.8, 0.0, 2.2)),
        Step::WalkTo(Vec3::new(-0.9, 0.0, 0.0)),
        Step::WalkTo(take::lump(index, take::lands(index)).with_y(0.0)),
        Step::Goggles,
        Step::Wait(4.5),
        Step::LookAt(Vec3::new(0.15, LEDGE, -2.5)),
        Step::Jump,
        Step::WalkTo(ball),
        Step::Wait(0.6),
        Step::Jump,
        Step::WalkTo(Vec3::new(0.15, LEDGE, -2.5)),
    ]);
    steps.extend((0..gust::FLYERS).map(|k| Step::WalkTo(gust::flyer(k, gust::GUST).position)));
    steps.extend([Step::Jump, Step::WalkTo(Vec3::new(4.75, TOP, -6.6))]);
    play(&mut game, steps);
    let feet = game.player().feet;
    assert!((feet.y - TOP).abs() < 0.03, "{feet}");
    // The other way is the one of the script, up to the platform.
    let mut game = super::game();
    play(&mut game, until("top"));
    let feet = game.player().feet;
    assert!((feet.y - TOP).abs() < 0.03, "{feet}");
}

#[test]
fn whoever_only_looks_back_finds_everything_as_it_was() {
    let mut all = set_to([CROWN, gust::GUST, tower::WATER]);
    let before = Vec3::new(1.5, 0.0, -0.3);
    let now = look_back(&mut all, 3.0, |_| before);
    assert!(now[1] < gust::GUST - 1.0 && now[0] < CROWN - 1.0, "{now:?}");
    let (room, acts, turns) = &mut all;
    for _ in 0..(2.0 / DT) as u32 {
        turn(room, acts, *turns, Some(before), Year::Today);
    }
    let now = Bay::ALL.map(|bay| room.t(bay));
    for (now, then) in now.into_iter().zip([CROWN, gust::GUST, tower::WATER]) {
        assert!((now - then).abs() < 0.03, "{now} {then}");
    }
    assert!(Bay::ALL.iter().all(|bay| room.stands(*bay)));
}

#[test]
fn the_padlock_takes_the_key_with_the_goggles_on_and_it_stays_to_be_seen() {
    let mut game = game();
    play(&mut game, until("padlock"));
    play(
        &mut game,
        vec![
            Step::Goggles,
            Step::Wait(0.5),
            Step::Interact,
            Step::Wait(1.5),
        ],
    );
    let at = game.item_at(KEY).expect("a key");
    assert!(at.distance(tower::locked(1.0).position) < 0.1, "{at}");
}

#[test]
fn what_was_made_ready_is_there_again_after_a_look_from_wherever_that_was() {
    let ready = [CROWN, gust::DOWN, tower::REACHED];
    for feet in [
        // On the tiles before the pool, on the bare water, on the grass under the deck, and by the slide.
        Vec3::new(-0.8, 0.0, -0.2),
        Vec3::new(-1.0, 0.0, -1.0),
        Vec3::new(1.5, 0.0, -0.3),
        Vec3::new(5.0, 0.0, -1.0),
    ] {
        let mut all = set_to(ready);
        let now = look_back(&mut all, 10.0, |_| feet);
        let own = Bay::at(feet).expect("it is in the picture");
        assert!(
            now[own as usize] < ready[own as usize] - 3.0,
            "{feet}: {now:?}"
        );
        let (room, acts, turns) = &mut all;
        for _ in 0..(4.0 / DT) as u32 {
            turn(room, acts, *turns, Some(feet), Year::Today);
        }
        let now = Bay::ALL.map(|bay| room.t(bay));
        assert!((0..3).all(|k| same(now[k], ready[k])), "{feet}: {now:?}");
        assert!(Bay::ALL.iter().all(|bay| room.stands(*bay)), "{feet}");
    }
}

#[test]
fn what_is_wound_with_the_goggles_on_stays_wound() {
    let mut all = set_to([CROWN, gust::GUST, tower::WATER]);
    let behind = Vec3::new(1.5, 0.0, -0.3);
    look_back(&mut all, 2.0, |_| behind);
    let (room, acts, turns) = &mut all;
    // From wherever it has run back to, as far on as it is to the airbed.
    let on = (gust::DOWN - room.t(Bay::Deck)) / ROUND;
    let from = turns[1];
    for k in 0..=240 {
        turns[1] = from + on * k as f32 / 240.0;
        turn(room, acts, *turns, Some(behind), Year::Beside);
    }
    let there = room.t(Bay::Deck);
    assert!((there - gust::DOWN).abs() < 0.5, "{there}");
    for _ in 0..(5.0 / DT) as u32 {
        turn(room, acts, *turns, Some(behind), Year::Beside);
    }
    assert!(room.t(Bay::Deck) < there - 1.0, "it runs back again");
    for _ in 0..(4.0 / DT) as u32 {
        turn(room, acts, *turns, Some(behind), Year::Today);
    }
    let now = Bay::ALL.map(|bay| room.t(bay));
    assert!(same(now[1], gust::DOWN) && same(now[0], CROWN), "{now:?}");
}
