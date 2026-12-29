//! Both eyes drawn in one pass, as on the headset, read back for the examples' pictures.

use relic::render::{
    GpuContext, GpuContextOptions, TargetFormats, supports_multiview_samples, wgpu,
};
use relic_xr::XrStereoViews;
use slidepark::render::FrameView;
use slidepark::zone::BuildResult;
use slidepark_quest::draw::Painter;

/// A picture of two layers, one for each eye, drawn in one pass.
pub struct OnePass {
    /// What it is drawn with.
    pub gpu: GpuContext,
    color: wgpu::Texture,
    /// Pixels of one eye, across and down.
    pub extent: [u32; 2],
    /// What it is made of.
    pub formats: TargetFormats,
}

impl OnePass {
    /// `None` if this computer cannot draw to two layers at once.
    pub fn new([w, h]: [u32; 2], samples: u32) -> BuildResult<Option<Self>> {
        let options = GpuContextOptions::new()
            .with_multiview(true)
            .with_texture_compression(true);
        Self::on(GpuContext::headless_with(options)?, [w, h], samples)
    }

    /// The same on `gpu`.
    pub fn on(gpu: GpuContext, [w, h]: [u32; 2], samples: u32) -> BuildResult<Option<Self>> {
        if !supports_multiview_samples(&gpu.device, samples) {
            return Ok(None);
        }
        let formats = TargetFormats {
            samples,
            ..TargetFormats::default()
        };
        let color = gpu.device.create_texture(&wgpu::TextureDescriptor {
            label: Some("stereo-both-eyes"),
            size: wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 2,
            },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: formats.color,
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
            view_formats: &[],
        });
        Ok(Some(Self {
            gpu,
            color,
            extent: [w, h],
            formats,
        }))
    }

    /// The left and the right eye, or `None` if something in the scene needs two passes.
    pub fn draw(
        &self,
        painter: &mut Painter,
        view: &FrameView<'_>,
        eyes: &XrStereoViews,
    ) -> BuildResult<Option<(Vec<u8>, Vec<u8>)>> {
        let (device, queue) = (&self.gpu.device, &self.gpu.queue);
        if !painter.can_draw_multiview(device, self.formats, view) {
            return Ok(None);
        }
        let layers = self.color.create_view(&wgpu::TextureViewDescriptor {
            dimension: Some(wgpu::TextureViewDimension::D2Array),
            array_layer_count: Some(2),
            ..Default::default()
        });
        let mut encoder = device.create_command_encoder(&Default::default());
        painter.draw_multiview(
            device,
            queue,
            &mut encoder,
            (&layers).into(),
            self.extent,
            None,
            self.formats,
            view,
            eyes,
        );
        let [w, h] = self.extent;
        // Rows are copied at multiples of 256 bytes.
        let row = (w * 4).next_multiple_of(256);
        let layer = u64::from(row * h);
        let copy = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("stereo-readback"),
            size: layer * 2,
            usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
            mapped_at_creation: false,
        });
        encoder.copy_texture_to_buffer(
            self.color.as_image_copy(),
            wgpu::TexelCopyBufferInfo {
                buffer: &copy,
                layout: wgpu::TexelCopyBufferLayout {
                    offset: 0,
                    bytes_per_row: Some(row),
                    rows_per_image: Some(h),
                },
            },
            wgpu::Extent3d {
                width: w,
                height: h,
                depth_or_array_layers: 2,
            },
        );
        queue.submit([encoder.finish()]);
        let slice = copy.slice(..);
        let (tell, told) = std::sync::mpsc::channel();
        slice.map_async(wgpu::MapMode::Read, move |result| {
            let _ = tell.send(result);
        });
        device.poll(wgpu::PollType::wait_indefinitely())?;
        told.recv()??;
        let bytes = slice.get_mapped_range()?;
        let eye = |half: &[u8]| -> Vec<u8> {
            (half.chunks(row as usize))
                .flat_map(|line| &line[..w as usize * 4])
                .copied()
                .collect()
        };
        let (left, right) = bytes.split_at(layer as usize);
        Ok(Some((eye(left), eye(right))))
    }
}
