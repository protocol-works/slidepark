//! The render-statistics plate (F1): Relic's numbers for the frame, lettered by Rune.
//!
//! The values are live text, so the plate updates a few times a second without the view being
//! rebuilt. Its last row counts those rebuilds, which is the point of the exercise.

use rune::{Align, El, Transition, col, el, row, text};

use crate::hud::theme::{GLIDE, GLIDE_EXIT};

use crate::hud::model::{HudLive, STAT_ROWS};
use crate::hud::theme::{brass, cream, figures, label, plate, verdigris};

const ROWS: [&str; STAT_ROWS] = [
    "FRAME",
    "RATE",
    "DRAW CALLS",
    "TRIANGLES",
    "LIGHTS / SHADOWS",
    "TEXTURES",
    "TARGET",
    "HUD REBUILDS",
];

/// Width of the plate.
const WIDTH: f32 = 236.0;

/// The plate.
pub fn plate_view(live: &HudLive) -> El {
    let mut rows = col().gap(5.0);
    for (name, value) in ROWS.iter().zip(&live.stats) {
        rows = rows.child(
            row()
                .w(WIDTH - 28.0)
                .h(16.0)
                .items_center()
                .justify_between()
                .child(text(*name).font(label(8.5)).color(brass(0.9)))
                .child(
                    text("0000 × 0000")
                        .size(104.0, 16.0)
                        .align(Align::End)
                        .font(figures(11.5))
                        .color(cream(1.0))
                        .live_text(value),
                ),
        );
    }
    plate()
        .key("stats")
        .w(WIDTH)
        // A scene label passing behind the plate must not read through its figures.
        .backdrop_blur(10.0)
        .transition(Transition::offset(0.0, -10.0).combined(Transition::opacity()))
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(
            col()
                .w(WIDTH)
                .padding(14.0)
                .gap(10.0)
                .child(
                    row()
                        .items_center()
                        .justify_between()
                        .child(text("RELIC RENDERER").font(label(9.5)).color(cream(1.0)))
                        .child(
                            row()
                                .items_center()
                                .gap(6.0)
                                .child(el().size(5.0, 5.0).radius(2.5).fill(verdigris(1.0)))
                                .child(text("LIVE").font(label(8.5)).color(verdigris(1.0))),
                        ),
                )
                .child(el().h(1.0).fill(brass(0.4)))
                .child(rows)
                .child(el().h(1.0).fill(brass(0.25)))
                .child(
                    text("Numbers from Relic's RenderStats. Plate drawn by Rune.")
                        .font(crate::hud::theme::body(10.5, 420.0))
                        .color(cream(0.62))
                        .w(WIDTH - 28.0)
                        .wrap(),
                ),
        )
}
