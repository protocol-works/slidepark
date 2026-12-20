use super::super::spec::{Code, Effect, Item, Mark, Nature, Toy, Tread, Water};
use super::*;
use crate::player::collision_world;
use crate::zone::Collider;

const DT: f32 = 1.0 / 60.0;

fn crate_item(home: Vec3) -> Item {
    Item {
        name: "box",
        parts: Vec::new(),
        half: Vec3::new(0.15, 0.1, 0.2),
        home: Pose3::new(home, Quat::IDENTITY),
        mass: 2.0,
        hold: Quat::IDENTITY,
        nature: Nature::PLAIN,
    }
}

/// A floor at `y = 0` and a thin wall whose near face is at `z = -3`.
fn room(item: Item) -> (Gameplay, PhysicsWorld) {
    let walkers = collision_world(&[
        Collider::floor(0.0, 0.0, 30.0, 30.0, 0.0),
        Collider::aabb(Vec3::new(-10.0, 0.0, -3.2), Vec3::new(10.0, 4.0, -3.0)),
    ]);
    let gameplay = Gameplay {
        items: vec![item],
        ..Gameplay::default()
    };
    (gameplay, walkers)
}

#[test]
fn an_item_at_home_sleeps_until_it_is_touched() {
    let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    assert!(!rt.busy());
    for _ in 0..60 {
        rt.step(DT, &gameplay, None);
    }
    assert_eq!(rt.items[0].pose.position, Vec3::new(0.0, 0.1, 0.0));
}

#[test]
fn a_dropped_item_comes_to_rest_on_the_floor_and_sleeps() {
    let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let from = rt.pick_up(0).expect("it is loose");
    assert_eq!(from.position.y, 0.1);
    let tilted = Pose3::new(Vec3::new(1.0, 1.3, 1.0), Quat::from_rotation_z(0.5));
    rt.release(&gameplay, 0, tilted, Vec3::new(0.5, 0.0, -0.3), Vec3::ZERO);
    let mut rested_at = None;
    for tick in 0..600 {
        rt.step(DT, &gameplay, None);
        let y = rt.items[0].pose.position.y;
        assert!(y > 0.05, "sank into the floor: y = {y} at tick {tick}");
        if rested_at.is_none() && !rt.busy() {
            rested_at = Some(tick as f32 * DT);
        }
    }
    let rested = rested_at.expect("the item goes to sleep");
    assert!(rested < 6.0, "took {rested} s to rest");
    let y = rt.items[0].pose.position.y;
    assert!((0.09..0.22).contains(&y), "rests at y = {y}");
}

#[test]
fn a_thrown_item_does_not_tunnel_through_a_thin_wall() {
    let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(0);
    let pose = Pose3::new(Vec3::new(0.0, 1.4, -1.6), Quat::IDENTITY);
    rt.release(
        &gameplay,
        0,
        pose,
        Vec3::new(0.0, 1.0, -7.5),
        Vec3::new(3.0, 0.0, 0.0),
    );
    for tick in 0..400 {
        rt.step(DT, &gameplay, None);
        let p = rt.items[0].pose.position;
        assert!(p.z > -3.0, "through the wall at tick {tick}: z = {}", p.z);
        assert!(p.y > 0.0, "through the floor at tick {tick}: y = {}", p.y);
    }
}

#[test]
fn an_item_that_leaves_the_world_returns_home() {
    let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(0);
    // Let go beyond the edge of the floor.
    let pose = Pose3::new(Vec3::new(40.0, 1.0, 0.0), Quat::IDENTITY);
    rt.release(&gameplay, 0, pose, Vec3::ZERO, Vec3::ZERO);
    for _ in 0..300 {
        rt.step(DT, &gameplay, None);
    }
    assert_eq!(rt.items[0].pose.position, Vec3::new(0.0, 0.1, 0.0));
    assert!(!rt.busy());
}

