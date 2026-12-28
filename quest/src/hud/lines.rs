//! The lines of text on [`super::VrHud`]: toasts, the objective, how something is done by hand, and
//! the chips along the bottom. A line that is too long for the panel goes on in a second one.

use super::canvas::{BRASS, CREAM, ENAMEL, INK, UiCanvas, UiFont, VERDIGRIS};
use super::{HudKey, VrHud};

/// Most lines one text takes.
const MOST: usize = 2;
/// Room between two blocks of the stack, in pixels.
pub(super) const GAP: f32 = 6.0;
/// Height of a toast of one line, and what a second line adds.
const TOAST: (f32, f32) = (33.0, 19.0);

/// `text` in as few lines of at most `width` pixels as it takes, broken where they come out most
/// even. The second one is `""` if there is only one.
pub(super) fn wrap<'a>(
    font: &UiFont,
    text: &'a str,
    size: f32,
    tracking: f32,
    width: f32,
) -> [&'a str; MOST] {
    let wide = |part: &str| UiCanvas::measure_text(font, part, size, tracking);
    if wide(text) <= width {
        return [text, ""];
    }
    text.match_indices(' ')
        .map(|(at, _)| (&text[..at], &text[at + 1..]))
        .min_by(|a, b| {
            let longest = |(one, two): (&str, &str)| wide(one).max(wide(two));
            longest(*a).total_cmp(&longest(*b))
        })
        .map_or([text, ""], |(one, two)| [one, two])
}

/// The widest of `lines`, and how many there are.
fn extent(font: &UiFont, lines: [&str; MOST], size: f32, tracking: f32) -> (f32, usize) {
    let count = lines.iter().filter(|line| !line.is_empty()).count();
    let width = (lines.iter())
        .map(|line| UiCanvas::measure_text(font, line, size, tracking))
        .fold(0.0, f32::max);
    (width, count)
}

impl VrHud {
    /// The toasts from `top` down, as many as there is room for above `bottom`: the newest, for they
    /// are the ones that are about what the player has just done.
    pub(super) fn render_toasts(&mut self, key: &HudKey, w: f32, top: f32, bottom: f32) {
        let count = key.toast_count as usize;
        let mut shown = [("", 0_u8, ["", ""], 0.0_f32, 0.0_f32); MOST];
        let (mut n, mut room) = (0, bottom - top);
        for &(text, step) in key.toasts[..count].iter().rev().take(MOST) {
            let lines = wrap(&self.font, text, 14.5, 0.5, w - 118.0);
            let (width, rows) = extent(&self.font, lines, 14.5, 0.5);
            let height = TOAST.0 + TOAST.1 * rows.saturating_sub(1) as f32;
            if height > room {
                break;
            }
            shown[n] = (text, step, lines, width, height);
            (n, room) = (n + 1, room - height - GAP);
        }
        let mut y = top;
        for &(_, step, lines, width, height) in shown[..n].iter().rev() {
            let alpha = f32::from(step) / 16.0;
            let tw = (width + 46.0).clamp(160.0, w - 72.0);
            let tx = 0.5 * (w - tw);
            self.canvas
                .fill_rounded_rect([tx, y, tw, height], 16.5, ENAMEL, 0.88 * alpha);
            self.canvas
                .stroke_rounded_rect([tx, y, tw, height], 16.5, 1.1, BRASS, 0.52 * alpha);
            self.canvas
                .fill_circle(tx + 16.0, y + 0.5 * height, 3.0, VERDIGRIS, alpha);
            for (row, line) in lines.iter().enumerate() {
                let ty = y + 22.0 + TOAST.1 * row as f32;
                self.canvas.draw_text(
                    &self.font, line, tx + 28.0, ty, 14.5, 0.5, CREAM, alpha, false,
                );
            }
            y += height + GAP;
        }
    }

