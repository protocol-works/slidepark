//! In-VR floating HUD surface (`XrCompositionLayerQuad` RGBA8 source) driven by
//! [`slidepark::hud_state::HudState`] and styled in Slidepark's 1930s enamel-and-brass signage
//! palette (`Inter-SemiBold.ttf` signed-distance-field glyphs).

pub(crate) mod canvas;

use std::sync::Arc;

use relic::prelude::*;
use relic_xr::{XrPose, XrStereoViews};
use slidepark::goggles::Viewer;
use slidepark::hud::strip::forgotten;
use slidepark::hud_state::{Chapter, HudState, Phase, STOP_COUNT};
use slidepark::script::wrap_angle;

pub use canvas::UiFont;
use canvas::{AMBER_1988, BRASS, CREAM, ENAMEL, INK, PASTED_SLIP, UiCanvas, VERDIGRIS};

/// Width of the floating VR HUD quad texture in pixels.
pub const HUD_WIDTH_PX: u32 = 768;
/// Height of the floating VR HUD quad texture in pixels.
pub const HUD_HEIGHT_PX: u32 = 240;
/// Physical width of the floating VR HUD quad in metres.
pub const HUD_WIDTH_M: f32 = 0.60;
/// Physical height of the floating VR HUD quad in metres.
pub const HUD_HEIGHT_M: f32 = HUD_WIDTH_M * (HUD_HEIGHT_PX as f32 / HUD_WIDTH_PX as f32);

const STOP_NAMES: [&str; STOP_COUNT] = ["OBSERVATORY", "GREENHOUSE", "CINEMA", "DEPOT"];
const FORGOTTEN_ORDER: [usize; STOP_COUNT - 1] = [2, 3, 0];

#[derive(Clone, Debug, PartialEq, Eq)]
struct HudKey {
    phase: Phase,
    title_step: u8,
    zone_index: usize,
    zone_name: &'static str,
    chapter: Chapter,
    depth: u8,
    objective: &'static str,
    prompt_verb: &'static str,
    prompt_obj: &'static str,
    prompt_avail: bool,
    prompt_reason: &'static str,
    hold_step: u8,
    carrying: Option<&'static str>,
    solved: [bool; STOP_COUNT],
    viewer: Viewer,
    quiet: bool,
    bare: bool,
    toast_text: &'static str,
    toast_step: u8,
}

impl HudKey {
    fn from_state(hud: &HudState) -> Self {
        let (prompt_verb, prompt_obj, prompt_avail, prompt_reason, hold_step) = match hud.prompt {
            Some(p) => (
                p.verb,
                p.object,
                p.available,
                p.reason,
                (p.hold.clamp(0.0, 1.0) * 24.0).round() as u8,
            ),
            None => ("", "", false, "", 0),
        };
        let (toast_text, toast_step) = match hud.toasts.last() {
            Some(t) => {
                let fade_in = (t.age / 0.25).clamp(0.0, 1.0);
                let fade_out = ((t.ttl - t.age) / 0.6).clamp(0.0, 1.0);
                let alpha = fade_in.min(fade_out);
                (t.text, (alpha * 16.0).round() as u8)
            }
            None => ("", 0),
        };
        Self {
            phase: hud.phase,
            title_step: (hud.title_fade.clamp(0.0, 1.0) * 16.0).round() as u8,
            zone_index: hud.zone_index,
            zone_name: hud.zone_name,
            chapter: hud.chapter,
            depth: hud.depth,
            objective: hud.objective,
            prompt_verb,
            prompt_obj,
            prompt_avail,
            prompt_reason,
            hold_step,
            carrying: hud.carrying,
            solved: hud.puzzles.map(|p| p.solved),
            viewer: hud.viewer,
            quiet: hud.quiet,
            bare: hud.bare,
            toast_text,
            toast_step,
        }
    }

