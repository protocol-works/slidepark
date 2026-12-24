//! The machinery by itself.

use super::super::bath::{BALLS, Bath, Has, SHOWS};
use super::super::finale::Round;
use super::super::plan::{Block, solids};
use super::*;
use crate::echo::{Deed, Moment};

fn blocks() -> Vec<Block> {
    solids().into_iter().map(|(block, _)| block).collect()
}

#[test]
fn the_three_copies_are_one_room() {
    for side in Side::ALL {
        for at in [Vec3::new(1.0, -7.0, 3.0), Vec3::new(-8.5, 2.0, -11.0)] {
            assert!(side.room(side.own(at)).distance(at) < 1e-4);
            assert!((side.turn() * at).distance(side.way(at)) < 1e-4);
        }
        // Their own floor is under them.
        assert!((side.own(side.lies(2.0, 0.0, 1.0)).y).abs() < 1e-4);
        assert_eq!(Side::nearest(side.lies(0.5, 0.4, 2.0)), side);
        assert_eq!(side.way(side.down()), Vec3::NEG_Y);
    }
}

/// The balls lie still in their basket until somebody comes, and one that is let go of falls to the floor
/// of whoever had it, wherever that is.
#[test]
fn a_ball_falls_the_way_of_whoever_had_it() {
    let solids = blocks();
    let mut bath = Bath::default();
    for beat in 0..300 {
        bath.beat(beat, &[None; 3], &solids);
    }
    // All but the one that shows what the water is for.
    assert_eq!(bath.balls[..SHOWS], Bath::default().balls[..SHOWS]);
    for side in Side::ALL {
        let mut bath = Bath::default();
        let start = bath.balls[6].at;
        let place = side.lies(6.0, 1.2, 8.0);
        for beat in 0..240 {
            let mut all = [None; 3];
            all[side as usize] = Some(Moment {
                hand: if beat == 0 { start } else { place },
                deed: match beat {
                    0 => Some(Deed::Took(6)),
                    20 => Some(Deed::Let(Vec3::ZERO)),
                    _ => None,
                },
                ..Moment::default()
            });
            bath.beat(beat, &all, &solids);
        }
        let own = side.way(bath.balls[6].at) + Vec3::Y * HALF.y;
        assert!(
            (own.y - super::super::bath::ROUND).abs() < 0.02,
            "{side:?}: {own}"
        );
        assert_eq!(bath.balls[6].way, side);
    }
}

/// What rolls into a jet comes up into the ball of water, and any hand that reaches in there finds it.
#[test]
fn the_jets_carry_balls_and_the_water_keeps_them() {
    let solids = blocks();
    let mut bath = Bath::default();
    let start = bath.balls[6].at;
    let roll = |beat: u32| Moment {
        hand: if beat == 0 {
            start
        } else {
            Side::Pink.lies(0.3, 0.6, 3.0)
        },
        deed: match beat {
            0 => Some(Deed::Took(6)),
            5 => Some(Deed::Let(Vec3::new(0.0, 0.0, -2.0))),
            _ => None,
        },
        ..Moment::default()
    };
    for beat in 0..500 {
        bath.beat(beat, &[Some(roll(beat)), None, None], &solids);
    }
    assert_eq!(bath.balls[6].has, Has::Water);
    let reach = Moment {
        hand: Vec3::new(-2.0, 0.0, 1.0),
        deed: Some(Deed::Took(2)),
        ..Moment::default()
    };
    bath.beat(500, &[None, Some(reach), None], &solids);
    assert_eq!(
        bath.holds(Side::Green),
        Some(6),
        "ball 2 is still in the basket"
    );
}

/// The same attempts always come to the same thing, and no ball ever leaves the room.
#[test]
fn balls_stay_in_the_room_whatever_is_done_with_them() {
    let solids = blocks();
    let hash = |n: u32| {
        let x = (n.wrapping_mul(0x9E37_79B1) ^ 0x5bd1_e995).wrapping_mul(0x85EB_CA77);
        ((x >> 9) & 0xffff) as f32 / 65_535.0 * 2.0 - 1.0
    };
    let run = || {
        let mut bath = Bath::default();
        for beat in 0..2_700_u32 {
            let all = Side::ALL.map(|side| {
                let round = beat / 40 * 3 + side as u32;
                let which = (round % BALLS as u32) as u8;
                let at = bath.balls[usize::from(which)].at;
                let speed = Vec3::new(hash(round), hash(round + 77), hash(round + 991)) * 9.0;
                Some(Moment {
                    hand: if beat % 40 == 0 {
                        at
                    } else {
                        side.lies(hash(round) * 7.0, 1.2, hash(round + 5) * 6.0)
                    },
                    deed: match beat % 40 {
                        0 => Some(Deed::Took(which)),
                        9 => Some(Deed::Let(speed)),
                        _ => None,
                    },
                    turns: if beat % 400 < 90 { 0.01 } else { 0.0 },
                    ..Moment::default()
                })
            });
            bath.beat(beat, &all, &solids);
            for ball in &bath.balls {
                let blue = Side::Blue.way(ball.at).y + HALF.y > -4.5;
                let within = ball.at.abs().cmple(HALF + Vec3::Y * 4.5).all() && blue;
                assert!(within, "beat {beat}: {ball:?}");
            }
        }
        bath
    };
    assert_eq!(run(), run());
}

/// The last round goes from every cabin to the drain, on the walls all the way.
#[test]
fn the_last_round_stays_on_the_walls() {
    let round = Round::new();
    for side in Side::ALL {
        let mut before: Option<Vec3> = None;
        for tick in 0..60 * 60 {
            let Some(stands) = round.at(side, 0, tick as f32 / 60.0) else {
                if before.is_some() {
                    println!("{side:?} is through after {:.1} s", tick as f32 / 60.0);
                    break;
                }
                continue;
            };
            let off = HALF - stands.at.abs();
            assert!(
                off.min_element() < 0.9,
                "{side:?} in the air at {:.1}",
                stands.at
            );
            assert!((stands.up.dot(stands.ahead)).abs() < 1e-3);
            if let Some(before) = before {
                assert!(before.distance(stands.at) < 0.2);
            }
            before = Some(stands.at);
        }
        let last = before.expect("they go");
        assert!(last.y > HALF.y + 1.0, "{side:?} ends at {last:.1}");
        assert!(round.at(side, 0, 0.0).is_none());
    }
}
