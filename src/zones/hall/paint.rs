//! The hall's materials, as the place is now and as it was in August 1988.

use relic::prelude::*;

use super::{bars, skins};
use crate::assets::TexKind;
use crate::assets::detail::{Grain, Surface};
use crate::interact::kit::plain;
use crate::interact::things::Stuff;
use crate::route::MOUTHS;
use crate::zone::{BuildCtx, BuildResult};

/// The gelcoat of each slide, from the left: nine colours that mean nothing.
pub(super) const FADED: [u32; MOUTHS] = [
    0x4f9c94, 0xd07a6c, 0xd98b41, 0x84a85f, 0xd9c896, 0x5f93b8, 0xc99a37, 0x6aae92, 0xa0533f,
];
/// The same colours when they were new.
pub(super) const FRESH: [u32; MOUTHS] = [
    0x1f9c90, 0xe2604e, 0xee8420, 0x6cb23c, 0xf0d58a, 0x2f86c8, 0xe6ab1c, 0x35b98c, 0xb8442c,
];

/// Poured concrete: relief for the board marks and a grain over them.
const CONCRETE: Surface = Surface::grain(Grain::Stone, 0.37, 0.45, 0.4);

/// Every material of the hall as it is now.
pub(super) struct Paint {
    pub shutter: StandardMaterial,
    pub dado: StandardMaterial,
    pub slab: StandardMaterial,
    pub ceiling: StandardMaterial,
    pub tile: StandardMaterial,
    pub trough: StandardMaterial,
    pub gel: StandardMaterial,
    /// Bare glass fibre: the back of every moulding, and what mends are made of.
    pub fibre: StandardMaterial,
    pub rust: StandardMaterial,
    pub steel: StandardMaterial,
    pub wood: StandardMaterial,
    pub signs: StandardMaterial,
    pub decals: StandardMaterial,
    pub cloth: StandardMaterial,
    pub hatch: StandardMaterial,
    /// Dead leaves, many deep.
    pub litter: StandardMaterial,
    /// What hard water has left.
    pub lime: StandardMaterial,
    /// What children drew on one of the slides.
    pub drawing: StandardMaterial,
    pub lost: StandardMaterial,
    pub rubber: StandardMaterial,
    pub dark: StandardMaterial,
    pub enamel: StandardMaterial,
    pub lit: StandardMaterial,
    /// The figures of the visitor counter, ten down a strip.
    pub figures: StandardMaterial,
    /// The inside and the outside of each slide, in its own colour.
    skins: [[TextureId; 2]; MOUTHS],
    /// The tenth slide, inside and out.
    pub tenth: StandardMaterial,
}

/// What the goggles need to repaint the hall.
#[derive(Clone, Copy)]
pub(super) struct Fresh {
    /// Gloss paint, laid on with a wide brush.
    pub wall: StandardMaterial,
    /// Tiles, where today there is the bare screed.
    pub floor: StandardMaterial,
    pub ceiling: StandardMaterial,
    /// The skin of a slide without its wear.
    pub gloss: TextureId,
}