    fn has_visible_content(&self) -> bool {
        if self.bare {
            return false;
        }
        match self.phase {
            Phase::Title | Phase::Starting => self.title_step > 0,
            Phase::Playing | Phase::Riding => {
                let show_strip = !self.quiet && self.chapter != Chapter::Home;
                show_strip
                    || !self.objective.is_empty()
                    || !self.prompt_verb.is_empty()
                    || self.carrying.is_some()
                    || self.viewer != Viewer::None
                    || (self.toast_step > 0 && !self.toast_text.is_empty())
            }
        }
    }
}

/// Floating VR HUD controller and RGBA8 compositor quad surface.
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
    /// Creates a VR HUD backed by `font`.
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

    /// Local reference-space pose of the floating HUD quad.
    pub const fn pose(&self) -> XrPose {
        self.pose
    }

    /// Current premultiplied RGBA8 pixel buffer.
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

    /// Updates HUD placement in tracking space from `views` and re-renders the RGBA8 surface only
    /// if `hud` changed. Pass `suppressed = true` while the Left-Menu Settings panel is open.
    pub fn step(&mut self, dt: f32, views: &XrStereoViews, hud: &HudState, suppressed: bool) {
        let eye_pos = (views.left.pose.position + views.right.pose.position) * 0.5;
        let fwd = views.left.pose.orientation * Vec3::NEG_Z;
        let head_yaw = (-fwd.x).atan2(-fwd.z);
        let yaw = match self.anchor_yaw {
            Some(cur) => {
                let diff = wrap_angle(head_yaw - cur);
                if diff.abs() > 0.28 {
                    let rate = (dt * 6.5).clamp(0.0, 1.0);
                    wrap_angle(cur + diff * rate)
                } else {
                    cur
                }
            }
            None => head_yaw,
        };
        self.anchor_yaw = Some(yaw);

        let flat_fwd = Vec3::new(-yaw.sin(), 0.0, -yaw.cos());
        let center = eye_pos + flat_fwd * 1.32 + Vec3::Y * -0.27;
        let rot = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-0.22);
        self.pose = XrPose::new(center, rot);

        if suppressed {
            self.visible = false;
            return;
        }

        let key = HudKey::from_state(hud);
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
        if matches!(key.phase, Phase::Title | Phase::Starting) {
            let alpha = f32::from(key.title_step) / 16.0;
            self.canvas
                .fill_rounded_rect([104.0, 44.0, w - 208.0, 142.0], 14.0, ENAMEL, 0.88 * alpha);
            self.canvas.stroke_rounded_rect(
                [104.0, 44.0, w - 208.0, 142.0],
                14.0,
                1.6,
                BRASS,
                0.78 * alpha,
            );
            self.canvas.draw_text_centered(
                &self.font,
                "SLIDEPARK",
                w * 0.5,
                104.0,
                34.0,
                7.5,
                CREAM,
                alpha,
                true,
            );
            self.canvas
                .draw_hline(210.0, 122.0, w - 420.0, BRASS, 0.65 * alpha);
            self.canvas.draw_text_centered(
                &self.font,
                "PRESS A OR TRIGGER TO BEGIN",
                w * 0.5,
                156.0,
                15.0,
                2.4,
                BRASS,
                0.95 * alpha,
                false,
            );
            return;
        }

        let show_strip = !key.quiet && key.chapter != Chapter::Home;
        if show_strip || !key.objective.is_empty() {
            self.canvas
                .fill_rounded_rect([28.0, 10.0, w - 56.0, 88.0], 12.0, ENAMEL, 0.84);
            self.canvas
                .stroke_rounded_rect([28.0, 10.0, w - 56.0, 88.0], 12.0, 1.3, BRASS, 0.52);
            if show_strip {
                let lost = forgotten((key.chapter, key.depth));
                let step_x = 156.0_f32;
                let x0 = w * 0.5 - 1.5 * step_x;
                let cy = 32.0;
                for i in 0..STOP_COUNT - 1 {
                    let c = if key.solved[i] { BRASS } else { VERDIGRIS };
                    let a = if key.solved[i] { 0.85 } else { 0.30 };
                    self.canvas
                        .draw_hline(x0 + i as f32 * step_x + 12.0, cy, step_x - 24.0, c, a);
                }
                for (i, &orig_name) in STOP_NAMES.iter().enumerate() {
                    let cx = x0 + i as f32 * step_x;
                    let current = key.zone_index == i;
                    if current {
                        self.canvas.fill_circle(cx, cy, 7.5, CREAM, 0.96);
                        self.canvas.stroke_circle(cx, cy, 7.5, 1.8, BRASS, 0.95);
                    } else if key.solved[i] {
                        self.canvas.fill_circle(cx, cy, 6.0, VERDIGRIS, 0.85);
                    } else {
                        self.canvas.stroke_circle(cx, cy, 6.0, 1.5, BRASS, 0.55);
                    }
                    let is_renamed = FORGOTTEN_ORDER
                        .iter()
                        .take(usize::from(lost))
                        .any(|&s| s == i);
                    let stop_label = if is_renamed {
                        STOP_NAMES[1]
                    } else {
                        orig_name
                    };
                    if is_renamed {
                        self.canvas.fill_rounded_rect(
                            [cx - 56.0, 43.0, 112.0, 18.0],
                            3.0,
                            PASTED_SLIP,
                            0.95,
                        );
                        self.canvas.draw_text_centered(
                            &self.font,
                            stop_label,
                            cx,
                            56.5,
                            11.5,
                            1.4,
                            INK,
                            0.95,
                            false,
                        );
                    } else {
                        let col = if current { CREAM } else { BRASS };
                        self.canvas.draw_text_centered(
                            &self.font,
                            stop_label,
                            cx,
                            56.5,
                            11.5,
                            1.5,
                            col,
                            if current { 0.98 } else { 0.78 },
                            false,
                        );
                    }
                }
            }
            if !key.objective.is_empty() {
                let y = if show_strip { 84.0 } else { 60.0 };
                self.canvas.draw_text_centered(
                    &self.font,
                    key.objective,
                    w * 0.5,
                    y,
                    16.0,
                    0.5,
                    CREAM,
                    0.96,
                    true,
                );
            }
        }

        if !key.prompt_verb.is_empty() {
            let text = if key.prompt_avail || key.prompt_reason.is_empty() {
                if key.prompt_obj.is_empty() {
                    key.prompt_verb.to_uppercase()
                } else {
                    format!("{} {}", key.prompt_verb, key.prompt_obj).to_uppercase()
                }
            } else {
                key.prompt_reason.to_owned()
            };
            let pill_w = (UiCanvas::measure_text(&self.font, &text, 16.5, 1.2) + 56.0)
                .clamp(220.0, w - 80.0);
            let px = 0.5 * (w - pill_w);
            self.canvas
                .fill_rounded_rect([px, 108.0, pill_w, 46.0], 23.0, ENAMEL, 0.90);
            self.canvas.stroke_rounded_rect(
                [px, 108.0, pill_w, 46.0],
                23.0,
                1.5,
                if key.prompt_avail { BRASS } else { VERDIGRIS },
                if key.prompt_avail { 0.85 } else { 0.40 },
            );
            if key.hold_step > 0 {
                let frac = f32::from(key.hold_step) / 24.0;
                self.canvas.fill_rounded_rect(
                    [px + 6.0, 146.0, (pill_w - 12.0) * frac, 4.0],
                    2.0,
                    BRASS,
                    0.95,
                );
            }
            self.canvas.draw_text_centered(
                &self.font,
                &text,
                w * 0.5,
                137.0,
                16.5,
                1.2,
                if key.prompt_avail { CREAM } else { BRASS },
                if key.prompt_avail { 0.98 } else { 0.72 },
                false,
            );
        }

        if key.toast_step > 0 && !key.toast_text.is_empty() {
            let alpha = f32::from(key.toast_step) / 16.0;
            let tw = (UiCanvas::measure_text(&self.font, key.toast_text, 15.5, 0.6) + 44.0)
                .clamp(180.0, w - 80.0);
            let tx = 0.5 * (w - tw);
            self.canvas
                .fill_rounded_rect([tx, 166.0, tw, 38.0], 10.0, INK, 0.86 * alpha);
            self.canvas
                .stroke_rounded_rect([tx, 166.0, tw, 38.0], 10.0, 1.2, VERDIGRIS, 0.65 * alpha);
            self.canvas.draw_text_centered(
                &self.font,
                key.toast_text,
                w * 0.5,
                191.0,
                15.5,
                0.6,
                CREAM,
                alpha,
                false,
            );
        } else {
            let mut chips: Vec<(String, [u8; 3])> = Vec::new();
            if let Some(item) = key.carrying {
                chips.push((format!("CARRYING: {}", item.to_uppercase()), CREAM));
            }
            match key.viewer {
                Viewer::None => {}
                Viewer::Now => chips.push(("TODAY · TEMPLE / Y FOR 1988".to_owned(), VERDIGRIS)),
                Viewer::Then => chips.push(("AUGUST 1988 · GOGGLES ON".to_owned(), AMBER_1988)),
            }
            if !chips.is_empty() {
                let gap = 14.0;
                let widths: Vec<f32> = chips
                    .iter()
                    .map(|(t, _)| UiCanvas::measure_text(&self.font, t, 13.0, 1.4) + 28.0)
                    .collect();
                let total: f32 =
                    widths.iter().sum::<f32>() + gap * (chips.len().saturating_sub(1) as f32);
                let mut cx = 0.5 * (w - total);
                for ((label, col), cw) in chips.into_iter().zip(widths) {
                    self.canvas
                        .fill_rounded_rect([cx, 168.0, cw, 32.0], 16.0, ENAMEL, 0.86);
                    self.canvas
                        .stroke_rounded_rect([cx, 168.0, cw, 32.0], 16.0, 1.2, col, 0.72);
                    self.canvas.draw_text_centered(
                        &self.font,
                        &label,
                        cx + 0.5 * cw,
                        189.0,
                        13.0,
                        1.4,
                        col,
                        0.96,
                        false,
                    );
                    cx += cw + gap;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slidepark::files::Files;
    use slidepark::hud_state::Prompt;

    #[test]
    fn vr_hud_caches_unchanged_frames_and_renders_sdf_glyphs() {
        let files = Files::disk("../assets");
        let font = UiFont::load(&files);
        let mut hud_ui = VrHud::new(font);
        let views = XrStereoViews::default();
        let mut state = HudState {
            phase: Phase::Playing,
            zone_index: 0,
            zone_name: "Observatory",
            objective: "Open the slide",
            prompt: Some(Prompt {
                verb: "Pick up",
                object: "handwheel",
                available: true,
                reason: "",
                hold: 0.0,
                wheel: None,
            }),
            viewer: Viewer::Then,
            ..HudState::default()
        };

        hud_ui.step(1.0 / 80.0, &views, &state, false);
        assert!(hud_ui.is_visible());
        let first = hud_ui.take_dirty_pixels().expect("initial dirty upload");
        assert!(first.iter().any(|&b| b > 0), "expected non-empty RGBA8 HUD");

        hud_ui.step(1.0 / 80.0, &views, &state, false);
        assert!(hud_ui.take_dirty_pixels().is_none());

        hud_ui.step(1.0 / 80.0, &views, &state, true);
        assert!(!hud_ui.is_visible());

        state.bare = true;
        hud_ui.step(1.0 / 80.0, &views, &state, false);
        assert!(!hud_ui.is_visible());
    }
}
