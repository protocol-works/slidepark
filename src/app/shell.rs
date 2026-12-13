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
use rune::{Key, KeyEvent, Mods, PointerButton, PointerMode, Tx};

use crate::app::controls::{Controls, GameKey};
use crate::app::playthrough::{Playthrough, Tick};
use crate::game::{Game, shot_camera};
use crate::hud::model::{HudLive, HudModel, ModelTracker, Overlays, TargetLabel};
use crate::hud::source::Source;
use crate::hud_state::{HudState, Phase, ZONE_COUNT};
use crate::input::Input;
use crate::look;
use crate::render::FrameView;
use crate::zone::BuildResult;

/// The effect slot the 3D view is drawn in.
pub const VIEWPORT_SLOT: u32 = 1;
/// Simulation tick of the windowed game, seconds.
pub const TICK: f32 = 1.0 / 120.0;
/// Seconds between refreshes of the statistics plate.
const STATS_PERIOD: f64 = 0.25;
/// How close to the window's edge a scene label may sit, in view points.
const PIN_INSET: f32 = 70.0;

/// Who steps the game.
pub enum Driver {
    /// The player, through [`poll`].
    Play(Game),
    /// A scripted playthrough, stepped by the headless capture.
    Script(Playthrough),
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
    /// Pixel size the 3D view was last rendered at.
    pub render_size: (u32, u32),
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

/// The app state.
pub struct Shell {
    driver: Driver,
    source: Source,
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
}

impl Shell {
    /// A shell around a game the player controls, opening on the title.
    pub fn play(game: Game, pixel_budget: (u32, u32), auto_quit: Option<f32>) -> Self {
        Self::new(
            Driver::Play(game),
            Source::new(false),
            pixel_budget,
            auto_quit,
        )
    }

    /// Skips the title: play starts at once.
    pub fn without_title(mut self) -> Self {
        self.source = Source::new(true);
        self
    }

    /// A shell around a scripted playthrough, already past the title.
    pub fn scripted(run: Playthrough, pixel_budget: (u32, u32)) -> Self {
        Self::new(Driver::Script(run), Source::new(true), pixel_budget, None)
    }

    fn new(driver: Driver, source: Source, budget: (u32, u32), auto_quit: Option<f32>) -> Self {
        Self {
            driver,
            source,
            staged: None,
            controls: Controls::default(),
            overlays: Overlays::default(),
            model: HudModel::default(),
            tracker: ModelTracker::default(),
            live: HudLive::default(),
            meter: Meter::default(),
            last_poll: None,
            accumulator: 0.0,
            elapsed: 0.0,
            viewport: [budget.0 as f32, budget.1 as f32],
            pixel_budget: budget.0.saturating_mul(budget.1).max(1),
            draw_scene: true,
            auto_quit,
        }
    }

    /// The game.
    pub fn game(&self) -> &Game {
        match &self.driver {
            Driver::Play(game) => game,
            Driver::Script(run) => &run.game,
        }
    }

    fn game_mut(&mut self) -> &mut Game {
        match &mut self.driver {
            Driver::Play(game) => game,
            Driver::Script(run) => &mut run.game,
        }
    }

    /// The state the HUD shows.
    pub fn hud(&self) -> &HudState {
        match &self.staged {
            Some(staged) => &staged.hud,
            None => self.source.hud(),
        }
    }

    /// Whether the mouse should be captured: in play and not paused.
    pub fn wants_pointer(&self) -> bool {
        self.staged.is_none() && self.source.in_control() && !self.overlays.paused
    }

    /// Closes the pause panel.
    pub fn resume(&mut self) {
        self.overlays.paused = false;
    }

    /// Opens or closes the pause panel; held keys are let go.
    pub fn toggle_pause(&mut self) {
        self.overlays.paused = !self.overlays.paused;
        self.controls.release_all();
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
        let tick = run.advance()?;
        self.source.tick(
            &run.game,
            &Input::default(),
            None,
            crate::app::playthrough::TICK,
        );
        Ok(tick)
    }

