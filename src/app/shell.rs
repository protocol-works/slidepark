//! The state of the Rune app that hosts the game: the game itself, the input gathered for it,
//! and the HUD's model and live values.
//!
//! Rune calls [`poll`] at the start of every frame. It steps the game at a fixed rate, then
//! refreshes the HUD: [`HudModel`] changes ask Rune to rebuild the view, [`HudLive`] values
//! repaint without one. The Relic bridge then asks for the frame to draw
//! ([`Shell::frame_view`]) and reports its statistics back.

use std::cell::Cell;
use std::time::Duration;

use relic::prelude::{Camera, RenderStats, Scene, Vec3};
use relic::render::GpuTimings;
use rune::{PointerButton, PointerMode, Tx};

use crate::app::controls::Controls;
use crate::app::pad::{self, Pad, PadLink};
use crate::app::playthrough::{Playthrough, Tick};
use crate::app::touch::TouchPad;
use crate::app::window::WarmQueue;
use crate::audio::{Audio, Bank};
use crate::game::{Event, Game, shot_camera};
use crate::hud::model::{
    Device, GPU_PASS_ROWS, HudLive, HudModel, MARKERS, ModelTracker, Overlays, QualityView,
    SettingsView, TargetLabel,
};
use crate::hud::settings::{
    AaMode, MAX_FOV_DEG, MAX_SENSITIVITY, MIN_FOV_DEG, MIN_SENSITIVITY, PauseTab, UserSettings,
};
use crate::hud_state::{HudState, Narration, Phase, STOP_COUNT};
use crate::input::Input;
use crate::links::LINKS;
use crate::look;
use crate::quality::{DeviceProfile, Quality, QualityMode, QualityPreset, TemporalAa};
use crate::render::{CutWatch, FrameView};
use crate::zone::BuildResult;

/// The effect slot the 3D view is drawn in.
pub const VIEWPORT_SLOT: u32 = 1;
/// Simulation tick of the windowed game, seconds.
pub const TICK: f32 = 1.0 / 120.0;
/// Seconds between refreshes of the statistics plate.
const STATS_PERIOD: f64 = 0.25;
/// How close to the window's edge a scene label may sit, in view points.
const PIN_INSET: f32 = 70.0;
/// How much of the view's height at its foot belongs to the progress strip: labels stay above.
const PIN_FOOT: f32 = 0.19;
/// Puzzle things further than this from the eye, in metres, are not labelled.
const MARKER_RANGE: f32 = 14.0;
/// Over this many metres before [`MARKER_RANGE`] a label fades in.
const MARKER_FADE: f32 = 4.0;
/// Closer than this, in metres, the prompt speaks for the thing and its label steps back.
const MARKER_NEAR: f32 = 2.6;
/// Frames between anchor occlusion raycasts while moving (screen position still updates
/// every frame; standing still reuses the cached result with zero raycasts).
const ANCHOR_OCCLUSION_STRIDE: u32 = 4;
/// Squared movement of eye or target (m²) below which cached anchor occlusion stays valid.
const ANCHOR_STILL_SQ: f32 = 1e-4;

/// Cached occlusion result for one HUD anchor slot (markers + exit pin).
#[derive(Clone, Copy, Debug, Default)]
struct AnchorCache {
    valid: bool,
    slot: usize,
    point: Vec3,
    eye: Vec3,
    occluded: bool,
    frame: u32,
}

/// Mouse travel in one frame, in points, that counts as switching back from the controller:
/// a nudged desk does not swap the HUD's glyphs.
pub const MOUSE_USE: f32 = 4.0;

/// An app state that holds a [`Shell`]: the shell itself, or the browser build's state, which
/// holds one once the game has loaded. The HUD's buttons act on the shell through it.
pub trait Host: 'static {
    /// The shell, when there is one yet.
    fn shell_mut(&mut self) -> Option<&mut Shell>;
}

impl Host for Shell {
    fn shell_mut(&mut self) -> Option<&mut Shell> {
        Some(self)
    }
}

/// The window's sound.
enum Sound {
    /// None: headless, no device, or muted at the command line with no device.
    Off,
    /// Decoded, waiting for the player's first gesture to open the device.
    Waiting {
        /// Every sound, decoded.
        bank: Bank,
        /// Whether to start silenced.
        muted: bool,
    },
    /// Playing.
    On(Box<Audio>),
}

/// Who steps the game.
pub enum Driver {
    /// The player, through [`poll`].
    Play(Game),
    /// A scripted playthrough, stepped by the headless capture.
    Script(Playthrough),
    /// Somebody who says what to do: see [`super::by_word`].
    Told(Game),
}

impl Driver {
    fn game(&self) -> &Game {
        match self {
            Self::Play(game) | Self::Told(game) => game,
            Self::Script(run) => &run.game,
        }
    }
}

/// A HUD state and scene chosen by hand, for reviewing the HUD without playing to each moment.
#[derive(Clone, Debug, Default)]
pub struct Staged {
    /// The state the HUD shows instead of the game's.
    pub hud: HudState,
    /// Draw this zone from one of its named shots instead of the game's view.
    pub backdrop: Option<(usize, usize)>,
    /// A fixture to label in the scene.
    pub target: Option<(Vec3, TargetLabel)>,
    /// Ride progress for the strip's travelling marker.
    pub ride_progress: f32,
}

