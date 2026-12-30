//! That the slide runs again by itself once its padlock is open, that nobody walks into the awning, and
//! that nothing of the far slide lies on the grass.

use super::super::state::CHAIN;
use super::*;

#[test]
fn a_padlock_opened_while_the_slide_is_dry_brings_the_water_back_and_one_line() {
    // Wound on until the water is off, and back to before it came.
    for turns in [-7.0, 2.5] {
        let mut game = game();
        play(&mut game, until("top"));
        play(
            &mut game,
            vec![
                Step::WalkTo(Vec3::new(6.7, TOP, -6.8)),
                Step::LookAt(tower::VALVE),
                Step::Wind {
                    turns,
                    seconds: 9.0,
                },
                Step::Wait(1.0),
                Step::WalkTo(WAY_OUT + Vec3::new(-0.1, 0.0, 1.55)),
                Step::LookAt(tower::PADLOCK),
                Step::Wait(1.0),
            ],
        );
        let before = game.hud().objective;
        assert_ne!(before, "The slide is open.", "{turns}");
        play(&mut game, vec![Step::Interact]);
        // Whatever the takes do in the meantime, with the goggles on and off.
        for press in [false, true, true] {
            for tick in 0..240 {
                let input = Input {
                    goggles: press && tick == 0,
                    ..Input::default()
                };
                game.step(DT, &input);
                let says = game.hud().objective;
                assert!(tick < 30 || says == "The slide is open.", "{says}");
            }
        }
        play(
            &mut game,
            vec![Step::LookAt(WAY_OUT + Vec3::Y * 1.6), Step::Stride(1.2)],
        );
        assert!(!matches!(game.mode(), Mode::Walk { .. }), "{turns}");
    }
}

#[test]
fn before_the_padlock_is_open_a_dry_slide_stays_dry() {
    let (mut room, mut acts) = wound(&[LONG / ROUND]);
    for _ in 0..(6.0 / DT) as u32 {
        tick(&mut room, &mut acts, LONG / ROUND, None, Year::Today);
    }
    assert!(room.t(Bay::Tower) > LONG - 0.01);
    assert_eq!(acts.open & 1 << CHAIN, 0);
}

#[test]
fn nobody_gets_their_eyes_into_the_awning() {
    let world = zone();
    let solid = &world.zone(CUTTING).expect("loaded").zone.colliders;
    let stage = collision_world(solid);
    // From before it and from both of its sides, leaping all the while.
    for (from, to) in [
        (Vec3::new(0.3, 0.0, 1.8), Vec3::new(0.3, 0.0, -1.0)),
        (Vec3::new(1.65, 0.0, 1.8), Vec3::new(1.65, 0.0, -1.0)),
        (Vec3::new(3.0, 0.0, 1.8), Vec3::new(3.0, 0.0, -1.0)),
        (Vec3::new(-0.9, 0.0, -0.25), Vec3::new(2.0, 0.0, -0.25)),
        (Vec3::new(4.4, 0.0, -0.1), Vec3::new(1.0, 0.0, -0.1)),
    ] {
        for leaps in [false, true] {
            let mut player = Player::at(Pose::facing(from, to));
            for k in 0..300 {
                let input = Input {
                    forward: 1.0,
                    jump: leaps && k % 60 == 40,
                    ..Input::default()
                };
                player.step(DT, &input, &stage);
                let eye = player.view().eye;
                let near = (-0.15..3.45).contains(&eye.x) && (-0.65..0.55).contains(&eye.z);
                assert!(!near, "{from}: {eye}");
            }
        }
    }
}

#[test]
fn the_far_slide_and_its_posts_lay_no_scraps_of_shadow_on_the_grass() {
    let world = zone();
    let scene = &world.zone(CUTTING).expect("loaded").zone.scene;
    let named = |own: &str| {
        let is_it = |node| {
            scene
                .graph()
                .node(node)
                .is_some_and(|node| node.name == own)
        };
        scene.meshes().iter().find(|mesh| is_it(mesh.node))
    };
    for name in ["cutting-flume", "cutting-flume-posts"] {
        let mesh = named(name).expect(name);
        assert!(!mesh.cast_shadow, "{name}");
    }
}
