//! What the hotel is made of: surfaces that are a ruin today and new in 1936, and heaps that gather
//! everything of one surface into one mesh.

use std::collections::BTreeMap;

use relic::core::Vertex;
use relic::prelude::*;

use super::plan::Cell;
use crate::assets::{TexKind, register};
use crate::interact::kit::{Parts, plain};
use crate::interact::things::Stuff;
use crate::zone::{BuildCtx, BuildResult, Collider};

/// A surface.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Skin {
    Wallpaper,
    /// The paper of the bar, of the bedroom, the walls of the ballroom and of the bathroom.
    Fans,
    Stripe,
    Panel,
    Tile,
    Plaster,
    Marble,
    Checker,
    Carpet,
    Parquet,
    Wood,
    Velvet,
    Curtain,
    Ticking,
    Linen,
    Brass,
    Iron,
    Black,
    Leather,
    Enamel,
    Boards,
    Canvas,
    Stencil,
    Map,
    Sky,
    Pane,
    Soil,
    Bark,
    Frond,
    Ivy,
    Lamp,
    Glass,
    Water,
    Paper,
    Red,
    Husk,
}

/// When something is there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum When {
    /// In both years, in its material of either.
    Both,
    Today,
    Film,
}

/// How something takes the baked light.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Kind {
    /// From a lightmap of its own: walls, floors, big things.
    Shell,
    /// From the air around it: furniture and everything small.
    Prop,
    /// As [`Kind::Prop`], and left out where there is no strength to spare.
    Fine,
    /// As [`Kind::Prop`], and goes down with the safe when something lands on it: the safe, and the
    /// mattresses under it, which give.
    Sinks,
    Gives,
}

/// How much of today's light is left for the film.
const FILL: f32 = 0.24;

/// Every surface as it is today and as it was.
pub struct Skins(BTreeMap<Skin, (StandardMaterial, StandardMaterial)>);

