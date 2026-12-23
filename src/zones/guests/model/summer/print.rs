//! The one print of that summer: flowers, leaves and white between them.

use std::f32::consts::TAU;
use std::sync::LazyLock;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::cloth::{hung, weave};
use crate::interact::kit::plain;

/// The side of one tile of the print, in metres, and in texels.
/// Four of them go round a body.
pub(super) const TILE: f32 = 0.05 * TAU;
const SIDE: u32 = 768;
/// The colours of the petals, and that of the leaves, sRGB.
const INKS: [u32; 6] = [0xe8547c, 0xf0a03c, 0x3f9fc4, 0x7a5cb8, 0xf2cf4a, 0xe06a48];
const LEAF: u32 = 0x4f9a78;

static PRINT: LazyLock<[Texture2D; 2]> = LazyLock::new(|| [paint(), weave::drape(TILE, 0.012)]);

/// What a printed shirt and a dress are of, white; `thread` is how it is woven.
pub(in crate::zones::guests) fn cloth(scene: &mut Scene, thread: TextureId) -> StandardMaterial {
    let [texture, folds] = PRINT.each_ref().map(|texture| hung(scene, texture));
    plain(0xffffff, 0.86, 0.0)
        .with_albedo_map(texture)
        .with_normal_map(folds)
        .with_detail_map(
            DetailMap::new(thread)
                .with_uv_scale(TILE / 0.018, TILE / 0.018)
                .with_albedo_strength(0.35)
                .with_normal_strength(0.45),
        )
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
                let big = (13.0 + 8.0 * own(4)) * n / 256.0;
                let ink = rgb(INKS[(own(5) * 5.99) as usize]);
                // Two leaves behind it, five petals, and a yellow middle.
                let leaf = (a * 0.5).cos().abs().powi(10) * big * 1.75;
                let petal = big * (0.62 + 0.38 * (a * 2.5).cos().abs());
                // The ink is thinner towards the edge of a petal, and has veins.
                let vein = 0.5 + 0.5 * (a * 25.0).cos();
                let ink = ink * (1.0 - 0.10 * vein) + 26.0 * (r / big).min(1.0);
                let cover = |edge: f32| (edge - r + 0.5).clamp(0.0, 1.0);
                colour = colour.lerp(rgb(LEAF), cover(leaf));
                colour = colour.lerp(ink, cover(petal));
                colour = colour.lerp(ink * 0.72, cover(petal * 0.45) * 0.6);
                colour = colour.lerp(rgb(0xf6dc6a), cover(big * 0.2));
            }
            // Less light in the folds.
            let colour = colour * (0.90 + 0.10 * weave::hangs(p.x / n, p.y / n)).min(1.0);
            rgba.extend([colour.x as u8, colour.y as u8, colour.z as u8, 255]);
        }
    }
    Texture2D::from_rgba8(SIDE, SIDE, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear)
        .with_anisotropy(4)
}
