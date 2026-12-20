//! How loose things behave on the long pool while it runs out.

use super::*;
use crate::interact::runtime::Place;

/// Whatever the player throws in goes round with the rest, stays in the pool, and lies on the
/// tiles in the end.
#[test]
fn what_is_thrown_in_goes_round_with_the_rest() {
    const DT: f32 = 1.0 / 60.0;
    let zone = baths();
    let game = &zone.gameplay;
    let mut walkers = crate::player::collision_world(&zone.colliders);
    let mut now = crate::interact::runtime::ZoneRuntime::new(game, &mut walkers);
    let thrown: Vec<usize> = (game.items.iter().enumerate())
        .filter(|(_, item)| item.nature.density < 1.0 && item.name != "bottle")
        .map(|(index, _)| index)
        .take(6)
        .collect();
    for (k, index) in thrown.iter().enumerate() {
        now.pick_up(*index).expect("it is loose");
        let at = Vec3::new(1.9 - 0.75 * k as f32, 0.4, -5.2 - 0.6 * (k % 3) as f32);
        now.release(
            game,
            *index,
            Pose3::new(at, Quat::IDENTITY),
            Vec3::ZERO,
            Vec3::ZERO,
        );
    }
    for _ in 0..120 {
        now.step(DT, game, None);
    }
    now.fire(game, Trigger::Step(puzzle::OPENED));
    let angle = |p: Vec3| (p.z - DRAIN.z).atan2(p.x - DRAIN.x);
    let mut turned = vec![0.0_f32; thrown.len()];
    let mut fastest = 0.0_f32;
    for _ in 0..(whirl::SECONDS / DT) as usize + 300 {
        let were: Vec<Vec3> = (thrown.iter().map(|k| now.items[*k].pose.position)).collect();
        now.step(DT, game, None);
        for ((index, was), turned) in thrown.iter().zip(were).zip(&mut turned) {
            let at = now.items[*index].pose.position;
            let d = angle(at) - angle(was);
            *turned += d.sin().atan2(d.cos());
            fastest = fastest.max(at.distance(was) / DT);
            assert!(
                at.x.abs() < POOL_X && at.z > POOL_Z.0 && at.y > POOL_Y.1 - 0.3,
                "{} left the pool at {at}",
                game.items[*index].name
            );
        }
    }
    for (index, turned) in thrown.iter().zip(&turned) {
        let (item, at) = (&game.items[*index], now.items[*index].pose.position);
        let rounds = turned.abs() / std::f32::consts::TAU;
        println!("{}: {rounds:.1} times round, ends at {at:.2}", item.name);
        assert!(rounds > 2.0, "{} goes round {rounds:.1} times", item.name);
    }
    println!("at most {fastest:.1} metres per second");
    assert!(fastest < 6.0, "something was flung about");
    // A ball may roll along the foot of the wall for half of this before it lies in the corner.
    for _ in 0..2400 {
        now.step(DT, game, None);
    }
    let restless: Vec<&str> = (now.items.iter().zip(&game.items))
        .filter(|(state, _)| match state.place {
            Place::Loose(body) => now.props().body(body).is_some_and(|b| !b.sleeping),
            _ => false,
        })
        .map(|(state, item)| {
            println!("{} at {:.3}", item.name, state.pose.position);
            item.name
        })
        .collect();
    assert!(restless.is_empty(), "never at rest: {restless:?}");
}

