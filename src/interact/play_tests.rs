use super::*;
use crate::bake::BakeQuality;
use crate::interact::carry::Grip;
use crate::interact::film::Year;
use crate::player::Player;
use crate::world::LoadOptions;

/// Every loose thing in every zone lies where it was put: let go exactly at home, it
/// neither falls nor rolls away. (Catches an item authored inside a table or in mid-air.)
#[test]
fn every_item_rests_where_it_is_authored() {
    let mut restless = Vec::new();
    for zone in 0..crate::zones::ZONES.len() {
        let mut world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(zone),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the zone builds");
        let mut play = Play::new(&mut world);
        let gameplay = &world.zone(zone).expect("loaded").zone.gameplay;
        let runtime = play.zones[zone].as_mut().expect("a runtime");
        // Rooms that are still the plain placeholder have nothing in them.
        assert!(
            zone >= crate::hud_state::STOP_COUNT || !gameplay.items.is_empty(),
            "zone {zone} has nothing to carry"
        );
        // What falls upwards may lie on the floor until it is first touched.
        let stays = |item: &spec::Item| item.nature.gravity >= 0.0;
        // And what rides on something is not there to be let go.
        // Neither is what has yet to come, or is in the other summer.
        let here = |i: usize| {
            (gameplay.film.as_ref()).is_none_or(|film| {
                let thing = film.thing(i);
                !thing.waits && thing.year == Year::Today
            })
        };
        // How large it is drawn is for whoever carries it to say.
        for part in gameplay.items.iter().flat_map(|item| &item.parts) {
            let scale = world
                .zone(zone)
                .and_then(|loaded| loaded.zone.scene.graph().node(*part))
                .map(|node| node.transform.scale);
            assert_eq!(scale, Some(Vec3::ONE), "zone {zone}");
        }
        let lies =
            |i: &usize| stays(&gameplay.items[*i]) && gameplay.carrier(*i).is_none() && here(*i);
        for index in (0..gameplay.items.len()).filter(lies) {
            let from = runtime.pick_up(index).expect("loose at the start");
            runtime.release(gameplay, index, from, Vec3::ZERO, Vec3::ZERO);
        }
        for _ in 0..360 {
            runtime.step(1.0 / 120.0, gameplay, None);
        }
        for (index, (state, item)) in runtime.items.iter().zip(&gameplay.items).enumerate() {
            if gameplay.carrier(index).is_some() || !here(index) {
                continue;
            }
            let drift = (state.pose.position - item.home.position).length();
            let turn = state.pose.rotation.dot(item.home.rotation).abs();
            if drift >= 0.11 || turn <= 0.98 {
                restless.push(format!(
                    "zone {zone}: the {} moved {drift:.3} m (turn {turn:.3}) from {:?} to {:?}",
                    item.name, item.home.position, state.pose.position
                ));
            }
        }
    }
    assert!(restless.is_empty(), "{}", restless.join("\n"));
}

/// Every room is right in the first picture, before any time has passed: today's surfaces are
/// there and 1988's are not. And starting over puts a game back to where it started.
#[test]
fn a_game_is_dressed_before_it_is_first_drawn() {
    use crate::game::Game;
    use crate::zones::{GREENHOUSE, HALL, OBSERVATORY};
    for zone in [OBSERVATORY, GREENHOUSE, HALL] {
        let world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(zone),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the zone builds");
        let mut game = Game::start_in_zone(world, zone).expect("starts");
        let start = (game.route(), game.hud().viewer);
        let shown = |game: &Game| -> Vec<(spec::Trigger, bool)> {
            let loaded = &game.world.zone(zone).expect("loaded").zone;
            (loaded.gameplay.effects.iter())
                .filter_map(|effect| match (effect.kind, effect.trigger) {
                    (
                        spec::EffectKind::Show(node),
                        spec::Trigger::Now
                        | spec::Trigger::Then
                        | spec::Trigger::Past
                        | spec::Trigger::Present,
                    ) if effect.also.is_none() => {
                        let node = loaded.scene.graph().node(node)?;
                        Some((effect.trigger, node.transform.visible))
                    }
                    _ => None,
                })
                .collect()
        };
        game.prepare_frame();
        let first = shown(&game);
        assert!(!first.is_empty(), "zone {zone} never changes");
        for (trigger, visible) in &first {
            assert_eq!(*visible, trigger.is_today(), "zone {zone}");
        }
        game.restart();
        game.prepare_frame();
        assert_eq!((game.route(), game.hud().viewer), start, "zone {zone}");
        assert_eq!(shown(&game), first);
    }
}

