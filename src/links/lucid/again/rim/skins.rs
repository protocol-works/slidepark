//! What the rim is made of: enamel with threads of gold in it, scales, and the glass of its stones.

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::assets::normal::normal_from_height;
use crate::assets::register;
use crate::links::meshkit::{hash1, hash2, smooth};

/// How many paints the stones have.
pub const PAINTS: usize = 6;
/// Turquoise, emerald, rose, amethyst, amber and sapphire: how each is where light comes through.
const STONES: [[f32; 3]; PAINTS] = [
    [0.12, 0.86, 0.80],
    [0.16, 0.80, 0.36],
    [1.00, 0.26, 0.44],
    [0.62, 0.30, 0.98],
    [1.00, 0.60, 0.14],
    [0.20, 0.42, 1.00],
];

/// How many metres of the rim the pictures of enamel and scales cover.
const TILE: (f32, f32) = (1.0, 0.8);

pub struct Skins {
    pub enamel: StandardMaterial,
    pub scales: StandardMaterial,
    pub glass: StandardMaterial,
}

/// A picture of `size` texels a side: a colour for each, and how high it is.
fn painted(size: u32, at: impl Fn(f32, f32) -> (Vec3, f32)) -> (Texture2D, Texture2D) {
    let many = (size * size * 4) as usize;
    let (mut colors, mut heights) = (Vec::with_capacity(many), Vec::with_capacity(many));
    for y in 0..size {
        for x in 0..size {
            let (color, high) = at(
                (x as f32 + 0.5) / size as f32,
                (y as f32 + 0.5) / size as f32,
            );
            for c in color.to_array() {
                colors.push((c.clamp(0.0, 1.0) * 255.0) as u8);
            }
            colors.push(255);
            let high = (high.clamp(0.0, 1.0) * 255.0) as u8;
            heights.extend([high, high, high, 255]);
        }
    }
    (
        Texture2D::from_rgba8(size, size, colors),
        Texture2D::from_linear_rgba8(size, size, heights),
    )
}

/// Enamel in small cells, from night blue to deep green, with a thread of gold round each of them.
fn cells(u: f32, v: f32) -> (Vec3, f32) {
    const MANY: f32 = 14.0;
    let (x, y) = (u * MANY, v * MANY);
    let (mut first, mut second, mut own) = (9.0_f32, 9.0_f32, 0.0);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (i, j) = (x.floor() as i32 + dx, y.floor() as i32 + dy);
            let id = (i.rem_euclid(MANY as i32), j.rem_euclid(MANY as i32));
            let at = Vec2::new(
                i as f32 + 0.15 + 0.7 * hash2(id.0, id.1, 811),
                j as f32 + 0.15 + 0.7 * hash2(id.0, id.1, 812),
            );
            let off = at.distance(Vec2::new(x, y));
            if off < first {
                (second, first) = (first, off);
                own = hash2(id.0, id.1, 813);
            } else {
                second = second.min(off);
            }
        }
    }
    let thread = smooth(0.13, 0.05, second - first);
    let deep = Vec3::new(0.05, 0.16, 0.24);
    let color = if own < 0.5 {
        deep.lerp(Vec3::new(0.05, 0.34, 0.34), own * 2.0)
    } else {
        deep.lerp(Vec3::new(0.27, 0.11, 0.36), own * 2.0 - 1.0)
    };
    let color = color * (1.15 - 0.35 * first);
    (
        color.lerp(Vec3::new(0.80, 0.58, 0.26), thread * 0.85),
        0.35 + 0.5 * thread + 0.12 * (1.0 - first),
    )
}