/// A ring wider than the funnel does not fall down it, and is carried round.
#[test]
fn a_lifebuoy_thrown_over_the_drain_floats_round_it() {
    const DT: f32 = 1.0 / 60.0;
    let zone = baths();
    let game = &zone.gameplay;
    let mut walkers = crate::player::collision_world(&zone.colliders);
    let mut now = crate::interact::runtime::ZoneRuntime::new(game, &mut walkers);
    let buoy = loose::BUOY;
    assert_eq!(game.items[buoy].name, "lifebuoy");
    now.pick_up(buoy).expect("it is loose");
    now.fire(game, Trigger::Step(puzzle::OPENED));
    let over = DRAIN.with_y(0.2) + Vec3::new(0.15, 0.0, 0.1);
    for tick in 0..(16.0 / DT) as usize {
        if tick == (9.0 / DT) as usize {
            let there = Pose3::new(over, Quat::IDENTITY);
            now.release(game, buoy, there, Vec3::NEG_Y * 2.0, Vec3::ZERO);
        }
        now.step(DT, game, None);
        let (t, at) = (tick as f32 * DT, now.items[buoy].pose.position);
        let off = (at - DRAIN).with_y(0.0).length();
        let water = whirl::height(off.hypot(game.items[buoy].half.x), t);
        if t > 9.0 && tick % 30 == 0 {
            println!("{t:.1} s: {off:.2} from the drain, {:.2} up", at.y - water);
        }
        assert!(
            t < 12.0 || at.y > water - 0.12,
            "it has gone down the drain"
        );
        // It lies on the slope of the whirl, the lower side towards the drain.
        let up = now.items[buoy].pose.rotation * Vec3::Y;
        let inwards = (DRAIN - at).with_y(0.0).normalize_or_zero();
        let leans = up.dot(inwards) * up.y.signum();
        if t > 13.0 && t < 15.5 && off < 1.5 {
            assert!(
                (0.03..0.6).contains(&leans),
                "it leans {leans:.2} at {off:.2} m"
            );
        }
        assert!(
            t < 14.0 || (0.35..1.8).contains(&off),
            "{off:.2} from the drain"
        );
    }
}

/// A ball that is knocked across the throat of the whirl skips over it: it does not dive there and
/// shoot up out of the water behind it.
#[test]
fn a_ball_knocked_across_the_drain_is_not_flung_up() {
    const DT: f32 = 1.0 / 60.0;
    let zone = baths();
    let game = &zone.gameplay;
    let mut walkers = crate::player::collision_world(&zone.colliders);
    for ball in [loose::POLO, loose::BALL] {
        let mut now = crate::interact::runtime::ZoneRuntime::new(game, &mut walkers);
        now.pick_up(ball).expect("it is loose");
        now.fire(game, Trigger::Step(puzzle::OPENED));
        let mut highest = 0.0_f32;
        for tick in 0..(11.0 / DT) as usize {
            let t = tick as f32 * DT;
            if tick == (8.0 / DT) as usize {
                let from = DRAIN + Vec3::Z * 0.68;
                let at = from.with_y(whirl::height(0.68, t));
                let pose = Pose3::new(at, Quat::IDENTITY);
                now.release(game, ball, pose, Vec3::new(0.0, 0.6, -2.7), Vec3::ZERO);
            }
            now.step(DT, game, None);
            if tick > (8.0 / DT) as usize {
                let at = now.items[ball].pose.position;
                let off = (at - DRAIN).with_y(0.0).length();
                highest = highest.max(at.y - whirl::height(off.max(0.4), t));
            }
        }
        println!(
            "{}: at most {highest:.2} over the water",
            game.items[ball].name
        );
        assert!(highest < 0.45, "{highest:.2}");
    }
}

/// A lifebuoy thrown in at the whirl from the edge goes under once. It comes up and stays on the
/// water: it does not leap out of it and dive again on the far side of the drain.
#[test]
fn a_lifebuoy_thrown_hard_comes_up_once() {
    const DT: f32 = 1.0 / 60.0;
    let zone = baths();
    let game = &zone.gameplay;
    let mut walkers = crate::player::collision_world(&zone.colliders);
    let buoy = loose::BUOY;
    let wide = game.items[buoy].half.x;
    let mut now = crate::interact::runtime::ZoneRuntime::new(game, &mut walkers);
    now.pick_up(buoy).expect("it is loose");
    now.fire(game, Trigger::Step(puzzle::OPENED));
    let (mut lowest, mut highest) = (0.0_f32, 0.0_f32);
    for tick in 0..(13.0 / DT) as usize {
        let t = tick as f32 * DT;
        if tick == (10.0 / DT) as usize {
            let from = DRAIN + Vec3::Z * 1.74;
            let pose = Pose3::new(from.with_y(whirl::height(1.74, t)), Quat::IDENTITY);
            now.release(game, buoy, pose, Vec3::new(0.0, -4.0, -3.3), Vec3::ZERO);
        }
        now.step(DT, game, None);
        if t > 10.8 {
            let at = now.items[buoy].pose.position;
            let off = (at - DRAIN).with_y(0.0).length();
            let over = at.y - whirl::height(off.hypot(wide), t);
            (lowest, highest) = (lowest.min(over), highest.max(over));
        }
    }
    println!("between {lowest:.2} and {highest:.2} over the water");
    assert!(
        lowest > -0.12 && highest < 0.25,
        "{lowest:.2} to {highest:.2}"
    );
}
