//! What everything is made of, and the means to put it there.

use relic::core::DetailMap;
use relic::prelude::*;

use crate::assets::detail::{Grain, Surface};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// Nothing turned, nothing moved.
pub const STILL: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);

/// The materials.
#[derive(Clone, Copy, Debug)]
pub struct Mats {
    /// Polished brass that many hands have been on, and gilt ornament.
    pub brass: StandardMaterial,
    pub gilt: StandardMaterial,
    pub iron: StandardMaterial,
    /// The drum: its floor, its panels and the dark boards behind the film.
    pub parquet: StandardMaterial,
    pub panel: StandardMaterial,
    pub dark: StandardMaterial,
    /// Worn green cloth and black leather.
    pub leather: StandardMaterial,
    pub velvet: StandardMaterial,
    /// The lido: its paving, its pool, its walls, its boards.
    pub paving: StandardMaterial,
    pub lining: StandardMaterial,
    pub trim: StandardMaterial,
    pub stucco: StandardMaterial,
    pub boards: StandardMaterial,
    /// Boards bleached by the sun, one of them in each eighth of the picture: see [`plank`].
    pub planks: StandardMaterial,
    pub canvas: StandardMaterial,
    pub coral: StandardMaterial,
    pub teal: StandardMaterial,
    pub white: StandardMaterial,
    pub grass: StandardMaterial,
    pub leaves: StandardMaterial,
    pub trees: StandardMaterial,
    pub bush: StandardMaterial,
    /// Four sprigs side by side.
    pub sprigs: StandardMaterial,
}

/// How much ground `ground.jpg` shows, across and back from the front edge of the picture, in metres.
pub const GROUND: Vec2 = Vec2::new(128.0, 64.0);

/// Where that shows the ground at `x`, `z`.
pub fn ground(x: f32, z: f32) -> [f32; 2] {
    [(x + 63.0) / GROUND.x, z.abs() / GROUND.y]
}

/// A board along X with the middle of its upper side at `at`, so long, thick and wide, with the grain of
/// its own that `id` says.
pub fn plank(parts: &mut Parts, at: Vec3, size: Vec3, id: u32) {
    let row = (id * 5 % 8) as f32;
    let starts = crate::zones::cinema::hash(id, 91);
    let (thick, half) = (size.y, size.z * 0.5);
    // Up one edge, over the top with its corners taken off, down the other, and back along the lower
    // side; each of its flat sides has a point near both of its ends, so that it is lit as one.
    let round = [
        (-half, 0.004 - thick),
        (-half, -0.007),
        (-half + 0.002, -0.002),
        (-half + 0.007, 0.0),
        (-half + 0.011, 0.0),
        (half - 0.011, 0.0),
        (half - 0.007, 0.0),
        (half - 0.002, -0.002),
        (half, -0.007),
        (half, 0.004 - thick),
        (half - 0.004, -thick),
        (half - 0.009, -thick),
        (0.009 - half, -thick),
        (0.004 - half, -thick),
        (-half, 0.004 - thick),
    ];
    let last = round.len() - 1;
    parts.sheet(last as u32, 1, |u, v| {
        let on = u * last as f32;
        let low = (on as usize).min(last - 1);
        let (from, to) = (Vec2::from(round[low]), Vec2::from(round[low + 1]));
        let Vec2 { x: z, y } = from.lerp(to, on - low as f32);
        (
            at + Vec3::new((v - 0.5) * size.x, y, z),
            [
                starts + v * size.x / 2.1,
                (row + 0.04 + 0.92 * (z / size.z + 0.5)) / 8.0,
            ],
        )
    });
    // Its two ends.
    for side in [-1.0_f32, 1.0] {
        parts.sheet(1, 1, |u, v| {
            let z = (0.5 - u) * side * size.z;
            (
                at + Vec3::new(side * size.x * 0.5, -thick * (1.0 - v), z),
                [starts + 0.02 * v, (row + 0.5 + 0.3 * u) / 8.0],
            )
        });
    }
}

/// What shines by itself and shows `map`, as bright as `glow`, and takes no other light.
pub fn glows(scene: &mut Scene, map: TextureId, glow: f32) -> StandardMaterial {
    let black = crate::assets::register(scene, &Texture2D::solid_rgba8([0, 0, 0, 255], true));
    StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(black)
        .with_emissive_map(map)
        .with_emissive(glow)
        .with_double_sided(true)
        .with_rim(0.0)
}

