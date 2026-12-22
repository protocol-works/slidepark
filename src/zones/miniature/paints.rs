//! What everything is painted with. The model and the set outside share their materials, as they
//! share their meshes; the lofts of three sizes share theirs.

use relic::prelude::*;

use super::park::Kind;
use crate::interact::kit::plain;
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, BuildResult};

/// Every material of the room.
#[derive(Clone, Copy, Debug)]
pub struct Paints {
    pub stuff: Stuff,
    kinds: [StandardMaterial; 6],
    /// The sheet of swatches.
    pub paint: StandardMaterial,
    /// The ground of the model, new and as it is today.
    pub ground: StandardMaterial,
    pub worn: StandardMaterial,
    /// The sides of the table.
    pub edge: StandardMaterial,
    /// The loft.
    pub floor: StandardMaterial,
    pub lining: StandardMaterial,
    pub plaster: StandardMaterial,
    pub beams: StandardMaterial,
    pub frame: StandardMaterial,
    pub tube: StandardMaterial,
    /// The panes of the window.
    pub pane: StandardMaterial,
    /// What the jug lets into the valley.
    pub water: StandardMaterial,
}

impl Paints {
    /// Loads them.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let stuff = Stuff::new(ctx, scene);
        let mut set = |scene: &mut Scene, dir: &str, name: &str, tile: f32| {
            (ctx.assets.material(scene, dir, name, tile)).map(|m| m.with_rim(0.0))
        };
        let brick = set(scene, "depot", "brick", 0.09)?;
        let stone = set(scene, "observatory", "ashlar", 0.16)?;
        let timber = set(scene, "whale", "plank", 0.07)?;
        let copper = set(scene, "observatory", "dome", 0.10)?;
        let grass = set(scene, "greenhouse", "grass", 0.16)?;
        let render = set(scene, "links", "stucco", 0.12)?;
        let paint = set(scene, "miniature", "paints", 1.0)?.with_normal_scale(0.35);
        let glass = plain(0xdfeee6, 0.08, 0.0)
            .transparent(0.24)
            .with_double_sided(true);
        let kinds = [
            stone,
            render.with_color_hex(0xf0dfbb),
            brick,
            copper,
            timber,
            glass,
        ];
        let mut ground = grass;
        ground.uv_scale = [22.0, 13.0];
        let floor = set(scene, "cinema", "boards", 1.6)?;
        let lining = set(scene, "whale", "plank", 1.5)?.with_normal_scale(0.5);
        let plaster = set(scene, "cinema", "plaster", 2.2)?.with_normal_scale(0.6);
        let beams = set(scene, "whale", "sawn", 1.2)?.with_normal_scale(0.5);
        let tube = set(scene, "links", "tube_wall_yellow_clean", 2.0)?;
        Ok(Self {
            stuff,
            kinds,
            paint,
            ground,
            worn: ground.with_color_hex(0x8d8672),
            edge: timber,
            floor,
            lining,
            plaster,
            beams,
            frame: stuff.paint(0xded8c8),
            tube,
            pane: plain(0xffffff, 0.05, 0.0)
                .transparent(0.05)
                .with_double_sided(true),
            water: plain(0x3f7f96, 0.05, 0.0).transparent(0.78),
        })
    }

    /// The material of the model's parts of `kind`; `None` is what is painted.
    pub fn of(&self, kind: Option<Kind>) -> StandardMaterial {
        match kind {
            Some(Kind::Stone) => self.kinds[0],
            Some(Kind::Render) => self.kinds[1],
            Some(Kind::Brick) => self.kinds[2],
            Some(Kind::Copper) => self.kinds[3],
            Some(Kind::Timber) => self.kinds[4],
            Some(Kind::Glass) => self.kinds[5],
            _ => self.paint,
        }
    }
}
