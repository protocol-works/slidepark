//! What is said to somebody who tries something too early, at the wrong place or with empty hands.

use super::*;
use crate::interact::film::Remark;
use crate::zones::pier::plan::FLOOR;
use state::HIS_HAND;

impl Room {
    fn remark(&self, of: &str) -> Option<Remark> {
        let film = self.now.film.as_ref().expect("a film set");
        (film.acts.remarks.iter().copied()).find(|r| r.of == of && r.reach > 0.0)
    }
}

#[test]
fn the_seam_answers_empty_hands_and_a_moon_that_comes_too_early() {
    let mut room = Room::new(60.0);
    let seam = "seam in the sky";
    room.film(true);
    room.run(1.0);
    assert!(room.remark(seam).is_none(), "it is not to be seen yet");
    room.film(false);
    room.fetch_the_moon();
    room.run(3.0);
    let says = |room: &Room| room.remark(seam).map(|r| r.says);
    assert!(says(&room).is_some_and(|s| s.contains("too low")));
    room.let_go(PAPER_MOON, Vec3::ZERO);
    room.run(1.0);
    assert!(says(&room).is_some_and(|s| s.contains("too well for hands")));
    room.take(PAPER_MOON);
    for index in 0..4 {
        room.feet = landing(index);
        room.run(4.0);
    }
    // Now there is something to do there.
    assert_eq!(says(&room), None);
}

#[test]
fn after_too_early_a_throw_one_hears_where_the_moon_is() {
    for (from, way, place) in [
        (landing(1), None, "The moon has come down"),
        (Vec3::ZERO, Some(Vec3::new(0.0, -1.0, 0.0)), "in the boat"),
    ] {
        let mut room = Room::new(60.0);
        room.fetch_the_moon();
        room.feet = if way.is_some() { room.deck() } else { from };
        room.run(3.0);
        let hand = room.at(PAPER_MOON);
        room.let_go(PAPER_MOON, (SEAM - hand).normalize() * 8.0);
        if let Some(way) = way {
            // It bounces off the canvas and comes down again.
            room.run(0.3);
            room.take(PAPER_MOON);
            room.tick();
            room.pier.borrow_mut().throw_was_too_early();
            room.let_go(PAPER_MOON, way);
        }
        let said = room.listens(20.0);
        assert!(said.iter().any(|s| s.contains(place)), "{place}: {said:?}");
    }
}

#[test]
fn what_is_asked_stays_as_it_is_while_the_moon_flies() {
    let mut room = Room::new(60.0);
    room.fetch_the_moon();
    for index in 0..4 {
        room.feet = landing(index);
        room.run(4.0);
    }
    assert_eq!(room.told(), state::HIGH_WATER);
    let way = SEAM - room.at(PAPER_MOON);
    room.let_go(PAPER_MOON, way.normalize() * 8.0 + Vec3::Y);
    for _ in 0..60 * 5 {
        room.tick();
        if room.pier.borrow().through() {
            return;
        }
        let film = room.now.film.as_ref().expect("a film set");
        assert_eq!(film.acts.objective, Some(state::HIGH_WATER));
    }
    panic!("it does not get there from the top landing");
}

#[test]
fn the_man_with_the_goggles_sends_one_on_to_the_one_behind_him() {
    let mut room = Room::new(60.0);
    room.fetch(BEACH_BALL);
    room.feet = Vec3::new(-1.4, 0.0, 4.6);
    room.run(3.0);
    let of = "man with the goggles";
    let says = room.remark(of).expect("he has something to say").says;
    assert!(says.contains("points at the one who throws"), "{says}");
    let points = |room: &Room| {
        let pier = room.pier.borrow();
        let (him, other) = (&pier.guests[2], &pier.guests[state::GENTLEMAN]);
        let arm = him.posture().palm - him.head().with_y(1.3);
        arm.with_y(0.0).dot((other.head() - him.head()).with_y(0.0))
    };
    assert!(points(&room) > 0.0, "he points at him");
    assert!(room.now.cradle(&room.game, HIS_HAND, BEACH_BALL));
    room.run(0.2);
    assert!(room.remark(of).is_none());
}

