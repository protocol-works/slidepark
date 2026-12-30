//! What the on-screen HUD shows: plain data, filled by the game once per simulation tick.
//!
//! Nothing here depends on the engine or on a UI framework. The game owns one [`HudState`]
//! and updates it in place (`Game::hud()` hands out a reference); the HUD only reads it.
//! The shape is stable: fields are added, never renamed.

use crate::goggles::{View, Viewer};
use crate::narrator::Line;
use crate::zones::{CINEMA, DEPOT, GREENHOUSE, HOUSE, TERMINUS};

/// Number of stops on the park's map: the four buildings with a puzzle, which come first in the
/// zone registry. A zone past them is not on the map.
pub const STOP_COUNT: usize = 4;

/// The stop on the map that `zone` passes for: the rooms under the hill are where the greenhouse
/// should have been, the rooms of the film are the cinema's, and those of the last lap lie beyond the
/// depot.
pub fn map_stop(zone: usize) -> usize {
    match zone {
        0..STOP_COUNT => zone,
        STOP_COUNT..HOUSE => GREENHOUSE,
        HOUSE..TERMINUS => CINEMA,
        _ => DEPOT,
    }
}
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

/// How far the story has come, for what the signs on the HUD say.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, PartialOrd, Ord)]
pub enum Chapter {
    /// The first lap, as on the map.
    #[default]
    Park,
    /// The second: the map is wrong, and the HUD goes on reading from it.
    Astray,
    /// Back on the map, with the goggles.
    Home,
    /// And after the last look through them.
    Farewell,
    /// The third lap: the goggles show the summer of 1936.
    Summer,
    /// The last lap: the tram has gone up into the sky.
    Late,
}

/// A wheel that is turned by going round with the hand on its rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Turning {
    /// Which way it opens as the player sees it: `1.0` anticlockwise, `-1.0` clockwise, `0.0` if it
    /// goes one way as well as the other.
    pub way: f32,
    /// Where on the rim the hand is, radians anticlockwise from the right, while one is on it.
    pub hand: Option<f32>,
}

/// What the player wants of the narrator.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Narration {
    /// The voice, and what it says at the foot of the picture.
    #[default]
    Voice,
    /// Only the latter.
    Subtitles,
    /// Neither.
    Off,
}

impl Narration {
    /// Every choice, in the order the key steps through them.
    pub const ALL: [Self; 3] = [Self::Voice, Self::Subtitles, Self::Off];

    /// The one after this.
    pub fn next(self) -> Self {
        match self {
            Self::Voice => Self::Subtitles,
            Self::Subtitles => Self::Off,
            Self::Off => Self::Voice,
        }
    }

    /// What it is called on a button.
    pub fn label(self) -> &'static str {
        match self {
            Self::Voice => "Voice",
            Self::Subtitles => "Subtitles",
            Self::Off => "Off",
        }
    }

    /// What a toast says about it.
    pub fn told(self) -> &'static str {
        match self {
            Self::Voice => "Narrator: voice and subtitles",
            Self::Subtitles => "Narrator: subtitles only",
            Self::Off => "Narrator: off",
        }
    }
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
    /// Why the action is unavailable ("The valve has no handwheel"), or `""`. Where it is available, what there
    /// is to be said about whoever it is done to.
    pub reason: &'static str,
    /// For actions that need the key held: progress `0.0..=1.0`. `0.0` otherwise.
    pub hold: f32,
    /// The wheel, if it is one.
    pub wheel: Option<Turning>,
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

/// What the hint key has said last, or that there is such a key.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct HintLine {
    /// The line, or `""` if all there is to say is that one can ask.
    pub says: &'static str,
    /// Whether the key has something plainer to say.
    pub more: bool,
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
    /// Registry index of the zone the player is in, or was last in while riding. From
    /// [`STOP_COUNT`] on it is a place that is not on the park's map.
    pub zone_index: usize,
    /// How far the story has come.
    pub chapter: Chapter,
    /// How far into that chapter: the hall's right mouths found, the reels brought back or the
    /// constellations lit so far. The narrator goes by it to tell one visit from the next.
    pub depth: u8,
    /// Display name of that zone ("Observatory"), or of the ride while riding ("Slide", "Tram").
    pub zone_name: &'static str,
    /// The current objective, one short sentence; `""` when there is none.
    pub objective: &'static str,
    /// What the hint key has said about it, while that is up.
    pub hint: Option<HintLine>,
    /// What the interact key would do with the thing under the reticle, if anything.
    pub prompt: Option<Prompt>,
    /// Whether the reticle should be drawn (on foot, in control).
    pub reticle: bool,
    /// Name of the carried object ("handwheel"), if any.
    pub carrying: Option<&'static str>,
    /// Puzzle progress of every zone, in registry order.
    pub puzzles: [PuzzleProgress; STOP_COUNT],
    /// The then-and-now goggles, as the player has them.
    pub viewer: Viewer,
    /// What switching them leads to: `None` is the park as it is.
    pub turns_to: Option<View>,
    /// What the room calls that, where the usual words do not do.
    pub leads_to: Option<&'static str>,
    /// Whether the room keeps the goggles on what they show now, and their key does nothing.
    pub fixed: bool,
    /// There is something to look at that nothing on the screen may stand in front of: no way on,
    /// no strip of stops.
    pub quiet: bool,
    /// The picture is to be looked at with nothing at all over it.
    pub bare: bool,
    /// Transient messages, oldest first, at most [`MAX_TOASTS`].
    pub toasts: Vec<Toast>,
    /// What the narrator is saying. It is there whether or not the player wants to read or hear it:
    /// see [`Narration`].
    pub subtitle: Option<&'static Line>,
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

    /// Takes back a toast that is not true any more.
    pub fn drop_toast(&mut self, text: &str) {
        self.toasts.retain(|toast| toast.text != text);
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
        hud.push_toast("not for long");
        hud.drop_toast("not for long");
        assert!(hud.toasts.iter().all(|toast| toast.text == "hello"));
        hud.age_toasts(10.0);
        assert!(hud.toasts.is_empty());
    }
}