/// The hall is as it was first found whenever the player slides in again; other rooms keep what
/// was done to them.
#[test]
fn only_the_hall_tidies_itself() {
    use crate::zones::{GREENHOUSE, HALL};
    for (zone, tidies) in [(HALL, true), (GREENHOUSE, false)] {
        let mut world = World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(zone),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the zone builds");
        let mut play = Play::new(&mut world);
        let gameplay = &world.zone(zone).expect("loaded").zone.gameplay;
        let runtime = play.zones[zone].as_mut().expect("a runtime");
        let home = runtime.pick_up(0).expect("loose at the start");
        let pose = spec::Pose3::new(home.position + Vec3::Y * 0.6, home.rotation);
        runtime.release(gameplay, 0, pose, Vec3::X, Vec3::ZERO);
        for _ in 0..30 {
            play.coast(1.0 / 60.0, zone, &world);
        }
        play.left(zone, &world);
        let at = play.zones[zone].as_ref().expect("a runtime").items[0].pose;
        assert_eq!(at.position == home.position, tidies, "zone {zone}");
    }
}

/// The observatory on its own, with nothing solved.
fn observatory() -> World {
    World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(crate::zones::OBSERVATORY),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the zone builds")
}

/// Nothing hangs in the air over the stairs, and what goes down them is soon back.
#[test]
fn what_goes_down_the_stairs_comes_back() {
    use crate::zones::OBSERVATORY;
    let mut world = observatory();
    let mut play = Play::new(&mut world);
    let gameplay = &world.zone(OBSERVATORY).expect("loaded").zone.gameplay;
    let runtime = play.zones[OBSERVATORY].as_mut().expect("a runtime");
    let falls = |item: &spec::Item| item.nature.gravity > 0.0;
    for index in (0..gameplay.items.len()).filter(|i| falls(&gameplay.items[*i])) {
        let item = &gameplay.items[index];
        runtime.pick_up(index).expect("loose at the start");
        let over = spec::Pose3::new(Vec3::new(-3.0, 1.2, 1.4), item.home.rotation);
        runtime.release(gameplay, index, over, Vec3::ZERO, Vec3::ZERO);
        let mut lowest = f32::INFINITY;
        for _ in 0..60 * 20 {
            runtime.step(1.0 / 60.0, gameplay, None);
            lowest = lowest.min(runtime.items[index].pose.position.y);
        }
        assert!(lowest < -0.3, "the {} stops at {lowest}", item.name);
        let off = runtime.items[index].pose.position - item.home.position;
        assert!(off.length() < 0.11, "the {} is {off} from home", item.name);
    }
}

