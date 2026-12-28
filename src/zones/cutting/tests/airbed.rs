//! That one gets onto the airbed from every side, stays on it and is told what it does; that the wheels answer the
//! first touch; and that nothing else in the picture looks like a way up or lets one out of it.

use super::super::plan::{HUBS, TOP, stand};
use super::super::play::wind;
use super::super::state::AIRBED;
use super::*;

/// The game with the airbed down, on the splash or, once that has fallen in, on the water, and somebody at the edge of
/// the pool.
fn down(pool: f32) -> Game {
    let mut game = game();
    let to = |bay: Bay, from: f32, to: f32| {
        let mut steps = vec![
            Step::WalkTo(Vec3::new(1.0, 0.0, 5.6)),
            Step::WalkTo(stand(bay)),
            Step::LookAt(HUBS[bay as usize] + Vec3::Y * 0.75),
        ];
        steps.extend(wind(bay, from, to));
        steps
    };
    let mut steps = vec![Step::WalkTo(Vec3::new(-1.9, 0.0, 14.5))];
    steps.extend(to(Bay::Pool, MOMENTS[0], pool));
    steps.extend(to(Bay::Deck, gust::MOMENTS[0], gust::DOWN));
    steps.extend([
        Step::WalkTo(Vec3::new(-0.8, 0.0, 2.2)),
        Step::WalkTo(Vec3::new(-0.75, 0.0, -0.1)),
    ]);
    play(&mut game, steps);
    game
}

/// When the last of the splash has fallen in.
const OVER: f32 = 13.0;

/// Where one gets to it from: the edge of the pool before it and further along, the steps, and the water on three sides.
const SIDES: [Vec3; 6] = [
    Vec3::new(-0.75, 0.0, -0.1),
    Vec3::new(-2.6, 0.0, -0.25),
    Vec3::new(-1.05, 0.0, -0.7),
    Vec3::new(-3.3, 0.0, -1.2),
    Vec3::new(-2.9, 0.0, -3.3),
    Vec3::new(-1.3, 0.0, -3.1),
];

#[test]
fn one_climbs_onto_the_airbed_from_every_side_with_one_hand() {
    for pool in [CROWN, OVER] {
        let bed = lies(pool);
        for from in SIDES {
            if pool == CROWN && from.z < -1.0 {
                // The splash stands there.
                continue;
            }
            let mut game = down(pool);
            play(
                &mut game,
                vec![Step::WalkTo(from), Step::LookAt(bed), Step::Wait(0.1)],
            );
            let prompt = game.hud().prompt.expect("something to do");
            assert!(
                format!("{prompt:?}").contains("Climb on"),
                "{from}: {prompt:?}"
            );
            let way = play(&mut game, vec![Step::Interact, Step::Wait(1.2)]);
            for pair in way.windows(2) {
                let fast = pair[0].distance(pair[1]) / DT;
                assert!(fast < 9.0, "{from}: {fast} m/s");
            }
            let feet = game.player().feet;
            assert!(
                (feet.y - bed.y).abs() < 0.08,
                "{pool}, {from}: {feet} {bed}"
            );
            // It has given a little.
            assert!(feet.y < bed.y - 0.04, "{pool}, {from}: {feet} {bed}");
            assert_eq!(game.hud().leads_to, Some("RIDE IT BACK"));
        }
    }
}

#[test]
fn one_steps_onto_it_from_the_water_and_does_not_walk_off_it_by_accident() {
    let bed = lies(OVER);
    let mut game = down(OVER);
    // Over it and on, as somebody does who has not seen what it is.
    let far = bed + (bed - Vec3::new(-0.75, 0.0, -0.1)).with_y(0.0).normalize() * 3.0;
    play(&mut game, vec![Step::LookAt(far)]);
    play(&mut game, vec![Step::Stride(1.0)]);
    let feet = game.player().feet;
    assert!((feet.y - bed.y).abs() < 0.08, "{feet} {bed}");
    // Whoever means it gets off all the same.
    play(&mut game, vec![Step::Stride(2.5)]);
    let feet = game.player().feet;
    assert!(feet.y.abs() < 0.05, "{feet}");
}