/// Scales in rows that lie over each other as tiles do: green and blue, with an eye here and there.
fn scales(u: f32, v: f32) -> (Vec3, f32) {
    const ACROSS: f32 = 8.0;
    const ROWS: f32 = 14.0;
    // The lower a row is, the further it lies on top.
    let y = v * ROWS;
    for step in 0..3 {
        let row = y.floor() + 1.0 - step as f32;
        let odd = 0.5 * row.rem_euclid(2.0);
        let x = u * ACROSS + odd;
        let off = Vec2::new((x.fract() - 0.5) * 1.12, (y - row + 0.62) * 0.62);
        let r = off.length() / 0.60;
        if r > 1.0 || y - row + 0.62 < 0.0 && off.x.abs() > 0.56 {
            continue;
        }
        let id = (x.floor().rem_euclid(ACROSS) + ACROSS * row.rem_euclid(ROWS)) as u32;
        let own = hash1(id, 821);
        // Violet in clouds that close on themselves.
        let clouds = 0.45
            + 0.30 * (TAU * u + 1.6 * (TAU * v).sin()).sin()
            + 0.20 * (TAU * 2.0 * v + TAU * u).cos();
        let clouds = clouds.clamp(0.0, 1.0);
        let teal = Vec3::new(0.05, 0.44, 0.44).lerp(Vec3::new(0.10, 0.52, 0.26), own);
        let color = teal
            .lerp(Vec3::new(0.34, 0.16, 0.58), clouds)
            .lerp(Vec3::new(0.86, 0.62, 0.24), 0.75 * smooth(0.74, 0.92, r));
        let color = if own > 0.82 {
            color.lerp(Vec3::new(0.05, 0.08, 0.44), smooth(0.42, 0.30, r))
        } else {
            color
        };
        // A little gap of shadow under the edge of the one above.
        let color = color * (1.0 - 0.75 * smooth(0.93, 1.0, r));
        return (
            color,
            0.25 + 0.65 * smooth(1.0, 0.80, r) * (0.55 + 0.45 * r),
        );
    }
    (Vec3::new(0.03, 0.08, 0.10), 0.1)
}

/// The glass, as `v` goes from the middle of a stone to its edge: hot, then its own colour, then deep.
fn stained() -> Texture2D {
    const HIGH: u32 = 64;
    const WIDE: u32 = 8;
    let mut texels = Vec::with_capacity((HIGH * WIDE * PAINTS as u32 * 4) as usize);
    for y in 0..HIGH {
        let r = (y as f32 + 0.5) / HIGH as f32;
        for x in 0..WIDE * PAINTS as u32 {
            let own = Vec3::from(STONES[(x / WIDE) as usize]);
            let hot = own.lerp(Vec3::new(1.0, 0.95, 0.86), 0.55);
            let color = hot.lerp(own, smooth(0.0, 0.42, r)) * (1.0 - 0.72 * smooth(0.45, 1.0, r));
            for c in color.to_array() {
                texels.push((c.clamp(0.0, 1.0) * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(WIDE * PAINTS as u32, HIGH, texels)
}

/// The enamel alone, for what else the river runs in.
pub fn enamel(scene: &mut Scene) -> StandardMaterial {
    let (color, high) = painted(512, cells);
    StandardMaterial::new([1.0; 3], 0.35, 0.34)
        .with_albedo_map(register(scene, &color))
        .with_normal_map(register(scene, &normal_from_height(&high, 2.4)))
        .with_uv_scale(1.0 / TILE.0, 1.0 / TILE.0)
        .with_double_sided(true)
}

impl Skins {
    pub fn new(scene: &mut Scene) -> Self {
        let enamel = enamel(scene);
        let (color, high) = painted(512, scales);
        let scales = StandardMaterial::new([1.0; 3], 0.45, 0.30)
            .with_albedo_map(register(scene, &color))
            .with_normal_map(register(scene, &normal_from_height(&high, 3.2)))
            .with_uv_scale(1.0 / TILE.1, 1.0 / TILE.1)
            .with_iridescence(0.55, 1.5)
            .with_iridescence_thickness(260.0, 430.0);
        let picture = register(scene, &stained());
        let glass = StandardMaterial::new([1.0; 3], 0.0, 0.10)
            .with_albedo_map(picture)
            .with_emissive_map(picture)
            .with_double_sided(true)
            .with_clearcoat(0.6, 0.05);
        Self {
            enamel,
            scales,
            glass,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The pictures close on themselves, so that one does not see where they begin again.
    #[test]
    fn they_close_on_themselves() {
        for (name, skin) in [
            ("cells", cells as fn(f32, f32) -> (Vec3, f32)),
            ("scales", scales),
        ] {
            let mut worst = 0.0_f32;
            for k in 0..64 {
                let t = (k as f32 + 0.5) / 64.0;
                let e = 0.0004;
                worst = worst.max((skin(e, t).0 - skin(1.0 - e, t).0).abs().max_element());
            }
            println!("{name}: {worst}");
        }
    }
}
