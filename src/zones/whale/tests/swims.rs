//! The whale: she swims evenly, comes when she is called from wherever she is, lies still beside
//! the deck, and touches neither the hall nor anybody in it at any moment of that.

use std::collections::{BTreeMap, HashMap};

use relic::prelude::*;

use super::super::air::{Ball, drift};
use super::super::current::rounds;
use super::super::errand::{Swimmer, WAITS};
use super::super::swim::{self, EYES, PALLET};
use super::super::{WALL_X, WALL_Z, beast, deck, roof, wrap};
use super::{hall, name, touches};
use crate::interact::bearer::{Bearer, Bearing};
use crate::interact::show_then;
use crate::zone::{Collider, Zone};

const DT: f32 = 1.0 / 60.0;
/// Seconds of one round.
const LAP: f32 = 32.5;

/// A swimmer that has been going round for so many seconds.
fn after(seconds: f32) -> Swimmer {
    let mut she = Swimmer::default();
    run(&mut she, seconds, true);
    she
}

fn run(she: &mut Swimmer, seconds: f32, laden: bool) {
    for _ in 0..(seconds / DT).round() as usize {
        she.step(DT, false, laden);
    }
}

/// Calls her and waits until she lies there. Returns how long that took.
fn call(she: &mut Swimmer, laden: bool) -> f32 {
    she.step(DT, true, laden);
    for k in 1..60 * 60 {
        if she.bearing() == Bearing::Here {
            return k as f32 * DT;
        }
        she.step(DT, false, laden);
    }
    panic!("she never comes: {:?}", she.now());
}

#[test]
fn she_comes_from_wherever_she_is_and_goes_back_to_her_round() {
    let (mut soonest, mut latest) = (f32::INFINITY, 0.0_f32);
    for k in 0..24 {
        let mut she = after(LAP * k as f32 / 24.0);
        assert_eq!(she.bearing(), Bearing::Away);
        let took = call(&mut she, true);
        (soonest, latest) = (soonest.min(took), latest.max(took));
        let here = she.seat().position;
        assert!(
            (here.x + 8.6).abs() < 0.3 && (here.z - 2.5).abs() < 0.3,
            "she lies at {here}"
        );
        // Long enough to come down from the other end of the hall, and still.
        let mut last = here;
        for k in 0..((WAITS - 1.0) / DT) as usize {
            she.step(DT, false, true);
            let now = she.seat().position;
            let (speed, time) = ((now - last).length() / DT, k as f32 * DT);
            // What hangs under her swings itself out first.
            let still = if time < 3.0 { 0.40 } else { 0.16 };
            assert!(speed < still, "she moves at {speed} m/s, {time} s after");
            last = now;
        }
        assert_eq!(she.bearing(), Bearing::Here);
        run(&mut she, 2.0, true);
        assert_eq!(she.bearing(), Bearing::Leaving);
        run(&mut she, 30.0, true);
        assert_eq!(she.bearing(), Bearing::Away);
        let now = she.now();
        assert!(now.aside < 0.03 && now.calm < 0.01 && (now.haste - 1.0).abs() < 0.01);
    }
    println!("she takes {soonest} to {latest} s");
    assert!(soonest > 6.0 && latest < 32.0, "{soonest} to {latest} s");
}

#[test]
fn she_goes_soon_after_the_length_was_lifted_off_and_comes_again_without_it() {
    let mut she = after(3.0);
    call(&mut she, true);
    run(&mut she, 4.0, true);
    run(&mut she, 5.0, false);
    assert_eq!(she.bearing(), Bearing::Here, "she is not in a hurry");
    run(&mut she, 4.0, false);
    assert_eq!(she.bearing(), Bearing::Leaving);
    call(&mut she, false);
    run(&mut she, 15.0, false);
    assert_eq!(she.bearing(), Bearing::Here);
    // Called while she lies there she stays a whole while longer.
    she.step(DT, true, false);
    run(&mut she, 15.0, false);
    assert_eq!(she.bearing(), Bearing::Here);
    run(&mut she, 10.0, false);
    assert_eq!(she.bearing(), Bearing::Leaving);
}

/// However often and whenever somebody calls, she ends up beside the deck, and afterwards on her
/// round.
#[test]
fn calling_her_time_and_again_never_gets_her_stuck() {
    for every in [0.7_f32, 3.1, 11.0, 23.0, 41.0] {
        let mut she = after(1.0);
        let (mut until, mut here) = (0.0, 0.0);
        for _ in 0..(400.0 / DT) as usize {
            until -= DT;
            let called = until <= 0.0;
            if called {
                until = every;
            }
            she.step(DT, called, true);
            here += DT * f32::from(u8::from(she.bearing() == Bearing::Here));
        }
        assert!(here > 150.0, "every {every} s: {here} s beside the deck");
        run(&mut she, WAITS + 80.0, true);
        assert_eq!(she.bearing(), Bearing::Away, "called every {every} s");
    }
}

