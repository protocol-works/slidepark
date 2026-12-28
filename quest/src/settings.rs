//! What can be changed without building again: system properties, set over adb before the app
//! starts (`adb shell setprop debug.slidepark.preset performance`). They are gone after a reboot.

use std::process::Command;

use relic_xr::XrLayerSharpening;
use slidepark::links::LINKS;
use slidepark::route::{CONSTELLATIONS, Later, REELS};
use slidepark::vr::{
    MirrorMode, VrConfig, VrFinish, VrFoveation, VrPreset, VrShadowQuality, WaterMode,
};
use slidepark::world::{link_index, zone_index};
use slidepark::zone::BuildResult;
use slidepark::zones::OBSERVATORY;

use crate::locomotion::{LocomotionConfig, MoveMode, TurnMode};
use crate::trial::{self, FilmTrial, Part};

/// The properties, read once at start-up.
#[derive(Clone, Debug)]
pub struct Settings {
    /// `zone`: load only this zone.
    pub zone: Option<usize>,
    /// `link`: load and start riding this link (by index `0..13` or registry name).
    pub link: Option<usize>,
    /// `preset`: `performance`, `balanced`, `fidelity`, or `raw` (unmodified desktop scene).
    pub preset: Option<VrPreset>,
    /// Effective VR configuration (from `preset` with any per-field overrides applied).
    pub vr: VrConfig,
    /// Whether to apply `vr` scene simplifications after loading (`false` only for `preset=raw`).
    pub apply_vr_scene: bool,
    /// `script`: `1` plays the scripted route by itself, for measuring without a player.
    pub script: bool,
    /// `lap_two` / `pick`: start on the second lap (choices 1 to 5), or `reels`: in the picture
    /// house of the third lap with so many of its reels (0 to 3), or `late`: on the last lap with so
    /// many constellations lit (0 to 3).
    pub later: Option<Later>,
    /// `then`: `1` starts with the then-and-now goggles worn and settled on `1988`.
    pub then: bool,
    /// `mute`: `1` starts silent.
    pub mute: bool,
    /// `still`: `1` ignores how the headset lies and moves, so that every run draws the same view.
    /// Only the head stands still: the game, its lamps and `SpaceWarp` go on.
    pub still: bool,
    /// `flip`: changes the year every so many seconds, for measuring what that costs.
    pub flip: Option<f32>,
    /// `without`: parts of the scene to leave out, for measuring (see [`crate::trial`]).
    pub without: Vec<Part>,
    /// `film`: what to do to the grey picture of 1936, for measuring (see [`trial::FilmTrial`]).
    pub film: Option<FilmTrial>,
    /// `lamps`: most lamps that burn at once in a room of the third lap, for measuring.
    pub lamps: Option<usize>,
    /// `clusters`: whether the lamps are sorted into parts of the picture, for measuring.
    pub clusters: bool,
    /// `occlusion`: what the GPU leaves out by itself, for measuring (see
    /// [`crate::draw::Painter::with_occlusion`]). By itself nothing: it saves next to no time here, and
    /// an Adreno shows nothing of a mesh whose instances the GPU has counted in the same frame.
    /// `1` also turns off the foveation, whose coarser depth cannot be drawn first.
    pub occlusion: Option<bool>,
    /// `sharpen`: how the compositor sharpens the picture as it enlarges it: `0` not at all, `1` its
    /// cheap filter, `2`, as it is by itself, its best.
    pub sharpen: XrLayerSharpening,
    /// VR locomotion and comfort preferences (`turn`, `move`, `comfort`).
    pub locomotion: LocomotionConfig,
    /// `streaming`: whether resident-window background zone streaming is active.
    pub streaming: bool,
}

impl Settings {
    /// The zone the player starts in, unless on a `link`.
    pub fn start_zone(&self) -> usize {
        self.zone
            .unwrap_or(self.later.map_or(OBSERVATORY, Later::starts_in))
    }

