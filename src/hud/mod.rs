//! The HUD, written in Rune and drawn over the Relic scene.
//!
//! The view is a pure function of [`HudModel`] (what exists and what it says) with a handful
//! of [`HudLive`] bindings for what moves every frame. Rune owns all the motion: elements
//! enter and leave on their transitions when the model changes, and nothing here keeps time.
//!
//! The HUD is laid out on a canvas [`theme::CANVAS_H`] points tall and scaled to the window,
//! so it keeps its proportions at any size, as a game's HUD should. On a short window (a phone
//! held sideways) the canvas shrinks less than the window does, so lettering stays readable,
//! and everything keeps clear of the screen's notch and rounded corners ([`Layout`]).

pub mod demo;
pub mod field;
pub mod icon;
pub mod install;
pub mod model;
pub mod narration;
pub mod overlay;
pub mod pins;
pub mod settings;
pub mod stats;
pub mod strip;
pub mod theme;
pub mod touch;
pub mod viewer;

use rune::{El, Transition, el};

use crate::app::shell::Host;
use crate::goggles::Viewer;
use crate::hud_state::{Chapter, Phase};
use model::{Device, HudLive, HudModel};
use theme::{CANVAS_H, DRIFT, GLIDE, GLIDE_EXIT, MARGIN};

/// Canvas height below which the HUD is laid out for a small screen: the pause panel folds
/// into two columns.
const COMPACT_H: f32 = 600.0;
/// The smallest a touch target may be drawn, in the window's points (Apple's and Google's
/// guidance is 44 to 48).
pub const MIN_TOUCH: f32 = 44.0;

/// Points per canvas unit for a window `height` points tall. A window as tall as the canvas or
/// taller scales it exactly; a shorter one scales it by less than its height shrinks, so a
/// phone held sideways (about 390 points tall) still letters the HUD at a readable size.
pub fn scale_for(height: f32) -> f32 {
    let height = height.max(1.0);
    if height >= CANVAS_H {
        height / CANVAS_H
    } else {
        0.55 + 0.45 * height / CANVAS_H
    }
}

/// Where the HUD's canvas sits in the window.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Layout {
    /// Size of the canvas, in its own units.
    pub size: [f32; 2],
    /// Window points per canvas unit.
    pub scale: f32,
    /// The window's safe-area insets (notch, rounded corners, home indicator) in canvas units,
    /// `[top, right, bottom, left]`. Zero on a desktop.
    pub safe: [f32; 4],
    /// A small screen: some elements fold up.
    pub compact: bool,
    /// Taller than wide.
    pub portrait: bool,
}

impl Layout {
    /// The canvas for a window `window` points in size with safe-area insets `safe` (points,
    /// `[top, right, bottom, left]`).
    pub fn new(window: (f32, f32), safe: [f32; 4]) -> Self {
        let (w, h) = (window.0.max(1.0), window.1.max(1.0));
        let scale = scale_for(h);
        let size = [w / scale, h / scale];
        Self {
            size,
            scale,
            safe: safe.map(|inset| inset.max(0.0) / scale),
            compact: size[1] < COMPACT_H,
            portrait: h > w,
        }
    }

    /// `units` canvas units, or more if that would draw smaller than a finger.
    pub fn thumb(&self, units: f32) -> f32 {
        units.max(MIN_TOUCH / self.scale)
    }
}

/// Size of the HUD's canvas, in its own units, for a window `window` points in size.
pub fn canvas_size(window: (f32, f32)) -> [f32; 2] {
    Layout::new(window, [0.0; 4]).size
}

/// The whole HUD on `layout`.
///
/// `H` is the app state the pause panel's and the touch controls' buttons act on.
pub fn view<H: Host>(model: &HudModel, live: &HudLive, layout: &Layout) -> El {
    let [width, height] = layout.size;
    let touch = model.overlays.device == Device::Touch;
    let mut canvas = el()
        .key("hud")
        .absolute(0.0, 0.0)
        .size(width, height)
        .origin(0.0, 0.0)
        .scale(layout.scale)
        .child(play_layer(model, live, layout));
    if touch && !model.overlays.paused {
        canvas = canvas.child(touch::controls::<H>(model, live, layout));
    }
    if model.click_to_look && !touch {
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
            model.overlays.device,
            &model.quality,
            &model.settings,
            model.resume_captures,
            layout,
        ));
    }
    if model.overlays.home_hint && model.phase == Phase::Title && !model.overlays.paused {
        canvas = canvas.child(install::card::<H>(layout));
    }
    if touch && layout.portrait {
        canvas = canvas.child(touch::sideways(layout));
    }
    canvas
}