/// A picture moves her on only by what the game has not, so that she swims at one speed whether
/// somebody is in the hall or looks in from the slide.
#[test]
fn she_keeps_the_same_time_in_pictures_and_in_play() {
    let (mut played, mut seen) = (Swimmer::default(), Swimmer::default());
    for k in 1..=600 {
        played.step(DT, false, true);
        let time = k as f32 * DT;
        played.drawn(time, 0.0);
        seen.drawn(time, 0.0);
    }
    let gap = (played.now().lap - seen.now().lap).abs();
    assert!(gap < 1e-3, "{gap} of a lap apart");
    // The same step by step, twice: nothing in it is left to chance.
    let (mut a, mut b) = (after(5.0), after(5.0));
    call(&mut a, true);
    call(&mut b, true);
    assert_eq!(a.seat(), b.seat());
    a.reset();
    assert_eq!(a.now().lap, Swimmer::default().now().lap);
    assert_eq!(a.bearing(), Bearing::Away);
}

#[test]
fn she_never_jumps() {
    // Round, called, lying, off again and called in the middle of that.
    let mut she = Swimmer::default();
    let mut last = swim::pose(&she.now(), 0.0);
    let (mut beats, mut before) = (0, 0.0_f32);
    for k in 0..(190.0 / DT) as usize {
        let time = k as f32 * DT;
        let called = [40.0, 150.0].iter().any(|t| (time - t).abs() < DT * 0.5);
        she.step(DT, called, time < 62.0);
        let pose = swim::pose(&she.now(), 0.0);
        let speed = (pose.frame(0.4).position - last.frame(0.4).position).length() / DT;
        if time < 39.0 {
            assert!((0.8..1.9).contains(&speed), "{speed} m/s at {time} s");
        }
        for (bone, (a, b)) in pose.bones.iter().zip(&last.bones).enumerate() {
            let (fast, round) = (
                (a.position - b.position).length() / DT,
                a.rotation.angle_between(b.rotation) / DT,
            );
            assert!(fast < 6.0, "bone {bone} goes {fast} m/s at {time} s");
            // Nothing about her is quick but a blink.
            let quick = if bone < swim::LIDS { 4.5 } else { 26.0 };
            assert!(
                round < quick,
                "bone {bone} snaps round at {round} rad/s, {time} s"
            );
        }
        let now = pose.frame(0.96).position.y - pose.frame(0.4).position.y;
        beats += usize::from(before <= 0.0 && now > 0.0);
        before = now;
        last = pose;
    }
    assert!(beats > 12, "the tail beats {beats} times");
}

/// Points of her skin, her fins and her pallet with the bones they follow.
fn points() -> Vec<(Vec3, [u16; 4], [f32; 4])> {
    let mut points = Vec::new();
    for part in [beast::hide(), beast::limbs()] {
        let Some(mesh) = part.mesh else { continue };
        for (k, v) in mesh.vertices.iter().enumerate().step_by(61) {
            points.push((Vec3::from(v.pos), part.bones[k], part.weights[k]));
        }
    }
    let bound = ([PALLET as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]);
    for v in wrap::pallet().vertices.iter().step_by(7) {
        points.push((Vec3::from(v.pos), bound.0, bound.1));
    }
    points
}

