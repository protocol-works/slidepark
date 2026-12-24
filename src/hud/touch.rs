//! The touchscreen's controls as drawn: the floating stick under the left thumb, the buttons
//! under the right one, the pause button, and the card that asks for the phone to be turned
//! sideways.
//!
//! The buttons are enamel discs with brass rims, like the plates. Each takes its own finger
//! (`El::on_touch`), so a thumb can hold Use while the other walks; the stick and the look drag
//! are the scene's own fingers ([`crate::app::touch`]). Buttons that would do nothing now are
//! not drawn: Use only with a prompt, Drop and Throw only while carrying.

use rune::{El, Shadow, TouchEvent, TouchPhase, Transition, Tx, col, el, text};

use crate::app::shell::Host;
use crate::app::touch::{STICK_RADIUS, TouchButton};
use crate::goggles::{View, Viewer};
use crate::hud::Layout;
use crate::hud::model::{HudLive, HudModel};
use crate::hud::theme::{
    GLIDE, GLIDE_EXIT, MARGIN, body, brass, cream, enamel, ink, label, rule, sign,
};
use crate::hud_state::{Chapter, Phase};

/// Size of the pause button, in canvas units (drawn at least a finger wide).
pub const PAUSE_SIZE: f32 = 52.0;
/// Gap between the safe edge of the screen and the button cluster, in canvas units.
const CORNER: f32 = 24.0;

/// Where a button sits: its centre, from the cluster's corner (left and up are negative), and
/// its diameter, in canvas units. The largest, Use, sits right under the thumb.
const SPOTS: [(TouchButton, [f32; 2], f32); 6] = [
    (TouchButton::Use, [-48.0, -48.0], 96.0),
    (TouchButton::Jump, [-148.0, -34.0], 68.0),
    (TouchButton::Torch, [-40.0, -142.0], 60.0),
    (TouchButton::Goggles, [-40.0, -216.0], 60.0),
    (TouchButton::Drop, [-128.0, -122.0], 60.0),
    (TouchButton::Throw, [-212.0, -100.0], 60.0),
];

/// Element keys of the buttons, by [`TouchButton::index`].
pub const BUTTON_KEYS: [&str; TouchButton::ALL.len()] = [
    "touch-use",
    "touch-drop",
    "touch-throw",
    "touch-jump",
    "touch-torch",
    "touch-goggles",
    "touch-pause",
];

/// What the Use button says: the prompt's verb when it is short ("PICK UP", "TURN"), else its
/// first word ("Fit fuse in" says "FIT").
pub fn use_label(verb: &str) -> String {
    let short = if verb.chars().count() <= 8 {
        verb
    } else {
        verb.split_whitespace().next().unwrap_or(verb)
    };
    short.to_uppercase()
}

/// Whether `button` does anything in `model`'s state, and so is drawn.
pub fn shown(button: TouchButton, model: &HudModel) -> bool {
    let walking = model.phase == Phase::Playing;
    let in_play = matches!(model.phase, Phase::Playing | Phase::Riding);
    match button {
        TouchButton::Use => walking && model.prompt.is_some(),
        TouchButton::Drop | TouchButton::Throw => walking && model.carrying.is_some(),
        TouchButton::Jump => walking,
        TouchButton::Goggles => walking && model.viewer != Viewer::None,
        TouchButton::Torch | TouchButton::Pause => in_play,
    }
}

/// A finger on `button` went down, moved or lifted.
fn on_button<H: Host>(button: TouchButton) -> impl Fn(&mut H, TouchEvent, &mut Tx) -> bool {
    move |h: &mut H, event: TouchEvent, tx: &mut Tx| {
        let rebuild = h
            .shell_mut()
            .is_some_and(|s| s.touch_button(button, event.phase));
        if !rebuild {
            tx.live_only();
        }
        // The finger is the button's until it lifts.
        true
    }
}