#[test]
fn it_goes_back_to_the_deck_without_whoever_stands_beside_it_and_comes_down_again() {
    let mut game = down(OVER);
    let bed = lies(OVER);
    // On the tiles, and on the water next to it.
    for from in [SIDES[0], SIDES[3]] {
        play(
            &mut game,
            vec![Step::WalkTo(from), Step::LookAt(bed), Step::Goggles],
        );
        play(&mut game, vec![Step::Wait(8.0)]);
        assert!(game.player().feet.y.abs() < 0.05);
        // Nothing hangs in the way where it was.
        let hud = game.hud();
        assert!(!format!("{:?}", hud.prompt).contains("Climb on"));
        play(
            &mut game,
            vec![
                Step::Goggles,
                Step::Wait(3.0),
                Step::LookAt(bed),
                Step::Wait(0.1),
            ],
        );
        assert!(
            format!("{:?}", game.hud().prompt).contains("Climb on"),
            "{from}"
        );
    }
    // The room by itself: it is over the deck while they look, wherever they are down there.
    for feet in [Vec3::new(-0.75, 0.0, -0.1), Vec3::new(-3.3, 0.0, -1.2)] {
        let (mut room, mut acts) = (Cutting::default(), Acts::default());
        let to = [OVER, gust::DOWN, tower::WATER];
        let at: [f32; 3] = std::array::from_fn(|k| (to[k] - Bay::ALL[k].start()) / ROUND);
        for k in 0..=600 {
            let now = at.map(|at| at * (k as f32 / 600.0));
            turn(&mut room, &mut acts, now, Some(feet), Year::Today);
        }
        for _ in 0..240 {
            turn(&mut room, &mut acts, at, Some(feet), Year::Today);
        }
        let was = room.bed().position;
        assert!((was - lies(OVER)).length() < 0.02, "{was}");
        for _ in 0..(9.0 / DT) as u32 {
            turn(&mut room, &mut acts, at, Some(feet), Year::Beside);
        }
        let back = room.bed().position;
        assert!(back.y > LEDGE && back.x > LEDGE_AT.0.x, "{feet}: {back}");
        // The needles have stayed where a hand left them.
        let (needle, _) = room.needle(Bay::Deck);
        assert!((needle - gust::DOWN).abs() < 0.03, "{needle}");
        for _ in 0..(4.0 / DT) as u32 {
            turn(&mut room, &mut acts, at, Some(feet), Year::Today);
        }
        assert!((room.bed().position - was).length() < 0.02);
    }
}

#[test]
fn a_wheel_answers_the_first_touch_either_way_and_its_needle_knocks_at_both_ends() {
    for way in [1.0_f32, -1.0] {
        let (mut room, mut acts) = (Cutting::default(), Acts::default());
        let mut most = [0.0_f32; 3];
        for k in 0..60 {
            // A tenth of a turn, in half a second.
            tick(
                &mut room,
                &mut acts,
                way * 0.1 * k as f32 / 60.0,
                None,
                Year::Today,
            );
            for bay in Bay::ALL {
                most[bay as usize] = most[bay as usize].max(room.trembles(bay).abs());
            }
        }
        assert!(most.iter().all(|much| *much > 0.2), "{way}: {most:?}");
        // And it is calm again soon.
        for _ in 0..180 {
            tick(&mut room, &mut acts, way * 0.1, None, Year::Today);
        }
        assert!(Bay::ALL.iter().all(|bay| room.trembles(*bay).abs() < 0.01));
    }
    for (to, end) in [(-3.0_f32, 0.0), (7.0, LONG)] {
        let (mut room, mut acts) = (Cutting::default(), Acts::default());
        let (mut knocks, mut springs) = (0, 0.0_f32);
        for k in 0..1200 {
            acts.cues.clear();
            tick(
                &mut room,
                &mut acts,
                to * k as f32 / 1200.0,
                None,
                Year::Today,
            );
            knocks += acts
                .cues
                .iter()
                .filter(|cue| cue.rate == Some(0.62))
                .count();
            springs = springs.max(room.needle(Bay::Pool).1.abs());
        }
        assert!((room.t(Bay::Pool) - end).abs() < 0.01);
        assert!((3..60).contains(&knocks), "{to}: {knocks}");
        assert!((0.05..0.2).contains(&springs), "{to}: {springs}");
    }
}

#[test]
fn the_splash_is_clearly_no_way_up_to_the_deck() {
    const LEAP: f32 = 0.82;
    for index in 0..take::RIM {
        let top = take::clot(index, CROWN).expect("it is up").y;
        assert!(top + LEAP < LEDGE - 0.8, "{index}: {top}");
    }
    let bed = lies(CROWN).y;
    assert!(bed + LEAP < LEDGE - 0.7, "{bed}");
}

