//! The one-time card on the title that explains how to play fullscreen on an iPhone: Safari
//! there gives a page no fullscreen at all, so the park has to be added to the Home Screen and
//! opened from there.
//!
//! The page decides whether to ask (an iPhone browser outside the installed app that has not
//! closed the card before, `web/index.html`); the card is small and leaves the title playable
//! around it. Its close button remembers the answer through the page.

use std::f32::consts::FRAC_PI_4;

use rune::{El, Transition, col, el, row, text};

use crate::app::shell::Host;
use crate::hud::Layout;
use crate::hud::theme::{
    GLIDE, GLIDE_EXIT, MARGIN, body, brass, cream, enamel, ink, label, plate_shadow,
};

/// Width of the card, in canvas units.
const WIDTH: f32 = 420.0;

/// A brass stroke `w` by `h`, at `(x, y)` inside a glyph's box, turned by `angle`.
fn stroke(x: f32, y: f32, w: f32, h: f32, angle: f32) -> El {
    el().absolute(x, y)
        .size(w, h)
        .radius(h.min(w) / 2.0)
        .fill(cream(0.95))
        .rotate(angle)
}

/// Safari's Share symbol: a tray open at the top with an arrow rising out of it.
fn share_glyph() -> El {
    let line = 2.0;
    el().size(26.0, 30.0)
        // The tray: sides and floor, and the two stubs of its top either side of the arrow.
        .child(
            el().absolute(3.0, 11.0)
                .size(20.0, 18.0)
                .radius(3.0)
                .border_sides([0.0, line, line, line], cream(0.95)),
        )
        .child(stroke(3.0, 11.0, 6.0, line, 0.0))
        .child(stroke(17.0, 11.0, 6.0, line, 0.0))
        // The arrow: a shaft from the tray's middle and a head at its tip.
        .child(stroke(12.0, 1.0, line, 18.0, 0.0))
        .child(stroke(8.0, 3.2, 7.0, line, -FRAC_PI_4))
        .child(stroke(11.0, 3.2, 7.0, line, FRAC_PI_4))
}

/// The close button's cross, `size` across.
fn cross(size: f32) -> El {
    let arm = size * 0.42;
    let line = 2.0;
    let at = (size - arm) / 2.0;
    let mid = (size - line) / 2.0;
    el().size(size, size)
        .child(stroke(at, mid, arm, line, FRAC_PI_4))
        .child(stroke(at, mid, arm, line, -FRAC_PI_4))
}

/// The card, at the head of the title on `layout`.
pub fn card<H: Host>(layout: &Layout) -> El {
    let [width, _] = layout.size;
    let [safe_top, safe_right, _, safe_left] = layout.safe;
    let close_size = layout.thumb(40.0);
    let close = el()
        .key("home-hint-close")
        .size(close_size, close_size)
        .radius(close_size / 2.0)
        .center()
        .border(1.0, brass(0.6))
        .hover_fill(cream(0.1))
        .role("button")
        .label("Close")
        .press_scale(0.94)
        .on_press(|h: &mut H| {
            if let Some(s) = h.shell_mut() {
                s.dismiss_home_hint();
            }
        })
        .child(cross(close_size));
    let words = col()
        .gap(4.0)
        .grow(1.0)
        .child(text("FOR FULLSCREEN").font(label(9.5)).color(brass(1.0)))
        .child(
            text("Tap Share, then Add to Home Screen")
                .font(body(15.0, 520.0))
                .color(cream(1.0))
                .w_full()
                .wrap(),
        )
        .child(
            text("In Safari, Share may sit under the ··· button.")
                .font(body(11.5, 420.0))
                .color(cream(0.65))
                .w_full()
                .wrap(),
        );
    let glyph = el()
        .size(44.0, 44.0)
        .radius(22.0)
        .center()
        .fill(ink(0.35))
        .border(1.0, brass(0.55))
        .child(share_glyph());
    let plate = row()
        .key("home-hint")
        .w(WIDTH.min(width - 2.0 * MARGIN - safe_left - safe_right))
        .items_center()
        .gap(14.0)
        .padding(12.0)
        .pl(14.0)
        .radius(4.0)
        .fill(enamel(0.9))
        .border(1.0, brass(0.55))
        .box_shadow(plate_shadow())
        // A tap on the card is not a tap on the title behind it: it does not start the game.
        .on_press(|_: &mut H, tx: &mut rune::Tx| tx.live_only())
        .child(glyph)
        .child(words)
        .child(close);
    el().key("home-hint-anchor")
        .pin(Some(0.0), Some(safe_top + MARGIN - 12.0), Some(0.0), None)
        .center()
        .transition(Transition::offset(0.0, -14.0).combined(Transition::opacity()))
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(plate)
}