#[test]
fn one_walks_out_of_the_dry_tank_from_everywhere() {
    use std::collections::VecDeque;
    // Today, where the goggles cannot be put on down there.
    let mut room = Room::new(60.0);
    room.fetch(LIFEBUOY);
    room.film(false);
    room.run(0.5);
    let (step, wide) = (0.35, 0.3);
    let place = |i: i32, k: i32| {
        let (x, z) = (-9.4 + i as f32 * step, -13.4 + k as f32 * step);
        Vec3::new(x, FLOOR, z)
    };
    let hits = |from: Vec3, to: Vec3| {
        let way = to - from;
        (room.walkers)
            .raycast(&Ray::new(from, way), way.length(), None)
            .is_some()
    };
    // A body fits, and gets from here to there without a step higher than it takes.
    let open = |a: Vec3, b: Vec3| {
        let side = Vec3::Y.cross(b - a).normalize_or_zero() * wide;
        [0.5, 1.0, 1.6].into_iter().all(|up| {
            [-1.0, 0.0, 1.0]
                .into_iter()
                .all(|k| !hits(a + side * k + Vec3::Y * up, b + side * k + Vec3::Y * up))
        })
    };
    let (wide_i, long_k) = (54, 66);
    let start = (27, 63);
    let mut seen = vec![false; (wide_i * long_k) as usize];
    let mut queue = VecDeque::from([start]);
    seen[(start.0 * long_k + start.1) as usize] = true;
    while let Some((i, k)) = queue.pop_front() {
        for (a, b) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
            let (n, m) = (i + a, k + b);
            if !(0..wide_i).contains(&n) || !(0..long_k).contains(&m) {
                continue;
            }
            let slot = (n * long_k + m) as usize;
            if !seen[slot] && open(place(i, k), place(n, m)) {
                seen[slot] = true;
                queue.push_back((n, m));
            }
        }
    }
    let shut: Vec<Vec3> = (0..wide_i)
        .flat_map(|i| (0..long_k).map(move |k| (i, k)))
        .filter(|(i, k)| !seen[(i * long_k + k) as usize])
        .map(|(i, k)| place(i, k))
        .filter(|at| {
            // Somebody has room to stand there.
            (0..8).all(|n| {
                let turn = n as f32 * std::f32::consts::FRAC_PI_4;
                let out = Vec3::new(turn.sin(), 0.0, turn.cos()) * 0.45;
                [0.5, 1.0, 1.6]
                    .into_iter()
                    .all(|up| !hits(*at + Vec3::Y * up, *at + out + Vec3::Y * up))
            }) && !hits(*at + Vec3::Y * 1.7, *at + Vec3::Y * 0.2)
        })
        .collect();
    assert!(shut.is_empty(), "{} places: {shut:.1?}", shut.len());
}

#[test]
fn whoever_has_lost_the_ball_is_told_where_it_is() {
    let mut room = Room::new(60.0);
    room.bright_ball();
    // Down it goes, straight into the sea, and away from the player with it.
    room.let_go(BEACH_BALL, Vec3::new(-3.0, 2.0, 3.0));
    let mut heard = std::collections::BTreeSet::new();
    for _ in 0..60 {
        room.run(0.5);
        let said = room.told();
        if said.contains("It lies") || said.contains("It floats") {
            heard.insert(said);
        }
        let deck = room.pier.borrow().ferry.deck(room.pier.borrow().tide.level);
        let off = (room.at(BEACH_BALL) - deck).with_y(0.0).length();
        assert!(
            !said.contains("in the boat") || off < 1.6,
            "{off} m from it"
        );
    }
    assert!(!heard.is_empty(), "nobody says where it is");
}

#[test]
fn the_lantern_on_the_boat_says_what_it_is() {
    let mut room = Room::new(60.0);
    room.fetch(LIFEBUOY);
    room.pour(LIFEBUOY, false);
    room.run(1.0);
    let lamp = room.remark("lantern").expect("one can ask about it");
    let deck = room.pier.borrow().ferry.deck(room.pier.borrow().tide.level);
    assert!((lamp.at - deck).with_y(0.0).length() < 1.4 && lamp.at.y > deck.y + 1.0);
}
