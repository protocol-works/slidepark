//! That the takes are functions of their time, that they can be climbed when they stand and not before,
//! that whoever is up there when time goes on comes down well, and that what is taken keeps its moment.

use std::f32::consts::PI;

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::plan::{Bay, LEDGE, LEDGE_AT, TOP, TOP_AT};
use super::set;
use super::state::{BALL, Cutting, FLYERS, KEY, PERCHES, ROUND, Reel, bay_of, moment, perch};
use super::take::{self, CROWN, DEEP, DROPS, ENTRY, LONG, MOMENTS, POOL, SPRING};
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

#[test]
fn whoever_stands_on_a_drop_when_time_goes_on_is_let_down_into_the_water_and_walks_out() {
    for (shot, high) in [("climb-2", 0.36), ("climb-4", 1.28), ("climb-6", 2.02)] {
        let mut game = game();
        play(&mut game, until(shot));
        let from = *game.player();
        assert!((from.feet.y - high).abs() < 0.12, "{shot}: {}", from.feet);
        game.step(
            DT,
            &Input {
                goggles: true,
                ..Input::default()
            },
        );
        let mut last = game.player().feet;
        let mut fastest = 0.0_f32;
        for _ in 0..500 {
            game.step(DT, &Input::default());
            let now = game.player().feet;
            fastest = fastest.max(now.distance(last) / DT);
            assert!(
                (now - from.feet).with_y(0.0).length() < 0.35,
                "{shot}: {now}"
            );
            assert!(now.y < last.y + 1e-3, "{shot}: nobody is thrown up");
            last = now;
        }
        assert!(fastest < 4.2, "{shot}: {fastest} m/s");
        assert!(
            (last.y + DEEP).abs() < 0.03 && game.player().grounded,
            "{last}"
        );
        assert_eq!(
            (from.yaw, from.pitch),
            (game.player().yaw, game.player().pitch)
        );
        // Time stands still again, with them in the water: they wade to the steps and out.
        let press = Step::Goggles;
        let foot = Vec3::new(POOL.1.x - 0.55, 0.0, POOL.1.z - 1.6);
        play(
            &mut game,
            vec![
                press,
                Step::Wait(1.0),
                Step::WalkTo(foot),
                Step::WalkTo(foot.with_z(0.6)),
            ],
        );
        let out = game.player().feet;
        assert!(out.y.abs() < 0.02, "{shot}: {out}");
        // And the water bears again.
        play(&mut game, vec![Step::WalkTo(ENTRY), Step::Wait(0.3)]);
        assert!(game.player().feet.y.abs() < 0.02);
    }
}

#[test]
fn whoever_climbs_through_the_gust_when_it_goes_on_comes_down_on_the_deck() {
    let mut game = game();
    play(&mut game, until("gust-6"));
    let high = game.player().feet.y;
    assert!(high > LEDGE + 1.0, "{high}");
    let mut steps = vec![
        Step::Goggles,
        Step::Wait(3.0),
        Step::Goggles,
        Step::Wait(1.0),
    ];
    let mut last = high;
    for at in play(&mut game, std::mem::take(&mut steps)) {
        assert!(at.y < last + 0.05, "nobody is thrown up: {at}");
        last = last.min(at.y);
    }
    let feet = game.player().feet;
    assert!((feet.y - LEDGE).abs() < 0.03, "{feet}");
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
fn a_wheel_left_near_a_moment_settles_there_and_what_hangs_bears() {
    for bay in [Bay::Pool, Bay::Deck, Bay::Tower] {
        let moments = bay.moments();
        for at in moments {
            for off in [-0.95, -0.5, -0.2, 0.2, 0.5, 0.95] {
                let mut reel = Reel::at(at + off);
                reel.step(DT, 1e-3, 0.0, moments);
                for _ in 0..(3.0 / DT) as usize {
                    reel.step(DT, 0.0, 0.0, moments);
                }
                assert!(reel.stands(), "{at} {off}");
                assert!((reel.t(moments) - at).abs() < 1e-3, "{at} {off}");
            }
        }
    }
    for index in things(Bay::Deck) {
        assert!(perch(index, gust::GUST).is_some(), "{index}");
    }
}
