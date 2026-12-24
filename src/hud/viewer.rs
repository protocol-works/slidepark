//! The goggles on the HUD: the lettering an old video recorder writes over its picture while they
//! show the park as it was, and the key that switches them on while they do not.

use rune::{Align, Color, El, Family, TextStyle, Transition, col, row, text};

use relic_rune::rune_srgb_color as srgb;

use crate::goggles::{View, Viewer};
use crate::hud::model::Device;
use crate::hud::theme::{GLIDE, GLIDE_EXIT, Halo, cap, caption, cream, sign};
use crate::hud_state::Chapter;

/// The day the goggles show: one in the park's last summer, and at the very end one in a summer
/// it never had.
const fn day(chapter: Chapter) -> &'static str {
    match chapter {
        Chapter::Home | Chapter::Farewell => "SUN 13 AUG 1989",
        _ => "SUN 14 AUG 1988",
    }
}

/// The pale green of a recorder's lettering.
fn phosphor(alpha: f32) -> Color {
    srgb(0xc8ffd2, alpha)
}

/// Lettering as a recorder draws it: heavy, monospaced, capitals.
const fn recorder(size: f32) -> TextStyle {
    TextStyle::new(size, 700.0)
        .family(Family::Mono)
        .tracking(size * 0.06)
        .lh(size * 1.25)
}

/// What is written over the picture, for its top right corner.
pub fn lettering(chapter: Chapter) -> El {
    let line = |words: &'static str, size: f32| {
        text(words)
            .font(recorder(size))
            .align(Align::End)
            .color(phosphor(0.95))
            .text_shadow(0.0, 0.0, 10.0, phosphor(0.55))
            .halo()
    };
    col()
        .key("viewer-then")
        .items_end()
        .gap(3.0)
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(line("THEN ▶", 27.0))
        .child(line(day(chapter), 15.0))
}

/// What the lens of 1936 writes over its picture, the head of a reel, and the key to what is next.
pub fn leader(device: Device, turns_to: Option<View>) -> El {
    let line = |words: &'static str, size: f32, weight: f32| {
        text(words)
            .font(sign(size, weight))
            .align(Align::End)
            .color(cream(0.92))
            .halo()
    };
    let head = col()
        .key("viewer-film")
        .items_end()
        .gap(4.0)
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(line("1936", 27.0, 560.0))
        .child(line("THE LAST SUMMER", 11.0, 650.0));
    if device == Device::Touch {
        return head;
    }
    head.child(switch(device, (turns_to, None)))
}

/// What the key leads to: a view, and what the room calls it if the usual words do not do.
pub type Leads = (Option<View>, Option<&'static str>);

/// The key, and what it leads to.
fn switch(device: Device, (turns_to, words): Leads) -> El {
    row()
        .items_center()
        .gap(9.0)
        .child(cap(key(device), device))
        .child(caption(words.unwrap_or(match turns_to {
            None => "TODAY",
            Some(View::Then) => "THEN",
            Some(View::Film) => "1936",
            Some(View::Beside) => "BESIDE",
        })))
}

/// What switches them on.
const fn key(device: Device) -> &'static str {
    match device {
        Device::Keys => "V",
        Device::Pad => "RB",
        Device::Touch => "THEN",
    }
}

/// The call to put them on for the last look, for the middle of the picture: nothing goes on
/// until they are.
pub fn call(device: Device) -> El {
    row()
        .key("viewer-call")
        .items_center()
        .gap(14.0)
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(cap(key(device), device))
        .child(
            text("PUT THE GOGGLES ON")
                .font(sign(17.0, 620.0))
                .color(cream(1.0))
                .halo(),
        )
}

/// The reminder of how to switch them: on, or with the diamond, which writes nothing, off again.
pub fn reminder(device: Device, leads: Leads) -> El {
    switch(device, leads)
        // Where the words stay the same nothing fades.
        .key(if leads.0.is_some() || leads.1.is_some() {
            "viewer-now"
        } else {
            "viewer-beside"
        })
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
}

/// Whether anything is drawn for `viewer` in the top right corner, and what, where the key leads to
/// `turns_to`.
pub fn corner(
    viewer: Viewer,
    leads: Leads,
    device: Device,
    chapter: Chapter,
) -> Option<El> {
    match viewer {
        Viewer::None => None,
        // A touchscreen has a button for it.
        Viewer::Now | Viewer::Beside if device == Device::Touch => None,
        // Nothing to be seen but the place itself.
        Viewer::Now if leads.0.is_none() && leads.1.is_none() => None,
        Viewer::Now | Viewer::Beside => Some(reminder(device, leads)),
        Viewer::Then => Some(lettering(chapter)),
        Viewer::Film => Some(leader(device, leads.0)),
    }
}
