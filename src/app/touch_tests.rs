//! The touchscreen driven through Rune's headless runtime: real touch events with their own
//! finger ids, the real view and its on-screen buttons, no GPU.

use rune::{Env, Key, KeyEvent, Runtime, TouchPhase};

use crate::app::shell::Shell;
use crate::app::window;
use crate::bake::BakeQuality;
use crate::game::Game;
use crate::hud::model::Device;
use crate::hud_state::Phase;
use crate::quality::QualityMode;
use crate::world::{LoadOptions, World};

const FRAME: f64 = 1.0 / 60.0;
/// A phone held sideways, in points.
const PHONE: (f32, f32) = (844.0, 390.0);

fn runtime(size: (f32, f32)) -> Runtime<Shell> {
    let world = World::load(&LoadOptions {
        quality: BakeQuality::Off,
        cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
        only_zone: Some(0),
        only_link: None,
        ..LoadOptions::default()
    })
    .expect("the observatory builds");
    let game = Game::start_in_zone(world, 0)
        .expect("the observatory is loaded")
        .with_title();
    let mut rt = window::app(Shell::play(game, (1280, 720), None))
        .expect("the app")
        .headless_runtime(size, Env::default());
    rt.frame(0.0);
    rt
}

/// Runs `seconds` of frames, advancing the clock.
fn run(rt: &mut Runtime<Shell>, clock: &mut f64, seconds: f64) {
    for _ in 0..(seconds / FRAME).round() as usize {
        *clock += FRAME;
        rt.frame(FRAME);
    }
}

/// A tap: finger `id` down and up at `at`, a frame apart.
fn tap(rt: &mut Runtime<Shell>, clock: &mut f64, id: u64, at: (f32, f32)) {
    rt.touch(id, TouchPhase::Started, at.0, at.1, *clock);
    run(rt, clock, FRAME);
    rt.touch(id, TouchPhase::Ended, at.0, at.1, *clock);
    run(rt, clock, FRAME);
}

/// The phone, past the title: started by a tap on the scene.
fn started() -> (Runtime<Shell>, f64) {
    let mut rt = runtime(PHONE);
    let mut clock = 0.0;
    let middle = (PHONE.0 / 2.0, PHONE.1 / 2.0);
    tap(&mut rt, &mut clock, 1, middle);
    run(
        &mut rt,
        &mut clock,
        f64::from(crate::title::GLIDE_SECONDS) + 0.5,
    );
    assert_eq!(
        rt.state.hud().phase,
        Phase::Playing,
        "a tap leaves the title"
    );
    (rt, clock)
}

#[test]
fn a_tap_on_the_title_starts_and_switches_the_hud_to_touch() {
    let mut rt = runtime(PHONE);
    assert!(
        rt.find("touch-controls").is_none(),
        "no touch controls on a desktop"
    );
    let mut clock = 0.0;
    tap(&mut rt, &mut clock, 1, (420.0, 200.0));
    assert_eq!(rt.state.overlays.device, Device::Touch);
    run(&mut rt, &mut clock, 0.2);
    assert_eq!(rt.state.hud().phase, Phase::Starting);
    run(
        &mut rt,
        &mut clock,
        f64::from(crate::title::GLIDE_SECONDS) + 0.5,
    );
    assert!(rt.find("touch-controls").is_some());
    assert!(rt.find("touch-jump").is_some() && rt.find("touch-pause").is_some());
    assert!(
        rt.find("click-to-look").is_none(),
        "nothing asks for a mouse"
    );
}