impl Mats {
    /// Loads them, most of them from the rooms of the first three laps.
    pub fn load(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let mut from = |dir: &'static str, name: &str, metres: f32| {
            let mut there = BuildCtx {
                assets: ctx.assets,
                dir,
            };
            let made = there.material(scene, name, metres)?;
            BuildResult::Ok(made.with_rim(0.0))
        };
        let brass = from("observatory", "brass", 0.8)?
            .with_metallic(0.92)
            .with_normal_scale(0.4);
        let gilt = from("cinema", "gilt", 0.9)?.with_metallic(0.7);
        let iron = from("depot", "iron", 1.0)?
            .with_color_hex(0x8d8680)
            .with_metallic(0.7);
        let parquet = from("hotel", "parquet", 1.5)?
            .with_color_hex(0xc9b49c)
            .with_normal_scale(0.22)
            .with_clearcoat(0.42, 0.18);
        let panel = from("links", "reel_wainscot", 2.35)?.with_color_hex(0xb8a08c);
        let dark = from("cinema", "wood", 2.0)?.with_color_hex(0x8a7460);
        let leather = from("cinema", "leather", 0.8)?;
        let velvet = from("cinema", "curtain", 1.4)?.with_color_hex(0xb09080);
        let paving = from("deep-end", "deck", 1.6)?.with_color_hex(0xf6ead2);
        let lining = from("hall", "pooltile", 1.2)?;
        let trim = from("deep-end", "trim", 1.2)?;
        let stucco = from("whale", "skim", 2.4)?
            .with_color_hex(0xf0a486)
            .with_normal_scale(0.14);
        let boards = from("whale", "plank", 0.9)?
            .with_color_hex(0xffd2a0)
            .with_normal_scale(0.6);
        let canvas = from("links", "beach_canvas", 0.42)?.with_double_sided(true);
        let coral = from("links", "tube_wall_coral_clean", 2.0)?;
        let teal = from("links", "tube_wall_teal_clean", 2.0)?;
        // All of the ground from above, and the blades of its grass over that.
        let ground = ctx.texture(scene, "ground.jpg", crate::assets::TexKind::Color)?;
        let turf = ctx.texture(scene, "turf.jpg", crate::assets::TexKind::Data)?;
        let mut blades = DetailMap::new(turf);
        blades.uv_scale = [GROUND.x / 1.9, GROUND.y / 1.9];
        blades.albedo_strength = 0.85;
        blades.normal_strength = 0.7;
        let grass = StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.92)
            .with_albedo_map(ground)
            .with_detail_map(blades)
            .with_rim(0.0);
        let planks = ctx.texture(scene, "planks.jpg", crate::assets::TexKind::Color)?;
        let wood_grain = ctx.assets.grain(scene, Grain::Wood);
        let mut plank_detail = DetailMap::new(wood_grain);
        plank_detail.uv_scale = [4.2, 2.0];
        plank_detail.albedo_strength = 0.24;
        plank_detail.normal_strength = 0.52;
        let planks = StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.68)
            .with_albedo_map(planks)
            .with_detail_map(plank_detail)
            .with_rim(0.0);
        let hedge = ctx.texture(scene, "hedge.jpg", crate::assets::TexKind::Color)?;
        let leaves = StandardMaterial::from_hex(0xd2d6cc)
            .with_roughness(0.8)
            .with_albedo_map(hedge)
            .with_emissive_map(hedge)
            .with_emissive(0.06)
            .with_rim(0.0);
        let mut cut = |dir: &'static str, file: &str| {
            let mut there = BuildCtx {
                assets: ctx.assets,
                dir,
            };
            let map = there.texture(scene, file, crate::assets::TexKind::Color)?;
            BuildResult::Ok(
                StandardMaterial::from_hex(0xffffff)
                    .with_roughness(0.85)
                    .with_albedo_map(map)
                    .with_emissive_map(map)
                    .with_emissive(0.12)
                    .with_alpha_cutoff(0.4)
                    .with_alpha_to_coverage(true)
                    .with_cutout_mip_coverage(true)
                    .with_double_sided(true)
                    .with_translucency(0.45, 0xc8d860)
                    .with_rim(0.0),
            )
        };
        let trees = cut("cutting", "trees.png")?;
        let bush = cut("greenhouse", "bush.png")?;
        let sprigs = cut("cutting", "sprigs.png")?;
        let grain = ctx.assets.grain(scene, Grain::Stone);
        let white = Surface::grain(Grain::Stone, 0.4, 0.22, 0.2).fit(
            StandardMaterial::from_hex(0xefe8da)
                .with_roughness(0.45)
                .with_rim(0.0),
            Some(grain),
        );
        Ok(Self {
            brass,
            gilt,
            iron,
            parquet,
            panel,
            dark,
            leather,
            velvet,
            paving,
            lining,
            trim,
            stucco,
            boards,
            planks,
            canvas,
            coral,
            teal,
            white,
            grass,
            leaves,
            trees,
            bush,
            sprigs,
        })
    }
}