#[test]
fn nobody_gets_off_the_deck_on_the_side_of_the_tower_nor_past_the_hedge() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    let hangs = stage(solid, Bay::Deck, gust::GUST);
    let (low, high) = LEDGE_AT;
    for k in 0..=20 {
        let z = low.y + 0.4 + (high.y - low.y - 0.8) * k as f32 / 20.0;
        for up in [LEDGE, 3.2, 3.9] {
            let from = Vec3::new(high.x - 1.3, up, z);
            // Not out of the middle of something that hangs there.
            let clear = |index: usize| {
                let at = gust::flyer(index, gust::GUST).position;
                (at - from).with_y(0.0).length() > 1.35 || at.y > up + 2.3
            };
            if !(0..gust::FLYERS).all(clear) {
                continue;
            }
            let mut player = Player::at(Pose::facing(from, from + Vec3::X));
            for k in 0..480 {
                let input = Input {
                    forward: 1.0,
                    jump: k % 60 == 20,
                    sprint: true,
                    ..Input::default()
                };
                player.step(DT, &input, &hangs);
            }
            assert!(player.feet.y > LEDGE - 0.05, "{from}: {}", player.feet);
        }
    }
    // Under the tower the hedge goes on.
    let ground = collision_world(solid);
    for k in 0..=12 {
        let from = Vec3::new(4.4 + 0.25 * k as f32, 0.0, -7.6);
        let mut player = Player::at(Pose::facing(from, from - Vec3::Z));
        for k in 0..300 {
            let input = Input {
                forward: 1.0,
                jump: k % 60 == 20,
                ..Input::default()
            };
            player.step(DT, &input, &ground);
        }
        assert!(
            player.feet.z > super::super::plan::DEEP - 0.1,
            "{}",
            player.feet
        );
    }
}

#[test]
fn it_is_there_to_be_climbed_only_when_it_has_come_down() {
    let feet = Some(SIDES[0]);
    let to = (gust::DOWN - gust::MOMENTS[0]) / ROUND;
    let (mut room, mut acts) = (Cutting::default(), Acts::default());
    let bit = 1_u32 << AIRBED;
    for k in 0..=900 {
        let now = [0.0, to * k as f32 / 900.0, 0.0];
        turn(&mut room, &mut acts, now, feet, Year::Today);
        if room.t(Bay::Deck) < gust::DOWN - 0.5 {
            assert!(acts.absent_toys & bit != 0, "at {}", room.t(Bay::Deck));
        }
    }
    for _ in 0..120 {
        turn(&mut room, &mut acts, [0.0, to, 0.0], feet, Year::Today);
    }
    assert!(acts.absent_toys & bit == 0);
    // Not from the wheels.
    turn(
        &mut room,
        &mut acts,
        [0.0, to, 0.0],
        Some(stand(Bay::Pool)),
        Year::Today,
    );
    assert!(acts.absent_toys & bit != 0);
}

/// Somebody on the airbed over the water, who has gone on to one of its ends or to neither. The wheel is wound as far
/// as it goes, and it lies there all the same.
pub(super) fn on_it(end: f32) -> Game {
    let mut game = game();
    let mut steps = vec![
        Step::WalkTo(Vec3::new(-1.9, 0.0, 14.5)),
        Step::WalkTo(Vec3::new(1.0, 0.0, 5.6)),
        Step::WalkTo(stand(Bay::Deck)),
        Step::LookAt(HUBS[1] + Vec3::Y * 0.75),
    ];
    steps.extend(wind(Bay::Deck, gust::MOMENTS[0], gust::DOWN + 3.0));
    steps.extend([
        Step::WalkTo(Vec3::new(-0.8, 0.0, 2.2)),
        Step::WalkTo(SIDES[0]),
        Step::LookAt(lies(OVER)),
        Step::Interact,
        Step::Wait(1.0),
    ]);
    play(&mut game, steps);
    if end != 0.0 {
        let way = along(gust::CARPET) * end;
        play(&mut game, vec![Step::WalkTo(lies(OVER) + way * 0.6)]);
        let ahead = lies(OVER) + way * 20.0;
        play(&mut game, vec![Step::LookAt(ahead), Step::Stride(0.6)]);
    }
    game
}