/// Frame-rate and renderer numbers for the statistics plate and the title bar.
#[derive(Debug, Default)]
pub struct Meter {
    /// Relic's statistics for the last 3D frame.
    pub render: RenderStats,
    /// Latest per-pass GPU timings when `TIMESTAMP_QUERY` is supported and the F1 overlay is open.
    pub gpu_timings: Option<GpuTimings>,
    /// Pixel size the 3D view was last rendered at.
    pub render_size: (u32, u32),
    /// Pixel size of the 3D view on screen, which TAA rebuilds while it upscales.
    pub view_size: (u32, u32),
    /// 3D frames drawn since the window opened.
    pub frames: u32,
    /// Frames per second over the last sampling period.
    pub fps: f32,
    /// Times Rune ran the view function.
    pub view_builds: Cell<u32>,
    /// Seconds spent in the per-frame hook (game steps and HUD refresh) since the window opened.
    pub poll_seconds: f64,
    polls: u32,
    frames_at_sample: u32,
    sampled_at: f64,
    distance_shown: u32,
}

mod keys;
mod touch;
pub use keys::{on_key_down, on_key_up, on_modifiers};
pub use touch::Screen;

/// How the mouse is captured in play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Capture {
    /// The shell asks the window for a locked pointer each frame and reads raw motion (the
    /// window; the browser ignores it).
    PointerMode,
    /// The scene asks for Rune's declarative pointer lock, which a click grants (the browser,
    /// which allows a lock only from a click; the browser ends it on Escape).
    Element,
}

impl Default for Capture {
    fn default() -> Self {
        if cfg!(target_arch = "wasm32") {
            Self::Element
        } else {
            Self::PointerMode
        }
    }
}

/// The app state.
pub struct Shell {
    driver: Driver,
    /// A hand-made HUD state and backdrop, when reviewing the HUD.
    pub staged: Option<Staged>,
    /// Keys held and edges pending for the next tick.
    pub controls: Controls,
    /// Pause panel and statistics plate.
    pub overlays: Overlays,
    /// What the view is built from.
    pub model: HudModel,
    tracker: ModelTracker,
    /// Values the view binds to.
    pub live: HudLive,
    /// Frame-rate and renderer numbers.
    pub meter: Meter,
    /// The clock at the last poll.
    last_poll: Option<f64>,
    accumulator: f32,
    elapsed: f32,
    /// Size of the 3D view in view points.
    viewport: [f32; 2],
    /// Most pixels the 3D view may render, whatever the window's size and density.
    pub pixel_budget: u32,
    /// Whether the bridge should draw the scene this frame (the scripted capture skips the
    /// frames it does not keep).
    pub draw_scene: bool,
    auto_quit: Option<f32>,
    /// Sound, in the window. Headless runs have none.
    sound: Sound,
    /// The game controller and its last reading. Only the window opens one.
    pub pad: PadLink,
    /// The window has the keyboard focus: the controller is ignored while it has not.
    pub focused: bool,
    /// How the mouse is captured in play.
    pub capture: Capture,
    /// Whether the browser holds the pointer lock, as the view last saw it. The browser ends a
    /// lock itself on Escape, without a key event; the poll pauses when that happens.
    pub pointer_locked: Cell<bool>,
    was_locked: bool,
    /// The window as the view last saw it.
    pub screen: Cell<Screen>,
    /// The fingers on the scene: the stick and the look drag.
    pub touch: TouchPad,
    /// A finger holds the on-screen Use button.
    use_held: bool,
    /// The HUD has switched to touch once because the window said its pointer is a finger.
    touch_seeded: bool,
    /// The display is asked to stay awake (in play on a touchscreen).
    keep_awake: bool,
    /// Render quality: presets, the detected device and the governor.
    pub quality: Quality,
    /// Live user graphics, control, and audio settings.
    pub settings: UserSettings,
    /// Active tab inside the pause / settings overlay.
    pause_tab: PauseTab,
    /// The last frame drawn, to see cuts by.
    pub cut_watch: Cell<CutWatch>,
    /// Cached occlusion results for the scene markers and the exit pin.
    anchor_cache: [AnchorCache; MARKERS + 1],
    /// Upfront GPU warming queue on desktop startup (skipped once boot.rs already warmed).
    warm_queue: Option<WarmQueue>,
}

impl Shell {
    /// A shell around a game the player controls, opening on the title.
    pub fn play(game: Game, pixel_budget: (u32, u32), auto_quit: Option<f32>) -> Self {
        Self::new(Driver::Play(game), pixel_budget, auto_quit)
    }

    /// A shell around a scripted playthrough.
    pub fn scripted(run: Playthrough, pixel_budget: (u32, u32)) -> Self {
        Self::new(Driver::Script(run), pixel_budget, None)
    }

    /// A shell around a game that is told what to do, tick by tick.
    pub fn told(game: Game, pixel_budget: (u32, u32)) -> Self {
        Self::new(Driver::Told(game), pixel_budget, None)
    }

    /// Shows the card about adding the park to the Home Screen on the title when `show`.
    pub fn with_home_hint(mut self, show: bool) -> Self {
        self.overlays.home_hint = show;
        self
    }

