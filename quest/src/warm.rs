//! Puts scenes on the GPU ahead of their first frame, so that no arrival is a frozen picture.

use relic::prelude::Scene;
use relic::render::{TargetFormats, WarmBudget};
use relic_xr::wgpu;
use slidepark::game::{Game, Stage};
use slidepark::streaming::ZoneStreamer;
use slidepark::world::Part;

use crate::draw::Painter;

/// What warming a resident scene may upload or compile in one frame of play, for newly streamed
/// scenes and keepalive pings alike: little enough that no frame hitches on Adreno pipeline
/// creation or ASTC uploads. What is resident already is stamped for free.
const PLAY_WARM_BUDGET: WarmBudget = WarmBudget::new()
    .with_max_textures(2)
    .with_max_meshes(4)
    .with_max_pipelines(1);

/// How often the scene on screen lets go of the pixels that are on the GPU.
const RELEASE_FRAMES: u64 = 240;

/// What scenes are warmed with: the GPU, and how they will be drawn.
#[derive(Clone, Copy)]
pub struct Warming<'a> {
    /// The headset session's device.
    pub device: &'a wgpu::Device,
    /// Its queue.
    pub queue: &'a wgpu::Queue,
    /// What the frames are drawn into.
    pub formats: TargetFormats,
    /// Whether both eyes are drawn in one pass.
    pub multiview: bool,
}

impl Warming<'_> {
    /// Warms every resident scene at once, while the player still looks at the loading screen.
    pub fn all(
        self,
        painter: &mut Painter,
        game: &mut Game,
        streamer: Option<&mut ZoneStreamer>,
        frame_index: u64,
    ) {
        game.prepare_frame();
        if let Some(view) = game.view(1.0) {
            let (scene, exposure) = (view.scene, view.post.exposure);
            let once = std::iter::once(scene);
            self.scenes(painter, once, exposure, WarmBudget::unlimited());
        }
        let Some(streamer) = streamer else {
            return;
        };
        let zones = (game.world.zones.iter().enumerate())
            .filter(|(_, zone)| zone.is_some())
            .map(|(at, _)| Part::Zone(at));
        let links = (game.world.links.iter().enumerate())
            .filter(|(_, link)| link.is_some())
            .map(|(at, _)| Part::Link(at));
        let parts: Vec<Part> = zones.chain(links).collect();
        for part in parts {
            if self.part(painter, game, part, WarmBudget::unlimited()) {
                streamer.mark_gpu_warmed(part, frame_index);
                streamer.release_pixels(game, part, |texture| painter.keep_texture(texture));
            }
        }
    }

    /// Warms, a little in each frame, what the player will see next, and the light of the other year in
    /// the room they are in: the renderer drops what it has not drawn for a while.
    pub fn a_little(
        self,
        painter: &mut Painter,
        game: &mut Game,
        streamer: &mut ZoneStreamer,
        frame_index: u64,
    ) {
        if let Stage::Zone(z) = game.stage()
            && let Some(zone) = game.world.zone(z)
            && let Some(light) = &zone.film_light
        {
            let exposure = zone.zone.post.exposure;
            self.scenes(painter, light.hidden(), exposure, PLAY_WARM_BUDGET);
        }
        if let Some((part, _)) = streamer.next_gpu_warm_part(frame_index, game.stage())
            && self.part(painter, game, part, PLAY_WARM_BUDGET)
        {
            streamer.mark_gpu_warmed(part, frame_index);
            streamer.release_pixels(game, part, |texture| painter.keep_texture(texture));
        }
        // The part on screen is not warmed ahead: what it has on the GPU by now is enough.
        if frame_index.is_multiple_of(RELEASE_FRAMES) {
            let part = match game.stage() {
                Stage::Zone(zone) => Part::Zone(zone),
                Stage::Link(link) => Part::Link(link),
            };
            streamer.release_pixels(game, part, |texture| painter.keep_texture(texture));
        }
    }

    /// Warms all that `part` of `game` can show. Whether it is all there.
    fn part(self, painter: &mut Painter, game: &Game, part: Part, budget: WarmBudget) -> bool {
        match part {
            Part::Zone(z) => game.world.zone(z).is_some_and(|zone| {
                let exposure = zone.zone.post.exposure;
                self.scenes(painter, zone.scenes(), exposure, budget)
            }),
            // Its scene may be lent to an opening of the room.
            Part::Link(l) => {
                (game.world.link(l).zip(game.scene(Stage::Link(l)))).is_some_and(|(link, scene)| {
                    let exposure = link.link.post.exposure;
                    self.scenes(painter, std::iter::once(scene), exposure, budget)
                })
            }
        }
    }

    fn scenes<'s>(
        self,
        painter: &mut Painter,
        scenes: impl Iterator<Item = &'s Scene>,
        exposure: f32,
        budget: WarmBudget,
    ) -> bool {
        let mut complete = true;
        for scene in scenes {
            complete &= painter.warm_scene(self, scene, exposure, budget).complete;
        }
        complete
    }
}
