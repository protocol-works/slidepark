//! Draws what the headset app draws, without a headset: the scripted playthrough of one zone
//! or ride, with both eyes side by side in a PNG at each of its screenshots. With the `direct` finish both eyes are drawn in one
//! pass, as on the headset, if this computer can: then the draws and triangles are the headset's.
//!
//! usage: cargo run --release --example stereo -- ASSETS_DIR OUT_DIR PLACE [FINISH] [PRESET] [FILM] [then] [list] [whole]
//!   [ride=LINK]
//!   ASSETS_DIR is the folder `quest/run.sh` packs (`out/quest/assets`); PLACE is a zone or a link
//!   by name (`pier`, `film-house-pier`); FINISH is `direct`,
//!   `low`, `balanced` or `high`; PRESET is `raw`, `performance`, `balanced`, `fidelity` or
//!   `crisp`; FILM is what the app's `film` setting takes (see [`FilmTrial`]), or `-` for the film as
//!   it is; `then` starts with the goggles on, as the rides of the third lap are ridden;
//!   `list` tells for each picture what its triangles are spent on; `ride` loads a room together with
//!   that ride and the room at its other end, whose tubes are joined; `whole` leaves the rooms of the
//!   third lap all their triangles, to compare with.

use std::path::Path;

use relic::prelude::Vec3;
use relic::render::{
    GpuContext, GpuContextOptions, TargetFormats,
    supports_multiview_samples, wgpu,
};
use relic_xr::{HeadlessXrBackend, XrBackend, XrConfig, XrReferenceSpace, XrStereoViews};
use slidepark::app::playthrough::{Playthrough, Route};
use slidepark::assets::shrink::MOBILE_TEXELS;
use slidepark::bake::BakeQuality;
use slidepark::files::Bytes;
use slidepark::game::Stage;
use slidepark::quality::QualityPreset;
use slidepark::render::{FrameView, write_png};
use slidepark::vr::lamps::Dimmer;
use slidepark::vr::{VrFinish, VrPreset};
use slidepark::world::{LoadOptions, World, link_index, zone_index};
use slidepark::zone::BuildResult;
use slidepark_quest::draw::{Canvas, Finish, Painter};
use slidepark_quest::pack;
use slidepark_quest::rig::{Head, Rig};
use slidepark_quest::trial::FilmTrial;
use slidepark_quest::weigh;

