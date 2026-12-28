//! The shell driven through Rune's headless runtime: real key events, the real view, no GPU.

use rune::{Env, Key, KeyEvent, Runtime};

use crate::app::shell::Shell;
use crate::app::window;
use crate::bake::BakeQuality;
use crate::game::Game;
use crate::hud_state::{Narration, Phase};
use crate::input::Input;
use crate::route::Later;
use crate::world::{LoadOptions, World};

const FRAME: f64 = 1.0 / 60.0;

fn runtime() -> Runtime<Shell> {
    runtime_with(|shell| shell)
}

/// A title in the headless runtime, its shell set up by `setup`.
fn runtime_with(setup: impl FnOnce(Shell) -> Shell) -> Runtime<Shell> {
    runtime_of(observatory().with_title(), setup)
}

/// The game in the observatory, which is the only zone there is.
fn observatory() -> Game {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(0),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the observatory builds");
    Game::start_in_zone(world, 0).expect("the observatory is loaded")
}

fn runtime_of(game: Game, setup: impl FnOnce(Shell) -> Shell) -> Runtime<Shell> {
    let mut rt = window::app(setup(Shell::play(game, (1280, 720), None)))
        .expect("the app")
        .headless_runtime((1280.0, 720.0), Env::default());
    rt.frame(0.0);
    rt
}

fn run(rt: &mut Runtime<Shell>, seconds: f64) {
    for _ in 0..(seconds / FRAME).round() as usize {
        rt.frame(FRAME);
    }
}

fn typed(text: &str) -> KeyEvent {
    KeyEvent::from(Key::Text(text.into()))
}

fn started() -> Runtime<Shell> {
    let mut rt = runtime();
    rt.key(KeyEvent::from(Key::Enter));
    run(&mut rt, f64::from(crate::title::GLIDE_SECONDS) + 0.5);
    assert_eq!(rt.state.hud().phase, Phase::Playing);
    rt
}

#[test]
fn the_title_waits_for_enter_and_ignores_everything_else() {
    let mut rt = runtime();
    let spawn = rt.state.game().player().eye();
    assert_eq!(rt.state.hud().phase, Phase::Title);
    assert!(rt.find("title").is_some(), "the title overlay is up");
    assert!(!rt.state.wants_pointer(), "the mouse is free at the title");
    rt.key(typed("w"));
    rt.key(KeyEvent::from(Key::Escape));
    run(&mut rt, 0.5);
    assert_eq!(rt.state.hud().phase, Phase::Title);
    assert!(!rt.state.overlays.paused, "nothing to pause yet");
    assert!(
        rt.state.game().player().eye().distance(spawn) < 0.05,
        "W does not walk behind the title"
    );

    rt.key(KeyEvent::from(Key::Enter));
    run(&mut rt, 0.2);
    assert_eq!(rt.state.hud().phase, Phase::Starting);
    run(&mut rt, f64::from(crate::title::GLIDE_SECONDS) + 0.5);
    assert_eq!(rt.state.hud().phase, Phase::Playing);
    assert!(rt.state.wants_pointer(), "play captures the mouse");
    assert!(rt.find("objective").is_some());
    assert!(rt.find("strip").is_some());
}

#[test]
fn keys_reach_the_game_and_a_held_key_keeps_walking() {
    let mut rt = started();
    let from = rt.state.game().player().eye();
    rt.key(typed("w"));
    run(&mut rt, 1.0);
    let walked = rt.state.game().player().eye().distance(from);
    assert!(walked > 1.0, "one second of W walked {walked} m");
    rt.window_focus(false);
    run(&mut rt, 0.3);
    let at = rt.state.game().player().eye();
    run(&mut rt, 0.5);
    assert!(
        rt.state.game().player().eye().distance(at) < 0.05,
        "losing focus lets go of W"
    );
}

#[test]
fn escape_pauses_with_a_real_panel_and_resume_returns() {
    let mut rt = started();
    rt.key(KeyEvent::from(Key::Escape));
    run(&mut rt, 0.5);
    assert!(rt.state.overlays.paused);
    assert!(!rt.state.wants_pointer(), "pausing releases the mouse");
    assert!(rt.find("pause-panel").is_some());

    // The game does not hear keys while the panel is up.
    let at = rt.state.game().player().eye();
    rt.key(typed("w"));
    run(&mut rt, 0.5);
    assert!(rt.state.game().player().eye().distance(at) < 0.05);

    rt.click("pause-resume");
    run(&mut rt, 0.5);
    assert!(!rt.state.overlays.paused, "Resume is a working button");
    assert!(rt.state.wants_pointer());

    rt.key(KeyEvent::from(Key::Escape));
    rt.frame(FRAME);
    rt.key(KeyEvent::from(Key::Escape));
    run(&mut rt, 0.5);
    assert!(!rt.state.overlays.paused, "Escape closes the panel too");
    assert!(rt.find("pause-panel").is_none());
}

