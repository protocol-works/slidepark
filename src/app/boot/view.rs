//! The loading screen, in the HUD's enamel-and-brass: the wordmark, a brass-rimmed bar that
//! fills with the bytes downloaded, the megabytes, what is happening now, and one pip per
//! scene that lights when the scene is built.

use rune::{El, Live, col, el, row, text};

use super::Loading;
use crate::hud::theme::{
    CANVAS_H, Halo, body, brass, cream, enamel, figures, ink, label, rule, sign, verdigris,
};

/// Width of the bar, in canvas points.
const BAR_W: f32 = 460.0;
/// The narrowest canvas the screen is laid out on: a narrower window shrinks it.
const MIN_W: f32 = 620.0;

/// What the screen shows.
struct Shown<'a> {
    /// Fraction of the bytes downloaded.
    fraction: f32,
    loaded: u64,
    total: u64,
    status: &'a str,
    item: &'a str,
    scenes: (usize, usize),
    failure: Option<&'a str>,
}

/// The loading screen for `loading` in a window `window` points in size.
pub fn screen(loading: &Loading, window: (f32, f32)) -> El {
    let progress = &loading.progress;
    let fraction = if progress.total > 0 {
        (progress.loaded as f64 / progress.total as f64) as f32
    } else {
        0.0
    };
    layout(
        &Shown {
            fraction,
            loaded: progress.loaded,
            total: progress.total,
            status: &loading.status,
            item: &progress.item,
            scenes: loading.scenes,
            failure: loading.failure(),
        },
        window,
    )
}

/// What takes the game's place when the browser has taken the GPU device away.
pub fn lost(window: (f32, f32)) -> El {
    layout(
        &Shown {
            fraction: 0.0,
            loaded: 0,
            total: 0,
            status: "",
            item: "",
            scenes: (0, 0),
            failure: Some("The browser took the graphics device away, and the pictures with it."),
        },
        window,
    )
}

/// The finished screen, fading off the title as the game starts.
pub fn curtain(opacity: &Live<f32>, total: u64, scenes: usize, window: (f32, f32)) -> El {
    el().key("curtain")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .inert()
        .live_opacity(opacity)
        .child(layout(
            &Shown {
                fraction: 1.0,
                loaded: total,
                total,
                status: "Ready",
                item: "",
                scenes: (scenes, scenes),
                failure: None,
            },
            window,
        ))
}

fn megabytes(bytes: u64) -> String {
    format!("{:.0}", bytes as f64 / 1_000_000.0)
}

fn layout(shown: &Shown<'_>, window: (f32, f32)) -> El {
    // The HUD's canvas height, unless the window is too narrow for the bar.
    let scale = (window.1 / CANVAS_H).min(window.0 / MIN_W).max(0.05);
    let (width, height) = (window.0 / scale, window.1 / scale);

    let wordmark = col()
        .items_center()
        .gap(14.0)
        .child(
            text("RELIC ENGINE  +  RUNE UI")
                .font(label(10.0))
                .color(brass(0.9)),
        )
        .child(
            text("SLIDEPARK")
                .font(sign(52.0, 560.0))
                .color(cream(1.0))
                .halo(),
        )
        .child(
            row()
                .items_center()
                .gap(14.0)
                .child(rule(52.0))
                .child(
                    text("CLOSED FOR THE SEASON")
                        .font(label(11.0))
                        .color(brass(1.0)),
                )
                .child(rule(52.0)),
        );

    let fill = (shown.fraction.clamp(0.0, 1.0) * (BAR_W - 4.0)).max(0.0);
    let bar = el()
        .size(BAR_W, 10.0)
        .radius(5.0)
        .fill(ink(0.7))
        .border(1.0, brass(0.75))
        .padding(2.0)
        .child(el().h(4.0).w(fill).radius(2.0).fill(verdigris(1.0)));

    let figures_row = row()
        .w(BAR_W)
        .justify_between()
        .child(
            text(format!(
                "{} / {} MB",
                megabytes(shown.loaded),
                megabytes(shown.total)
            ))
            .font(figures(12.0))
            .color(cream(0.85)),
        )
        .child(
            text(format!("{:.0} %", shown.fraction.clamp(0.0, 1.0) * 100.0))
                .font(figures(12.0))
                .color(brass(1.0)),
        );

    let (built, all) = shown.scenes;
    let pips = row().gap(10.0).items_center().children((0..all).map(|i| {
        let lit = i < built;
        el().size(7.0, 7.0)
            .radius(3.5)
            .fill(if lit { brass(1.0) } else { ink(0.0) })
            .border(1.0, brass(if lit { 1.0 } else { 0.5 }))
    }));

    let status = match shown.failure {
        Some(why) => col()
            .items_center()
            .gap(6.0)
            .child(
                text(if shown.scenes.1 == 0 {
                    "THE PARK HAS HAD TO CLOSE"
                } else {
                    "THE PARK COULD NOT OPEN"
                })
                .font(label(11.0))
                .color(brass(1.0)),
            )
            .child(
                text(why.to_owned())
                    .font(body(13.0, 450.0))
                    .color(cream(0.9))
                    .max_w(BAR_W + 120.0),
            )
            .child(
                text("Reload the page to try again.")
                    .font(body(12.0, 420.0))
                    .color(cream(0.6)),
            ),
        None => col()
            .items_center()
            .gap(6.0)
            .child(
                text(shown.status.to_owned())
                    .font(body(14.0, 480.0))
                    .color(cream(0.92)),
            )
            .child(
                text(shown.item.to_owned())
                    .font(figures(10.5))
                    .color(cream(0.45)),
            ),
    };

    let column = col()
        .items_center()
        .gap(26.0)
        .child(wordmark)
        .child(el().h(30.0))
        .child(col().items_center().gap(10.0).child(bar).child(figures_row))
        .child(pips)
        .child(status);

    el().key("loading")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .linear_gradient(
            std::f32::consts::PI,
            [(0.0, ink(1.0)), (0.6, enamel(0.95)), (1.0, ink(1.0))],
        )
        .child(
            el().key("loading-canvas")
                .absolute(0.0, 0.0)
                .size(width, height)
                .origin(0.0, 0.0)
                .scale(scale)
                .center()
                .child(column),
        )
}
