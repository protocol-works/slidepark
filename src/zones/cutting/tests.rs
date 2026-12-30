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

mod airbed;
mod arrival;
mod ladder;
mod naive;
mod open;
mod rides;
mod steps;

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
    turn(room, acts, [turns; 3], feet, year);
}

/// The same with each of the three wheels turned as far as it says.
fn turn(room: &mut Cutting, acts: &mut Acts, turns: [f32; 3], feet: Option<Vec3>, year: Year) {
    let toys = turns.map(ToyState::turned);
    let facts = Facts {
        year,
        feet,
        velocity: Vec3::ZERO,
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
        working: None,
        waves: false,
        held: false,
    };
    room.goggles(year);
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

/// Where the airbed lies when the pool is at `pool`.
fn lies(pool: f32) -> Vec3 {
    gust::bed(gust::DOWN, take::holds(pool)).position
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
fn the_splash_is_no_way_up_for_whoever_only_climbs_it() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    for k in 0..40 {
        let t = 0.5 * k as f32;
        let ways = ways_up(solid, Bay::Pool, t);
        assert!(ways.is_empty(), "at {t}: {ways:?}");
    }
    for t in [CROWN - 0.3, CROWN + 0.25, SPRING - 0.2, SPRING + 0.2] {
        let ways = ways_up(solid, Bay::Pool, t);
        assert!(ways.is_empty(), "at {t}: {ways:?}");
    }
}

#[test]
fn one_gets_from_the_crown_onto_the_airbed_but_from_neither_to_the_ledge() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    // With both of them there.
    let mut all = solid.clone();
    let mut put = |index: usize, t: f32| {
        let (mut top, _) = perch(index, t).expect("it bears");
        if index == FLYERS + gust::CARPET {
            top = lies(CROWN);
        }
        let mut own = set::solid(index);
        match &mut own {
            Collider::Mesh { position, .. } => *position += top,
            Collider::Box { center, .. } => *center += top,
        }
        all.push(own);
        top
    };
    let lumps: Vec<Vec3> = (0..take::RIM).map(|index| put(index, CROWN)).collect();
    let bed = put(FLYERS + gust::CARPET, gust::DOWN);
    all.push(set::surface());
    let stage = collision_world(&all);
    assert!(walks(&stage, lumps[3], bed) || leaps(&stage, lumps[3], bed, 0.5));
    // It lies on the last of them.
    assert!(
        (0.08..0.2).contains(&(bed.y - lumps[4].y)),
        "{bed} {}",
        lumps[4]
    );
    for from in [
        bed,
        bed + Vec3::new(0.5, 0.0, 0.4),
        bed + Vec3::new(0.4, 0.0, -0.3),
    ] {
        let to = Vec3::new(LEDGE_AT.0.x + 0.45, LEDGE, from.z);
        assert!(!leaps(&stage, from, to, 0.4), "{from}");
    }
    // And on its way it stays clear of what stands high.
    for k in 0..=200 {
        let t = gust::GUST + (gust::DOWN - gust::GUST) * k as f32 / 200.0;
        let at = gust::bed(t, take::holds(CROWN)).position;
        for n in 0..90 {
            let a = n as f32 * PI / 45.0;
            let r = take::leans(1.0);
            let foot = ENTRY + Vec3::new(a.cos() * r, take::wall(a), a.sin() * r);
            let near = (foot - at).with_y(0.0).length() < 0.8;
            assert!(!near || foot.y < at.y - 0.12, "at {t}: {foot} {at}");
        }
    }
}

#[test]
fn nobody_has_a_page_in_the_face_on_the_way_up() {
    let tops: Vec<Vec3> = (0..gust::FLYERS)
        .map(|index| gust::flyer(index, gust::GUST).position)
        .collect();
    for index in 0..gust::PAGES {
        let (pose, _) = gust::page(index, gust::GUST).expect("it flies");
        for pair in tops.windows(2) {
            for k in 0..=20 {
                let on = pair[0].lerp(pair[1], k as f32 / 20.0);
                let off = pose.position - on;
                let high = (0.0..1.8).contains(&off.y);
                assert!(
                    !high || off.with_y(0.0).length() > 0.6,
                    "page {index}: {off}"
                );
            }
        }
    }
}

#[test]
fn one_gets_up_on_the_crown_all_the_same_and_from_what_springs_back_to_the_ledge() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    let top = |index: usize, t: f32| perch(index, t).expect("it is up").0;
    let crown = stage(solid, Bay::Pool, CROWN);
    for index in 1..take::RIM {
        let (from, to) = (top(index - 1, CROWN), top(index, CROWN));
        assert!(leaps(&crown, from, to, take::WIDE.0), "{index}");
    }
    // Whichever of the two lifts them, they are as good as up.
    let back = stage(solid, Bay::Pool, SPRING);
    let (low, high, ball) = (top(5, SPRING), top(6, SPRING), top(BALL, SPRING));
    assert!(leaps(&back, low, high, take::WIDE.1));
    assert!(leaps(&back, high, ball, 0.3) || walks(&back, high, ball));
    let ledge = Vec3::new(LEDGE_AT.0.x + 0.45, LEDGE, ball.z);
    assert!(leaps(&back, ball, ledge, 0.4));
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
    let top = lies(CROWN);
    let off = game.player().feet - top;
    assert!(
        off.y.abs() < 0.08 && off.with_y(0.0).length() < 0.4,
        "{off}"
    );
}

#[test]
fn the_ball_that_bears_somebody_can_be_seen() {
    for gore in set::gores() {
        let whole = |v: &relic::prelude::Vertex| Vec3::from(v.pos).is_finite();
        assert!(gore.mesh().vertices.iter().all(whole));
    }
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
    // As far out as a hand holds it over the wheel.
    assert!(
        at.distance(game.player().feet + Vec3::Y * 1.4) < 1.3,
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
            let far = if index == gust::TUBE { 0.5 } else { 0.8 };
            let along = Quat::from_rotation_y(gust::heading(index)) * Vec3::X * off * far;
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
        (Bay::Deck, gust::DOWN, 0.45),
        (Bay::Tower, tower::REACHED, 0.3),
    ] {
        for off in [-near, -0.2, 0.2, near] {
            assert!((left_at(bay, at + off) - at).abs() < 1e-3, "{at} {off}");
        }
    }
    // The diver stays where one wants them, and so does the key.
    for (bay, at) in [(Bay::Pool, 5.1), (Bay::Pool, 4.0), (Bay::Tower, 15.0)] {
        assert!((left_at(bay, at) - at).abs() < 0.01, "{at}");
    }
    for index in things(Bay::Deck) {
        assert!(perch(index, gust::GUST).is_some(), "{index}");
    }
}
