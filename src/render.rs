//! The one render path shared by the window and the headless captures: the engine's
//! `EmbeddedViewport` (scene pass into HDR, then the `EffectComposer` post chain).

use std::path::Path;

use relic::prelude::*;
use relic::render::{EmbeddedViewport, OffscreenTarget, RenderStats};
use relic::wgpu;

use crate::film::Stock;
use crate::quality::Rendering;
use crate::zone::BuildResult;

/// What to draw for one frame.
pub struct FrameView<'a> {
    /// The active scene.
    pub scene: &'a Scene,
    /// The camera.
    pub camera: Camera,
    /// Post-processing for this frame, fade already applied.
    pub post: PostProcessConfig,
    /// Which of the renderer's slots draws this scene. Every scene has its own
    /// ([`crate::game::slot`]), and so keeps its textures, meshes and pipelines on the GPU
    /// while another scene is on screen.
    pub slot: usize,
    /// The slot of the scene that will be on screen next, if a change is coming: its render
    /// targets are kept ready across the change.
    pub next: Option<usize>,
    /// The game's count of cuts so far ([`crate::game::Game::cuts`]): when it moves on, the
    /// point of view jumped and nothing of the frames before may be blended into this one.
    pub cut: u32,
}

/// Notices the cuts that TAA's own check, which compares cameras, cannot see: another scene
/// on screen (a change of scene inside a slide keeps the camera where it was) or the game's
/// cut counter moving on. Pure, so the window and the headless renderer share it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct CutWatch {
    last: Option<(usize, u32)>,
}

impl CutWatch {
    /// Records the frame about to be drawn from `slot` at the game's `cut` count. Returns
    /// whether it does not continue the frame recorded before, so its TAA history must go.
    pub fn cut(&mut self, slot: usize, cut: u32) -> bool {
        let now = Some((slot, cut));
        let cut = self.last.is_some_and(|last| Some(last) != now);
        self.last = now;
        cut
    }
}

/// How a frame relates to the ones drawn before it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Draw {
    /// The next frame of a sequence, as the window draws it: TAA carries on from the frame
    /// before unless [`CutWatch`] sees a cut.
    Live,
    /// A picture on its own: TAA starts over and runs its whole jitter sequence on this still
    /// view, so the same view always gives the same picture.
    Fresh,
    /// [`Self::Fresh`], for a look at a view beside the sequence (another scene from the same
    /// eye, to compare): the sequence carries on afterwards as if it had not been drawn.
    Aside,
}

/// Size of a `size` frame rendered at `scale` on each axis, at least one pixel.
pub fn scaled(size: (u32, u32), scale: f32) -> (u32, u32) {
    let side = |n: u32| ((n as f32 * scale).round() as u32).max(1);
    (side(size.0), side(size.1))
}

/// Draws [`FrameView`]s for the headless captures, as the window would at the same
/// [`Rendering`]. Every scene is drawn by a viewport of its own, so that what it needs on the
/// GPU is uploaded once and is still there when the scene comes back on screen. Only the
/// scene on screen and the one about to follow it hold render targets.
pub struct FrameRenderer {
    stock: Stock,
    viewports: Vec<Option<EmbeddedViewport>>,
    /// The slot drawn last.
    current: usize,
    rendering: Rendering,
    watch: CutWatch,
    /// The full-size picture, when the scene renders smaller and is stretched to it.
    output: Option<OffscreenTarget>,
    /// The size the last frame was asked for.
    size: (u32, u32),
    /// The next live frame does not follow the last one drawn.
    broken: bool,
}

impl FrameRenderer {
    /// A renderer drawing with `rendering`.
    pub fn new(rendering: Rendering) -> BuildResult<Self> {
        Ok(Self {
            stock: Stock::load()?,
            viewports: Vec::new(),
            current: 0,
            rendering,
            watch: CutWatch::default(),
            output: None,
            size: (1, 1),
            broken: false,
        })
    }

    fn viewport(&mut self, device: &wgpu::Device, slot: usize) -> &mut EmbeddedViewport {
        if self.viewports.len() <= slot {
            self.viewports.resize_with(slot + 1, || None);
        }
        let formats = TargetFormats {
            samples: self.rendering.samples(),
            ..TargetFormats::default()
        };
        let stock = &self.stock;
        self.viewports[slot]
            .get_or_insert_with(|| stock.viewport(device, formats, Some(crate::look::base())))
    }

