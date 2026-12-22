use super::*;

const DT: f32 = 1.0 / 60.0;
const WAYS: [Vec3; 6] = [
    Vec3::Y,
    Vec3::NEG_Y,
    Vec3::X,
    Vec3::NEG_X,
    Vec3::Z,
    Vec3::NEG_Z,
];

/// A closed box, 12 m a side, with a 0.3 m step on every side of it and a post in a corner.
fn cube() -> PhysicsWorld {
    let mut solids = Vec::new();
    for up in WAYS {
        let turn = stance(up);
        let mut slab = |at: Vec3, size: Vec3| {
            solids.push(Collider::Box {
                center: turn * at,
                half_extents: size * 0.5,
                rotation: turn,
            });
        };
        slab(Vec3::new(0.0, -6.25, 0.0), Vec3::new(13.0, 0.5, 13.0));
        slab(Vec3::new(0.0, -5.85, -3.0), Vec3::new(3.0, 0.3, 2.0));
        slab(Vec3::new(2.5, -4.0, 1.0), Vec3::new(0.6, 4.0, 0.6));
    }
    collision_world(&solids)
}

fn on(up: Vec3, at: Vec3) -> Player {
    let mut player = Player::at(Pose::new(stance(up) * at, 0.0));
    player.stand(Footing::default().on(up));
    player
}

/// Where the player is in their own frame.
fn own(player: &Player) -> Vec3 {
    player.footing().stance.inverse() * player.feet
}

#[test]
fn quarter_turns_are_exact_and_keep_the_view_level() {
    for up in WAYS {
        let turned = stance(up) * Vec3::Y;
        assert!((turned - up).length() < 1e-6, "{up} gives {turned}");
        let player = on(up, Vec3::new(0.0, -5.0, 0.0));
        assert!((player.eye() - player.feet).normalize().dot(up) > 0.999_99);
        assert!(player.look_dir().dot(up).abs() < 1e-5, "level");
    }
}

#[test]
fn every_wall_is_as_good_a_floor_as_the_floor() {
    let world = cube();
    let mut ends = Vec::new();
    for up in WAYS {
        let mut player = on(up, Vec3::new(0.0, -5.5, 1.0));
        for _ in 0..60 {
            player.step(DT, &Input::default(), &world);
        }
        assert!(player.grounded, "{up}: stands");
        assert!(
            (own(&player).y + 6.0).abs() < 0.02,
            "{up}: {}",
            own(&player)
        );
        // Up the step and down again, then into the wall, and along it into the corner.
        let mut path = Vec::new();
        for i in 0..900 {
            let input = Input {
                forward: 1.0,
                look_yaw: if i > 500 { 0.01 } else { 0.0 },
                jump: i == 420,
                ..Input::default()
            };
            player.step(DT, &input, &world);
            let at = own(&player);
            assert!(
                at.x.abs() < 5.72 && at.z.abs() < 5.72 && at.y > -6.02,
                "{up}: out at {at}"
            );
            path.push(at);
        }
        let highest = path.iter().take(200).map(|p| p.y).fold(f32::MIN, f32::max);
        assert!(
            (highest + 5.7).abs() < 0.03,
            "{up}: on the step at {highest}"
        );
        ends.push(path);
    }
    // The way over the floor is the engine's, the others are ours: they agree to the centimetre
    // until somebody turns round in a corner.
    for (path, up) in ends.iter().zip(WAYS) {
        for (i, (a, b)) in path.iter().zip(&ends[0]).enumerate().take(400) {
            assert!(a.distance(*b) < 0.02, "{up} at {i}: {a} and not {b}");
        }
    }
}

#[test]
fn less_weight_makes_for_higher_leaps() {
    let world = cube();
    let leap = |pull: f32| {
        let mut player = on(Vec3::Y, Vec3::new(0.0, -5.9, 1.0));
        player.stand(Footing::air(pull));
        let mut high = f32::MIN;
        for i in 0..400 {
            let input = Input {
                jump: i == 60,
                ..Input::default()
            };
            player.step(DT, &input, &world);
            if i > 60 {
                high = high.max(player.feet.y + 6.0);
            }
        }
        assert!(player.grounded);
        high
    };
    assert!((0.7..0.9).contains(&leap(1.0)));
    assert!((2.2..3.2).contains(&leap(0.3)));
}

#[test]
fn a_script_swims_from_point_to_point_up_and_down() {
    use crate::script::{ScriptRunner, Step};
    let world = cube();
    let mut player = on(Vec3::Y, Vec3::new(0.0, -3.0, 3.0));
    let route = [
        Vec3::new(2.0, 1.5, -2.0),
        // Straight down, and back up behind where they came from.
        Vec3::new(2.0, -3.5, -2.0),
        Vec3::new(-2.5, 2.0, 3.0),
    ];
    let mut runner = ScriptRunner::new(route.map(Step::SwimTo).to_vec());
    player.stand(Footing::water());
    let mut nearest = [f32::MAX; 3];
    for _ in 0..3600 {
        let input = runner.tick(DT, &player.view()).input;
        player.step(DT, &input, &world);
        for (near, at) in nearest.iter_mut().zip(route) {
            *near = near.min(player.eye().distance(at));
        }
    }
    assert!(runner.finished() && runner.stuck().is_empty());
    assert!(nearest.iter().all(|near| *near < 0.5), "{nearest:?}");
}

#[test]
fn a_swimmer_goes_where_they_look_and_comes_to_rest() {
    let world = cube();
    let mut player = on(Vec3::Y, Vec3::new(0.0, -3.0, 3.0));
    player.stand(Footing::water());
    let still = player.feet;
    for _ in 0..120 {
        player.step(DT, &Input::default(), &world);
    }
    assert_eq!(player.feet, still, "nobody sinks");
    player.pitch = 0.6;
    let ahead = Input {
        forward: 1.0,
        ..Input::default()
    };
    for _ in 0..60 {
        player.step(DT, &ahead, &world);
    }
    let gone = player.feet - still;
    assert!(gone.y > 0.6 && gone.z < -1.0, "{gone}");
    for _ in 0..240 {
        player.step(DT, &Input::default(), &world);
    }
    assert!(player.velocity.length() < 0.02);
    // Down to the floor and against it: they neither stand on it nor go through it.
    player.pitch = -1.4;
    for _ in 0..600 {
        player.step(DT, &ahead, &world);
        assert!(player.feet.y > -6.02 && !player.grounded);
    }
    // Out of the water they fall and stand.
    player.stand(Footing::air(0.4));
    for _ in 0..200 {
        player.step(DT, &Input::default(), &world);
    }
    assert!(player.grounded);
}