    /// Reads the properties. An unknown value is an error that names it.
    pub fn read() -> BuildResult<Self> {
        let zone = match property("zone")? {
            Some(name) => Some(zone_index(&name).ok_or_else(|| format!("unknown zone '{name}'"))?),
            None => None,
        };
        let link = match property("link")? {
            Some(name) => Some(
                name.parse::<usize>()
                    .ok()
                    .filter(|&idx| idx < LINKS.len())
                    .or_else(|| link_index(&name))
                    .ok_or_else(|| format!("unknown link '{name}'"))?,
            ),
            None => None,
        };
        let (preset, apply_vr_scene, mut vr) = match property("preset")?.as_deref() {
            None => (
                Some(VrPreset::Quest3Crisp),
                true,
                VrPreset::Quest3Crisp.config(),
            ),
            Some("raw" | "none" | "desktop") => (
                None,
                false,
                VrConfig::from_preset(VrPreset::Quest3Fidelity)
                    .with_render_scale(1.0)
                    .with_msaa_samples(4)
                    .with_depth_prepass(true)
                    .with_refresh_rate(None)
                    .with_textures(Some(slidepark::assets::shrink::MOBILE_TEXELS), None, 8)
                    .with_texture_lod_bias(0.0)
                    .with_foveation(VrFoveation::Off)
                    .with_drs(false)
                    .with_finish(VrFinish::Graded(slidepark::quality::QualityPreset::Low)),
            ),
            Some(name) => {
                let p = VrPreset::parse(name)
                    .ok_or_else(|| format!("unknown preset '{name}'"))?;
                (Some(p), true, p.config())
            }
        };

        if let Some(scale) = opt_number("scale")? {
            vr.render_scale = scale;
        }
        if let Some(msaa) = opt_number("msaa")? {
            vr.msaa_samples = msaa as u32;
        }
        if let Some(name) = property("finish")? {
            vr.finish = VrFinish::parse(&name)
                .ok_or_else(|| format!("unknown finish '{name}'"))?;
        }
        if let Some(flag) = opt_bool("prepass")? {
            vr.depth_prepass = flag;
        }
        if let Some(flag) = opt_bool("multiview")? {
            vr.multiview = flag;
        }
        if let Some(flag) = opt_bool("space_warp")? {
            vr.space_warp = flag;
        }
        if let Some(name) = property("ffr")? {
            vr.foveation = VrFoveation::parse(&name)
                .ok_or_else(|| format!("unknown ffr '{name}'"))?;
        }
        if let Some(flag) = opt_bool("drs")? {
            vr.drs = flag;
        }
        if let Some(hz) = opt_number("refresh")? {
            vr.refresh_rate = (hz > 0.0).then_some(hz);
        }
        if let Some(aniso) = opt_number("aniso")? {
            vr.anisotropy = (aniso as u8).clamp(1, 16);
        }
        if let Some(bias) = opt_number("lod_bias")? {
            vr.texture_lod_bias = bias.clamp(-2.0, 2.0);
        }
        if let Some(name) = property("mirrors")? {
            vr.mirrors = MirrorMode::parse(&name)
                .ok_or_else(|| format!("unknown mirrors '{name}'"))?;
        }
        if let Some(name) = property("water")? {
            vr.water = WaterMode::parse(&name)
                .ok_or_else(|| format!("unknown water '{name}'"))?;
        }
        if let Some(csm) = opt_number("csm")? {
            vr.max_csm_cascades = (csm as u8).clamp(1, 4);
        }
        if let Some(sheets) = opt_number("sunbeam")? {
            vr.sunbeam_sheets = (sheets as u8).min(3);
        }
        if let Some(dust) = opt_number("dust")? {
            vr.dust_motes = dust.clamp(0.0, 1.0);
        }
        if let Some(v) = opt_bool("parallax")? {
            vr.parallax = v;
        }
        if let Some(v) = opt_bool("detail")? {
            vr.detail_maps = v;
        }
        if let Some(v) = opt_bool("hex")? {
            vr.hex_tiling = v;
        }
        if let Some(v) = opt_bool("transmission")? {
            vr.transmission = v;
        }
        if let Some(v) = opt_bool("translucency")? {
            vr.translucency = v;
        }
        if let Some(v) = opt_bool("coats")? {
            vr.clearcoat_wetness = v;
        }
        if let Some(v) = opt_bool("shadows")? {
            vr.shadows = v;
        }
        if let Some(name) = property("shadow_quality")? {
            vr.shadow_quality = VrShadowQuality::parse(&name)
                .ok_or_else(|| format!("unknown shadow_quality '{name}'"))?;
        }
        if let Some(size) = opt_number("shadow_atlas")? {
            vr.shadow_atlas_size = size as u32;
        }
        if let Some(density) = opt_number("foliage")? {
            vr.foliage_density = density.clamp(0.25, 1.0);
        }
        if let Some(v) = opt_bool("foliage_shadows")? {
            vr.foliage_shadows = v;
        }
        if let Some(v) = opt_bool("cull_lamps")? {
            vr.cull_specular_only_lamps = v;
        }
        if let Some(v) = opt_bool("thin")? {
            vr.thin = v;
        }
        if let Some(v) = opt_bool("decals")? {
            vr.decal_overlays = v;
        }

        let without = trial::parse(&property("without")?.unwrap_or_default())?;
        if without.contains(&Part::Prepass) {
            vr.depth_prepass = false;
        }

        let occlusion = Some(opt_bool("occlusion")?.unwrap_or(false));
        if occlusion == Some(true) {
            vr.foveation = VrFoveation::Off;
        }

        let sharpen = match property("sharpen")?.as_deref() {
            Some("0") => XrLayerSharpening::Off,
            Some("1") => XrLayerSharpening::Normal,
            None | Some("2") => XrLayerSharpening::Quality,
            Some(other) => return Err(format!("unknown sharpen '{other}'").into()),
        };

        let film = property("film")?
            .map(|text| FilmTrial::parse(&text))
            .transpose()?;

        let lamps = opt_number("lamps")?.map(|count| count.max(0.0) as usize);

        let mut locomotion = LocomotionConfig::default();
        if let Some(name) = property("turn")? {
            locomotion.turn = TurnMode::parse(&name)
                .ok_or_else(|| format!("unknown turn mode '{name}'"))?;
        }
        if let Some(name) = property("move")? {
            locomotion.movement = MoveMode::parse(&name)
                .ok_or_else(|| format!("unknown move mode '{name}'"))?;
        }
        if let Some(flag) = opt_bool("comfort")? {
            locomotion.comfort_vignette = flag;
        }

        let mut later = opt_bool("lap_two")?
            .unwrap_or(false)
            .then_some(Later::LapTwo(0));
        if let Some(pick) = opt_number("pick")? {
            let pick = pick as u8;
            if !(1..=5).contains(&pick) {
                return Err("debug.slidepark.pick expects 1 to 5".into());
            }
            later = Some(Later::LapTwo(pick - 1));
        }
        if let Some(reels) = property("reels")? {
            let reels = (reels.parse::<u8>().ok())
                .filter(|&reels| usize::from(reels) <= REELS)
                .ok_or_else(|| format!("debug.slidepark.reels '{reels}': expected 0 to {REELS}"))?;
            let start = Later::Summer(reels);
            if zone.is_some_and(|zone| zone != start.starts_in()) {
                // The other rooms of the film each have their own number of reels.
                return Err("debug.slidepark.reels goes with zone=house or no zone".into());
            }
            later = Some(start);
        }
        if let Some(lit) = property("late")? {
            let lit = (lit.parse::<u8>().ok())
                .filter(|&lit| usize::from(lit) <= CONSTELLATIONS)
                .ok_or_else(|| {
                    format!("debug.slidepark.late '{lit}': expected 0 to {CONSTELLATIONS}")
                })?;
            let start = Later::Late(lit);
            if zone.is_some_and(|zone| zone != start.starts_in()) {
                return Err("debug.slidepark.late goes with the zone it starts in or no zone".into());
            }
            later = Some(start);
        }
        let then = opt_bool("then")?.unwrap_or(false);

        let script = opt_bool("script")?.unwrap_or(false);
        let streaming = opt_bool("streaming")?.unwrap_or(
            apply_vr_scene && zone.is_none() && link.is_none() && !script,
        );
        if streaming {
            vr = vr.with_streaming_texture_budget();
        }

        Ok(Self {
            zone,
            link,
            preset,
            vr,
            apply_vr_scene,
            script,
            later,
            then,
            mute: opt_bool("mute")?.unwrap_or(false),
            still: opt_bool("still")?.unwrap_or(false),
            flip: opt_number("flip")?,
            without,
            film,
            lamps,
            clusters: opt_bool("clusters")?.unwrap_or(true),
            occlusion,
            sharpen,
            locomotion,
            streaming,
        })
    }
}

fn property(name: &str) -> BuildResult<Option<String>> {
    let key = format!("debug.slidepark.{name}");
    let out = Command::new("/system/bin/getprop")
        .arg(&key)
        .output()
        .map_err(|e| format!("{key} could not be read: {e}"))?;
    let value = String::from_utf8_lossy(&out.stdout).trim().to_owned();
    Ok((!value.is_empty()).then_some(value))
}

fn opt_number(name: &str) -> BuildResult<Option<f32>> {
    match property(name)? {
        Some(text) => text
            .parse()
            .map(Some)
            .map_err(|e| format!("debug.slidepark.{name} '{text}': {e}").into()),
        None => Ok(None),
    }
}

fn opt_bool(name: &str) -> BuildResult<Option<bool>> {
    match property(name)?.as_deref() {
        None => Ok(None),
        Some("1" | "true" | "yes" | "on") => Ok(Some(true)),
        Some("0" | "false" | "no" | "off") => Ok(Some(false)),
        Some(text) => Err(format!("debug.slidepark.{name} '{text}': expected 0/1 or true/false").into()),
    }
}
