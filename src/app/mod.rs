//! The ways to run slidepark: the window (a Rune app around the game), the scripted
//! playthrough and the shot sheet (also with the HUD composited in), and the frame-by-frame
//! look at every change of scene.

pub mod boot;
pub mod by_word;
pub mod capture;
pub mod controls;
pub mod export;
pub mod hud_capture;
pub mod icons;
pub mod pace;
pub mod pad;
pub mod playthrough;
pub mod seams;
pub mod shell;
#[cfg(test)]
mod shell_tests;
pub mod stick;
pub mod touch;
#[cfg(test)]
mod touch_tests;
pub mod window;