/// Everything that is only looked at: the pointer passes through it.
fn play_layer(model: &HudModel, live: &HudLive, layout: &Layout) -> El {
    let [width, height] = layout.size;
    let [safe_top, safe_right, safe_bottom, safe_left] = layout.safe;
    let touch = model.overlays.device == Device::Touch;
    let full = |key: &'static str| {
        el().key(key)
            .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
    };
    let mut layer = full("hud-play").inert();
    let in_play = matches!(model.phase, Phase::Playing | Phase::Riding);

    if in_play {
        // No way on while the last look is still to be had: the slide is shut.
        let shut = model.quiet || model.story.0 == Chapter::Home;
        if let Some(to) = model.exit_to.filter(|_| !shut) {
            layer = layer.child(pins::exit_marker(to, live));
        }
        for (slot, marker) in model.markers.iter().enumerate() {
            if let Some(label) = *marker {
                layer = layer.child(pins::target_label(slot, label, live));
            }
        }
    }

    if in_play && model.reticle && !model.bare {
        let half = 20.0;
        layer = layer.child(
            el().key("reticle-anchor")
                .absolute(width / 2.0 - half, height / 2.0 - half)
                .child(field::reticle(model.prompt, live)),
        );
    }
    if in_play
        && let Some(prompt) = model.prompt
        && prompt.wheel.is_some_and(|wheel| wheel.held)
    {
        // A wheel with a hand on it is worth more than words over it.
        if prompt.holds {
            layer = layer.child(
                el().key("progress-anchor")
                    .absolute(
                        (width - field::HOLD_WIDTH) / 2.0,
                        height / 2.0 + field::WHEEL_RADIUS + 14.0,
                    )
                    .child(field::progress(live)),
            );
        }
    } else if in_play && let Some(prompt) = model.prompt {
        layer = layer.child(
            el().key("prompt-anchor")
                .absolute(
                    width / 2.0 + 30.0 - field::PROMPT_PAD.0 + 4.0,
                    height / 2.0 - 12.0 - field::PROMPT_PAD.1,
                )
                .child(field::prompt(
                    prompt,
                    live,
                    model.overlays.device,
                    width / 2.0 - 2.0 * field::PROMPT_PAD.0 - 50.0,
                )),
        );
    }

    let told = !model.objective.is_empty() || model.hint.is_some();
    if in_play && told && model.fresh {
        // A shade at the head of the frame: what is new must hold against a bright sky.
        layer = layer.child(
            el().key("head-shade")
                .pin(Some(0.0), Some(0.0), Some(0.0), None)
                .h(if model.hint.is_some() { 190.0 } else { 150.0 } + safe_top)
                .linear_gradient(
                    0.0,
                    [
                        (0.0, theme::ink(0.0)),
                        (0.55, theme::ink(0.26)),
                        (1.0, theme::ink(0.6)),
                    ],
                )
                .transition(Transition::opacity())
                .transition_motion(DRIFT, theme::DRIFT_EXIT),
        );
    }
    if in_play && !model.objective.is_empty() {
        layer = layer.child(
            el().key("objective-anchor")
                .absolute(MARGIN + safe_left, MARGIN - 4.0 + safe_top)
                .child(field::objective(model.objective, model.fresh)),
        );
    }
    if in_play && let Some(line) = model.hint {
        // Right under the objective, which is as large as when it was news.
        let under = if model.objective.is_empty() { 0.0 } else { field::OBJECTIVE_HIGH };
        layer = layer.child(
            el().key("hint-anchor")
                .absolute(MARGIN + safe_left, MARGIN - 4.0 + under + safe_top)
                .child(field::hint(line, model.overlays.device)),
        );
    }

    if let Some((_, Chapter::Farewell)) = model.card {
        // The last card leaves the picture to the evening and stands in its corner.
        layer = layer.child(
            el().key("end-shade")
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(260.0 + safe_bottom)
                .linear_gradient(
                    std::f32::consts::PI,
                    [
                        (0.0, theme::ink(0.0)),
                        (0.6, theme::ink(0.24)),
                        (1.0, theme::ink(0.5)),
                    ],
                )
                .transition(Transition::opacity())
                .transition_motion(DRIFT, theme::DRIFT_EXIT),
        );
        layer = layer.child(
            el().key("card-anchor")
                .pin(
                    Some(MARGIN + 12.0 + safe_left),
                    None,
                    None,
                    Some(MARGIN + 18.0 + safe_bottom),
                )
                .child(field::end_card()),
        );
    } else if let Some(card) = model.card {
        let (from_top, dark) = (0.2, 0.36);
        // A band of shade behind the card, feathered out above and below.
        layer = layer.child(
            el().key("card-shade")
                .pin(Some(0.0), Some(height * from_top - 70.0), Some(0.0), None)
                .h(280.0)
                .linear_gradient(
                    std::f32::consts::PI,
                    [
                        (0.0, theme::ink(0.0)),
                        (0.35, theme::ink(dark)),
                        (0.65, theme::ink(dark)),
                        (1.0, theme::ink(0.0)),
                    ],
                )
                .transition(Transition::opacity())
                .transition_motion(DRIFT, theme::DRIFT_EXIT),
        );
        layer = layer.child(
            el().key("card-anchor")
                .pin(Some(0.0), Some(height * from_top), Some(0.0), None)
                .center()
                .child(field::title_card(card, model.story.1)),
        );
    }

    // Home, and the goggles are off: the one thing left to do, once the room's name has gone.
    if model.phase == Phase::Playing
        && model.story.0 == Chapter::Home
        && model.viewer == Viewer::Now
        && model.card.is_none()
        && !model.quiet
        && !model.bare
    {
        layer = layer.child(
            el().key("call-anchor")
                .pin(Some(0.0), Some(height * 0.27), Some(0.0), None)
                .center()
                .child(viewer::call(model.overlays.device, model.story.0)),
        );
    }

    let strip_foot = 30.0 + safe_bottom;
    let words_foot = strip_foot + strip::HEIGHT + 26.0;
    if in_play && model.strip {
        // A soft shade at the foot of the frame, so the strip reads over any floor.
        layer = layer.child(
            el().key("foot-shade")
                .pin(Some(0.0), None, Some(0.0), Some(0.0))
                .h(150.0 + safe_bottom)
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
                .absolute(
                    (width - strip::WIDTH) / 2.0,
                    height - strip_foot - strip::HEIGHT,
                )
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
                    Some(words_foot + if model.raised { narration::HEIGHT } else { 0.0 }),
                )
                .center()
                .child(field::toasts(&model.toasts)),
        );
        // What the narrator says, clear of the strip and of the toasts.
        let mut words = el()
            .key("subtitle-anchor")
            .pin(Some(0.0), None, Some(0.0), Some(words_foot))
            .center();
        if let Some(line) = model.subtitle {
            words = words.child(narration::subtitle(line, width));
        }
        layer = layer.child(words);
    }
    // On a touchscreen the thumbs own the lower corners: the carried chip moves up under the
    // objective.
    if in_play && let Some(item) = model.carrying {
        let chip = field::carried(item, model.overlays.device);
        layer = layer.child(if touch {
            el().key("carried-anchor")
                .absolute(MARGIN + safe_left, MARGIN + 78.0 + safe_top)
                .child(chip)
        } else {
            el().key("carried-anchor")
                .pin(
                    Some(MARGIN + safe_left),
                    None,
                    None,
                    Some(MARGIN - 6.0 + safe_bottom),
                )
                .child(chip)
        });
    }

    if model.overlays.stats {
        // On a touchscreen the pause button holds the corner: the plate sits below it.
        let below = if touch { touch::PAUSE_SIZE + 14.0 } else { 0.0 };
        layer = layer.child(
            el().key("stats-anchor")
                .pin(
                    None,
                    Some(MARGIN - 8.0 + safe_top + below),
                    Some(MARGIN - 8.0 + safe_right),
                    None,
                )
                .transition(Transition::opacity())
                .transition_motion(GLIDE, GLIDE_EXIT)
                .child(stats::plate_view(live)),
        );
    }

    // The key does nothing during a ride, so there is no reminder of it then.
    if (model.viewer == Viewer::Then || model.phase == Phase::Playing)
        && in_play
        && !model.bare
        && let Some(corner) = viewer::corner(
            model.viewer,
            (model.phase == Phase::Playing && !model.fixed).then_some((model.turns_to, model.leads_to)),
            model.overlays.device,
            model.story.0,
        )
    {
        // Left of the pause button on a touchscreen, and under the statistics.
        let beside = if touch { touch::PAUSE_SIZE + 18.0 } else { 0.0 };
        let below = if model.overlays.stats { 330.0 } else { 0.0 };
        // The lettering is in the picture, and the picture is curved.
        let inset = if model.viewer == Viewer::Then {
            34.0
        } else {
            0.0
        };
        layer = layer.child(
            el().key("viewer-anchor")
                .pin(
                    None,
                    Some(MARGIN + safe_top + below),
                    Some(MARGIN + 8.0 + safe_right + beside + inset),
                    None,
                )
                .child(corner),
        );
    }

    if matches!(model.phase, Phase::Title | Phase::Starting) {
        layer = layer.child(overlay::title(
            model.title_prompt,
            live,
            model.overlays.device,
        ));
    }
    layer
}