    /// Whether the last frame rendered below its size and must be stretched to it.
    fn stretched(&self) -> bool {
        let post = self
            .viewports
            .get(self.current)
            .and_then(Option::as_ref)
            .and_then(EmbeddedViewport::post_processing);
        self.rendering.render_scale() < 1.0 && !post.is_some_and(|p| p.taa.upscales())
    }

    /// Readies `view`'s viewport for a frame at `size` drawn as `draw`: post-processing,
    /// scale, and its TAA history dropped on a cut or for a fresh picture. Returns the size to
    /// encode at.
    fn prepare(
        &mut self,
        device: &wgpu::Device,
        view: &FrameView<'_>,
        size: (u32, u32),
        draw: Draw,
    ) -> (u32, u32) {
        // Targets are kept for this scene and the next one only.
        for (slot, viewport) in self.viewports.iter_mut().enumerate() {
            if let Some(viewport) = viewport
                && slot != view.slot
                && Some(slot) != view.next
                && viewport.has_targets()
            {
                viewport.release_targets();
            }
        }
        let cut = match draw {
            Draw::Aside => true,
            Draw::Live | Draw::Fresh => {
                let cut = self.watch.cut(view.slot, view.cut) || self.broken;
                self.broken = false;
                cut || draw == Draw::Fresh
            }
        };
        let post = self.rendering.post(view.post);
        let scale = self.rendering.render_scale();
        self.current = view.slot;
        self.size = size;
        let viewport = self.viewport(device, view.slot);
        viewport.set_post_processing(Some(post));
        if cut {
            viewport.reset_taa_history();
        }
        if post.taa.upscales() && scale < 1.0 {
            // TAA rebuilds the full size from the smaller frames.
            viewport.set_render_scale(scale);
            size
        } else {
            viewport.set_render_scale(1.0);
            scaled(size, scale)
        }
    }

    /// The next live frame does not follow the last one drawn (frames were skipped): it
    /// starts TAA over, as a cut does.
    pub fn break_sequence(&mut self) {
        self.broken = true;
    }

    /// Draws `view` at `size` as `draw` says and submits it.
    pub fn draw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        view: &FrameView<'_>,
        size: (u32, u32),
        draw: Draw,
    ) {
        let encode_size = self.prepare(device, view, size, draw);
        let settle = draw != Draw::Live;
        let viewport = self.viewport(device, view.slot);
        let mut frames = 0;
        while settle && viewport.taa_settling() && frames < relic::render::MAX_TAA_SETTLE_FRAMES {
            Self::submit(device, queue, viewport, view, encode_size);
            frames += 1;
        }
        Self::submit(device, queue, viewport, view, encode_size);
    }

    fn submit(
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        viewport: &mut EmbeddedViewport,
        view: &FrameView<'_>,
        size: (u32, u32),
    ) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("slidepark-frame"),
        });
        viewport.encode_frame(
            device,
            queue,
            &mut encoder,
            view.scene,
            &view.camera,
            size.0,
            size.1,
            relic::render::DEFAULT_COLOR_FORMAT,
        );
        queue.submit([encoder.finish()]);
    }

    /// Draws `view` once at a small size and throws the picture away, so that everything it
    /// shows is on the GPU and its pipelines are compiled before it is first needed. Call at
    /// load time for a few points of view in every scene.
    #[allow(
        dead_code,
        reason = "the Rune window does not warm scenes yet: it draws through the bridge's single viewport"
    )]
    pub fn warm(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, view: &FrameView<'_>) {
        self.draw(device, queue, view, (160, 90), Draw::Aside);
        if let Some(viewport) = self.viewports.get_mut(view.slot).and_then(Option::as_mut) {
            viewport.release_targets();
        }
    }

    /// The last drawn frame at the size it was asked for, as sRGB RGBA8 rows, top first. A
    /// frame rendered smaller is stretched as the window stretches it.
    pub fn read_rgba(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> BuildResult<Vec<u8>> {
        let format = relic::render::DEFAULT_COLOR_FORMAT;
        let stretched = self.stretched();
        let (w, h) = self.size;
        let viewport = self
            .viewports
            .get_mut(self.current)
            .and_then(Option::as_mut)
            .filter(|v| v.target().is_some())
            .ok_or("no frame has been rendered yet")?;
        if !stretched {
            let target = viewport.target().ok_or("no frame has been rendered yet")?;
            return Ok(target.read_rgba(device, queue)?);
        }
        viewport.prepare_blit(device, format);
        let output = match &mut self.output {
            Some(output) => {
                output.ensure_color_only(device, w, h, format);
                output
            }
            None => self
                .output
                .insert(OffscreenTarget::new_color_only(device, w, h, format)),
        };
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("slidepark-stretch"),
        });
        {
            let mut pass = output.begin(&mut encoder, wgpu::Color::BLACK);
            let (fw, fh) = (w as f32, h as f32);
            viewport.blit(
                queue,
                &mut pass,
                [0.0, 0.0, fw, fh],
                [fw, fh],
                format,
                false,
            );
        }
        queue.submit([encoder.finish()]);
        Ok(output.read_rgba(device, queue)?)
    }

    /// Statistics of the last frame.
    pub fn stats(&self) -> RenderStats {
        self.viewports
            .get(self.current)
            .and_then(Option::as_ref)
            .map(EmbeddedViewport::stats)
            .unwrap_or_default()
    }
}

