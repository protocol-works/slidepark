//! What the bathhouse is made of.

use relic::prelude::*;

use crate::interact::kit::plain;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::yous::plan::Side;

/// The folder of the pictures.
const DIR: &str = "yous";

/// Everything a surface can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// White glazed tiles.
    Tile,
    /// Small stones of glass, teal.
    Mosaic,
    /// The same, gilded.
    Gold,
    Brass,
    /// Boards painted white, and those in the colour of one of the three.
    White,
    Painted(Side),
    /// Bare wood, dark from wet hands.
    Wood,
    /// Iron painted green, of the cage.
    Iron,
    /// Where no light gets to.
    Dark,
    /// The sky behind the round lights.
    Sky,
}

/// The materials, for shapes whose coordinates are in metres.
#[derive(Clone, Copy, Debug)]
pub struct Mats {
    pub tile: StandardMaterial,
    pub mosaic: StandardMaterial,
    pub gold: StandardMaterial,
    pub brass: StandardMaterial,
    pub white: StandardMaterial,
    pub wood: StandardMaterial,
    pub sign: StandardMaterial,
    /// The cap of the taps.
    pub later: StandardMaterial,
    /// Loops of towelling, strands of falling water, and the net of light under water.
    pub loops: TextureId,
    pub strands: TextureId,
    pub net: TextureId,
}

impl Mats {
    pub fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let tile = (ctx.assets.material(scene, DIR, "tile", 2.4)?)
            .with_normal_scale(0.55)
            .with_clearcoat(0.35, 0.08)
            .with_rim(0.0);
        let mosaic = (ctx.assets.material(scene, DIR, "mosaic", 1.0)?)
            .with_normal_scale(0.7)
            .with_rim(0.0);
        let gold = (ctx.assets.material(scene, DIR, "band", 0.72)?)
            .with_normal_scale(0.7)
            .with_metallic(0.55)
            .with_rim(0.0);
        let brass = (ctx.assets.material(scene, DIR, "brass", 0.8)?)
            .with_normal_scale(0.4)
            // Nothing is reflected by what is baked: all metal would be all black.
            .with_metallic(0.45)
            .with_rim(0.0);
        // Paint that lies on boards, and the boards.
        let white = (ctx.assets.material(scene, "last-door", "paint", 1.1)?)
            .with_color_hex(0xf6_f2_e8)
            .with_rim(0.0);
        let wood = (ctx.assets.material(scene, "miniature", "boards", 1.0)?)
            .with_color_hex(0xe6_c8_a4)
            .with_rim(0.0);
        let sign = (ctx.assets.material(scene, DIR, "sign", 1.0)?)
            .with_roughness(0.25)
            .with_rim(0.0);
        let later = (ctx.assets.material(scene, DIR, "later", 1.0)?)
            .with_roughness(0.22)
            .with_rim(0.0);
        let mut map = |name: &str, kind| -> BuildResult<TextureId> {
            let texture = ctx.assets.texture(&format!("{DIR}/{name}"), kind)?;
            Ok(crate::assets::register(scene, &texture))
        };
        Ok(Self {
            tile,
            mosaic,
            gold,
            brass,
            white,
            wood,
            sign,
            later,
            loops: map("terry.png", crate::assets::TexKind::Data)?,
            strands: map("falls_albedo.png", crate::assets::TexKind::Color)?,
            net: map("caustics.jpg", crate::assets::TexKind::Color)?,
        })
    }

    /// What `of` is made of.
    pub fn of(&self, of: Of) -> StandardMaterial {
        match of {
            Of::Tile => self.tile,
            Of::Mosaic => self.mosaic,
            Of::Gold => self.gold,
            Of::Brass => self.brass,
            Of::White => self.white,
            Of::Painted(side) => self.white.with_color_hex(side.colour()),
            Of::Wood => self.wood,
            Of::Iron => plain(0x2c7a5c, 0.42, 0.1).with_rim(0.0),
            Of::Dark => plain(0x0b1417, 0.6, 0.0).with_rim(0.0),
            Of::Sky => plain(0xe8f4ff, 0.9, 0.0).with_emissive(2.6).with_rim(0.0),
        }
    }
}
