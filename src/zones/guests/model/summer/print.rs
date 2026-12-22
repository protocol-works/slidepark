//! The one print of that summer: flowers, leaves and white between them.

use std::f32::consts::TAU;
use std::sync::LazyLock;

use relic::core::math::hash;
use relic::prelude::*;

use crate::interact::kit::plain;

/// The side of one tile of the print, in metres, and in texels.
pub(super) const TILE: f32 = 0.36;
const SIDE: u32 = 256;
/// The colours of the petals, and that of the leaves, sRGB.
const INKS: [u32; 6] = [0xe8547c, 0xf0a03c, 0x3f9fc4, 0x7a5cb8, 0xf2cf4a, 0xe06a48];
const LEAF: u32 = 0x4f9a78;

static PRINT: LazyLock<Texture2D> = LazyLock::new(paint);

/// What a printed shirt and a dress are of, white.
pub(in crate::zones::guests) fn cloth(scene: &mut Scene) -> StandardMaterial {
    let there = (scene.textures().iter())
        .position(|other| other.content_id() == PRINT.content_id())
        .map(|index| TextureId::from_raw(index as u32));
    let texture = there.unwrap_or_else(|| scene.add_texture(PRINT.clone()));
    plain(0xffffff, 0.86, 0.0)
        .with_albedo_map(texture)
        .with_sheen(0.10, 0.5, 0xd8d4cc)
        .with_double_sided(true)
}

/// Paints one tile, which repeats.
fn paint() -> Texture2D {
    let rgb = |hex: u32| {
        let part = |shift: u32| ((hex >> shift) & 0xff) as f32;
        Vec3::new(part(16), part(8), part(0))
    };
    let n = SIDE as f32;
    let mut rgba = Vec::with_capacity((SIDE * SIDE * 4) as usize);
    for j in 0..SIDE {
        for i in 0..SIDE {
            let p = Vec2::new(i as f32 + 0.5, j as f32 + 0.5);
            let mut colour = Vec3::new(246.0, 241.0, 230.0);
            // One flower to a cell of five by five, each where it likes.
            for cell in 0..25_i32 {
                let own = |salt: i32| hash(cell, salt);
                let corner = Vec2::new((cell % 5) as f32, (cell / 5) as f32);
                let at = (corner + 0.25 + 0.5 * Vec2::new(own(1), own(2))) * n / 5.0;
                // The nearest of all the tiles' copies of it.
                let d = p - at;
                let d = d - (d / n).round() * n;
                let (r, a) = (d.length(), d.y.atan2(d.x) + own(3) * TAU);
                let big = 13.0 + 8.0 * own(4);
                let ink = rgb(INKS[(own(5) * 5.99) as usize]);
                // Two leaves behind it, five petals, and a yellow middle.
                let leaf = (a * 0.5).cos().abs().powi(10) * big * 1.75;
                let petal = big * (0.62 + 0.38 * (a * 2.5).cos().abs());
                let cover = |edge: f32| (edge - r + 0.5).clamp(0.0, 1.0);
                colour = colour.lerp(rgb(LEAF), cover(leaf));
                colour = colour.lerp(ink, cover(petal));
                colour = colour.lerp(ink * 0.72, cover(petal * 0.45) * 0.6);
                colour = colour.lerp(rgb(0xf6dc6a), cover(big * 0.2));
            }
            rgba.extend([colour.x as u8, colour.y as u8, colour.z as u8, 255]);
        }
    }
    Texture2D::from_rgba8(SIDE, SIDE, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear)
        .with_anisotropy(4)
}
