//! What the film of the rides is: its pictures, what it is made of, and the light behind it.

use relic::prelude::*;

use super::module;
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// The sheets of pictures, and how many there are on each.
const SHEETS: [&str; 3] = [
    "links/late/vortex.jpg",
    "links/late/vortex-2.jpg",
    "links/late/vortex-3.jpg",
];
pub const CELLS: usize = 30;

/// What the film itself is like, and the light in its holes.
#[derive(Clone, Copy, Debug)]
pub enum Stock {
    /// Black, before a warm lamp.
    Amber,
    /// Nearly black, before a cold one.
    Cool,
}

impl Stock {
    pub(super) fn wgsl(self) -> &'static str {
        match self {
            Self::Amber => {
                "const HOLE: vec3<f32> = vec3<f32>(0.62, 0.33, 0.125);\nconst BASE: vec3<f32> = vec3<f32>(0.010, 0.0075, 0.007);\n"
            }
            Self::Cool => {
                "const HOLE: vec3<f32> = vec3<f32>(0.150, 0.160, 0.215);\nconst BASE: vec3<f32> = vec3<f32>(0.010, 0.010, 0.016);\n"
            }
        }
    }
}

/// Film with pictures on it.
#[derive(Clone, Debug)]
pub struct Film {
    sheets: Vec<TextureId>,
    stock: Stock,
}

impl Film {
    pub fn load(scene: &mut Scene, ctx: &mut BuildCtx<'_>, stock: Stock) -> BuildResult<Self> {
        let mut sheets = Vec::with_capacity(SHEETS.len());
        for name in SHEETS {
            let sheet = ctx.assets.texture(name, TexKind::Color)?;
            sheets.push(register(scene, &sheet));
        }
        Ok(Self { sheets, stock })
    }

    /// What is drawn with `own`, with all of [`module`] before it. Texture 3 is free.
    pub fn look(&self, own: &[&str]) -> ShaderMaterial {
        let look = ShaderMaterial::new(module(self.stock, own));
        (self.sheets.iter().enumerate())
            .fold(look, |look, (slot, sheet)| look.with_texture(slot, *sheet))
    }
}

/// How many sheets there are, and the colours, for the shaders.
pub(super) fn consts() -> String {
    let many = COLOURS.len();
    let colours: String = (COLOURS.iter())
        .map(|[r, g, b]| format!("vec3<f32>({r:.2}, {g:.2}, {b:.2}), "))
        .collect();
    format!(
        "const CELLS = {CELLS};\nconst SHEETS = {:.1};\nvar<private> COLOURS: array<vec3<f32>, {many}> = array<vec3<f32>, {many}>({colours});\n",
        SHEETS.len() as f32
    )
}

/// The colour of the light behind each picture of the sheets, all equally bright: `colours` of
/// `assets/links/late/tools/vortex.py` prints them.
const COLOURS: [[f32; 3]; CELLS * SHEETS.len()] = [
    [0.91, 0.42, 0.10],
    [0.74, 0.46, 0.19],
    [0.79, 0.44, 0.24],
    [0.81, 0.42, 0.35],
    [0.78, 0.45, 0.22],
    [0.73, 0.44, 0.38],
    [0.77, 0.45, 0.20],
    [0.73, 0.46, 0.26],
    [0.63, 0.49, 0.23],
    [0.51, 0.51, 0.42],
    [0.69, 0.46, 0.36],
    [0.37, 0.53, 0.59],
    [0.65, 0.48, 0.23],
    [0.49, 0.51, 0.41],
    [0.12, 0.58, 0.84],
    [0.21, 0.55, 0.84],
    [0.59, 0.48, 0.47],
    [0.67, 0.46, 0.36],
    [0.50, 0.52, 0.33],
    [0.67, 0.47, 0.28],
    [0.46, 0.51, 0.51],
    [0.85, 0.43, 0.18],
    [0.34, 0.48, 1.13],
    [0.51, 0.51, 0.41],
    [0.12, 0.35, 1.30],
    [0.57, 0.48, 0.45],
    [0.55, 0.50, 0.34],
    [0.49, 0.48, 0.70],
    [1.30, 0.22, 0.05],
    [0.55, 0.48, 0.50],
    [0.93, 0.41, 0.09],
    [0.85, 0.43, 0.18],
    [1.05, 0.37, 0.14],
    [0.87, 0.41, 0.26],
    [0.82, 0.44, 0.15],
    [0.66, 0.47, 0.32],
    [1.30, 0.30, 0.04],
    [0.82, 0.44, 0.16],
    [0.62, 0.50, 0.10],
    [0.15, 0.62, 0.37],
    [0.95, 0.40, 0.19],
    [0.61, 0.48, 0.38],
    [0.97, 0.40, 0.07],
    [0.80, 0.44, 0.20],
    [0.15, 0.57, 0.87],
    [0.19, 0.51, 1.26],
    [0.99, 0.38, 0.21],
    [0.83, 0.42, 0.33],
    [0.57, 0.50, 0.27],
    [0.28, 0.55, 0.70],
    [0.37, 0.52, 0.65],
    [0.58, 0.49, 0.38],
    [0.50, 0.45, 1.03],
    [0.67, 0.48, 0.25],
    [0.20, 0.31, 1.30],
    [0.59, 0.48, 0.46],
    [0.49, 0.48, 0.69],
    [0.55, 0.48, 0.50],
    [1.30, 0.22, 0.05],
    [0.55, 0.50, 0.34],
    [0.55, 0.50, 0.37],
    [0.58, 0.49, 0.38],
    [0.90, 0.41, 0.23],
    [0.84, 0.42, 0.33],
    [0.48, 0.50, 0.55],
    [0.56, 0.50, 0.36],
    [0.79, 0.45, 0.12],
    [0.58, 0.50, 0.26],
    [0.28, 0.59, 0.22],
    [0.21, 0.61, 0.27],
    [0.34, 0.53, 0.63],
    [0.20, 0.56, 0.82],
    [0.64, 0.49, 0.20],
    [0.43, 0.52, 0.46],
    [0.25, 0.55, 0.70],
    [0.27, 0.54, 0.77],
    [0.32, 0.52, 0.83],
    [0.24, 0.56, 0.72],
    [0.32, 0.53, 0.76],
    [0.27, 0.59, 0.28],
    [0.60, 0.49, 0.28],
    [0.61, 0.50, 0.21],
    [0.60, 0.47, 0.51],
    [0.42, 0.53, 0.42],
    [0.02, 0.50, 1.30],
    [0.63, 0.47, 0.41],
    [0.55, 0.48, 0.50],
    [0.55, 0.50, 0.34],
    [1.30, 0.22, 0.05],
    [0.49, 0.48, 0.69],
];
