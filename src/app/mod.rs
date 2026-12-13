//! The ways to run slidepark: the window (a Rune app around the game), the scripted
//! playthrough and the shot sheet, and the same with the HUD composited in.

pub mod capture;
pub mod controls;
pub mod hud_capture;
pub mod playthrough;
pub mod shell;
#[cfg(test)]
mod shell_tests;
pub mod window;
