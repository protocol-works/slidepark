//! The windowed game: a Rune app whose whole window is one Relic viewport, with the HUD laid
//! over it by Rune.
//!
//! The game owns its scenes, camera and post-processing, so the bridge is used in its
//! host-owned form: the view mounts an effect slot, and every frame the bridge's `on_frame`
//! hook hands that slot the game's current scene to render ([`RelicFrame::present_scene`]).
//! Rune then composites the HUD on top in the same pass.

use relic::wgpu;
use relic_rune::{RelicCompositor, RelicConfig, RelicFrame};
use rune::compose::{Compositor, Frame};
use rune::{App, AppSpec, Cx, El, Tx, el};

use crate::app::shell::{self, Shell, VIEWPORT_SLOT};
use crate::game::Game;
use crate::hud;
use crate::look;
use crate::zone::BuildResult;

/// Size of the window when it opens, in points.
const WINDOW_SIZE: (f32, f32) = (1280.0, 720.0);

/// The HUD's faces: Inter for lettering, IBM Plex Mono for figures. See `assets/hud/SOURCES.md`.
static FONTS: [&[u8]; 2] = [
    include_bytes!("../../assets/hud/InterVariable.ttf"),
    include_bytes!("../../assets/hud/IBMPlexMono-Medium.ttf"),
];

/// Draws through the Relic bridge and keeps the display link running.
///
/// The bridge can only keep frames coming by also asking Rune to rebuild the view each frame
/// (`RelicFrame::set_animating`). A game draws every frame but its HUD changes rarely, so this
/// wrapper reports the compositor as animating itself and leaves the view alone.
struct ParkCompositor {
    relic: RelicCompositor<Shell>,
}

impl Compositor<Shell> for ParkCompositor {
    fn features(&self) -> wgpu::Features {
        Compositor::features(&self.relic)
    }

    fn render(&mut self, f: &mut Frame<'_, Shell>) {
        self.relic.render(f);
    }

    fn release_gpu(&mut self) {
        self.relic.release_gpu();
    }

    fn animating(&self) -> bool {
        true
    }
}

/// The bridge's per-frame hook: renders the game's scene into the viewport slot.
fn draw_scene(s: &mut Shell, frame: &mut RelicFrame<'_>) {
    let (Some([_, _, w, h]), Some((px_w, px_h))) = (
        frame.slot_rect(VIEWPORT_SLOT),
        frame.slot_pixel_size(VIEWPORT_SLOT),
    ) else {
        return;
    };
    s.set_viewport([w, h]);
    // Render the scene at no more than the pixel budget, however dense the display; the HUD
    // is still drawn at the window's full resolution.
    let pixels = (px_w as f32 * px_h as f32).max(1.0);
    let scale = (s.pixel_budget as f32 / pixels).sqrt().clamp(0.25, 1.0);
    frame.pool_mut().set_render_scale(scale);
    if !s.draw_scene {
        return;
    }
    let Some((render_w, render_h)) = frame.slot_render_size(VIEWPORT_SLOT) else {
        return;
    };
    s.prepare_frame();
    let stats = {
        let Some(view) = s.frame_view(render_w as f32 / render_h.max(1) as f32) else {
            return;
        };
        frame.present_scene(VIEWPORT_SLOT, view.scene, &view.camera, Some(view.post))
    };
    if let Some(stats) = stats {
        s.frame_drawn(stats, (render_w, render_h));
    }
    s.update_audio();
}

/// The view: the viewport, and the HUD over it.
fn view(s: &Shell, cx: &mut Cx<Shell>) -> El {
    s.meter.view_builds.set(s.meter.view_builds.get() + 1);
    el().key("root")
        .w_full()
        .h_full()
        .child(
            rune::effect(VIEWPORT_SLOT)
                .key("viewport")
                .pin(Some(0.0), Some(0.0), Some(0.0), Some(0.0))
                .on_press(|s: &mut Shell, tx: &mut Tx| {
                    // A click on the scene does what Enter does at the title.
                    s.controls.start();
                    tx.live_only();
                }),
        )
        .child(hud::view(&s.model, &s.live, cx.window_size()))
}

fn on_focus(s: &mut Shell, focused: bool, tx: &mut Tx) {
    s.focused = focused;
    if !focused {
        s.controls.release_all();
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
            .post_processing(Some(look::base()))
            .on_frame(draw_scene),
    );
    App::new(spec)
        .with_state(shell)
        .on_key_capture(shell::on_key_down)
        .on_key_up_capture(shell::on_key_up)
        .on_modifiers(shell::on_modifiers)
        .on_focus(on_focus)
        .compositor(ParkCompositor { relic })
}

/// Opens the window and runs until it closes. `size` caps the pixels the scene renders at.
/// Sound plays unless no audio device opens; `mute` starts it silenced (M toggles it). A game
/// controller is read when one is (or later gets) connected.
pub fn run(
    game: Game,
    size: (u32, u32),
    auto_quit: Option<f32>,
    vsync: bool,
    mute: bool,
) -> BuildResult<()> {
    let audio = crate::audio::Audio::open(mute)
        .inspect_err(|e| eprintln!("no sound: {e}"))
        .ok();
    let shell = Shell::play(game, size, auto_quit)
        .with_audio(audio)
        .with_pad(crate::app::pad::Pad::open());
    app(shell)
        .vsync(vsync)
        // Rune reads its own flags from the process arguments; slidepark's are already parsed.
        .args(Vec::new())
        .try_run()
        .map_err(Into::into)
}