impl Skins {
    /// Loads them.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene, stuff: &Stuff) -> BuildResult<Self> {
        let mut all = BTreeMap::new();
        let mut same = |skin: Skin, material: StandardMaterial, worn: f32| {
            let mut old = material;
            old.color = old.color.map(|c| c * worn);
            old.roughness = (old.roughness * 1.25).min(1.0);
            old.clearcoat = 0.0;
            all.insert(skin, (old.with_rim(0.0), material.with_rim(0.0)));
        };
        // Polished: its veins are colour and not relief.
        let mut marble = ctx.material(scene, "marble", 1.6)?;
        marble.normal_map = None;
        same(Skin::Marble, marble, 0.72);
        let checker = ctx.material(scene, "checker", 2.4)?;
        same(Skin::Checker, checker, 0.55);
        // Waxed, but by now by many feet: a lamp behind it is not to set every scratch alight.
        let parquet = ctx.material(scene, "parquet", 1.5)?.with_roughness(1.0);
        same(Skin::Parquet, parquet, 0.75);
        let bark = ctx.material(scene, "bark", 1.1)?;
        same(Skin::Bark, bark, 1.0);
        let ticking = ctx.material(scene, "ticking", 0.7)?.with_roughness(1.0);
        same(Skin::Ticking, ticking, 0.6);
        let mut cinema = |name: &str, tile: f32| ctx.assets.material(scene, "cinema", name, tile);
        let wood = cinema("wood", 1.2)?.with_clearcoat(0.35, 0.25);
        same(Skin::Wood, wood, 0.7);
        same(Skin::Velvet, cinema("velvet", 1.0)?, 0.75);
        same(Skin::Curtain, cinema("curtain", 1.4)?, 0.75);
        same(Skin::Leather, cinema("leather", 1.0)?, 0.8);
        same(Skin::Boards, cinema("boards", 1.5)?, 0.9);
        let salmon = cinema("plaster", 2.4)?;
        let soil = ctx.assets.material(scene, "greenhouse", "soil", 0.9)?;
        same(Skin::Soil, soil, 1.0);
        same(
            Skin::Linen,
            stuff.matt(0xded8ca).with_double_sided(true),
            0.6,
        );
        same(Skin::Brass, stuff.metal(0xc79a4b, 0.26), 0.55);
        same(Skin::Iron, stuff.metal(0x3b3c40, 0.45), 0.8);
        let black = plain(0x0c0b0c, 0.16, 0.0).with_clearcoat(0.9, 0.06);
        same(Skin::Black, black, 1.0);
        same(Skin::Enamel, plain(0xe9e6dd, 0.2, 0.0), 0.65);
        same(Skin::Paper, stuff.matt(0xe6dfca), 0.6);
        same(Skin::Red, stuff.paint(0xb3271e), 0.8);
        same(Skin::Husk, stuff.matt(0x5c4024), 1.0);
        let glass = StandardMaterial::glass(0xdfe8ea, 0.22).with_roughness(0.08);
        same(Skin::Glass, glass, 1.0);
        same(Skin::Water, plain(0x5d7178, 0.07, 0.0), 1.0);
        // Surfaces that have a picture of their own for either year, with authored roughness maps.
        let mut pair = |name: &str, tile: f32, rough: f32| -> BuildResult<_> {
            let new = ctx.material(scene, name, tile)?.with_roughness(rough);
            let old = ctx.material(scene, &format!("{name}-old"), tile)?;
            Ok((old.with_roughness(1.0).with_rim(0.0), new.with_rim(0.0)))
        };
        all.insert(Skin::Wallpaper, pair("wallpaper", 1.5, 1.0)?);
        all.insert(Skin::Carpet, pair("carpet", 1.7, 1.0)?);
        all.insert(Skin::Fans, pair("fans", 1.9, 1.0)?);
        all.insert(Skin::Stripe, pair("stripe", 1.28, 1.0)?);
        all.insert(Skin::Panel, pair("panel", 3.0, 1.0)?);
        all.insert(Skin::Tile, pair("tile", 1.28, 1.0)?);
        // What is plaster today was canvas on frames, which is what a film set is made of.
        let linen = ctx.material(scene, "canvas", 2.6)?.with_roughness(1.0);
        all.insert(Skin::Plaster, (salmon.with_rim(0.0), linen.with_rim(0.0)));
        // Lamps burn in 1936.
        // Pleated silk: bright enough to be lit, and no brighter than shows its folds.
        let folds = scene.add_texture(super::canvas::folds());
        let mut shade = plain(0xf6e6c4, 0.7, 0.0)
            .with_double_sided(true)
            .with_albedo_map(folds)
            .with_uv_scale(10.0, 10.0);
        shade.emissive_map = Some(folds);
        all.insert(
            Skin::Lamp,
            (
                plain(0x8d8069, 0.8, 0.0).with_double_sided(true),
                shade.with_emissive(0.85),
            ),
        );
        let mut cut = |dir: &str, file: &str| -> BuildResult<StandardMaterial> {
            let texture = ctx
                .assets
                .texture(&format!("{dir}/{file}"), TexKind::Color)?;
            Ok(StandardMaterial::new([1.0; 3], 0.0, 0.75)
                .with_albedo_map(register(scene, &texture))
                .with_alpha_cutoff(0.42)
                .with_double_sided(true)
                .with_rim(0.0))
        };
        let frond = cut("cinema", "frond_albedo.png")?;
        all.insert(Skin::Frond, (frond, frond));
        let ivy = cut("cinema", "ivy_albedo.png")?;
        all.insert(Skin::Ivy, (ivy, ivy));
        let stencil = cut("hotel", "stencil.png")?.with_double_sided(false);
        all.insert(Skin::Stencil, (stencil.with_color_hex(0x9a917f), stencil));
        let globe = ctx
            .assets
            .texture("hotel/globe_albedo.jpg", TexKind::Color)?;
        let globe = StandardMaterial::new([1.0; 3], 0.0, 0.32)
            .with_albedo_map(register(scene, &globe))
            .with_rim(0.0);
        all.insert(Skin::Map, (globe.with_color_hex(0x9a8f7c), globe));
        let sky = ctx.assets.texture("greenhouse/sky.jpg", TexKind::Color)?;
        let sky = StandardMaterial::new([1.0; 3], 0.0, 0.95)
            .with_albedo_map(register(scene, &sky))
            .with_rim(0.0);
        all.insert(Skin::Sky, (sky.with_color_hex(0xb0aca0), sky));
        // Glass that nobody has washed, with the evening behind it; at night it is black.
        let pane = plain(0xffb870, 0.5, 0.0).with_emissive(1.4);
        all.insert(Skin::Pane, (pane, plain(0x0b0b0c, 0.12, 0.0)));
        let stairs = scene.add_texture(super::canvas::stairs());
        let flat = StandardMaterial::new([1.0; 3], 0.0, 0.92)
            .with_albedo_map(stairs)
            .with_double_sided(true)
            .with_rim(0.0);
        all.insert(Skin::Canvas, (flat.with_color_hex(0xb8ab94), flat));
        // By 1936's lamps the daylight that is baked in is only the fill: every surface takes less of
        // it, and the lamps are the stronger for it.
        for (_, film) in all.values_mut() {
            film.color = film.color.map(|c| c * FILL);
        }
        // Dark reds and browns come out black on this film, and were painted lighter for it.
        for skin in [
            Skin::Wood,
            Skin::Parquet,
            Skin::Velvet,
            Skin::Leather,
            Skin::Curtain,
        ] {
            if let Some((_, film)) = all.get_mut(&skin) {
                film.color = film.color.map(|c| c * 1.8);
            }
        }
        if let Some((_, film)) = all.get_mut(&Skin::Parquet) {
            film.normal_map = None;
        }
        // And what is white already would burn a hole in it.
        for skin in [Skin::Marble, Skin::Enamel, Skin::Linen] {
            if let Some((_, film)) = all.get_mut(&skin) {
                film.color = film.color.map(|c| c * 0.68);
            }
        }
        if let Some((_, film)) = all.get_mut(&Skin::Linen) {
            film.color = film.color.map(|c| c * 0.72);
        }
        Ok(Self(all))
    }

    /// Every surface there is.
    pub fn all(&self) -> Vec<Skin> {
        self.0.keys().copied().collect()
    }

    /// `skin` today and in 1936.
    pub fn of(&self, skin: Skin) -> (StandardMaterial, StandardMaterial) {
        self.0.get(&skin).copied().unwrap_or_else(|| {
            let grey = plain(0x808080, 0.8, 0.0);
            (grey, grey)
        })
    }
}

