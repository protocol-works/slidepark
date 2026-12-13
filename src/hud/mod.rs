//! The HUD, written in Rune and drawn over the Relic scene.
//!
//! The view is a pure function of [`HudModel`] (what exists and what it says) with a handful
//! of [`HudLive`] bindings for what moves every frame. Rune owns all the motion: elements
//! enter and leave on their transitions when the model changes, and nothing here keeps time.
//!
//! The HUD is laid out on a canvas [`theme::CANVAS_H`] points tall and scaled to the window,
//! so it keeps its proportions at any size, as a game's HUD should.

pub mod demo;
pub mod field;
pub mod model;
pub mod overlay;
pub mod pins;
pub mod stats;
pub mod strip;
pub mod theme;

use rune::{El, Transition, el};

use crate::app::shell::Host;
use crate::hud_state::Phase;
use model::{HudLive, HudModel};
use theme::{CANVAS_H, DRIFT, GLIDE, GLIDE_EXIT, MARGIN};

/// Size of the HUD's canvas, in its own points, for a view of the given aspect ratio.
pub fn canvas_size(aspect: f32) -> [f32; 2] {
    [CANVAS_H * aspect.max(0.1), CANVAS_H]
}

/// The whole HUD for a window `window` points in size.
///
/// `H` is the app state the pause panel's buttons act on.
pub fn view<H: Host>(model: &HudModel, live: &HudLive, window: (f32, f32)) -> El {
    let scale = (window.1 / CANVAS_H).max(0.05);
    let [width, height] = canvas_size(window.0 / window.1.max(1.0));
    let mut canvas = el()
        .key("hud")
        .absolute(0.0, 0.0)
        .size(width, height)
        .origin(0.0, 0.0)
        .scale(scale)
        .child(play_layer(model, live, [width, height]));
    if model.click_to_look {
        canvas = canvas.child(
            el().key("click-to-look")
                .absolute(0.0, height * 0.5 + 34.0)
                .w(width)
                .center()
                .inert()
                .transition(Transition::opacity())
                .transition_motion(GLIDE, GLIDE_EXIT)
                .child(theme::caption("CLICK TO LOOK AROUND")),
        );
    }
    if model.overlays.paused {
        canvas = canvas.child(overlay::pause::<H>(
            model.overlays.pad,
            &model.quality,
            model.resume_captures,
        ));
    }
    canvas
}

/// Everything that is only looked at: the pointer passes through it.
fn play_layer(model: &HudModel, live: &HudLive, [width, height]: [f32; 2]) -> El {
    let full = |key: &'static str| {
        el().key(key)
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    };
    let mut layer = full("hud-play").inert();
    let in_play = matches!(model.phase, Phase::Playing | Phase::Riding);

    if in_play {
        if let Some(to) = model.exit_to {
            layer = layer.child(pins::exit_marker(to, live));
        }
        for (slot, marker) in model.markers.iter().enumerate() {
            if let Some(label) = *marker {
                layer = layer.child(pins::target_label(slot, label, live));
            }
        }
    }

    if in_play && model.reticle {
        let half = 20.0;
        layer = layer.child(
            el().key("reticle-anchor")
                .absolute(width / 2.0 - half, height / 2.0 - half)
                .child(field::reticle(model.prompt)),
        );
    }
    if in_play && let Some(prompt) = model.prompt {
        layer = layer.child(
            el().key("prompt-anchor")
                .absolute(width / 2.0 + 30.0, height / 2.0 - 12.0)
                .child(field::prompt(prompt, live, model.overlays.pad)),
        );
    }

    if in_play && !model.objective.is_empty() {
        // A shade at the head of the frame: the objective must hold against a bright sky.
        layer = layer.child(
            el().key("head-shade")
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .h(150.0)
                .linear_gradient(
                    0.0,
                    [
                        (0.0, theme::ink(0.0)),
                        (0.55, theme::ink(0.26)),
                        (1.0, theme::ink(0.6)),
                    ],
                )
                .transition(Transition::opacity())
                .transition_motion(DRIFT, GLIDE_EXIT),
        );
        layer = layer.child(
            el().key("objective-anchor")
                .absolute(MARGIN, MARGIN - 4.0)
                .child(field::objective(model.objective)),
        );
    }

    if let Some(zone) = model.card {
        // A band of shade behind the card, feathered out above and below.
        layer = layer.child(
            el().key("card-shade")
                .pin(Some(0.0), Some(height * 0.2 - 70.0), Some(0.0), None)
                .h(280.0)
                .linear_gradient(
                    std::f32::consts::PI,
                    [
                        (0.0, theme::ink(0.0)),
                        (0.35, theme::ink(0.36)),
                        (0.65, theme::ink(0.36)),
                        (1.0, theme::ink(0.0)),
                    ],
                )
                .transition(Transition::opacity())
                .transition_motion(DRIFT, theme::DRIFT_EXIT),
        );
        layer = layer.child(
            el().key("card-anchor")
                .pin(Some(0.0), Some(height * 0.2), Some(0.0), None)
                .center()
                .child(field::title_card(zone)),
        );
    }

    if in_play {
        // A soft shade at the foot of the frame, so the strip reads over any floor.
        layer = layer.child(
            el().key("foot-shade")
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(150.0)
                .linear_gradient(
                    std::f32::consts::PI,
                    [
                        (0.0, theme::ink(0.0)),
                        (0.6, theme::ink(0.3)),
                        (1.0, theme::ink(0.62)),
                    ],
                )
                .transition(Transition::opacity())
                .transition_motion(DRIFT, GLIDE_EXIT),
        );
        layer = layer.child(
            el().key("strip-anchor")
                .absolute((width - strip::WIDTH) / 2.0, height - 30.0 - strip::HEIGHT)
                .transition(Transition::offset(0.0, 12.0).combined(Transition::opacity()))
                .transition_motion(DRIFT, GLIDE_EXIT)
                .child(strip::strip(model, live)),
        );
    }
    if !model.toasts.is_empty() || in_play {
        layer = layer.child(
            el().key("toast-anchor")
                .pin(
                    Some(0.0),
                    None,
                    Some(0.0),
                    Some(30.0 + strip::HEIGHT + 26.0),
                )
                .center()
                .child(field::toasts(&model.toasts)),
        );
    }
    if in_play && let Some(item) = model.carrying {
        layer = layer.child(
            el().key("carried-anchor")
                .pin(Some(MARGIN), None, None, Some(MARGIN - 6.0))
                .child(field::carried(item, model.overlays.pad)),
        );
    }

    if model.overlays.stats {
        layer = layer.child(
            el().key("stats-anchor")
                .pin(None, Some(MARGIN - 8.0), Some(MARGIN - 8.0), None)
                .transition(Transition::opacity())
                .transition_motion(GLIDE, GLIDE_EXIT)
                .child(stats::plate_view(live)),
        );
    }

    if matches!(model.phase, Phase::Title | Phase::Starting) {
        layer = layer.child(overlay::title(model.title_prompt, live, model.overlays.pad));
    }
    layer
}
