//! The two full-window overlays: the title prompt under the 3D logo, and the pause panel.

use rune::{El, Shadow, Spring, Transition, Tx, col, el, row, text};

use crate::hud::theme::{DRIFT, GLIDE, GLIDE_EXIT, SETTLE, SETTLE_EXIT};

use crate::app::shell::Host;
use crate::hud::Layout;
use crate::hud::model::{Device, HudLive, QualityView, SettingsView};
use crate::hud::settings::{PauseTab, SETTINGS_BODY_W, settings_body};
use crate::hud::theme::{
    Halo, body, brass, cap, cream, enamel, ink, label, plate_shadow, rule, sign, verdigris,
};
use crate::quality::{QualityPreset, TemporalAa};

/// The title overlay: the prompt and the credits line, low in the frame so the logo in the
/// scene keeps the middle. It fades with the game's title fade. For a controller or a
/// touchscreen (`device`) the prompt names its button or a tap instead of the game's
/// "Press Enter".
pub fn title(prompt: &'static str, live: &HudLive, device: Device) -> El {
    let prompt = match device {
        Device::Keys => prompt,
        Device::Pad => "Press A",
        Device::Touch => "Tap to start",
    };
    let prompt_line = row()
        .items_center()
        .gap(16.0)
        .live_opacity(&live.breath)
        .child(rule(44.0))
        .child(
            text(prompt.to_uppercase())
                .font(sign(15.0, 600.0))
                .color(cream(1.0))
                .halo(),
        )
        .child(rule(44.0));
    let credits = row()
        .items_center()
        .gap(10.0)
        .child(
            text("RELIC ENGINE")
                .font(label(10.0))
                .color(brass(1.0))
                .halo(),
        )
        .child(text("+").font(label(10.0)).color(cream(0.7)).halo())
        .child(text("RUNE UI").font(label(10.0)).color(brass(1.0)).halo());
    el().key("title")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .transition(Transition::opacity())
        .transition_motion(DRIFT, DRIFT)
        .live_opacity(&live.title)
        .child(
            // A soft shade at the foot of the frame so the lettering holds over a bright scene.
            el().pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(300.0)
                .linear_gradient(
                    std::f32::consts::PI,
                    [(0.0, ink(0.0)), (0.55, ink(0.34)), (1.0, ink(0.72))],
                ),
        )
        .child(
            col()
                .pin(Some(0.0), None, Some(0.0), Some(64.0))
                .items_center()
                .gap(30.0)
                .child(prompt_line)
                .child(credits),
        )
}

const CONTROLS: [(&[&str], &str); 13] = [
    (&["W", "A", "S", "D"], "Walk"),
    (&["SHIFT"], "Run"),
    (&["SPACE"], "Jump"),
    (&["E", "CLICK"], "Use, pick up, ride (hold to turn)"),
    (&["Q"], "Put down"),
    (&["RIGHT CLICK"], "Throw"),
    (&["F"], "Torch"),
    (&["V"], "Then and now, once found"),
    (&["H"], "Puzzle hints"),
    (&["M"], "Sound"),
    (&["N"], "Narrator: voice, subtitles, off"),
    (&["F1"], "Render statistics"),
    (&["F5"], "Start again"),
];

/// The same list for a game controller (Xbox names), shown when it was used last.
const PAD_CONTROLS: [(&[&str], &str); 12] = [
    (&["LS"], "Walk, click to run"),
    (&["RS"], "Look"),
    (&["LT"], "Run"),
    (&["Y"], "Jump"),
    (&["A"], "Use, pick up, ride (hold to turn)"),
    (&["B"], "Put down"),
    (&["RT"], "Throw"),
    (&["X"], "Torch"),
    (&["RB"], "Then and now, once found"),
    (&["D-PAD ↑"], "Puzzle hints"),
    (&["D-PAD ↓"], "Sound"),
    (&["VIEW"], "Render statistics"),
];

