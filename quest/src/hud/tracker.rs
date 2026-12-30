//! Deterministic explicit-`dt` VR HUD state tracker mirroring desktop [`slidepark::hud::model::ModelTracker`].
//!
//! Computes transient windows for the 4-stop progress strip (`6.5 s` on foot, `4.5 s` on rides),
//! fresh vs settled objective captions (`9.0 s`), departure-board split-flap stop-name turning
//! (`2.0 s` delay, `0.09 s`/flap), and per-`(zone, chapter)` arrival & `Farewell` cards (`0.6 s`
//! delay, `5.5 s` duration) without touching wall-clock timers.

use slidepark::goggles::Viewer;
use slidepark::hud::strip::{self, Signs};
use slidepark::hud_state::{Chapter, HudState, Phase, PuzzleProgress, STOP_COUNT, map_stop};
use slidepark::zones::{HOUSE, ZONES};

use crate::hands::Told;

/// Seconds a zone arrival or `Farewell` card stays up once shown.
pub const CARD_SECONDS: f32 = 5.5;
/// Seconds after arrival before the card appears.
pub const CARD_DELAY: f32 = 0.6;
/// Seconds on foot before stop names begin turning on the departure strip.
const TURN_DELAY: f32 = 2.0;
/// Seconds between consecutive split-flap steps on the departure strip.
const FLAP_SECONDS: f32 = 0.09;
/// Seconds the 4-stop progress strip stays visible after a state change `(on_foot, riding)`.
pub const STRIP_SECONDS: (f32, f32) = (6.5, 4.5);
/// Seconds an objective stands out with its brass `"OBJECTIVE"` caption and rule.
pub const FRESH_SECONDS: f32 = 9.0;

/// Quantized live frame-telemetry readout displayed in `VrMenu` and the optional `Stats` pill.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct VrStatsSnapshot {
    /// Frames per second × 10 (e.g. `798` = `79.8 fps`).
    pub fps_tenths: u16,
    /// CPU game + draw time per frame in tenths of a millisecond (e.g. `62` = `6.2 ms`).
    pub cpu_ms_tenths: u16,
    /// Active 3D draw calls last frame.
    pub draw_calls: u16,
    /// Active triangles in thousands (`triangles / 1000`).
    pub tris_k: u16,
}

