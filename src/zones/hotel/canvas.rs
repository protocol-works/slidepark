//! The grand staircase, as far as it was ever built: paint on canvas.

use relic::prelude::*;

use super::kit::hash;

/// Pixels across and down.
const SIZE: (u32, u32) = (768, 1024);

/// A flight of marble stairs with a runner, seen from the foot of it, by a scene painter in a hurry.
pub fn stairs() -> Texture2D {
    let (w, h) = SIZE;
    let mut pixels = Vec::with_capacity((w * h * 4) as usize);
    for py in 0..h {
        for px in 0..w {
            let (x, y) = (px as f32 / w as f32 - 0.5, py as f32 / h as f32);
            let mut colour = picture(x, y);
            // Brush strokes and the weave of the canvas.
            let stroke = hash(px / 5 + (py / 37) * 977, 41) * 0.09 + hash(px + py * w, 42) * 0.05;
            let weave = 0.02 * f32::from(u8::from((px / 2 + py / 2) % 2 == 0));
            colour = colour.map(|c| c * (0.90 + stroke + weave));
            pixels.extend(colour.map(|c| (c * 255.0).clamp(0.0, 255.0) as u8));
            pixels.push(255);
        }
    }
    Texture2D::from_rgba8(w, h, pixels)
}

/// A hand's breadth of the pleats of a lampshade: five folds, dark where they go in.
pub fn folds() -> Texture2D {
    const ACROSS: u32 = 160;
    const DOWN: u32 = 4;
    let mut pixels = Vec::with_capacity((ACROSS * DOWN * 4) as usize);
    for _ in 0..DOWN {
        for px in 0..ACROSS {
            let fold = (px as f32 / ACROSS as f32 * 5.0).fract();
            // Round on the outside, and a sharp crease between two of them.
            let out = (1.0 - (2.0 * fold - 1.0).powi(2)).max(0.0).sqrt();
            let c = (0.34 + 0.66 * out) * 255.0;
            pixels.extend([c, c * 0.97, c * 0.90].map(|c| c as u8));
            pixels.push(255);
        }
    }
    Texture2D::from_rgba8(ACROSS, DOWN, pixels)
}

/// The colour at `x` from the middle (half to either side) and `y` down.
fn picture(x: f32, y: f32) -> [f32; 3] {
    // The flight narrows towards its top, where there is a landing with a window.
    let top = 0.24;
    let mix = |a: [f32; 3], b: [f32; 3], k: f32| {
        [0, 1, 2].map(|i| a[i] + (b[i] - a[i]) * k.clamp(0.0, 1.0))
    };
    let wall = mix(
        [0.66, 0.60, 0.50],
        [0.36, 0.31, 0.26],
        (y - 0.1) * 0.6 + x.abs(),
    );
    if y < top {
        let arch = (x / 0.13).powi(2) + ((y - 0.13).min(0.0) / 0.10).powi(2);
        if arch < 1.0 && y < top - 0.01 {
            let bar = (x / 0.043).rem_euclid(1.0) < 0.12 || (y / 0.05).rem_euclid(1.0) < 0.12;
            return if bar {
                [0.35, 0.31, 0.27]
            } else {
                [0.95, 0.92, 0.80]
            };
        }
        if arch < 1.35 && y < top - 0.005 {
            return [0.82, 0.77, 0.67];
        }
        return wall;
    }
    let down = (y - top) / (1.0 - top);
    let half = 0.14 + 0.30 * down;
    let side = x / half;
    if side.abs() > 1.0 {
        // The rail on its balusters, up either side.
        let out = x.abs() - half;
        let rise = 0.055 + 0.105 * down;
        if out < 0.012 + 0.02 * down {
            return [0.78, 0.73, 0.64];
        }
        let post = ((down * down * 0.6 + down) * 21.0).rem_euclid(1.0);
        if out < rise && post < 0.5 {
            return mix([0.86, 0.81, 0.72], [0.42, 0.37, 0.31], post * 2.0);
        }
        return wall;
    }
    // Steps get higher towards us.
    let n = 17.0;
    let along = down.powf(0.72) * n;
    let step = along.fract();
    let riser = step > 0.42;
    let lit = if riser {
        0.52 + 0.1 * (1.0 - step)
    } else {
        0.96
    };
    let edge = if (0.38..0.46).contains(&step) {
        0.6
    } else {
        1.0
    };
    let shade = lit * edge * (0.82 + 0.18 * down) * (1.0 - 0.25 * side.max(0.0));
    if side.abs() < 0.52 {
        let border = side.abs() > 0.45;
        let red = if border {
            [0.80, 0.62, 0.30]
        } else {
            [0.62, 0.12, 0.12]
        };
        return red.map(|c| c * shade);
    }
    [0.90, 0.85, 0.75].map(|c| c * shade)
}
