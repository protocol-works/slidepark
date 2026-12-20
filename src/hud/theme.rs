//! The HUD's look: an enamel-sign palette, the type scale and the few shared parts (plates,
//! rules, key caps) every element is built from.
//!
//! The park is a 1930s lido gone quiet, so the HUD borrows from its signage: cream lettering,
//! oxidised teal plates, thin brass rules. Free-standing text carries a soft dark halo so it
//! reads over a bright sky and a dark tunnel alike; dense information sits on a plate.

use relic_rune::rune_srgb_color as srgb;
use rune::{Color, El, Family, Shadow, Spring, TextStyle, el, row, text};

use crate::hud::model::Device;

/// Height of the canvas the HUD is designed on, in points. The view zooms to fit the window.
pub const CANVAS_H: f32 = 720.0;
/// Distance kept between the HUD and the window's edges.
pub const MARGIN: f32 = 36.0;

/// Quick, for things that answer the player: prompts, chips, toasts.
pub const GLIDE: Spring = Spring::new(0.32, 0.0);
/// Its exit.
pub const GLIDE_EXIT: Spring = Spring::new(0.26, 0.0);
/// Unhurried, for things that arrive with a place: the title card, the strip.
pub const DRIFT: Spring = Spring::new(0.85, 0.0);
/// Its exit.
pub const DRIFT_EXIT: Spring = Spring::new(0.6, 0.0);
/// For controls under the pointer.
pub const SETTLE: Spring = Spring::new(0.3, 0.0);
/// Its exit.
pub const SETTLE_EXIT: Spring = Spring::new(0.24, 0.0);

/// Enamel white: primary lettering.
pub fn cream(alpha: f32) -> Color {
    srgb(0xf3ead6, alpha)
}

/// Polished brass: rules, key-cap rims and small labels.
pub fn brass(alpha: f32) -> Color {
    srgb(0xd8b56a, alpha)
}

/// Verdigris: the oxidised teal of a copper roof, for accents and "done" marks.
pub fn verdigris(alpha: f32) -> Color {
    srgb(0x7fc4b4, alpha)
}

/// The deep teal an enamel plate is fired in.
pub fn enamel(alpha: f32) -> Color {
    srgb(0x103a3a, alpha)
}

/// Near-black teal: plate shadows, halos and the pause scrim.
pub fn ink(alpha: f32) -> Color {
    srgb(0x061616, alpha)
}

/// Lettering in the display voice: wide-set capitals, as on a station sign.
pub const fn sign(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight)
        .tracking(size * 0.22)
        .lh(size * 1.2)
}

/// Small capitals for labels and captions.
pub const fn label(size: f32) -> TextStyle {
    TextStyle::new(size, 650.0)
        .tracking(size * 0.16)
        .lh(size * 1.25)
}

/// Running text.
pub const fn body(size: f32, weight: f32) -> TextStyle {
    TextStyle::new(size, weight).lh(size * 1.3)
}

/// Figures that must not jitter as they change: monospaced, tabular.
pub const fn figures(size: f32) -> TextStyle {
    TextStyle::new(size, 500.0)
        .family(Family::Mono)
        .lh(size * 1.3)
}

/// A dark halo for lettering that stands directly on the scene.
pub trait Halo {
    /// Adds the halo.
    fn halo(self) -> Self;
}

impl Halo for El {
    fn halo(self) -> Self {
        self.text_shadow(0.0, 1.0, 2.0, ink(0.9))
            .text_shadow(0.0, 0.0, 16.0, ink(0.7))
    }
}

/// `name` on a slip of paper that somebody has pasted over another name, `turn` radians out of
/// true, with `margin` around it across and down.
pub fn pasted(name: El, turn: f32, margin: [f32; 2]) -> El {
    el().px(margin[0])
        .py(margin[1])
        .radius(1.5)
        .fill(srgb(0xe6d8ba, 0.97))
        .shadow(1.5, 5.0, ink(0.75))
        .rotate(turn)
        .child(name.color(ink(0.94)))
}

/// The drop shadow under a plate.
pub fn plate_shadow() -> Shadow {
    Shadow {
        y: 6.0,
        blur: 22.0,
        color: ink(0.5),
        ..Shadow::default()
    }
}

/// An enamel plate: deep teal, a brass hairline rim, a soft shadow.
pub fn plate() -> El {
    el().radius(3.0)
        .fill(enamel(0.84))
        .border(1.0, brass(0.42))
        .box_shadow(plate_shadow())
}

/// A thin brass rule `width` points long.
pub fn rule(width: f32) -> El {
    el().size(width, 1.0).fill(brass(0.8))
}

/// A key cap: cream enamel with dark lettering, sized to its legend.
pub fn key_cap(legend: &str) -> El {
    let wide = legend.chars().count() > 1;
    row()
        .h(24.0)
        .min_w(24.0)
        .px(if wide { 8.0 } else { 0.0 })
        .center()
        .radius(4.0)
        .fill(cream(0.96))
        .border(1.0, brass(0.9))
        .box_shadow(Shadow {
            y: 2.0,
            blur: 0.0,
            color: ink(0.7),
            ..Shadow::default()
        })
        .child(
            text(legend)
                .font(TextStyle::new(12.5, 700.0).tracking(if wide { 0.8 } else { 0.0 }))
                .color(enamel(1.0)),
        )
}

/// A game controller's button: the key cap's enamel and rim, but round (a pill for a longer
/// legend such as "RT"), so a button never reads as a key.
pub fn pad_button(legend: &str) -> El {
    let wide = legend.chars().count() > 1;
    row()
        .h(24.0)
        .min_w(24.0)
        .px(if wide { 9.0 } else { 0.0 })
        .center()
        .radius(12.0)
        .fill(cream(0.96))
        .border(1.0, brass(0.9))
        .box_shadow(Shadow {
            y: 2.0,
            blur: 0.0,
            color: ink(0.7),
            ..Shadow::default()
        })
        .child(
            text(legend)
                .font(
                    TextStyle::new(if wide { 10.5 } else { 12.5 }, 700.0).tracking(if wide {
                        0.9
                    } else {
                        0.0
                    }),
                )
                .color(enamel(1.0)),
        )
}

/// The name of an on-screen touch control, drawn as that control is: an enamel disc's teal
/// with a brass rim and cream lettering, a pill around a word, so it reads as "the button that
/// says this" and never as a key.
pub fn touch_glyph(legend: &str) -> El {
    row()
        .h(24.0)
        .min_w(24.0)
        .px(9.0)
        .center()
        .radius(12.0)
        .fill(enamel(0.92))
        .border(1.5, brass(0.95))
        .box_shadow(Shadow {
            y: 2.0,
            blur: 0.0,
            color: ink(0.7),
            ..Shadow::default()
        })
        .child(
            text(legend)
                .font(TextStyle::new(10.0, 700.0).tracking(1.0))
                .color(cream(1.0)),
        )
}

/// A key cap, a controller button or a touch control's name, for whichever `device` was used
/// last. `legend` is the key's or the button's; [`touch_glyph`] callers name the control.
pub fn cap(legend: &str, device: Device) -> El {
    match device {
        Device::Keys => key_cap(legend),
        Device::Pad => pad_button(legend),
        Device::Touch => touch_glyph(legend),
    }
}

/// A small brass caption above a block ("OBJECTIVE").
pub fn caption(words: &str) -> El {
    text(words).font(label(10.5)).color(brass(0.95)).halo()
}
