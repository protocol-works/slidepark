//! Fills a [`HudState`] from the game.
//!
//! The game's own `HudState` (title sequence, puzzles, carried objects) is being written on the
//! gameplay branch. Until `Game::hud()` exists, this adapter derives everything it can from the
//! game's public state, so the HUD is complete over today's walk-and-ride loop: a title moment,
//! the zone, an objective, the ride prompt, which stops were reached and a toast for the torch.
//! Once the game owns a `HudState`, [`Source::tick`] shrinks to copying it.

use crate::game::{Event, Game, Mode};
use crate::hud_state::{HudState, Phase, Prompt, PuzzleProgress, ZONE_COUNT};
use crate::input::Input;

/// Seconds the title prompt takes to fade once Enter is pressed.
const START_SECONDS: f32 = 1.2;

/// Display names of the stops, in route order.
pub const STOP_NAMES: [&str; ZONE_COUNT] = ["Observatory", "Greenhouse", "Cinema", "Depot"];

const OBJECTIVES: [&str; ZONE_COUNT] = [
    "Find the slide down to the greenhouse",
    "Find the slide down to the cinema",
    "Find the slide down to the depot",
    "Find the tram back up the hill",
];

/// Derives the HUD's state from the game, tick by tick.
#[derive(Debug)]
pub struct Source {
    hud: HudState,
    /// Seconds since Enter was pressed at the title; `None` while the title is up.
    started: Option<f32>,
    ridden: [bool; ZONE_COUNT],
    /// The torch as this adapter counts it: the game keeps its own flag private.
    torch: bool,
}

impl Source {
    /// A source that opens on the title, or goes straight to play with `skip_title`.
    pub fn new(skip_title: bool) -> Self {
        Self {
            hud: HudState {
                title: "SLIDEPARK",
                title_prompt: "Press Enter",
                title_fade: 1.0,
                ..HudState::default()
            },
            started: skip_title.then_some(START_SECONDS),
            ridden: [false; ZONE_COUNT],
            torch: false,
        }
    }

    /// The state as of the last tick.
    pub fn hud(&self) -> &HudState {
        &self.hud
    }

    /// Whether the player controls the game: `false` while the title is up.
    pub fn in_control(&self) -> bool {
        self.started.is_some()
    }

    /// Tells the HUD whether the mouse is captured.
    pub fn set_pointer_captured(&mut self, captured: bool) {
        self.hud.pointer_captured = captured;
    }

    /// Updates the state after the game stepped by `dt` with `input`, which produced `event`.
    pub fn tick(&mut self, game: &Game, input: &Input, event: Option<Event>, dt: f32) {
        let hud = &mut self.hud;
        hud.age_toasts(dt);
        match &mut self.started {
            None if input.start => self.started = Some(0.0),
            None => {}
            Some(t) => *t += dt,
        }
        let since_start = self.started;
        hud.title_fade = match since_start {
            None => 1.0,
            Some(t) => {
                let k = (1.0 - t / START_SECONDS).clamp(0.0, 1.0);
                k * k * (3.0 - 2.0 * k)
            }
        };

        if input.flashlight && since_start.is_some() && matches!(game.mode(), Mode::Walk { .. }) {
            self.torch = !self.torch;
            hud.push_toast(if self.torch {
                "Torch on."
            } else {
                "Torch off."
            });
        }
        match event {
            Some(Event::RideStarted(link)) => {
                if let Some(done) = self.ridden.get_mut(link) {
                    *done = true;
                }
            }
            Some(Event::ZoneCompleted(_)) => hud.push_toast("That is the way down."),
            Some(Event::Arrived(_)) | None => {}
        }

        let tram = ZONE_COUNT - 1;
        let (phase, zone, name) = match game.mode() {
            Mode::Walk { zone } => (Phase::Playing, zone, STOP_NAMES.get(zone).copied()),
            Mode::Enter { zone, .. } => (Phase::Riding, zone, STOP_NAMES.get(zone).copied()),
            Mode::Ride { link, .. } => (
                Phase::Riding,
                link,
                Some(if link == tram { "Tram" } else { "Slide" }),
            ),
        };
        hud.phase = match since_start {
            None => Phase::Title,
            Some(t) if t < START_SECONDS => Phase::Starting,
            Some(_) => phase,
        };
        hud.zone_index = zone;
        hud.zone_name = name.unwrap_or("");
        let on_foot = hud.phase == Phase::Playing;
        hud.reticle = on_foot;
        hud.objective = if on_foot {
            OBJECTIVES.get(zone).copied().unwrap_or("")
        } else {
            ""
        };
        hud.prompt = (on_foot && game.can_interact()).then_some(Prompt {
            verb: if zone == tram { "Board" } else { "Ride" },
            object: if zone == tram { "tram" } else { "slide" },
            available: true,
            reason: "",
            hold: 0.0,
        });
        for (i, puzzle) in hud.puzzles.iter_mut().enumerate() {
            let loaded = game.world.zone(i).is_some();
            *puzzle = PuzzleProgress {
                zone: STOP_NAMES[i],
                done: u8::from(self.ridden[i]),
                total: u8::from(loaded),
                // Nothing locks a ride yet: every loaded link is open.
                solved: game.world.link(i).is_some(),
            };
        }
    }
}