#[test]
fn a_phone_shows_touch_from_the_start_and_a_key_switches_back() {
    let mut rt = runtime(PHONE);
    rt.set_touch_controls(true);
    let mut clock = 0.0;
    run(&mut rt, &mut clock, 0.1);
    assert_eq!(
        rt.state.overlays.device,
        Device::Touch,
        "the title says to tap before any finger lands"
    );
    // A keyboard on a tablet: keys again, and the on-screen controls go.
    rt.key(KeyEvent::from(Key::Enter));
    run(
        &mut rt,
        &mut clock,
        f64::from(crate::title::GLIDE_SECONDS) + 0.5,
    );
    assert_eq!(rt.state.overlays.device, Device::Keys);
    assert!(rt.find("touch-controls").is_none());
    // A finger brings them back.
    tap(&mut rt, &mut clock, 9, (700.0, 150.0));
    run(&mut rt, &mut clock, 0.3);
    assert_eq!(rt.state.overlays.device, Device::Touch);
    assert!(rt.find("touch-controls").is_some());
}

#[test]
fn the_left_thumb_walks_while_the_right_one_looks() {
    let (mut rt, mut clock) = started();
    let from = rt.state.game().player().eye();
    let yaw = rt.state.game().player().yaw;
    // Two fingers down at once: the stick on the left, the look drag on the right.
    rt.touch(1, TouchPhase::Started, 160.0, 300.0, clock);
    rt.touch(2, TouchPhase::Started, 620.0, 200.0, clock);
    run(&mut rt, &mut clock, FRAME);
    rt.touch(1, TouchPhase::Moved, 160.0, 240.0, clock);
    rt.touch(2, TouchPhase::Moved, 700.0, 200.0, clock);
    run(&mut rt, &mut clock, 1.0);
    let walked = rt.state.game().player().eye().distance(from);
    let turned = rt.state.game().player().yaw - yaw;
    assert!(walked > 1.0, "one second on the stick walked {walked} m");
    assert!(turned < -0.2, "dragging right turned right: {turned}");
    assert!(
        rt.state.live.stick_alpha.get() > 0.5,
        "the stick is drawn under the thumb"
    );

    // Lifting the stick's thumb stops the walk; the look finger is still down.
    rt.touch(1, TouchPhase::Ended, 160.0, 240.0, clock);
    run(&mut rt, &mut clock, 0.3);
    let at = rt.state.game().player().eye();
    run(&mut rt, &mut clock, 0.5);
    assert!(rt.state.game().player().eye().distance(at) < 0.05);
    let yaw = rt.state.game().player().yaw;
    rt.touch(2, TouchPhase::Moved, 640.0, 200.0, clock);
    run(&mut rt, &mut clock, 0.1);
    assert!(
        rt.state.game().player().yaw - yaw > 0.1,
        "dragging back turns back"
    );
    rt.touch(2, TouchPhase::Ended, 640.0, 200.0, clock);
    run(&mut rt, &mut clock, 0.1);
    assert!(rt.state.live.stick_alpha.get() < 0.5);
}

#[test]
fn the_buttons_jump_light_the_torch_and_hold_while_the_stick_walks() {
    let (mut rt, mut clock) = started();
    // Walk with one thumb, jump with the other.
    rt.touch(1, TouchPhase::Started, 160.0, 300.0, clock);
    run(&mut rt, &mut clock, FRAME);
    rt.touch(1, TouchPhase::Moved, 160.0, 250.0, clock);
    run(&mut rt, &mut clock, 0.3);
    let ground = rt.state.game().player().eye().y;
    let jump = rt.find("touch-jump").expect("the jump button is drawn");
    rt.touch(2, TouchPhase::Started, jump.0, jump.1, clock);
    let mut highest = ground;
    for _ in 0..20 {
        run(&mut rt, &mut clock, FRAME);
        highest = highest.max(rt.state.game().player().eye().y);
    }
    rt.touch(2, TouchPhase::Ended, jump.0, jump.1, clock);
    assert!(
        highest > ground + 0.1,
        "the button jumped: {ground} to {highest}"
    );
    let from = rt.state.game().player().eye();
    run(&mut rt, &mut clock, 0.5);
    assert!(
        rt.state.game().player().eye().distance(from) > 0.3,
        "the stick kept walking through the jump"
    );
    rt.touch(1, TouchPhase::Ended, 160.0, 250.0, clock);

    let torch = rt.find("touch-torch").expect("the torch button is drawn");
    let lit = rt.state.game().flashlight_on();
    tap(&mut rt, &mut clock, 3, torch);
    run(&mut rt, &mut clock, 0.1);
    assert_ne!(
        rt.state.game().flashlight_on(),
        lit,
        "the torch button switches it"
    );
    // Nothing to use, nothing carried: those buttons are not there.
    if rt.state.hud().prompt.is_none() {
        assert!(rt.find("touch-use").is_none());
    }
    assert!(rt.find("touch-drop").is_none() && rt.find("touch-throw").is_none());
}

