//! What the bathhouse is made of.

use relic::prelude::*;

use crate::interact::kit::plain;
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::yous::plan::Side;

/// The folder of the pictures.
const DIR: &str = "yous";

/// Metres of the bridge's boards, five of them, to one picture of them.
pub const PLANK: f32 = 1.5;

/// Everything a surface can be.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    /// White glazed tiles.
    Tile,
    /// Small stones of glass, teal.
    Mosaic,
    /// The same, gilded.
    Gold,
    /// White stones, tinted: the band round the floor of one of the three.
    Skirting(Side),
    Brass,
    /// Pipes, hooks and railings of the same.
    Thin,
    /// Boards painted white, and those in the colour of one of the three.
    White,
    Painted(Side),
    /// Pictures of small stones.
    Frieze,
    /// Bare wood, dark from wet hands.
    Wood,
    /// Iron painted green, of the cage.
    Iron,
    /// Where no light gets to.
    Dark,
    /// The sky behind the round lights.
    Sky,
}

impl Of {
    /// In how many rooms after this one it is to be seen at either end.
    pub fn reach(self) -> usize {
        match self {
            Self::Tile | Self::Mosaic | Self::Gold | Self::Sky | Self::Dark => usize::MAX,
            Self::Skirting(_) => 8,
            Self::Brass => 6,
            Self::White | Self::Painted(_) | Self::Wood | Self::Frieze => 3,
            Self::Thin | Self::Iron => 1,
        }
    }
}

/// The materials, for shapes whose coordinates are in metres.
#[derive(Clone, Copy, Debug)]
pub struct Mats {
    pub tile: StandardMaterial,
    pub mosaic: StandardMaterial,
    pub gold: StandardMaterial,
    pub stones: StandardMaterial,
    pub brass: StandardMaterial,
    pub white: StandardMaterial,
    pub wood: StandardMaterial,
    /// Boards painted blue, worn to the wood where everybody walks.
    pub planks: StandardMaterial,
    /// The five pictures in stone over the arches.
    pub frieze: StandardMaterial,
    pub sign: StandardMaterial,
    /// The sign of the bridge, and the cap of the taps.
    pub bridge: StandardMaterial,
    pub hurry: StandardMaterial,
    /// Loops of towelling, strands of falling water, and the net of light under water.
    pub loops: TextureId,
    pub strands: TextureId,
    pub net: TextureId,
}

impl Mats {
    pub fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let tile = (ctx.assets.material(scene, DIR, "tile", 2.4)?)
            .with_normal_scale(0.75)
            .with_clearcoat(0.7, 0.05)
            .with_rim(0.0);
        let mosaic = (ctx.assets.material(scene, DIR, "mosaic", 1.0)?)
            .with_normal_scale(0.8)
            .with_clearcoat(0.5, 0.06)
            .with_rim(0.0);
        let stones = (ctx.assets.material(scene, DIR, "stones", 1.0)?)
            .with_normal_scale(0.8)
            .with_clearcoat(0.5, 0.06)
            .with_rim(0.0);
        let gold = (ctx.assets.material(scene, DIR, "band", 0.72)?)
            .with_normal_scale(0.8)
            .with_metallic(0.8)
            .with_rim(0.0);
        // Rubbed smooth by hands: its grain is that of metal, and no hammer has been at it.
        let brass = (ctx.assets.material(scene, DIR, "brass", 0.35)?)
            .with_normal_scale(0.07)
            .with_metallic(0.92)
            .with_rim(0.0);
        // Paint that lies on boards, and the boards.
        let white = (ctx.assets.material(scene, "last-door", "paint", 1.1)?)
            .with_color_hex(0xf6_f2_e8)
            .with_rim(0.0);
        let wood = (ctx.assets.material(scene, "miniature", "boards", 1.0)?)
            .with_color_hex(0xe6_c8_a4)
            .with_rim(0.0);
        let planks = (ctx.assets.material(scene, DIR, "plank", PLANK)?)
            .with_normal_scale(0.8)
            .with_rim(0.0);
        // Its coordinates are its own, from edge to edge.
        let frieze = (ctx.assets.material(scene, DIR, "frieze", 1.0)?)
            .with_normal_scale(0.8)
            .with_clearcoat(0.6, 0.06)
            .with_rim(0.0);
        let sign = (ctx.assets.material(scene, DIR, "sign", 1.0)?)
            .with_roughness(0.25)
            .with_rim(0.0);
        let bridge = (ctx.assets.material(scene, DIR, "bridge", 1.0)?)
            .with_roughness(0.25)
            .with_rim(0.0);
        let hurry = (ctx.assets.material(scene, DIR, "hurry", 1.0)?)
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
            stones,
            brass,
            white,
            wood,
            planks,
            frieze,
            sign,
            bridge,
            hurry,
            loops: map("terry.png", crate::assets::TexKind::Data)?,
            strands: map("falls_albedo.png", crate::assets::TexKind::Color)?,
            net: map("caustics.jpg", crate::assets::TexKind::Color)?,
        })
    }

    /// The green paint on the back of the signs, duller than their fronts.
    pub fn enamel(&self) -> StandardMaterial {
        self.white.with_color_hex(0x24_58_4a).with_roughness(0.55)
    }

    /// What `of` is made of.
    pub fn of(&self, of: Of) -> StandardMaterial {
        match of {
            Of::Tile => self.tile,
            Of::Mosaic => self.mosaic,
            Of::Gold => self.gold,
            Of::Skirting(side) => self.stones.with_color_hex(side.colour()),
            Of::Brass | Of::Thin => self.brass,
            Of::White => self.white,
            Of::Painted(side) => self.white.with_color_hex(side.colour()),
            Of::Wood => self.wood,
            Of::Iron => plain(0x2c7a5c, 0.42, 0.1).with_rim(0.0),
            Of::Dark => plain(0x0b1417, 0.6, 0.0).with_rim(0.0),
            Of::Frieze => self.frieze,
            Of::Sky => plain(0xe8f4ff, 0.9, 0.0).with_emissive(2.6).with_rim(0.0),
        }
    }
}
