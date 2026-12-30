use relic::physics::PhysicsWorld;

use super::*;
use crate::interact::spec::{Code, Fixture, Toy};
use crate::player::{RADIUS, collision_world};
use crate::zone::Collider;

const DT: f32 = 1.0 / 120.0;

fn fixture(hold: f32, wheel: Option<Wheel>) -> Fixture {
    Fixture {
        name: "gate",
        verb: "Wind up",
        focus: Vec3::ZERO,
        radius: 0.3,
        step: 0,
        hold,
        wheel,
        parts: Vec::new(),
    }
}

fn knob(states: u8, start: u8, travel: f32) -> Toy {
    Toy {
        name: "valve",
        verb: "Turn",
        focus: Vec3::ZERO,
        radius: 0.2,
        parts: Vec::new(),
        states,
        start,
        wheel: Some(Wheel::pawled(travel, 0)),
    }
}

/// Goes round with the hand `turns` times in `seconds`, and returns whether the work got done.
fn wind(rt: &mut ZoneRuntime, gameplay: &Gameplay, what: Handle, turns: f32, seconds: f32) -> bool {
    let mut rim = match what {
        Handle::Fixture(_) => Rim::on_wheel(),
        Handle::Toy(_) => Rim::on_dial(),
    };
    let round = std::f32::consts::TAU * turns / seconds;
    // Off from the top: to the right if it is clockwise, else to the left.
    let first = Vec2::new(0.12 * -round * DT, 0.0);
    (0..(seconds / DT) as usize).any(|k| {
        let way = Vec2::from_angle(round * k as f32 * DT).rotate(first);
        rt.work(DT, gameplay, what, &mut rim, way).done
    })
}

#[test]
fn a_gate_stays_where_it_was_wound_to_and_is_done_at_the_end() {
    let gate = fixture(9.0, Some(Wheel::pawled(-4.0 * std::f32::consts::TAU, 8)));
    let gameplay = Gameplay {
        fixtures: vec![gate],
        ..Gameplay::default()
    };
    let mut rt = ZoneRuntime::new(&gameplay, &mut collision_world(&[]));
    let gate = Handle::Fixture(0);
    assert!(!wind(&mut rt, &gameplay, gate, -2.0, 2.0));
    let half = rt.worked(0);
    assert!((0.4..0.55).contains(&half), "half way: {half}");
    assert!(rt.heard.teeth >= 12, "{} teeth", rt.heard.teeth);
    // Let go: it drops onto its pawl and stays there.
    for _ in 0..1200 {
        rt.relax(DT, &gameplay, None);
    }
    let rests = rt.worked(0);
    assert!(rests <= half && half - rests < 1.0 / 32.0 + 1e-3);
    // The other way lowers it, down to its stop and no further.
    assert!(!wind(&mut rt, &gameplay, gate, 3.0, 3.0));
    assert!(rt.worked(0) < 0.02, "{}", rt.worked(0));
    assert!(wind(&mut rt, &gameplay, gate, -5.0, 5.0));
    assert_eq!(rt.worked(0), 1.0);
}

#[test]
fn what_is_only_held_down_springs_back_when_it_is_let_go() {
    let gameplay = Gameplay {
        fixtures: vec![fixture(1.0, None)],
        ..Gameplay::default()
    };
    let mut rt = ZoneRuntime::new(&gameplay, &mut collision_world(&[]));
    let mut rim = Rim::on_wheel();
    for _ in 0..60 {
        let worked = rt.work(DT, &gameplay, Handle::Fixture(0), &mut rim, Vec2::ZERO);
        assert!(!worked.done);
    }
    assert!((rt.worked(0) - 0.5).abs() < 1e-3);
    for _ in 0..60 {
        rt.relax(DT, &gameplay, None);
    }
    assert_eq!(rt.worked(0), 0.0);
}

#[test]
fn a_valve_goes_through_its_states_with_the_hand_and_settles_in_the_nearest() {
    let travel = -std::f32::consts::FRAC_PI_2;
    let gameplay = Gameplay {
        toys: vec![knob(5, 1, travel)],
        codes: vec![Code {
            dials: vec![(0, 3)],
            step: 0,
        }],
        ..Gameplay::default()
    };
    let mut rt = ZoneRuntime::new(&gameplay, &mut collision_world(&[]));
    let valve = Handle::Toy(0);
    // Half a turn clockwise is two states up, half a turn back two down.
    wind(&mut rt, &gameplay, valve, -0.45, 1.0);
    rt.settle(&gameplay, 0, 0.0);
    assert_eq!(rt.toys[0].state, 3);
    assert_eq!(rt.heard.uses, 2, "each state on the way is heard");
    assert_eq!(rt.cracked(&gameplay, |_| false), Some(0));
    wind(&mut rt, &gameplay, valve, 0.45, 1.0);
    rt.settle(&gameplay, 0, 0.0);
    assert_eq!(rt.toys[0].state, 1);
    // Below the lowest comes the highest: the dial goes round.
    let mut rt = ZoneRuntime::new(&gameplay, &mut collision_world(&[]));
    rt.turn(&gameplay, 0, -2.0);
    assert_eq!(rt.toys[0].state, 4);
}

