//! What the HUD view is built from.
//!
//! [`HudModel`] is the part of the game's [`HudState`] that decides which elements exist and
//! what they say. The view is rebuilt only when it changes. Everything that moves continuously
//! (the title fade, a held key's progress, labels tracking the 3D scene, the statistics) is a
//! [`HudLive`] value instead: Rune repaints those without running the view again.

use rune::{Live, LiveText};

use crate::app::touch::TouchButton;
use crate::goggles::{View, Viewer};
use crate::hud::settings::{AaMode, DEFAULT_FOV_DEG, PauseTab};
use crate::hud::strip::{self, Signs};
use crate::hud_state::{Chapter, HintLine, HudState, Narration, Phase, PuzzleProgress, STOP_COUNT, map_stop};
use crate::narrator::Line;
use crate::quality::{QualityPreset, TemporalAa};
use crate::zones::{HOUSE, ZONES};

/// Seconds a zone's title card stays up after arrival.
const CARD_SECONDS: f64 = 5.5;
/// Seconds after arrival before the card appears, so it lands once the fade-in has begun.
const CARD_DELAY: f64 = 0.6;
/// Seconds on foot before the names on the stop strip begin to turn, when they have to, and
/// between one flap and the next.
const TURN_DELAY: f64 = 2.0;
const FLAP_SECONDS: f64 = 0.09;

/// A wheel under the reticle, as far as the HUD's structure depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WheelView {
    /// A hand is on it.
    pub held: bool,
    /// The way it opens, as the player sees it, if it opens one way only.
    pub clockwise: Option<bool>,
}

/// The interaction prompt as drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PromptView {
    /// The action ("Pick up").
    pub verb: &'static str,
    /// What it acts on ("handwheel").
    pub object: &'static str,
    /// Whether the action is possible now.
    pub available: bool,
    /// Why not, when it is not; when it is, a line about whoever it is done to.
    pub reason: &'static str,
    /// The action needs the key held; a progress bar is shown.
    pub holds: bool,
    /// It is a wheel to go round with.
    pub wheel: Option<WheelView>,
}

/// A toast with a stable identity.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ToastView {
    /// Identity among the toasts on screen, so one keeps its place as others leave.
    pub id: u32,
    /// The message.
    pub text: &'static str,
}

/// The label floating over the fixture under the reticle.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TargetLabel {
    /// The fixture's name.
    pub name: &'static str,
    /// A second line ("Seized"), or empty.
    pub note: &'static str,
}

/// What the player used last, which decides the glyphs the HUD draws for its controls.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Device {
    /// Keyboard and mouse: key caps.
    #[default]
    Keys,
    /// A game controller: its round buttons.
    Pad,
    /// A touchscreen: the on-screen stick and buttons, and their names.
    Touch,
}

/// Shell-side switches the HUD also shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Overlays {
    /// The pause panel is open.
    pub paused: bool,
    /// The render-statistics plate is open.
    pub stats: bool,
    /// Labels on the puzzle things still waiting for the player are shown (H, in a room that has no
    /// hints in words). Off by default, so the puzzles are found by looking; the prompt at the reticle always shows.
    pub hints: bool,
    /// What the player wants of the narrator, which decides whether its words are written down.
    pub narration: Narration,
    /// What was used last: prompts, the title and the pause panel show its glyphs, and on
    /// [`Device::Touch`] the on-screen controls are drawn.
    pub device: Device,
    /// The card that explains adding the park to the Home Screen, the only way to play
    /// fullscreen on an iPhone, is up (on the title, until closed or the game starts).
    pub home_hint: bool,
}

/// The pause panel's quality section.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct QualityView {
    /// The preset is picked automatically.
    pub auto: bool,
    /// The preset in force.
    pub active: Option<QualityPreset>,
    /// The detected device, in one line; empty until the first frame.
    pub device: String,
    /// The scene's render size in pixels.
    pub render: (u32, u32),
    /// How edges are smoothed.
    pub temporal: TemporalAa,
    /// The size TAA rebuilds while it upscales, in pixels.
    pub upscaled_to: (u32, u32),
}