    /// The player closed the Home Screen card: it stays closed, and the page remembers.
    pub fn dismiss_home_hint(&mut self) {
        self.overlays.home_hint = false;
        #[cfg(target_arch = "wasm32")]
        crate::web::forget_home_hint();
    }

    /// Uses `quality` for the window's render settings (a new shell has the fixed full look).
    pub fn with_quality(mut self, quality: Quality) -> Self {
        self.quality = quality;
        self
    }

    /// Plays sound through `audio` from now on.
    pub fn with_audio(mut self, audio: Option<Audio>) -> Self {
        self.sound = audio.map_or(Sound::Off, |a| Sound::On(Box::new(a)));
        self
    }

    /// Opens the audio device for `bank` at the player's first key press or click: a browser
    /// lets a page start sound only from such a gesture.
    pub fn with_sound_on_gesture(mut self, bank: Bank, muted: bool) -> Self {
        self.sound = Sound::Waiting { bank, muted };
        self
    }

    /// The player pressed a key or clicked: opens the audio device if it waits for that.
    pub fn wake_sound(&mut self) {
        if let Sound::Waiting { .. } = self.sound
            && let Sound::Waiting { bank, muted } = std::mem::replace(&mut self.sound, Sound::Off)
        {
            self.sound = match Audio::open(bank, muted) {
                Ok(mut audio) => {
                    audio.set_volume(self.settings.volume);
                    audio.set_voice(self.settings.narration == Narration::Voice);
                    Sound::On(Box::new(audio))
                }
                Err(e) => {
                    eprintln!("no sound: {e}");
                    Sound::Off
                }
            };
        }
    }

    /// Reads game controllers through `pad` from now on.
    pub fn with_pad(mut self, pad: Option<Pad>) -> Self {
        self.pad.device = pad;
        self
    }

    /// Brings the sound up to date with the game. Call once per drawn frame.
    pub fn update_audio(&mut self) {
        if let (Sound::On(audio), Driver::Play(game)) = (&mut self.sound, &self.driver) {
            audio.update(game);
        }
    }

    fn new(driver: Driver, budget: (u32, u32), auto_quit: Option<f32>) -> Self {
        let warm_queue = match &driver {
            Driver::Play(game) => Some(WarmQueue::for_world(&game.world, true)),
            Driver::Script(_) | Driver::Told(_) => None,
        };
        Self {
            sound: Sound::Off,
            driver,
            staged: None,
            controls: Controls::default(),
            overlays: Overlays::default(),
            model: HudModel::default(),
            tracker: ModelTracker::default(),
            live: HudLive::default(),
            meter: Meter::default(),
            last_poll: None,
            capture: Capture::default(),
            pointer_locked: Cell::new(false),
            was_locked: false,
            screen: Cell::new(Screen {
                size: (budget.0 as f32, budget.1 as f32),
                safe: [0.0; 4],
                touch: false,
                locked: false,
            }),
            touch: TouchPad::default(),
            use_held: false,
            touch_seeded: false,
            keep_awake: false,
            quality: Quality::default(),
            settings: UserSettings::default(),
            pause_tab: PauseTab::Settings,
            cut_watch: Cell::new(CutWatch::default()),
            anchor_cache: [AnchorCache::default(); MARKERS + 1],
            warm_queue,
            accumulator: 0.0,
            elapsed: 0.0,
            viewport: [budget.0 as f32, budget.1 as f32],
            pixel_budget: budget.0.saturating_mul(budget.1).max(1),
            draw_scene: true,
            auto_quit,
            pad: PadLink::default(),
            focused: true,
        }
    }

    /// Marks the park as already warmed on the GPU (called by `boot.rs` after `Stage::Warm`).
    pub fn mark_warmed(&mut self) {
        self.warm_queue = None;
    }

    /// Advances the desktop upfront warming queue by one frame. Returns `true` if work was done.
    pub fn step_upfront_warm(&mut self, frame: &mut relic_rune::RelicFrame<'_>) -> bool {
        let Some(mut queue) = self.warm_queue.take() else {
            return false;
        };
        let done = queue.step(
            &self.driver.game().world,
            frame,
            relic::prelude::WarmBudget::default(),
        );
        if !done {
            self.warm_queue = Some(queue);
        }
        true
    }

    /// The game.
    pub fn game(&self) -> &Game {
        self.driver.game()
    }

    fn game_mut(&mut self) -> &mut Game {
        match &mut self.driver {
            Driver::Play(game) | Driver::Told(game) => game,
            Driver::Script(run) => &mut run.game,
        }
    }

    /// The hint key: a room that has something to say about where one is stuck says it, and any other
    /// shows or hides the labels on its things.
    pub fn ask(&mut self) {
        if !self.game_mut().ask() {
            self.overlays.hints = !self.overlays.hints;
        }
    }

    /// The state the HUD shows.
    pub fn hud(&self) -> &HudState {
        match &self.staged {
            Some(staged) => &staged.hud,
            None => self.game().hud(),
        }
    }

    /// Whether the player controls the game: `false` while the title is up.
    pub fn in_control(&self) -> bool {
        !self.game().in_title()
    }

    /// Whether the mouse should be captured: in play and not paused.
    pub fn wants_pointer(&self) -> bool {
        self.staged.is_none() && self.in_control() && !self.overlays.paused
    }

