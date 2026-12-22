//! What everything is painted with. The model and the set outside share their materials, as they
//! share their meshes; the lofts of three sizes share theirs.

use relic::prelude::*;

use super::park::Kind;
use super::scale::{TABLE_MAX, TABLE_MIN, TIMES};
use crate::assets::{TexKind, register};
use crate::interact::kit::plain;
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, BuildResult};

/// How thick each sheet of the projector's light is.
pub const BEAM: f32 = 0.075;
/// How brightly the tubes round the roof of the cinema glow.
pub const NEON: f32 = 3.4;

/// Every material of the room.
#[derive(Clone, Copy, Debug)]
pub struct Paints {
    pub stuff: Stuff,
    /// What the park is made of on the table, and outside.
    kinds: [[StandardMaterial; 6]; 2],
    /// The sheet of swatches of the set.
    flats: StandardMaterial,
    /// The sheet of swatches.
    pub paint: StandardMaterial,
    /// The ground of the model and of the set, and the sides of the table.
    pub ground: [StandardMaterial; 2],
    pub edge: StandardMaterial,
    /// Sponge, in two greens.
    pub sponge: [StandardMaterial; 2],
    pub snow: StandardMaterial,
    /// The loft as it was, and as it is.
    pub boards: StandardMaterial,
    pub boards_old: StandardMaterial,
    pub plaster: StandardMaterial,
    pub plaster_old: StandardMaterial,
    pub beams: StandardMaterial,
    pub beams_old: StandardMaterial,
    /// The boards between the rafters: limewashed, once.
    pub lining: StandardMaterial,
    pub lining_old: StandardMaterial,
    /// Stains, and what somebody has drawn on the wall in pencil.
    pub marks: StandardMaterial,
    pub frame: StandardMaterial,
    pub frame_old: StandardMaterial,
    pub slates: StandardMaterial,
    /// Cotton: the dust sheet, and the curtain that is the clouds.
    pub sheet: StandardMaterial,
    pub curtain: StandardMaterial,
    /// The end of it, and the clouds it comes apart into, in the paint of the sky.
    pub cloud_far: StandardMaterial,
    pub clouds: StandardMaterial,
    /// The sky, with light behind it, and as the cloth it is.
    pub sky: StandardMaterial,
    pub sky_cloth: StandardMaterial,
    /// The picture of a tunnel the projector throws on the wall: one ring of it, that repeats, and
    /// the dark at its end.
    pub tunnel: StandardMaterial,
    pub tunnel_dark: StandardMaterial,
    /// The light on its way to the wall.
    pub beam: StandardMaterial,
    /// The shadow of a hand.
    pub shade: StandardMaterial,
    /// How dark it gets in the slides.
    pub gloom: StandardMaterial,
    pub brick_far: StandardMaterial,
    pub tube: StandardMaterial,
    /// The panes of the window.
    pub pane: StandardMaterial,
    /// What runs down the slides.
    pub wet: StandardMaterial,
    /// What the jug lets into the valley.
    pub water: StandardMaterial,
    /// The lines of light on the cinema.
    pub neon: StandardMaterial,
    /// What falls from the can and from the jug, the pool of colour under it, and drops of both.
    pub pour: StandardMaterial,
    pub pour_water: StandardMaterial,
    pub pool: StandardMaterial,
    pub wet_paint: StandardMaterial,
    pub drops: StandardMaterial,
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
        let sponge = set(scene, "miniature", "sponge", 1.1)?;
        let boards = set(scene, "miniature", "boards", 1.6)?.with_normal_scale(0.45);
        let boards_old = set(scene, "miniature", "oldboards", 1.6)?;
        let plaster = set(scene, "miniature", "fresh", 1.4)?.with_normal_scale(0.35);
        let plaster_old = set(scene, "miniature", "plaster", 2.6)?.with_normal_scale(0.6);
        let beams = set(scene, "miniature", "beam", 1.1)?.with_normal_scale(0.2);
        let edge = set(scene, "miniature", "boards", 0.42)?.with_normal_scale(0.2);
        let lining = set(scene, "miniature", "lining", 1.25)?.with_normal_scale(0.5);
        let frame = set(scene, "miniature", "gloss", 0.8)?.with_normal_scale(0.10);
        let slates = set(scene, "miniature", "slates", 1.3)?;
        let sheet = set(scene, "miniature", "sheet", 0.9)?.with_normal_scale(0.25);
        let brick_far = set(scene, "depot", "brick", 2.4)?;
        let tube = set(scene, "links", "tube_wall_yellow_clean", 2.0)?;
        let render = set(scene, "links", "stucco", 0.12)?;
        let paint = set(scene, "miniature", "paints", 1.0)?.with_normal_scale(0.35);
        let glass = plain(0xdfeee6, 0.08, 0.0)
            .transparent(0.24)
            .with_double_sided(true);
        let model = [
            stone,
            render.with_color_hex(0xf0dfbb),
            brick,
            copper,
            timber,
            glass,
        ];
        // The set is as coarse as what it is built of: a metre of it is a metre.
        let scaled = |paint: StandardMaterial, times: f32| {
            let [u, v] = paint.uv_scale;
            paint.with_uv_scale(u * times, v * times)
        };
        let plywood = set(scene, "miniature", "plywood", 2.44 / TIMES)?.with_normal_scale(0.8);
        let flats = set(scene, "miniature", "flats", 1.0)?.with_normal_scale(0.7);
        let outside = [
            scaled(stone, 2.4),
            // In the colours of the model.
            plywood.with_color_hex(0xe3aa99),
            brick,
            copper,
            scaled(timber, 1.8),
            glass.with_opacity(0.16),
        ];
        let matting = {
            let raffia = (ctx.assets).texture("miniature/matting.jpg", TexKind::Data)?;
            let relief = (ctx.assets).normal_from_height("miniature/matting_height.jpg", 2.2)?;
            Texture2D::pack_detail_map(&raffia, &relief).map(|map| {
                scene.add_texture(
                    map.with_wrap(TextureWrap::Repeat)
                        .with_filter(TextureFilter::Linear)
                        .with_anisotropy(8),
                )
            })
        };
        let mut picture = |scene: &mut Scene, name: &str| {
            let map = ctx.assets.texture(name, TexKind::Color)?;
            BuildResult::Ok(register(scene, &map))
        };
        let ground =
            plain(0xffffff, 0.92, 0.0).with_albedo_map(picture(scene, "miniature/ground.jpg")?);
        let mut matted = ground;
        if let Some(map) = matting {
            // Rolls of matting, two and a half metres wide.
            let rolls = (TABLE_MAX - TABLE_MIN) * TIMES / 2.5;
            matted = matted.with_detail_map(
                DetailMap::new(map)
                    .with_uv_scale(rolls.x, rolls.y)
                    .with_albedo_strength(0.9)
                    .with_normal_strength(0.8),
            );
        }
        let clouds = picture(scene, "miniature/sky.jpg")?;
        let sky = plain(0xffffff, 1.0, 0.0)
            .with_emissive_map(clouds)
            .with_emissive(0.7);
        let sky_cloth = plain(0xb8b2a4, 0.95, 0.0)
            .with_albedo_map(clouds)
            .with_double_sided(true);
        let cloth = picture(scene, "miniature/curtain.jpg")?;
        let glow = picture(scene, "miniature/curtain_glow.jpg")?;
        let curtain = (plain(0xffffff, 0.95, 0.0).with_albedo_map(cloth))
            .with_emissive_map(glow)
            .with_emissive(0.75)
            .with_double_sided(true);
        let mut drifting = |scene: &mut Scene, name: &str| {
            let map = picture(scene, name)?;
            BuildResult::Ok(
                (plain(0xffffff, 1.0, 0.0).with_albedo_map(map))
                    .with_emissive_map(map)
                    .with_emissive(0.7)
                    .with_double_sided(true)
                    .transparent(1.0),
            )
        };
        let cloud_far = drifting(scene, "miniature/curtain_far.png")?;
        let clouds_near = drifting(scene, "miniature/clouds.png")?;
        let ring = picture(scene, "miniature/tunnel.jpg")?;
        let tunnel = (plain(0xffffff, 0.9, 0.0).with_albedo_map(ring))
            .with_emissive_map(ring)
            .with_emissive(0.5);
        let end = picture(scene, "miniature/tunnel_dark.png")?;
        let tunnel_dark = (plain(0x030303, 1.0, 0.0).with_albedo_map(end)).transparent(0.98);
        let marks = picture(scene, "miniature/wall_marks.png")?;
        let marks = (plain(0xffffff, 0.95, 0.0).with_albedo_map(marks)).transparent(1.0);
        let flakes = picture(scene, "miniature/snow.png")?;
        let hand = picture(scene, "miniature/hand_shadow.png")?;
        let shade = (plain(0x000000, 1.0, 0.0).with_albedo_map(hand)).transparent(1.0);
        let deep = picture(scene, "miniature/gloom.png")?;
        let gloom = (plain(0x000000, 1.0, 0.0).with_albedo_map(deep))
            .with_double_sided(true)
            .transparent(1.0);
        let dust = picture(scene, "miniature/beam_light.jpg")?;
        let beam = (plain(0xffffff, 1.0, 0.0).with_albedo_map(dust))
            .with_emissive_map(dust)
            .with_emissive(0.6)
            .additive()
            .with_opacity(BEAM);
        let wet_paint = plain(0xffffff, 0.16, 0.0).with_clearcoat(0.9, 0.07);
        let falls = picture(scene, "miniature/pour.png")?;
        let mut pour = (wet_paint.with_albedo_map(falls))
            .with_emissive_map(falls)
            .with_emissive(0.12)
            .with_double_sided(true);
        pour.alpha_cutoff = 0.5;
        let jug = picture(scene, "miniature/pour_water.png")?;
        let pour_water = plain(0xffffff, 0.05, 0.0)
            .with_albedo_map(jug)
            .with_double_sided(true)
            .transparent(0.92);
        let pool = wet_paint.with_albedo_map(picture(scene, "miniature/pool.jpg")?);
        Ok(Self {
            stuff,
            kinds: [model, outside],
            flats,
            paint,
            ground: [ground, matted],
            edge: edge.with_color_hex(0xb09a80),
            sponge: [
                sponge.with_color_hex(0xf4ffe6),
                sponge.with_color_hex(0xa8c4a8),
            ],
            snow: (plain(0xffffff, 0.8, 0.0).with_albedo_map(flakes))
                .with_emissive_map(flakes)
                .with_emissive(0.16)
                .transparent(0.0),
            // Oiled, and walked on; the beams have the smoke of the lamps on them.
            boards: boards.with_color_hex(0xd2c8bc),
            boards_old,
            plaster,
            plaster_old,
            beams: beams.with_color_hex(0x92979a),
            beams_old: beams.with_color_hex(0x6a7072),
            lining,
            lining_old: boards_old,
            marks,
            // Painted wood: its grain shows through a little.
            frame,
            frame_old: frame.with_color_hex(0x9c9484).with_normal_scale(0.4),
            slates,
            sheet,
            curtain,
            cloud_far,
            clouds: clouds_near,
            tunnel,
            tunnel_dark,
            beam,
            sky,
            sky_cloth,
            shade,
            gloom,
            brick_far,
            tube,
            wet: plain(0xf4f0dc, 0.04, 0.0)
                .transparent(0.20)
                .with_double_sided(true),
            pane: plain(0xffffff, 0.05, 0.0)
                .transparent(0.05)
                .with_double_sided(true),
            water: plain(0x2b5f63, 0.03, 0.0).transparent(0.80),
            neon: plain(0xffe2bd, 0.3, 0.0).with_emissive(NEON),
            pour,
            pour_water,
            pool,
            wet_paint,
            drops: plain(0xe4f2f4, 0.04, 0.0).transparent(0.75),
        })
    }

    /// The sheet of swatches for something `size` times as big.
    pub fn painted(&self, size: f32) -> StandardMaterial {
        if size > 1.0 { self.flats } else { self.paint }
    }

    /// The material of the parts of `kind`, `size` times as large as on the table; `None` is what is
    /// painted.
    pub fn of(&self, kind: Option<Kind>, size: f32) -> StandardMaterial {
        let kinds = &self.kinds[usize::from(size > 1.0)];
        match kind {
            Some(Kind::Stone) => kinds[0],
            Some(Kind::Render) => kinds[1],
            Some(Kind::Brick) => kinds[2],
            Some(Kind::Copper) => kinds[3],
            Some(Kind::Timber) => kinds[4],
            Some(Kind::Glass) => kinds[5],
            _ => self.painted(size),
        }
    }
}
