//! Plays a room of the third lap with two hands, without a headset, and takes pictures of what the
//! player sees: the room, the gloves, and the HUD laid over it as the headset does.
//!
//! usage: cargo run --release --example hands -- ASSETS_DIR OUT_DIR PLACE [reels=N] [lap2=N] [sits]
//!          [only=NAME,...]
//!   ASSETS_DIR is the folder `quest/run.sh` packs (`out/quest/assets`); PLACE is a zone by name;
//!   `reels` starts the third lap with so many reels brought back, `lap2`
//!   the second with so many right mouths taken; `sits` is somebody who sits;
//!   `only` takes the pictures with these names, else all of them are taken.

mod both_eyes;

use std::path::Path;

use relic::prelude::*;
use relic_xr::{XrFov, XrFrame, XrPose, XrStereoViews};
use slidepark::assets::shrink::MOBILE_TEXELS;
use slidepark::bake::BakeQuality;
use slidepark::files::Bytes;
use slidepark::render::write_png;
use slidepark::route::Later;
use slidepark::vr::VrPreset;
use slidepark::vr::lamps::Dimmer;
use slidepark::world::{LoadOptions, World, zone_index};
use slidepark::zone::BuildResult;
use slidepark_quest::acting::HandPlayer;
use slidepark_quest::draw::Painter;
use slidepark_quest::hud::banner::{BANNER_HEIGHT_PX, BANNER_WIDTH_PX, VrBanner};
use slidepark_quest::hud::tracker::{TrackedHud, VrHudTracker};
use slidepark_quest::hud::{HUD_HEIGHT_PX, HUD_WIDTH_PX, UiFont, VrHud};
use slidepark_quest::pack;
use slidepark_quest::play::Player;

use both_eyes::OnePass;

/// Size of a picture.
const SIZE: [u32; 2] = [1260, 1320];

fn main() -> BuildResult<()> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let [assets, out, place, rest @ ..] = args.as_slice() else {
        return Err("usage: hands ASSETS_DIR OUT_DIR PLACE [reels=N] [sits] [only=NAME,...]".into());
    };
    let zone = zone_index(place).ok_or_else(|| format!("unknown zone '{place}'"))?;
    let told = |key: &str| rest.iter().find_map(|given| given.strip_prefix(key));
    let count = |key: &str| told(key).map(str::parse).transpose();
    let later = (count("reels=")?.map(Later::Summer)).or(count("lap2=")?.map(Later::LapTwo));
    let low = if rest.iter().any(|given| given == "sits") { 0.5 } else { 0.0 };
    let only: Option<Vec<&str>> = told("only=").map(|names| names.split(',').collect());

    let files = pack::load(|name| {
        let path = Path::new(assets).join(name);
        let bytes = std::fs::read(&path).map_err(|e| format!("{}: {e}", path.display()))?;
        Ok(Bytes::from(bytes))
    })?;
    let cfg = VrPreset::Quest3Crisp.config();
    let mut opts = LoadOptions {
        quality: BakeQuality::Shipped,
        only_zone: Some(zone),
        files: files.clone(),
        max_texels: Some(MOBILE_TEXELS),
        ..LoadOptions::default()
    };
    cfg.apply_to_load_options(&mut opts);
    let mut world = World::load(&opts)?;
    cfg.apply_to_world(&mut world);

    let pass = OnePass::new(SIZE, cfg.msaa_samples)?
        .ok_or("this computer cannot draw both eyes in one pass")?;
    let mut painter = Painter::new(cfg.finish)
        .with_prepass(cfg.depth_prepass)
        .with_shadow_quality(cfg.shadow_quality)
        .with_shadow_atlas_size(cfg.shadow_atlas_size);
    let font = UiFont::try_embedded()?;
    let mut hud = VrHud::new(font.clone());
    let mut banner = VrBanner::new(font);
    let mut tracker = VrHudTracker::default();
    let mut dimmer = Dimmer::default();
    // The HUD's pictures, which only come when they change.
    let mut layers = [
        Layer::new(HUD_WIDTH_PX, HUD_HEIGHT_PX),
        Layer::new(BANNER_WIDTH_PX, BANNER_HEIGHT_PX),
    ];
    let mut shots = 0;
    let mut trouble = None;

    let watch = |player: &mut Player,
                 frame: &XrFrame,
                 origin: XrPose,
                 shot: Option<&'static str>| {
        let tracked = TrackedHud {
            told: player.told(),
            ..tracker.step(1.0 / 60.0, player.game().hud())
        };
        let game = player.game_mut();
        game.prepare_frame();
        hud.step(1.0 / 60.0, &frame.views, game.hud(), &tracked, 0.0, false);
        banner.step(1.0 / 60.0, &frame.views, game.hud(), &tracked, None, false);
        if let Some(pixels) = hud.take_dirty_pixels() {
            layers[0].pixels = pixels.to_vec();
        }
        layers[0].place(hud.pose(), hud.size_meters(), hud.is_visible());
        if let Some(pixels) = banner.take_dirty_pixels() {
            layers[1].pixels = pixels.to_vec();
        }
        layers[1].place(banner.pose(), banner.size_meters(), banner.is_visible());

        let Some(name) = shot.filter(|name| only.as_ref().is_none_or(|o| o.contains(name))) else {
            return;
        };
        if let Some(loaded) = game.world.zones.get_mut(zone).and_then(Option::as_mut) {
            let eye = origin.position;
            cfg.clamp_scene_lights(&mut loaded.zone.scene, loaded.name, eye, &mut dimmer);
        }
        let Some(view) = game.view(1.0) else { return };
        let mut views: XrStereoViews = frame.views;
        for eye in [&mut views.left, &mut views.right] {
            eye.fov = XrFov::new(-0.84, 0.84, 0.86, -0.86);
        }
        let eyes = views.transformed_by(origin);
        let drawn = match pass.draw(&mut painter, &view, &eyes) {
            Ok(Some((left, _))) => left,
            Ok(None) => return,
            Err(e) => {
                trouble = Some(e);
                return;
            }
        };
        let mut picture = drawn;
        for layer in &layers {
            layer.over(&mut picture, &views);
        }
        shots += 1;
        let path = Path::new(out).join(format!("{shots:02}-{place}-{name}.png"));
        match write_png(&path, SIZE[0], SIZE[1], &picture) {
            Ok(()) => println!("{}", path.display()),
            Err(e) => trouble = Some(e),
        }
    };
    let mut player = HandPlayer::new(world, &files, zone, later, low)?.watched(Box::new(watch));
    player.play_room();
    for what in &player.troubles {
        println!("trouble: {what}");
    }
    drop(player);
    trouble.map_or(Ok(()), Err)
}

