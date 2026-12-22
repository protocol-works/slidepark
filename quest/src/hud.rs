//! Unobtrusive bottom-periphery VR HUD surface (`XrCompositionLayerQuad` RGBA8 source) driven by
//! [`slidepark::hud_state::HudState`] and [`tracker::VrHudTracker`].
//!
//! Anchored ~`21°` below the horizon (`1.35 m` forward, `-0.52 m` Y, tucking lower when the wearer
//! looks down at floor items) and styled in Slidepark's 1930s enamel-and-brass signage palette
//! using embedded `Inter-SemiBold.ttf` signed-distance-field glyphs.

pub mod banner;
pub(crate) mod canvas;
pub mod pins;
mod strip_draw;
pub mod tracker;

use std::sync::Arc;

use relic::prelude::*;
use relic_xr::{XrPose, XrStereoViews};
use slidepark::goggles::Viewer;
use slidepark::hud::strip::Signs;
use slidepark::hud_state::{Chapter, HudState, MAX_TOASTS, Phase, PuzzleProgress, STOP_COUNT};
use slidepark::script::wrap_angle;

pub use canvas::UiFont;
use canvas::{BRASS, CREAM, ENAMEL, INK, UiCanvas, VERDIGRIS};
use tracker::TrackedHud;

/// Width of the peripheral VR HUD quad texture in pixels.
pub const HUD_WIDTH_PX: u32 = 832;
/// Height of the peripheral VR HUD quad texture in pixels.
pub const HUD_HEIGHT_PX: u32 = 272;
/// Physical width of the peripheral VR HUD quad in metres.
pub const HUD_WIDTH_M: f32 = 0.64;
/// Physical height of the peripheral VR HUD quad in metres.
pub const HUD_HEIGHT_M: f32 = HUD_WIDTH_M * (HUD_HEIGHT_PX as f32 / HUD_WIDTH_PX as f32);

