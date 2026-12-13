//! The one render path shared by the window and the headless captures: the engine's
//! `EmbeddedViewport` (scene pass into HDR, then the `EffectComposer` post chain).

use std::path::Path;

use relic::prelude::*;
use relic::render::{EmbeddedViewport, RenderStats};
use relic::wgpu;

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
    /// targets are made ready ahead of the change.
    pub next: Option<usize>,
}

/// Draws [`FrameView`]s. Every scene is drawn by a viewport of its own, so that what it needs
/// on the GPU is uploaded once (see [`Self::warm`]) and is still there when the scene comes
/// back on screen: a change of scene costs nothing. Only the scene on screen and the one
/// about to follow it hold render targets.
pub struct FrameRenderer {
    viewports: Vec<Option<EmbeddedViewport>>,
    /// The slot drawn last.
    current: usize,
}

impl FrameRenderer {
    /// A renderer on `device` with the default 4x MSAA scene target.
    pub fn new(_device: &wgpu::Device) -> Self {
        Self {
            viewports: Vec::new(),
            current: 0,
        }
    }

    fn viewport(&mut self, device: &wgpu::Device, slot: usize) -> &mut EmbeddedViewport {
        if self.viewports.len() <= slot {
            self.viewports.resize_with(slot + 1, || None);
        }
        self.viewports[slot].get_or_insert_with(|| {
            EmbeddedViewport::with_formats_and_post(
                device,
                TargetFormats::default(),
                Some(crate::look::base()),
            )
        })
    }

    /// Records the frame into `encoder`. The result waits in the viewport's own target until
    /// [`Self::blit`] or [`Self::read_rgba`].
    pub fn encode(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        view: &FrameView<'_>,
        size: (u32, u32),
        destination: wgpu::TextureFormat,
    ) {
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
        if let Some(next) = view.next.filter(|next| *next != view.slot) {
            let viewport = self.viewport(device, next);
            if !viewport.has_targets() {
                viewport.ensure_target(device, size.0, size.1);
                viewport.prepare_blit(device, destination);
            }
        }
        self.current = view.slot;
        let viewport = self.viewport(device, view.slot);
        viewport.set_post_processing(Some(view.post));
        viewport.encode_frame(
            device,
            queue,
            encoder,
            view.scene,
            &view.camera,
            size.0,
            size.1,
            destination,
        );
    }

    /// Draws `view` once at a small size and throws the picture away, so that everything it
    /// shows is on the GPU and its pipelines are compiled before it is first needed. Call at
    /// load time for a few points of view in every scene.
    pub fn warm(&mut self, device: &wgpu::Device, queue: &wgpu::Queue, view: &FrameView<'_>) {
        let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
            label: Some("slidepark-warm"),
        });
        let viewport = self.viewport(device, view.slot);
        viewport.set_post_processing(Some(view.post));
        viewport.encode_frame(
            device,
            queue,
            &mut encoder,
            view.scene,
            &view.camera,
            160,
            90,
            relic::render::DEFAULT_COLOR_FORMAT,
        );
        queue.submit([encoder.finish()]);
        viewport.release_targets();
    }

    /// Draws the last encoded frame over the whole of `pass`.
    pub fn blit(
        &self,
        queue: &wgpu::Queue,
        pass: &mut wgpu::RenderPass<'_>,
        size: (u32, u32),
        destination: wgpu::TextureFormat,
    ) {
        let (w, h) = (size.0 as f32, size.1 as f32);
        let Some(viewport) = self.viewports.get(self.current).and_then(Option::as_ref) else {
            return;
        };
        viewport.blit(
            queue,
            pass,
            [0.0, 0.0, w, h],
            [w, h],
            destination,
            !destination.is_srgb(),
        );
    }

    /// The last encoded and submitted frame as sRGB RGBA8 rows, top first.
    pub fn read_rgba(&self, device: &wgpu::Device, queue: &wgpu::Queue) -> BuildResult<Vec<u8>> {
        let target = self
            .viewports
            .get(self.current)
            .and_then(Option::as_ref)
            .and_then(EmbeddedViewport::target)
            .ok_or("no frame has been rendered yet")?;
        Ok(target.read_rgba(device, queue)?)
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
    /// Creates the device. Fails when the machine has no usable GPU.
    pub fn new(width: u32, height: u32) -> BuildResult<Self> {
        let gpu = GpuContext::headless()?;
        let renderer = FrameRenderer::new(&gpu.device);
        Ok(Self {
            gpu,
            renderer,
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

    /// Renders `view` and returns it as sRGB RGBA8.
    pub fn capture(&mut self, view: &FrameView<'_>) -> BuildResult<Vec<u8>> {
        let mut encoder = self
            .gpu
            .device
            .create_command_encoder(&wgpu::CommandEncoderDescriptor {
                label: Some("slidepark-capture"),
            });
        self.renderer.encode(
            &self.gpu.device,
            &self.gpu.queue,
            &mut encoder,
            view,
            (self.width, self.height),
            relic::render::DEFAULT_COLOR_FORMAT,
        );
        self.gpu.queue.submit([encoder.finish()]);
        self.renderer.read_rgba(&self.gpu.device, &self.gpu.queue)
    }

    /// Renders `view` and writes it to `path` as a PNG.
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