/// The set while it is being built.
pub struct Set {
    heaps: BTreeMap<(Kind, When, Skin), Vec<MeshData>>,
    /// What is solid.
    pub solid: Vec<Collider>,
}

/// Something that takes parts, all of one kind, turned and put somewhere.
pub struct Place<'a> {
    set: &'a mut Set,
    world: Mat4,
    kind: Kind,
    when: When,
}

/// The space of somebody who stands in `cell`: the middle of the front edge of its floor, `+Y` up,
/// `-Z` in.
pub fn room(cell: Cell) -> Mat4 {
    Mat4::from_rotation_translation(cell.turn(), cell.foot())
}

impl Set {
    /// Nothing yet.
    pub fn new() -> Self {
        Self {
            heaps: BTreeMap::new(),
            solid: Vec::new(),
        }
    }

    /// Adds `parts` where `world` puts them.
    pub fn put(&mut self, key: (Kind, When, Skin), parts: Parts, world: Mat4) {
        let mesh = parts.mesh();
        let heap = self.heaps.entry(key).or_default();
        let full = |heap: &MeshData| heap.vertices.len() + mesh.vertices.len() > 65_000;
        if heap.last().is_none_or(full) {
            heap.push(MeshData::new(Vec::new(), Vec::new()));
        }
        let Some(to) = heap.last_mut() else {
            return;
        };
        let base = to.vertices.len() as u16;
        let turn = world.inverse().transpose();
        to.vertices.extend(mesh.vertices.iter().map(|v| {
            let at = world.transform_point3(Vec3::from(v.pos));
            let normal = turn.transform_vector3(Vec3::from(v.normal));
            Vertex::new(at.to_array(), normal.normalize_or(Vec3::Y).to_array(), v.uv)
        }));
        to.indices.extend(mesh.indices.iter().map(|i| base + i));
    }

    /// Takes everything at `world`.
    pub fn at(&mut self, world: Mat4, kind: Kind, when: When) -> Place<'_> {
        Place {
            set: self,
            world,
            kind,
            when,
        }
    }

    /// A box between two corners that is solid as well.
    pub fn block(&mut self, skin: Skin, min: Vec3, max: Vec3) {
        let mut parts = Parts::new();
        parts.cuboid((max - min).abs(), (min + max) * 0.5, Quat::IDENTITY);
        self.put((Kind::Shell, When::Both, skin), parts, Mat4::IDENTITY);
        self.solid.push(Collider::aabb(min, max));
    }

    /// Puts all of it into `scene`. Returns what gets no lightmap.
    pub fn spawn(self, scene: &mut Scene, skins: &Skins) -> (Vec<NodeId>, Vec<Collider>) {
        let mut loose = Vec::new();
        for ((kind, when, skin), heap) in self.heaps {
            let (today, film) = skins.of(skin);
            let material = if when == When::Film { film } else { today };
            // Nobody misses the shadow of a door handle or painted wall stencil.
            let slight = matches!(
                skin,
                Skin::Glass
                    | Skin::Brass
                    | Skin::Paper
                    | Skin::Enamel
                    | Skin::Lamp
                    | Skin::Pane
                    | Skin::Stencil
            );
            for mesh in heap {
                let node = scene.add(
                    Mesh::new(Geometry::custom(mesh), material)
                        .with_name(name(kind, when, skin))
                        .with_cast_shadow(kind != Kind::Fine && !slight),
                );
                if kind != Kind::Shell {
                    loose.push(node);
                }
            }
        }
        (loose, self.solid)
    }
}