const STEP_X: f32 = 164.0;
const ROUNDEL_R: f32 = 8.5;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct WheelKey {
    clockwise: Option<bool>,
    held: bool,
    angle_step: u8,
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct HudKey {
    phase: Phase,
    zone_index: usize,
    map_stop: usize,
    chapter: Chapter,
    seen: [bool; STOP_COUNT],
    puzzles: [PuzzleProgress; STOP_COUNT],
    signs: Signs,
    show_strip: bool,
    strip_fade_step: u8,
    ride_step: u8,
    objective: &'static str,
    fresh_objective: bool,
    prompt_verb: &'static str,
    prompt_obj: &'static str,
    prompt_avail: bool,
    prompt_reason: &'static str,
    hold_step: u8,
    wheel: Option<WheelKey>,
    carrying: Option<&'static str>,
    now_reminder: bool,
    toasts: [(&'static str, u8); MAX_TOASTS],
    toast_count: u8,
    bare: bool,
}

impl HudKey {
    fn from_state(hud: &HudState, tracked: &TrackedHud, ride_progress: f32) -> Self {
        let (prompt_verb, prompt_obj, prompt_avail, prompt_reason, hold_step, wheel) =
            match hud.prompt {
                Some(p) => {
                    let w = p.wheel.map(|turning| {
                        let angle = turning.hand.unwrap_or(0.0).rem_euclid(std::f32::consts::TAU);
                        WheelKey {
                            clockwise: (turning.way != 0.0).then_some(turning.way < 0.0),
                            held: turning.hand.is_some(),
                            angle_step: ((angle / std::f32::consts::TAU) * 24.0).round() as u8 % 24,
                        }
                    });
                    (
                        p.verb,
                        p.object,
                        p.available,
                        p.reason,
                        (p.hold.clamp(0.0, 1.0) * 24.0).round() as u8,
                        w,
                    )
                }
                None => ("", "", false, "", 0, None),
            };

        let mut toasts = [("", 0_u8); MAX_TOASTS];
        let mut toast_count = 0_usize;
        for t in hud.toasts.iter().take(MAX_TOASTS) {
            let fade_in = (t.age / 0.22).clamp(0.0, 1.0);
            let fade_out = ((t.ttl - t.age) / 0.55).clamp(0.0, 1.0);
            let step = (fade_in.min(fade_out) * 16.0).round() as u8;
            if step > 0 && !t.text.is_empty() {
                toasts[toast_count] = (t.text, step);
                toast_count += 1;
            }
        }

        let objective = if tracked.bare { "" } else { hud.objective };
        let now_reminder = hud.phase == Phase::Playing
            && hud.viewer == Viewer::Now
            && hud.chapter != Chapter::Home
            && !tracked.bare;

        Self {
            phase: hud.phase,
            zone_index: hud.zone_index,
            map_stop: tracked.map_stop,
            chapter: hud.chapter,
            seen: tracked.seen,
            puzzles: hud.puzzles,
            signs: tracked.signs,
            show_strip: tracked.show_strip && !tracked.bare,
            strip_fade_step: tracked.strip_fade_step,
            ride_step: if hud.phase == Phase::Riding {
                (ride_progress.clamp(0.0, 1.0) * 36.0).round() as u8
            } else {
                0
            },
            objective,
            fresh_objective: tracked.fresh_objective,
            prompt_verb,
            prompt_obj,
            prompt_avail,
            prompt_reason,
            hold_step,
            wheel,
            carrying: if tracked.bare { None } else { hud.carrying },
            now_reminder,
            toasts,
            toast_count: toast_count as u8,
            bare: tracked.bare,
        }
    }

    fn has_visible_content(&self) -> bool {
        if self.bare || !matches!(self.phase, Phase::Playing | Phase::Riding) {
            return false;
        }
        self.show_strip
            || !self.objective.is_empty()
            || !self.prompt_verb.is_empty()
            || !self.prompt_obj.is_empty()
            || self.carrying.is_some()
            || self.now_reminder
            || self.toast_count > 0
    }
}

/// Unobtrusive bottom-periphery VR HUD controller and RGBA8 compositor quad surface.
pub struct VrHud {
    font: Arc<UiFont>,
    canvas: UiCanvas,
    last_key: Option<HudKey>,
    dirty: bool,
    visible: bool,
    anchor_yaw: Option<f32>,
    pose: XrPose,
}

impl VrHud {
    /// Creates a peripheral VR HUD backed by `font`.
    pub fn new(font: Arc<UiFont>) -> Self {
        Self {
            font,
            canvas: UiCanvas::new(HUD_WIDTH_PX, HUD_HEIGHT_PX),
            last_key: None,
            dirty: false,
            visible: false,
            anchor_yaw: None,
            pose: XrPose::IDENTITY,
        }
    }

    /// Texture dimensions `[width, height]` in pixels.
    pub const fn dimensions(&self) -> [u32; 2] {
        self.canvas.dimensions()
    }

    /// Physical quad size `[width_m, height_m]` in metres.
    pub const fn size_meters(&self) -> [f32; 2] {
        [HUD_WIDTH_M, HUD_HEIGHT_M]
    }

    /// Whether the HUD quad should be submitted to OpenXR this frame.
    pub const fn is_visible(&self) -> bool {
        self.visible
    }

    /// Local reference-space pose of the peripheral HUD quad.
    pub const fn pose(&self) -> XrPose {
        self.pose
    }

    /// Current straight-alpha RGBA8 pixel buffer.
    pub fn pixels(&self) -> &[u8] {
        self.canvas.pixels()
    }

    /// Returns `Some(pixels)` once whenever the HUD surface re-rendered since the last upload.
    pub fn take_dirty_pixels(&mut self) -> Option<&[u8]> {
        if self.dirty {
            self.dirty = false;
            Some(self.canvas.pixels())
        } else {
            None
        }
    }

    /// Resets the lazy yaw follow anchor on teleports or room jumps so the HUD snaps in front.
    pub fn snap_to_head(&mut self) {
        self.anchor_yaw = None;
    }

    /// Updates peripheral HUD placement (~`-21°` below horizon, tucking further down when pitching
    /// the head toward the floor) and re-renders RGBA8 pixels only when state changes.
    pub fn step(
        &mut self,
        dt: f32,
        views: &XrStereoViews,
        hud: &HudState,
        tracked: &TrackedHud,
        ride_progress: f32,
        suppressed: bool,
    ) {
        let eye_pos = (views.left.pose.position + views.right.pose.position) * 0.5;
        let gaze = views.left.pose.orientation * Vec3::NEG_Z;
        let flat = if gaze.y.abs() < 0.97 {
            gaze
        } else {
            views.left.pose.orientation * Vec3::Y * -gaze.y.signum()
        };
        let head_yaw = (-flat.x).atan2(-flat.z);
        let head_pitch = gaze.y.clamp(-1.0, 1.0).asin();
        let yaw = match self.anchor_yaw {
            Some(cur) => {
                let diff = wrap_angle(head_yaw - cur);
                if diff.abs() > 0.26 {
                    let rate = (dt * 6.5).clamp(0.0, 1.0);
                    wrap_angle(cur + diff * rate)
                } else {
                    cur
                }
            }
            None => head_yaw,
        };
        self.anchor_yaw = Some(yaw);

        // Anchor ~21.1 deg below horizon (1.35 m ahead, -0.52 m Y) and dip smoothly lower when
        // looking down past -12 deg so floor items never sit behind the HUD!
        let look_down_dip = ((head_pitch + 0.21).min(0.0) * 0.58).clamp(-0.34, 0.0);
        let flat_fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let center = eye_pos + flat_fwd * 1.35 + Vec3::Y * (-0.52 + look_down_dip);
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.35);
        self.pose = XrPose::new(center, rot);

        if suppressed {
            self.visible = false;
            return;
        }

        let key = HudKey::from_state(hud, tracked, ride_progress);
        self.visible = key.has_visible_content();
        if !self.visible {
            self.last_key = Some(key);
            return;
        }
        if self.last_key.as_ref() != Some(&key) {
            self.render(&key);
            self.last_key = Some(key);
            self.dirty = true;
        }
    }

    fn render(&mut self, key: &HudKey) {
        self.canvas.clear();
        let w = HUD_WIDTH_PX as f32;

        // 1. Top band: Interact Prompt + Hold Bar + Wheel-Turning Guide (`y = 6..74`), right where
        //    the lower peripheral glance lands while reaching for a fixture or item.
        self.render_prompt(key, w);

        // 2. Middle band: Stacked fading Toasts (`y = 80..150`) OR/AND Auto-hiding 4-Stop Strip.
        if key.show_strip {
            self.render_strip(key, w, 82.0);
        }
        if key.toast_count > 0 {
            let base_y = if key.show_strip { 166.0 } else { 88.0 };
            self.render_toasts(key, w, base_y);
        }

        // 3. Bottom peripheral strip: Objective (`fresh` vs quiet) + Carried Item chip + Then cue.
        if !key.show_strip || key.toast_count == 0 {
            let obj_y = if key.show_strip { 176.0 } else { 170.0 };
            self.render_objective(key, w, obj_y);
        }
        self.render_bottom_chips(key, w, 224.0);
    }

    fn render_prompt(&mut self, key: &HudKey, w: f32) {
        if key.prompt_verb.is_empty() && key.prompt_obj.is_empty() {
            return;
        }
        let text = if key.prompt_avail || key.prompt_reason.is_empty() {
            if key.prompt_obj.is_empty() {
                key.prompt_verb.to_uppercase()
            } else {
                format!("{}  {}", key.prompt_verb.to_uppercase(), key.prompt_obj)
            }
        } else if key.prompt_obj.is_empty() {
            key.prompt_reason.to_owned()
        } else {
            format!("{}  ·  {}", key.prompt_obj, key.prompt_reason)
        };

        let wheel_extra = if key.wheel.is_some() && key.prompt_avail {
            46.0
        } else {
            0.0
        };
        let cap_w = if key.prompt_avail { 68.0 } else { 0.0 };
        let txt_w = UiCanvas::measure_text(&self.font, &text, 16.0, 0.8);
        let pill_h = if key.wheel.is_some() && key.prompt_avail {
            64.0
        } else {
            46.0
        };
        let pill_w = (cap_w + txt_w + wheel_extra + 44.0).clamp(210.0, w - 48.0);
        let px = 0.5 * (w - pill_w);

        self.canvas
            .fill_rounded_rect([px, 8.0, pill_w, pill_h], 22.0, ENAMEL, 0.90);
        self.canvas.stroke_rounded_rect(
            [px, 8.0, pill_w, pill_h],
            22.0,
            1.5,
            if key.prompt_avail { BRASS } else { CREAM },
            if key.prompt_avail { 0.88 } else { 0.45 },
        );

        let mut tx = px + 20.0;
        if key.prompt_avail {
            self.canvas
                .fill_rounded_rect([tx, 18.0, 56.0, 24.0], 6.0, INK, 0.85);
            self.canvas
                .stroke_rounded_rect([tx, 18.0, 56.0, 24.0], 6.0, 1.1, BRASS, 0.78);
            self.canvas.draw_text_centered(
                &self.font,
                "GRAB",
                tx + 28.0,
                34.5,
                11.5,
                1.4,
                BRASS,
                0.98,
                false,
            );
            tx += 68.0;
        }
        self.canvas.draw_text(
            &self.font,
            &text,
            tx,
            36.0,
            16.0,
            0.8,
            if key.prompt_avail { CREAM } else { BRASS },
            0.98,
            false,
        );

        if let Some(wheel) = key.wheel.filter(|_| key.prompt_avail) {
            let way = match wheel.clockwise {
                Some(true) => "Hold & turn clockwise",
                Some(false) => "Hold & turn anticlockwise",
                None => "Hold & turn either way",
            };
            self.canvas
                .draw_text(&self.font, way, tx, 56.0, 12.5, 0.4, CREAM, 0.80, false);
            let (wx, wy, wr) = (px + pill_w - 30.0, 8.0 + 0.5 * pill_h, 14.0);
            self.canvas
                .stroke_circle(wx, wy, wr, 1.6, CREAM, if wheel.held { 0.85 } else { 0.45 });
            let ang = (f32::from(wheel.angle_step) / 24.0) * std::f32::consts::TAU;
            let (hx, hy) = (wx + ang.cos() * wr, wy - ang.sin() * wr);
            self.canvas.fill_circle(hx, hy, 4.0, CREAM, 0.98);
            self.canvas.stroke_circle(hx, hy, 4.0, 1.3, BRASS, 0.95);
        }

        if key.hold_step > 0 && key.prompt_avail {
            let frac = f32::from(key.hold_step) / 24.0;
            let bar_y = 8.0 + pill_h - 6.5;
            self.canvas
                .fill_rounded_rect([px + 18.0, bar_y, pill_w - 36.0, 3.5], 1.7, INK, 0.70);
            self.canvas.fill_rounded_rect(
                [px + 18.0, bar_y, (pill_w - 36.0) * frac, 3.5],
                1.7,
                VERDIGRIS,
                0.98,
            );
        }
    }
}

#[cfg(test)]
mod tests;