#[test]
fn a_wheel_that_runs_free_goes_on_for_a_moment_and_stays_where_it_is() {
    let gameplay = Gameplay {
        toys: vec![Toy {
            wheel: Some(Wheel::pawled(-std::f32::consts::TAU, 8)),
            ..knob(1, 0, 1.0)
        }],
        ..Gameplay::default()
    };
    let mut rt = ZoneRuntime::new(&gameplay, &mut collision_world(&[]));
    let wheel = Handle::Toy(0);
    let mut rim = Rim::on_flywheel();
    let mut wind = |rt: &mut ZoneRuntime, drag: f32, ticks: usize| {
        for _ in 0..ticks {
            rt.work(DT, &gameplay, wheel, &mut rim, Vec2::new(drag, 0.0));
        }
        rim.speed()
    };
    assert_eq!(wind(&mut rt, 0.0, 120), 0.0);
    let speed = wind(&mut rt, 0.004, 12);
    let held = rt.toys[0].turns();
    assert!(
        held > 0.0 && speed < 0.0,
        "to the right is clockwise: {held}"
    );
    rt.settle(&gameplay, 0, speed);
    for _ in 0..120 {
        rt.step(DT, &gameplay, None);
    }
    let rests = rt.toys[0].turns();
    let on = -speed / std::f32::consts::TAU * 0.3;
    assert!(
        (rests - held - on).abs() < 0.02 * on.max(1.0),
        "{held} {rests}"
    );
    rt.step(DT, &gameplay, None);
    assert_eq!(rt.toys[0].turns(), rests);
    // Nothing happens to it by a press, and a hand stops it at once.
    rt.play(&gameplay, 0);
    assert_eq!(rt.toys[0].turns(), rests);
    rt.settle(&gameplay, 0, speed);
    rt.step(DT, &gameplay, None);
    rt.turn(&gameplay, 0, 0.0);
    let caught = rt.toys[0].turns();
    rt.step(DT, &gameplay, None);
    assert_eq!(rt.toys[0].turns(), caught);
}

/// A wall across the room at `z = -2`, with a doorway in it that has been walled up since 1988.
fn walled_up() -> (Gameplay, PhysicsWorld) {
    let walkers = collision_world(&[Collider::floor(0.0, 0.0, 10.0, 10.0, 0.0)]);
    let gameplay = Gameplay {
        passages: vec![Collider::aabb(
            Vec3::new(-0.5, 0.0, -2.2),
            Vec3::new(0.5, 2.1, -2.0),
        )],
        ..Gameplay::default()
    };
    (gameplay, walkers)
}

#[test]
fn a_walled_up_door_is_open_only_through_the_goggles() {
    let (gameplay, mut walkers) = walled_up();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let before = Vec3::new(0.0, 0.0, 0.0);
    let blocked = |world: &PhysicsWorld| {
        let ray = Ray::new(Vec3::new(0.0, 1.0, 0.0), Vec3::NEG_Z);
        world.raycast(&ray, 5.0, None).is_some()
    };
    assert!(blocked(&walkers) && blocked(rt.props()));
    rt.pass(&gameplay, &mut walkers, true, before);
    assert!(!blocked(&walkers) && !blocked(rt.props()));
    rt.pass(&gameplay, &mut walkers, false, before);
    assert!(blocked(&walkers) && blocked(rt.props()));
    // Out of the world, nothing of it is left behind.
    rt.retire(&mut walkers);
    assert!(!blocked(&walkers));
}

#[test]
fn no_wall_comes_back_where_somebody_stands() {
    let (gameplay, mut walkers) = walled_up();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    // Right up against it is not in it, with one foot in the doorway is.
    let against = Vec3::new(0.0, 0.0, -2.0 + RADIUS + 0.002);
    let inside = Vec3::new(0.0, 0.0, -2.0 + RADIUS - 0.1);
    assert!(!rt.in_passage(against) && rt.in_passage(inside));
    rt.pass(&gameplay, &mut walkers, true, inside);
    rt.pass(&gameplay, &mut walkers, false, inside);
    let count = walkers.bodies().count();
    rt.pass(&gameplay, &mut walkers, false, Vec3::new(0.0, 0.0, -4.0));
    assert_eq!(walkers.bodies().count(), count + 1, "once they are through");
}
