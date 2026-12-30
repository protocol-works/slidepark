//! Those who wait at Terminus are somebody: one walks into them and not through them, gets round them everywhere, and
//! finds the one with her hand up.

use std::collections::BTreeSet;

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use super::super::people::{PALMS, STANDS, roles};
use super::super::plan;
use super::Night;
use crate::player::{EYE_HEIGHT, RADIUS};
use crate::script::Step;
use crate::zones::TERMINUS;

/// Side of a cell of the ground, and the ground, in cells.
const CELL: f32 = 0.2;
const GROUND: ((i32, i32), (i32, i32)) = ((-135, -4), (-25, 100));

/// The middle of whoever stands in `cell`.
fn at((x, z): (i32, i32)) -> Vec3 {
    Vec3::new(x as f32 * CELL, 0.75, z as f32 * CELL)
}

fn passes(world: &PhysicsWorld, from: Vec3, to: Vec3) -> bool {
    world
        .sweep_sphere(from, RADIUS, to - from, from.distance(to), None)
        .is_none()
}

/// The cells one gets to from `start`.
fn reached(world: &PhysicsWorld, start: (i32, i32)) -> BTreeSet<(i32, i32)> {
    let mut seen = BTreeSet::from([start]);
    let mut next = vec![start];
    while let Some((x, z)) = next.pop() {
        for to in [(x + 1, z), (x - 1, z), (x, z + 1), (x, z - 1)] {
            let ((left, right), (back, front)) = GROUND;
            let on = (left..=right).contains(&to.0) && (back..=front).contains(&to.1);
            if on && !seen.contains(&to) && passes(world, at((x, z)), at(to)) {
                seen.insert(to);
                next.push(to);
            }
        }
    }
    seen
}

/// On every visit there is a way to wherever there is room to stand beside anybody.
#[test]
fn nobody_is_shut_in_by_those_who_wait() {
    for lit in 0..4_u8 {
        let mut night = Night::new(lit);
        night.walk([Step::Wait(20.0)]);
        let feet = night.feet() / CELL;
        let world = &night.0.world.zone(TERMINUS).expect("loaded").physics;
        let reached = reached(world, (feet.x.round() as i32, feet.z.round() as i32));
        assert!(
            reached.len() > 3000,
            "visit {lit}: only {} cells",
            reached.len()
        );
        for role in roles()
            .iter()
            .filter(|role| (role.from..=role.until).contains(&lit))
        {
            let there = (role.at + Vec3::Y * 0.75) + Vec3::Z * 0.01;
            assert!(
                !passes(world, there, there + Vec3::X * 0.02),
                "{:?} is air on visit {lit}",
                role.part
            );
            let (x, z) = (
                (role.at.x / CELL).round() as i32,
                (role.at.z / CELL).round() as i32,
            );
            for cell in (-6..=6).flat_map(|dx| (-6..=6).map(move |dz| (x + dx, z + dz))) {
                let free = passes(world, at(cell), at(cell) + Vec3::X * 0.02);
                let on = (at(cell) - plan::MIDDLE).with_y(0.0).length() < plan::BRINK - 0.6;
                assert!(
                    !free || !on || reached.contains(&cell),
                    "shut in at {} on visit {lit}",
                    at(cell)
                );
            }
        }
    }
}

/// Whoever walks straight at the girl is stopped by her, and gets away again.
#[test]
fn one_does_not_walk_through_the_girl() {
    let mut night = Night::new(3);
    night.walk([
        Step::Wait(20.0),
        Step::WalkTo(STANDS + Vec3::new(0.0, 0.0, -2.0)),
        Step::LookAt(STANDS + Vec3::Y * EYE_HEIGHT),
        Step::Stride(1.6),
    ]);
    let off = (night.feet() - STANDS).with_y(0.0).length();
    assert!((0.5..0.8).contains(&off), "{off}");
    // From there her hand is in reach.
    night.walk([Step::LookAt(PALMS[1]), Step::Wait(0.6)]);
    assert_eq!(night.0.hud().prompt.map(|p| p.verb), Some("Clap"));
    night.walk([Step::WalkTo(STANDS + Vec3::new(1.4, 0.0, -1.0))]);
}

/// The rope has its prompt from more than two metres off, past the conductor and with the reticle beside it, and whoever
/// pulls at it sees the pole come down without turning.
#[test]
fn the_rope_is_offered_from_afar_and_brings_the_pole_down_before_ones_eyes() {
    for from in [
        Vec3::new(-3.45, 0.0, 4.8),
        Vec3::new(-3.5, 0.0, 5.9),
        Vec3::new(-2.6, 0.0, 5.3),
        // Where the first who looked for it stood.
        Vec3::new(-4.23, 0.0, 4.36),
    ] {
        let mut night = Night::new(0);
        night.walk([
            Step::WalkTo(Vec3::new(-5.0, 0.0, 4.6)),
            Step::WalkTo(from),
            Step::LookAt(plan::KNOT - Vec3::Y * 0.3),
            Step::Wait(0.4),
        ]);
        let offered = night.0.hud().prompt.map(|p| (p.verb, p.object));
        assert_eq!(offered, Some(("Pull", "rope")), "from {from}");
        let player = night.0.player();
        let (eye, looks) = (player.eye(), player.look_dir());
        let falls = (plan::DOWN - eye)
            .normalize()
            .dot(looks)
            .acos()
            .to_degrees();
        assert!(
            falls < 28.0,
            "it comes down {falls} degrees beside what one looks at"
        );
    }
}
