//! The windowed game: a Rune app whose whole window is one Relic viewport, with the HUD laid
//! over it by Rune.
//!
//! The game owns its scenes, camera and post-processing, so the bridge is used in its
//! host-owned form: the view mounts an effect slot, and every frame the bridge's `on_frame`
//! hook hands that slot the game's current scene to render ([`RelicFrame::present_scene`]).
//! Rune then composites the HUD on top in the same pass.

use relic::prelude::{Scene, WarmBudget};
use relic::wgpu;
use relic_rune::{RelicCompositor, RelicConfig, RelicFrame};
use rune::compose::{Compositor, Frame};
use rune::{App, AppSpec, Cx, El, PointerKind, TouchEvent, Tx, el};

use crate::app::shell::{self, Capture, Host, Screen, Shell, VIEWPORT_SLOT};
use crate::game::{Game, Mode, Stage};
use crate::hud;
use crate::hud::model::Device;
use crate::links::LINKS;
use crate::look;
use crate::quality::DeviceProfile;
use crate::world::{Part, World};
use crate::zone::BuildResult;

/// Size of the window when it opens, in points.
pub const WINDOW_SIZE: (f32, f32) = (1280.0, 720.0);

/// The HUD's faces (and the loading screen's): Inter for lettering, IBM Plex Mono for figures. See `assets/hud/SOURCES.md`.
pub static FONTS: [&[u8]; 2] = [
    include_bytes!("../../assets/hud/InterVariable.ttf"),
    include_bytes!("../../assets/hud/IBMPlexMono-Medium.ttf"),
];

/// Draws through the Relic bridge and keeps the display link running while the game is active.
///
/// The bridge can only keep frames coming by also asking Rune to rebuild the view each frame
/// (`RelicFrame::set_animating`). A game draws every frame while unpaused but its HUD changes
/// rarely, so this wrapper reports the compositor as animating itself when `is_animating` holds
/// and lets the GPU rest at 0% when paused.
pub struct ParkCompositor<S: 'static> {
    /// The bridge.
    pub relic: RelicCompositor<S>,
    animating: bool,
    is_animating: fn(&S) -> bool,
}

impl<S: 'static> ParkCompositor<S> {
    /// Wraps `relic`, keeping the display link active whenever `is_animating` returns `true`.
    pub fn new(relic: RelicCompositor<S>, is_animating: fn(&S) -> bool) -> Self {
        Self {
            relic,
            animating: true,
            is_animating,
        }
    }
}

impl<S: 'static> Compositor<S> for ParkCompositor<S> {
    fn features(&self) -> wgpu::Features {
        Compositor::features(&self.relic)
    }

    fn render(&mut self, f: &mut Frame<'_, S>) {
        self.relic.render(f);
        self.animating = (self.is_animating)(&f.rt.state);
    }

    fn release_gpu(&mut self) {
        self.relic.release_gpu();
    }

    fn animating(&self) -> bool {
        self.animating
    }
}