impl Paint {
    /// Loads the textures.
    pub fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene, stuff: &Stuff) -> BuildResult<Self> {
        let rust = ctx.material(scene, "rust", 1.0)?.with_rim(0.0);
        let signs = ctx.texture(scene, "signs.jpg", TexKind::Color)?;
        let decals = ctx.texture(scene, "decals.png", TexKind::Color)?;
        let hatch = ctx.texture(scene, "hatch.png", TexKind::Color)?;
        let drawing = ctx.texture(scene, "drawing.png", TexKind::Color)?;
        let cloth = ctx.texture(scene, "cloth.jpg", TexKind::Color)?;
        let lost = ctx.texture(scene, "lost.jpg", TexKind::Color)?;
        let figures = ctx.texture(scene, "counter.jpg", TexKind::Color)?;
        let worn = (
            ctx.assets
                .texture("hall/trough_albedo.jpg", TexKind::Color)?,
            ctx.assets
                .texture("hall/casing_albedo.jpg", TexKind::Color)?,
        );
        let skins = skins::all(scene, (&worn.0, &worn.1), &FADED);
        let pink = scene.add_texture(skins::tenth(&worn.0, 0xd9868f));
        let trough = ctx
            .material(scene, "trough", 1.0)?
            .with_rim(0.0)
            .with_normal_scale(0.1)
            .with_clearcoat(0.5, 0.2);
        Ok(Self {
            shutter: ctx
                .material_with(scene, "shutter", 3.0, CONCRETE.with_relief(0.004))?
                .with_rim(0.0)
                .with_normal_scale(0.3)
                .with_color_hex(0xc4c3bb),
            dado: ctx
                .material_with(scene, "paintwall", 2.6, CONCRETE)?
                .with_rim(0.0)
                .with_color_hex(0x93b4bd)
                .with_normal_scale(0.2),
            slab: ctx
                .material_with(scene, "slab", 4.0, CONCRETE)?
                .with_rim(0.0)
                .with_color_hex(0xc9c6bb)
                .with_wetness(0.35)
                .with_normal_scale(0.13),
            ceiling: ctx
                .material(scene, "ceiling", 2.4)?
                .with_rim(0.0)
                .with_color_hex(0xe6ecec)
                .with_normal_scale(0.4),
            tile: ctx
                .material(scene, "pooltile", 1.2)?
                .with_rim(0.0)
                .with_color_hex(0xb9d3d6)
                .with_normal_scale(0.4)
                .with_ior(1.2),
            trough,
            tenth: trough.with_albedo_map(pink).with_normal_scale(0.035),
            fibre: ctx
                .material(scene, "fibre", 0.55)?
                .with_rim(0.0)
                .with_roughness(0.55)
                .with_double_sided(true),
            litter: ctx
                .material(scene, "litter", 0.62)?
                .with_rim(0.0)
                .with_roughness(0.8)
                .with_normal_scale(0.9)
                .with_double_sided(true),
            lime: ctx
                .material(scene, "lime", 0.46)?
                .with_rim(0.0)
                .with_roughness(0.45)
                .with_clearcoat(0.35, 0.35)
                .with_normal_scale(0.8)
                .with_double_sided(true),
            gel: ctx
                .material(scene, "gelcoat", 1.5)?
                .with_rim(0.0)
                .with_clearcoat(0.3, 0.35)
                .with_normal_scale(0.12),
            steel: plain(0x9aa1a2, 0.4, 0.35),
            wood: ctx
                .material(scene, "wood", 1.1)?
                .with_rim(0.0)
                .with_color_hex(0xb79b78),
            signs: plain(0xffffff, 0.46, 0.0)
                .with_albedo_map(signs)
                .with_clearcoat(0.3, 0.3),
            decals: plain(0xffffff, 0.92, 0.0)
                .with_albedo_map(decals)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false),
            cloth: plain(0xffffff, 0.5, 0.0).with_albedo_map(cloth),
            lost: plain(0xffffff, 0.62, 0.0).with_albedo_map(lost),
            figures: plain(0xffffff, 0.4, 0.0)
                .with_albedo_map(figures)
                .with_clearcoat(0.4, 0.2),
            drawing: plain(0xffffff, 0.6, 0.0)
                .with_albedo_map(drawing)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false),
            hatch: plain(0xffffff, 0.7, 0.0)
                .with_albedo_map(hatch)
                .with_blend_mode(BlendMode::Alpha)
                .with_depth_write(false),
            rubber: stuff.matt(0x2a2b2c),
            dark: plain(0x15161a, 0.9, 0.0),
            enamel: stuff.paint(0xd8d9d0),
            // Dark for the bake, which counts the tubes as lights; the animation switches them on.
            lit: StandardMaterial::emissive_hex(0xeaf6ee, 0.0),
            rust,
            skins,
        })
    }

    /// The inside of slide `index`'s trough.
    pub fn trough(&self, index: usize) -> StandardMaterial {
        let [inside, _] = self.skins[index % MOUTHS];
        let own = self.trough.with_albedo_map(inside);
        if index == skins::POLISHED {
            return own.with_roughness(0.5).with_clearcoat(1.0, 0.05);
        }
        own
    }

    /// The outside of slide `index`'s trough and its collar.
    pub fn gel(&self, index: usize) -> StandardMaterial {
        let [_, outside] = self.skins[index % MOUTHS];
        self.gel.with_albedo_map(outside).with_uv_scale(1.0, 1.0)
    }

    /// The worn yellow of every bore beyond its joint.
    pub fn bore(&self) -> StandardMaterial {
        self.trough.with_color_hex(0xc9b04a)
    }
}

impl Fresh {
    /// Loads the textures of the day the hall was new.
    pub fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene, now: &Paint) -> BuildResult<Self> {
        let gloss = ctx.texture(scene, "troughthen_albedo.jpg", TexKind::Color)?;
        let tiles = ctx
            .assets
            .texture("hall/ceilingthen_albedo.jpg", TexKind::Color)?;
        let ceiling = scene.add_texture(bars::new(&tiles));
        let brushed = ctx
            .assets
            .normal_from_height("hall/wallthen_height.jpg", 1.6)?;
        let brushed = crate::assets::register(scene, &brushed);
        Ok(Self {
            wall: now
                .dado
                .with_normal_map(brushed)
                .with_normal_scale(0.5)
                .with_roughness(0.8),
            floor: ctx
                .material(scene, "floorthen", 2.4)?
                .with_rim(0.0)
                .with_roughness(0.34)
                .with_normal_scale(0.5),
            ceiling: now
                .ceiling
                .with_albedo_map(ceiling)
                .with_color_hex(0xffffff),
            gloss,
        })
    }

    /// A slide's skin when it was new: the gloss and the full colour.
    pub fn slide(&self, worn: StandardMaterial, index: Option<usize>) -> StandardMaterial {
        let mut new = worn
            .with_roughness(0.55)
            .with_clearcoat(1.0, 0.08)
            .with_normal_scale(0.03);
        new.albedo_map = Some(self.gloss);
        index.map_or(new.with_color_hex(0xe6bf2e), |i| {
            new.with_color_hex(FRESH[i % MOUTHS])
        })
    }
}