#[test]
fn whoever_plays_by_word_walks_as_far_as_the_seconds_they_are_told() {
    let far = |dt: f32| {
        let mut shell = Shell::told(observatory(), (1280, 720));
        let from = shell.game().player().view().feet;
        let on = Input {
            forward: 1.0,
            ..Input::default()
        };
        for _ in 0..(0.5 / dt).round() as usize {
            shell.tell(dt, &on);
        }
        shell.game().player().view().feet.distance(from)
    };
    let (coarse, fine) = (far(1.0 / 60.0), far(1.0 / 120.0));
    assert!(
        fine > 0.5 && (coarse - fine).abs() < 0.2 * fine,
        "{coarse} m, {fine} m"
    );
}

#[test]
fn on_the_last_lap_no_way_out_is_marked_with_where_it_used_to_lead() {
    let rt = started();
    assert!(rt.state.exit_pin().is_some());
    let late = observatory().at_later_in(Later::Late(0), 0);
    let mut rt = runtime_of(late, |shell| shell);
    run(&mut rt, 0.2);
    assert_eq!(rt.state.hud().phase, Phase::Playing);
    assert!(rt.state.exit_pin().is_none());
}

/// Where a room has no hints in words, the key shows the labels on its things, and hides them again.
#[test]
fn h_shows_the_labels_of_a_room_without_words() {
    let mut rt = started();
    for shown in [true, false] {
        rt.key(typed("h"));
        run(&mut rt, 0.2);
        assert_eq!(rt.state.overlays.hints, shown);
        assert!(rt.state.hud().hint.is_none());
    }
}

#[test]
fn f1_toggles_the_statistics_plate() {
    let mut rt = started();
    assert!(rt.find("stats").is_none());
    rt.key(KeyEvent::from(Key::Function(1)));
    run(&mut rt, 0.5);
    assert!(rt.find("stats").is_some());
    rt.key(KeyEvent::from(Key::Function(1)));
    run(&mut rt, 0.8);
    assert!(rt.find("stats").is_none());
}

#[test]
fn the_view_is_not_rebuilt_while_nothing_on_the_hud_changes() {
    let mut rt = started();
    // Let the arrival card come and go, the line of stops after it, and the way on grow faint.
    run(&mut rt, 12.0);
    assert!(rt.find("card-0").is_none(), "the title card has left");
    // In a debug build Rune builds the view once more after the key, to check that `live_only` was true.
    let builds = rt.state.meter.view_builds.get() + u32::from(cfg!(debug_assertions));
    // Walk and look around: the scene changes every frame, the HUD's structure does not.
    rt.key(typed("d"));
    for _ in 0..120 {
        rt.state.controls.look(3.0, 0.5);
        rt.frame(FRAME);
    }
    assert_eq!(
        rt.state.meter.view_builds.get(),
        builds,
        "two seconds of play rebuilt the view"
    );
}

fn pad(rt: &mut Runtime<Shell>, buttons: &[crate::app::pad::PadButton], left: [f32; 2]) {
    rt.state.pad.now = crate::app::pad::PadState {
        left,
        right: [0.0; 2],
        buttons: buttons.iter().fold(0, |bits, b| bits | *b as u16),
    };
    rt.frame(FRAME);
}

#[test]
fn the_controller_starts_walks_pauses_and_switches_the_glyphs() {
    use crate::app::pad::PadButton::{A, B, Start};
    let mut rt = runtime();
    pad(&mut rt, &[A], [0.0; 2]);
    assert!(
        rt.state.overlays.device == crate::hud::model::Device::Pad,
        "the HUD now shows the controller's buttons"
    );
    pad(&mut rt, &[], [0.0; 2]);
    run(&mut rt, f64::from(crate::title::GLIDE_SECONDS) + 0.5);
    assert_eq!(rt.state.hud().phase, Phase::Playing, "A leaves the title");

    let from = rt.state.game().player().eye();
    rt.state.pad.now.left = [0.0, 1.0];
    run(&mut rt, 1.0);
    let walked = rt.state.game().player().eye().distance(from);
    assert!(walked > 1.0, "one second of stick walked {walked} m");
    pad(&mut rt, &[], [0.0; 2]);

    pad(&mut rt, &[Start], [0.0; 2]);
    run(&mut rt, 0.5);
    assert!(rt.state.overlays.paused && rt.find("pause-panel").is_some());
    pad(&mut rt, &[], [0.0; 2]);
    pad(&mut rt, &[B], [0.0; 2]);
    run(&mut rt, 0.5);
    assert!(!rt.state.overlays.paused, "B resumes");

    rt.key(typed("w"));
    rt.frame(FRAME);
    assert!(
        rt.state.overlays.device == crate::hud::model::Device::Keys,
        "a key switches the HUD back to keys"
    );
}

