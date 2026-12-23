//! Draws a scene of the game once per eye using one shared [`Renderer`].

use relic::prelude::*;
use relic::render::{
    GpuOcclusionStats, ShadowQuality, SpaceWarpMotionTarget, TargetFormats, WarmBudget,
};
use relic_xr::{Renderer, StereoComposer, StereoTarget, XrStereoViews, wgpu};
use slidepark::quality::QualityPreset;
use slidepark::render::FrameView;
pub use slidepark::vr::VrFinish as Finish;
use slidepark::vr::VrShadowQuality;

use crate::layers::EyeLayers;

/// Stereo scene painter backed by a single shared [`Renderer`] across all zones and links.
pub struct Painter {
    finish: Finish,
    prepass: bool,
    clusters: bool,
    occlusion: Option<bool>,
    shadow_quality: ShadowQuality,
    shadow_atlas_size: u32,
    water_scene_capture: bool,
    texture_lod_bias: f32,
    renderer: Option<Renderer>,
    composers: Option<StereoComposer>,
    multiview: Option<EyeLayers>,
    hidden_left: Option<(Vec<[f32; 2]>, Vec<u32>)>,
    hidden_right: Option<(Vec<[f32; 2]>, Vec<u32>)>,
    last_slot: Option<usize>,
    stats: RenderStats,
}

/// Where a frame is drawn.
pub struct Canvas<'a> {
    /// The headset session's device.
    pub device: &'a wgpu::Device,
    /// Its queue.
    pub queue: &'a wgpu::Queue,
    /// The frame's encoder.
    pub encoder: &'a mut wgpu::CommandEncoder,
    /// The two eyes' images.
    pub eyes: StereoTarget<'a>,
}

impl Painter {
    /// A painter finishing its pictures as `finish` says.
    pub fn new(finish: Finish) -> Self {
        Self {
            finish,
            prepass: true,
            clusters: true,
            occlusion: None,
            shadow_quality: ShadowQuality::High,
            shadow_atlas_size: 4096,
            water_scene_capture: true,
            texture_lod_bias: 0.0,
            renderer: None,
            composers: None,
            multiview: None,
            hidden_left: None,
            hidden_right: None,
            last_slot: None,
            stats: RenderStats::default(),
        }
    }

    /// Whether depth is drawn before the colours (it is unless told otherwise).
    #[must_use]
    pub fn with_prepass(mut self, prepass: bool) -> Self {
        self.prepass = prepass;
        self
    }

    /// Whether the lamps are sorted into parts of the picture, so that each part is lit by its own
    /// only (they are unless told otherwise). The picture is the same either way.
    #[must_use]
    pub fn with_clusters(mut self, clusters: bool) -> Self {
        self.clusters = clusters;
        self
    }

    /// Whether the GPU leaves out what cannot be seen. `None`: as the engine does by itself, which
    /// without depth drawn first is only what lies beside the picture, and only of meshes with many
    /// instances. `true`: also what lies behind something else, for which depth is drawn first and
    /// read again (not possible in foveated pictures). `false`: the CPU does it all, as before.
    #[must_use]
    pub fn with_occlusion(mut self, occlusion: Option<bool>) -> Self {
        self.occlusion = occlusion;
        self
    }

    /// Shadow-map PCF filtering tier applied to every scene renderer.
    #[must_use]
    pub fn with_shadow_quality(mut self, quality: VrShadowQuality) -> Self {
        self.shadow_quality = match quality {
            VrShadowQuality::Low => ShadowQuality::Low,
            VrShadowQuality::Medium => ShadowQuality::Medium,
            VrShadowQuality::High => ShadowQuality::High,
        };
        self
    }

    /// Shadow atlas dimension in texels (`1024`, `2048`, or `4096`).
    #[must_use]
    pub fn with_shadow_atlas_size(mut self, size: u32) -> Self {
        self.shadow_atlas_size = size;
        self
    }

    /// Whether `Water` surfaces capture the opaque scene and depth (`false` keeps single-pass).
    #[must_use]
    pub fn with_water_scene_capture(mut self, enabled: bool) -> Self {
        self.water_scene_capture = enabled;
        self
    }

    /// Mipmap LOD bias applied to all scene renderers (`-0.5` sharpens ASTC textures at 0 ms cost).
    #[must_use]
    pub fn with_texture_lod_bias(mut self, bias: f32) -> Self {
        self.texture_lod_bias = bias;
        self
    }

    /// Updates the cached `XR_KHR_visibility_mask` hidden-area meshes on the active renderer.
    pub fn set_hidden_area_masks(
        &mut self,
        left: Option<(&[[f32; 2]], &[u32])>,
        right: Option<(&[[f32; 2]], &[u32])>,
    ) {
        self.hidden_left = left.map(|(v, i)| (v.to_vec(), i.to_vec()));
        self.hidden_right = right.map(|(v, i)| (v.to_vec(), i.to_vec()));
        if let Some(renderer) = &mut self.renderer {
            renderer.set_hidden_area_masks(left, right);
        }
    }

