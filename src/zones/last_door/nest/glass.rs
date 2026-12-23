//! The glass of the large panes.

use relic::prelude::*;

/// Rolled glass with a lamp behind it: calm, with shallow ripples that run every way, a few seeds in it, and darker only
/// along the lead.
pub(super) fn rolled() -> Texture2D {
    const SIDE: u32 = 256;
    let mut texels = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for y in 0..SIDE {
        for x in 0..SIDE {
            let (u, v) = (x as f32 / SIDE as f32, y as f32 / SIDE as f32);
            let ripple = (u * 23.0 + 2.1 * (v * 17.0).sin()).sin() * 0.40
                + (v * 31.0 + 1.7 * (u * 13.0 + 1.0).sin()).sin() * 0.35
                + ((u + v) * 47.0 + 1.3 * (v * 29.0).cos()).sin() * 0.25;
            // Across it there is lead at both ends and one in the middle, along it the light is even.
            let lead = (u.min(1.0 - u) * 16.0).min(1.0).powf(0.7);
            let fold = 0.86 + 0.14 * ((u - 0.5).abs() * 14.0).min(1.0);
            let seed = (x * 193 + y * 389 + (x * y) % 71) % 977 == 0;
            let light = lead * fold * (0.80 + 0.10 * ripple) + if seed { 0.12 } else { 0.0 };
            let texel = ((light + 0.012).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([texel, texel, texel, 255]);
        }
    }
    Texture2D::from_rgba8(SIDE, SIDE, texels)
}
