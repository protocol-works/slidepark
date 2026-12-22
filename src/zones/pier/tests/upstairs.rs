//! One gets up the lighthouse with the moon in hand, wherever on the stairs one walks and however
//! straight.

use super::*;
use crate::input::Input;
use crate::player::{Player, WALK_SPEED};
use crate::zone::Pose;

const TICK: f32 = 1.0 / 60.0;
/// Ticks somebody may stand still who walks on.
const HELD: u32 = 12;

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
                for _ in 0..40 {
                    start.step(TICK, &Input::default(), &room.walkers);
                }
                // Any further round one leans on the cut corner, and goes along it slowly.
                for turn in (-8..=5).map(|n| n as f32 * 5.0) {
                    // From the last tread of the flight before, this is the end of its rail.
                    if off > 0.5 && turn > 5.0 {
                        continue;
                    }
                    let look = Quat::from_rotation_y(turn.to_radians()) * way;
                    let mut player = Player::at(Pose::facing(start.feet, start.feet + look));
                    tried += 1;
                    let mut held = 0;
                    for _ in 0..90 {
                        let was = player.feet;
                        let input = Input {
                            forward: 1.0,
                            ..Input::default()
                        };
                        player.step(TICK, &input, &room.walkers);
                        let by = (player.feet - was).with_y(0.0).length();
                        let slow = by < 0.25 * WALK_SPEED * TICK;
                        held = if slow { held + 1 } else { 0 };
                        if held > HELD || (player.feet - last).dot(way) > 0.2 {
                            break;
                        }
                    }
                    if held > HELD {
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