/// With a hand on the valve the mouse turns the wheel and not the head, the feet stand still, and
/// when the work is done the view has not moved. Half way it can be left and taken up again.
#[test]
fn a_hand_on_a_wheel_keeps_the_head_still() {
    use crate::zones::OBSERVATORY;
    const DT: f32 = 1.0 / 120.0;
    let mut world = observatory();
    let mut play = Play::new(&mut world);
    let gameplay = &world.zone(OBSERVATORY).expect("loaded").zone.gameplay;
    let (valve, seat) = (gameplay.fixtures[0].focus, gameplay.sockets[0].rest);
    let round = 7.0 * gameplay.fixtures[0].wheel.expect("a wheel").travel.signum();
    // Round the valve, wherever one can stand and see it.
    let mut player = (0..24)
        .map(|k| {
            let out = Vec3::new(0.0, 0.0, 1.2);
            let side = Quat::from_rotation_y(k as f32 * std::f32::consts::TAU / 24.0) * out;
            let feet = (valve + side).with_y(0.0);
            let mut player = Player::at(crate::zone::Pose {
                position: feet,
                yaw: crate::zone::yaw_towards(feet, valve),
            });
            let to = valve - player.eye();
            player.pitch = to.y.atan2(Vec2::new(to.x, to.z).length());
            player
        })
        .find(|player| {
            let mut seen = Play::new(&mut world);
            seen.walk(DT, &Input::default(), OBSERVATORY, player, &mut world);
            let sees = matches!(seen.target, Target::Socket(0) | Target::Fixture(0));
            seen.reset(&mut world);
            sees
        })
        .expect("the valve can be seen from somewhere");
    let gameplay = &world.zone(OBSERVATORY).expect("loaded").zone.gameplay;
    let runtime = play.zones[OBSERVATORY].as_mut().expect("a runtime");
    let wheel = gameplay.sockets[0].accepts[0];
    runtime.pick_up(wheel);
    runtime.items[wheel].pose = seat;
    runtime.items[wheel].place = runtime::Place::Placed {
        socket: 0,
        from: seat,
        t: 1.0,
    };
    play.session.complete(OBSERVATORY, &gameplay.puzzle, 0);

    let looked = (player.yaw, player.pitch);
    let stood = player.feet;
    let mut wind = |play: &mut Play, world: &mut World, seconds: f32, held: bool| {
        for k in 0..(seconds / DT) as usize {
            let way = Vec2::from_angle(round * k as f32 * DT) * (0.12 * round.abs() * DT);
            let input = Input {
                interact: held && k == 0,
                interact_held: held,
                look_yaw: if held && k > 0 { -way.x } else { 0.0 },
                look_pitch: if held && k > 0 { way.y } else { 0.0 },
                forward: f32::from(u8::from(held && k > 0)),
                ..Input::default()
            };
            let body = play.body(&input, OBSERVATORY, world);
            let physics = &world.zone(OBSERVATORY).expect("loaded").physics;
            player.step(DT, &body, physics);
            play.walk(DT, &input, OBSERVATORY, &player, world);
        }
        (player.yaw, player.pitch, player.feet)
    };
    wind(&mut play, &mut world, 0.8, true);
    let part = play.hud().prompt.expect("still at the valve");
    assert!(part.hold > 0.1 && part.hold < 0.9, "{}", part.hold);
    assert!(part.wheel.is_some_and(|wheel| wheel.hand.is_some()));
    wind(&mut play, &mut world, 0.5, false);
    let rests = play.hud().prompt.expect("still at the valve");
    assert!(rests.hold > part.hold - 0.06 && rests.wheel.is_some_and(|w| w.hand.is_none()));
    // On to the end and beyond it, with the key still down.
    let (yaw, pitch, feet) = wind(&mut play, &mut world, 4.0, true);
    assert!(play.hud().puzzles[OBSERVATORY].solved, "the water runs");
    assert!((yaw - looked.0).abs() < 1e-4 && (pitch - looked.1).abs() < 1e-4);
    assert!((feet - stood).with_y(0.0).length() < 0.02);
}

/// A press of E with nothing under the reticle leaves what is held in the hand: Q puts it down.
#[test]
fn what_is_held_is_put_down_with_its_own_key_only() {
    use crate::zones::OBSERVATORY;
    const DT: f32 = 1.0 / 60.0;
    let mut world = observatory();
    let mut play = Play::new(&mut world);
    let spawn = world.zone(OBSERVATORY).expect("loaded").zone.spawn;
    let mut player = Player::at(spawn);
    player.pitch = 1.4;
    let pose = play.zones[OBSERVATORY]
        .as_mut()
        .and_then(|runtime| runtime.pick_up(0))
        .expect("something loose");
    play.hands = Hands::Carrying {
        item: 0,
        grip: Grip::take(pose),
    };
    let mut press = |input: Input| {
        play.walk(DT, &input, OBSERVATORY, &player, &mut world);
        (play.target, play.hands.item())
    };
    let e = Input {
        interact: true,
        ..Input::default()
    };
    assert_eq!(press(e), (Target::None, Some(0)));
    let q = Input {
        drop: true,
        ..Input::default()
    };
    assert_eq!(press(q).1, None);
}