/// The same list for a touchscreen.
const TOUCH_CONTROLS: [(&[&str], &str); 8] = [
    (&["LEFT THUMB"], "Walk, push past the ring to run"),
    (&["RIGHT THUMB"], "Drag to look"),
    (&["USE"], "Use, pick up, ride (hold to turn)"),
    (&["DROP"], "Put down"),
    (&["THROW"], "Throw"),
    (&["JUMP"], "Jump"),
    (&["TORCH"], "Torch"),
    (&["1988"], "Then and now, once found"),
];

/// Quit, in the window. A browser tab cannot be closed by its page, so the web build has none.
fn quit_button<H: Host>() -> Option<El> {
    if cfg!(target_arch = "wasm32") {
        return None;
    }
    Some(button("pause-quit", "Quit", false, 38.0).on_press(|_: &mut H, tx: &mut Tx| tx.quit()))
}

/// Resume. With `captures` it also asks for the pointer lock, so its click captures the mouse
/// again as it closes the panel. `height` is the button's.
fn resume_button<H: Host>(captures: bool, height: f32) -> El {
    let resume = button("pause-resume", "Resume", true, height).on_press(|h: &mut H| {
        if let Some(s) = h.shell_mut() {
            s.resume();
        }
    });
    if captures {
        crate::app::window::look_lock::<H>(resume)
    } else {
        resume
    }
}

/// A button on the pause panel, `height` tall. `primary` is the one Return presses.
fn button(key: &'static str, words: &'static str, primary: bool, height: f32) -> El {
    let face = row()
        .key(key)
        .size(164.0, height)
        .center()
        .radius(3.0)
        .focusable(true)
        .role("button")
        .label(words)
        .press_scale(0.97)
        .focus_ring(2.0, 2.0, verdigris(1.0))
        .motion(SETTLE);
    let lettering = text(words.to_uppercase()).font(sign(11.5, 700.0));
    if primary {
        face.fill(cream(0.96))
            .hover_fill(cream(1.0))
            .border(1.0, brass(1.0))
            .box_shadow(Shadow {
                y: 2.0,
                blur: 0.0,
                color: ink(0.6),
                ..Shadow::default()
            })
            .default_button()
            .autofocus()
            .child(lettering.color(enamel(1.0)))
    } else {
        face.fill(ink(0.0))
            .hover_fill(cream(0.1))
            .border(1.0, brass(0.6))
            .hover_border(brass(1.0))
            .child(lettering.color(cream(0.92)))
    }
}

/// Focus keys of the quality buttons, in their order on the panel.
pub const QUALITY_KEYS: [&str; 4] = [
    "quality-low",
    "quality-balanced",
    "quality-high",
    "quality-auto",
];

/// What a quality button picks: a preset, or `None` for automatic.
pub const QUALITY_CHOICES: [Option<QualityPreset>; 4] = [
    Some(QualityPreset::Low),
    Some(QualityPreset::Balanced),
    Some(QualityPreset::High),
    None,
];

/// Focus keys of the temporal anti-aliasing switches, in their order on the panel.
pub const TEMPORAL_KEYS: [&str; 2] = ["quality-taa", "quality-upscaling"];

/// What a temporal switch does to the choice when pressed: TAA on or off (taking upscaling
/// with it), upscaling on (turning TAA on too) or off.
pub const TEMPORAL_TOGGLES: [fn(TemporalAa) -> TemporalAa; 2] =
    [TemporalAa::toggle_taa, TemporalAa::toggle_upscaling];

fn tab_button<H: Host>(key: &'static str, words: &'static str, tab: PauseTab, active: bool) -> El {
    let face = row()
        .key(key)
        .size(136.0, 28.0)
        .center()
        .radius(3.0)
        .focusable(true)
        .role("button")
        .label(words)
        .press_scale(0.97)
        .focus_ring(2.0, 2.0, verdigris(1.0))
        .motion(SETTLE)
        .on_press(move |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.set_pause_tab(tab);
            }
        });
    let lettering = text(words.to_uppercase()).font(sign(10.0, 700.0));
    if active {
        face.fill(cream(0.96))
            .border(1.0, brass(1.0))
            .child(lettering.color(enamel(1.0)))
    } else {
        face.fill(ink(0.0))
            .hover_fill(cream(0.1))
            .border(1.0, brass(0.45))
            .hover_border(brass(1.0))
            .child(lettering.color(cream(0.85)))
    }
}

