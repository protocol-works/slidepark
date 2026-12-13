//! What the on-screen HUD shows: plain data, filled by the game once per simulation tick.
//!
//! Nothing here depends on the engine or on a UI framework. The game owns one [`HudState`]
//! and updates it in place (`Game::hud()` hands out a reference); the HUD only reads it.
//! The shape is stable: fields are added, never renamed.

#![allow(
    dead_code,
    reason = "read by the HUD, which lives on another branch until the merge"
)]

/// Number of zones (and so of puzzles) in the park.
pub const ZONE_COUNT: usize = 4;
/// Most toasts kept at once; older ones are dropped first.
pub const MAX_TOASTS: usize = 4;

/// The broad state of the game, deciding which HUD layers are shown.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Phase {
    /// The title moment: the camera orbits the telescope. Show only the title prompt.
    #[default]
    Title,
    /// Enter was pressed: the camera glides to the player's eyes. Fade the title prompt out
    /// (see [`HudState::title_fade`]) and the play HUD in.
    Starting,
    /// On foot in a zone, in control.
    Playing,
    /// On a slide or the tram (including the moment of climbing in). No prompts.
    Riding,
}

/// What pressing the interact key would do right now.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Prompt {
    /// The action, capitalised: "Pick up", "Fit", "Turn", "Ride".
    pub verb: &'static str,
    /// What it acts on, lower case: "handwheel", "valve", "slide".
    pub object: &'static str,
    /// `false` when the action is not possible yet; then [`Self::reason`] says why and the
    /// HUD should draw the prompt dimmed.
    pub available: bool,
    /// Why the action is unavailable ("The valve has no handwheel"), or `""`.
    pub reason: &'static str,
    /// For actions that need the key held: progress `0.0..=1.0`. `0.0` otherwise.
    pub hold: f32,
}

/// Progress of one zone's puzzle.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PuzzleProgress {
    /// Display name of the zone ("Observatory").
    pub zone: &'static str,
    /// Steps completed.
    pub done: u8,
    /// Steps in total (`0` when the zone is not loaded).
    pub total: u8,
    /// The exit of this zone is unlocked.
    pub solved: bool,
}

/// A short message that appears and fades ("Water is running").
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Toast {
    /// The message.
    pub text: &'static str,
    /// Seconds since it appeared.
    pub age: f32,
    /// Seconds it stays in total; the game removes it after that.
    pub ttl: f32,
}

/// Everything the HUD shows.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudState {
    /// The broad state of the game.
    pub phase: Phase,
    /// `1.0` while the title prompt is fully shown, easing to `0.0` during [`Phase::Starting`];
    /// `0.0` afterwards.
    pub title_fade: f32,
    /// The game's title, for the title prompt.
    pub title: &'static str,
    /// The line under the title ("Press Enter").
    pub title_prompt: &'static str,
    /// Registry index of the zone the player is in, or was last in while riding.
    pub zone_index: usize,
    /// Display name of that zone ("Observatory"), or of the ride while riding ("Slide", "Tram").
    pub zone_name: &'static str,
    /// The current objective, one short sentence; `""` when there is none.
    pub objective: &'static str,
    /// What the interact key would do with the thing under the reticle, if anything.
    pub prompt: Option<Prompt>,
    /// Whether the reticle should be drawn (on foot, in control).
    pub reticle: bool,
    /// Name of the carried object ("handwheel"), if any.
    pub carrying: Option<&'static str>,
    /// Puzzle progress of every zone, in registry order.
    pub puzzles: [PuzzleProgress; ZONE_COUNT],
    /// Transient messages, oldest first, at most [`MAX_TOASTS`].
    pub toasts: Vec<Toast>,
    /// Whether the mouse pointer is captured by the window (set by the window shell through
    /// `Game::set_pointer_captured`; always `false` in headless runs).
    pub pointer_captured: bool,
}

impl HudState {
    /// Adds a toast, dropping the oldest when the queue is full.
    pub fn push_toast(&mut self, text: &'static str) {
        if self.toasts.len() >= MAX_TOASTS {
            self.toasts.remove(0);
        }
        self.toasts.push(Toast {
            text,
            age: 0.0,
            ttl: 4.5,
        });
    }

    /// Ages the toasts by `dt` seconds and removes the expired ones.
    pub fn age_toasts(&mut self, dt: f32) {
        for toast in &mut self.toasts {
            toast.age += dt;
        }
        self.toasts.retain(|t| t.age < t.ttl);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toasts_expire_and_the_queue_is_bounded() {
        let mut hud = HudState::default();
        for _ in 0..MAX_TOASTS + 2 {
            hud.push_toast("hello");
        }
        assert_eq!(hud.toasts.len(), MAX_TOASTS);
        hud.age_toasts(10.0);
        assert!(hud.toasts.is_empty());
    }
}
