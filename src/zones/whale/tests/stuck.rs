//! Nothing a player does with a length of pipe leaves the run unfinished: wherever one is thrown it
//! can be fetched, or it is back where it started.

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::super::puzzle::LENGTHS;
use super::super::shell::{BED, river};
use super::super::{WALL_X, WALL_Z, deck, toys};
use super::hall;
use crate::interact::Gameplay;
use crate::interact::bearer::Bearing;
use crate::interact::runtime::{Place, ZoneRuntime};
use crate::interact::spec::Pose3;
use crate::player::{EYE_HEIGHT, HEIGHT, RADIUS, collision_world};

const DT: f32 = 1.0 / 60.0;
/// As [`crate::interact`] has them: how far a hand reaches, and how fast a thing leaves it.
const REACH: f32 = 2.2;
const THROW: f32 = 5.5;
const FASTEST: f32 = 7.5;

/// How high one stands at `(x, z)`, if there is room for somebody.
fn stands(world: &PhysicsWorld, from: f32, x: f32, z: f32) -> Option<f32> {
    let top = Vec3::new(x, from, z);
    let hit = world.sweep_sphere(top, RADIUS, Vec3::NEG_Y, from + 1.0, None)?;
    if hit.normal.y < 0.69 {
        return None;
    }
    let feet = from - hit.distance - RADIUS;
    let head = Vec3::new(x, feet + RADIUS + 0.03, z);
    let room = HEIGHT - 2.0 * RADIUS;
    (world.sweep_sphere(head, RADIUS - 0.02, Vec3::Y, room, None))
        .is_none()
        .then_some(feet)
}

/// Whether somebody who can get there can take hold of a length that lies at `at`.
fn fetched(world: &PhysicsWorld, at: Vec3, radius: f32) -> bool {
    (0..6).any(|ring| {
        let off = 0.35 * ring as f32 + 0.1;
        (0..24).any(|k| {
            let (s, c) = (k as f32 / 24.0 * std::f32::consts::TAU).sin_cos();
            let (x, z) = (at.x + off * c, at.z + off * s);
            // From just over it, and from over whatever else stands there.
            [at.y + 0.6, at.y + 1.6].into_iter().any(|from| {
                let Some(feet) = stands(world, from, x, z) else {
                    return false;
                };
                // On the deck, in the river, or on what one can climb from the floor.
                let gets_there = feet < 0.85 || (x < deck::EDGE && (feet - deck::TOP).abs() < 0.5);
                let eye = Vec3::new(x, feet + EYE_HEIGHT, z);
                let to = at - eye;
                let clear = to.length() - radius - 0.05;
                let seen = clear <= 0.0 || world.raycast(&Ray::new(eye, to), clear, None).is_none();
                gets_there && to.length() - radius <= REACH && seen
            })
        })
    })
}

/// Throws item `index` from `from` along `way` and waits until it lies still.
fn throw(runtime: &mut ZoneRuntime, gameplay: &Gameplay, index: usize, from: Vec3, way: Vec3) {
    let turn = Quat::from_rotation_arc(Vec3::X, way.with_y(way.y * 0.3).normalize_or(Vec3::X));
    runtime.release(
        gameplay,
        index,
        Pose3::new(from, turn),
        (way * (THROW + 2.0) + Vec3::Y * 1.3).clamp_length_max(FASTEST),
        way.cross(Vec3::Y).normalize_or(Vec3::X) * -2.5,
    );
    for _ in 0..60 * 25 {
        runtime.step(DT, gameplay, None);
        match runtime.items[index].place {
            Place::Loose(id) if !runtime.props().body(id).is_some_and(|b| b.sleeping) => {}
            _ => break,
        }
    }
    // Once more, for what has just come to rest where nothing can be fetched from.
    runtime.step(DT, gameplay, None);
}