/// The bridge's per-frame hook: renders the game's scene into the viewport slot.
pub fn draw_scene(s: &mut Shell, frame: &mut RelicFrame<'_>) {
    let (Some([_, _, w, h]), Some((px_w, px_h))) = (
        frame.slot_rect(VIEWPORT_SLOT),
        frame.slot_pixel_size(VIEWPORT_SLOT),
    ) else {
        return;
    };
    s.set_viewport([w, h]);
    // Render the scene at no more than the pixel budget, however dense the display; the HUD
    // is still drawn at the window's full resolution.
    if s.quality.profile().is_none() {
        let info = frame.device().adapter_info();
        let hints = crate::quality::host_hints();
        let profile = DeviceProfile::classify(info.device_type, &info.name, &hints);
        s.quality.detect(profile);
    }
    let rendering = s.quality.rendering((px_w, px_h), s.pixel_budget);
    let pixels = (px_w as f32 * px_h as f32).max(1.0);
    let budget = (s.pixel_budget as f32 / pixels).sqrt();
    let scale = (budget.min(1.0) * s.settings.effective_render_scale(&rendering)).clamp(0.25, 1.0);
    frame.pool_mut().set_render_scale(scale);
    // Idempotent: a change of sample count or texture budget updates the slot once.
    frame.pool_mut().set_samples(rendering.samples());
    frame
        .pool_mut()
        .set_texture_budget(rendering.settings.texture_budget());
    if !s.draw_scene {
        return;
    }
    let Some((render_w, render_h)) = frame.slot_render_size(VIEWPORT_SLOT) else {
        return;
    };
    s.prepare_frame();
    let (stats, cut) = {
        let Some(view) = s.frame_view(render_w as f32 / render_h.max(1) as f32) else {
            return;
        };
        let post = s.settings.apply_post(view.post, &rendering);
        // Every scene is drawn in the one slot: a change of scene, or a jump of the point of
        // view, must not blend the old picture into the new.
        let mut watch = s.cut_watch.get();
        let cut = watch.cut(view.slot, view.cut);
        s.cut_watch.set(watch);
        let (device, queue, format) = (frame.device(), frame.queue(), frame.surface_format());
        let pool = frame.pool_mut();
        pool.viewport_mut(device, VIEWPORT_SLOT)
            .renderer_mut()
            .set_gpu_timings(queue, s.overlays.stats);
        if cut {
            pool.reset_slot_taa_history(VIEWPORT_SLOT);
        }
        // A headless capture keeps one frame: TAA starts over and converges on it first, so
        // the picture does not depend on the frames before.
        if rune::is_headless() && post.taa.enabled {
            pool.set_slot_post_processing(VIEWPORT_SLOT, Some(post));
            pool.reset_slot_taa_history(VIEWPORT_SLOT);
            pool.settle_slot_taa(
                VIEWPORT_SLOT,
                device,
                queue,
                view.scene,
                &view.camera,
                (px_w, px_h),
                format,
            );
        }
        (
            frame.present_scene(VIEWPORT_SLOT, view.scene, &view.camera, Some(post)),
            cut,
        )
    };
    if cut {
        s.quality.reset_governor();
    }
    if let Some(stats) = stats {
        s.frame_drawn(stats, (render_w, render_h), (px_w, px_h));
    }
    let gpu_timings = frame
        .pool_mut()
        .viewport(VIEWPORT_SLOT)
        .and_then(|v| v.renderer().gpu_timings())
        .cloned();
    s.set_gpu_timings(gpu_timings);
    s.update_audio();
}

/// Maximum frames spent warming a single scene before moving on so loading never stalls.
const MAX_WARM_FRAMES_PER_SCENE: u32 = 120;

/// Upfront GPU pre-warming queue covering every loaded zone, every link, and every active
/// [`crate::look::warm_post_configs`] post-processing pipeline.
///
/// Warms non-starting zones and links first and finishes with `Part::Zone(0)` (Observatory)
/// LAST so Observatory's textures and geometry batches are 100% hot when play begins.
#[derive(Clone, Debug)]
pub struct WarmQueue {
    parts: Vec<Part>,
    index: usize,
    frames_on_current: u32,
    post_index: usize,
    warm_other_textures: bool,
}

impl WarmQueue {
    /// Builds a warming queue for every loaded part in `world`, putting Observatory (`Zone(0)`)
    /// last so it remains hot in VRAM when play starts.
    pub fn for_world(world: &World, warm_other_textures: bool) -> Self {
        let mut parts = Vec::new();
        for i in 1..world.zones.len() {
            if world.zone(i).is_some() {
                parts.push(Part::Zone(i));
            }
        }
        for i in 0..world.links.len() {
            if world.link(i).is_some() {
                parts.push(Part::Link(i));
            }
        }
        if world.zone(0).is_some() {
            parts.push(Part::Zone(0));
        }
        Self {
            parts,
            index: 0,
            frames_on_current: 0,
            post_index: 0,
            warm_other_textures,
        }
    }

    /// The scene currently being warmed, or `None` once every scene and PostFX config is warm.
    pub fn current(&self) -> Option<Part> {
        self.parts.get(self.index).copied()
    }

    /// Whether every queued scene and PostFX pipeline has finished warming.
    pub fn is_complete(&self) -> bool {
        self.index >= self.parts.len()
    }

