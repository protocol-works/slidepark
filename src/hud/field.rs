//! The HUD's in-play pieces: reticle and prompt, objective, zone title card, toasts and the
//! carried-item chip.

use rune::{El, Spring, Transition, col, el, row, text};

use crate::hud::theme::{DRIFT, DRIFT_EXIT, GLIDE, GLIDE_EXIT};

use crate::hud::model::{Device, HudLive, PromptView, ToastView};
use crate::hud::theme::{
    Halo, body, brass, cap, caption, cream, enamel, ink, plate, rule, sign, verdigris,
};
use crate::hud_state::ZONE_COUNT;

/// Width of the bar that fills while an action's key is held.
pub const HOLD_WIDTH: f32 = 132.0;

/// Size of the box the reticle is centred in.
const RETICLE_BOX: f32 = 40.0;

/// The title card's lettering for each stop.
const CARDS: [(&str, &str, &str); ZONE_COUNT] = [
    (
        "STOP ONE",
        "THE OBSERVATORY",
        "The dome has not turned since the last season",
    ),
    (
        "STOP TWO",
        "THE GREENHOUSE",
        "Palm house and wave pool, gone to seed",
    ),
    (
        "STOP THREE",
        "THE CINEMA",
        "Dive-in pictures, nightly at nine",
    ),
    ("STOP FOUR", "THE DEPOT", "End of the line. The tram waits."),
];

const CARD_KEYS: [&str; ZONE_COUNT] = ["card-0", "card-1", "card-2", "card-3"];

fn rise(distance: f32) -> Transition {
    Transition::offset(0.0, distance).combined(Transition::opacity())
}

/// The reticle: a dot, joined by a ring when something can be used. Centred on its box.
pub fn reticle(prompt: Option<PromptView>) -> El {
    let mut mark = el()
        .key("reticle")
        .size(RETICLE_BOX, RETICLE_BOX)
        .center()
        .transition(Transition::scale(0.6).combined(Transition::opacity()))
        .child(
            el().size(4.0, 4.0)
                .radius(2.0)
                .fill(cream(0.95))
                .shadow(0.0, 4.0, ink(0.9)),
        );
    if let Some(prompt) = prompt {
        let ring = if prompt.available {
            brass(1.0)
        } else {
            cream(0.55)
        };
        mark = mark.child(
            el().key("reticle-ring")
                .absolute(RETICLE_BOX / 2.0 - 11.0, RETICLE_BOX / 2.0 - 11.0)
                .size(22.0, 22.0)
                .radius(11.0)
                .border(1.5, ring)
                .shadow(0.0, 5.0, ink(0.8))
                .transition(
                    Transition::scale(1.7)
                        .allow_small_scale()
                        .combined(Transition::opacity()),
                )
                .transition_motion(Spring::new(0.34, 0.25), GLIDE_EXIT),
        );
    }
    mark
}

/// The prompt beside the reticle: the key cap (the controller's A, or the on-screen Use button
/// for the `device` used last), verb and object, or why the action is not possible.
pub fn prompt(prompt: PromptView, live: &HudLive, device: Device) -> El {
    let line = if prompt.available {
        row()
            .items_center()
            .gap(9.0)
            .child(cap(
                match device {
                    Device::Keys => "E",
                    Device::Pad => "A",
                    Device::Touch => "USE",
                },
                device,
            ))
            .child(
                text(prompt.verb)
                    .font(body(16.0, 650.0))
                    .color(cream(1.0))
                    .halo(),
            )
            .child(
                text(prompt.object)
                    .font(body(16.0, 420.0))
                    .color(cream(0.92))
                    .halo(),
            )
    } else {
        row()
            .items_center()
            .gap(9.0)
            .child(
                text(prompt.object)
                    .font(body(16.0, 600.0))
                    .color(cream(0.9))
                    .halo(),
            )
            .child(el().size(3.0, 3.0).radius(1.5).fill(brass(0.9)))
            .child(
                text(prompt.reason)
                    .font(body(15.0, 420.0))
                    .color(brass(1.0))
                    .halo(),
            )
    };
    let mut block = col()
        .key(format!(
            "prompt-{}-{}-{}",
            prompt.verb, prompt.object, prompt.available
        ))
        .gap(8.0)
        .transition(Transition::offset(-8.0, 0.0).combined(Transition::opacity()))
        .transition_motion(GLIDE, Spring::new(0.14, 0.0))
        .child(line);
    if prompt.holds && prompt.available {
        block = block.child(
            el().size(HOLD_WIDTH, 3.0)
                .radius(1.5)
                .fill(ink(0.55))
                .border(0.5, brass(0.5))
                .child(
                    el().h(3.0)
                        .w(0.0)
                        .radius(1.5)
                        .fill(verdigris(1.0))
                        .live_width(&live.hold),
                ),
        );
    }
    block
}

