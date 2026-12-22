//! The keyboard: what each key does in the shell and the game, and the app's key hooks.

use rune::{Key, KeyEvent, Mods, Tx};

use super::Shell;
use crate::app::controls::GameKey;
use crate::hud::model::Device;

/// What a key press did.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KeyOutcome {
    /// The key was the shell's or the game's: nothing else should hear it.
    pub consumed: bool,
    /// The press changed something the view shows.
    pub rebuild: bool,
}

impl Shell {
    /// A key went down. `key` is its game meaning, if it has one.
    pub fn key_down(&mut self, event: &KeyEvent, key: Option<GameKey>, repeat: bool) -> KeyOutcome {
        let shown = KeyOutcome {
            consumed: true,
            rebuild: true,
        };
        let quiet = KeyOutcome {
            consumed: true,
            rebuild: false,
        };
        let ignored = KeyOutcome {
            consumed: false,
            rebuild: false,
        };
        // The keyboard is in use: the HUD shows keys again.
        self.overlays.device = Device::Keys;
        match event.key {
            Key::Escape if self.in_control() => {
                if !repeat {
                    self.toggle_pause();
                }
                shown
            }
            Key::Text(ref text) if text == "," && self.in_control() => {
                if !repeat {
                    self.toggle_settings();
                }
                shown
            }
            Key::Function(1) => {
                if !repeat {
                    self.toggle_stats();
                }
                shown
            }
            Key::Text(ref text) if text.eq_ignore_ascii_case("m") && !self.overlays.paused => {
                if !repeat {
                    self.toggle_mute();
                }
                shown
            }
            Key::Text(ref text) if text.eq_ignore_ascii_case("n") && !self.overlays.paused => {
                if !repeat && self.in_control() {
                    self.step_narration();
                }
                shown
            }
            Key::Text(ref text) if text.eq_ignore_ascii_case("h") && !self.overlays.paused => {
                if !repeat {
                    self.overlays.hints = !self.overlays.hints;
                }
                shown
            }
            // The pause panel is ordinary Rune UI: Tab, Space and Return are its own.
            _ if self.overlays.paused => ignored,
            _ => match key {
                Some(key) => {
                    self.controls.key(key, true, repeat);
                    quiet
                }
                None => ignored,
            },
        }
    }

    /// A key came up.
    pub fn key_up(&mut self, key: Option<GameKey>) -> bool {
        match key {
            Some(key) => {
                self.controls.key(key, false, false);
                true
            }
            None => false,
        }
    }
}

fn game_key(event: &KeyEvent, tx: &Tx) -> Option<GameKey> {
    match tx.physical_key() {
        Some(code) => GameKey::from_physical(code),
        None => GameKey::from_logical(event),
    }
}

/// `App::on_key_capture`: every key going down, before any focused control hears it.
pub fn on_key_down(s: &mut Shell, event: &KeyEvent, tx: &mut Tx) -> bool {
    s.wake_sound();
    let outcome = s.key_down(event, game_key(event, tx), tx.key_repeat());
    if outcome.consumed && !outcome.rebuild {
        tx.live_only();
    }
    outcome.consumed
}

/// `App::on_key_up_capture`: every key coming up.
pub fn on_key_up(s: &mut Shell, event: &KeyEvent, tx: &mut Tx) -> bool {
    let consumed = s.key_up(game_key(event, tx));
    if consumed {
        tx.live_only();
    }
    consumed
}

/// `App::on_modifiers`: Shift sprints.
pub fn on_modifiers(s: &mut Shell, mods: Mods, tx: &mut Tx) {
    s.controls.set_sprint(mods.shift && !s.overlays.paused);
    tx.live_only();
}