/// Resolved settings snapshot shown in the Settings Overlay.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingsView {
    /// Active pause overlay tab (`Settings` or `Controls`).
    pub tab: PauseTab,
    /// Effective anti-aliasing mode.
    pub aa: AaMode,
    /// Effective render scale fraction (`0.5..=1.0`).
    pub render_scale: f32,
    /// Effective SSAO / VBGI enabled state.
    pub ssao_vbgi: bool,
    /// Effective wet-floor SSR enabled state.
    pub ssr: bool,
    /// Effective volumetric light-shafts enabled state.
    pub light_shafts: bool,
    /// Effective bloom enabled state.
    pub bloom: bool,
    /// Film grain & lens vignette enabled state.
    pub grain_vignette: bool,
    /// Vertical field of view in degrees.
    pub fov_deg: f32,
    /// Mouse sensitivity multiplier.
    pub mouse_sensitivity: f32,
    /// Invert vertical mouse look.
    pub invert_y: bool,
    /// Audio muted state.
    pub muted: bool,
    /// Master audio volume (`0.0..=1.0`).
    pub volume: f32,
    /// What the player wants of the narrator.
    pub narration: Narration,
    /// Render statistics plate visible (F1).
    pub stats: bool,
}

impl Default for SettingsView {
    fn default() -> Self {
        Self {
            tab: PauseTab::Settings,
            aa: AaMode::Taa,
            render_scale: 1.0,
            ssao_vbgi: true,
            ssr: true,
            light_shafts: true,
            bloom: true,
            grain_vignette: true,
            fov_deg: DEFAULT_FOV_DEG,
            mouse_sensitivity: 1.0,
            invert_y: false,
            muted: false,
            volume: 1.0,
            narration: Narration::default(),
            stats: false,
        }
    }
}

/// Everything that decides the HUD's structure.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct HudModel {
    /// The broad state of play.
    pub phase: Phase,
    /// The line under the logo on the title screen.
    pub title_prompt: &'static str,
    /// Index of the current stop. A room that is not on the map does not know it: the first
    /// slide leads to the greenhouse, so as far as the park's signs go this is the greenhouse.
    pub zone: usize,
    /// Its display name, or the ride's.
    pub zone_name: &'static str,
    /// The objective line, or empty.
    pub objective: &'static str,
    /// What the hint key has said about it.
    pub hint: Option<HintLine>,
    /// The prompt beside the reticle.
    pub prompt: Option<PromptView>,
    /// Whether the reticle is drawn.
    pub reticle: bool,
    /// The carried object.
    pub carrying: Option<&'static str>,
    /// Puzzle progress per stop.
    pub puzzles: [PuzzleProgress; STOP_COUNT],
    /// Stops the player has stood in.
    pub seen: [bool; STOP_COUNT],
    /// Toasts on screen, oldest first.
    pub toasts: Vec<ToastView>,
    /// What the narrator is saying, if the player wants to read it.
    pub subtitle: Option<&'static Line>,
    /// The toasts keep clear of the subtitle, and stay where they are when it goes before them.
    pub raised: bool,
    /// The zone whose title card is up, and the chapter it belongs to.
    pub card: Option<(usize, Chapter)>,
    /// How far the story has come, and how deep under the hill the player is.
    pub story: (Chapter, u8),
    /// What the stop strip calls its stops.
    pub signs: Signs,
    /// The then-and-now goggles.
    pub viewer: Viewer,
    /// What switching them leads to: `None` is the park as it is.
    pub turns_to: Option<View>,
    /// What the room calls that, where the usual words do not do.
    pub leads_to: Option<&'static str>,
    /// See [`crate::hud_state::HudState::fixed`].
    pub fixed: bool,
    /// Neither the strip nor the way on is shown.
    pub quiet: bool,
    /// The stop strip is up: for a while after anything on it has changed.
    pub strip: bool,
    /// The objective is news; after a while it draws back into its corner.
    pub fresh: bool,
    /// Nothing is drawn over the picture, or only the last card.
    pub bare: bool,
    /// Labels pinned to puzzle things in the scene, by slot.
    pub markers: [Option<TargetLabel>; MARKERS],
    /// The stop the marked ride leads to, when the ride's mouth is marked in the scene.
    pub exit_to: Option<usize>,
    /// Pause panel and statistics plate.
    pub overlays: Overlays,
    /// The pause panel's quality section.
    pub quality: QualityView,
    /// Live user settings shown in the Settings Overlay.
    pub settings: SettingsView,
    /// Resume also captures the mouse: the browser grants a pointer lock only to a click, so
    /// the click on Resume asks for it.
    pub resume_captures: bool,
    /// In play in the browser without the mouse captured: a click captures it.
    pub click_to_look: bool,
}