#[test]
fn in_the_browser_a_click_captures_the_mouse_and_escape_releases_it_and_pauses() {
    let mut rt = started();
    rt.state.capture = crate::app::shell::Capture::Element;
    run(&mut rt, 0.1);
    assert!(
        rt.find("click-to-look").is_some(),
        "the HUD asks for a click"
    );
    let at = rt.find("viewport").expect("the scene is drawn");
    rt.pointer_down(at.0, at.1);
    rt.pointer_up(at.0, at.1);
    run(&mut rt, 0.1);
    assert!(
        rt.pointer_locked(),
        "a click on the scene captures the mouse"
    );
    assert!(rt.state.hud().pointer_captured);
    assert!(rt.find("click-to-look").is_none());

    // Locked motion turns the view as raw motion does in the window.
    let yaw = rt.state.game().player().yaw;
    rt.pointer_motion(120.0, 0.0);
    run(&mut rt, 0.2);
    let turned = rt.state.game().player().yaw - yaw;
    assert!(turned < -0.05, "moving right turns right: {turned}");

    // Escape ends the lock (the browser does it itself) and the game pauses.
    rt.key(KeyEvent::from(Key::Escape));
    run(&mut rt, 0.2);
    assert!(!rt.pointer_locked());
    assert!(rt.state.overlays.paused, "losing the lock pauses");

    // One click on Resume closes the panel and captures the mouse again.
    let resume = rt.find("pause-resume").expect("the pause panel is up");
    rt.pointer_down(resume.0, resume.1);
    rt.pointer_up(resume.0, resume.1);
    run(&mut rt, 0.2);
    assert!(!rt.state.overlays.paused);
    assert!(rt.pointer_locked(), "Resume captures the mouse again");
    let yaw = rt.state.game().player().yaw;
    rt.pointer_motion(-120.0, 0.0);
    run(&mut rt, 0.2);
    assert!(
        rt.state.game().player().yaw - yaw > 0.05,
        "and the view turns again"
    );
}

#[test]
fn the_home_screen_card_shows_only_when_asked_and_closes_for_good() {
    let mut rt = runtime();
    run(&mut rt, 0.2);
    assert!(rt.find("home-hint").is_none(), "not asked for: no card");

    let mut rt = runtime_with(|shell| shell.with_home_hint(true));
    run(&mut rt, 0.2);
    assert!(
        rt.find("home-hint").is_some(),
        "the card is up on the title"
    );
    rt.click("home-hint-close");
    run(&mut rt, 0.6);
    assert!(rt.find("home-hint").is_none(), "closed");
    assert!(!rt.state.overlays.home_hint);
    assert_eq!(
        rt.state.hud().phase,
        Phase::Title,
        "closing it does not start the game"
    );
}

#[test]
fn the_home_screen_card_leaves_with_the_title_and_does_not_return() {
    let mut rt = runtime_with(|shell| shell.with_home_hint(true));
    run(&mut rt, 0.2);
    rt.key(KeyEvent::from(Key::Enter));
    run(&mut rt, f64::from(crate::title::GLIDE_SECONDS) + 0.5);
    assert_eq!(rt.state.hud().phase, Phase::Playing);
    assert!(rt.find("home-hint").is_none());
    assert!(!rt.state.overlays.home_hint, "offered once per visit");
}

#[test]
fn n_steps_through_what_the_narrator_may_do() {
    let mut rt = runtime();
    // Not on the title.
    rt.key(typed("n"));
    assert_eq!(rt.state.settings.narration, Narration::Voice);
    rt.key(KeyEvent::from(Key::Enter));
    // Long enough for the first line of the game.
    run(&mut rt, f64::from(crate::title::GLIDE_SECONDS) + 7.6);
    let said = rt.state.hud().subtitle.expect("it has begun to speak");
    assert_eq!(said.text, "You're early. Or it's very late.");
    assert!(rt.find(said.id).is_some(), "and it is written down");

    for next in [Narration::Subtitles, Narration::Off, Narration::Voice] {
        rt.key(typed("n"));
        run(&mut rt, 0.8);
        assert_eq!(rt.state.settings.narration, next);
        assert!(rt.state.hud().toasts.iter().any(|t| t.text == next.told()));
        assert_eq!(rt.find(said.id).is_some(), next != Narration::Off);
    }

    // And the pause panel has the same three.
    rt.key(KeyEvent::from(Key::Escape));
    run(&mut rt, 0.5);
    rt.click("set-silent");
    run(&mut rt, 0.2);
    assert_eq!(rt.state.settings.narration, Narration::Off);
}