/// What is in the name of every mesh that is there only today.
pub const TODAY: &str = "-Today-";

/// What the mesh of a heap is called.
pub fn name(kind: Kind, when: When, skin: Skin) -> String {
    let detail = match kind {
        Kind::Fine => "flat-",
        Kind::Sinks => "sinks-",
        Kind::Gives => "gives-",
        Kind::Shell | Kind::Prop => "",
    };
    format!("{detail}hotel-{when:?}-{skin:?}")
}

impl Place<'_> {
    /// Adds what `make` makes, in `skin`.
    pub fn of(&mut self, skin: Skin, make: impl FnOnce(&mut Parts)) -> &mut Self {
        let mut parts = Parts::new();
        make(&mut parts);
        self.set
            .put((self.kind, self.when, skin), parts, self.world);
        self
    }

    /// The same place, a step further.
    pub fn moved(&mut self, by: Mat4) -> Place<'_> {
        Place {
            world: self.world * by,
            kind: self.kind,
            when: self.when,
            set: self.set,
        }
    }

    /// The same place, for what is there at another time.
    pub fn only(&mut self, when: When) -> Place<'_> {
        Place {
            world: self.world,
            kind: self.kind,
            when,
            set: self.set,
        }
    }

    /// The same place, for small things.
    pub fn fine(&mut self) -> Place<'_> {
        Place {
            world: self.world,
            kind: Kind::Fine,
            when: self.when,
            set: self.set,
        }
    }

    /// Makes a box of its own space solid.
    pub fn solid(&mut self, min: Vec3, max: Vec3) -> &mut Self {
        let (_, turn, _) = self.world.to_scale_rotation_translation();
        self.set.solid.push(Collider::Box {
            center: self.world.transform_point3((min + max) * 0.5),
            half_extents: (max - min).abs() * 0.5,
            rotation: turn,
        });
        self
    }
}

/// A turn about the upright and a step.
pub fn step(x: f32, y: f32, z: f32, yaw: f32) -> Mat4 {
    Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), Vec3::new(x, y, z))
}

/// A flat rectangle from `corner` along `across` and `along`, whose texture coordinates are `uv` at
/// the corner and grow by `du` and `dv` (metres) on the way.
pub fn quad(
    parts: &mut Parts,
    corner: Vec3,
    (across, along): (Vec3, Vec3),
    uv: impl Fn(Vec3) -> [f32; 2],
) {
    let cells = |v: Vec3| ((v.length() / 1.6).ceil() as u32).max(1);
    parts.sheet(cells(across), cells(along), |u, v| {
        let at = corner + across * u + along * v;
        (at, uv(at))
    });
}

/// `whole` without `hole`, as rectangles `(low, high)`.
pub fn without(whole: (Vec2, Vec2), hole: Option<(Vec2, Vec2)>) -> Vec<(Vec2, Vec2)> {
    let (low, high) = whole;
    let Some((a, b)) = hole else {
        return vec![whole];
    };
    let (a, b) = (a.clamp(low, high), b.clamp(low, high));
    if a.x >= b.x || a.y >= b.y {
        return vec![whole];
    }
    [
        (low, Vec2::new(a.x, high.y)),
        (Vec2::new(b.x, low.y), high),
        (Vec2::new(a.x, low.y), Vec2::new(b.x, a.y)),
        (Vec2::new(a.x, b.y), Vec2::new(b.x, high.y)),
    ]
    .into_iter()
    .filter(|(l, h)| h.x - l.x > 1e-3 && h.y - l.y > 1e-3)
    .collect()
}

/// A number between 0 and 1 that is always the same for the same `n` and `salt`.
pub fn hash(n: u32, salt: u32) -> f32 {
    let mut h = n
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add(salt.wrapping_mul(0x85EB_CA77));
    h ^= h >> 15;
    h = h.wrapping_mul(0xC2B2_AE3D);
    h ^= h >> 13;
    h = h.wrapping_mul(0x27D4_EB2F);
    h ^= h >> 16;
    (h & 0x00FF_FFFF) as f32 / 16_777_216.0
}