    /// Dynamically updates shadow filtering, shadow atlas resolution, and texture LOD bias on the
    /// active renderer (for live VR Settings Menu preset switches).
    pub fn update_quality(
        &mut self,
        shadow_quality: VrShadowQuality,
        shadow_atlas_size: u32,
        texture_lod_bias: f32,
    ) {
        let sq = match shadow_quality {
            VrShadowQuality::Low => ShadowQuality::Low,
            VrShadowQuality::Medium => ShadowQuality::Medium,
            VrShadowQuality::High => ShadowQuality::High,
        };
        self.shadow_quality = sq;
        self.shadow_atlas_size = shadow_atlas_size;
        self.texture_lod_bias = texture_lod_bias;
        if let Some(renderer) = &mut self.renderer {
            renderer.set_shadow_quality(sq);
            renderer.set_shadow_atlas_size(shadow_atlas_size);
            renderer.set_texture_lod_bias(texture_lod_bias);
        }
    }

    /// Pre-uploads textures, geometry batches, and render pipelines for `view` on the shared
    /// renderer while loading so the first gameplay frame avoids lazy upload/compile spikes.
    pub fn warm_scene(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        formats: TargetFormats,
        view: &FrameView<'_>,
        multiview: bool,
    ) {
        let _ = self.warm_scene_raw(
            device,
            queue,
            formats,
            view.scene,
            view.post.exposure,
            multiview,
            WarmBudget::unlimited(),
        );
    }

