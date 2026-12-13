//! Labels pinned to points in the 3D scene.
//!
//! The shell projects a world position through the game's camera every frame and writes the
//! result to a live value; the label here is bound to it, so it tracks the scene without the
//! view being rebuilt. A label over something hidden behind a wall goes faint rather than
//! pretending to see through it.

use rune::{Align, El, Live, Transition, col, el, row, text};

use crate::hud::theme::{GLIDE, GLIDE_EXIT};

use crate::hud::model::{HudLive, MARKERS, TargetLabel};
use crate::hud::theme::{Halo, body, brass, cream, enamel, figures, ink, label, verdigris};
use crate::hud_state::ZONE_COUNT;

const DESTINATIONS: [&str; ZONE_COUNT] = [
    "TO THE OBSERVATORY",
    "TO THE GREENHOUSE",
    "TO THE CINEMA",
    "TO THE DEPOT",
];

/// Width of the box a pinned label is centred in.
const BOX: f32 = 220.0;

/// A `BOX`-wide column whose bottom centre sits `lift` points above the live point `at`.
fn pinned(key: &'static str, at: &Live<[f32; 2]>, alpha: &Live<f32>, lift: f32, body: El) -> El {
    el().key(key)
        .pin(Some(0.0), Some(0.0), None, None)
        .size(0.0, 0.0)
        .live_offset(at)
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(
            col()
                .pin(Some(-BOX / 2.0), None, None, Some(lift))
                .w(BOX)
                .items_center()
                .live_opacity(alpha)
                .child(body),
        )
}

/// A short vertical tick joining a label to the point it names.
fn tick(height: f32) -> El {
    el().size(1.0, height)
        .fill(brass(0.85))
        .shadow(0.0, 3.0, ink(0.8))
}

/// The marker over the mouth of the next ride: a roundel, where it leads and how far it is.
pub fn exit_marker(to: usize, live: &HudLive) -> El {
    let roundel = el()
        .size(26.0, 26.0)
        .radius(13.0)
        .center()
        .fill(enamel(0.92))
        .border(2.0, cream(0.95))
        .shadow(2.0, 10.0, ink(0.7))
        .child(
            // A chevron, pointing down at the mouth.
            el().size(8.0, 8.0)
                .offset(0.0, -2.0)
                .rotate(std::f32::consts::FRAC_PI_4)
                .border_sides([0.0, 2.0, 2.0, 0.0], verdigris(1.0)),
        );
    let words = col()
        .items_center()
        .gap(2.0)
        .child(
            text(DESTINATIONS[to % ZONE_COUNT])
                .font(label(9.5))
                .color(cream(1.0))
                .halo(),
        )
        .child(
            text("000 m")
                .size(60.0, 15.0)
                .align(Align::Center)
                .font(figures(11.5))
                .color(cream(0.95))
                .halo()
                .live_text(&live.exit_distance),
        );
    pinned(
        "pin-exit",
        &live.exit_at,
        &live.exit_alpha,
        10.0,
        col()
            .items_center()
            .gap(6.0)
            .child(words)
            .child(roundel)
            .child(tick(12.0)),
    )
}

/// Keys of the label slots: a label keeps its slot while it stays up.
const MARKER_KEYS: [&str; MARKERS] = ["pin-mark-0", "pin-mark-1", "pin-mark-2"];

/// The label pinned over a puzzle thing, in label slot `slot`.
pub fn target_label(slot: usize, target: TargetLabel, live: &HudLive) -> El {
    let slot = slot.min(MARKERS - 1);
    let mut plate = row()
        .h(30.0)
        .px(12.0)
        .items_center()
        .gap(9.0)
        .radius(3.0)
        .fill(enamel(0.88))
        .border(1.0, brass(0.5))
        .shadow(4.0, 14.0, ink(0.5))
        .child(text(target.name).font(label(10.5)).color(cream(1.0)));
    if !target.note.is_empty() {
        plate = plate
            .child(el().size(1.0, 12.0).fill(brass(0.45)))
            .child(text(target.note).font(body(12.5, 450.0)).color(brass(1.0)));
    }
    pinned(
        MARKER_KEYS[slot],
        &live.marker_at[slot],
        &live.marker_alpha[slot],
        6.0,
        col().items_center().child(plate).child(tick(30.0)).child(
            el().size(5.0, 5.0)
                .radius(2.5)
                .border(1.0, brass(1.0))
                .fill(ink(0.5)),
        ),
    )
}