fn main() -> BuildResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [assets, out, place, rest @ ..] = args.as_slice() else {
        return Err(
            "usage: stereo ASSETS_DIR OUT_DIR PLACE [FINISH] [PRESET] [FILM] [then] [list]".into(),
        );
    };
    let (zone, link) = (zone_index(place), link_index(place));
    let route = (zone.map(Route::Zone))
        .or(link.map(Route::Link))
        .ok_or_else(|| format!("unknown zone or link '{place}'"))?;
    let preset = match rest.get(1).map(String::as_str) {
        None | Some("raw") => None,
        Some(name) => Some(VrPreset::parse(name).ok_or_else(|| format!("unknown preset '{name}'"))?),
    };
    let mut vr = preset.map(VrPreset::config);
    if let Some(cfg) = vr
        .as_mut()
        .filter(|_| rest.iter().any(|given| given == "whole"))
    {
        cfg.thin = false;
    }
    let finish = match rest.first().map(String::as_str) {
        None => vr.map_or(Finish::Graded(QualityPreset::Low), |c| c.finish),
        Some("auto") => vr.map_or(Finish::Graded(QualityPreset::Low), |c| c.finish),
        Some(name) => VrFinish::parse(name).ok_or_else(|| format!("unknown finish '{name}'"))?,
    };
    let film = (rest.get(2).filter(|text| *text != "-"))
        .map(|text| FilmTrial::parse(text))
        .transpose()?;
    let files = pack::load(|name| {
        let path = Path::new(assets).join(name);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Bytes::from(bytes))
    })?;
    let mut opts = LoadOptions {
        quality: BakeQuality::Shipped,
        only_zone: zone,
        only_link: link,
        files,
        max_texels: Some(MOBILE_TEXELS),
        ..LoadOptions::default()
    };
    if let Some(cfg) = &vr {
        cfg.apply_to_load_options(&mut opts);
    }
    // The tube of a ride reaches into the rooms at both its ends.
    let ride = rest.iter().find_map(|given| given.strip_prefix("ride="));
    let mut world = match ride.map(|name| link_index(name).ok_or(name)) {
        Some(Ok(ride)) => World::load_ride(&opts, ride)?,
        Some(Err(name)) => return Err(format!("unknown ride '{name}'").into()),
        None => World::load(&opts)?,
    };
    if let Some(cfg) = &vr {
        let began = std::time::Instant::now();
        cfg.apply_to_world(&mut world);
        println!("adapted in {:.2} s", began.elapsed().as_secs_f32());
    }
    let samples = vr.map_or(4, |c| c.msaa_samples);
    let mut xr = HeadlessXrBackend::new(
        XrConfig::new()
            .with_reference_space(XrReferenceSpace::Local)
            .with_clip_planes(0.05, 900.0)
            .with_samples(samples)
            .with_eye_resolution(840, 880),
    )?;
    let one_pass = match finish {
        Finish::Direct if vr.is_some_and(|c| c.multiview) => OnePass::new([840, 880], samples)?,
        _ => None,
    };
    let mut painter = Painter::new(finish);
    if let Some(cfg) = &vr {
        painter = painter
            .with_prepass(cfg.depth_prepass)
            .with_shadow_quality(cfg.shadow_quality)
            .with_shadow_atlas_size(cfg.shadow_atlas_size)
            .with_water_scene_capture(cfg.water == slidepark::vr::WaterMode::Planar);
    }
    let mut run = Playthrough::new(world, route)?;
    let said = |word: &str| rest.iter().skip(3).any(|given| given == word);
    let listing = said("list");
    if said("then") {
        run.game = run.game.with_goggles_settled();
    }
    let mut dimmer = Dimmer::default();
    let mut rig = None;
    let mut shots = 0;
    loop {
        let tick = run.advance()?;
        // Also without a picture: what moves in a scene goes by the frame before.
        run.game.prepare_frame();
        if let Some(name) = tick.shot {
            let Some(frame) = xr.begin_frame()? else {
                return Err("the simulated headset gave no frame".into());
            };
            let (eye, look) = (run.game.view(1.0))
                .map(|view| (view.camera.eye, view.camera.target - view.camera.eye))
                .ok_or("the scene on screen is not loaded")?;
            let look = look.normalize_or(Vec3::NEG_Z);
            // What the headset does to a scene before each frame.
            let scene = match run.game.stage() {
                Stage::Zone(at) => (run.game.world.zones.get_mut(at))
                    .and_then(Option::as_mut)
                    .map(|loaded| (loaded.name, &mut loaded.zone.scene)),
                Stage::Link(at) => (run.game.world.links.get_mut(at))
                    .and_then(Option::as_mut)
                    .map(|loaded| (loaded.name, &mut loaded.link.scene)),
            };
            if let Some((name, scene)) = scene {
                if let Some(cfg) = &vr {
                    cfg.clamp_scene_lights(scene, name, eye, &mut dimmer);
                }
                if let Some(film) = film {
                    film.apply(scene, eye, look);
                }
            }
            let view = run
                .game
                .view(1.0)
                .ok_or("the scene on screen is not loaded")?;
            let forward = view.camera.target - view.camera.eye;
            let origin = rig
                .get_or_insert_with(|| Rig::along(forward, Head::default()))
                .origin(view.camera.eye, forward, true);
            let eyes = frame.views.transformed_by(origin);
            shots += 1;
            let drawn = match &one_pass {
                Some(pass) => pass.draw(&mut painter, &view, &eyes)?,
                None => None,
            };
            let single = drawn.is_some();
            let (left, right) = if let Some(both) = drawn {
                both
            } else {
                xr.render_frame_with(&frame, &mut |device, queue, encoder, targets| {
                    let canvas = Canvas {
                        device,
                        queue,
                        encoder,
                        eyes: targets,
                    };
                    painter.draw(canvas, &view, &eyes);
                })?;
                xr.read_stereo_rgba()?
            };
            let [w, h] = xr.eye_extent();
            let path = Path::new(out).join(format!("{shots:02}-{name}.png"));
            write_png(
                &path,
                w * 2,
                h,
                &side_by_side(&left, &right, w as usize * 4),
            )?;
            let stats = painter.stats();
            println!(
                "{}: {} draws, {} k triangles, {}",
                path.display(),
                stats.draw_calls,
                stats.triangles / 1000,
                if single { "one pass" } else { "two passes" }
            );
            if listing {
                print!("{}", weigh::list(view.scene, &eyes.left_camera()));
            }
        }
        if tick.done {
            return Ok(());
        }
    }
}

/// A picture of two layers, one for each eye, drawn in one pass.
struct OnePass {
    gpu: GpuContext,
    color: wgpu::Texture,
    extent: [u32; 2],
    formats: TargetFormats,
}

impl OnePass {
    /// `None` if this computer cannot draw to two layers at once.
    fn new([w, h]: [u32; 2], samples: u32) -> BuildResult<Option<Self>> {
        let options = GpuContextOptions::new()
            .with_multiview(true)
            .with_texture_compression(true);
        let gpu = GpuContext::headless_with(options)?;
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
    fn draw(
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
            &layers,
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

/// Two images of `row` bytes a row as one, the first on the left.
fn side_by_side(left: &[u8], right: &[u8], row: usize) -> Vec<u8> {
    left.chunks(row)
        .zip(right.chunks(row))
        .flat_map(|(l, r)| [l, r].concat())
        .collect()
}