#[test]
fn the_whale_touches_nothing_wherever_she_goes() {
    let (_turn, zone) = hall();
    let points = points();
    let high = zone.colliders.iter().filter(|c| match c {
        Collider::Box {
            center,
            half_extents,
            ..
        } => center.y + half_extents.max_element() > 2.0,
        Collider::Mesh { position, .. } => position.y > 0.5,
    });
    // What sticks out of the walls out of reach and so has no collider: the hooter, the chair and
    // the steps by the pool. The string of lamps. And wherever somebody's head may be on the deck,
    // who jumps, and on the stairs.
    let air = [
        Collider::aabb(Vec3::new(-0.6, 2.8, -WALL_Z), Vec3::new(1.85, 5.0, -11.0)),
        Collider::aabb(Vec3::new(14.1, 3.6, 4.2), Vec3::new(WALL_X, 6.3, 7.8)),
        Collider::aabb(Vec3::new(-10.46, 4.7, -11.8), Vec3::new(-10.31, 5.42, 5.45)),
        Collider::aabb(
            Vec3::new(-WALL_X, deck::TOP, -WALL_Z),
            Vec3::new(deck::EDGE - 0.36, deck::TOP + 2.45, 5.64),
        ),
        Collider::aabb(Vec3::new(-WALL_X, 0.0, 5.6), Vec3::new(-13.8, 5.5, 10.7)),
    ];
    let solids: Vec<&Collider> = high.chain(&air).collect();
    let (mut lowest, mut nearest) = ((f32::INFINITY, 0), (f32::INFINITY, String::new()));
    let mut wrong = BTreeMap::new();
    let mut check = |she: &Swimmer, greet: f32, what: &str| {
        let now = she.now();
        let pose = swim::pose(&now, greet);
        for (p, bones, weights) in &points {
            let at = pose.carry(*p, *bones, *weights);
            if at.y < lowest.0 {
                lowest = (at.y, bones[0]);
            }
            let gap = (WALL_X - at.x.abs()).min(WALL_Z - at.z.abs());
            if gap < nearest.0 {
                let bone = bones[0];
                nearest = (gap, format!("{at}, bone {bone}, {what}, {now:?}"));
            }
            let roof = (at.y > roof::soffit(at.x) - 0.1).then(|| "a beam".to_owned());
            let hit = solids.iter().position(|solid| touches(solid, at, 0.10));
            for solid in roof.into_iter().chain(hit.map(|k| format!("solid {k}"))) {
                let entry = wrong.entry((solid, bones[0])).or_insert((0, String::new()));
                entry.0 += 1;
                if entry.1.is_empty() {
                    entry.1 = format!("{what}: {at}, lap {:.3}, calm {:.2}", now.lap, now.calm);
                }
            }
        }
    };
    let mut she = Swimmer::default();
    for _ in 0..(LAP / 0.15) as usize {
        run(&mut she, 0.15, true);
        for greet in [0.0, 0.5] {
            check(&she, greet, "on her round");
        }
    }
    for called in [2.0, 6.0, 14.0, 27.0] {
        let mut she = after(called);
        she.step(DT, true, true);
        let mut time = 0.0;
        while she.bearing() != Bearing::Away {
            run(&mut she, 0.2, time < 60.0);
            time += 0.2;
            let answers = if time < 7.0 { time / 7.0 } else { 0.0 };
            check(&she, answers, "called");
        }
    }
    println!(
        "lowest {} at bone {}, nearest to a wall {} at {}",
        lowest.0, lowest.1, nearest.0, nearest.1
    );
    let solid = |k: usize| format!("solid {k}: {:?}", solids[k]);
    let list: Vec<String> = (wrong.iter())
        .map(|((what, bone), (times, first))| format!("{what} by bone {bone}, {times}: {first}"))
        .collect();
    let named: Vec<String> = (0..solids.len())
        .filter(|k| wrong.keys().any(|(what, _)| *what == format!("solid {k}")))
        .map(solid)
        .collect();
    assert!(wrong.is_empty(), "{list:#?}\n{named:#?}");
    // Over the head of anybody who stands on the floor, and clear of the piers on the walls.
    assert!(lowest.0 > 2.35, "{lowest:?}");
    assert!(nearest.0 > 0.35, "{nearest:?}");
}

const CELL: f32 = 0.07;

fn cell(at: Vec3) -> [i32; 3] {
    (at / CELL).floor().to_array().map(|v| v as i32)
}

/// What is drawn in the hall higher than she ever comes down, as cells of seven centimetres with one
/// more round each, and whose they are. Not her own things, the rail that she hung from, and the
/// balls, which give way.
fn drawn(zone: &Zone) -> HashMap<[i32; 3], String> {
    let scene = &zone.scene;
    let mut full = HashMap::new();
    for mesh in scene.meshes() {
        let called = name(zone, mesh.node);
        let hers = [
            "ball",
            "whale-",
            "then-whale",
            "then-rail-above",
            "length-",
            "then-weight",
        ];
        if hers.iter().any(|h| called.starts_with(h)) || !scene.graph().world_visible(mesh.node) {
            continue;
        }
        let Geometry::Custom(data) = &mesh.geometry else {
            continue;
        };
        let world = scene.world_matrix(mesh.node);
        for three in data.indices.as_chunks::<3>().0 {
            let [a, b, c] = [0, 1, 2].map(|k| {
                let v = &data.vertices[three[k] as usize];
                world.transform_point3(Vec3::from(v.pos))
            });
            if a.max(b).max(c).y < 2.3 {
                continue;
            }
            let steps =
                (a.distance(b).max(b.distance(c)).max(c.distance(a)) / 0.065).ceil() as usize;
            for i in 0..=steps {
                for j in 0..=steps - i {
                    let (u, v) = (i as f32 / steps as f32, j as f32 / steps as f32);
                    let [x, y, z] = cell(a + (b - a) * u + (c - a) * v);
                    for k in 0..27 {
                        let near = [x + k % 3 - 1, y + k / 3 % 3 - 1, z + k / 9 - 1];
                        full.entry(near).or_insert_with(|| called.to_owned());
                    }
                }
            }
        }
    }
    full
}

