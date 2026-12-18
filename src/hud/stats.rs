//! The render-statistics plate (F1): Relic's numbers for the frame, lettered by Rune.
//!
//! The values are live text, so the plate updates a few times a second without the view being
//! rebuilt. Its last row counts those rebuilds, which is the point of the exercise.

use rune::{Align, El, Transition, col, el, row, text};

use crate::hud::theme::{GLIDE, GLIDE_EXIT};

use crate::hud::model::{GPU_PASS_ROWS, HudLive, STAT_ROWS};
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
const WIDTH: f32 = 252.0;

/// The plate.
pub fn plate_view(live: &HudLive) -> El {
    let mut rows = col().gap(4.0);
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
    let mut gpu_rows = col().gap(3.0).child(
        row()
            .w(WIDTH - 28.0)
            .h(16.0)
            .items_center()
            .justify_between()
            .child(text("GPU PASSES").font(label(8.5)).color(verdigris(1.0)))
            .child(
                text("00.00 ms")
                    .size(96.0, 16.0)
                    .align(Align::End)
                    .font(figures(11.5))
                    .color(cream(1.0))
                    .live_text(&live.gpu_total),
            ),
    );
    for i in 0..GPU_PASS_ROWS {
        gpu_rows = gpu_rows.child(
            row()
                .w(WIDTH - 28.0)
                .h(14.0)
                .items_center()
                .justify_between()
                .child(
                    text("shadow maps")
                        .size(134.0, 14.0)
                        .font(crate::hud::theme::body(10.5, 420.0))
                        .color(cream(0.75))
                        .live_text(&live.gpu_pass_names[i]),
                )
                .child(
                    text("00.00 ms")
                        .size(80.0, 14.0)
                        .align(Align::End)
                        .font(figures(10.5))
                        .color(cream(0.92))
                        .live_text(&live.gpu_pass_times[i]),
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
                .gap(8.0)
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
                .child(el().h(1.0).fill(brass(0.3)))
                .child(gpu_rows)
                .child(el().h(1.0).fill(brass(0.25)))
                .child(
                    text("Relic RenderStats & GPU timings. Plate drawn by Rune.")
                        .font(crate::hud::theme::body(10.0, 420.0))
                        .color(cream(0.6))
                        .w(WIDTH - 28.0)
                        .wrap(),
                ),
        )
}
