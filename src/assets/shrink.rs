//! Smaller textures for small devices: a texture over a texel budget is halved, by averaging
//! each 2x2 block, until it fits.
//!
//! The browser on a phone loads the whole park at once, and every texture is held twice, as
//! decoded pixels in the game's memory and on the GPU with its mip chain. At full size that is
//! about 2 GB of pixels before the GPU's copy, far past what a mobile browser lets a tab use.
//! Halving at load time keeps one set of files for every device: the page downloads the same
//! assets, and only a phone or tablet pays for the extra pass.

use relic::prelude::Texture2D;

use super::TexKind;

/// Most texels a texture keeps on a phone or tablet: 512 x 512, or as many in another shape (a
/// 4:1 sky panorama keeps 1024 x 256). The park's textures then come to about 300 MB.
pub const MOBILE_TEXELS: u32 = 512 * 512;

/// What a texture of `kind` may keep of `max_texels`: colour all of it, the relief and roughness
/// maps a quarter. They are half of the park's textures, and on a small screen nobody sees the
/// difference.
pub fn share(max_texels: u32, kind: TexKind) -> u32 {
    match kind {
        TexKind::Color => max_texels,
        TexKind::Data => max_texels / 4,
    }
}

/// `texture`, halved until it has no more than `max_texels` texels, with the number of halvings
/// it took (`0` when it already fit). Wrap, filter, colour space and anisotropy are kept.
pub fn to_budget(texture: Texture2D, max_texels: u32) -> (Texture2D, u32) {
    let (mut w, mut h) = (texture.width(), texture.height());
    let mut rgba = None::<Vec<u8>>;
    let mut halvings = 0;
    while u64::from(w) * u64::from(h) > u64::from(max_texels.max(1)) && w > 1 && h > 1 {
        let src = rgba.as_deref().unwrap_or(texture.rgba());
        let (next, nw, nh) = halve(src, w, h);
        (rgba, w, h) = (Some(next), nw, nh);
        halvings += 1;
    }
    let Some(rgba) = rgba else {
        return (texture, 0);
    };
    let small = if texture.srgb() {
        Texture2D::from_rgba8(w, h, rgba)
    } else {
        Texture2D::from_linear_rgba8(w, h, rgba)
    }
    .with_wrap(texture.wrap())
    .with_filter(texture.filter())
    .with_anisotropy(texture.anisotropy());
    (small, halvings)
}

/// An RGBA8 image `w` x `h` at half size (odd edges drop their last row or column), each texel
/// the rounded mean of a 2x2 block.
fn halve(src: &[u8], w: u32, h: u32) -> (Vec<u8>, u32, u32) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let (w, nw_us) = (w as usize, nw as usize);
    let mut out = vec![0_u8; nw_us * nh as usize * 4];
    for (y, row) in out.chunks_exact_mut(nw_us * 4).enumerate() {
        let top = &src[(2 * y) * w * 4..(2 * y + 1) * w * 4];
        let bottom = &src[(2 * y + 1) * w * 4..(2 * y + 2) * w * 4];
        for (x, texel) in row.as_chunks_mut::<4>().0.iter_mut().enumerate() {
            for (c, out) in texel.iter_mut().enumerate() {
                let at = 8 * x + c;
                let sum = u16::from(top[at])
                    + u16::from(top[at + 4])
                    + u16::from(bottom[at])
                    + u16::from(bottom[at + 4]);
                *out = ((sum + 2) / 4) as u8;
            }
        }
    }
    (out, nw, nh)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_large_texture_halves_to_the_budget_and_a_small_one_is_kept() {
        // 8 x 4, a left half of 0 and a right half of 200, odd rows a little brighter.
        let rgba: Vec<u8> = (0..4)
            .flat_map(|y| (0..8).flat_map(move |x| [if x < 4 { 0 } else { 200 } + y % 2; 4]))
            .collect();
        let texture = Texture2D::from_linear_rgba8(8, 4, rgba).with_anisotropy(8);
        let (small, halvings) = to_budget(texture.clone(), 8);
        assert_eq!((small.width(), small.height(), halvings), (4, 2, 1));
        assert!(!small.srgb() && small.anisotropy() == 8);
        // Each texel is its block's mean, rounded: (0 + 0 + 1 + 1) / 4 and (200 * 2 + 201 * 2) / 4.
        assert_eq!(&small.rgba()[..4], &[1, 1, 1, 1]);
        assert_eq!(&small.rgba()[12..16], &[201, 201, 201, 201]);
        let (two, halvings) = to_budget(texture.clone(), 2);
        assert_eq!((two.width(), two.height(), halvings), (2, 1, 2));
        let (same, halvings) = to_budget(texture.clone(), 32);
        assert_eq!(halvings, 0);
        assert_eq!(same.content_id(), texture.content_id());
    }

    #[test]
    fn relief_gives_up_more_than_colour_on_a_phone() {
        let texture = || Texture2D::from_linear_rgba8(1024, 1024, vec![90; 1024 * 1024 * 4]);
        let side = |kind| to_budget(texture(), share(MOBILE_TEXELS, kind)).0.width();
        assert_eq!((side(TexKind::Color), side(TexKind::Data)), (512, 256));
    }

    #[test]
    fn odd_sizes_drop_their_last_row_and_column() {
        let texture = Texture2D::from_rgba8(5, 3, vec![100; 5 * 3 * 4]);
        let (small, _) = to_budget(texture, 4);
        assert_eq!((small.width(), small.height()), (2, 1));
        assert!(small.srgb() && small.rgba().iter().all(|v| *v == 100));
    }
}
