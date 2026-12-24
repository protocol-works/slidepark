//! slidepark as a native OpenXR app for Meta Quest.
//!
//! The game is the same one the window runs: this crate reads its files from the APK
//! ([`pack`]), turns the headset and controllers into its [`Input`](slidepark::input::Input)
//! ([`rig`], [`play`]) and draws its scenes once per eye ([`draw`]). Build and run it with
//! `quest/run.sh`; `examples/stereo.rs` draws the same pictures without a headset.

pub mod acting;
pub mod draw;
pub mod drs;
pub mod hands;
pub mod hud;
pub mod layers;
pub mod loading;
pub mod locomotion;
pub mod menu;
pub mod pack;
pub mod play;
pub mod rig;
pub mod toolbelt;
pub mod trial;
pub mod visuals;
pub mod warm;
pub mod weigh;

#[cfg(target_os = "android")]
mod overlays;
#[cfg(target_os = "android")]
mod run;
#[cfg(target_os = "android")]
mod settings;

/// Where `NativeActivity` starts the app, on a thread of its own.
#[cfg(target_os = "android")]
#[expect(
    unsafe_code,
    reason = "Android finds the entry point by its unmangled name"
)]
#[unsafe(no_mangle)]
fn android_main(app: android_activity::AndroidApp) {
    match run::run(&app) {
        Ok(()) => println!("slidepark: closed"),
        Err(e) => eprintln!("slidepark: stopped: {e}"),
    }
}