    /// Picks a render quality preset, or automatic for `None`, from the pause panel.
    pub fn choose_quality(&mut self, preset: Option<QualityPreset>) {
        self.settings.reset_graphics_overrides();
        self.quality.choose(preset);
    }

    /// How edges are smoothed in the view as last drawn.
    pub fn temporal(&self) -> TemporalAa {
        self.quality
            .temporal(self.meter.view_size, self.pixel_budget)
    }

    /// Sets how edges are smoothed, from the pause panel's switches.
    pub fn set_temporal(&mut self, temporal: TemporalAa) {
        self.settings.aa = None;
        self.quality.set_temporal(temporal);
    }

    /// Switches the active tab inside the pause / settings overlay.
    pub fn set_pause_tab(&mut self, tab: PauseTab) {
        self.pause_tab = tab;
    }

    /// Opens the Settings overlay directly (or closes pause if already open on Settings).
    pub fn toggle_settings(&mut self) {
        if self.overlays.paused && self.pause_tab == PauseTab::Settings {
            self.overlays.paused = false;
        } else {
            self.pause_tab = PauseTab::Settings;
            self.overlays.paused = true;
            self.let_go();
        }
    }

    /// Selects an explicit anti-aliasing mode (`Off` / `FXAA` / `SMAA` / `TAA`).
    pub fn set_aa_mode(&mut self, mode: AaMode) {
        self.settings.aa = Some(mode);
        match mode {
            AaMode::Taa if !self.temporal().taa() => self.quality.set_temporal(TemporalAa::Native),
            AaMode::Off | AaMode::Fxaa | AaMode::Smaa if self.temporal().taa() => {
                self.quality.set_temporal(TemporalAa::Off);
            }
            _ => {}
        }
    }

    /// Sets an explicit render-scale override (`0.50..=1.00`).
    pub fn set_render_scale(&mut self, scale: f32) {
        self.settings.render_scale = Some(scale.clamp(0.5, 1.0));
    }

    /// Toggles SSAO / VBGI.
    pub fn toggle_ssao_vbgi(&mut self) {
        let on = self.settings.effective_ssao_vbgi(self.quality.settings());
        self.settings.ssao_vbgi = Some(!on);
    }

    /// Toggles wet-floor screen-space reflections.
    pub fn toggle_ssr(&mut self) {
        let on = self.settings.effective_ssr(self.quality.settings());
        self.settings.ssr = Some(!on);
    }

    /// Toggles volumetric light shafts.
    pub fn toggle_light_shafts(&mut self) {
        let on = self
            .settings
            .effective_light_shafts(self.quality.settings());
        self.settings.light_shafts = Some(!on);
    }

    /// Toggles HDR bloom.
    pub fn toggle_bloom(&mut self) {
        let on = self.settings.effective_bloom(self.quality.settings());
        self.settings.bloom = Some(!on);
    }

    /// Toggles film grain and lens vignette.
    pub fn toggle_grain_vignette(&mut self) {
        self.settings.grain_vignette = !self.settings.grain_vignette;
    }

    /// Adjusts vertical field of view in degrees within `60..=100`.
    pub fn adjust_fov(&mut self, delta: f32) {
        self.settings.fov_deg = (self.settings.fov_deg + delta)
            .round()
            .clamp(MIN_FOV_DEG, MAX_FOV_DEG);
    }

    /// Adjusts mouse sensitivity multiplier within `0.25..=2.50`.
    pub fn adjust_mouse_sensitivity(&mut self, delta: f32) {
        let next = ((self.settings.mouse_sensitivity + delta) * 20.0).round() / 20.0;
        self.settings.mouse_sensitivity = next.clamp(MIN_SENSITIVITY, MAX_SENSITIVITY);
    }

    /// Toggles inverted vertical mouse look.
    pub fn toggle_invert_y(&mut self) {
        self.settings.invert_y = !self.settings.invert_y;
    }

    /// Adjusts master audio volume within `0.0..=1.0`.
    pub fn adjust_volume(&mut self, delta: f32) {
        let next = ((self.settings.volume + delta) * 20.0).round() / 20.0;
        self.settings.volume = next.clamp(0.0, 1.0);
        if let Sound::On(audio) = &mut self.sound {
            audio.set_volume(self.settings.volume);
        }
    }

    /// Whether audio output is currently muted.
    pub fn is_muted(&self) -> bool {
        match &self.sound {
            Sound::On(audio) => audio.muted(),
            Sound::Waiting { muted, .. } => *muted,
            Sound::Off => false,
        }
    }

    /// What the player wants of the narrator.
    pub fn set_narration(&mut self, narration: Narration) {
        self.settings.narration = narration;
        if let Sound::On(audio) = &mut self.sound {
            audio.set_voice(narration == Narration::Voice);
        }
    }

    /// Steps on to the narrator's next setting, and says which that is.
    pub fn step_narration(&mut self) {
        let next = self.settings.narration.next();
        self.set_narration(next);
        self.game_mut().announce(next.told());
    }

    /// Resets all graphics, control, and audio settings to their defaults.
    pub fn reset_settings(&mut self) {
        self.settings = UserSettings::default();
        self.quality.choose(None);
        if let Sound::On(audio) = &mut self.sound {
            audio.set_volume(1.0);
        }
        self.set_narration(self.settings.narration);
    }

