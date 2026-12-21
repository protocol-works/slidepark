//! Transient eye-level & upper-periphery VR banner surface (`XrCompositionLayerQuad` RGBA8 source)
//! rendering desktop `hud::overlay::title`, `hud::field::{title_card, end_card}`,
//! `hud::viewer::{lettering, call}`, and the optional live `Stats` readout.
//!
//! Stays completely hidden (`visible == false`, zero compositor work) during normal `Now`
//! exploration once the `5.5 s` arrival title card clears.

use std::f32::consts::FRAC_PI_4;
use std::sync::Arc;

use relic::prelude::*;
use relic_xr::{XrPose, XrStereoViews};
use slidepark::goggles::Viewer;
use slidepark::hud_state::{Chapter, HudState, Phase, STOP_COUNT};
use slidepark::script::wrap_angle;
use slidepark::zones::{GREENHOUSE, OBSERVATORY, ZONES};

use super::UiFont;
use super::canvas::{BRASS, CREAM, ENAMEL, INK, PASTED_SLIP, PHOSPHOR_1988, UiCanvas, VERDIGRIS};
use super::tracker::{TrackedHud, VrStatsSnapshot};

/// Width of the transient VR banner quad texture in pixels.
pub const BANNER_WIDTH_PX: u32 = 768;
/// Height of the transient VR banner quad texture in pixels.
pub const BANNER_HEIGHT_PX: u32 = 240;
/// Physical width of the VR banner quad in metres.
pub const BANNER_WIDTH_M: f32 = 0.88;
/// Physical height of the VR banner quad in metres.
pub const BANNER_HEIGHT_M: f32 =
    BANNER_WIDTH_M * (BANNER_HEIGHT_PX as f32 / BANNER_WIDTH_PX as f32);

/// Desktop `src/hud/field.rs` arrival title cards across all 8 zones.
const CARDS: [(&str, &str, &str); ZONES.len()] = [
    (
        "STOP ONE",
        "THE OBSERVATORY",
        "The dome has not turned since the last season",
    ),
    (
        "STOP TWO",
        "THE GREENHOUSE",
        "Palm house and wave pool, gone to seed",
    ),
    (
        "STOP THREE",
        "THE CINEMA",
        "Dive-in pictures, nightly at nine",
    ),
    ("STOP FOUR", "THE DEPOT", "End of the line. The tram waits."),
    (
        "STOP TWO",
        "THE GREENHOUSE",
        "There have always been nine slides",
    ),
    (
        "STOP TWO",
        "THE GREENHOUSE",
        "Please do not feed the exhibits",
    ),
    ("STOP TWO", "THE GREENHOUSE", "Mind your head"),
    ("STOP TWO", "THE GREENHOUSE", "No diving"),
];

const WELCOME_BACK: (&str, &str, &str) = (
    "STOP ONE",
    "THE OBSERVATORY",
    "Welcome back. Nothing has been moved.",
);
const HOME: (&str, &str, &str) = ("STOP TWO", "THE GREENHOUSE", "This time it really is");
const FAREWELL: (&str, &str, &str) = (
    "SEASON 1989",
    "THANK YOU FOR YOUR VISIT",
    "The park opens again tomorrow at ten",
);