/// The way from the middle of thing `index` to one of its ends.
pub(super) fn along(index: usize) -> Vec3 {
    Quat::from_rotation_y(gust::heading(index)) * Vec3::X
}

/// Holds that the prompt says `words`, or that it does not.
pub(super) fn says(game: &Game, words: &str, there: bool) {
    let prompt = format!("{:?}", game.hud().prompt);
    assert_eq!(prompt.contains(words), there, "{words}: {prompt}");
}

#[test]
fn whoever_turns_on_the_way_up_is_told_to_look_round_wherever_on_it_they_stand() {
    for end in [-1.0, 0.0, 1.0] {
        let mut game = on_it(end);
        let towel = gust::flyer(gust::CARPET + 1, gust::GUST).position;
        let hangs = gust::flyer(gust::CARPET, gust::GUST).position;
        // Towards the hall, the other way from the towel.
        let hall = (hangs * 2.0 - towel).with_y(LEDGE + 1.6);
        play(
            &mut game,
            vec![Step::Goggles, Step::LookAt(hall), Step::Wait(9.0)],
        );
        let feet = game.player().feet;
        assert!((feet.y - hangs.y).abs() < 0.05, "{end}: {feet}");
        let out = (feet - hangs).dot(along(gust::CARPET)) * end;
        assert!(end == 0.0 || out > 0.75, "{end}: {out}");
        says(&game, "Look round: the yellow towel is a step higher", true);
        // And not any more as soon as they have it before their eyes.
        play(&mut game, vec![Step::LookAt(towel), Step::Wait(0.1)]);
        says(&game, "Look round", false);
        // Nor when it is well in the picture, on its left or on its right.
        let eye = feet + Vec3::Y * crate::player::EYE_HEIGHT;
        for side in [-0.9, 0.9] {
            let beside = eye + Quat::from_rotation_y(side) * (towel - eye);
            play(&mut game, vec![Step::LookAt(beside), Step::Wait(0.1)]);
            says(&game, "yellow towel is a step higher", true);
            says(&game, "Look round", false);
        }
    }
}

#[test]
fn whoever_rides_it_up_is_told_each_step_from_the_deck_to_the_slide() {
    let mut game = on_it(0.0);
    play(
        &mut game,
        vec![
            Step::LookAt(Vec3::new(2.0, LEDGE + 0.6, -4.2)),
            Step::Goggles,
            Step::Wait(9.0),
        ],
    );
    // Off it and onto the deck, one looks at it and is told.
    play(
        &mut game,
        vec![
            Step::WalkTo(Vec3::new(2.7, LEDGE, -3.4)),
            Step::LookAt(gust::flyer(0, gust::GUST).position),
            Step::Wait(0.2),
        ],
    );
    says(&game, "first step up", true);
    // What hangs higher is no step from there, and is not called one.
    play(
        &mut game,
        vec![
            Step::LookAt(gust::flyer(gust::RUG, gust::GUST).position),
            Step::Wait(0.2),
        ],
    );
    says(
        &game,
        "Too high from here. The red airbed is the first step",
        true,
    );
    let next = [
        "yellow towel",
        "ring",
        "blue airbed",
        "chair",
        "pink towel",
        "parasol",
        "jump",
    ];
    for (index, words) in next.into_iter().enumerate() {
        let top = gust::flyer(index, gust::GUST).position;
        if index == 0 {
            play(&mut game, vec![Step::Jump]);
        }
        play(&mut game, vec![Step::WalkTo(top), Step::Wait(0.3)]);
        says(&game, words, true);
        if index == 0 {
            // With one's back to it, too, one is told where to look.
            let away = top * 2.0 - gust::flyer(1, gust::GUST).position;
            play(
                &mut game,
                vec![Step::LookAt(away + Vec3::Y * 1.6), Step::Wait(0.1)],
            );
            says(&game, "Look round: the yellow towel", true);
        }
        if index == gust::TOWEL {
            // It is said at its ends as well as in its middle.
            play(
                &mut game,
                vec![Step::WalkTo(top - along(index)), Step::Wait(0.3)],
            );
            let out = (game.player().feet - top).with_y(0.0).length();
            assert!(out > 0.75, "{out}");
            says(&game, words, true);
        }
    }
    let last = Vec3::new(4.75, TOP, -6.75);
    play(&mut game, vec![Step::Jump, Step::WalkTo(last)]);
    let feet = game.player().feet;
    assert!((feet.y - TOP).abs() < 0.05, "{feet}");
}
