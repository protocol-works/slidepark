//! The glass of the petals in the depot, by night: a lamp hangs behind the middle of each, so that it is hot there and
//! nearly dark along the lead, and one vein goes up through it.

use relic::prelude::*;

/// How bright it is along the lead, where it is brightest.
const RIM: f32 = 0.12;

/// The light in a petal, as [`crate::vision::Stuff`] has its picture: from tip to tip.
pub fn lit() -> Texture2D {
    const WIDE: u32 = 128;
    const HIGH: u32 = 256;
    let wave = |x: f32, y: f32| (x * 9.0 + 2.1 * (y * 2.7).sin()).sin() * 0.6 + (x * 23.0 - y * 5.0 + 1.5 * (y * 7.0).sin()).sin() * 0.4;
    let mut texels = Vec::with_capacity((WIDE * HIGH * 4) as usize);
    for y in 0..HIGH {
        for x in 0..WIDE {
            let u = (x as f32 + 0.5) / WIDE as f32 * 2.0 - 1.0;
            let v = (y as f32 + 0.5) / HIGH as f32 * 2.0 - 1.0;
            let half = (1.0 - v * v).max(0.02);
            let across = (u / half).clamp(-1.0, 1.0);
            let lamp = (-(across * across * 2.4 + (v + 0.10).powi(2) * 2.6)).exp();
            // The vein bends a little, and thins out towards the tip.
            let off = (u - 0.05 * (v * 2.6).sin()).abs() * 14.0 / (1.15 - 0.6 * v.abs());
            let vein = 1.0 - 0.62 * (-off * off).exp() * (1.0 - v * v);
            let light = (RIM + (1.0 - RIM) * lamp) * (0.92 + 0.14 * wave(u * 1.3, v)) * vein;
            // Hot glass loses its colour, a little.
            let pale = 0.16 * lamp.powi(4);
            let texel = ((light + pale).clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([texel, texel, texel, 255]);
        }
    }
    Texture2D::from_rgba8(WIDE, HIGH, texels)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_is_hot_in_the_middle_and_nearly_dark_along_the_lead() {
        let picture = lit();
        let at = |x: usize, y: usize| (f32::from(picture.rgba()[(y * 128 + x) * 4]) / 255.0).powf(2.2);
        assert!(at(78, 115) > 0.75, "{}", at(78, 115));
        assert!(at(2, 128) < 0.3 && at(64, 6) < 0.35, "{} {}", at(2, 128), at(64, 6));
    }
}