/// Bookkeeping that turns successive [`HudState`]s into a [`HudModel`].
#[derive(Debug, Default)]
pub struct ModelTracker {
    /// Toast ages as last seen, to tell a new toast from one that is still up.
    ages: Vec<f32>,
    next_toast: u32,
    /// When the current stop's title card appears and leaves.
    card_window: Option<(f64, f64)>,
    /// Where the player was last told the name of the place, and in which chapter.
    place: Option<(usize, Chapter)>,
    /// Per zone, the last chapter its card was shown in: a place is announced once in each.
    announced: [Option<Chapter>; ZONES.len()],
    /// How many of the line's names are forgotten on the strip, and since when they have been
    /// turning to another number.
    told: Option<u8>,
    turning: Option<f64>,
    scratch: Vec<ToastView>,
    /// What the strip last showed, and until when it is up.
    shown: Option<Shown>,
    strip_until: f64,
    /// Until when the objective is news.
    fresh_until: f64,
}

/// What the stop strip is about.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Shown {
    phase: Phase,
    place: usize,
    puzzles: [PuzzleProgress; STOP_COUNT],
    signs: Signs,
}

/// Seconds the strip stays up after something on it has changed: on foot and on a ride.
const STRIP_SECONDS: (f64, f64) = (6.5, 4.5);
/// Seconds an objective stands out.
const FRESH_SECONDS: f64 = 9.0;

impl ModelTracker {
    /// Whether the stop strip is up at time `now`.
    fn strip(&mut self, hud: &HudState, signs: Signs, now: f64) -> bool {
        let shown = Shown {
            phase: hud.phase,
            place: hud.zone_index,
            puzzles: hud.puzzles,
            signs,
        };
        if self.shown != Some(shown) {
            self.shown = Some(shown);
            let (foot, ride) = STRIP_SECONDS;
            let stays = if hud.phase == Phase::Riding {
                ride
            } else {
                foot
            };
            self.strip_until = now + stays;
        }
        now < self.strip_until && !hud.quiet && hud.chapter != Chapter::Farewell
    }

    /// The names on the stop strip. They change only before the eyes of a player on foot.
    fn signs(&mut self, hud: &HudState, now: f64) -> Signs {
        let to = strip::forgotten((hud.chapter, hud.depth));
        let lost = *self.told.get_or_insert(to);
        let mut signs = Signs { lost, turn: None };
        if lost != to && hud.phase == Phase::Playing {
            let start = *self.turning.get_or_insert(now + TURN_DELAY);
            let flap = ((now - start) / FLAP_SECONDS).max(0.0) as u8;
            signs.turn = Some((to, flap));
        }
        let turned = signs.turn.is_some_and(|(_, flap)| flap >= strip::FLAPS);
        if turned || hud.phase == Phase::Title {
            self.told = Some(to);
            self.turning = None;
            signs = Signs {
                lost: to,
                turn: None,
            };
        }
        signs
    }