    /// Closes the pause panel.
    pub fn resume(&mut self) {
        self.overlays.paused = false;
    }

    /// Shows or hides the statistics plate.
    pub fn toggle_stats(&mut self) {
        self.overlays.stats = !self.overlays.stats;
        self.write_stats();
    }

    /// Mutes or unmutes the sound, when there is any.
    pub fn toggle_mute(&mut self) {
        match &mut self.sound {
            Sound::On(audio) => audio.toggle_mute(),
            Sound::Waiting { muted, .. } => *muted = !*muted,
            Sound::Off => {}
        }
    }

    /// Opens or closes the pause panel; held keys, buttons and fingers are let go.
    pub fn toggle_pause(&mut self) {
        self.overlays.paused = !self.overlays.paused;
        self.let_go();
    }

    /// The bridge laid the 3D view out at `size` view points.
    pub fn set_viewport(&mut self, size: [f32; 2]) {
        if size[0] > 1.0 && size[1] > 1.0 {
            self.viewport = size;
        }
    }

    /// Advances a scripted playthrough by one of its ticks.
    pub fn advance_script(&mut self) -> BuildResult<Tick> {
        let Driver::Script(run) = &mut self.driver else {
            return Err("this shell is not running a script".into());
        };
        run.advance()
    }

    /// Advances a game that is told what to do by one tick of `dt` seconds.
    pub fn tell(&mut self, dt: f32, input: &Input) -> Option<Event> {
        match &mut self.driver {
            Driver::Told(game) => game.step(dt, input),
            _ => None,
        }
    }

    /// Problems the scripted playthrough met.
    pub fn script_warnings(&self) -> &[String] {
        match &self.driver {
            Driver::Script(run) => run.warnings(),
            Driver::Play(_) | Driver::Told(_) => &[],
        }
    }

    /// Steps a played game by `dt` seconds of real time, in fixed ticks.
    fn step(&mut self, dt: f32) {
        let Driver::Play(game) = &mut self.driver else {
            return;
        };
        self.accumulator += dt;
        while self.accumulator >= TICK {
            self.accumulator -= TICK;
            // At the title the game reads only Enter (and F5); it idles behind the prompt.
            self.controls.set_on_target(game.hud().prompt.is_some());
            game.step(TICK, &self.controls.tick(TICK));
        }
    }

    /// Updates the scene for drawing. Call once per drawn frame, before [`Self::frame_view`].
    pub fn prepare_frame(&mut self) {
        if self.staged.as_ref().is_none_or(|s| s.backdrop.is_none()) {
            self.game_mut().prepare_frame();
        }
    }

