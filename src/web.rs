//! The browser build's entry point and its side of the page's downloader.
//!
//! The page (`web/index.html`) fetches `assets/manifest.txt` and then every file in it, and
//! keeps the download's state on `globalThis.slidepark`:
//!
//! | field | meaning |
//! | --- | --- |
//! | `total`, `loaded` | bytes in all (from the manifest) and bytes downloaded |
//! | `item` | the file arriving now |
//! | `take()` | the `[path, Uint8Array]` pairs that arrived since the last call |
//! | `groupDone(name)` | whether every file of a group (a scene, or `sound`) has arrived |
//! | `error` | why the download failed, or `null` |
//!
//! [`PageSource`] reads that once per frame and moves the files that arrived into the game's
//! memory, so the page holds each file only until the game has it.

use js_sys::{Array, Function, Reflect, Uint8Array};
use wasm_bindgen::{JsCast, JsValue};

use crate::app::boot::{self, Progress, Source, Start};
use crate::assets::shrink::TextureSize;
use crate::files::{Bytes, Files};
use crate::quality::starting_preset;

/// Starts the game in the page.
pub fn run() {
    // A phone or tablet (as the page tells it) renders fewer pixels and keeps its textures
    // smaller: the whole park must fit in a mobile browser's memory.
    // Low, asked for or found to be right for the device, also means smaller textures.
    let hints = crate::quality::host_hints();
    let mobile = hints.mobile;
    // `?quality=low|balanced|high|auto` on the page's address; automatic otherwise.
    let quality = crate::quality::host_choice().flatten();
    let start = Start {
        pixel_budget: crate::quality::web_pixel_budget(mobile),
        textures: TextureSize::of(mobile, starting_preset(quality, &hints)),
        mute: false,
        quality,
        // `?taa=off|native|upscaled`; upscaled otherwise.
        taa: crate::quality::host_temporal(),
        home_hint: crate::quality::device_field("homeScreenHint").is_some_and(|v| v.is_truthy()),
        // `?zone=hall`: on foot in that room; the observatory's title otherwise.
        zone: crate::quality::device_field("zone")
            .and_then(|v| v.as_string())
            .and_then(|name| crate::world::zone_index(name.trim()))
            .unwrap_or(0),
    };
    match boot::app(Box::new(PageSource), start) {
        Ok(app) => app.run(),
        // The page shows it in the place of the loading screen.
        Err(e) => wasm_bindgen::throw_str(&e.to_string()),
    }
}

/// The player closed the Home Screen card: the page remembers it for later visits.
pub fn forget_home_hint() {
    if let Some(dismiss) = crate::quality::device_field("dismissHomeScreenHint")
        .and_then(|f| f.dyn_into::<Function>().ok())
    {
        // The page only writes to its local storage; nothing to report if it cannot.
        let _ = dismiss.call0(&JsValue::UNDEFINED);
    }
}

/// The page's downloader.
struct PageSource;

fn state() -> Result<JsValue, String> {
    Reflect::get(&js_sys::global(), &"slidepark".into())
        .ok()
        .filter(|v| v.is_object())
        .ok_or_else(|| "the page did not start the download".to_owned())
}

fn number(object: &JsValue, key: &str) -> f64 {
    Reflect::get(object, &key.into())
        .ok()
        .and_then(|v| v.as_f64())
        .unwrap_or(0.0)
}

impl Source for PageSource {
    fn poll(&mut self, files: &Files) -> Result<Progress, String> {
        let state = state()?;
        if let Some(error) = Reflect::get(&state, &"error".into())
            .ok()
            .and_then(|v| v.as_string())
        {
            return Err(error);
        }
        if let Some(take) = Reflect::get(&state, &"take".into())
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok())
            && let Ok(arrived) = take.call0(&state)
            && let Ok(arrived) = arrived.dyn_into::<Array>()
        {
            for pair in arrived.iter() {
                let Ok(pair) = pair.dyn_into::<Array>() else {
                    continue;
                };
                let (Some(path), Ok(bytes)) = (
                    pair.get(0).as_string(),
                    pair.get(1).dyn_into::<Uint8Array>(),
                ) else {
                    continue;
                };
                files.insert(path, Bytes::from(bytes.to_vec()));
            }
        }
        Ok(Progress {
            loaded: number(&state, "loaded") as u64,
            total: number(&state, "total") as u64,
            item: Reflect::get(&state, &"item".into())
                .ok()
                .and_then(|v| v.as_string())
                .unwrap_or_default(),
        })
    }

    fn group_done(&self, group: &str) -> bool {
        let Ok(state) = state() else {
            return false;
        };
        Reflect::get(&state, &"groupDone".into())
            .ok()
            .and_then(|f| f.dyn_into::<Function>().ok())
            .and_then(|f| f.call1(&state, &group.into()).ok())
            .is_some_and(|done| done.is_truthy())
    }
}