    /// The objective, on top of whatever is at `bottom`. Returns where it begins.
    pub(super) fn render_objective(&mut self, key: &HudKey, w: f32, bottom: f32) -> f32 {
        if key.objective.is_empty() {
            return bottom;
        }
        if !key.fresh_objective {
            let lines = wrap(&self.font, key.objective, 14.5, 0.4, w - 64.0);
            let (_, rows) = extent(&self.font, lines, 14.5, 0.4);
            let top = bottom - 8.0 - 19.0 * rows as f32;
            for (row, line) in lines.iter().enumerate() {
                self.canvas.draw_text_centered(
                    &self.font,
                    line,
                    w * 0.5,
                    top + 16.0 + 19.0 * row as f32,
                    14.5,
                    0.4,
                    CREAM,
                    0.80,
                    true,
                );
            }
            return top;
        }
        self.captioned("OBJECTIVE", BRASS, key.objective, w, bottom)
    }

    /// How something is done that the player has not done yet, on top of whatever is at `bottom`.
    /// Returns where it begins.
    pub(super) fn render_lesson(&mut self, key: &HudKey, w: f32, bottom: f32) -> f32 {
        match key.lesson {
            Some(lesson) => self.captioned("BY HAND", VERDIGRIS, lesson, w, bottom),
            None => bottom,
        }
    }

    /// `text` in a box of its own with a `caption` before it, on top of whatever is at `bottom`.
    /// Returns where it begins.
    fn captioned(
        &mut self,
        caption: &str,
        tint: [u8; 3],
        text: &str,
        w: f32,
        bottom: f32,
    ) -> f32 {
        const SIZE: f32 = 15.5;
        let lines = wrap(&self.font, text, SIZE, 0.4, w - 64.0 - 132.0);
        let (width, rows) = extent(&self.font, lines, SIZE, 0.4);
        let height = 18.0 + 20.0 * rows as f32;
        let y = bottom - height;
        let box_w = (width + 132.0).clamp(260.0, w - 48.0);
        let bx = 0.5 * (w - box_w);
        self.canvas
            .fill_rounded_rect([bx, y, box_w, height], 10.0, INK, 0.74);
        self.canvas
            .stroke_rounded_rect([bx, y, box_w, height], 10.0, 1.0, tint, 0.46);
        let middle = y + 0.5 * height;
        self.canvas.draw_text(
            &self.font,
            caption,
            bx + 16.0,
            middle + 4.0,
            10.5,
            2.0,
            tint,
            0.96,
            false,
        );
        self.canvas.draw_line(
            [bx + 104.0, y + 9.0],
            [bx + 104.0, y + height - 9.0],
            1.2,
            tint,
            0.45,
        );
        for (row, line) in lines.iter().enumerate() {
            self.canvas.draw_text(
                &self.font,
                line,
                bx + 116.0,
                y + 24.0 + 20.0 * row as f32,
                SIZE,
                0.4,
                CREAM,
                0.98,
                true,
            );
        }
        y
    }

    /// What is carried and how to switch the goggles, on top of `bottom`. Returns where they begin.
    pub(super) fn render_bottom_chips(&mut self, key: &HudKey, w: f32, bottom: f32) -> f32 {
        let mut chips: [Option<(String, [u8; 3])>; 2] = [None, None];
        let mut n = 0;
        if let Some(item) = key.carrying {
            let item = item.to_uppercase();
            chips[n] = Some((
                format!("CARRYING: {item}  ·  LET GO TO DROP / THROW"),
                CREAM,
            ));
            n += 1;
        }
        if let Some(year) = key.goggles {
            chips[n] = Some((format!("Y / BROW  ·  {year}"), VERDIGRIS));
            n += 1;
        }
        if n == 0 {
            return bottom;
        }
        let gap = 12.0;
        let y = bottom - 32.0;
        let mut widths = [0.0_f32; 2];
        let mut total = 0.0_f32;
        for (width, chip) in widths.iter_mut().zip(&chips) {
            if let Some((label, _)) = chip {
                *width = UiCanvas::measure_text(&self.font, label, 12.5, 1.3) + 28.0;
                total += *width;
            }
        }
        total += gap * (n.saturating_sub(1) as f32);
        let mut cx = 0.5 * (w - total);
        for (cw, chip) in widths.into_iter().zip(&chips) {
            if let Some((label, col)) = chip {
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
                    *col,
                    0.96,
                    false,
                );
                cx += cw + gap;
            }
        }
        y
    }
}