    /// Problems the scripted playthrough met.
    pub fn script_warnings(&self) -> &[String] {
        match &self.driver {
            Driver::Script(run) => run.warnings(),
            Driver::Play(_) => &[],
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
            let input = self.controls.tick();
            // At the title only Enter counts; the game idles behind the prompt.
            let to_game = if self.source.in_control() {
                input
            } else {
                Input {
                    start: input.start,
                    ..Input::default()
                }
            };
            let event = game.step(TICK, &to_game);
            self.source.tick(game, &input, event, TICK);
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
            });
        }
        self.game().view(aspect)
    }

    /// Records a drawn 3D frame.
    pub fn frame_drawn(&mut self, stats: RenderStats, size: (u32, u32)) {
        self.meter.render = stats;
        self.meter.render_size = size;
        self.meter.frames = self.meter.frames.wrapping_add(1);
    }

    /// World position of the next ride's mouth and the stop it leads to, while on foot.
    fn exit_pin(&self) -> Option<(Vec3, usize)> {
        if self.hud().phase != Phase::Playing {
            return None;
        }
        let zone = match self.staged.as_ref().and_then(|s| s.backdrop) {
            Some((zone, _)) => zone,
            None => self.hud().zone_index,
        };
        let mouth = self.game().world.zone(zone)?.zone.exit.mouth;
        Some((mouth, (zone + 1) % ZONE_COUNT))
    }

    /// Brings the HUD's model and live values up to date. Returns whether the view must be
    /// rebuilt.
    pub fn refresh(&mut self, now: f64) -> bool {
        let exit = self.exit_pin();
        let target = self.staged.as_ref().and_then(|s| s.target);
        let hud = match &self.staged {
            Some(staged) => &staged.hud,
            None => self.source.hud(),
        };
        let changed = self.tracker.update(
            &mut self.model,
            hud,
            self.overlays,
            target.map(|(_, label)| label),
            exit.map(|(_, to)| to),
            now,
        );

        let live = &self.live;
        live.title.set(hud.title_fade);
        live.breath
            .set(0.62 + 0.38 * (0.5 + 0.5 * (now as f32 * 2.2).sin()));
        live.hold.set(
            hud.prompt.map_or(0.0, |p| p.hold.clamp(0.0, 1.0)) * crate::hud::field::HOLD_WIDTH,
        );
        let ride = match &self.staged {
            Some(staged) => staged.ride_progress,
            None => self.game().ride_progress().unwrap_or(0.0),
        };
        live.ride_at
            .set(crate::hud::strip::ride_offset(hud.zone_index, ride));

        let [w, h] = self.viewport;
        let (target_pin, exit_pin) = {
            let view = self.frame_view(w / h);
            let project = |point: Vec3| {
                let view = view.as_ref()?;
                pin_on_screen(view.scene, &view.camera, point, [w, h])
            };
            (
                target.and_then(|(at, _)| project(at)),
                exit.and_then(|(at, _)| project(at)),
            )
        };
        match target_pin {
            Some(pin) => {
                live.target_at.set(pin.at);
                live.target_alpha.set(pin.alpha);
            }
            None => {
                live.target_alpha.set(0.0);
            }
        }
        match exit_pin {
            Some(pin) => {
                live.exit_at.set(pin.at);
                // Up close the prompt speaks for the mouth: the marker steps back.
                live.exit_alpha
                    .set(pin.alpha * ((pin.distance - 1.6) / 1.6).clamp(0.0, 1.0));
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
    }
}

/// A scene point placed on screen for a label.
struct Pin {
    /// Where the label goes, in view points, kept inside the window.
    at: [f32; 2],
    /// How strongly to draw it: fainter when something stands in front of the point.
    alpha: f32,
    /// Distance from the camera in metres.
    distance: f32,
}

/// Projects `point` through `camera`, or `None` when it is behind the viewer.
fn pin_on_screen(scene: &Scene, camera: &Camera, point: Vec3, size: [f32; 2]) -> Option<Pin> {
    let anchor = scene.project_anchor(camera, point, size[0], size[1], None)?;
    let [x, y] = anchor.screen;
    let on_screen = (0.0..=size[0]).contains(&x) && (0.0..=size[1]).contains(&y);
    Some(Pin {
        at: [
            x.clamp(PIN_INSET, (size[0] - PIN_INSET).max(PIN_INSET)),
            y.clamp(
                PIN_INSET + 40.0,
                (size[1] - PIN_INSET).max(PIN_INSET + 40.0),
            ),
        ],
        alpha: match (on_screen, anchor.occluded) {
            (true, false) => 1.0,
            (true, true) => 0.62,
            (false, _) => 0.45,
        },
        distance: anchor.distance,
    })
}

/// Rune's per-frame hook: gathers captured mouse input, steps the game and refreshes the HUD.
/// Returns whether the view must be rebuilt.
pub fn poll(s: &mut Shell, now: f64, tx: &mut Tx) -> bool {
    let began = std::time::Instant::now();
    let changed = poll_inner(s, now, tx);
    s.meter.poll_seconds += began.elapsed().as_secs_f64();
    s.meter.polls += 1;
    changed
}

fn poll_inner(s: &mut Shell, now: f64, tx: &mut Tx) -> bool {
    let dt = s
        .last_poll
        .map_or(0.0, |last| (now - last).clamp(0.0, 0.1) as f32);
    s.last_poll = Some(now);
    s.elapsed += dt;

    let captured = s.wants_pointer();
    tx.set_pointer_mode(if captured {
        PointerMode::locked()
    } else {
        PointerMode::FREE
    });
    s.source.set_pointer_captured(captured);
    if captured {
        let [dx, dy] = tx.take_raw_pointer_motion();
        s.controls.look(dx, dy);
        for event in tx.take_raw_pointer_buttons() {
            match event.button {
                PointerButton::Primary => s.controls.primary_button(event.pressed),
                PointerButton::Secondary if event.pressed => s.controls.secondary_button(),
                _ => {}
            }
        }
    }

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
    // Keep polling even when Rune has nothing else to wake for.
    tx.wake_after(Duration::from_millis(250));
    s.refresh(now)
}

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
        match event.key {
            Key::Escape if self.source.in_control() => {
                if !repeat {
                    self.toggle_pause();
                }
                shown
            }
            Key::Function(1) => {
                if !repeat {
                    self.overlays.stats = !self.overlays.stats;
                    self.write_stats();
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