    /// The scene, camera and post-processing to draw at `aspect`.
    pub fn frame_view(&self, aspect: f32) -> Option<FrameView<'_>> {
        if let Some((zone, shot)) = self.staged.as_ref().and_then(|s| s.backdrop) {
            let loaded = self.game().world.zone(zone)?;
            let shot = loaded.zone.shots.get(shot)?;
            return Some(FrameView {
                scene: &loaded.zone.scene,
                camera: shot_camera(shot, aspect),
                post: look::for_frame(loaded.zone.post, 1.0, self.meter.frames),
                slot: crate::game::slot(crate::game::Stage::Zone(zone)),
                next: None,
                cut: 0,
            });
        }
        let mut view = self.game().view(aspect)?;
        if !self.game().in_title()
            && let relic::prelude::Projection::Perspective { fov_y_rad, .. } =
                &mut view.camera.projection
        {
            *fov_y_rad = self.settings.fov_deg.to_radians();
        }
        Some(view)
    }

    /// Stores the latest per-pass GPU timings (when timestamp queries are enabled).
    pub fn set_gpu_timings(&mut self, timings: Option<GpuTimings>) {
        self.meter.gpu_timings = timings;
    }

    /// Records a drawn 3D frame, rendered at `size` pixels for a view `view` pixels large.
    pub fn frame_drawn(&mut self, stats: RenderStats, size: (u32, u32), view: (u32, u32)) {
        self.meter.render = stats;
        self.meter.render_size = size;
        self.meter.view_size = view;
        self.meter.frames = self.meter.frames.wrapping_add(1);
    }

    /// World position of the next ride's mouth and the stop the park's map says it leads to,
    /// while on foot in a building on the map. On the last lap no way out leads where the map says.
    pub(super) fn exit_pin(&self) -> Option<(Vec3, usize)> {
        if self.hud().phase != Phase::Playing || self.game().route().is_late() {
            return None;
        }
        let zone = match self.staged.as_ref().and_then(|s| s.backdrop) {
            Some((zone, _)) => zone,
            None => self.hud().zone_index,
        };
        let mouth = self.game().world.zone(zone)?.zone.exits.first()?.mouth;
        let to = LINKS.get(crate::route::on_the_map(zone)?)?.to;
        (zone < STOP_COUNT && to < STOP_COUNT).then_some((mouth, to))
    }

    /// The puzzle things to label: the staged one when reviewing, else, on foot, the first
    /// few still waiting for the player within [`MARKER_RANGE`], in the zone's authored order
    /// (so a label keeps its slot as the player moves).
    fn markers(&self) -> [Option<(Vec3, TargetLabel)>; MARKERS] {
        let mut out = [None; MARKERS];
        if let Some(staged) = &self.staged {
            out[0] = staged.target;
            return out;
        }
        let game = self.game();
        let hud = game.hud();
        if hud.phase != Phase::Playing || !self.overlays.hints {
            return out;
        }
        let eye = game.player().eye();
        let mut slots = out.iter_mut();
        game.play().markers(hud.zone_index, &game.world, |marker| {
            if marker.at.distance(eye) <= MARKER_RANGE
                && let Some(slot) = slots.next()
            {
                *slot = Some((
                    marker.at,
                    TargetLabel {
                        name: marker.name,
                        note: marker.note,
                    },
                ));
            }
        });
        out
    }

    /// Brings the HUD's model and live values up to date. Returns whether the view must be
    /// rebuilt.
    pub fn refresh(&mut self, now: f64) -> bool {
        // A phone or tablet shows its touch controls from the start; a key, a click or the
        // controller switches away again.
        if self.screen.get().touch && !self.touch_seeded {
            self.touch_seeded = true;
            self.overlays.device = Device::Touch;
        }
        // The Home Screen card belongs to the title: once play starts it is not offered again.
        if self.overlays.home_hint && self.hud().phase != Phase::Title {
            self.overlays.home_hint = false;
        }
        let exit = self.exit_pin();
        let markers = self.markers();
        let hud = match &self.staged {
            Some(staged) => &staged.hud,
            None => self.driver.game().hud(),
        };
        let mut changed = self.tracker.update(
            &mut self.model,
            hud,
            Overlays {
                narration: self.settings.narration,
                ..self.overlays
            },
            markers.map(|m| m.map(|(_, label)| label)),
            exit.map(|(_, to)| to),
            now,
        );
        let touch = self.overlays.device == Device::Touch;
        let click_to_look = self.capture == Capture::Element
            && !touch
            && self.wants_pointer()
            && !self.pointer_locked.get();
        if self.model.click_to_look != click_to_look {
            self.model.click_to_look = click_to_look;
            changed = true;
        }
        let resume_captures = self.capture == Capture::Element && !touch;
        if self.model.resume_captures != resume_captures {
            self.model.resume_captures = resume_captures;
            changed = true;
        }
        // The quality section shows only on the pause panel; elsewhere its changes wait.
        if self.overlays.paused {
            let quality = QualityView {
                auto: self.quality.mode() == QualityMode::Auto,
                active: self.quality.settings().preset(),
                device: self
                    .quality
                    .profile()
                    .map(DeviceProfile::summary)
                    .unwrap_or_default(),
                render: self.meter.render_size,
                temporal: self.temporal(),
                upscaled_to: self.meter.view_size,
            };
            if quality != self.model.quality {
                self.model.quality = quality;
                changed = true;
            }
            let rendering = self
                .quality
                .rendering(self.meter.view_size, self.pixel_budget);
            let q = rendering.settings;
            let settings_view = SettingsView {
                tab: self.pause_tab,
                aa: self.settings.effective_aa(rendering.temporal),
                render_scale: self.settings.effective_render_scale(&rendering),
                ssao_vbgi: self.settings.effective_ssao_vbgi(&q),
                ssr: self.settings.effective_ssr(&q),
                light_shafts: self.settings.effective_light_shafts(&q),
                bloom: self.settings.effective_bloom(&q),
                grain_vignette: self.settings.grain_vignette,
                fov_deg: self.settings.fov_deg,
                mouse_sensitivity: self.settings.mouse_sensitivity,
                invert_y: self.settings.invert_y,
                muted: self.is_muted(),
                volume: self.settings.volume,
                narration: self.settings.narration,
                stats: self.overlays.stats,
            };
            if settings_view != self.model.settings {
                self.model.settings = settings_view;
                changed = true;
            }
        }

        let live = &self.live;
        live.title.set(hud.title_fade);
        live.breath
            .set(0.62 + 0.38 * (0.5 + 0.5 * (now as f32 * 2.2).sin()));
        live.hold.set(
            hud.prompt.map_or(0.0, |p| p.hold.clamp(0.0, 1.0)) * crate::hud::field::HOLD_WIDTH,
        );
        if let Some(at) = hud.prompt.and_then(|p| p.wheel?.hand) {
            let out = crate::hud::field::WHEEL_RADIUS;
            live.hand_at.set([at.cos() * out, -at.sin() * out]);
        }
        let ride = match &self.staged {
            Some(staged) => staged.ride_progress,
            None => self.game().ride_progress().unwrap_or(0.0),
        };
        live.ride_at.set(crate::hud::strip::ride_offset(
            hud.zone_index,
            hud.chapter,
            ride,
        ));

        let [w, h] = self.viewport;
        let staged = self.staged.is_some();
        let poll_frame = self.meter.polls;
        let (marker_pins, exit_pin) = {
            let mut cache = self.anchor_cache;
            let view = self.frame_view(w / h);
            // Labels live on the HUD's canvas, which is scaled to the window: project straight
            // into its units.
            let canvas = crate::hud::canvas_size((w, h));
            let mut project = |index: usize, point: Vec3| {
                let view = view.as_ref()?;
                pin_on_screen(
                    view.scene,
                    &view.camera,
                    view.slot,
                    point,
                    canvas,
                    &mut cache[index],
                    poll_frame,
                    staged,
                )
            };
            let mut marker_pins = [None; MARKERS];
            for (index, marker) in markers.iter().enumerate() {
                marker_pins[index] = marker.and_then(|(at, _)| project(index, at));
            }
            let exit_pin = exit.and_then(|(at, _)| project(MARKERS, at));
            self.anchor_cache = cache;
            (marker_pins, exit_pin)
        };
        for ((pin, at), alpha) in marker_pins
            .iter()
            .zip(&live.marker_at)
            .zip(&live.marker_alpha)
        {
            match pin {
                // A label for something off screen would point at nothing: it waits.
                Some(pin) if pin.on_screen || staged => {
                    at.set(pin.at);
                    let far = ((MARKER_RANGE - pin.distance) / MARKER_FADE).clamp(0.0, 1.0);
                    let near = ((pin.distance - MARKER_NEAR) / 1.2).clamp(0.0, 1.0);
                    alpha.set(if staged {
                        pin.alpha
                    } else {
                        pin.alpha * far * near
                    });
                }
                _ => {
                    alpha.set(0.0);
                }
            }
        }
        match exit_pin {
            Some(pin) => {
                live.exit_at.set(pin.at);
                // Up close the prompt speaks for the mouth: the marker steps back. And it does not
                // stand in the name of the place.
                let clear = if self.model.card.is_some() { 0.0 } else { 1.0 };
                live.exit_alpha
                    .set(pin.alpha * clear * ((pin.distance - 1.6) / 1.6).clamp(0.0, 1.0));
                let metres = pin.distance.round() as u32;
                if metres != self.meter.distance_shown {
                    self.meter.distance_shown = metres;
                    live.exit_distance.set(format!("{metres} m"));
                }
            }
            None => {
                live.exit_alpha.set(0.0);
            }
        }

        if now - self.meter.sampled_at >= STATS_PERIOD {
            let meter = &mut self.meter;
            let span = (now - meter.sampled_at) as f32;
            meter.fps = meter.frames.wrapping_sub(meter.frames_at_sample) as f32 / span.max(1e-3);
            meter.frames_at_sample = meter.frames;
            meter.sampled_at = now;
            if self.overlays.stats {
                self.write_stats();
            }
        }
        changed
    }

    /// Writes the statistics plate's values.
    fn write_stats(&self) {
        let (meter, stats) = (&self.meter, &self.meter.render);
        let frame_ms = if meter.fps > 0.0 {
            1000.0 / meter.fps
        } else {
            0.0
        };
        let triangles = if stats.triangles >= 1_000_000 {
            format!("{:.2} M", stats.triangles as f64 / 1e6)
        } else {
            format!("{:.0} k", stats.triangles as f64 / 1e3)
        };
        let values = [
            format!("{frame_ms:.1} ms"),
            format!("{:.0} fps", meter.fps),
            stats.draw_calls.to_string(),
            triangles,
            format!("{} / {}", stats.active_lights, stats.shadow_tiles),
            format!("{:.0} MB", stats.texture_bytes as f64 / 1_048_576.0),
            format!("{} × {}", meter.render_size.0, meter.render_size.1),
            meter.view_builds.get().to_string(),
        ];
        for (slot, value) in self.live.stats.iter().zip(values) {
            slot.set(value);
        }
        match &self.meter.gpu_timings {
            Some(timings) => {
                self.live
                    .gpu_total
                    .set(format!("{:.2} ms", timings.total_ms()));
                let passes = timings.passes();
                for i in 0..GPU_PASS_ROWS {
                    if let Some((name, ms)) = passes.get(i) {
                        self.live.gpu_pass_names[i].set((*name).to_owned());
                        self.live.gpu_pass_times[i].set(format!("{ms:.2} ms"));
                    } else {
                        self.live.gpu_pass_names[i].set(String::new());
                        self.live.gpu_pass_times[i].set(String::new());
                    }
                }
            }
            None => {
                self.live.gpu_total.set("unavailable".to_owned());
                for i in 0..GPU_PASS_ROWS {
                    self.live.gpu_pass_names[i].set(String::new());
                    self.live.gpu_pass_times[i].set(String::new());
                }
            }
        }
    }
}

