use super::*;
use crate::bake::BakeQuality;
use crate::vr::VrPreset;
use crate::zones::{CINEMA, GREENHOUSE, HALL, OBSERVATORY};

#[test]
fn desired_window_stays_bounded_across_park_and_nine_mouth_hall() {
    let obs = desired_window(Stage::Zone(OBSERVATORY), Route::Park);
    assert_eq!(
        obs,
        vec![
            Part::Zone(OBSERVATORY),
            Part::Zone(GREENHOUSE),
            Part::Link(0),
        ]
    );
    // Even in the 9-mouth Landing Hall, at most 2 zones and 2 links are needed at once!
    let hall = desired_window(Stage::Zone(HALL), Route::lap_two(0));
    assert!(hall.len() <= 4, "hall resident window = {hall:?}");
}

#[test]
fn streaming_evicts_past_zones_and_preserves_solved_puzzle_state_on_reload() {
    let mut opts = LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-stream-test"),
        ..LoadOptions::default()
    };
    let vr = VrPreset::Quest3Crisp.config();
    vr.apply_to_load_options(&mut opts);

    let mut boot = StreamingBoot::new(opts, Some(vr), Some(OBSERVATORY), None, None);
    while boot.step().expect("boot step").is_some() {}
    let (world, mut streamer) = boot.finish();
    assert_eq!(ZoneStreamer::resident_count(&world), 3);

    let mut game = Game::start_in_zone(world, OBSERVATORY).expect("start in observatory");
    // Solve Observatory's puzzle and confirm progress is recorded in Session.
    {
        let (play, world) = game.split_mut();
        play.finish(OBSERVATORY, world);
    }
    game.step(0.01, &crate::input::Input::default());
    assert!(game.hud().puzzles[OBSERVATORY].solved);

    // Jump to Cinema: Observatory is evicted once streamer steps in Cinema!
    streamer
        .ensure_zone_ready(CINEMA, &mut game)
        .expect("stream cinema");
    assert!(game.jump_to_zone(CINEMA));
    streamer.step(&mut game).expect("evict observatory");
    assert!(
        game.world.zone(OBSERVATORY).is_none(),
        "Observatory should be evicted while walking in Cinema"
    );
    assert!(ZoneStreamer::resident_count(&game.world) <= 4);

    // Stream Observatory back in and jump back: puzzle remains solved and rebound!
    streamer
        .ensure_zone_ready(OBSERVATORY, &mut game)
        .expect("reload observatory");
    assert!(game.jump_to_zone(OBSERVATORY));
    assert!(game.world.zone(OBSERVATORY).is_some());
    assert!(
        game.hud().puzzles[OBSERVATORY].solved,
        "Observatory puzzle state must persist across eviction and reload"
    );
}

fn crisp_boot(zone: usize) -> (World, ZoneStreamer) {
    let mut opts = LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-stream-test"),
        ..LoadOptions::default()
    };
    let vr = VrPreset::Quest3Crisp.config();
    vr.apply_to_load_options(&mut opts);
    let mut boot = StreamingBoot::new(opts, Some(vr), Some(zone), None, None);
    while boot.step().expect("boot step").is_some() {}
    boot.finish()
}

fn named(scene: &relic::prelude::Scene, name: &str) -> usize {
    (scene.meshes().iter())
        .filter(|m| scene.graph().node(m.node).is_some_and(|n| n.name == name))
        .count()
}

#[test]
fn joining_a_link_does_not_adapt_its_zones_for_vr_twice() {
    let (world, _streamer) = crisp_boot(OBSERVATORY);
    assert!(
        world.link(0).is_some(),
        "the slide out of the observatory is joined at boot"
    );
    let scene = &world.zone(OBSERVATORY).expect("observatory").zone.scene;
    let mirrors = scene.reflectors().len();
    assert!(mirrors > 0, "the observatory floor has a planar mirror");
    assert_eq!(
        named(scene, "vr-puddle-fallback"),
        mirrors,
        "one glossy stand-in per mirror, however many links join the room"
    );
}

#[test]
fn step_builds_upcoming_scenes_off_the_game_thread_and_installs_them_whole() {
    let (world, mut streamer) = crisp_boot(OBSERVATORY);
    let mut game = Game::start_in_zone(world, OBSERVATORY).expect("start in observatory");
    assert!(game.jump_to_zone(GREENHOUSE));
    let urgent = is_exit_urgent(&game);

    let mut events = streamer.step(&mut game).expect("first step").to_vec();
    if !urgent {
        assert!(
            game.world.zone(CINEMA).is_none(),
            "the first step only asks the worker for the cinema; it does not build it"
        );
    }
    let started = std::time::Instant::now();
    while game.world.link(1).is_none() {
        assert!(
            started.elapsed().as_secs() < 300,
            "the worker never delivered"
        );
        std::thread::yield_now();
        events.extend_from_slice(streamer.step(&mut game).expect("step"));
    }
    assert!(game.world.zone(CINEMA).is_some());
    assert!(events.contains(&StreamEvent::ZoneInstalled(CINEMA)));
    assert!(events.contains(&StreamEvent::LinkInstalled(1)));
    assert!(events.contains(&StreamEvent::LinkEvicted(0)));
    assert!(events.contains(&StreamEvent::ZoneEvicted(OBSERVATORY)));
    assert!(
        !events.contains(&StreamEvent::ZoneInstalled(GREENHOUSE)),
        "joining the slide into the greenhouse is not a new greenhouse"
    );
    assert_eq!(ZoneStreamer::resident_count(&game.world), 3);
    // The cinema's side of the slide was built with the cinema on the worker, and handed over.
    assert!(
        streamer
            .all_linings
            .iter()
            .any(|lining| lining.zone == CINEMA
                && lining.opening == crate::links::seam::Opening::In
                && lining.links.contains(&1))
    );
}

#[test]
fn overdue_keepalives_go_before_newly_streamed_scenes() {
    let warm = HashMap::from([
        (Part::Zone(GREENHOUSE), WarmStatus::Pending),
        (Part::Zone(CINEMA), WarmStatus::Warmed { frame: 0 }),
        (Part::Link(0), WarmStatus::Warmed { frame: 50 }),
        (Part::Zone(OBSERVATORY), WarmStatus::Warmed { frame: 0 }),
    ]);
    let options = LoadOptions::default();
    let assets = Assets::with_files(options.files.clone());
    let streamer = ZoneStreamer::spawn(
        options,
        None,
        VrBakedTextures::default(),
        assets,
        Vec::new(),
        warm,
        HashMap::new(),
    );
    let active = Stage::Zone(OBSERVATORY);
    // Before any keepalive is due, the new scene is warmed.
    assert_eq!(
        streamer.next_gpu_warm_part(60, active),
        Some((Part::Zone(GREENHOUSE), true))
    );
    // Once due, the oldest keepalive goes first; the active scene never needs one.
    assert_eq!(
        streamer.next_gpu_warm_part(150, active),
        Some((Part::Zone(CINEMA), false))
    );
}