/// A picture that hangs in the tracked space, as the headset's compositor lays it over the scene.
struct Layer {
    pixels: Vec<u8>,
    width: usize,
    height: usize,
    pose: XrPose,
    size: [f32; 2],
    shown: bool,
}

impl Layer {
    fn new(width: u32, height: u32) -> Self {
        Self {
            pixels: Vec::new(),
            width: width as usize,
            height: height as usize,
            pose: XrPose::IDENTITY,
            size: [0.0; 2],
            shown: false,
        }
    }

    fn place(&mut self, pose: XrPose, size: [f32; 2], shown: bool) {
        (self.pose, self.size, self.shown) = (pose, size, shown);
    }

    /// Lays it over `picture`, which is what the left one of `views` sees.
    fn over(&self, picture: &mut [u8], views: &XrStereoViews) {
        if !self.shown || self.pixels.len() < self.width * self.height * 4 {
            return;
        }
        let eye = views.left;
        let back = self.pose.orientation.inverse();
        let from = back * (eye.pose.position - self.pose.position);
        let (left, right) = (eye.fov.angle_left.tan(), eye.fov.angle_right.tan());
        let (up, down) = (eye.fov.angle_up.tan(), eye.fov.angle_down.tan());
        let [w, h] = SIZE.map(|n| n as usize);
        for y in 0..h {
            for x in 0..w {
                let across = left + (right - left) * (x as f32 + 0.5) / w as f32;
                let high = up + (down - up) * (y as f32 + 0.5) / h as f32;
                let way = back * (eye.pose.orientation * Vec3::new(across, high, -1.0));
                let far = -from.z / way.z;
                if !far.is_finite() || far <= 0.0 {
                    continue;
                }
                let at = from + way * far;
                let u = (at.x / self.size[0] + 0.5) * self.width as f32;
                let v = (0.5 - at.y / self.size[1]) * self.height as f32;
                let Some([r, g, b, a]) = self.sample(u - 0.5, v - 0.5) else {
                    continue;
                };
                let pixel = &mut picture[(y * w + x) * 4..][..3];
                for (below, over) in pixel.iter_mut().zip([r, g, b]) {
                    *below = (f32::from(*below) * (1.0 - a) + over * a).round() as u8;
                }
            }
        }
    }

    /// The colour at a place, between its pixels, with its alpha from `0.0` to `1.0`.
    fn sample(&self, u: f32, v: f32) -> Option<[f32; 4]> {
        if u < 0.0 || v < 0.0 || u >= self.width as f32 - 1.0 || v >= self.height as f32 - 1.0 {
            return None;
        }
        let (x, y, fu, fv) = (u as usize, v as usize, u.fract(), v.fract());
        let mut sum = [0.0_f32; 4];
        for (dx, dy, part) in [
            (0, 0, (1.0 - fu) * (1.0 - fv)),
            (1, 0, fu * (1.0 - fv)),
            (0, 1, (1.0 - fu) * fv),
            (1, 1, fu * fv),
        ] {
            let pixel = &self.pixels[((y + dy) * self.width + x + dx) * 4..][..4];
            let alpha = f32::from(pixel[3]) / 255.0 * part;
            for (into, value) in sum.iter_mut().zip(&pixel[..3]) {
                *into += f32::from(*value) * alpha;
            }
            sum[3] += alpha;
        }
        let alpha = sum[3];
        (alpha > 0.0).then(|| [sum[0] / alpha, sum[1] / alpha, sum[2] / alpha, alpha])
    }
}
