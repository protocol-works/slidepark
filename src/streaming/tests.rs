use super::*;
use crate::bake::BakeQuality;
use crate::links::{EVENING, LINKS};
use crate::route::{Later, REELS, Route};
use crate::vr::VrPreset;
use crate::zones::{CINEMA, GREENHOUSE, HALL, HOUSE, LAST_DOOR, OBSERVATORY};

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

/// A room that is on the GPU has no pixels of its own left in main memory, and goes on.
#[test]
fn what_is_on_the_gpu_lets_go_of_its_pixels() {
    let (world, mut streamer) = crisp_boot(HOUSE);
    let mut game = Game::start_in_zone(world, HOUSE).expect("start in the picture house");
    let size = |game: &Game| -> (usize, usize) {
        let scene = &game.world.zone(HOUSE).expect("the house").zone.scene;
        let full = scene.textures().iter().filter(|t| t.has_pixels());
        (scene.textures().len(), full.count())
    };
    let (all, full) = size(&game);
    assert_eq!(all, full);
    // Nothing is on the GPU yet.
    streamer.release_pixels(&mut game, Part::Zone(HOUSE), |_| false);
    assert_eq!(size(&game), (all, all));
    streamer.release_pixels(&mut game, Part::Zone(HOUSE), Texture2D::release_pixels);
    let (still, left) = size(&game);
    assert!(still == all && left < all / 2, "{left} of {all}");
    // What later parts are built with is whole, and nothing is kept for the room itself.
    let shared = streamer.join_assets.content();
    let scene = &game.world.zone(HOUSE).expect("the house").zone.scene;
    for texture in scene.textures() {
        assert_eq!(shared.contains(&texture.content_id()), texture.has_pixels());
    }
    let dirs = streamer.keep_dirs(&game.world, &[Part::Zone(HOUSE)], &[]);
    assert_eq!(dirs, ["links"]);
    streamer.step(&mut game).expect("the next step");
    game.step(0.01, &crate::input::Input::default());
}

/// After the last reel the way on leads to the depot, and behind the last door is the observatory. Whoever ends
/// up without it has it streamed in, and the game begins again there.
#[test]
fn the_game_begins_again_in_the_observatory() {
    let (world, mut streamer) = crisp_boot(HOUSE);
    let mut game = Game::start_in_zone(world, HOUSE)
        .expect("start in the picture house")
        .at_later(Later::Summer(REELS as u8));
    let (_, preheat) = windows_for_mode(game.mode(), game.route());
    let depot = [Part::Zone(LINKS[EVENING].to), Part::Link(EVENING)];
    assert!(
        depot.iter().all(|part| preheat.contains(part)),
        "{preheat:?}"
    );
    let door = Mode::Walk { zone: LAST_DOOR };
    let (desired, _) = windows_for_mode(door, Route::starting(LAST_DOOR));
    assert!(desired.contains(&Part::Zone(OBSERVATORY)), "{desired:?}");
    game.encore();
    game.rewind();
    streamer
        .ensure_zone_ready(OBSERVATORY, &mut game)
        .expect("stream the observatory");
    assert!(game.open_again());
    streamer.step(&mut game).expect("evict the picture house");
    assert_eq!(game.mode(), Mode::Walk { zone: OBSERVATORY });
    assert_eq!(game.route(), Route::Park);
    assert!(!game.goggles_found() && game.seen_it_all());
    assert!(game.world.zone(HOUSE).is_none());
    let scene = &game
        .world
        .zone(OBSERVATORY)
        .expect("observatory")
        .zone
        .scene;
    let ball = (scene.graph().iter()).find(|(_, node)| node.name == crate::zones::SKY_BALL);
    let (_, ball) = ball.expect("a ball for the sky");
    assert!(ball.transform.visible, "the ball is in the sky");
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

#[test]
fn full_park_loop_streams_every_zone_slide_and_tram_without_dropping_active_view() {
    use crate::app::playthrough::{Playthrough, Route as PlayRoute};
    use crate::zones::DEPOT;

    let (world, mut streamer) = crisp_boot(OBSERVATORY);
    let mut run = Playthrough::new(world, PlayRoute::Full).expect("start full playthrough");

    let mut seen_zones = [false; 4];
    let mut seen_links = [false; 4];
    let mut returned_to_observatory = false;
    // Full Lap 1 (4 puzzles + 3 slides + tram ride back to Observatory) is ~300 s of game time
    // (~18,000 ticks at 60 Hz); cap at 40,000 ticks so a stuck ride fails fast.
    for tick in 0..40_000 {
        streamer.step(&mut run.game).expect("streamer step");
        assert!(
            ZoneStreamer::resident_count(&run.game.world) <= 4,
            "tick {tick}: resident window exceeded 4 scenes"
        );
        let step = run.advance().expect("playthrough advance");
        assert!(
            run.game.view(1.0).is_some(),
            "tick {tick}: view() returned None right after advance in mode {:?} / stage {:?}",
            run.game.mode(),
            run.game.stage()
        );
        run.game.prepare_frame();
        assert!(
            run.game.view(1.0).is_some(),
            "tick {tick}: view() returned None after prepare_frame in mode {:?} / stage {:?}",
            run.game.mode(),
            run.game.stage()
        );

        match run.game.mode() {
            Mode::Walk { zone } if zone < 4 => {
                seen_zones[zone] = true;
                if zone == OBSERVATORY && seen_zones[DEPOT] && seen_links[3] {
                    // Step one more frame in Walk mode so Tram + Depot eviction runs cleanly too.
                    streamer
                        .step(&mut run.game)
                        .expect("post-tram eviction step");
                    run.game.prepare_frame();
                    assert!(run.game.view(1.0).is_some());
                    returned_to_observatory = true;
                    break;
                }
            }
            Mode::Ride { link, .. } if link < 4 => {
                seen_links[link] = true;
            }
            _ => {}
        }
        assert!(!step.done, "playthrough ended before completing Lap 1 loop");
    }

    assert_eq!(
        seen_zones,
        [true, true, true, true],
        "must walk in Observatory, Greenhouse, Cinema, and Depot"
    );
    assert_eq!(
        seen_links,
        [true, true, true, true],
        "must ride all 3 slides and the tram"
    );
    assert!(
        returned_to_observatory,
        "must complete full park loop back into Observatory Walk mode"
    );
    assert!(
        run.warnings().is_empty(),
        "playthrough produced stuck warnings: {:?}",
        run.warnings()
    );
}