    /// Staged GPU pre-warming / keepalive touch for a background-streamed `scene`. Returns `true`
    /// once all textures, geometry batches, and pipelines for `scene` are resident on the GPU.
    #[expect(
        clippy::too_many_arguments,
        reason = "device + queue + formats + scene + exposure + multiview + budget"
    )]
    pub fn warm_scene_raw(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        formats: TargetFormats,
        scene: &Scene,
        exposure: f32,
        multiview: bool,
        budget: WarmBudget,
    ) -> bool {
        let direct = matches!(self.finish, Finish::Direct);
        let renderer = self.ensure_renderer(device, formats);
        if direct {
            renderer.set_direct_exposure(exposure);
            if multiview
                && renderer.can_encode_stereo_multiview_with_samples(device, scene, formats.samples)
            {
                renderer.configure_stereo_multiview(device, formats);
            }
        }
        renderer.warm_scene(device, queue, scene, budget).complete
    }

    /// Keeps `texture` on the GPU until its last handle is dropped, and releases the pixels of this
    /// one. `false`, and nothing is done, while it is not all there.
    pub fn keep_texture(&mut self, texture: &mut Texture2D) -> bool {
        (self.renderer.as_mut()).is_some_and(|renderer| renderer.keep_texture(texture))
    }

    /// Returns `true` when `view` can be drawn in a single `VK_KHR_multiview` pass (Direct
    /// finish and every active pass in `view.scene` supports multiview).
    pub fn can_draw_multiview(
        &mut self,
        device: &wgpu::Device,
        formats: TargetFormats,
        view: &FrameView<'_>,
    ) -> bool {
        if !matches!(self.finish, Finish::Direct) {
            return false;
        }
        let renderer = self.ensure_renderer(device, formats);
        renderer.can_encode_stereo_multiview_with_samples(device, view.scene, formats.samples)
    }

    /// Draws `view`'s scene for both eyes in one `VK_KHR_multiview` pass into a 2-layer `D2Array`
    /// swapchain color view.
    #[expect(
        clippy::too_many_arguments,
        reason = "mirrors Canvas + FrameView + XrStereoViews without an extra wrapper struct"
    )]
    pub fn draw_multiview(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        color_array: &wgpu::TextureView,
        extent: [u32; 2],
        viewport: Option<[u32; 2]>,
        formats: TargetFormats,
        view: &FrameView<'_>,
        eyes: &XrStereoViews,
    ) {
        let slot_changed = self.last_slot.replace(view.slot) != Some(view.slot);
        let _ = self.ensure_renderer(device, formats);
        let read_depth = self.occlusion == Some(true);
        let layers = (self.multiview)
            .get_or_insert_with(|| EyeLayers::new(device, extent, formats, read_depth));
        layers.ensure(device, extent, formats);
        let target = match viewport {
            Some([vw, vh]) => layers.target(color_array).with_viewport(vw, vh),
            None => layers.target(color_array),
        };
        let Some(renderer) = &mut self.renderer else {
            return;
        };
        if slot_changed {
            renderer.reset_space_warp_history();
        }
        renderer.configure_stereo_multiview(device, formats);
        renderer.set_direct_exposure(view.post.exposure);
        renderer.encode_stereo_multiview_into(device, queue, encoder, view.scene, eyes, target);
        self.stats = renderer.stats();
    }

    /// Encodes the quarter-res `XR_FB_space_warp` motion-vector and depth pass using the opaque
    /// draws already extracted by [`Self::draw`] or [`Self::draw_multiview`].
    pub fn draw_space_warp_motion(
        &mut self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
        encoder: &mut wgpu::CommandEncoder,
        eyes: &XrStereoViews,
        target: SpaceWarpMotionTarget<'_>,
    ) {
        if let Some(renderer) = &mut self.renderer {
            renderer.encode_space_warp_motion_into(device, queue, encoder, eyes, target);
        }
    }

    fn ensure_renderer(&mut self, device: &wgpu::Device, formats: TargetFormats) -> &mut Renderer {
        let occlusion = self.occlusion;
        let (prepass, clusters, shadow_quality, shadow_atlas_size, water_scene_capture, lod_bias) = (
            self.prepass || occlusion == Some(true),
            self.clusters,
            self.shadow_quality,
            self.shadow_atlas_size,
            self.water_scene_capture,
            self.texture_lod_bias,
        );
        let hidden_left = self.hidden_left.as_ref();
        let hidden_right = self.hidden_right.as_ref();
        self.renderer.get_or_insert_with(|| {
            let mut renderer = Renderer::new(device, formats);
            renderer.set_depth_prepass(prepass);
            renderer.set_light_culling(clusters);
            if let Some(on) = occlusion {
                let config = renderer.gpu_occlusion_config();
                renderer.set_gpu_occlusion_config(config.with_enabled(on));
            }
            renderer.set_shadow_quality(shadow_quality);
            renderer.set_shadow_atlas_size(shadow_atlas_size);
            renderer.set_water_scene_capture(water_scene_capture);
            renderer.set_texture_lod_bias(lod_bias);
            renderer.set_hidden_area_masks(
                hidden_left.map(|(v, i)| (v.as_slice(), i.as_slice())),
                hidden_right.map(|(v, i)| (v.as_slice(), i.as_slice())),
            );
            renderer
        })
    }

    /// Draws `view`'s scene from `eyes`, in the scene's coordinates.
    pub fn draw(&mut self, canvas: Canvas<'_>, view: &FrameView<'_>, eyes: &XrStereoViews) {
        self.draw_with_viewport(canvas, None, view, eyes);
    }

    /// Draws `view`'s scene from `eyes`, optionally clamped to a dynamic `viewport` sub-extent.
    pub fn draw_with_viewport(
        &mut self,
        canvas: Canvas<'_>,
        viewport: Option<[u32; 2]>,
        view: &FrameView<'_>,
        eyes: &XrStereoViews,
    ) {
        let Canvas {
            device,
            queue,
            encoder,
            eyes: targets,
        } = canvas;
        let formats = targets.formats();
        let finish = self.finish;
        let slot_changed = self.last_slot.replace(view.slot) != Some(view.slot);
        let mut composers = self.composers.take();
        let renderer = self.ensure_renderer(device, formats);
        if slot_changed {
            renderer.reset_space_warp_history();
        }
        match finish {
            Finish::Direct => {
                renderer.set_direct_exposure(view.post.exposure);
                let targets = match viewport {
                    Some([vw, vh]) => targets.with_viewport(vw, vh),
                    None => targets,
                };
                renderer.encode_stereo_into(device, queue, encoder, view.scene, eyes, targets);
            }
            Finish::Graded(preset) => {
                let post = for_headset(view.post, preset);
                let (w, h) = (targets.width(), targets.height());
                let stereo_composers = composers.get_or_insert_with(|| {
                    StereoComposer::with_config(device, w, h, formats.samples, post)
                });
                stereo_composers.set_config(post);
                renderer.encode_stereo_with_stereo_composer(
                    stereo_composers,
                    device,
                    queue,
                    encoder,
                    view.scene,
                    eyes,
                    targets,
                );
            }
        }
        let stats = renderer.stats();
        self.composers = composers;
        self.stats = stats;
    }

    /// What the GPU leaves out by itself, for the log. How many draws it left out only the GPU knows
    /// (see [`Self::read_occlusion`]).
    pub fn occlusion(&self) -> &'static str {
        let Some(renderer) = &self.renderer else {
            return "nothing drawn";
        };
        match renderer.hiz_pyramid() {
            _ if !renderer.gpu_culling() => "off",
            Some(depths) if depths.source_dimensions().is_some() => "what is behind something",
            Some(_) => "instances beside the picture",
            None => "nothing to leave out",
        }
    }

    /// What the GPU left out of the last frame. Waits for the GPU, so not for the headset.
    pub fn read_occlusion(
        &self,
        device: &wgpu::Device,
        queue: &wgpu::Queue,
    ) -> Option<GpuOcclusionStats> {
        let renderer = self.renderer.as_ref()?;
        renderer.read_gpu_occlusion_stats(device, queue).ok()
    }

    /// What the last frame drew, both eyes together.
    pub fn stats(&self) -> RenderStats {
        self.stats
    }
}

/// A scene's post-processing on a headset: as far as `preset` goes, without what belongs to a
/// picture on a screen (grain, vignette) and with edges left to MSAA.
fn for_headset(post: PostProcessConfig, preset: QualityPreset) -> PostProcessConfig {
    let mut post = preset.settings().mask(post);
    post.hdr_compact = true;
    post.film_grain.enabled = false;
    post.vignette.enabled = false;
    post.smaa.enabled = false;
    post.taa.enabled = false;
    post
}