    /// Runs one bounded pre-warm step on `frame`. Returns `true` once the whole queue finishes.
    pub fn step(&mut self, world: &World, frame: &mut RelicFrame<'_>, budget: WarmBudget) -> bool {
        let Some(part) = self.current() else {
            return true;
        };
        let scene = match part {
            Part::Zone(i) => world.zone(i).map(|z| &z.zone.scene),
            Part::Link(i) => world.link(i).map(|l| &l.link.scene),
        };
        let Some(scene) = scene else {
            self.index += 1;
            self.frames_on_current = 0;
            return self.is_complete();
        };

        let post_configs = look::warm_post_configs();
        if self.post_index < post_configs.len() {
            frame
                .pool_mut()
                .set_slot_post_processing(VIEWPORT_SLOT, Some(post_configs[self.post_index]));
        }

        let mut step_budget = budget;
        if !self.warm_other_textures && part != Part::Zone(0) {
            step_budget.max_textures = 0;
        }
        let progress = frame.warm_scene(VIEWPORT_SLOT, scene, step_budget);
        self.frames_on_current = self.frames_on_current.saturating_add(1);

        if progress.complete || self.frames_on_current >= MAX_WARM_FRAMES_PER_SCENE {
            if self.post_index + 1 < post_configs.len() {
                self.post_index += 1;
                self.frames_on_current = 0;
            } else {
                self.index += 1;
                self.frames_on_current = 0;
            }
            if self.is_complete() {
                frame
                    .pool_mut()
                    .set_slot_post_processing(VIEWPORT_SLOT, Some(look::base()));
                return true;
            }
        }
        false
    }
}

/// The bridge's staged pre-warm hook: drains the upfront [`WarmQueue`] (all zones, links and
/// PostFX pipelines) on desktop startup, then keeps the upcoming scene hot ahead of seam
/// crossings.
pub fn prewarm_scene(s: &mut Shell, frame: &mut RelicFrame<'_>) {
    if rune::is_headless() || s.overlays.paused || !s.draw_scene {
        return;
    }
    if s.step_upfront_warm(frame) {
        return;
    }
    if s.meter.frames.is_multiple_of(KEEPS)
        && let Some(scene) = two_years(s.game())
    {
        let _ = frame.warm_scene(VIEWPORT_SLOT, scene, WarmBudget::default());
    }
    let Some(scene) = upcoming_scene(s.game()) else {
        return;
    };
    let _ = frame.warm_scene(VIEWPORT_SLOT, scene, WarmBudget::default());
}

/// Frames from one time to the next that the hidden years of a room are asked after. The renderer lets go of what it
/// has not drawn for 240 of them, and the goggles would stutter while all of it is brought back.
pub(super) const KEEPS: u32 = 90;

/// The room the player is in, if the goggles have more to show in it than is to be seen now.
pub(super) fn two_years(game: &Game) -> Option<&Scene> {
    let Stage::Zone(zone) = game.stage() else {
        return None;
    };
    let zone = &game.world.zone(zone)?.zone;
    zone.gameplay.film.is_some().then_some(&zone.scene)
}

/// The next scene the player will cross into, so its GPU resources can warm ahead of the seam.
fn upcoming_scene(game: &Game) -> Option<&Scene> {
    let stage = game.other_side().or_else(|| match game.mode() {
        Mode::Walk { zone } | Mode::Alight { zone, .. } => game.way_on(zone).map(Stage::Link),
        Mode::Enter { link, .. } => Some(Stage::Link(link)),
        Mode::Settle { link, .. } | Mode::Ride { link, .. } | Mode::Rise { link, .. } => {
            Some(Stage::Zone(LINKS[link].to))
        }
    })?;
    match stage {
        Stage::Zone(zone) => game.world.zone(zone).map(|z| &z.zone.scene),
        Stage::Link(link) => game.world.link(link).map(|l| &l.link.scene),
    }
}

/// The view: the viewport, and the HUD over it.
fn view(s: &Shell, cx: &mut Cx<Shell>) -> El {
    play_view::<Shell>(s, Screen::of(cx))
}

/// The game's view on `screen`, in an app whose state is `H`.
pub fn play_view<H: Host>(s: &Shell, screen: Screen) -> El {
    s.meter.view_builds.set(s.meter.view_builds.get() + 1);
    s.pointer_locked.set(screen.locked);
    s.screen.set(screen);
    let locked = screen.locked;
    let viewport = rune::effect(VIEWPORT_SLOT)
        .key("viewport")
        .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
        .on_press(|h: &mut H, tx: &mut Tx| {
            // A click or a tap on the scene does what Enter does at the title. A tap says the
            // player holds a touchscreen.
            let tapped = tx
                .press_point()
                .is_some_and(|p| p.pointer_kind() == PointerKind::Touch);
            let mut rebuild = false;
            if let Some(s) = h.shell_mut() {
                s.controls.start();
                s.wake_sound();
                if tapped && s.overlays.device != Device::Touch {
                    s.overlays.device = Device::Touch;
                    rebuild = true;
                }
            }
            if !rebuild {
                tx.live_only();
            }
        });
    el().key("root")
        .w_full()
        .h_full()
        .child(element_capture::<H>(
            touch_scene::<H>(viewport, s),
            s,
            locked,
        ))
        .child(hud::view::<H>(&s.model, &s.live, &screen.layout()))
}