#[test]
fn the_pause_button_and_the_panel_work_by_tap() {
    let (mut rt, mut clock) = started();
    let pause = rt.find("touch-pause").expect("the pause button is drawn");
    tap(&mut rt, &mut clock, 4, pause);
    run(&mut rt, &mut clock, 0.5);
    assert!(rt.state.overlays.paused && rt.find("pause-panel").is_some());
    assert!(
        rt.find("touch-controls").is_none(),
        "the panel takes the screen"
    );

    // The quality buttons and Resume answer taps.
    let low = rt.find("quality-low").expect("the quality section");
    tap(&mut rt, &mut clock, 5, low);
    run(&mut rt, &mut clock, 0.2);
    assert_eq!(rt.state.quality.mode(), QualityMode::Manual);
    assert_eq!(
        rt.state.quality.settings().preset(),
        Some(crate::quality::QualityPreset::Low)
    );
    let resume = rt.find("pause-resume").expect("Resume");
    tap(&mut rt, &mut clock, 6, resume);
    run(&mut rt, &mut clock, 0.5);
    assert!(
        !rt.state.overlays.paused,
        "Resume is a working button by tap"
    );
    assert!(!rt.pointer_locked(), "a tap locks no pointer");
    assert!(rt.find("touch-controls").is_some());
}

#[test]
fn a_phone_held_upright_pauses_behind_a_card() {
    let mut rt = runtime((PHONE.1, PHONE.0));
    let mut clock = 0.0;
    rt.set_touch_controls(true);
    run(&mut rt, &mut clock, 0.2);
    assert!(
        rt.find("sideways").is_some(),
        "the card asks for the phone to be turned"
    );
    rt.state.controls.start();
    run(
        &mut rt,
        &mut clock,
        f64::from(crate::title::GLIDE_SECONDS) + 0.5,
    );
    assert!(rt.state.overlays.paused, "play waits behind the card");
}

#[test]
fn the_use_button_presses_once_and_holds_until_the_finger_lifts() {
    use crate::app::touch::TouchButton;
    let (mut rt, _) = started();
    let shell = &mut rt.state;
    shell.touch_button(TouchButton::Use, TouchPhase::Started);
    let first = shell.controls.tick(crate::app::shell::TICK);
    assert!(first.interact && first.interact_held, "a press, held");
    let second = shell.controls.tick(crate::app::shell::TICK);
    assert!(
        !second.interact && second.interact_held,
        "held for the valve, pressed once"
    );
    shell.touch_button(TouchButton::Use, TouchPhase::Moved);
    assert!(shell.controls.tick(crate::app::shell::TICK).interact_held);
    shell.touch_button(TouchButton::Use, TouchPhase::Cancelled);
    assert!(!shell.controls.tick(crate::app::shell::TICK).interact_held);
    shell.touch_button(TouchButton::Throw, TouchPhase::Started);
    shell.touch_button(TouchButton::Drop, TouchPhase::Started);
    let input = shell.controls.tick(crate::app::shell::TICK);
    assert!(input.throw && input.drop);
    shell.touch_button(TouchButton::Drop, TouchPhase::Ended);
    assert!(
        !shell.controls.tick(crate::app::shell::TICK).drop,
        "one press per touch"
    );
}

#[test]
fn a_click_on_a_touch_button_presses_it_too() {
    let (mut rt, mut clock) = started();
    // A mouse on a touchscreen laptop, or a browser that sends a tap as a click.
    rt.click("touch-pause");
    run(&mut rt, &mut clock, 0.3);
    assert!(rt.state.overlays.paused);
}
