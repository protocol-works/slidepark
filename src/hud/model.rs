//! What the HUD view is built from.
//!
//! [`HudModel`] is the part of the game's [`HudState`] that decides which elements exist and
//! what they say. The view is rebuilt only when it changes. Everything that moves continuously
//! (the title fade, a held key's progress, labels tracking the 3D scene, the statistics) is a
//! [`HudLive`] value instead: Rune repaints those without running the view again.

use rune::{Live, LiveText};

use crate::app::touch::TouchButton;
use crate::hud::settings::{AaMode, DEFAULT_FOV_DEG, PauseTab};
use crate::hud_state::{HudState, Phase, PuzzleProgress, ZONE_COUNT};
use crate::quality::{QualityPreset, TemporalAa};

/// Seconds a zone's title card stays up after arrival.
const CARD_SECONDS: f64 = 5.5;
/// Seconds after arrival before the card appears, so it lands once the fade-in has begun.
const CARD_DELAY: f64 = 0.6;

/// The interaction prompt as drawn.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PromptView {
    /// The action ("Pick up").
    pub verb: &'static str,
    /// What it acts on ("handwheel").
    pub object: &'static str,
    /// Whether the action is possible now.
    pub available: bool,
    /// Why not, when it is not.
    pub reason: &'static str,
    /// The action needs the key held; a progress bar is shown.
    pub holds: bool,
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
    /// Labels on the puzzle things still waiting for the player are shown (H). Off by default,
    /// so the puzzles are found by looking; the prompt at the reticle always shows.
    pub hints: bool,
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
    /// Index of the current stop.
    pub zone: usize,
    /// Its display name, or the ride's.
    pub zone_name: &'static str,
    /// The objective line, or empty.
    pub objective: &'static str,
    /// The prompt beside the reticle.
    pub prompt: Option<PromptView>,
    /// Whether the reticle is drawn.
    pub reticle: bool,
    /// The carried object.
    pub carrying: Option<&'static str>,
    /// Puzzle progress per stop.
    pub puzzles: [PuzzleProgress; ZONE_COUNT],
    /// Stops the player has stood in.
    pub seen: [bool; ZONE_COUNT],
    /// Toasts on screen, oldest first.
    pub toasts: Vec<ToastView>,
    /// The stop whose title card is up.
    pub card: Option<usize>,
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
    was_on_foot: bool,
    scratch: Vec<ToastView>,
}

impl ModelTracker {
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
        let zone = hud.zone_index.min(ZONE_COUNT - 1);
        if on_foot && (!self.was_on_foot || zone != model.zone) {
            self.card_window = Some((now + CARD_DELAY, now + CARD_DELAY + CARD_SECONDS));
        }
        if !on_foot {
            self.card_window = None;
        }
        self.was_on_foot = on_foot;
        let card = self
            .card_window
            .filter(|(from, until)| (*from..*until).contains(&now))
            .map(|_| zone);

        let prompt = hud.prompt.map(|p| PromptView {
            verb: p.verb,
            object: p.object,
            available: p.available,
            reason: p.reason,
            holds: p.hold > 0.0,
        });
        let mut seen = model.seen;
        if on_foot {
            seen[zone] = true;
        }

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
        assign!(title_prompt, hud.title_prompt);
        assign!(zone, zone);
        assign!(zone_name, hud.zone_name);
        assign!(objective, hud.objective);
        assign!(prompt, prompt);
        assign!(reticle, hud.reticle);
        assign!(carrying, hud.carrying);
        assign!(puzzles, hud.puzzles);
        assign!(seen, seen);
        assign!(card, card);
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
mod tests {
    use super::*;
    use crate::hud_state::Toast;

    fn playing(zone: usize) -> HudState {
        HudState {
            phase: Phase::Playing,
            zone_index: zone,
            ..HudState::default()
        }
    }

    fn step(tracker: &mut ModelTracker, model: &mut HudModel, hud: &HudState, now: f64) -> bool {
        tracker.update(model, hud, Overlays::default(), [None; MARKERS], None, now)
    }

    #[test]
    fn an_unchanged_state_does_not_ask_for_a_rebuild() {
        let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
        let mut hud = playing(0);
        hud.push_toast("Valve open.");
        assert!(step(&mut tracker, &mut model, &hud, 0.0));
        // A toast ageing is not a change the view has to hear about.
        hud.age_toasts(0.5);
        assert!(!step(&mut tracker, &mut model, &hud, 0.1));
    }

    #[test]
    fn the_title_card_comes_on_arrival_and_leaves() {
        let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
        step(&mut tracker, &mut model, &playing(1), 10.0);
        assert_eq!(model.card, None, "the card waits for the fade-in");
        step(&mut tracker, &mut model, &playing(1), 11.0);
        assert_eq!(model.card, Some(1));
        assert!(step(&mut tracker, &mut model, &playing(1), 17.0));
        assert_eq!(model.card, None);
        // Riding and arriving somewhere else brings the next card.
        let riding = HudState {
            phase: Phase::Riding,
            zone_index: 1,
            ..HudState::default()
        };
        step(&mut tracker, &mut model, &riding, 20.0);
        step(&mut tracker, &mut model, &playing(2), 30.0);
        step(&mut tracker, &mut model, &playing(2), 31.0);
        assert_eq!(model.card, Some(2));
        assert_eq!(model.seen, [false, true, true, false]);
    }

    #[test]
    fn toasts_keep_their_identity_while_others_come_and_go() {
        let (mut tracker, mut model) = (ModelTracker::default(), HudModel::default());
        let mut hud = playing(0);
        hud.push_toast("One");
        step(&mut tracker, &mut model, &hud, 0.0);
        let first = model.toasts[0].id;
        hud.age_toasts(1.0);
        hud.push_toast("Two");
        step(&mut tracker, &mut model, &hud, 1.0);
        assert_eq!(model.toasts[0].id, first);
        assert_ne!(model.toasts[1].id, first);
        let second = model.toasts[1].id;
        // The first expires; the second keeps its id. The same text again is a new toast.
        hud.toasts.remove(0);
        hud.toasts.push(Toast {
            text: "Two",
            age: 0.0,
            ttl: 4.5,
        });
        step(&mut tracker, &mut model, &hud, 2.0);
        assert_eq!(model.toasts[0].id, second);
        assert_ne!(model.toasts[1].id, second);
    }
}