/// A round button `size` across, centred at `at`, lettered `words`.
fn disc<H: Host>(
    button: TouchButton,
    at: [f32; 2],
    size: f32,
    words: El,
    live: &HudLive,
    dim: bool,
) -> El {
    el().key(BUTTON_KEYS[button.index()])
        .absolute(at[0] - size / 2.0, at[1] - size / 2.0)
        .size(size, size)
        .radius(size / 2.0)
        .center()
        .fill(enamel(if dim { 0.42 } else { 0.66 }))
        .border(1.5, brass(if dim { 0.45 } else { 0.9 }))
        .box_shadow(Shadow {
            y: 3.0,
            blur: 14.0,
            color: ink(0.55),
            ..Shadow::default()
        })
        .role("button")
        .live_scale(&live.pressed[button.index()])
        .transition(
            Transition::scale(0.6)
                .allow_small_scale()
                .combined(Transition::opacity()),
        )
        .transition_motion(GLIDE, GLIDE_EXIT)
        .on_touch(on_button::<H>(button))
        // A mouse or a pen on a touchscreen laptop, or a browser that sends the tap as a click:
        // a press and a release at once.
        .on_press(move |h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.touch_button(button, TouchPhase::Started);
                s.touch_button(button, TouchPhase::Ended);
            }
        })
        .child(words)
}

/// A button's lettering.
fn lettering(words: String, size: f32, dim: bool) -> El {
    text(words)
        .font(label(size))
        .color(cream(if dim { 0.55 } else { 1.0 }))
}

/// The pause button's two bars.
fn pause_glyph() -> El {
    let bar = || el().size(4.0, 15.0).radius(1.0).fill(cream(0.95));
    rune::row().gap(5.0).child(bar()).child(bar())
}

/// The stick: a faint ring where it rests, and the ring and knob under the thumb while one
/// holds it. Only looked at: the scene takes the fingers.
fn stick(live: &HudLive, layout: &Layout) -> El {
    let [_, height] = layout.size;
    let [_, _, safe_bottom, safe_left] = layout.safe;
    let r = STICK_RADIUS / layout.scale;
    let knob = r * 0.46;
    let ring = |key: &'static str| el().key(key).size(2.0 * r, 2.0 * r).radius(r).center();
    let rest_at = [MARGIN + safe_left, height - MARGIN - safe_bottom - 2.0 * r];
    let rest = ring("stick-rest")
        .absolute(rest_at[0], rest_at[1])
        .fill(ink(0.18))
        .border(1.5, cream(0.32))
        .live_opacity(&live.stick_rest)
        .child(
            el().size(knob, knob)
                .radius(knob / 2.0)
                .border(1.5, cream(0.32)),
        );
    let held = el()
        .key("stick")
        .pin(Some(0.0), Some(0.0), None, None)
        .size(0.0, 0.0)
        .live_offset(&live.stick_at)
        .live_opacity(&live.stick_alpha)
        .child(
            ring("stick-ring")
                .absolute(-r, -r)
                .fill(ink(0.28))
                .border(2.0, cream(0.7))
                .box_shadow(Shadow {
                    blur: 18.0,
                    color: ink(0.4),
                    ..Shadow::default()
                }),
        )
        .child(
            el().key("stick-run")
                .absolute(-r - 4.0, -r - 4.0)
                .size(2.0 * r + 8.0, 2.0 * r + 8.0)
                .radius(r + 4.0)
                .border(2.5, brass(1.0))
                .live_opacity(&live.stick_run),
        )
        .child(
            el().pin(Some(0.0), Some(0.0), None, None)
                .size(0.0, 0.0)
                .live_offset(&live.stick_knob)
                .child(
                    el().key("stick-knob")
                        .absolute(-knob / 2.0, -knob / 2.0)
                        .size(knob, knob)
                        .radius(knob / 2.0)
                        .fill(cream(0.92))
                        .border(1.5, brass(1.0))
                        .shadow(2.0, 10.0, ink(0.6)),
                ),
        );
    el().key("stick-layer")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .inert()
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(rest)
        .child(held)
}

