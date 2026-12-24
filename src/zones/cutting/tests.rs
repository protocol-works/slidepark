//! That the takes are functions of their time, that they can be climbed when they stand and not before,
//! that whoever is up there when time goes on comes down well, and that what is taken keeps its moment.

use std::f32::consts::PI;

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::plan::{Bay, LEDGE, LEDGE_AT, TOP, TOP_AT, WAY_OUT};
use super::set;
use super::state::{BALL, Cutting, FLYERS, KEY, PERCHES, ROUND, Reel, bay_of, moment, perch};
use super::take::{self, CROWN, DROPS, ENTRY, LONG, MOMENTS, POOL, SPRING};
use super::{gust, tower};
use crate::bake::BakeQuality;
use crate::game::{Game, Mode};
use crate::hud_state::Chapter;
use crate::input::Input;
use crate::interact::film::{Acts, Facts, Machine, Year};
use crate::interact::runtime::ToyState;
use crate::player::{Player, collision_world};
use crate::script::{ScriptRunner, Step};
use crate::world::{LoadOptions, World};
use crate::zone::{Collider, Pose};
use crate::zones::CUTTING;

const DT: f32 = 1.0 / 120.0;

/// Everything there is at `t`, one after the other.
fn places(t: f32) -> Vec<Option<Vec3>> {
    let mut all = vec![
        Some(take::ball(t).position),
        Some(take::diver(t).position),
        Some(take::diver(t).rotation * Vec3::Y),
    ];
    all.extend((0..PERCHES).map(|index| perch(index, t).map(|(at, _)| at)));
    all.extend((0..DROPS).map(|index| take::drop(index, t).map(|drop| drop.at)));
    all.extend((0..gust::FLYERS).map(|index| Some(gust::flyer(index, t).position)));
    all.extend((0..gust::HATS).map(|index| Some(gust::hat(index, Vec3::Y * 4.0, t).position)));
    all
}

/// A tick in which the hand has turned the wheel `turns` times altogether.
fn tick(room: &mut Cutting, acts: &mut Acts, turns: f32, feet: Option<Vec3>, year: Year) {
    let toys = [ToyState::turned(turns); 3];
    let facts = Facts {
        year,
        feet,
        eye: Vec3::ZERO,
        look: Vec3::NEG_Z,
        items: &[],
        tints: &[],
        warmth: &[],
        given: &[],
        swapped: &[],
        cradled: &[],
        toys: &toys,
        done: 0,
        chapter: Chapter::default(),
        reels: 0,
        lit: 1,
        struck: None,
        used: None,
        stuck: 0.0,
    };
    room.step(DT, &facts, acts);
}

/// The room after the hand has gone to each of `ways` in turn, in turns of the wheel.
fn wound(ways: &[f32]) -> (Cutting, Acts) {
    let (mut room, mut acts) = (Cutting::default(), Acts::default());
    let mut at = 0.0_f32;
    tick(&mut room, &mut acts, at, None, Year::Today);
    for to in ways {
        while (at - to).abs() > 1e-6 {
            at += (to - at).clamp(-0.01, 0.01);
            tick(&mut room, &mut acts, at, None, Year::Today);
        }
    }
    for _ in 0..60 {
        tick(&mut room, &mut acts, at, None, Year::Today);
    }
    (room, acts)
}

#[test]
fn the_same_moment_looks_the_same_whichever_way_it_was_reached() {
    // Straight there, and by the end of the take, its start and a look at the crown.
    let to = 0.55;
    let (straight, now) = wound(&[to]);
    let (round, then) = wound(&[0.9, -0.6, 0.3, 3.0, to]);
    assert!((straight.t(Bay::Pool) - round.t(Bay::Pool)).abs() < 1e-3);
    for (a, b) in places(straight.t(Bay::Pool))
        .iter()
        .zip(places(round.t(Bay::Pool)))
    {
        match (a, b) {
            (Some(a), Some(b)) => assert!(a.distance(b) < 0.01, "{a} {b}"),
            (None, None) => {}
            _ => panic!("{a:?} {b:?}"),
        }
    }
    for (a, b) in now.decks.iter().zip(then.decks) {
        assert!(a.distance(b) < 0.01, "what bears is there as well: {a} {b}");
    }
    assert_eq!((now.gone, now.open), (then.gone, then.open));
}