#[test]
fn a_length_thrown_anywhere_is_in_reach_or_at_home_again() {
    let (_turn, zone) = hall();
    let gameplay = &zone.gameplay;
    let mut walkers = collision_world(&zone.colliders);
    let mut runtime = ZoneRuntime::new(gameplay, &mut walkers);
    // From the floor, the bed of the river, the deck and the top of the stairs.
    let stands = [
        Vec3::new(-2.4, 0.0, 7.0),
        Vec3::new(4.6, 0.0, 5.8),
        Vec3::new(12.4, 0.0, 8.8),
        Vec3::new(8.0, 0.0, -8.6),
        Vec3::new(-1.0, 0.0, -9.0),
        Vec3::new(-6.4, 0.0, -8.6),
        Vec3::new(2.0, BED, river(2.0).0),
        Vec3::new(-10.9, deck::TOP, 2.5),
        Vec3::new(-11.0, deck::TOP, -8.0),
        Vec3::new(-12.6, deck::TOP, 4.6),
    ];
    let (mut wrong, mut home, mut count) = (Vec::new(), 0, 0);
    for (k, feet) in stands.into_iter().enumerate() {
        for j in 0..10 {
            let yaw = (j as f32 + 0.1 * k as f32) / 10.0 * std::f32::consts::TAU;
            let pitch = [0.75_f32, 0.15, -0.5, 1.1][(j + k) % 4];
            let way = Vec3::new(
                yaw.cos() * pitch.cos(),
                pitch.sin(),
                yaw.sin() * pitch.cos(),
            );
            let from = feet + Vec3::Y * 1.35 + way * 0.45;
            if from.x.abs() > WALL_X - 0.6 || from.z.abs() > WALL_Z - 0.6 {
                continue;
            }
            let index = (j + k) % LENGTHS.len();
            let item = &gameplay.items[index];
            if runtime.pick_up(index).is_none() {
                panic!("length {index} is in nobody's reach");
            }
            throw(&mut runtime, gameplay, index, from, way);
            count += 1;
            let state = &runtime.items[index];
            let rides = matches!(state.place, Place::Riding);
            let at = state.pose.position;
            let there = rides || (at - item.home.position).length() < 0.3;
            home += u32::from(there);
            if !there && !fetched(&walkers, at, item.half.length() * 0.9) {
                wrong.push(format!(
                    "length {index} thrown from {feet} along {way} lies at {at}"
                ));
            }
        }
    }
    println!("{count} thrown, {home} of them back at home");
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn the_length_on_the_whale_goes_back_on_her_when_it_is_lost() {
    let (_turn, zone) = hall();
    let gameplay = &zone.gameplay;
    let mut walkers = collision_world(&zone.colliders);
    let mut runtime = ZoneRuntime::new(gameplay, &mut walkers);
    let carrier = &gameplay.bearers[0];
    let eye = Vec3::new(deck::EDGE - 0.46, deck::TOP + EYE_HEIGHT, 2.5);
    let run = |runtime: &mut ZoneRuntime, seconds: f32| {
        for _ in 0..(seconds / DT) as usize {
            runtime.step(DT, gameplay, None);
        }
    };
    assert!(runtime.withheld(gameplay, carrier.item, eye).is_some());
    for trigger in toys::CALLS {
        // Both ways of calling her bring her, the second time as well as the first.
        runtime.fire(gameplay, trigger);
        for _ in 0..60 * 40 {
            if carrier.by.borrow().bearing() == Bearing::Here {
                break;
            }
            runtime.step(DT, gameplay, None);
        }
        assert_eq!(
            runtime.withheld(gameplay, carrier.item, eye),
            None,
            "{trigger:?}"
        );
        let on_her = runtime.items[carrier.item].pose.position;
        assert!(
            eye.distance(on_her) < REACH + 0.5,
            "{on_her} is too far to reach"
        );
        runtime.pick_up(carrier.item);
        run(&mut runtime, 1.0);
        // Thrown on to a tie beam, where nobody gets it down from.
        let ledge = Pose3::new(Vec3::new(3.4, 6.8, 0.0), Quat::IDENTITY);
        runtime.release(gameplay, carrier.item, ledge, Vec3::ZERO, Vec3::ZERO);
        run(&mut runtime, 20.0);
        let at = runtime.items[carrier.item].pose.position;
        assert!(at.y < 1.0 || matches!(runtime.items[carrier.item].place, Place::Riding));
        runtime.tidy(gameplay);
        assert!(matches!(runtime.items[carrier.item].place, Place::Riding));
        run(&mut runtime, 90.0);
        assert_eq!(carrier.by.borrow().bearing(), Bearing::Away);
    }
}