/// In play the scene takes every finger that lands on it, each by its own id: the left side
/// walks with a floating stick and the rest looks ([`crate::app::touch`]). At the title it
/// takes none, so a tap is an ordinary press, which a browser counts as the gesture that may
/// start sound.
fn touch_scene<H: Host>(viewport: El, s: &Shell) -> El {
    if !s.in_control() || s.overlays.paused || s.staged.is_some() {
        return viewport;
    }
    viewport.on_touch(|h: &mut H, event: TouchEvent, tx: &mut Tx| {
        let rebuild = h.shell_mut().is_some_and(|s| s.touch_scene(&event));
        if !rebuild {
            tx.live_only();
        }
        true
    })
}

/// With [`Capture::Element`] the scene asks for the pointer lock whenever the pause panel is
/// closed, so the click that starts the game also captures the mouse (a browser allows a lock
/// only from a click). While locked, motion turns the view and the buttons use and throw. A
/// touchscreen has no pointer to lock.
fn element_capture<H: Host>(viewport: El, s: &Shell, locked: bool) -> El {
    if s.capture != Capture::Element
        || s.overlays.paused
        || s.staged.is_some()
        || s.overlays.device == Device::Touch
    {
        return viewport;
    }
    look_lock::<H>(viewport)
        .on_pressing_change(move |h: &mut H, down, tx: &mut Tx| {
            if let Some(s) = h.shell_mut().filter(|s| locked && s.wants_pointer()) {
                s.controls.primary_button(down);
            }
            tx.live_only();
        })
        .on_secondary_press(move |h: &mut H, _, tx: &mut Tx| {
            if let Some(s) = h.shell_mut().filter(|s| locked && s.wants_pointer()) {
                s.controls.secondary_button();
            }
            tx.live_only();
        })
}

/// `el` asks for the pointer lock: a primary press on it captures the mouse, and while the lock
/// is held its motion turns the view, as raw mouse motion does in the window (both in points).
pub fn look_lock<H: Host>(el: El) -> El {
    el.pointer_lock(|h: &mut H, [dx, dy], tx: &mut Tx| {
        if let Some(s) = h.shell_mut() {
            s.controls
                .look_scaled(dx, dy, s.settings.mouse_sensitivity, s.settings.invert_y);
            if dx.abs() + dy.abs() > shell::MOUSE_USE {
                s.overlays.device = Device::Keys;
            }
        }
        tx.live_only();
    })
}

pub fn on_focus(s: &mut Shell, focused: bool, tx: &mut Tx) {
    s.focused = focused;
    if !focused {
        s.let_go();
    }
    tx.live_only();
}

/// The Rune app around `shell`, for the window and for headless capture alike.
pub fn app(shell: Shell) -> App<Shell> {
    let mut spec = AppSpec::without_init("slidepark", WINDOW_SIZE, view);
    spec.min_size = Some((640.0, 360.0));
    spec.fonts = &FONTS;
    spec.families = ("Inter Variable", "IBM Plex Mono");
    spec.poll = Some(shell::poll);
    let relic = RelicCompositor::with_config(
        RelicConfig::new()
            .features(relic::render::GPU_TIMING_FEATURES)
            .with_hdr_compact(true)
            .with_shader_f16(true)
            .with_subgroups(true)
            .post_processing(Some(look::base()))
            .on_prewarm(prewarm_scene)
            .on_frame(draw_scene),
    );
    App::new(spec)
        .with_state(shell)
        .on_key_capture(shell::on_key_down)
        .on_key_up_capture(shell::on_key_up)
        .on_modifiers(shell::on_modifiers)
        .on_focus(on_focus)
        .compositor(ParkCompositor::new(relic, |s: &Shell| !s.overlays.paused))
}

/// Opens the window and runs until it closes. `size` caps the pixels the scene renders at.
/// Sound plays unless no audio device opens; `mute` starts it silenced (M toggles it). A game
/// controller is read when one is (or later gets) connected.
pub fn run(shell: Shell, vsync: bool, mute: bool) -> BuildResult<()> {
    let audio = crate::audio::Audio::load_and_open(&crate::files::Files::default(), mute)
        .inspect_err(|e| eprintln!("no sound: {e}"))
        .ok();
    let shell = shell
        .with_audio(audio)
        .with_pad(crate::app::pad::Pad::open());
    app(shell)
        .vsync(vsync)
        // Rune reads its own flags from the process arguments; slidepark's are already parsed.
        .args(Vec::new())
        .try_run()
        .map_err(Into::into)
}
