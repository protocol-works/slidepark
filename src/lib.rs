//! The game as a library: everything but the command line, so that another program can host it
//! (the Quest app in `quest/`). `main.rs` is the desktop and browser program.

// The browser build runs only the window path: the headless modes are native tools.
#![cfg_attr(target_arch = "wasm32", allow(dead_code, unused_imports))]

pub mod app;
pub mod assets;
pub mod audio;
pub mod bake;
pub mod clock;
pub mod echo;
pub mod files;
pub mod film;
pub mod game;
pub mod goggles;
pub mod hud;
pub mod hud_state;
pub mod input;
pub mod interact;
pub mod links;
pub mod look;
pub mod narrator;
pub mod neon;
pub mod player;
pub mod portal;
pub mod puzzle;
pub mod quality;
pub mod render;
pub mod route;
pub mod script;
pub mod sea;
pub mod shared;
#[cfg(all(feature = "streaming", not(target_arch = "wasm32")))]
pub mod streaming;
pub mod title;
pub mod vision;
pub mod vr;
#[cfg(target_arch = "wasm32")]
pub mod web;
pub mod world;
pub mod zone;
pub mod zones;