impl VrStatsSnapshot {
    /// Formats a compact single-line telemetry summary.
    pub fn format_line(self) -> String {
        if self.fps_tenths == 0 && self.draw_calls == 0 {
            return String::from("TELEMETRY WARMING…");
        }
        format!(
            "{}.{} FPS · {}.{} MS CPU · {} DRAWS · {}K TRIS",
            self.fps_tenths / 10,
            self.fps_tenths % 10,
            self.cpu_ms_tenths / 10,
            self.cpu_ms_tenths % 10,
            self.draw_calls,
            self.tris_k,
        )
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
struct ShownStrip {
    phase: Phase,
    /// The room, and how far the story is in it.
    place: (usize, u8),
    puzzles: [PuzzleProgress; STOP_COUNT],
    signs: Signs,
}

/// Resolved per-frame snapshot driving [`super::VrHud`], [`super::banner::VrBanner`], and
/// [`super::pins::VrPins`].
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TrackedHud {
    /// Elapsed deterministic HUD clock in seconds.
    pub time: f32,
    /// Map stop index (`0..STOP_COUNT`; underground rooms map to `GREENHOUSE`).
    pub map_stop: usize,
    /// Stops the player has stood in on foot.
    pub seen: [bool; STOP_COUNT],
    /// Split-flap departure-board signs for the 4 stops.
    pub signs: Signs,
    /// Whether the 4-stop progress strip should be shown right now.
    pub show_strip: bool,
    /// Quantized fade envelope (`0..=16`) of the 4-stop progress strip.
    pub strip_fade_step: u8,
    /// Whether the objective is in its `9.0 s` fresh news state.
    pub fresh_objective: bool,
    /// Active arrival or `Farewell` card `(zone_index, chapter, fade_step 1..=16)`.
    pub card: Option<(usize, Chapter, u8)>,
    /// What there is to say about the player's hands. The tracker does not know: whoever has the hands
    /// fills it in.
    pub told: Told,
    /// Effective `bare` flag (`hud.bare || closing`), hiding normal HUD elements while letting
    /// `Chapter::Farewell`'s end card stand alone.
    pub bare: bool,
}

impl Default for TrackedHud {
    fn default() -> Self {
        Self {
            time: 0.0,
            map_stop: 0,
            seen: [false; STOP_COUNT],
            signs: Signs::default(),
            show_strip: false,
            strip_fade_step: 0,
            fresh_objective: false,
            card: None,
            told: Told::default(),
            bare: false,
        }
    }
}

/// Stateful deterministic tracker translating [`HudState`] transitions into [`TrackedHud`].
#[derive(Clone, Debug)]
pub struct VrHudTracker {
    now: f32,
    shown_strip: Option<ShownStrip>,
    strip_until: f32,
    fresh_until: f32,
    last_objective: &'static str,
    last_strip_up: bool,
    last_viewer: Viewer,
    place: Option<(usize, Chapter)>,
    card_window: Option<(f32, f32)>,
    announced: [Option<Chapter>; ZONES.len()],
    told_lost: Option<u8>,
    turning_start: Option<f32>,
    seen: [bool; STOP_COUNT],
}

impl Default for VrHudTracker {
    fn default() -> Self {
        Self {
            now: 0.0,
            shown_strip: None,
            strip_until: 0.0,
            fresh_until: 0.0,
            last_objective: "",
            last_strip_up: false,
            last_viewer: Viewer::None,
            place: None,
            card_window: None,
            announced: [None; ZONES.len()],
            told_lost: None,
            turning_start: None,
            seen: [false; STOP_COUNT],
        }
    }
}

impl VrHudTracker {
    /// Advances all HUD timers by `dt` seconds against `hud` and returns the resolved snapshot.
    pub fn step(&mut self, dt: f32, hud: &HudState) -> TrackedHud {
        if dt.is_finite() && dt > 0.0 {
            self.now += dt;
        }
        let now = self.now;
        let on_foot = hud.phase == Phase::Playing;
        let map_stop = map_stop(hud.zone_index);

        if hud.phase == Phase::Title {
            self.announced = [None; ZONES.len()];
            self.seen = [false; STOP_COUNT];
        }
        if on_foot {
            self.seen[map_stop] = true;
        }

        // Putting the goggles on clears any pending arrival card unless the card belongs to `Then`.
        if hud.viewer != self.last_viewer && matches!(hud.viewer, Viewer::Then | Viewer::Film) {
            self.card_window = None;
        }
        self.last_viewer = hud.viewer;

        let place = on_foot.then_some((hud.zone_index, hud.chapter));
        if place != self.place {
            self.place = place;
            self.card_window = None;
            if let Some((index, chapter)) = place
                && let Some(slot) = self.announced.get_mut(index)
                && *slot != Some(chapter)
            {
                *slot = Some(chapter);
                // The picture house does not need another once the film is over.
                let silent = chapter == Chapter::Late && index == HOUSE;
                self.card_window =
                    (!silent).then_some((now + CARD_DELAY, now + CARD_DELAY + CARD_SECONDS));
            }
        }

        let card = self.card_window.and_then(|(from, until)| {
            if !(from..until).contains(&now) {
                return None;
            }
            let (zone, chapter) = self.place?;
            let fade_in = ((now - from) / 0.45).clamp(0.0, 1.0);
            let fade_out = ((until - now) / 0.65).clamp(0.0, 1.0);
            let step = (fade_in.min(fade_out) * 16.0).round().clamp(1.0, 16.0) as u8;
            Some((zone, chapter, step))
        });

        let signs = self.step_signs(hud, now);
        let (show_strip, strip_fade_step) = self.step_strip(hud, signs, now);

        if hud.objective != self.last_objective || (show_strip && !self.last_strip_up) {
            self.fresh_until = now + FRESH_SECONDS;
        }
        self.last_objective = hud.objective;
        self.last_strip_up = show_strip;

        let closing = matches!(card, Some((_, Chapter::Farewell, _)));
        TrackedHud {
            time: now,
            map_stop,
            seen: self.seen,
            signs,
            show_strip,
            strip_fade_step,
            fresh_objective: now < self.fresh_until,
            card,
            told: Told::default(),
            bare: hud.bare || closing,
        }
    }

    fn step_strip(&mut self, hud: &HudState, signs: Signs, now: f32) -> (bool, u8) {
        let shown = ShownStrip {
            phase: hud.phase,
            place: (hud.zone_index, hud.depth),
            puzzles: hud.puzzles,
            signs,
        };
        if self.shown_strip != Some(shown) {
            self.shown_strip = Some(shown);
            let (foot, ride) = STRIP_SECONDS;
            let stays = if hud.phase == Phase::Riding {
                ride
            } else {
                foot
            };
            self.strip_until = now + stays;
        }
        if hud.quiet
            || hud.chapter == Chapter::Farewell
            // The slides of 1936 are for looking at.
            || (hud.chapter == Chapter::Summer && hud.phase == Phase::Riding)
            || !matches!(hud.phase, Phase::Playing | Phase::Riding)
            || now >= self.strip_until
        {
            return (false, 0);
        }
        let rem = self.strip_until - now;
        let alpha = (rem / 0.55).clamp(0.0, 1.0);
        let step = (alpha * 16.0).round().clamp(1.0, 16.0) as u8;
        (true, step)
    }

    fn step_signs(&mut self, hud: &HudState, now: f32) -> Signs {
        let to = strip::forgotten((hud.chapter, hud.depth));
        let lost = *self.told_lost.get_or_insert(to);
        let mut signs = Signs { lost, turn: None };
        if lost != to && hud.phase == Phase::Playing {
            let start = *self.turning_start.get_or_insert(now + TURN_DELAY);
            let flap = ((now - start) / FLAP_SECONDS).max(0.0) as u8;
            signs.turn = Some((to, flap));
        }
        let turned = signs.turn.is_some_and(|(_, flap)| flap >= strip::FLAPS);
        if turned || hud.phase == Phase::Title {
            self.told_lost = Some(to);
            self.turning_start = None;
            signs = Signs {
                lost: to,
                turn: None,
            };
        }
        signs
    }
}