#[test]
fn the_same_throw_replays_exactly() {
    let run = || {
        let (gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        rt.pick_up(0);
        let pose = Pose3::new(Vec3::new(0.3, 1.4, 0.0), Quat::from_rotation_x(0.3));
        rt.release(
            &gameplay,
            0,
            pose,
            Vec3::new(1.0, 2.0, -5.0),
            Vec3::new(1.0, 2.0, 0.5),
        );
        (0..300)
            .map(|_| {
                rt.step(DT, &gameplay, None);
                rt.items[0].pose
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(run(), run());
}

#[test]
fn the_gate_blocks_the_player_until_it_is_opened() {
    let (mut gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
    gameplay.gate = vec![Collider::cuboid(Vec3::new(0.0, 1.0, 2.0), Vec3::ONE)];
    gameplay.opens = 1.0;
    let before = walkers.body_count();
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    assert_eq!(walkers.body_count(), before + 1);
    assert!(!rt.opening());
    rt.unlock(&gameplay);
    for _ in 0..50 {
        rt.attend(DT, &gameplay, &mut walkers);
    }
    assert!(rt.opening(), "it takes its time");
    assert_eq!(walkers.body_count(), before + 1);
    for _ in 0..12 {
        rt.attend(DT, &gameplay, &mut walkers);
    }
    assert!(!rt.opening());
    assert_eq!(walkers.body_count(), before);
}

/// What the player needs must not end up behind a gate that only it can open.
#[test]
fn nothing_can_be_thrown_through_a_closed_gate() {
    let (mut gameplay, mut walkers) = room(crate_item(Vec3::new(0.0, 0.1, 0.0)));
    gameplay.gate = vec![Collider::aabb(
        Vec3::new(-10.0, 0.0, 2.0),
        Vec3::new(10.0, 4.0, 2.12),
    )];
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let throw = |rt: &mut ZoneRuntime| {
        rt.pick_up(0);
        let pose = Pose3::new(Vec3::new(0.0, 1.4, 1.0), Quat::IDENTITY);
        rt.release(&gameplay, 0, pose, Vec3::new(0.0, 1.0, 7.5), Vec3::ZERO);
        for _ in 0..300 {
            rt.step(DT, &gameplay, None);
        }
        rt.items[0].pose.position.z
    };
    assert!(throw(&mut rt) < 2.0, "through the closed gate");
    rt.open_gate(&mut walkers);
    assert!(throw(&mut rt) > 2.2, "stopped by an open gate");
}

/// A light ball asleep on a pool goes down with the water, and so does who treads it.
#[test]
fn what_floats_goes_down_with_the_water() {
    let mut scene = Scene::new();
    let node = scene.add(Mesh::new(
        BoxGeometry::new(1.0, 1.0, 1.0),
        StandardMaterial::from_hex(0xffffff),
    ));
    let mut item = crate_item(Vec3::new(0.0, 0.12, 0.0));
    item.nature = Nature::BALL;
    item.half = Vec3::splat(0.12);
    let (mut gameplay, mut walkers) = room(item);
    gameplay.waters = vec![Water {
        min: Vec3::new(-10.0, 0.0, -2.9),
        max: Vec3::new(10.0, 2.0, 10.0),
        flipped: false,
        follows: Some(0),
    }];
    gameplay.effects = vec![Effect::new(
        Trigger::Solved,
        6.0,
        EffectKind::Move {
            node,
            from: Vec3::ZERO,
            to: Vec3::new(0.0, -2.0, 0.0),
        },
    )];
    gameplay.treads = vec![Tread {
        floor: Collider::aabb(Vec3::new(-5.0, 0.7, -2.9), Vec3::new(5.0, 1.0, 5.0)),
        water: 0,
    }];
    gameplay.opens = 6.0;
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(0);
    let pose = Pose3::new(Vec3::new(0.0, 2.3, 0.0), Quat::IDENTITY);
    rt.release(&gameplay, 0, pose, Vec3::ZERO, Vec3::ZERO);
    let tread = rt.treads[0].0;
    let depth = |walkers: &PhysicsWorld| walkers.body(tread).map(|b| b.position.y);
    let run = |rt: &mut ZoneRuntime, walkers: &mut PhysicsWorld, seconds: f32| {
        for _ in 0..(seconds / DT) as usize {
            rt.step(DT, &gameplay, None);
            rt.attend(DT, &gameplay, walkers);
        }
    };
    run(&mut rt, &mut walkers, 20.0);
    assert!(!rt.busy(), "asleep on the pool");
    let high = rt.items[0].pose.position.y;
    assert!((high - 2.08).abs() < 0.1, "floats at {high}");
    let floor = depth(&walkers).expect("the player treads water");

    rt.fire(&gameplay, Trigger::Solved);
    rt.unlock(&gameplay);
    run(&mut rt, &mut walkers, 3.0);
    let mid = rt.items[0].pose.position.y;
    assert!(
        (mid - high + 1.0).abs() < 0.15,
        "half way down it is at {mid}"
    );
    let sunk = depth(&walkers).expect("and still does half way down");
    assert!((sunk - floor + 1.0).abs() < 0.1, "from {floor} to {sunk}");
    run(&mut rt, &mut walkers, 12.0);
    let low = rt.items[0].pose.position.y;
    assert!((low - 0.12).abs() < 0.03, "left hanging at {low}");
    assert!(depth(&walkers).is_none(), "nothing left to tread");
}

/// An item with `nature`, let go at `at` with `velocity` in a room with a ceiling at 4 m, after
/// `seconds`. Returns the state of the room and what happened on the way.
fn let_go(
    nature: Nature,
    at: Vec3,
    velocity: Vec3,
    seconds: f32,
    more: impl FnOnce(&mut Gameplay),
) -> (ZoneRuntime, Gameplay, Happened) {
    let mut item = crate_item(Vec3::new(0.0, 0.1, 0.0));
    item.nature = nature;
    item.half = Vec3::splat(0.12);
    item.home = Pose3::new(Vec3::new(0.0, 0.12, 0.0), Quat::IDENTITY);
    let mut walkers = collision_world(&[
        Collider::floor(0.0, 0.0, 30.0, 30.0, 0.0),
        Collider::aabb(Vec3::new(-15.0, 4.0, -15.0), Vec3::new(15.0, 4.5, 15.0)),
    ]);
    let mut gameplay = Gameplay {
        items: vec![item],
        ..Gameplay::default()
    };
    more(&mut gameplay);
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(0);
    let pose = Pose3::new(at, Quat::IDENTITY);
    rt.release(&gameplay, 0, pose, velocity, Vec3::ZERO);
    let mut seen = Happened::default();
    for _ in 0..(seconds / DT) as usize {
        let now = rt.step(DT, &gameplay, None);
        seen.struck = seen.struck.or(now.struck);
        seen.splash = seen.splash.or(now.splash);
    }
    (rt, gameplay, seen)
}

#[test]
fn a_hovering_thing_stays_up_and_drifts_to_a_stop() {
    let start = Vec3::new(0.0, 1.5, 0.0);
    let (rt, ..) = let_go(
        Nature::HOVERS,
        start,
        Vec3::new(1.0, 0.0, 0.0),
        12.0,
        |_| {},
    );
    let at = rt.items[0].pose.position;
    assert!(
        (at.y - 1.5).abs() < 0.08,
        "it neither falls nor rises: {at}"
    );
    assert!((0.8..2.0).contains(&at.x), "it drifted {} m", at.x);
}

#[test]
fn a_rising_thing_comes_to_rest_under_the_ceiling() {
    let (rt, ..) = let_go(Nature::RISES, Vec3::Y, Vec3::ZERO, 6.0, |_| {});
    let y = rt.items[0].pose.position.y;
    assert!((3.8..3.95).contains(&y), "rests at {y}");
    assert!(!rt.busy());
}

#[test]
fn a_ball_bounces_lower_every_time_and_rolls_to_a_stop() {
    let mut heights = Vec::new();
    let (mut last, mut rising) = (2.0_f32, false);
    for tick in 1..240 {
        let seconds = tick as f32 * DT;
        let (rt, ..) = let_go(Nature::BALL, Vec3::Y * 2.0, Vec3::ZERO, seconds, |_| {});
        let y = rt.items[0].pose.position.y;
        if rising && y < last {
            heights.push(last);
        }
        (rising, last) = (y > last, y);
    }
    assert!(heights.len() >= 3, "bounces: {heights:?}");
    assert!(
        heights[0] > 0.7 && heights[0] < 1.5,
        "first bounce {heights:?}"
    );
    assert!(heights.windows(2).all(|w| w[1] < w[0]), "{heights:?}");
}

#[test]
fn things_float_in_water_by_their_density_and_sink_if_they_are_heavy() {
    let pool = |flipped| {
        move |g: &mut Gameplay| {
            g.waters = vec![Water {
                min: Vec3::new(-5.0, if flipped { 3.0 } else { 0.0 }, -5.0),
                max: Vec3::new(5.0, if flipped { 4.0 } else { 1.0 }, 5.0),
                flipped,
                follows: None,
            }];
        }
    };
    let drop = Vec3::Y * 2.0;
    for density in [0.25, 0.5, 0.75] {
        let nature = Nature::PLAIN.with_density(density);
        let (rt, _, seen) = let_go(nature, drop, Vec3::ZERO, 14.0, pool(false));
        let y = rt.items[0].pose.position.y;
        // Submerged by its density: the middle is at the surface for one half as dense.
        let expected = 1.0 + 0.12 - 0.24 * density;
        assert!(
            (y - expected).abs() < 0.04,
            "density {density}: floats at {y}, not {expected}"
        );
        assert_eq!(seen.splash, Some(0));
    }
    let (rt, ..) = let_go(Nature::PLAIN, drop, Vec3::ZERO, 8.0, pool(false));
    assert!(rt.items[0].pose.position.y < 0.2, "a heavy thing sinks");
    // Water on the ceiling: what falls up bobs on its underside.
    let nature = Nature::RISES.with_density(0.5);
    let (rt, ..) = let_go(nature, drop, Vec3::ZERO, 14.0, pool(true));
    let y = rt.items[0].pose.position.y;
    assert!((y - 3.0).abs() < 0.04, "floats on the ceiling at {y}");
}

#[test]
fn what_has_a_keel_comes_upright_however_it_falls_in() {
    // A rubber duck: narrower than it is tall, so without its keel it would lie on its side.
    let mut duck = crate_item(Vec3::new(0.0, 2.0, 0.0));
    duck.half = Vec3::new(0.037, 0.045, 0.055);
    duck.mass = 0.08;
    for flipped in [false, true] {
        duck.nature = Nature::PLAIN.with_density(0.22).with_keel();
        duck.nature.gravity = if flipped { -1.0 } else { 1.0 };
        for turn in [
            Quat::IDENTITY,
            Quat::from_rotation_x(std::f32::consts::PI),
            Quat::from_rotation_z(1.6),
            Quat::from_rotation_x(-2.4) * Quat::from_rotation_y(1.0),
        ] {
            let (mut gameplay, mut walkers) = room(duck.clone());
            gameplay.waters = vec![Water {
                min: Vec3::new(-5.0, if flipped { 3.0 } else { 0.0 }, -5.0),
                max: Vec3::new(5.0, if flipped { 4.0 } else { 1.0 }, 5.0),
                flipped,
                follows: None,
            }];
            let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
            let from = rt.pick_up(0).expect("it is loose");
            rt.release(
                &gameplay,
                0,
                Pose3::new(from.position, turn),
                Vec3::ZERO,
                Vec3::ZERO,
            );
            for _ in 0..900 {
                rt.step(DT, &gameplay, None);
            }
            let head = rt.items[0].pose.rotation * Vec3::Y;
            let up = if flipped { -1.0 } else { 1.0 };
            assert!(
                head.y * up > 0.95,
                "flipped {flipped}, let go at {turn:?}: its head points {head:?}"
            );
        }
    }
}

#[test]
fn a_ring_full_of_air_thrown_on_water_lies_down_and_stays_down() {
    let mut ring = crate_item(Vec3::new(0.0, 0.5, 0.0));
    ring.half = Vec3::new(0.455, 0.115, 0.455);
    ring.mass = 0.5;
    ring.nature = Nature::PLAIN.with_bounce(0.45).with_density(0.08).kicked();
    let (mut gameplay, mut walkers) = room(ring);
    gameplay.waters = vec![Water {
        min: Vec3::new(-5.0, 0.0, -5.0),
        max: Vec3::new(5.0, 1.0, 5.0),
        flipped: false,
        follows: None,
    }];
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    rt.pick_up(0);
    let pose = Pose3::new(Vec3::new(0.0, 1.5, 1.0), Quat::from_rotation_x(1.1));
    rt.release(
        &gameplay,
        0,
        pose,
        Vec3::new(0.0, 1.5, -3.0),
        Vec3::new(-5.0, 0.0, 1.0),
    );
    let mut wet = None;
    for tick in 0..720 {
        rt.step(DT, &gameplay, None);
        if wet.is_none() && rt.items[0].water.is_some() {
            wet = Some(tick);
        }
        // Two and a half seconds after it lands it lies flat, against the wall or not.
        if wet.is_some_and(|at| tick > at + 150) {
            let lies = (rt.items[0].pose.rotation * Vec3::Y).y.abs();
            assert!(
                lies > 0.95,
                "at tick {tick} its axis is {lies} from upright"
            );
        }
    }
    assert!(wet.is_some(), "it lands in the water");
    assert!(!rt.busy(), "it comes to rest");
}

#[test]
fn walking_into_a_ball_kicks_it_and_a_heavy_thing_stays() {
    for (nature, moves) in [(Nature::BALL, true), (Nature::PLAIN, false)] {
        let mut item = crate_item(Vec3::new(0.0, 0.2, 0.0));
        item.half = Vec3::splat(0.2);
        item.nature = nature;
        let (gameplay, mut walkers) = room(item);
        let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
        let mut feet = Vec3::new(0.0, 0.0, 2.0);
        let velocity = Vec3::new(0.0, 0.0, -2.8);
        for _ in 0..60 {
            feet += velocity * DT;
            rt.step(DT, &gameplay, Some(Walker { feet, velocity }));
        }
        let went = -rt.items[0].pose.position.z;
        assert_eq!(went > 0.5, moves, "it went {went} m");
    }
}

#[test]
fn a_thrown_thing_rings_the_bell_once_and_a_dropped_one_beside_it_does_not() {
    let bell = |g: &mut Gameplay| {
        g.marks = vec![Mark {
            name: "bell",
            centre: Vec3::new(0.0, 1.5, -2.0),
            radius: 0.2,
            step: None,
            parts: Vec::new(),
        }];
    };
    let from = Vec3::new(0.0, 1.5, 0.0);
    let (.., seen) = let_go(Nature::PLAIN, from, Vec3::new(0.0, 1.2, -8.0), 1.0, bell);
    assert_eq!(seen.struck, Some(0));
    let (.., seen) = let_go(Nature::PLAIN, from, Vec3::ZERO, 1.0, bell);
    assert_eq!(seen.struck, None);
}

#[test]
fn a_state_effect_runs_forwards_and_back_and_is_done_when_nobody_looks() {
    let node = Scene::new().add(Mesh::new(
        BoxGeometry::new(1.0, 1.0, 1.0),
        StandardMaterial::from_hex(0xffffff),
    ));
    let gameplay = Gameplay {
        effects: vec![Effect::new(Trigger::Then, 1.0, EffectKind::Show(node))],
        ..Gameplay::default()
    };
    let mut walkers = collision_world(&[]);
    let mut rt = ZoneRuntime::new(&gameplay, &mut walkers);
    let signals = |then| Signals {
        then,
        ..Signals::default()
    };
    let k = |rt: &ZoneRuntime| progress(&gameplay.effects[0], rt.clocks[0]);
    for _ in 0..30 {
        rt.sense(DT, &gameplay, &signals(true), |_| false, false, true);
    }
    assert!((k(&rt) - 0.5).abs() < 0.02);
    for _ in 0..15 {
        rt.sense(DT, &gameplay, &signals(false), |_| false, false, true);
    }
    assert!((k(&rt) - 0.25).abs() < 0.02);
    rt.sense(DT, &gameplay, &signals(true), |_| false, false, false);
    assert_eq!(k(&rt), 1.0);
    rt.sense(DT, &gameplay, &signals(false), |_| false, false, false);
    assert_eq!(k(&rt), 0.0);
}

#[test]
fn dials_step_round_and_open_on_their_combination() {
    let dial = |start| Toy {
        name: "dial",
        verb: "Turn",
        focus: Vec3::ZERO,
        radius: 0.2,
        parts: Vec::new(),
        states: 4,
        start,
        wheel: None,
    };
    let gameplay = Gameplay {
        toys: vec![dial(0), dial(3)],
        codes: vec![Code {
            dials: vec![(0, 2), (1, 1)],
            step: 0,
        }],
        ..Gameplay::default()
    };
    let mut rt = ZoneRuntime::new(&gameplay, &mut collision_world(&[]));
    let open = |rt: &ZoneRuntime| rt.cracked(&gameplay, |_| false);
    for toy in [0, 0, 1] {
        assert_eq!(open(&rt), None);
        rt.play(&gameplay, toy);
    }
    assert_eq!(open(&rt), None);
    rt.play(&gameplay, 1);
    assert_eq!(open(&rt), Some(0));
    assert_eq!(rt.cracked(&gameplay, |_| true), None, "once is enough");
}