#[test]
fn she_comes_near_nothing_that_is_to_be_seen() {
    let (_turn, mut zone) = hall();
    let points = points();
    let mut full = drawn(&zone);
    show_then(&mut zone);
    full.extend(drawn(&zone));
    let mut wrong = BTreeMap::new();
    let mut check = |she: &Swimmer| {
        let now = she.now();
        let pose = swim::pose(&now, 0.0);
        for (p, bones, weights) in &points {
            let at = pose.carry(*p, *bones, *weights);
            if let Some(what) = full.get(&cell(at)) {
                let (times, _) = (wrong.entry((what.clone(), bones[0])))
                    .or_insert_with(|| (0, format!("{at}, lap {:.3}", now.lap)));
                *times += 1;
            }
        }
    };
    let mut she = Swimmer::default();
    for _ in 0..(LAP / 0.2) as usize {
        run(&mut she, 0.2, true);
        check(&she);
    }
    for called in [2.0, 14.0] {
        let mut she = after(called);
        she.step(DT, true, true);
        while she.bearing() != Bearing::Away {
            run(&mut she, 0.2, true);
            check(&she);
        }
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn she_looks_at_whoever_is_on_the_deck() {
    let mut she = after(2.0);
    call(&mut she, true);
    let mut pose = swim::pose(&she.now(), 0.0);
    // Where one stands to take the length off.
    let seen = Vec3::new(deck::EDGE - 0.45, deck::TOP + 1.62, 2.6);
    let gaze = |pose: &swim::Pose| {
        let eye = pose.bones[EYES];
        let out = eye.rotation * super::super::body::eye(1.0).1;
        let to = seen - eye.position;
        (out.angle_between(to), to.length())
    };
    let (before, far) = gaze(&pose);
    pose.look(seen, 1.0);
    let (after, _) = gaze(&pose);
    println!("her eye is {far} m off, {before} rad round, then {after}");
    assert!((1.8..4.6).contains(&far), "{far} m off");
    assert!(after < 0.90 && after < before, "{before}, then {after}");
    // At the end of the rail one stands before her eye.
    let seen = Vec3::new(deck::EDGE - 0.9, deck::TOP + 1.62, 5.0);
    let mut pose = swim::pose(&she.now(), 0.0);
    pose.look(seen, 1.0);
    let eye = pose.bones[EYES];
    let off = (eye.rotation * super::super::body::eye(1.0).1).angle_between(seen - eye.position);
    assert!(off < 0.5, "{off} rad off at the end of the rail");
}

#[test]
fn the_balls_stay_in_the_hall_and_the_whale_moves_them() {
    let mut she = Swimmer::default();
    let start = Vec3::new(2.4, 5.2, -5.6);
    let mut ball = Ball::at_rest(start);
    let mut fastest = 0.0_f32;
    let mut before = rounds(&swim::pose(&she.now(), 0.0));
    for k in 0..(LAP * 2.0 / DT) as usize {
        // Once round, and then down to the deck.
        she.step(DT, k == 60 * 30, true);
        let now = rounds(&swim::pose(&she.now(), 0.0));
        drift(&mut ball, DT, &before, &now);
        before = now;
        fastest = fastest.max(ball.speed.length());
        assert!(
            ball.at.x.abs() < WALL_X && ball.at.z.abs() < WALL_Z && ball.at.y > 0.3,
            "lost at {}",
            ball.at
        );
        assert!(
            ball.at.y < roof::soffit(ball.at.x),
            "in the roof at {}",
            ball.at
        );
    }
    assert!(fastest > 0.8, "the whale never touched it: {fastest}");
}

/// Her snout is closed: each edge of the first ring of her skin has a triangle on either side of it.
#[test]
fn one_cannot_look_into_her() {
    let Some(skin) = beast::hide().mesh else {
        panic!("she has none")
    };
    let first = skin.vertices[0].pos[2];
    let ring = skin.vertices.iter().take_while(|v| v.pos[2] == first);
    for i in 0..ring.count() as u16 - 1 {
        let edge = |tri: &&[u16; 3]| tri.contains(&i) && tri.contains(&(i + 1));
        let on_it = skin.indices.as_chunks::<3>().0.iter().filter(edge);
        assert_eq!(on_it.count(), 2, "open at {i}");
    }
}