/// What is too small, too flat or too far from the sun for a shadow that anybody would miss.
const SHADELESS: [&str; 46] = [
    "picture",
    "wet",
    "kerb",
    "far-trees",
    "bulb",
    "strokes",
    "marks",
    "dial",
    "hand",
    "thread",
    "splicer",
    "tins",
    "cup",
    "plate",
    "grip",
    "wafer",
    "scoop",
    "inlay",
    "boards",
    "ceiling",
    "ribs",
    "panels",
    "cloth",
    "moulding",
    "lawn",
    "verge",
    "frames",
    "loungers",
    "saddle",
    "bottles",
    "shelves",
    "notices",
    "notices-back",
    "bore",
    "paths",
    "hook",
    "eye",
    "tubs",
    "cones",
    "puddle",
    "lamp",
    "desk-lamp",
    "way-in",
    "lip",
    // Its end hung over the grass as a thin black crescent, cut off short, that belonged to nothing.
    "flume",
    "flume-posts",
];

/// The room under construction.
pub struct Works<'a> {
    pub scene: &'a mut Scene,
    pub solids: Vec<Collider>,
    /// What gets its light from the volume: small things, and all that moves.
    pub loose: Vec<NodeId>,
    pub m: Mats,
}

impl Works<'_> {
    /// Puts something there for good.
    pub fn fix(&mut self, parts: Parts, look: StandardMaterial, name: &str) -> NodeId {
        let node = parts.spawn(self.scene, look, name, STILL);
        self.sorted(node, name)
    }

    /// Lets `node` cast no shadow if its name says that it need not.
    fn sorted(&mut self, node: NodeId, name: &str) -> NodeId {
        let own = name.strip_prefix("cutting-").unwrap_or(name);
        if SHADELESS.contains(&own) {
            self.unshaded(node);
        }
        node
    }

    /// The same for something too small or too thin for light of its own.
    pub fn trinket(&mut self, parts: Parts, look: StandardMaterial, name: &str) -> NodeId {
        let node = self.fix(parts, look, name);
        self.loose.push(node);
        node
    }

    /// Something that will move, modelled round its own middle.
    pub fn mover(&mut self, parts: Parts, look: StandardMaterial, name: &str, at: Vec3) -> NodeId {
        let node = parts.spawn(self.scene, look, name, Pose3::new(at, Quat::IDENTITY));
        self.loose.push(node);
        self.sorted(node, name)
    }

    /// A block from corner to corner that nobody walks through.
    pub fn solid(&mut self, a: Vec3, b: Vec3) {
        self.solids.push(Collider::aabb(a, b));
    }

    /// Lets `node` cast no shadow.
    pub fn unshaded(&mut self, node: NodeId) {
        if let Some(mut node) = self.scene.node_mut_by_id(node) {
            node.set_cast_shadow(false);
        }
    }
}

/// A box from corner to corner.
pub fn slab(parts: &mut Parts, a: Vec3, b: Vec3) {
    parts.cuboid((b - a).abs(), a.midpoint(b), Quat::IDENTITY);
}

/// Puts `node` somewhere else.
pub fn place(scene: &mut Scene, node: NodeId, pose: Pose3) {
    if let Some(place) = scene.transform_mut(node) {
        (place.position, place.rotation) = (pose.position, pose.rotation);
    }
}
