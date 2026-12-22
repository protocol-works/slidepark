//! The narrator on the screen: what it says, at the foot of the picture, and the switch for it on
//! the pause panel.

use rune::{Align, El, Transition, row, text};

use crate::app::shell::Host;
use crate::hud::settings::pill_button;
use crate::hud::theme::{DRIFT, DRIFT_EXIT, Halo, body, cream, ink};
use crate::hud_state::Narration;
use crate::narrator::Line;

/// How wide a line may be before it breaks, in points.
const WIDEST: f32 = 620.0;
/// How far the toasts make way for it: two lines of it, and some air.
pub const HEIGHT: f32 = 78.0;

/// What is being said, for a canvas `width` points wide: plain lettering on a breath of shade, which
/// comes and goes slowly. It says less than a toast and does not look like one.
pub fn subtitle(line: &'static Line, width: f32) -> El {
    row()
        .key(line.id)
        .max_w(WIDEST.min(width - 48.0))
        .px(18.0)
        .py(7.0)
        .radius(8.0)
        .fill(ink(0.5))
        .shadow(0.0, 14.0, ink(0.5))
        .transition(Transition::opacity())
        .transition_motion(DRIFT, DRIFT_EXIT)
        .child(
            text(line.text)
                .font(body(18.0, 460.0))
                .color(cream(0.97))
                .wrap()
                .align(Align::Center)
                .halo(),
        )
}

/// The three choices, in a row `width` wide and `height` high.
pub fn choices<H: Host>(now: Narration, width: f32, height: f32) -> El {
    const KEYS: [&str; 3] = ["set-voice", "set-subtitles", "set-silent"];
    let gap = 6.0;
    let each = (width - 2.0 * gap) / 3.0;
    row()
        .gap(gap)
        .children(Narration::ALL.iter().zip(KEYS).map(|(&choice, key)| {
            pill_button::<H>(
                key,
                choice.label(),
                each,
                height,
                choice == now,
                false,
                move |h: &mut H| {
                    if let Some(s) = h.shell_mut() {
                        s.set_narration(choice);
                    }
                },
            )
        }))
}
