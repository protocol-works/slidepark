//! Normal maps from height maps, and the one pixel fix-up for OpenGL-style normal maps.

use relic::prelude::*;

/// Derives a tangent-space normal map from a height (or any greyscale) image.
///
/// Brighter is higher. `strength` scales the slopes: `1.0` is gentle, `4.0` is deep relief. The
/// filter is a 3x3 Sobel that wraps at the edges, so a tiling height map gives a tiling normal
/// map. The result is flagged linear and keeps the source's wrap mode, filter and anisotropy.
pub fn normal_from_height(height: &Texture2D, strength: f32) -> Texture2D {
    let (w, h) = (height.width() as usize, height.height() as usize);
    let src = height.rgba();
    // Rec. 709 luma of the stored bytes, 0..1.
    let luma: Vec<f32> = src
        .as_chunks::<4>()
        .0
        .iter()
        .map(|p| {
            (0.2126 * f32::from(p[0]) + 0.7152 * f32::from(p[1]) + 0.0722 * f32::from(p[2])) / 255.0
        })
        .collect();
    let at = |x: isize, y: isize| -> f32 {
        let xi = x.rem_euclid(w as isize) as usize;
        let yi = y.rem_euclid(h as isize) as usize;
        luma[yi * w + xi]
    };
    let mut out = Vec::with_capacity(w * h * 4);
    for y in 0..h as isize {
        for x in 0..w as isize {
            let dx = (at(x + 1, y - 1) + 2.0 * at(x + 1, y) + at(x + 1, y + 1))
                - (at(x - 1, y - 1) + 2.0 * at(x - 1, y) + at(x - 1, y + 1));
            let dy = (at(x - 1, y + 1) + 2.0 * at(x, y + 1) + at(x + 1, y + 1))
                - (at(x - 1, y - 1) + 2.0 * at(x, y - 1) + at(x + 1, y - 1));
            // Same convention as the engine's `Texture2D::normal_wave`: the normal leans away
            // from rising height along +u and along +v (image rows run down).
            let n = Vec3::new(-dx * strength, -dy * strength, 1.0).normalize();
            out.extend_from_slice(&[encode(n.x), encode(n.y), encode(n.z), 255]);
        }
    }
    Texture2D::from_linear_rgba8(height.width(), height.height(), out)
        .with_wrap(height.wrap())
        .with_filter(height.filter())
        .with_anisotropy(height.anisotropy())
}

/// Flips the green channel of an OpenGL-style normal map (green points up the image) into the
/// engine's convention (green points down the image, along `+v`).
pub fn flip_green(normal: &Texture2D) -> Texture2D {
    let mut rgba = normal.rgba().to_vec();
    for px in rgba.as_chunks_mut::<4>().0 {
        px[1] = 255 - px[1];
    }
    Texture2D::from_linear_rgba8(normal.width(), normal.height(), rgba)
        .with_wrap(normal.wrap())
        .with_filter(normal.filter())
        .with_anisotropy(normal.anisotropy())
}

fn encode(v: f32) -> u8 {
    ((v * 0.5 + 0.5).clamp(0.0, 1.0) * 255.0).round() as u8
}

#[cfg(test)]
mod tests {
    use super::*;

    fn grey(w: u32, h: u32, f: impl Fn(u32, u32) -> u8) -> Texture2D {
        let mut px = Vec::new();
        for y in 0..h {
            for x in 0..w {
                let v = f(x, y);
                px.extend_from_slice(&[v, v, v, 255]);
            }
        }
        Texture2D::from_linear_rgba8(w, h, px)
    }

    #[test]
    fn flat_height_gives_straight_up_normals() {
        let normal = normal_from_height(&grey(8, 8, |_, _| 90), 3.0);
        assert!(
            normal
                .rgba()
                .as_chunks::<4>()
                .0
                .iter()
                .all(|p| *p == [128, 128, 255, 255])
        );
        assert!(!normal.srgb());
    }

    #[test]
    fn a_ramp_rising_along_u_leans_the_normal_back() {
        let normal = normal_from_height(&grey(16, 4, |x, _| (x * 12) as u8), 2.0);
        // An interior texel: red below mid-grey (normal leans towards -u), green neutral.
        let p = &normal.rgba()[(16 + 6) * 4..(16 + 6) * 4 + 4];
        assert!(p[0] < 120 && p[1] == 128 && p[2] > 128, "{p:?}");
    }

    #[test]
    fn flip_green_inverts_only_green() {
        let flipped = flip_green(&Texture2D::from_linear_rgba8(1, 1, vec![10, 20, 30, 255]));
        assert_eq!(flipped.rgba(), &[10, 235, 30, 255]);
    }
}
