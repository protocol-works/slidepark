//! Canvas rendering helpers for the 4-stop progress strip, stacked toasts, objective bar, and
//! carried-item / goggles chips on [`super::VrHud`].

use slidepark::hud::strip::{self, CROOKED, is_renamed, ride_offset};
use slidepark::hud_state::{Phase, STOP_COUNT};

use super::canvas::{BRASS, CREAM, ENAMEL, INK, PASTED_SLIP, UiCanvas, VERDIGRIS};
use super::{HudKey, ROUNDEL_R, STEP_X, VrHud};

impl VrHud {
    pub(super) fn render_strip(&mut self, key: &HudKey, w: f32, top_y: f32) {
        let alpha = f32::from(key.strip_fade_step) / 16.0;
        let riding = key.phase == Phase::Riding;
        self.canvas
            .fill_rounded_rect([46.0, top_y, w - 92.0, 78.0], 12.0, ENAMEL, 0.84 * alpha);
        self.canvas.stroke_rounded_rect(
            [46.0, top_y, w - 92.0, 78.0],
            12.0,
            1.3,
            BRASS,
            0.55 * alpha,
        );

        let x0 = w * 0.5 - 1.5 * STEP_X;
        let cy = top_y + 24.0;
        for i in 0..STOP_COUNT - 1 {
            let lx = x0 + i as f32 * STEP_X + ROUNDEL_R + 7.0;
            let len = STEP_X - 2.0 * (ROUNDEL_R + 7.0);
            if key.puzzles[i].solved {
                self.canvas.draw_hline(lx, cy, len, BRASS, 0.92 * alpha);
            } else {
                let dashes = 8;
                let dash_w = 7.0;
                let gap = (len - dash_w * dashes as f32) / (dashes - 1) as f32;
                for d in 0..dashes {
                    self.canvas.draw_hline(
                        lx + d as f32 * (dash_w + gap),
                        cy,
                        dash_w,
                        CREAM,
                        0.48 * alpha,
                    );
                }
            }
        }

        for (i, &crooked) in CROOKED.iter().enumerate() {
            let cx = x0 + i as f32 * STEP_X;
            let current = i == key.map_stop && !riding;
            let seen = key.seen[i];
            if current {
                self.canvas.fill_circle(cx, cy, ROUNDEL_R, CREAM, alpha);
                self.canvas
                    .stroke_circle(cx, cy, ROUNDEL_R, 2.0, BRASS, alpha);
                self.canvas.fill_circle(cx, cy, 3.6, ENAMEL, alpha);
            } else if seen {
                self.canvas
                    .fill_circle(cx, cy, ROUNDEL_R - 0.5, ENAMEL, 0.95 * alpha);
                self.canvas
                    .stroke_circle(cx, cy, ROUNDEL_R - 0.5, 1.8, CREAM, 0.90 * alpha);
                self.canvas.fill_circle(cx, cy, 3.0, VERDIGRIS, alpha);
            } else {
                self.canvas
                    .fill_circle(cx, cy, ROUNDEL_R - 1.0, ENAMEL, 0.72 * alpha);
                self.canvas
                    .stroke_circle(cx, cy, ROUNDEL_R - 1.0, 1.4, CREAM, 0.48 * alpha);
            }

            let (says, changing) = key.signs.read(i);
            if changing {
                self.canvas.draw_text_centered(
                    &self.font,
                    &says,
                    cx,
                    top_y + 52.0,
                    11.5,
                    1.5,
                    BRASS,
                    alpha,
                    true,
                );
            } else if is_renamed(i, key.signs.lost) {
                let sw = UiCanvas::measure_text(&self.font, &says, 11.0, 1.3) + 14.0;
                self.canvas.fill_tilted_rect(
                    [cx, top_y + 48.0, sw, 17.5],
                    crooked,
                    2.5,
                    PASTED_SLIP,
                    0.95 * alpha,
                );
                self.canvas.draw_text_centered(
                    &self.font,
                    &says,
                    cx,
                    top_y + 52.0,
                    11.0,
                    1.3,
                    INK,
                    0.96 * alpha,
                    false,
                );
            } else {
                let strength = if current {
                    0.98
                } else if seen {
                    0.78
                } else {
                    0.54
                };
                self.canvas.draw_text_centered(
                    &self.font,
                    &says,
                    cx,
                    top_y + 52.0,
                    11.5,
                    1.5,
                    CREAM,
                    strength * alpha,
                    true,
                );
            }

            let p = key.puzzles[i];
            if current && p.total > 1 {
                let pip_w = 9.0;
                let gap = 4.0;
                let total_w = p.total as f32 * pip_w + (p.total - 1) as f32 * gap;
                let mut px = cx - 0.5 * total_w;
                for n in 0..p.total {
                    let done = n < p.done;
                    self.canvas.fill_rounded_rect(
                        [px, top_y + 63.0, pip_w, 3.2],
                        1.5,
                        if done { VERDIGRIS } else { CREAM },
                        (if done { 0.98 } else { 0.34 }) * alpha,
                    );
                    px += pip_w + gap;
                }
            }
        }

        if riding {
            let progress = f32::from(key.ride_step) / 36.0;
            let [ox, oy] = ride_offset(key.zone_index, key.chapter, progress);
            let scale_x = STEP_X / strip::STEP;
            let rx = x0 + key.map_stop as f32 * STEP_X + ox * scale_x;
            let ry = cy + oy * 0.55;
            self.canvas.fill_circle(rx, ry, 5.2, CREAM, alpha);
            self.canvas.stroke_circle(rx, ry, 5.2, 1.6, BRASS, alpha);
        }
    }