#[test]
fn nothing_jumps_however_slowly_time_goes_by() {
    let mut last = places(0.0);
    let step = 1.0 / 240.0;
    for k in 1..(LONG / step) as u32 {
        let now = places(k as f32 * step);
        for (index, (a, b)) in last.iter().zip(&now).enumerate() {
            match (a, b) {
                (Some(a), Some(b)) => {
                    let far = a.distance(*b);
                    assert!(far < 5.5 * step, "{index} at {}: {far}", k as f32 * step);
                }
                // It comes and goes at the surface of the water.
                (Some(at), None) | (None, Some(at)) => {
                    // Things in the wind bear nobody while they lean.
                    let leans = (3 + FLYERS..3 + PERCHES).contains(&index);
                    assert!(at.y < 0.2 || leans, "{index}: {at}");
                }
                (None, None) => {}
            }
        }
        last = now;
    }
}

#[test]
fn the_wheel_reaches_every_moment_and_lingers_at_three() {
    let mut last = moment(0.0, &MOMENTS);
    assert!(last.abs() < 1e-3 && (moment(LONG, &MOMENTS) - LONG).abs() < 1e-3);
    for k in 1..2000 {
        let now = moment(k as f32 * LONG / 2000.0, &MOMENTS);
        assert!(now > last, "forwards is forwards");
        last = now;
    }
    for at in MOMENTS {
        assert!((moment(at, &MOMENTS) - at).abs() < 0.02, "{at}");
        assert!(moment(at + 0.1, &MOMENTS) - moment(at - 0.1, &MOMENTS) < 0.08);
    }
    // Wound far past the end, it comes back at once.
    let (room, _) = wound(&[9.0, 8.5]);
    assert!(
        (room.t(Bay::Pool) - (LONG - 0.5 * ROUND)).abs() < 0.05,
        "{}",
        room.t(Bay::Pool)
    );
}

/// What bears somebody in `bay`.
fn things(bay: Bay) -> impl Iterator<Item = usize> {
    (0..PERCHES).filter(move |index| bay_of(*index) == bay)
}

/// What the player walks on at `t`, while time stands still.
fn stage(zone: &[Collider], bay: Bay, t: f32) -> PhysicsWorld {
    let mut all = zone.to_vec();
    all.push(set::surface());
    all.extend(things(bay).filter_map(|index| {
        let (top, _) = perch(index, t)?;
        let mut solid = set::solid(index);
        match &mut solid {
            Collider::Mesh { position, .. } => *position += top,
            Collider::Box { center, .. } => *center += top,
        }
        Some(solid)
    }));
    collision_world(&all)
}

/// Whether somebody who does no more than walk and jump gets from `from` to `to`, as near to it as
/// `wide`: whether they jump at once or a little late, and without looking twice.
fn leaps(world: &PhysicsWorld, from: Vec3, to: Vec3, wide: f32) -> bool {
    [0.0, 0.07, 0.14].into_iter().all(|late| {
        let mut player = Player::at(Pose::facing(from + Vec3::Y * 0.01, to));
        for _ in 0..12 {
            player.step(DT, &Input::default(), world);
        }
        let after = (late / DT) as usize;
        for k in 0..150 {
            let left = (to - player.feet).dot((to - from).with_y(0.0).normalize());
            let input = Input {
                forward: if left > 0.2 && k < 100 { 1.0 } else { 0.0 },
                jump: k == after,
                ..Input::default()
            };
            player.step(DT, &input, world);
        }
        let off = player.feet - to;
        // On the ledge it does not matter where.
        let there = off.with_y(0.0).length() < wide + 0.25 || to.y == LEDGE || to.y == TOP;
        player.grounded && off.y.abs() < 0.05 && there
    })
}

/// Whether somebody gets there who only walks.
fn walks(world: &PhysicsWorld, from: Vec3, to: Vec3) -> bool {
    let mut player = Player::at(Pose::facing(from + Vec3::Y * 0.01, to));
    for _ in 0..200 {
        let left = (to - player.feet).dot((to - from).with_y(0.0).normalize());
        let input = Input {
            forward: if left > 0.1 { 1.0 } else { 0.0 },
            ..Input::default()
        };
        player.step(DT, &input, world);
    }
    player.grounded && (player.feet - to).length() < 0.3 && (player.feet.y - to.y).abs() < 0.05
}

