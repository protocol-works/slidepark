//! What players who did not know the solution stumbled over: things that happened unseen, things that
//! did not happen, and texts that were no longer true.

use super::*;
use crate::app::playthrough::{Playthrough, Route};
use crate::interact::film::Year;
use loose::EMPTY;
use projector::SPINDLE;
use scale::TABLE_TOP;

/// Beside the tree on its slope, so that a ball let go there leans on it.
fn against_the_tree(rig: &Rig, ball: usize) -> bool {
    let at = rig.at(ball);
    Vec2::new(at.x, at.z).distance(state::TREE) < 0.35
}

/// What is said to whoever looks at `at`.
fn remark(rig: &Rig, at: Vec3) -> &'static str {
    let acts = &rig.rt.film.as_ref().expect("two years").acts;
    (acts
        .remarks
        .iter()
        .find(|remark| remark.at.distance(at) < 0.35))
    .map_or("", |remark| remark.says)
}

/// A ball that a guest threw, or that rolls about by itself, never frees the tram; a turn of the
/// handwheel does as soon as it touches the tree, whichever way it is wound.
#[test]
fn only_the_player_moves_the_little_tree() {
    let mut rig = Rig::new();
    rig.restart(0);
    // The guests throw their balls, and the room shows what it can.
    rig.run(150.0);
    assert!(!rig.is(STEP_TREE), "the tree went by itself");
    let mut leant = 0;
    for x in [0.3, 0.45, 0.6, 0.75, 1.3, 1.45, 1.6] {
        for z in [-0.1, 0.1, 0.36, 0.6] {
            rig.restart(1 << STEP_BALL);
            rig.run(0.2);
            // Laid down so that it only gets there after a while.
            let low = ground::height(x, z) + loose::BALL_R + 0.02;
            assert!(rig.throw(1, Vec3::new(x, low, z), Vec3::ZERO));
            rig.run(4.0);
            if rig.is(STEP_TREE) || !against_the_tree(&rig, 1) {
                continue;
            }
            leant += 1;
            rig.run(20.0);
            assert!(!rig.is(STEP_TREE), "from {x}, {z} it went by itself");
            for way in [0.25, 0.75] {
                rig.turn(state::CYCLE * way);
                rig.run(2.5);
            }
            assert!(rig.is(STEP_TREE), "from {x}, {z} it lies at {}", rig.at(1));
            assert!(rig.toasts.iter().any(|said| said.contains("has knocked")));
            assert!(rig.cues.contains(&"tram-bell"));
        }
    }
    println!("PROBE {leant} of 28 leant on the tree");
}

/// A quarter of a turn tilts the table as far as it goes, either way, and there it stays.
#[test]
fn a_quarter_of_a_turn_is_all_it_takes() {
    let stage = |wound: f32| {
        let mut stage = Stage::default();
        stage.wound = wound;
        stage
    };
    let most = scale::ROCK;
    for wound in [2.0, 3.0, 4.0, 5.0, 6.0] {
        assert!((stage(wound).leaning() - most).abs() < 1e-4, "at {wound}");
        assert!((stage(-wound).leaning() + most).abs() < 1e-4, "at -{wound}");
    }
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL);
    rig.turn(3.0);
    rig.run(2.0);
    assert!(rig.toasts.iter().any(|said| said.contains("stays as you")));
}

/// What the projector and its picture want is what they still want.
#[test]
fn nothing_asks_for_what_it_has() {
    let shut = |rig: &Rig| {
        let acts = &rig.rt.film.as_ref().expect("two years").acts;
        acts.shut.unwrap_or_default()
    };
    let body = SPINDLE - Vec3::Y * 0.28;
    let mut rig = Rig::new();
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE | 1 << STEP_REEL);
    rig.run(1.0);
    assert!(remark(&rig, body).contains("wants a reel"));
    assert!(shut(&rig).contains("wants a reel"));
    rig.restart(1 << STEP_BALL | 1 << STEP_TREE | 1 << STEP_REEL | 1 << STEP_THREAD);
    rig.run(1.0);
    assert!(
        remark(&rig, body).contains("runs"),
        "{}",
        remark(&rig, body)
    );
    assert!(shut(&rig).contains("park on the table"), "{}", shut(&rig));
    assert!(!shut(&rig).contains("reel"));
    rig.run(4.0);
    pour(&mut rig);
    rig.run(12.0);
    assert_eq!(shut(&rig), "");
}