    /// Brings `model` up to date with `hud` at time `now` (seconds). Returns whether anything
    /// the view reads changed.
    pub fn update(
        &mut self,
        model: &mut HudModel,
        hud: &HudState,
        overlays: Overlays,
        markers: [Option<TargetLabel>; MARKERS],
        exit_to: Option<usize>,
        now: f64,
    ) -> bool {
        let mut changed = false;
        let set = |changed: &mut bool, differs: bool| *changed |= differs;

        let on_foot = hud.phase == Phase::Playing;
        let zone = map_stop(hud.zone_index);
        if hud.phase == Phase::Title {
            self.announced = [None; ZONES.len()];
        }
        // Putting the goggles on is worth more than the name of the place they are put
        // on in; a card that comes with them on has something to say.
        if hud.viewer != model.viewer && hud.viewer == Viewer::Then {
            self.card_window = None;
        }
        let place = on_foot.then_some((hud.zone_index, hud.chapter));
        if place != self.place {
            self.place = place;
            self.card_window = None;
            if let Some((index, chapter)) = place
                && let Some(last) = self.announced.get_mut(index)
                && *last != Some(chapter)
            {
                *last = Some(chapter);
                // The first look at 1936 speaks for itself, and only its own rooms have a card. Nor
                // does the picture house need another once the film is over.
                let silent = chapter == Chapter::Summer && index < HOUSE
                    || chapter == Chapter::Late && index == HOUSE;
                self.card_window =
                    (!silent).then_some((now + CARD_DELAY, now + CARD_DELAY + CARD_SECONDS));
            }
        }
        let card = self
            .card_window
            .filter(|(from, until)| (*from..*until).contains(&now))
            .and(self.place);

        let signs = self.signs(hud, now);
        let prompt = hud.prompt.map(|p| PromptView {
            verb: p.verb,
            object: p.object,
            available: p.available,
            reason: p.reason,
            holds: p.hold > 0.0,
            wheel: p.wheel.map(|wheel| WheelView {
                held: wheel.hand.is_some(),
                clockwise: (wheel.way != 0.0).then_some(wheel.way < 0.0),
            }),
        });
        let strip = self.strip(hud, signs, now);
        if hud.objective != model.objective || (strip && !model.strip) {
            self.fresh_until = now + FRESH_SECONDS;
        }
        let closing = matches!(card, Some((_, Chapter::Farewell)));
        let mut seen = model.seen;
        if on_foot {
            seen[zone] = true;
        }

        let subtitle = (hud.subtitle).filter(|_| overlays.narration != Narration::Off);
        let raised = if model.toasts.is_empty() {
            subtitle.is_some()
        } else {
            model.raised || subtitle.is_some()
        };

        // Toasts: one that was up last tick has the same text and is older; anything else is new.
        self.scratch.clear();
        let mut old = 0;
        for toast in &hud.toasts {
            let kept = (old..model.toasts.len()).find(|&i| {
                model.toasts[i].text == toast.text
                    && self.ages.get(i).is_some_and(|&age| toast.age >= age)
            });
            let id = match kept {
                Some(i) => {
                    old = i + 1;
                    model.toasts[i].id
                }
                None => {
                    self.next_toast = self.next_toast.wrapping_add(1);
                    self.next_toast
                }
            };
            self.scratch.push(ToastView {
                id,
                text: toast.text,
            });
        }
        self.ages.clear();
        self.ages.extend(hud.toasts.iter().map(|t| t.age));
        if self.scratch != model.toasts {
            std::mem::swap(&mut self.scratch, &mut model.toasts);
            changed = true;
        }

        macro_rules! assign {
            ($field:ident, $value:expr) => {{
                let value = $value;
                set(&mut changed, model.$field != value);
                model.$field = value;
            }};
        }
        assign!(phase, hud.phase);
        assign!(subtitle, subtitle);
        assign!(raised, raised);
        assign!(title_prompt, hud.title_prompt);
        assign!(zone, zone);
        assign!(zone_name, hud.zone_name);
        assign!(objective, if closing { "" } else { hud.objective });
        assign!(strip, strip);
        assign!(hint, hud.hint.filter(|_| !closing));
        // Whoever asks wants to know what it was about as well.
        assign!(fresh, now < self.fresh_until || hud.hint.is_some());
        assign!(bare, hud.bare || closing);
        assign!(prompt, prompt);
        assign!(reticle, hud.reticle);
        assign!(carrying, hud.carrying);
        assign!(puzzles, hud.puzzles);
        assign!(seen, seen);
        assign!(card, card);
        assign!(story, (hud.chapter, hud.depth));
        assign!(signs, signs);
        assign!(viewer, hud.viewer);
        assign!(turns_to, hud.turns_to);
        assign!(leads_to, hud.leads_to);
        assign!(fixed, hud.fixed);
        assign!(quiet, hud.quiet);
        assign!(markers, markers);
        assign!(exit_to, exit_to);
        assign!(overlays, overlays);
        changed
    }
}