/// The ways up at `t` from the water to the deck, or from the deck to the platform of the slide, each
/// by the things it goes over.
fn ways_up(zone: &[Collider], bay: Bay, t: f32) -> Vec<Vec<usize>> {
    let world = stage(zone, bay, t);
    let floor = if bay == Bay::Pool { 0.0 } else { LEDGE };
    let tops: Vec<(usize, Vec3, f32)> = things(bay)
        .filter_map(|index| perch(index, t).map(|(top, wide)| (index, top, wide)))
        .collect();
    let mut ways: Vec<Vec<usize>> = (tops.iter())
        .filter(|(_, top, wide)| {
            // From the water next to it, wherever there is nothing in the way.
            (0..8).any(|k| {
                let out = Quat::from_rotation_y(k as f32 * 0.25 * PI) * Vec3::X;
                let from = (*top + out * 1.15).with_y(floor);
                let clear = |p: &(usize, Vec3, f32)| {
                    (p.1 - from).with_y(0.0).length() > p.2 + 0.35 || p.1.y > floor + 2.0
                };
                tops.iter().all(clear)
                    && (leaps(&world, from, *top, *wide) || walks(&world, from, *top))
            })
        })
        .map(|(index, _, _)| vec![*index])
        .collect();
    let mut up = Vec::new();
    while let Some(way) = ways.pop() {
        let Some((_, from, _)) = way
            .last()
            .and_then(|last| tops.iter().find(|p| p.0 == *last))
        else {
            continue;
        };
        let edge = if bay == Bay::Pool {
            Vec3::new(LEDGE_AT.0.x + 0.45, LEDGE, from.z)
        } else {
            Vec3::new(TOP_AT.0.x + 0.45, TOP, from.z.min(TOP_AT.1.y - 1.3))
        };
        if edge.distance(*from) < 2.2 && leaps(&world, *from, edge, 0.4) {
            up.push(way.clone());
        }
        for (index, top, wide) in &tops {
            let near = top.y > from.y + 0.1 && (*top - *from).with_y(0.0).length() < 2.2;
            let gets = || leaps(&world, *from, *top, *wide) || walks(&world, *from, *top);
            if near && !way.contains(index) && gets() {
                let mut on = way.clone();
                on.push(*index);
                ways.push(on);
            }
        }
    }
    up
}

fn zone() -> World {
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(CUTTING),
        ..LoadOptions::default()
    })
    .expect("the zone builds")
}

#[test]
fn there_is_a_way_up_at_two_moments_and_none_too_early_or_too_late() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    let whole = [0, 1, 2, 3, 4];
    for t in [CROWN - 0.3, CROWN, CROWN + 0.25] {
        let ways = ways_up(solid, Bay::Pool, t);
        assert!(ways.iter().any(|way| way[..] == whole), "{t}: {ways:?}");
    }
    let ways = ways_up(solid, Bay::Pool, SPRING);
    assert!(ways.iter().any(|way| way[..] == [5, 6, BALL]), "{ways:?}");
    for t in [0.0, 4.25, 5.0, 5.6, 7.5, 8.2, 10.0, 12.0, LONG] {
        assert!(
            ways_up(solid, Bay::Pool, t).is_empty(),
            "at {t}: {:?}",
            ways_up(solid, Bay::Pool, t)
        );
    }
}

#[test]
fn the_gust_is_a_way_up_while_it_holds_its_breath_and_at_no_other_time() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    let whole: Vec<usize> = things(Bay::Deck).collect();
    for t in [gust::GUST - 0.12, gust::GUST, gust::GUST + 0.12] {
        let ways = ways_up(solid, Bay::Deck, t);
        assert!(ways.contains(&whole), "{t}: {ways:?}");
    }
    for t in [0.0, gust::MOMENTS[0], 5.0, 7.0, 8.0, 11.5, 14.0, LONG] {
        let ways = ways_up(solid, Bay::Deck, t);
        assert!(ways.is_empty(), "at {t}: {ways:?}");
    }
}