/// The objective line: a brass caption, and the objective itself, which changes with a small
/// rise so the eye catches it.
pub fn objective(words: &'static str) -> El {
    col()
        .key("objective")
        .gap(6.0)
        .transition(rise(-8.0))
        .transition_motion(DRIFT, GLIDE_EXIT)
        .child(
            row()
                .items_center()
                .gap(10.0)
                .child(caption("OBJECTIVE"))
                .child(rule(34.0).opacity(0.7)),
        )
        .child(
            el().size(520.0, 26.0).child(
                text(words)
                    .key(words)
                    .absolute(0.0, 0.0)
                    .font(body(19.0, 520.0))
                    .color(cream(1.0))
                    .halo()
                    .transition(Transition::asymmetric(rise(12.0), rise(-12.0)))
                    .transition_motion(Spring::new(0.6, 0.0), GLIDE_EXIT)
                    .enter_delay(0.12),
            ),
        )
}

/// The title card shown on arrival at stop `zone`.
pub fn title_card(zone: usize) -> El {
    let (number, name, line) = CARDS[zone.min(ZONE_COUNT - 1)];
    let part = |child: El, delay: f32| {
        child
            .transition(rise(14.0))
            .transition_motion(Spring::new(0.9, 0.0), DRIFT_EXIT)
            .enter_delay(delay)
    };
    col()
        .key(CARD_KEYS[zone.min(ZONE_COUNT - 1)])
        .items_center()
        .gap(14.0)
        .transition(Transition::opacity())
        .transition_motion(DRIFT, DRIFT_EXIT)
        .child(part(
            text(number)
                .font(sign(11.0, 650.0))
                .color(brass(1.0))
                .halo(),
            0.0,
        ))
        .child(part(
            text(name).font(sign(40.0, 560.0)).color(cream(1.0)).halo(),
            0.1,
        ))
        .child(
            row()
                .key("card-rule")
                .items_center()
                .gap(10.0)
                .transition(
                    Transition::scale(0.2)
                        .allow_small_scale()
                        .combined(Transition::opacity()),
                )
                .transition_motion(Spring::new(1.1, 0.0), DRIFT_EXIT)
                .enter_delay(0.25)
                .child(rule(96.0))
                .child(
                    el().size(5.0, 5.0)
                        .rotate(std::f32::consts::FRAC_PI_4)
                        .fill(brass(1.0)),
                )
                .child(rule(96.0)),
        )
        .child(part(
            text(line).font(body(16.0, 420.0)).color(cream(0.92)).halo(),
            0.4,
        ))
}

/// The toasts, oldest first, newest lowest.
pub fn toasts(toasts: &[ToastView]) -> El {
    col()
        .key("toasts")
        .items_center()
        .gap(8.0)
        .children(toasts.iter().map(|toast| {
            row()
                .key(format!("toast-{}", toast.id))
                .h(34.0)
                .px(16.0)
                .items_center()
                .gap(10.0)
                .radius(17.0)
                .fill(enamel(0.86))
                .border(1.0, brass(0.45))
                .shadow(4.0, 16.0, ink(0.45))
                .transition(rise(10.0))
                .transition_motion(GLIDE, GLIDE_EXIT)
                .child(el().size(5.0, 5.0).radius(2.5).fill(verdigris(1.0)))
                .child(text(toast.text).font(body(14.5, 500.0)).color(cream(1.0)))
        }))
}

/// The chip naming the carried object, with the key (or the button, for the `device` used
/// last) that puts it down.
pub fn carried(item: &'static str, device: Device) -> El {
    plate()
        .key("carried")
        .transition(Transition::offset(-14.0, 0.0).combined(Transition::opacity()))
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(
            row()
                .h(48.0)
                .pl(14.0)
                .pr(12.0)
                .items_center()
                .gap(14.0)
                .child(
                    col()
                        .gap(3.0)
                        .child(
                            text("CARRYING")
                                .font(crate::hud::theme::label(9.0))
                                .color(brass(0.95)),
                        )
                        .child(
                            text(item)
                                .key(item)
                                .font(body(15.0, 560.0))
                                .color(cream(1.0)),
                        ),
                )
                .child(el().size(1.0, 26.0).fill(brass(0.35)))
                .child(put_down(device)),
        )
}

/// How to put the carried object down: the key or button and the word, or on a touchscreen
/// the two buttons that do it.
fn put_down(device: Device) -> El {
    let keys = row().items_center().gap(7.0);
    match device {
        Device::Keys | Device::Pad => keys
            .child(cap(if device == Device::Pad { "B" } else { "Q" }, device))
            .child(text("Drop").font(body(13.0, 450.0)).color(cream(0.8))),
        Device::Touch => keys
            .child(cap("DROP", device))
            .child(cap("THROW", device)),
    }
}