/// A scene point placed on screen for a label.
#[derive(Clone, Copy)]
struct Pin {
    /// Where the label goes, in view points, kept inside the window.
    at: [f32; 2],
    /// How strongly to draw it: fainter when something stands in front of the point.
    alpha: f32,
    /// Distance from the camera in metres.
    distance: f32,
    /// The point is inside the view.
    on_screen: bool,
}

/// Projects `point` through `camera` onto a view `size` units across, or `None` when it is
/// behind the viewer. Occlusion raycasts are skipped for off-screen points and cached when the
/// eye has not moved or within [`ANCHOR_OCCLUSION_STRIDE`] frames.
#[allow(clippy::too_many_arguments)]
fn pin_on_screen(
    scene: &Scene,
    camera: &Camera,
    slot: usize,
    point: Vec3,
    size: [f32; 2],
    cache: &mut AnchorCache,
    frame: u32,
    force_raycast: bool,
) -> Option<Pin> {
    if !point.is_finite() || size[0] <= 0.0 || size[1] <= 0.0 {
        return None;
    }
    let clip = camera.view_proj() * point.extend(1.0);
    if !clip.is_finite() || clip.w <= 1e-6 {
        return None;
    }
    let ndc = clip.truncate() / clip.w;
    if !(0.0..=1.0).contains(&ndc.z) {
        return None;
    }
    let x = (ndc.x * 0.5 + 0.5) * size[0];
    let y = (0.5 - ndc.y * 0.5) * size[1];
    let distance = camera.eye.distance(point);
    // Above the strip's band at the foot, a label can stand on its point.
    let on_screen = (0.0..=size[0]).contains(&x) && (0.0..=size[1] * (1.0 - PIN_FOOT)).contains(&y);
    let occluded = if !on_screen {
        false
    } else {
        let same_target = cache.valid
            && cache.slot == slot
            && cache.point.distance_squared(point) <= ANCHOR_STILL_SQ;
        let still = same_target && camera.eye.distance_squared(cache.eye) <= ANCHOR_STILL_SQ;
        let fresh = same_target && frame.wrapping_sub(cache.frame) < ANCHOR_OCCLUSION_STRIDE;
        if !force_raycast && (still || fresh) {
            cache.occluded
        } else {
            let occluded = scene
                .project_anchor(camera, point, size[0], size[1], None)
                .is_some_and(|anchor| anchor.occluded);
            *cache = AnchorCache {
                valid: true,
                slot,
                point,
                eye: camera.eye,
                occluded,
                frame,
            };
            occluded
        }
    };
    Some(Pin {
        at: [
            x.clamp(PIN_INSET, (size[0] - PIN_INSET).max(PIN_INSET)),
            y.clamp(
                PIN_INSET + 40.0,
                (size[1] * (1.0 - PIN_FOOT)).max(PIN_INSET + 40.0),
            ),
        ],
        alpha: match (on_screen, occluded) {
            (true, false) => 1.0,
            (true, true) => 0.62,
            // Clamped to an edge it would sit over the objective or the strip: it waits.
            (false, _) => 0.0,
        },
        distance,
        on_screen,
    })
}