/// Most labels pinned to puzzle things at once.
pub const MARKERS: usize = 3;

/// Number of rows on the statistics plate.
pub const STAT_ROWS: usize = 8;
/// Maximum per-pass GPU timing rows displayed on the F1 performance overlay.
pub const GPU_PASS_ROWS: usize = 10;

/// The HUD's continuously changing values. Setting one repaints it; the view is not rebuilt.
#[derive(Clone, Debug)]
pub struct HudLive {
    /// Opacity of the title overlay.
    pub title: Live<f32>,
    /// Opacity of the "Press Enter" line, which breathes.
    pub breath: Live<f32>,
    /// Fraction of a held action completed.
    pub hold: Live<f32>,
    /// Where the hand on a wheel is, from the middle of the reticle.
    pub hand_at: Live<[f32; 2]>,
    /// Screen position of each pinned label's point, in view points.
    pub marker_at: [Live<[f32; 2]>; MARKERS],
    /// Opacity of each label: lower when the thing is hidden behind something, far off or
    /// already under the reticle.
    pub marker_alpha: [Live<f32>; MARKERS],
    /// Screen position of the next ride's mouth.
    pub exit_at: Live<[f32; 2]>,
    /// Opacity of its marker.
    pub exit_alpha: Live<f32>,
    /// Distance to the mouth, as text.
    pub exit_distance: LiveText,
    /// Offset of the marker that travels along the progress strip during a ride.
    pub ride_at: Live<[f32; 2]>,
    /// The statistics plate's values.
    pub stats: [LiveText; STAT_ROWS],
    /// Total GPU pass time (`"3.42 ms"` or `"unavailable"`).
    pub gpu_total: LiveText,
    /// Per-pass GPU timing labels (e.g. `"scene"`, `"ssao"`, `"bloom"`).
    pub gpu_pass_names: [LiveText; GPU_PASS_ROWS],
    /// Per-pass GPU timing values (e.g. `"1.12 ms"`).
    pub gpu_pass_times: [LiveText; GPU_PASS_ROWS],
    /// Where the on-screen stick's ring is centred, in canvas units, while a thumb holds it.
    pub stick_at: Live<[f32; 2]>,
    /// The stick's knob, from the ring's centre, in canvas units.
    pub stick_knob: Live<[f32; 2]>,
    /// Opacity of the held stick (`0` while no thumb is on it).
    pub stick_alpha: Live<f32>,
    /// Opacity of the faint ring that shows where the stick rests (`0` while it is held).
    pub stick_rest: Live<f32>,
    /// Opacity of the brass rim that says the stick is pushed far enough to run.
    pub stick_run: Live<f32>,
    /// Scale of each on-screen button (by [`TouchButton::index`]): it dips while a finger is
    /// on it.
    pub pressed: [Live<f32>; TouchButton::ALL.len()],
}

impl Default for HudLive {
    fn default() -> Self {
        Self {
            title: Live::new(1.0),
            breath: Live::new(1.0),
            hold: Live::new(0.0),
            marker_at: std::array::from_fn(|_| Live::new([0.0; 2])),
            marker_alpha: std::array::from_fn(|_| Live::new(0.0)),
            exit_at: Live::new([0.0; 2]),
            exit_alpha: Live::new(0.0),
            exit_distance: LiveText::new(""),
            ride_at: Live::new([0.0; 2]),
            stats: std::array::from_fn(|_| LiveText::new("–")),
            gpu_total: LiveText::new("–"),
            hand_at: Live::new([0.0; 2]),
            gpu_pass_names: std::array::from_fn(|_| LiveText::new("")),
            gpu_pass_times: std::array::from_fn(|_| LiveText::new("")),
            stick_at: Live::new([0.0; 2]),
            stick_knob: Live::new([0.0; 2]),
            stick_alpha: Live::new(0.0),
            stick_rest: Live::new(1.0),
            stick_run: Live::new(0.0),
            pressed: std::array::from_fn(|_| Live::new(1.0)),
        }
    }
}

#[cfg(test)]
mod tests;
