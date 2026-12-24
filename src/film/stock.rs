//! What puts the film's code into the engine's renderers.

use relic::prelude::*;
use relic::render::EmbeddedViewport;
use relic::wgpu;
use relic_rune::{RelicCompositor, RelicConfig};

use crate::zone::BuildResult;

/// The film's code, checked. **Everything that draws the park is made by one**: a renderer without
/// it draws a scene of 1936 in its own colours and says nothing. The code goes in before anything is
/// warmed, since putting it in later builds every shader again.
#[derive(Clone, Debug)]
pub struct Stock {
    hook: ColorHook,
}

impl Stock {
    /// Fails with the engine's message when it refuses the code.
    pub fn load() -> BuildResult<Self> {
        let hook = ColorHook::new(include_str!("film.wgsl"))
            .map_err(|e| format!("the shader of the film (src/film/film.wgsl): {e}"))?;
        Ok(Self { hook })
    }

    /// A renderer that shows the film.
    pub fn renderer(&self, device: &wgpu::Device, formats: TargetFormats) -> Renderer {
        let mut renderer = Renderer::new(device, formats);
        renderer.set_color_hook(Some(self.hook.clone()));
        renderer
    }

    /// A viewport that shows the film, finishing its pictures with `post`.
    pub fn viewport(
        &self,
        device: &wgpu::Device,
        formats: TargetFormats,
        post: Option<PostProcessConfig>,
    ) -> EmbeddedViewport {
        let mut viewport = EmbeddedViewport::with_formats_and_post(device, formats, post);
        viewport
            .renderer_mut()
            .set_color_hook(Some(self.hook.clone()));
        viewport
    }

    /// The bridge to Rune, all of whose viewports show the film: also those it makes anew when the
    /// number of samples changes or the browser has taken the device away.
    pub fn compositor<S: 'static>(&self, config: RelicConfig<S>) -> RelicCompositor<S> {
        let mut relic = RelicCompositor::with_config(config);
        relic.pool_mut().set_color_hook(Some(self.hook.clone()));
        relic
    }
}