/// Rune's per-frame hook: gathers captured mouse input, steps the game and refreshes the HUD.
/// Returns whether the view must be rebuilt.
pub fn poll(s: &mut Shell, now: f64, tx: &mut Tx) -> bool {
    let began = crate::clock::Stopwatch::start();
    let changed = poll_inner(s, now, tx);
    s.meter.poll_seconds += began.seconds();
    s.meter.polls += 1;
    changed
}

fn poll_inner(s: &mut Shell, now: f64, tx: &mut Tx) -> bool {
    let frame_dt = s.last_poll.map_or(0.0, |last| (now - last) as f32);
    let dt = frame_dt.clamp(0.0, 0.1);
    s.last_poll = Some(now);
    // Only frames of play judge the quality: the title and the pause panel idle.
    if s.wants_pointer() && s.focused && s.quality.observe_frame(frame_dt) {
        println!("quality: frames stayed slow; now {}", s.quality.label());
    }
    s.elapsed += dt;

    // The browser released the lock (Escape, or the tab lost focus): pause, as Escape does in
    // the window.
    let locked = s.pointer_locked.get();
    if s.was_locked && !locked && s.wants_pointer() {
        s.toggle_pause();
    }
    s.was_locked = locked;

    let captured = s.wants_pointer() && s.capture == Capture::PointerMode;
    tx.set_pointer_mode(if captured {
        PointerMode::locked()
    } else {
        PointerMode::FREE
    });
    let touch = s.overlays.device == Device::Touch;
    let held = captured || (s.wants_pointer() && (locked || touch));
    s.game_mut().set_pointer_captured(held);
    if captured {
        let [dx, dy] = tx.take_raw_pointer_motion();
        s.controls
            .look_scaled(dx, dy, s.settings.mouse_sensitivity, s.settings.invert_y);
        if dx.abs() + dy.abs() > MOUSE_USE {
            s.overlays.device = Device::Keys;
        }
        for event in tx.take_raw_pointer_buttons() {
            s.overlays.device = Device::Keys;
            s.wake_sound();
            match event.button {
                PointerButton::Primary => s.controls.primary_button(event.pressed),
                PointerButton::Secondary if event.pressed => s.controls.secondary_button(),
                _ => {}
            }
        }
    }

    pad::poll(s, tx);
    touch::poll(s, tx);
    s.step(dt);
    if s.auto_quit.is_some_and(|limit| s.elapsed >= limit) {
        s.auto_quit = None;
        println!(
            "auto-quit after {:.1} s: {} frames, {:.0} fps average, {} HUD rebuilds, {:.3} ms per frame in game step and HUD refresh",
            s.elapsed,
            s.meter.frames,
            s.meter.frames as f32 / s.elapsed.max(1e-3),
            s.meter.view_builds.get(),
            s.meter.poll_seconds * 1000.0 / f64::from(s.meter.polls.max(1)),
        );
        tx.quit();
    }
    // Keep polling even when Rune has nothing else to wake for, unless paused with no game
    // controller attached so the window can rest at 0% GPU/CPU.
    if !s.overlays.paused || s.pad.device.is_some() {
        tx.wake_after(Duration::from_millis(250));
    }
    s.refresh(now)
}
