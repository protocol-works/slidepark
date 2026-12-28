//! Canvas rendering helpers for the strip on [`super::VrHud`]: the 4 stops of the park, or the ten
//! reels of the film.

use slidepark::hud::strip::{self, CROOKED, REELS, has_reel, is_renamed, ride_offset};
use slidepark::hud_state::{Chapter, Phase, STOP_COUNT};

use super::canvas::{BRASS, CREAM, ENAMEL, INK, PASTED_SLIP, UiCanvas, VERDIGRIS};
use super::{HudKey, ROUNDEL_R, STEP_X, VrHud};

const REEL_NAMES: [&str; REELS as usize] = ["1", "2", "3", "4", "5", "6", "7", "8", "9", "10"];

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

        if key.chapter == Chapter::Summer {
            self.render_reels(key.reels, w, top_y, alpha);
            return;
        }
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

    /// In the summer of 1936 the strip counts the reels of the film instead: those that never got
    /// lost, those brought back, the latest of them in brass, and the gaps.
    fn render_reels(&mut self, back: u8, w: f32, top_y: f32, alpha: f32) {
        const STEP: f32 = 58.0;
        let x0 = 0.5 * (w - STEP * f32::from(REELS - 1));
        let cy = top_y + 32.0;
        for n in 1..=REELS {
            let cx = x0 + STEP * f32::from(n - 1);
            let has = has_reel(n, back);
            let latest = has && back > 0 && !has_reel(n + 1, back);
            if has {
                let tint = if latest { BRASS } else { CREAM };
                self.canvas.fill_circle(cx, cy, 13.0, tint, 0.94 * alpha);
                self.canvas.fill_circle(cx, cy, 3.4, INK, 0.9 * alpha);
                for hole in 0..5_u8 {
                    let turn = std::f32::consts::TAU * f32::from(hole) / 5.0;
                    let (y, x) = turn.sin_cos();
                    self.canvas
                        .fill_circle(cx + 8.0 * x, cy + 8.0 * y, 2.3, INK, 0.7 * alpha);
                }
            } else {
                self.canvas.stroke_circle(cx, cy, 12.5, 1.5, CREAM, 0.5 * alpha);
                self.canvas.draw_text_centered(
                    &self.font, "?", cx, cy + 5.0, 14.0, 0.0, CREAM, 0.85 * alpha, false,
                );
            }
            let (tint, strength) = match (latest, has) {
                (true, _) => (BRASS, 1.0),
                (false, true) => (CREAM, 0.9),
                (false, false) => (CREAM, 0.6),
            };
            self.canvas.draw_text_centered(
                &self.font,
                REEL_NAMES[usize::from(n - 1)],
                cx,
                top_y + 65.0,
                11.5,
                0.6,
                tint,
                strength * alpha,
                false,
            );
        }
    }
}