/// Prints when there is a way up, and by what.
#[test]
#[ignore = "a measurement"]
fn when_is_there_a_way_up() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    for t in [CROWN, SPRING] {
        let stage = stage(solid, Bay::Pool, t);
        for (a, b) in (0..FLYERS).flat_map(|a| (0..FLYERS).map(move |b| (a, b))) {
            if let (Some((from, _)), Some((to, wide))) = (perch(a, t), perch(b, t))
                && a != b
            {
                let leap = leaps(&stage, from, to, wide);
                println!("{t} {a}->{b} {} {leap}", (to - from).with_y(0.0).length());
            }
        }
    }
    let up = stage(solid, Bay::Deck, gust::GUST);
    let on = |index: usize| perch(index, gust::GUST).expect("it hangs").0;
    for k in 0..16 {
        let out = Quat::from_rotation_y(k as f32 * 0.125 * PI) * Vec3::X;
        let from = (on(FLYERS) + out * 1.15).with_y(LEDGE);
        println!("from {from}: {}", leaps(&up, from, on(FLYERS), 0.45));
    }
    for index in FLYERS..PERCHES - 1 {
        println!("{index} on: {}", leaps(&up, on(index), on(index + 1), 0.45));
    }
    let last = on(PERCHES - 1);
    for z in [-5.4, -5.9, -6.4, -6.9] {
        println!(
            "up at {z}: {}",
            leaps(&up, last, Vec3::new(4.65, TOP, z), 0.4)
        );
    }
    for k in 100..220 {
        let t = k as f32 * 0.05;
        let ways = ways_up(solid, Bay::Pool, t);
        if !ways.is_empty() {
            println!("{t:.2} {ways:?}");
        }
    }
}

/// The room on the last lap, in which the goggles with the diamond let time run backwards.
fn game() -> Game {
    let mut game = Game::start_in_zone(zone(), CUTTING).expect("starts");
    for _ in 0..30 {
        game.step(DT, &Input::default());
    }
    game
}

/// Plays `steps`, and says how they went by the feet at every tick.
fn play(game: &mut Game, steps: Vec<Step>) -> Vec<Vec3> {
    let mut runner = ScriptRunner::new(steps);
    let mut feet = Vec::new();
    while !runner.finished() {
        let input = runner.tick(DT, &game.player().view()).input;
        game.step(DT, &input);
        if !matches!(game.mode(), Mode::Walk { .. }) {
            // They have left.
            return feet;
        }
        feet.push(game.player().feet);
    }
    assert!(runner.stuck().is_empty(), "{:?}", runner.stuck());
    feet
}

/// The script up to and with the picture `last`.
fn until(last: &'static str) -> Vec<Step> {
    let mut steps = super::play::script();
    let end = steps.iter().position(|step| *step == Step::Shot(last));
    steps.truncate(end.expect("such a picture") + 1);
    steps
}

#[test]
fn the_script_stops_the_take_where_it_means_to() {
    // The three things that hang highest at the crown are where the script leaves them.
    let mut game = game();
    play(&mut game, until("climb-6"));
    let top = take::clot(4, CROWN).expect("it is up");
    let off = game.player().feet - top;
    assert!(
        off.y.abs() < 0.08 && off.with_y(0.0).length() < 0.4,
        "{off}"
    );
}

