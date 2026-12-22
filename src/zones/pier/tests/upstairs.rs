//! One gets up the lighthouse with the moon in hand, wherever on the stairs one walks and however
//! straight.

use super::*;
use crate::input::Input;
use crate::player::{Player, WALK_SPEED};
use crate::zone::Pose;

/// As long as in the game: the shorter it is, the less of a step one gets up in one.
const TICK: f32 = 1.0 / 120.0;
/// Ticks somebody may stand still who walks on up the middle. Who leans on the boarding at a corner slides
/// along it slowly, and only has to arrive.
const HELD: u32 = 24;

#[test]
fn one_gets_up_every_flight_with_the_moon_in_hand() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    let (mut stuck, mut tried) = (Vec::new(), 0);
    for flight in 0..3 {
        room.feet = landing(flight);
        room.run(5.0);
        let (first, way) = tower::tread(flight, 0);
        let (last, _) = tower::tread(flight, tower::STEPS - 2);
        // Towards the tower.
        let aside = Vec3::Y.cross(way);
        for along in 0..30_u8 {
            for off in [
                -0.24, -0.12, 0.0, 0.12, 0.24, 0.3, 0.36, 0.42, 0.5, 0.55, 0.6, 0.65, 0.7,
            ] {
                // As near to the tower as that there is only the landing.
                if off > 0.24 && (along > 5 || flight == 0) {
                    continue;
                }
                let from = first + way * (f32::from(along) * 0.09 - 0.75) + aside * off;
                let mut start = Player::at(Pose::facing(from, from + way));
                start.feet.y = from.y + 0.15 + 0.09 * 0.41 * f32::from(along.saturating_sub(5));
                for _ in 0..80 {
                    start.step(TICK, &Input::default(), &room.walkers);
                }
                // Any further round one looks at the tower.
                for turn in (-8..=5).map(|n| n as f32 * 5.0) {
                    // From the last tread of the flight before, this is the end of its rail.
                    if off > 0.5 && turn > 5.0 {
                        continue;
                    }
                    let look = Quat::from_rotation_y(turn.to_radians()) * way;
                    let mut player = Player::at(Pose::facing(start.feet, start.feet + look));
                    tried += 1;
                    let (mut held, mut arrived) = (0, false);
                    let lane = off.abs() < 0.3 && turn.abs() < 17.0;
                    for _ in 0..600 {
                        let was = player.feet;
                        let input = Input {
                            forward: 1.0,
                            ..Input::default()
                        };
                        player.step(TICK, &input, &room.walkers);
                        let by = (player.feet - was).with_y(0.0).length();
                        let slow = by < 0.25 * WALK_SPEED * TICK;
                        held = if slow { held + 1 } else { 0 };
                        arrived = (player.feet - last).dot(way) > 0.2;
                        if (lane && held > HELD) || arrived {
                            break;
                        }
                    }
                    if !arrived {
                        let (a, b) = (start.feet - TOWER, player.feet - TOWER);
                        stuck.push(format!("{flight}: from {a:.2} turned {turn}: {b:.2}"));
                    }
                }
            }
        }
    }
    let some: Vec<_> = stuck.iter().step_by(1 + stuck.len() / 60).collect();
    assert!(stuck.is_empty(), "{} of {tried}: {some:#?}", stuck.len());
}

#[test]
fn one_starts_again_from_wherever_on_the_stairs_one_has_stopped() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    let (mut stuck, mut tried) = (Vec::new(), 0);
    for flight in 0..3 {
        room.feet = landing(flight);
        room.run(5.0);
        let (first, way) = tower::tread(flight, 0);
        for stop in 0..340_u16 {
            // Walked down to there, a centimetre further every time, and stood a while.
            let from = first + way * (f32::from(stop) * 0.01 - 0.6) + Vec3::Y * 1.6;
            let mut start = Player::at(Pose::facing(from, from + way));
            for _ in 0..150 {
                start.step(TICK, &Input::default(), &room.walkers);
            }
            for turn in [-25.0_f32, 0.0, 25.0] {
                let look = Quat::from_rotation_y(turn.to_radians()) * way;
                let mut player = start;
                player.yaw = (-look.x).atan2(-look.z);
                let on = Input {
                    forward: 1.0,
                    ..Input::default()
                };
                for _ in 0..60 {
                    player.step(TICK, &on, &room.walkers);
                }
                tried += 1;
                let far = (player.feet - start.feet).dot(way);
                if far < 0.3 {
                    let at = start.feet - TOWER;
                    stuck.push(format!("{flight}: at {at:.3} turned {turn}: {far:.3}"));
                }
            }
        }
    }
    let some: Vec<_> = stuck.iter().step_by(1 + stuck.len() / 40).collect();
    assert!(stuck.is_empty(), "{} of {tried}: {some:#?}", stuck.len());
}