/// The pause & settings overlay: tabbed between live Settings (Graphics, Controls & Audio) and
/// the control reference for `device`, over the live scene blurred and dimmed.
pub fn pause<H: Host>(
    device: Device,
    quality: &QualityView,
    settings: &SettingsView,
    resume_captures: bool,
    layout: &Layout,
) -> El {
    let touch = device == Device::Touch;
    let list: &[(&[&str], &str)] = match device {
        Device::Keys => &CONTROLS,
        Device::Pad => &PAD_CONTROLS,
        Device::Touch => &TOUCH_CONTROLS,
    };
    let controls = col()
        .w(440.0)
        .gap(6.0)
        .children(list.iter().map(|(keys, what)| {
            row()
                .h(26.0)
                .items_center()
                .justify_between()
                .gap(16.0)
                .child(text(*what).font(body(14.0, 450.0)).color(cream(0.92)))
                .child(
                    row()
                        .gap(5.0)
                        .children(keys.iter().map(|key| cap(key, device))),
                )
        }));
    let compact = layout.compact;
    let button_h = if compact {
        32.0
    } else if touch {
        layout.thumb(36.0)
    } else {
        36.0
    };
    let heading = row()
        .w_full()
        .items_center()
        .justify_between()
        .child(
            col()
                .gap(2.0)
                .child(text("SLIDEPARK").font(label(9.5)).color(brass(1.0)))
                .child(
                    text("PAUSED")
                        .font(sign(if compact { 18.0 } else { 22.0 }, 560.0))
                        .color(cream(1.0)),
                ),
        )
        .child(
            row()
                .gap(8.0)
                .child(tab_button::<H>(
                    "tab-settings",
                    "Settings",
                    PauseTab::Settings,
                    settings.tab == PauseTab::Settings,
                ))
                .child(tab_button::<H>(
                    "tab-controls",
                    "Controls",
                    PauseTab::Controls,
                    settings.tab == PauseTab::Controls,
                )),
        );
    let buttons = row()
        .gap(12.0)
        .justify_center()
        .children(quit_button::<H>())
        .child(resume_button::<H>(resume_captures, button_h));
    let rule_line = || el().h(1.0).fill(brass(0.3));
    let content = match settings.tab {
        PauseTab::Settings => settings_body::<H>(quality, settings, touch, layout),
        PauseTab::Controls => row().w_full().justify_center().child(controls),
    };
    let mut foot = col().gap(if compact { 6.0 } else { 10.0 }).child(buttons);
    if !touch {
        foot = foot.child(
            row()
                .justify_center()
                .items_center()
                .gap(8.0)
                .child(cap(if device == Device::Pad { "B" } else { "ESC" }, device))
                .child(
                    text("returns to the park · , opens settings")
                        .font(body(11.5, 420.0))
                        .color(cream(0.6)),
                ),
        );
    }
    let pad = if compact { 12.0 } else { 24.0 };
    let panel_w = SETTINGS_BODY_W + pad * 2.0 + 2.0;
    let body = col()
        .w_full()
        .padding(pad)
        .gap(if compact { 8.0 } else { 14.0 })
        .child(heading)
        .child(rule_line())
        .child(content)
        .child(rule_line())
        .child(foot);
    let panel = col()
        .key("pause-panel")
        .w(panel_w)
        .radius(4.0)
        .fill(enamel(0.92))
        .border(1.0, brass(0.55))
        .box_shadow(Shadow {
            y: 18.0,
            blur: 60.0,
            color: ink(0.6),
            ..plate_shadow()
        })
        .modal_trap()
        .transition(
            Transition::offset(0.0, 16.0)
                .combined(Transition::scale(0.98))
                .combined(Transition::opacity()),
        )
        .transition_motion(Spring::new(0.42, 0.12), GLIDE_EXIT)
        .child(body);
    el().key("pause")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .backdrop_blur(9.0)
        .fill(ink(0.46))
        .transition(Transition::opacity())
        .transition_motion(GLIDE, SETTLE_EXIT)
        .child(panel)
}
