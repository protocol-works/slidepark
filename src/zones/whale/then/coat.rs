//! Plain paint. Whatever is of one colour all over shares two meshes, however many colours there are:
//! one for what throws a shadow and one for what is too small, too flat or too high up to.

use super::*;

/// The colours and how rough each is, a cell of the chart apiece.
#[derive(Default)]
pub(super) struct Coats {
    shades: Vec<(u32, f32)>,
    solid: Batch,
    thin: Batch,
}

/// Cells of the chart across and down, and the pixels along each.
const GRID: (usize, usize) = (8, 8);
const CELL: usize = 64;
/// Enamel, and what drinks light.
pub(super) const GLOSS: f32 = 0.30;
pub(super) const MATT: f32 = 0.86;

impl Coats {
    /// The cell of a colour in the chart.
    fn cell(&mut self, hex: u32, rough: f32) -> usize {
        let known = self.shades.iter().position(|s| *s == (hex, rough));
        known.unwrap_or_else(|| {
            self.shades.push((hex, rough));
            self.shades.len() - 1
        })
    }

    /// Takes `batch` in, all in one colour. What is as long as a hand shows a hand's worth of the
    /// cell's brush marks, what is longer all of them.
    pub(super) fn add(&mut self, batch: Batch, (hex, rough): (u32, f32), throws: bool) {
        let k = self.cell(hex, rough);
        let corner = Vec2::new((k % GRID.0) as f32, (k / GRID.0) as f32);
        let grid = Vec2::new(GRID.0 as f32, GRID.1 as f32);
        let meshes = batch.finish();
        let uvs = || {
            meshes
                .iter()
                .flat_map(|m| &m.vertices)
                .map(|v| Vec2::from(v.uv))
        };
        let low = uvs().fold(Vec2::splat(f32::MAX), Vec2::min);
        let wide = uvs().fold(Vec2::splat(f32::MIN), Vec2::max) - low;
        let scale = wide.max(Vec2::splat(0.2)).recip() * 0.8;
        let into = if throws {
            &mut self.solid
        } else {
            &mut self.thin
        };
        for mut mesh in meshes {
            for v in &mut mesh.vertices {
                v.uv = ((corner + 0.1 + (Vec2::from(v.uv) - low) * scale) / grid).to_array();
            }
            into.add(&mesh, Mat4::IDENTITY);
        }
    }
}

/// Puts what was gathered into the scene.
pub(super) fn lay(past: &mut Past<'_>, props: &Props) {
    let cloth = std::mem::take(&mut past.cloth);
    let woven = props.signs.with_double_sided(true).with_normal_scale(0.4);
    past.add(cloth, woven, "then-cloth");
    let paper = std::mem::take(&mut past.paper);
    let paper = past.add(
        paper,
        props.green.printed.with_double_sided(true),
        "then-paper",
    );
    kit::shadowless(past.scene, &paper);
    let Coats {
        shades,
        solid,
        thin,
    } = std::mem::take(&mut past.coats);
    debug_assert!(shades.len() <= GRID.0 * GRID.1, "{} colours", shades.len());
    // Brush marks: streaks along `u`, a little lighter and glossier than what is between them.
    let mut rng = Rng::new(62);
    let streaks: Vec<f32> = (0..CELL).map(|_| rng.jitter(1.0)).collect();
    let (wide, high) = (GRID.0 * CELL, GRID.1 * CELL);
    let (mut colour, mut rough) = (vec![0_u8; wide * high * 4], vec![255_u8; wide * high * 4]);
    for y in 0..high {
        for x in 0..wide {
            let k = y / CELL * GRID.0 + x / CELL;
            let (hex, r) = shades.get(k).copied().unwrap_or((0x80_8080, 0.5));
            let wave = (x as f32 * 0.13 + streaks[(y * 7) % CELL] * 6.0).sin();
            let mark = 0.6 * streaks[y % CELL] + 0.4 * wave;
            let i = (y * wide + x) * 4;
            for (c, shift) in [16, 8, 0].into_iter().enumerate() {
                let own = ((hex >> shift) & 0xff) as f32;
                colour[i + c] = (own * (1.0 + 0.030 * mark)).clamp(0.0, 255.0) as u8;
                rough[i + c] = ((r * (1.0 - 0.16 * mark)).clamp(0.05, 1.0) * 255.0) as u8;
            }
            colour[i + 3] = 255;
        }
    }
    let chart = |pixels| Texture2D::from_rgba8(wide as u32, high as u32, pixels);
    let look = StandardMaterial::new([1.0; 3], 0.0, 1.0)
        .with_rim(0.0)
        .with_double_sided(true)
        .with_albedo_map(past.scene.add_texture(chart(colour)))
        .with_roughness_map(past.scene.add_texture(chart(rough).with_srgb(false)));
    past.add(solid, look, "then-coat");
    let thin = past.add(thin, look, "then-coat-thin");
    kit::shadowless(past.scene, &thin);
}

/// What `parts` holds, to be painted.
pub(super) fn of(parts: Parts) -> Batch {
    let mut batch = Batch::new();
    batch.parts(parts);
    batch
}

impl Past<'_> {
    /// Enamel that throws a shadow.
    pub(super) fn coat(&mut self, batch: Batch, hex: u32) {
        self.coats.add(batch, (hex, GLOSS), true);
    }

    /// Enamel that does not need to.
    pub(super) fn thin(&mut self, batch: Batch, hex: u32) {
        self.coats.add(batch, (hex, GLOSS), false);
    }

    /// Cloth, straw, rubber and biscuit.
    pub(super) fn matt(&mut self, batch: Batch, hex: u32) {
        self.coats.add(batch, (hex, MATT), false);
    }
}