/// The touch controls for `model`'s state on `layout`.
pub fn controls<H: Host>(model: &HudModel, live: &HudLive, layout: &Layout) -> El {
    let [width, height] = layout.size;
    let [safe_top, safe_right, safe_bottom, _] = layout.safe;
    let mut layer = el()
        .key("touch-controls")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0));
    if model.phase == Phase::Playing {
        layer = layer.child(stick(live, layout));
    }
    let corner = [width - safe_right - CORNER, height - safe_bottom - CORNER];
    for (button, [dx, dy], size) in SPOTS {
        if !shown(button, model) {
            continue;
        }
        let at = [corner[0] + dx, corner[1] + dy];
        let size = layout.thumb(size);
        let (words, dim) = match button {
            TouchButton::Use => {
                let prompt = model.prompt.unwrap_or_default();
                (use_label(prompt.verb), !prompt.available)
            }
            TouchButton::Drop => ("DROP".to_owned(), false),
            TouchButton::Throw => ("THROW".to_owned(), false),
            TouchButton::Jump => ("JUMP".to_owned(), false),
            TouchButton::Torch => ("TORCH".to_owned(), false),
            TouchButton::Goggles => {
                let words = match (model.viewer, model.turns_to) {
                    _ if model.leads_to.is_some() => "NEXT",
                    (Viewer::Then, None) => "NOW",
                    (Viewer::Beside, _) => "BACK",
                    (_, Some(View::Film)) if model.story.0 != Chapter::Summer => "1936",
                    (_, Some(View::Beside)) => "BESIDE",
                    _ => "THEN",
                };
                (words.to_owned(), false)
            }
            TouchButton::Pause => continue,
        };
        let letters = if button == TouchButton::Use {
            11.5
        } else {
            9.5
        };
        layer = layer.child(disc::<H>(
            button,
            at,
            size,
            lettering(words, letters, dim),
            live,
            dim,
        ));
    }
    if shown(TouchButton::Pause, model) {
        let size = layout.thumb(PAUSE_SIZE);
        let at = [
            width - safe_right - MARGIN + 8.0 - size / 2.0,
            safe_top + MARGIN - 8.0 + size / 2.0,
        ];
        layer = layer.child(
            disc::<H>(TouchButton::Pause, at, size, pause_glyph(), live, false).label("Pause"),
        );
    }
    layer
}

/// The card over the game while a phone is held upright: the park is played sideways.
pub fn sideways(layout: &Layout) -> El {
    let [width, _] = layout.size;
    // A phone outline turned a quarter, with a brass arc for the turn.
    let phone = el()
        .size(38.0, 64.0)
        .radius(7.0)
        .border(2.0, cream(0.95))
        .rotate(std::f32::consts::FRAC_PI_2)
        .child(
            el().absolute(15.0, 56.0)
                .size(8.0, 2.0)
                .radius(1.0)
                .fill(cream(0.7)),
        );
    let turn = el()
        .size(84.0, 84.0)
        .radius(42.0)
        .border_sides([2.0, 2.0, 0.0, 0.0], brass(0.9))
        .rotate(-std::f32::consts::FRAC_PI_4);
    let glyph = el()
        .size(96.0, 96.0)
        .center()
        .child(turn.absolute(6.0, 6.0))
        .child(phone);
    el().key("sideways")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .center()
        .fill(ink(0.94))
        .modal_trap()
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(
            col()
                .w((width - 2.0 * MARGIN).min(360.0))
                .items_center()
                .gap(22.0)
                .child(glyph)
                .child(text("SLIDEPARK").font(label(9.5)).color(brass(1.0)))
                .child(
                    text("TURN YOUR PHONE SIDEWAYS")
                        .font(sign(17.0, 600.0))
                        .color(cream(1.0))
                        .w_full()
                        .wrap()
                        .align(rune::Align::Center),
                )
                .child(rule(72.0))
                .child(
                    text("The park is walked with a thumb on each side of the screen.")
                        .font(body(14.0, 420.0))
                        .color(cream(0.75))
                        .w_full()
                        .wrap()
                        .align(rune::Align::Center),
                ),
        )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hud::model::PromptView;

    #[test]
    fn the_use_button_names_the_action_briefly() {
        assert_eq!(use_label("Pick up"), "PICK UP");
        assert_eq!(use_label("Fit fuse in"), "FIT");
        assert_eq!(use_label("Lay section on"), "LAY");
        assert_eq!(use_label("Ride"), "RIDE");
    }

    #[test]
    fn buttons_that_would_do_nothing_are_not_drawn() {
        let mut model = HudModel {
            phase: Phase::Playing,
            ..HudModel::default()
        };
        assert!(shown(TouchButton::Jump, &model) && shown(TouchButton::Pause, &model));
        assert!(!shown(TouchButton::Use, &model), "nothing to use");
        assert!(!shown(TouchButton::Drop, &model) && !shown(TouchButton::Throw, &model));
        model.prompt = Some(PromptView {
            verb: "Turn",
            object: "valve",
            available: true,
            reason: "",
            holds: true,
            wheel: None,
        });
        model.carrying = Some("Fuse");
        assert!(shown(TouchButton::Use, &model) && shown(TouchButton::Throw, &model));
        model.phase = Phase::Riding;
        assert!(!shown(TouchButton::Jump, &model) && !shown(TouchButton::Use, &model));
        assert!(shown(TouchButton::Torch, &model) && shown(TouchButton::Pause, &model));
        model.phase = Phase::Title;
        assert!(TouchButton::ALL.iter().all(|b| !shown(*b, &model)));
    }
}