const fn vcr_day(chapter: Chapter) -> &'static str {
    match chapter {
        Chapter::Home | Chapter::Farewell => "SUN 13 AUG 1989",
        _ => "SUN 14 AUG 1988",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum CenterMode {
    None,
    Title { fade_step: u8, breath_step: u8 },
    ArrivalCard {
        zone: usize,
        chapter: Chapter,
        fade_step: u8,
    },
    FarewellCard { fade_step: u8 },
    GogglesCall,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct BannerKey {
    center: CenterMode,
    vcr_then: Option<Chapter>,
    stats: Option<VrStatsSnapshot>,
}

impl BannerKey {
    fn from_state(hud: &HudState, tracked: &TrackedHud, stats: Option<VrStatsSnapshot>) -> Self {
        let center = if matches!(hud.phase, Phase::Title | Phase::Starting) {
            let fade_step = (hud.title_fade.clamp(0.0, 1.0) * 16.0).round() as u8;
            let breath = 0.62 + 0.38 * (0.5 + 0.5 * (tracked.time * 2.2).sin());
            let breath_step = (breath * 12.0).round() as u8;
            if fade_step > 0 {
                CenterMode::Title {
                    fade_step,
                    breath_step,
                }
            } else {
                CenterMode::None
            }
        } else if let Some((zone, chapter, fade_step)) = tracked.card {
            if chapter == Chapter::Farewell {
                CenterMode::FarewellCard { fade_step }
            } else if !tracked.bare {
                CenterMode::ArrivalCard {
                    zone,
                    chapter,
                    fade_step,
                }
            } else {
                CenterMode::None
            }
        } else if hud.phase == Phase::Playing
            && hud.chapter == Chapter::Home
            && hud.viewer == Viewer::Now
            && !hud.quiet
            && !tracked.bare
        {
            CenterMode::GogglesCall
        } else {
            CenterMode::None
        };

        let in_play = matches!(hud.phase, Phase::Playing | Phase::Riding);
        let vcr_then =
            (in_play && !tracked.bare && hud.viewer == Viewer::Then).then_some(hud.chapter);
        let stats_opt = stats.filter(|_| in_play);

        Self {
            center,
            vcr_then,
            stats: stats_opt,
        }
    }

    const fn is_visible(&self) -> bool {
        !matches!(self.center, CenterMode::None) || self.vcr_then.is_some() || self.stats.is_some()
    }
}

/// Transient eye-level / upper-corner VR banner surface.
pub struct VrBanner {
    font: Arc<UiFont>,
    canvas: UiCanvas,
    last_key: Option<BannerKey>,
    dirty: bool,
    visible: bool,
    anchor_yaw: Option<f32>,
    pose: XrPose,
}

impl VrBanner {
    /// Creates a transient VR banner backed by `font`.
    pub fn new(font: Arc<UiFont>) -> Self {
        Self {
            font,
            canvas: UiCanvas::new(BANNER_WIDTH_PX, BANNER_HEIGHT_PX),
            last_key: None,
            dirty: false,
            visible: false,
            anchor_yaw: None,
            pose: XrPose::IDENTITY,
        }
    }

    /// Physical quad size `[width_m, height_m]` in metres.
    pub const fn size_meters(&self) -> [f32; 2] {
        [BANNER_WIDTH_M, BANNER_HEIGHT_M]
    }

    /// Whether the banner quad should be composited this frame.
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Local reference-space pose of the banner quad.
    pub const fn pose(&self) -> XrPose {
        self.pose
    }

    /// Returns `Some(pixels)` once whenever the banner surface re-rendered since the last upload.
    pub fn take_dirty_pixels(&mut self) -> Option<&[u8]> {
        if self.dirty {
            self.dirty = false;
            Some(self.canvas.pixels())
        } else {
            None
        }
    }

    /// Resets the lazy yaw follow anchor on teleports or room jumps.
    pub fn snap_to_head(&mut self) {
        self.anchor_yaw = None;
    }

    /// Steps placement and dirty-checked RGBA8 rendering from `hud` and `tracked`.
    pub fn step(
        &mut self,
        dt: f32,
        views: &XrStereoViews,
        hud: &HudState,
        tracked: &TrackedHud,
        stats: Option<VrStatsSnapshot>,
        suppressed: bool,
    ) {
        let eye_pos = (views.left.pose.position + views.right.pose.position) * 0.5;
        let fwd = views.left.pose.orientation * Vec3::NEG_Z;
        let head_yaw = (-fwd.x).atan2(-fwd.z);
        let yaw = match self.anchor_yaw {
            Some(cur) => {
                let diff = wrap_angle(head_yaw - cur);
                if diff.abs() > 0.22 {
                    let rate = (dt * 7.0).clamp(0.0, 1.0);
                    wrap_angle(cur + diff * rate)
                } else {
                    cur
                }
            }
            None => head_yaw,
        };
        self.anchor_yaw = Some(yaw);

        if suppressed {
            self.visible = false;
            return;
        }

        let key = BannerKey::from_state(hud, tracked, stats);
        self.visible = key.is_visible();
        if !self.visible {
            self.last_key = Some(key);
            return;
        }

        let (y_off, tilt_x) = match key.center {
            // Keep center clear for the 3D extruded SLIDEPARK logo.
            CenterMode::Title { .. } => (-0.28, -0.14),
            // Film-style lower corner placement for SEASON 1989 farewell card.
            CenterMode::FarewellCard { .. } => (-0.16, -0.08),
            // Gentle upper-horizon placement for 5.5 s arrival cards and Home goggles call.
            CenterMode::ArrivalCard { .. } | CenterMode::GogglesCall => (0.07, 0.04),
            // Corner-only mode (1988 VCR stamp / Stats): tuck high into upper periphery (+11 deg)
            // so center vision has zero quad in front of it!
            CenterMode::None => (0.29, 0.14),
        };
        let flat_fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let center = eye_pos + flat_fwd * 1.50 + Vec3::Y * y_off;
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(tilt_x);
        self.pose = XrPose::new(center, rot);

        if self.last_key != Some(key) {
            self.render(&key);
            self.last_key = Some(key);
            self.dirty = true;
        }
    }

    fn render(&mut self, key: &BannerKey) {
        self.canvas.clear();
        let w = BANNER_WIDTH_PX as f32;

        match key.center {
            CenterMode::None => {}
            CenterMode::Title {
                fade_step,
                breath_step,
            } => {
                let alpha = f32::from(fade_step) / 16.0;
                let breath = (f32::from(breath_step) / 12.0).clamp(0.35, 1.0) * alpha;
                self.canvas.fill_feathered_band(42.0, 156.0, INK, 0.62 * alpha);
                self.canvas
                    .draw_hline(142.0, 102.0, 56.0, BRASS, 0.80 * breath);
                self.canvas
                    .draw_hline(w - 198.0, 102.0, 56.0, BRASS, 0.80 * breath);
                self.canvas.draw_text_centered(
                    &self.font,
                    "PRESS A OR TRIGGER TO BEGIN",
                    w * 0.5,
                    108.0,
                    17.5,
                    2.6,
                    CREAM,
                    breath,
                    true,
                );
                self.canvas.draw_text_centered(
                    &self.font,
                    "RELIC ENGINE   +   RUNE UI",
                    w * 0.5,
                    154.0,
                    11.5,
                    2.4,
                    BRASS,
                    0.92 * alpha,
                    true,
                );
            }
            CenterMode::ArrivalCard {
                zone,
                chapter,
                fade_step,
            } => {
                let alpha = f32::from(fade_step) / 16.0;
                let (number, name, line) = match (zone, chapter) {
                    (OBSERVATORY, Chapter::Astray) => WELCOME_BACK,
                    (GREENHOUSE, Chapter::Home) => HOME,
                    _ => CARDS[zone.min(CARDS.len() - 1)],
                };
                self.canvas.fill_feathered_band(24.0, 192.0, INK, 0.58 * alpha);
                self.canvas.draw_text_centered(
                    &self.font,
                    number,
                    w * 0.5,
                    66.0,
                    12.5,
                    3.2,
                    BRASS,
                    alpha,
                    true,
                );
                if zone >= STOP_COUNT {
                    let slip_w = UiCanvas::measure_text(&self.font, name, 34.0, 3.6) + 52.0;
                    self.canvas.fill_tilted_rect(
                        [w * 0.5, 105.0, slip_w, 46.0],
                        -0.018,
                        3.0,
                        PASTED_SLIP,
                        0.96 * alpha,
                    );
                    self.canvas.draw_text_centered(
                        &self.font,
                        name,
                        w * 0.5,
                        117.0,
                        34.0,
                        3.6,
                        INK,
                        0.96 * alpha,
                        false,
                    );
                } else {
                    self.canvas.draw_text_centered(
                        &self.font,
                        name,
                        w * 0.5,
                        116.0,
                        34.0,
                        3.6,
                        CREAM,
                        alpha,
                        true,
                    );
                }
                self.canvas
                    .draw_hline(w * 0.5 - 118.0, 142.0, 102.0, BRASS, 0.82 * alpha);
                self.canvas.fill_tilted_rect(
                    [w * 0.5, 142.5, 6.5, 6.5],
                    FRAC_PI_4,
                    0.5,
                    BRASS,
                    alpha,
                );
                self.canvas
                    .draw_hline(w * 0.5 + 16.0, 142.0, 102.0, BRASS, 0.82 * alpha);
                self.canvas.draw_text_centered(
                    &self.font,
                    line,
                    w * 0.5,
                    178.0,
                    16.5,
                    0.5,
                    CREAM,
                    0.94 * alpha,
                    true,
                );
            }
            CenterMode::FarewellCard { fade_step } => {
                let alpha = f32::from(fade_step) / 16.0;
                let (season, thanks, tomorrow) = FAREWELL;
                self.canvas.fill_rounded_rect(
                    [36.0, 40.0, w - 72.0, 162.0],
                    14.0,
                    INK,
                    0.66 * alpha,
                );
                self.canvas.draw_text(
                    &self.font,
                    season,
                    64.0,
                    78.0,
                    12.5,
                    3.0,
                    BRASS,
                    alpha,
                    true,
                );
                self.canvas.draw_text(
                    &self.font,
                    thanks,
                    64.0,
                    120.0,
                    27.0,
                    2.4,
                    CREAM,
                    alpha,
                    true,
                );
                self.canvas
                    .draw_hline(64.0, 138.0, 210.0, BRASS, 0.82 * alpha);
                self.canvas.draw_text(
                    &self.font,
                    tomorrow,
                    64.0,
                    174.0,
                    16.5,
                    0.5,
                    CREAM,
                    0.94 * alpha,
                    true,
                );
            }
            CenterMode::GogglesCall => {
                let label = "PUT THE GOGGLES ON";
                let cap = "Y / TEMPLE";
                let cap_w = UiCanvas::measure_text(&self.font, cap, 13.0, 1.4) + 24.0;
                let txt_w = UiCanvas::measure_text(&self.font, label, 19.0, 2.4);
                let total = cap_w + 16.0 + txt_w;
                let x0 = 0.5 * (w - total);
                self.canvas.fill_rounded_rect(
                    [x0 - 24.0, 82.0, total + 48.0, 62.0],
                    31.0,
                    ENAMEL,
                    0.88,
                );
                self.canvas.stroke_rounded_rect(
                    [x0 - 24.0, 82.0, total + 48.0, 62.0],
                    31.0,
                    1.6,
                    BRASS,
                    0.88,
                );
                self.canvas
                    .fill_rounded_rect([x0, 97.0, cap_w, 32.0], 8.0, INK, 0.86);
                self.canvas
                    .stroke_rounded_rect([x0, 97.0, cap_w, 32.0], 8.0, 1.2, VERDIGRIS, 0.85);
                self.canvas.draw_text_centered(
                    &self.font,
                    cap,
                    x0 + 0.5 * cap_w,
                    118.0,
                    13.0,
                    1.4,
                    VERDIGRIS,
                    0.98,
                    false,
                );
                self.canvas.draw_text(
                    &self.font,
                    label,
                    x0 + cap_w + 16.0,
                    120.0,
                    19.0,
                    2.4,
                    CREAM,
                    0.98,
                    true,
                );
            }
        }

        if let Some(chapter) = key.vcr_then {
            let right_x = w - 26.0;
            self.canvas.draw_text_right(
                &self.font,
                "THEN ▶",
                right_x,
                34.0,
                22.0,
                1.8,
                PHOSPHOR_1988,
                0.96,
                true,
            );
            self.canvas.draw_text_right(
                &self.font,
                vcr_day(chapter),
                right_x,
                54.0,
                13.5,
                1.4,
                PHOSPHOR_1988,
                0.92,
                true,
            );
        }

        if let Some(stats) = key.stats {
            let line = stats.format_line();
            let sw = UiCanvas::measure_text(&self.font, &line, 12.0, 1.0) + 24.0;
            self.canvas
                .fill_rounded_rect([18.0, 12.0, sw, 28.0], 8.0, INK, 0.82);
            self.canvas
                .stroke_rounded_rect([18.0, 12.0, sw, 28.0], 8.0, 1.0, BRASS, 0.55);
            self.canvas
                .draw_text(&self.font, &line, 30.0, 30.5, 12.0, 1.0, CREAM, 0.94, false);
        }
    }
}
