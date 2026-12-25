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

/// The year of that day.
pub const fn year(chapter: Chapter) -> &'static str {
    match chapter {
        Chapter::Home | Chapter::Farewell => "1989",
        _ => "1988",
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

/// What is written over the picture, for its top right corner, and the key to what is next, where that does anything.
fn lettering(device: Device, leads: Option<Leads>, chapter: Chapter) -> El {
    let line = |words: &'static str, size: f32| {
        text(words)
            .font(recorder(size))
            .align(Align::End)
            .color(phosphor(0.95))
            .text_shadow(0.0, 0.0, 10.0, phosphor(0.55))
            .halo()
    };
    let head = col()
        .key("viewer-then")
        .items_end()
        .gap(3.0)
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(line("THEN ▶", 27.0))
        .child(line(day(chapter), 15.0));
    // A touchscreen has a button for it, and at the very end nobody is sent away from what there is to be seen.
    match leads {
        Some(leads) if device != Device::Touch && chapter != Chapter::Farewell => {
            head.child(switch(device, leads, chapter))
        }
        _ => head,
    }
}

/// What the lens of 1936 writes over its picture, the head of a reel, and the key to what is next.
pub fn leader(device: Device, leads: Leads, chapter: Chapter) -> El {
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
    head.child(switch(device, leads, chapter))
}

/// What the key leads to: a view, and what the room calls it if the usual words do not do.
pub type Leads = (Option<View>, Option<&'static str>);

/// The key, and what it leads to: a year goes by its number, so that no two have the same name.
/// The arrow says that it is a way there; without it the name is read as that of where one is.
fn switch(device: Device, (turns_to, words): Leads, chapter: Chapter) -> El {
    row()
        .items_center()
        .gap(6.0)
        .child(cap(key(device, chapter), device))
        .child(caption("→"))
        .child(caption(words.unwrap_or(match turns_to {
            None => "TODAY",
            Some(View::Then) => year(chapter),
            Some(View::Film) => "1936",
            Some(View::Beside) => "BESIDE",
        })))
}

/// What switches them on.
const fn key(device: Device, chapter: Chapter) -> &'static str {
    match device {
        Device::Keys => "V",
        Device::Pad => "RB",
        Device::Touch => year(chapter),
    }
}

/// The call to put them on for the last look, for the middle of the picture: nothing goes on
/// until they are.
pub fn call(device: Device, chapter: Chapter) -> El {
    row()
        .key("viewer-call")
        .items_center()
        .gap(14.0)
        .transition(Transition::opacity())
        .transition_motion(GLIDE, GLIDE_EXIT)
        .child(cap(key(device, chapter), device))
        .child(
            text("PUT THE GOGGLES ON")
                .font(sign(17.0, 620.0))
                .color(cream(1.0))
                .halo(),
        )
}

/// The reminder of how to switch them: on, or with the diamond, which writes nothing, off again.
pub fn reminder(device: Device, leads: Leads, chapter: Chapter) -> El {
    switch(device, leads, chapter)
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
/// that, or does nothing.
pub fn corner(
    viewer: Viewer,
    leads: Option<Leads>,
    device: Device,
    chapter: Chapter,
) -> Option<El> {
    let does = leads;
    let leads = leads.unwrap_or_default();
    match viewer {
        Viewer::None => None,
        // A touchscreen has a button for it.
        Viewer::Now | Viewer::Beside if device == Device::Touch => None,
        // Nothing to be seen but the place itself.
        Viewer::Now if leads.0.is_none() && leads.1.is_none() => None,
        Viewer::Now | Viewer::Beside => Some(reminder(device, leads, chapter)),
        Viewer::Then => Some(lettering(device, does, chapter)),
        Viewer::Film => Some(leader(device, leads, chapter)),
    }
}