    pub(super) fn render_toasts(&mut self, key: &HudKey, w: f32, top_y: f32) {
        let count = (key.toast_count as usize).min(2);
        for (idx, &(text, step)) in key.toasts.iter().take(count).enumerate() {
            let alpha = f32::from(step) / 16.0;
            let y = top_y + idx as f32 * 38.0;
            let tw = (UiCanvas::measure_text(&self.font, text, 14.5, 0.5) + 46.0)
                .clamp(160.0, w - 72.0);
            let tx = 0.5 * (w - tw);
            self.canvas
                .fill_rounded_rect([tx, y, tw, 33.0], 16.5, ENAMEL, 0.88 * alpha);
            self.canvas
                .stroke_rounded_rect([tx, y, tw, 33.0], 16.5, 1.1, BRASS, 0.52 * alpha);
            self.canvas
                .fill_circle(tx + 16.0, y + 16.5, 3.0, VERDIGRIS, alpha);
            self.canvas.draw_text(
                &self.font,
                text,
                tx + 28.0,
                y + 22.0,
                14.5,
                0.5,
                CREAM,
                alpha,
                false,
            );
        }
    }

    pub(super) fn render_objective(&mut self, key: &HudKey, w: f32, y: f32) {
        if key.objective.is_empty() {
            return;
        }
        if key.fresh_objective {
            let obj_w = UiCanvas::measure_text(&self.font, key.objective, 16.0, 0.4);
            let box_w = (obj_w + 132.0).clamp(260.0, w - 64.0);
            let bx = 0.5 * (w - box_w);
            self.canvas
                .fill_rounded_rect([bx, y, box_w, 42.0], 10.0, INK, 0.72);
            self.canvas
                .stroke_rounded_rect([bx, y, box_w, 42.0], 10.0, 1.0, BRASS, 0.42);
            self.canvas.draw_text(
                &self.font,
                "OBJECTIVE",
                bx + 16.0,
                y + 26.0,
                10.5,
                2.0,
                BRASS,
                0.96,
                false,
            );
            self.canvas
                .draw_line([bx + 104.0, y + 11.0], [bx + 104.0, y + 31.0], 1.2, BRASS, 0.45);
            self.canvas.draw_text(
                &self.font,
                key.objective,
                bx + 116.0,
                y + 26.5,
                16.0,
                0.4,
                CREAM,
                0.98,
                true,
            );
        } else {
            self.canvas.draw_text_centered(
                &self.font,
                key.objective,
                w * 0.5,
                y + 26.0,
                14.5,
                0.4,
                CREAM,
                0.76,
                true,
            );
        }
    }

    pub(super) fn render_bottom_chips(&mut self, key: &HudKey, w: f32, y: f32) {
        let mut chips: [Option<(String, [u8; 3])>; 2] = [None, None];
        let mut n = 0;
        if let Some(item) = key.carrying {
            chips[n] = Some((
                format!("CARRYING: {}  ·  RELEASE TO DROP / THROW", item.to_uppercase()),
                CREAM,
            ));
            n += 1;
        }
        if key.now_reminder {
            chips[n] = Some((String::from("Y / TEMPLE  ·  THEN"), VERDIGRIS));
            n += 1;
        }
        if n == 0 {
            return;
        }
        let gap = 12.0;
        let mut widths = [0.0_f32; 2];
        let mut total = 0.0_f32;
        for i in 0..n {
            if let Some((ref label, _)) = chips[i] {
                widths[i] = UiCanvas::measure_text(&self.font, label, 12.5, 1.3) + 28.0;
                total += widths[i];
            }
        }
        total += gap * (n.saturating_sub(1) as f32);
        let mut cx = 0.5 * (w - total);
        for i in 0..n {
            if let Some((ref label, col)) = chips[i] {
                let cw = widths[i];
                self.canvas
                    .fill_rounded_rect([cx, y, cw, 32.0], 16.0, ENAMEL, 0.88);
                self.canvas
                    .stroke_rounded_rect([cx, y, cw, 32.0], 16.0, 1.2, BRASS, 0.65);
                self.canvas.draw_text_centered(
                    &self.font,
                    label,
                    cx + 0.5 * cw,
                    y + 21.0,
                    12.5,
                    1.3,
                    col,
                    0.96,
                    false,
                );
                cx += cw + gap;
            }
        }
    }
}
