//! There is nowhere to fall into that one does not get out of again.

use super::*;
use crate::input::Input;
use crate::player::{HEIGHT, Player, RADIUS};
use crate::zone::Pose;
use crate::zones::pier::plan::{BOARDS, DRIED, LANDINGS, STAIR};

const TICK: f32 = 1.0 / 60.0;
/// How far somebody gets who is not stuck, in the time they are given for it.
const FREE: f32 = 0.75;
const TRIES: f32 = 1.1;

/// Way `n` of `of`, all round.
fn way(n: usize, of: usize) -> Vec3 {
    Quat::from_rotation_y(n as f32 / of as f32 * std::f32::consts::TAU) * Vec3::NEG_Z
}

fn go(jump: bool) -> Input {
    Input {
        forward: 1.0,
        jump,
        ..Input::default()
    }
}

/// Whether somebody at `feet` can walk on, some way or other, in a world that does not move.
fn free(world: &PhysicsWorld, feet: Vec3) -> bool {
    [false, true].into_iter().any(|jumps| {
        (0..12).any(|n| {
            let mut player = Player::at(Pose::facing(feet, feet + way(n, 12)));
            for _ in 0..(TRIES / TICK) as u32 {
                player.step(TICK, &go(jumps), world);
            }
            (player.feet - feet).with_y(0.0).length() > FREE
        })
    })
}

/// Every place on the stairs one starts from: treads and landings.
fn stairs() -> Vec<Vec3> {
    let treads = (0..3).flat_map(|flight| (0..7).map(move |step| tower::tread(flight, step).0));
    treads.chain((0..4).map(landing)).collect()
}

#[test]
fn nobody_falls_in_between_the_stairs_and_the_tower() {
    let mut room = Room::new(60.0);
    room.film(true);
    room.run(0.5);
    let (mut inside, mut stuck) = (Vec::new(), Vec::new());
    for from in stairs() {
        for n in 0..16 {
            for jumps in [false, true] {
                let start = from + Vec3::Y * 0.02;
                let mut player = Player::at(Pose::facing(start, start + way(n, 16)));
                for _ in 0..150 {
                    player.step(TICK, &go(jumps), &room.walkers);
                }
                let off = player.feet - TOWER;
                let within = off.x.abs().max(off.z.abs()) < STAIR.0 - 0.1;
                if within && from.y > 0.3 {
                    inside.push(format!("{from:.2} way {n}, {jumps}: {:.2}", player.feet));
                }
                if !free(&room.walkers, player.feet) {
                    stuck.push(format!("{from:.2} way {n}, {jumps}: {:.2}", player.feet));
                }
            }
        }
    }
    assert!(stuck.is_empty(), "stuck: {stuck:#?}");
    assert!(inside.is_empty(), "over the rope: {inside:#?}");
}

#[test]
fn nor_with_the_moon_in_hand_and_the_sea_under_them() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    // Up with it once, and the sea after.
    for index in 0..4 {
        room.feet = landing(index);
        room.run(2.0);
    }
    let mut stuck = Vec::new();
    for from in stairs() {
        let mid = TOWER.with_y(from.y);
        let to = mid - from;
        for (turn, jumps) in [(-0.5, true), (0.0, false), (0.0, true), (0.5, true)] {
            let start = from + Vec3::Y * 0.02;
            let way = Quat::from_rotation_y(turn) * to;
            // The sea makes way for them before they get there: see the test below.
            room.feet = start;
            room.run(3.0);
            let mut player = Player::at(Pose::facing(start, start + way));
            let walk = |room: &mut Room, player: &mut Player, jumps: bool, ticks: u32| {
                for _ in 0..ticks {
                    player.step(TICK, &go(jumps), &room.walkers);
                    room.feet = player.feet;
                    room.look = player.look_dir();
                    room.tick();
                    player.feet = room.feet;
                }
            };
            walk(&mut room, &mut player, jumps, 90);
            if !free(&room.walkers, player.feet) {
                stuck.push(format!("{from:.2} turned {turn}: {:.2}", player.feet));
            }
        }
    }
    assert!(stuck.is_empty(), "stuck: {stuck:#?}");
}

#[test]
fn the_sea_keeps_ahead_of_whoever_runs_down() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.at_the_top();
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.run(2.0);
    // Down every flight as fast as one gets, leaping or not.
    for jumps in [false, true] {
        room.feet = landing(3);
        room.run(8.0);
        assert!(room.pier.borrow().tide.level > 3.0, "it is not high water");
        let mut player = Player::at(Pose::facing(landing(3), landing(2)));
        let mut deepest = f32::MIN;
        for flight in (0..3).rev() {
            let goal = landing(flight);
            for _ in 0..600 {
                let to = goal - player.feet;
                if to.with_y(0.0).length() < 0.35 {
                    break;
                }
                player.yaw = (-to.x).atan2(-to.z);
                player.step(TICK, &go(jumps), &room.walkers);
                room.feet = player.feet;
                room.tick();
                player.feet = room.feet;
                deepest = deepest.max(room.pier.borrow().tide.level - player.feet.y);
            }
            let left = (goal - player.feet).with_y(0.0).length();
            assert!(left < 0.4, "flight {flight}, {jumps}: {left:.2} m short");
        }
        assert!(deepest < 1.2, "{deepest:.2} m of water over the feet");
        assert!(
            free(&room.walkers, player.feet),
            "stuck at {:.2}",
            player.feet
        );
    }
}