/// A windowless GPU device and renderer that turns frames into images.
pub struct Headless {
    gpu: GpuContext,
    renderer: FrameRenderer,
    width: u32,
    height: u32,
}

impl Headless {
    /// Creates the device, drawing with `rendering`. Fails when the machine has no usable GPU.
    pub fn new(width: u32, height: u32, rendering: Rendering) -> BuildResult<Self> {
        let gpu = GpuContext::headless_with(
            GpuContextOptions::default()
                .with_hdr_compact(true)
                .with_shader_f16(true)
                .with_subgroups(true)
                .with_gpu_timings(true),
        )?;
        Ok(Self {
            gpu,
            renderer: FrameRenderer::new(rendering)?,
            width: width.max(1),
            height: height.max(1),
        })
    }

    /// Width of the images in pixels.
    pub fn width(&self) -> u32 {
        self.width
    }

    /// Height of the images in pixels.
    pub fn height(&self) -> u32 {
        self.height
    }

    /// Width over height of the images.
    pub fn aspect(&self) -> f32 {
        self.width as f32 / self.height as f32
    }

    /// Renders `view` as a fresh, settled frame and returns it as sRGB RGBA8: the same view
    /// always gives the same picture, whatever was drawn before.
    pub fn capture(&mut self, view: &FrameView<'_>) -> BuildResult<Vec<u8>> {
        self.capture_as(view, Draw::Fresh)
    }

    /// Renders `view` drawn as `draw` and returns it as sRGB RGBA8.
    pub fn capture_as(&mut self, view: &FrameView<'_>, draw: Draw) -> BuildResult<Vec<u8>> {
        let size = (self.width, self.height);
        let gpu = &self.gpu;
        self.renderer
            .draw(&gpu.device, &gpu.queue, view, size, draw);
        self.renderer.read_rgba(&gpu.device, &gpu.queue)
    }

    /// The next frame captured live does not follow the last one (frames were skipped).
    pub fn break_sequence(&mut self) {
        self.renderer.break_sequence();
    }

    /// Renders `view` as the next frame of a sequence, without reading it back: for
    /// measuring, with [`Self::finish`].
    pub fn draw_live(&mut self, view: &FrameView<'_>) {
        let size = (self.width, self.height);
        let gpu = &self.gpu;
        self.renderer
            .draw(&gpu.device, &gpu.queue, view, size, Draw::Live);
    }

    /// Brings everything of `scene` onto the GPU, the hidden things too, and keeps it there: what the window does before
    /// play and while the goggles hide a year.
    pub fn warm(&mut self, slot: usize, scene: &Scene) {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let rendering = self.renderer.rendering;
        let viewport = self.renderer.viewport(device, slot);
        let _ = viewport.warm_scene(device, queue, scene, WarmBudget::unlimited());
        for cfg in crate::look::warm_post_configs() {
            let post = rendering.post(cfg);
            let _ = viewport.warm_post_processing(device, &post, usize::MAX);
        }
    }

    /// Touches `scene`'s resident GPU resources under the window's bounded per-frame budget so
    /// hidden goggles years stay resident without stalling a frame.
    pub fn keep_warm(&mut self, slot: usize, scene: &Scene) {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        let viewport = self.renderer.viewport(device, slot);
        let _ = viewport.warm_scene(device, queue, scene, WarmBudget::default());
    }

    /// Waits until the GPU has finished every frame submitted.
    pub fn finish(&self) {
        let _ = self.gpu.device.poll(wgpu::PollType::wait_indefinitely());
    }

    /// Renders `view` as a fresh, settled frame and writes it to `path` as a PNG.
    pub fn capture_to(&mut self, view: &FrameView<'_>, path: &Path) -> BuildResult<()> {
        let rgba = self.capture(view)?;
        write_png(path, self.width, self.height, &rgba)
    }