/// The can that has run out is an empty one, lies on the floor, and stays empty.
#[test]
fn the_empty_can_lies_on_the_floor() {
    let mut rig = Rig::new();
    rig.restart(0b01111);
    rig.run(4.0);
    pour(&mut rig);
    rig.run(12.0);
    assert!(!rig.rt.there(CAN), "the full one is still there");
    let at = rig.at(EMPTY);
    assert!(rig.rt.there(EMPTY) && at.y < 0.16, "it is at {at}");
    assert!(rig.within_reach(EMPTY) && rig.cues.contains(&"tin-lands"));
    let name = rig.with(|_, gameplay| gameplay.items[EMPTY].name);
    assert_eq!(name, "empty can");
    // Let go of elsewhere it falls there as well, and it pours no more.
    assert!(rig.throw(EMPTY, Vec3::new(-0.6, 1.3, 2.4), Vec3::ZERO));
    rig.run(3.0);
    assert!(rig.at(EMPTY).y < 0.16, "it hangs at {}", rig.at(EMPTY));
    assert!(rig.rt.pick_up(EMPTY).is_some());
    assert!(!rig.with(|rt, gameplay| rt.cradle(gameplay, HOOK, EMPTY)));
}

/// Whoever walks past the mouth along the wall stays in the room; whoever steps into it leaves.
#[test]
fn walking_past_the_mouth_is_not_leaving() {
    let rig = Rig::new();
    let exit = &rig.world.zone(MINIATURE).expect("loaded").zone.exits[0];
    let wall = MOUTH.x - crate::player::RADIUS;
    for k in 0..=20 {
        let z = MOUTH.z - 1.0 + 0.1 * k as f32;
        for off in [0.0, 0.3, 1.0] {
            assert!(!exit.triggered_by(Vec3::new(wall + 0.02 - off, 0.0, z)));
        }
    }
    assert!(exit.triggered_by(Vec3::new(MOUTH.x - 0.05, 0.0, MOUTH.z)));
}

/// The sheet says why it stays where it is, and in the film there is none.
#[test]
fn the_sheet_answers() {
    let mut rig = Rig::new();
    let on = Vec3::new(-0.4, TABLE_TOP + 0.2, 0.2);
    rig.year(false);
    rig.run(0.2);
    assert!(remark(&rig, on).contains("1936"));
    rig.year(true);
    rig.run(0.2);
    assert_eq!(remark(&rig, on), "");
}

/// The tiny reel glows while the wheel that looks like it is held, and never so fast that it flickers.
#[test]
fn the_reel_glows_without_flickering() {
    let levels = |speed: f32| (0..240).map(move |k| reel::beckons(speed, k as f32 / 60.0));
    assert!(levels(0.0).all(|level| level == 0.0));
    assert!(levels(1.2).any(|level| level < 0.1));
    assert!(levels(1.2).any(|level| level > 2.0));
    let all: Vec<f32> = levels(1.2).collect();
    assert!(all.windows(2).all(|two| (two[1] - two[0]).abs() < 0.1));
}

/// The giant outside is hidden while the small one stands where its coat would hang through the room,
/// and nothing that shows the year brings it back.
#[test]
fn the_giant_is_not_drawn_inside_the_loft() {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(MINIATURE),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the loft builds");
    let mut run = Playthrough::new(world, Route::Zone(MINIATURE)).expect("starts");
    let (mut hidden, mut seen) = (0, 0);
    loop {
        let tick = run.advance().expect("goes on");
        run.game.prepare_frame();
        let feet = run.game.player().feet;
        let film = run.game.play().film(MINIATURE).expect("two years").year() == Year::Film;
        let zone = &run.game.world.zone(MINIATURE).expect("loaded").zone;
        let graph = zone.scene.graph();
        let mut giants = graph.iter().filter(|(_, node)| node.name == myself::CLEAR);
        let shown = giants.any(|(id, _)| graph.world_visible(id));
        let clear = myself::stands_clear(feet);
        assert!(!shown || film, "the giant is here today, seen from {feet}");
        assert!(!shown || clear, "the giant hangs in the room at {feet}");
        hidden += u32::from(film && !clear);
        seen += u32::from(shown);
        if tick.done {
            break;
        }
    }
    assert!(
        hidden > 60 && seen > 60,
        "hidden for {hidden} ticks, seen for {seen}"
    );
}