/// Drops somebody everywhere in the tank, and lets them try to walk on.
fn holes(room: &Room, high: &[f32]) -> Vec<String> {
    let mut holes = Vec::new();
    for high in high {
        for i in 0..38 {
            for k in 0..50 {
                let at = Vec3::new(-8.6 + i as f32 * 0.47, *high, -13.4 + k as f32 * 0.53);
                // Only where a body has room to begin with.
                let hits = |from: Vec3, to: Vec3, far: f32| {
                    (room.walkers.raycast(&Ray::new(from, to), far, None)).is_some()
                };
                let round = |up: f32| (0..8).any(|n| hits(at + Vec3::Y * up, way(n, 8), RADIUS));
                if hits(at, Vec3::Y, HEIGHT) || (3..15).any(|k| round(0.1 * k as f32)) {
                    continue;
                }
                let mut player = Player::at(Pose::new(at, 0.0));
                for _ in 0..80 {
                    player.step(TICK, &Input::default(), &room.walkers);
                }
                if player.feet.y > FLOOR - 0.5 && !free(&room.walkers, player.feet) {
                    holes.push(format!("{at:.2}: stuck at {:.2}", player.feet));
                }
            }
        }
    }
    holes
}

#[test]
fn there_is_no_pocket_in_the_dry_tank_in_either_year() {
    let mut room = Room::new(60.0);
    for film in [false, true] {
        room.film(film);
        room.feet = script::ARRIVAL;
        room.run(0.5);
        let holes = holes(&room, &[FLOOR + 0.9, 0.6, LANDINGS[2]]);
        assert!(holes.is_empty(), "film {film}: {holes:#?}");
    }
}

#[test]
fn there_is_no_pocket_in_the_sea_round_the_boat_the_boards_and_the_bridge() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    let wades = |room: &Room| room.pier.borrow().tide.level - tide::WADES;
    let low = holes(&room, &[wades(&room) + 0.1, 0.4]);
    assert!(low.is_empty(), "low water: {low:#?}");
    room.reach_the_bridge();
    let high = holes(&room, &[wades(&room) + 0.1, BRIDGE.y + 0.4]);
    assert!(high.is_empty(), "high water: {high:#?}");
}

#[test]
fn the_boards_lead_from_the_jetty_to_the_boat_at_the_lighthouse() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    room.feet = landing(0);
    room.run(6.0);
    let level = room.pier.borrow().tide.level;
    let mut stops: Vec<Vec3> = (BOARDS[..2].iter())
        .map(|b| Vec3::new(b.x, level, b.y))
        .collect();
    stops.push(room.deck());
    stops.push(landing(0));
    let start = Vec3::new(-1.4, 0.0, 1.6);
    room.feet = start;
    let mut player = Player::at(Pose::facing(start, stops[0]));
    for (index, to) in stops.into_iter().enumerate() {
        let mut near = f32::INFINITY;
        for _ in 0..60 * 9 {
            // The boat is where whoever is on the boards wants it.
            let to = if index == 2 { room.deck() } else { to };
            let way = (to - player.feet).with_y(0.0);
            player.yaw = (-way.x).atan2(-way.z);
            player.step(TICK, &go(false), &room.walkers);
            room.feet = player.feet;
            room.look = player.look_dir();
            room.tick();
            player.feet = room.feet;
            near = way.length();
            if near < 0.45 {
                break;
            }
        }
        assert!(near < 0.45, "not at {to:.2} but at {:.2}", player.feet);
        assert!(player.feet.y > level - 0.1, "in the water: {}", player.feet);
    }
    // None of them comes near the bridge.
    let last = BOARDS[BOARDS.len() - 1];
    assert!(last.y - plan::BOARD.y > BRIDGE.z + 5.0);
}

#[test]
fn one_gets_no_paint_today() {
    let mut room = Room::new(60.0);
    let toy = room.game.toys[state::PAINT].clone();
    for (film, there) in [(false, false), (true, true)] {
        room.film(film);
        room.run(0.3);
        for n in 0..12 {
            let eye = toy.focus.with_y(FLOOR + 1.62) + way(n, 12) * 1.25;
            let to = toy.focus - eye;
            let clear = to.length() - toy.radius - 0.05;
            let wall = room.walkers.raycast(&Ray::new(eye, to), clear, None);
            assert_eq!(wall.is_none(), there, "film {film}, from {eye:.2}");
        }
    }
    assert!(
        DRIED.distance(toy.focus) > 0.6,
        "what is left of it is beside it"
    );
}