    /// Statistics of the last captured frame.
    pub fn stats(&self) -> RenderStats {
        self.renderer.stats()
    }
}

/// Writes tightly packed RGBA8 rows as a PNG, creating the directory if needed.
pub fn write_png(path: &Path, width: u32, height: u32, rgba: &[u8]) -> BuildResult<()> {
    if let Some(dir) = path.parent().filter(|d| !d.as_os_str().is_empty()) {
        std::fs::create_dir_all(dir)
            .map_err(|e| format!("cannot create {}: {e}", dir.display()))?;
    }
    let file =
        std::fs::File::create(path).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    encoder.write_header()?.write_image_data(rgba)?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::BakeQuality;
    use crate::game::Game;
    use crate::input::Input;
    use crate::quality::{QualityPreset, TemporalAa};
    use crate::world::{LoadOptions, World};

    #[test]
    fn a_new_scene_or_a_jump_is_a_cut_and_the_next_frame_is_not() {
        let mut watch = CutWatch::default();
        // The first frame has no history to drop.
        assert!(!watch.cut(0, 0));
        assert!(!watch.cut(0, 0));
        // Another scene on screen (a change of scene inside a slide) ...
        assert!(watch.cut(1, 0));
        assert!(!watch.cut(1, 0));
        // ... or the game's own count of jumps moving on.
        assert!(watch.cut(1, 1));
        assert!(!watch.cut(1, 1));
        assert!(watch.cut(0, 1));
    }

    #[test]
    fn frames_scale_by_side_and_never_vanish() {
        assert_eq!(scaled((1600, 900), 0.5), (800, 450));
        assert_eq!(scaled((1600, 900), 0.67), (1072, 603));
        assert_eq!(scaled((3, 1), 0.1), (1, 1));
    }

    fn world() -> World {
        World::load(&LoadOptions {
            quality: BakeQuality::Off,
            cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
            only_zone: Some(0),
            only_link: None,
            ..LoadOptions::default()
        })
        .expect("the observatory builds")
    }

    /// A jump of the point of view inside a scene moves the cut count on, so the renderer
    /// drops TAA's history; walking does not.
    #[test]
    fn restarts_count_as_cuts_and_walking_does_not() {
        let mut game = Game::start_in_zone(world(), 0).expect("starts");
        let cut = |game: &Game| game.view(16.0 / 9.0).expect("a view").cut;
        let walk = Input {
            forward: 1.0,
            ..Input::default()
        };
        for _ in 0..30 {
            game.step(1.0 / 60.0, &walk);
        }
        assert_eq!(cut(&game), 0);
        game.step(
            1.0 / 60.0,
            &Input {
                restart: true,
                ..Input::default()
            },
        );
        assert_eq!(cut(&game), 1);
    }

    /// A cut leaves nothing of the frames before it: after a long look at the observatory,
    /// another scene from the same eye (as a change of scene inside a slide shows it) is the
    /// same as that scene drawn with no history at all. Needs a GPU; skipped without one.
    #[test]
    fn nothing_of_the_old_scene_survives_a_cut() {
        let rendering = Rendering::of(QualityPreset::High, TemporalAa::Native);
        let Ok(mut headless) = Headless::new(160, 90, rendering) else {
            eprintln!("no GPU: TAA is not checked");
            return;
        };
        let mut game = Game::start_in_zone(world(), 0).expect("starts");
        game.prepare_frame();
        let zone = &game.world.zone(0).expect("loaded").zone;
        let empty = Scene::new();
        let camera = crate::game::shot_camera(&zone.shots[0], headless.aspect());
        let view = |scene, cut| FrameView {
            scene,
            camera,
            post: zone.post,
            slot: 0,
            next: None,
            cut,
        };
        let alone = Headless::new(160, 90, rendering)
            .and_then(|mut fresh| fresh.capture_as(&view(&empty, 0), Draw::Live))
            .expect("drawn");
        let mut after = |cut| {
            for _ in 0..40 {
                headless
                    .capture_as(&view(&zone.scene, cut), Draw::Live)
                    .expect("drawn");
            }
            headless
                .capture_as(&view(&empty, cut + 1), Draw::Live)
                .expect("drawn")
        };
        let d = crate::app::seams::difference(&alone, &after(0));
        assert!(d.max <= 2, "the old scene shows through the cut: {d:?}");
    }
}