/// A tick with the goggles pressed.
fn press(game: &mut Game) {
    let input = Input {
        goggles: true,
        ..Input::default()
    };
    game.step(DT, &input);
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
    steps.push(Step::WalkTo(super::plan::stand(Bay::Deck)));
    steps.push(Step::LookAt(
        super::plan::HUBS[1] + Vec3::new(0.0, 1.8, -3.0),
    ));
    steps.extend(super::play::wind(Bay::Deck, 0.0, LONG));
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
fn the_ball_that_bears_somebody_can_be_seen() {
    for gore in set::gores() {
        let whole = |v: &relic::prelude::Vertex| Vec3::from(v.pos).is_finite();
        assert!(gore.mesh().vertices.iter().all(whole));
    }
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

#[test]
fn nobody_gets_into_the_dry_slide_or_behind_it() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    // The chain is down and the slide dry, as after the key has been thrown.
    let stage = collision_world(solid);
    for x in [-0.7, -0.3, 0.0, 0.3, 0.7] {
        let from = WAY_OUT + Vec3::new(x, 0.0, 1.0);
        let mut player = Player::at(Pose::facing(from, from - Vec3::Z));
        for k in 0..600 {
            let input = Input {
                forward: 1.0,
                jump: k % 90 == 60,
                ..Input::default()
            };
            player.step(DT, &input, &stage);
            assert!(player.feet.y > TOP - 0.05, "{x}: {}", player.feet);
        }
        assert!(player.feet.z > WAY_OUT.z - 0.6, "{x}: {}", player.feet);
    }
}

#[test]
fn the_water_and_the_open_chain_are_never_there_at_once_but_for_the_key() {
    for k in 0..2000 {
        let t = k as f32 * LONG / 2000.0;
        assert!(tower::water(t) < 0.05 || tower::chain(t) < 0.05, "at {t}");
    }
    // Wound to where the key hangs in the air, taken there, and wound back: it is still there.
    let mut game = game();
    play(&mut game, until("water-again"));
    let at = game.item_at(KEY).expect("a key");
    assert!(
        at.distance(game.player().feet + Vec3::Y * 1.4) < 1.0,
        "{at}"
    );
    let feet = play(
        &mut game,
        super::play::script().split_off(until("water-again").len()),
    );
    assert!(!feet.is_empty() && !matches!(game.mode(), Mode::Walk { .. }));
}

#[test]
fn the_script_gets_up_and_out() {
    let mut game = game();
    let feet = play(&mut game, super::play::script());
    let high = feet.iter().fold(0.0_f32, |most, at| most.max(at.y));
    assert!(high > TOP - 0.05, "{high}");
    assert!(
        !matches!(game.mode(), Mode::Walk { .. }),
        "{:?}",
        feet.last()
    );
}

#[test]
fn whoever_walks_through_the_gust_gets_up_without_a_leap_wherever_they_tread() {
    let top = |index: usize| gust::flyer(index, gust::GUST).position;
    // On the same side all the way, and from one side to the other.
    let sides = [-0.7, -0.35, 0.0, 0.35, 0.7].map(|off| [(off, 1.0), (off, -1.0)]);
    for (off, turns) in sides.into_iter().flatten() {
        let mut off: f32 = off;
        let mut game = game();
        play(&mut game, until("gust-3"));
        for index in 0..gust::FLYERS {
            // Beside the middle, along the length of what they tread on.
            let along = Quat::from_rotation_y(gust::heading(index)) * Vec3::X * off;
            play(
                &mut game,
                vec![Step::WalkTo(top(index) + along), Step::Wait(0.4)],
            );
            let feet = game.player().feet;
            let droops = if index == gust::PARASOL {
                gust::droops((feet - top(index)).with_y(0.0).length() / gust::CANOPY.0)
            } else {
                0.0
            };
            assert!(
                (feet.y - top(index).y + droops).abs() < 0.05,
                "{off}, {index}: {feet}"
            );
            off *= turns;
        }
        play(
            &mut game,
            vec![
                Step::Jump,
                Step::WalkTo(Vec3::new(4.75, TOP, -6.6)),
                Step::Wait(0.4),
            ],
        );
        let feet = game.player().feet;
        assert!((feet.y - TOP).abs() < 0.03, "{off}: {feet}");
    }
}

#[test]
fn a_wheel_left_near_a_stair_settles_there_and_anywhere_else_it_stays() {
    let left_at = |bay: Bay, at: f32| {
        let mut reel = Reel::at(at);
        reel.step(DT, 1e-3, 0.0, bay);
        for _ in 0..(3.0 / DT) as usize {
            reel.step(DT, 0.0, 0.0, bay);
        }
        assert!(reel.stands(), "{at}");
        reel.turned()
    };
    for (bay, at, near) in [
        (Bay::Pool, CROWN, 0.4),
        (Bay::Pool, SPRING, 0.4),
        (Bay::Deck, gust::GUST, 0.95),
    ] {
        for off in [-near, -0.2, 0.2, near] {
            assert!((left_at(bay, at + off) - at).abs() < 1e-3, "{at} {off}");
        }
    }
    // The diver stays where one wants them, and so does the key.
    for (bay, at) in [(Bay::Pool, 5.1), (Bay::Pool, 4.0), (Bay::Tower, 15.2)] {
        assert!((left_at(bay, at) - at).abs() < 0.01, "{at}");
    }
    for index in things(Bay::Deck) {
        assert!(perch(index, gust::GUST).is_some(), "{index}");
    }
}
