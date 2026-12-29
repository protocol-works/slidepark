//! What both eyes are drawn into besides the headset's own picture: colour with several samples a
//! pixel, and depth, each with one layer for an eye.
//!
//! The engine has the same as `StereoMultiviewAttachments`, but wants to read the depth afterwards.
//! A picture that is only drawn into, never read, need not leave the tile memory of the headset's
//! GPU, which spares the main memory all that traffic. Foveated drawing wants all of its pictures
//! to be coarser towards the edges like the headset's own, which `create_stereo_attachment` sees
//! to.

use relic::render::{MultiviewColor, MultiviewTarget, TargetFormats, normalize_multiview_samples};
use relic_xr::wgpu;

/// The layers for a picture of one size.
#[derive(Debug)]
pub struct EyeLayers {
    extent: [u32; 2],
    formats: TargetFormats,
    read_depth: bool,
    colour: Option<wgpu::TextureView>,
    depth: wgpu::TextureView,
}

impl EyeLayers {
    /// Layers of `extent` pixels an eye, with as many samples as `device` can do of those asked for.
    /// With `read_depth` the depth can be read afterwards, which costs what is told above.
    pub fn new(
        device: &wgpu::Device,
        extent: [u32; 2],
        formats: TargetFormats,
        read_depth: bool,
    ) -> Self {
        let (extent, formats) = possible(device, extent, formats);
        let drawn = wgpu::TextureUsages::RENDER_ATTACHMENT;
        let kept_in_tiles = drawn | wgpu::TextureUsages::TRANSIENT_ATTACHMENT;
        let layers = |label, format, usage| {
            let desc = wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d {
                    width: extent[0],
                    height: extent[1],
                    depth_or_array_layers: 2,
                },
                mip_level_count: 1,
                sample_count: formats.samples,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage,
                view_formats: &[],
            };
            let texture = formats.create_stereo_attachment(device, &desc);
            texture.create_view(&wgpu::TextureViewDescriptor {
                dimension: Some(wgpu::TextureViewDimension::D2Array),
                array_layer_count: Some(2),
                ..Default::default()
            })
        };
        Self {
            extent,
            formats,
            read_depth,
            colour: (formats.samples > 1)
                .then(|| layers("quest-eyes-colour", formats.color, kept_in_tiles)),
            depth: match read_depth {
                true => layers(
                    "quest-eyes-depth",
                    formats.depth,
                    drawn | wgpu::TextureUsages::TEXTURE_BINDING,
                ),
                false => layers("quest-eyes-depth", formats.depth, drawn),
            },
        }
    }

    /// Makes them again if they are of another size or kind.
    pub fn ensure(&mut self, device: &wgpu::Device, extent: [u32; 2], formats: TargetFormats) {
        if (self.extent, self.formats) != possible(device, extent, formats) {
            *self = Self::new(device, extent, formats, self.read_depth);
        }
    }

    /// These layers together with `picture`, the headset's own of two layers.
    pub fn target<'a>(&'a self, picture: MultiviewColor<'a>) -> MultiviewTarget<'a> {
        MultiviewTarget {
            color_view: picture.view,
            foveation: picture.foveation,
            msaa_view: self.colour.as_ref(),
            depth_view: &self.depth,
            width: self.extent[0],
            height: self.extent[1],
            formats: self.formats,
            viewport: None,
        }
    }
}

/// `extent` and `formats` as `device` can do them.
fn possible(
    device: &wgpu::Device,
    [w, h]: [u32; 2],
    formats: TargetFormats,
) -> ([u32; 2], TargetFormats) {
    let samples = normalize_multiview_samples(device, formats.samples);
    ([w.max(1), h.max(1)], TargetFormats { samples, ..formats })
}

#[cfg(test)]
mod tests {
    use super::*;
    use relic::render::{GpuContext, GpuContextOptions, supports_multiview};

    #[test]
    fn the_depth_is_only_ever_drawn_into() {
        let options = GpuContextOptions::new().with_multiview(true);
        let gpu = GpuContext::headless_with(options).expect("a GPU");
        if !supports_multiview(&gpu.device) {
            return;
        }
        let formats = |samples| TargetFormats {
            samples,
            ..TargetFormats::default()
        };
        let mut layers = EyeLayers::new(&gpu.device, [64, 32], formats(4), false);
        for (extent, samples) in [([64, 32], 4), ([48, 32], 4), ([48, 32], 1)] {
            layers.ensure(&gpu.device, extent, formats(samples));
            let depth = layers.depth.texture();
            assert_eq!(depth.usage(), wgpu::TextureUsages::RENDER_ATTACHMENT);
            assert_eq!([depth.width(), depth.height()], extent);
            assert_eq!(depth.depth_or_array_layers(), 2);
            assert_eq!(depth.sample_count(), layers.formats.samples);
            assert_eq!(layers.colour.is_some(), layers.formats.samples > 1);
        }
    }
}
