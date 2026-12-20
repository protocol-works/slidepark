//! What the office is made of: every stuff in it is one mesh of one material, and what has ink or
//! a colour of its own takes it from one sheet (`assets/links/office_sheet.webp`, drawn by
//! `assets/links/tools/office_sheet.py`).

use relic::prelude::*;

use super::shell::{DEEP, LONG};
use crate::assets::detail::{Grain, Surface};
use crate::assets::uv::rounded_box_m;
use crate::assets::{TexKind, register};
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult};

/// The stuffs. Big and flat ones have a place of their own in the room's lightmap, small ones take
/// the light of the place they stand in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stuff {
    /// Vinyl tiles, and the screed where they have come off.
    Floor,
    Slab,
    /// The wall over the dado, the dado, the ceiling's tiles and what has come down of them.
    Wall,
    Dado,
    Ceiling,
    Loose,
    /// Stove enamel: desks, cabinets, door frames, the ceiling's grid.
    Steel,
    Laminate,
    Wood,
    /// The chair's cover, and the screens'.
    Wool,
    Felt,
    /// Everything that has its colour from the sheet.
    Props,
    /// Chrome and bright steel.
    Metal,
}

impl Stuff {
    pub(super) const ALL: [Self; 13] = [
        Self::Floor,
        Self::Slab,
        Self::Wall,
        Self::Dado,
        Self::Ceiling,
        Self::Loose,
        Self::Steel,
        Self::Laminate,
        Self::Wood,
        Self::Wool,
        Self::Felt,
        Self::Props,
        Self::Metal,
    ];

    /// What its mesh is called; whatever is outside a tube has a name that says so.
    pub(super) const fn name(self) -> &'static str {
        match self {
            Self::Floor => "outside-office-floor",
            Self::Slab => "outside-office-slab",
            Self::Wall => "outside-office-wall",
            Self::Dado => "outside-office-dado",
            Self::Ceiling => "outside-office-ceiling",
            Self::Loose => "outside-office-loose",
            Self::Steel => "outside-office-steel",
            Self::Laminate => "outside-office-laminate",
            Self::Wood => "outside-office-wood",
            Self::Wool => "outside-office-wool",
            Self::Felt => "outside-office-felt",
            Self::Props => "outside-office-props",
            Self::Metal => "outside-office-metal",
        }
    }

    /// Whether it has a place of its own in the lightmap.
    pub(super) const fn mapped(self) -> bool {
        !matches!(self, Self::Props | Self::Metal)
    }
}

/// Plain colours on the sheet, in its order.
#[derive(Clone, Copy, Debug)]
#[allow(dead_code, reason = "the names of every square on the sheet")]
pub(super) enum Swatch {
    Cream,
    Green,
    Black,
    Charcoal,
    Red,
    Navy,
    Teal,
    Card,
    Manila,
    White,
    Grey,
    Brass,
    Clay,
    Foam,
    Umber,
    Rubber,
}

/// Pixels along a side of the sheet, and of one square of plain colour with the metres it covers.
const SHEET: f32 = 2048.0;
const SWATCH: (f32, f32) = (256.0, 0.35);

/// A part of the sheet: left, top, width and height in pixels, as `[left, top, right, bottom]`.
const fn part(x: f32, y: f32, w: f32, h: f32) -> [f32; 4] {
    // A pixel and a half in from the edge, so that no neighbour shows.
    const IN: f32 = 1.5;
    [
        (x + IN) / SHEET,
        (y + IN) / SHEET,
        (x + w - IN) / SHEET,
        (y + h - IN) / SHEET,
    ]
}

pub(super) const PLANNER: [f32; 4] = part(0.0, 0.0, 1100.0, 720.0);
pub(super) const WAIT: [f32; 4] = part(0.0, 720.0, 1024.0, 240.0);
pub(super) const NEXT: [f32; 4] = part(0.0, 960.0, 1024.0, 240.0);
pub(super) const TOWEL: [f32; 4] = part(1100.0, 0.0, 512.0, 384.0);
pub(super) const KEYS: [f32; 4] = part(1100.0, 384.0, 512.0, 336.0);
pub(super) const CORRIDOR: [f32; 4] = part(1612.0, 0.0, 256.0, 512.0);
pub(super) const LEAF: [f32; 4] = part(1868.0, 0.0, 90.0, 512.0);
pub(super) const DEAD_LEAF: [f32; 4] = part(1958.0, 0.0, 90.0, 512.0);
pub(super) const CLOCK: [f32; 4] = part(1612.0, 512.0, 256.0, 256.0);
pub(super) const TEA_MONEY: [f32; 4] = part(1868.0, 512.0, 180.0, 256.0);
pub(super) const MAT: [f32; 4] = part(1612.0, 930.0, 200.0, 260.0);
pub(super) const QUEUE: [f32; 4] = part(1820.0, 930.0, 220.0, 260.0);
pub(super) const MEMO: [f32; 4] = part(1040.0, 730.0, 280.0, 400.0);
pub(super) const LEDGER: [f32; 4] = part(1330.0, 730.0, 270.0, 400.0);
pub(super) const CARDS: [[f32; 4]; 2] = [
    part(1612.0, 780.0, 200.0, 140.0),
    part(1820.0, 780.0, 220.0, 140.0),
];
pub(super) const TYPEWRITER: [f32; 4] = part(0.0, 1200.0, 512.0, 200.0);
pub(super) const ADDER: [f32; 4] = part(512.0, 1200.0, 200.0, 200.0);
pub(super) const DIAL: [f32; 4] = part(712.0, 1200.0, 200.0, 200.0);
pub(super) const LAMP: [f32; 4] = part(1530.0, 1200.0, 512.0, 256.0);

/// One of the six spines of the box files.
pub(super) fn spine(k: usize) -> [f32; 4] {
    part(912.0 + 100.0 * (k % 6) as f32, 1200.0, 100.0, 336.0)
}

/// Things being put together, kept apart by what they are made of.
#[derive(Default)]
pub(super) struct Set {
    parts: [Parts; Stuff::ALL.len()],
}

impl Set {
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// What is made of `stuff`, its texture coordinates in metres.
    pub(super) fn of(&mut self, stuff: Stuff) -> &mut Parts {
        &mut self.parts[stuff as usize]
    }

    /// Adds another set, modelled round its own origin, moved by `world`.
    pub(super) fn place(&mut self, other: Self, world: Mat4) {
        for (mine, theirs) in self.parts.iter_mut().zip(other.parts) {
            mine.add(&theirs.mesh(), world);
        }
    }

    /// A box with its edges broken, light on triangles.
    pub(super) fn slab(&mut self, stuff: Stuff, size: Vec3, at: Vec3) {
        let mesh = rounded_box_m(size, 0.0035_f32.min(size.min_element() * 0.4), 1);
        self.of(stuff).add(&mesh, Mat4::from_translation(at));
    }

    /// Whatever `build` makes, in a plain colour off the sheet.
    pub(super) fn dab(&mut self, swatch: Swatch, build: impl FnOnce(&mut Parts)) {
        let mut parts = Parts::new();
        build(&mut parts);
        let mut mesh = parts.mesh();
        let widest = |axis: usize| {
            mesh.vertices
                .iter()
                .fold(0.0, |m, v| v.uv[axis].abs().max(m))
        };
        // What is longer than the square is wide has its mottling stretched to fit.
        let most = 0.9 * SWATCH.1;
        let scale = [0, 1].map(|axis| most / most.max(widest(axis)));
        let k = swatch as usize;
        let corner = [(k % 8) as f32, 6.0 + (k / 8) as f32].map(|c| c * SWATCH.0 + 0.04 * SWATCH.0);
        for v in &mut mesh.vertices {
            for (axis, uv) in v.uv.iter_mut().enumerate() {
                let metres = uv.abs() * scale[axis];
                *uv = (corner[axis] + metres / SWATCH.1 * SWATCH.0) / SHEET;
            }
        }
        self.of(Stuff::Props).add(&mesh, Mat4::IDENTITY);
    }

    /// A box in a plain colour.
    pub(super) fn block(&mut self, swatch: Swatch, size: Vec3, at: Vec3) {
        self.dab(swatch, |p| {
            let mesh = rounded_box_m(size, size.min_element() * 0.22, 1);
            p.add(&mesh, Mat4::from_translation(at));
        });
    }

    /// A picture off the sheet centred on `at`, cut up finely enough to take the light of where it
    /// is.
    pub(super) fn picture(&mut self, at: Vec3, right: Vec3, up: Vec3, [x0, y0, x1, y1]: [f32; 4]) {
        let cuts = |way: Vec3| (way.length() / 0.12).ceil().clamp(1.0, 12.0) as u32;
        (self.of(Stuff::Props)).sheet(cuts(right), cuts(up), |u, v| {
            let uv = [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v];
            (at + right * (u - 0.5) + up * (v - 0.5), uv)
        });
    }

    /// The finished meshes.
    pub(super) fn finish(self) -> impl Iterator<Item = (Stuff, MeshData)> {
        (Stuff::ALL.into_iter().zip(self.parts)).map(|(stuff, parts)| (stuff, parts.mesh()))
    }
}

/// The sheet, registered with `scene`.
pub(super) fn sheet(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<TextureId> {
    let texture = (ctx.assets).texture("links/office_sheet.webp", TexKind::Color)?;
    Ok(register(scene, &texture))
}

/// The material of `stuff`.
pub(super) fn material(
    ctx: &mut BuildCtx<'_>,
    scene: &mut Scene,
    stuff: Stuff,
) -> BuildResult<StandardMaterial> {
    let stone = |metres, albedo, normal| Surface::grain(Grain::Stone, metres, albedo, normal);
    let mut made = |dir: &str, name: &str, tile: f32, surface: Surface| {
        ctx.assets.material_with(scene, dir, name, tile, surface)
    };
    let gain = |mut m: StandardMaterial, hex: u32, by: f32| {
        m = m.with_color_hex(hex);
        m.color = m.color.map(|c| c * by);
        m
    };
    Ok(match stuff {
        // Its coordinates are places in the picture of six tiles by six, not metres.
        Stuff::Floor => made("links", "office_vinyl", 1.0, stone(0.17, 0.22, 0.10))?
            .with_roughness(0.24)
            .with_normal_scale(0.5)
            .with_double_sided(true),
        Stuff::Slab => gain(made("hall", "slab", 1.6, Surface::NONE)?, 0x8a8272, 0.55),
        Stuff::Wall => gain(
            made("whale", "grime", 2.2, stone(0.37, 0.2, 0.2))?,
            0xfff0c8,
            0.92,
        )
        .with_roughness(0.85)
        .with_normal_scale(0.5),
        Stuff::Dado => made("cinema", "panel", 1.7, stone(0.31, 0.2, 0.2))?
            .with_color_hex(0xb9d0c4)
            .with_roughness(0.42),
        Stuff::Ceiling | Stuff::Loose => {
            gain(made("hall", "ceiling", 1.0, Surface::NONE)?, 0xffeed2, 1.05)
                .with_roughness(0.95)
                .with_double_sided(true)
        }
        Stuff::Steel => made("links", "office_steel", 0.8, stone(0.21, 0.25, 0.2))?
            .with_roughness(0.40)
            .with_normal_scale(0.45),
        Stuff::Laminate => made("links", "office_laminate", 1.1, stone(0.27, 0.2, 0.06))?
            .with_roughness(0.30)
            .with_clearcoat(0.2, 0.3),
        Stuff::Wood => gain(made("hall", "wood", 1.3, Surface::NONE)?, 0xffd9ac, 1.55)
            .with_roughness(0.46)
            .with_normal_scale(0.35)
            .with_clearcoat(0.15, 0.4),
        Stuff::Wool => made("links", "office_wool", 0.26, Surface::NONE)?
            .with_roughness(0.95)
            .with_normal_scale(1.2),
        Stuff::Felt => {
            let cloth = made("links", "office_wool", 0.22, stone(0.6, 0.5, 0.2))?;
            StandardMaterial {
                albedo_map: None,
                ..cloth.with_color_hex(0x54706c).with_roughness(0.97)
            }
        }
        Stuff::Props => plain(0xffffff, 0.46, 0.0)
            .with_albedo_map(sheet(ctx, scene)?)
            .with_clearcoat(0.12, 0.35)
            .with_double_sided(true),
        Stuff::Metal => {
            let grain = ctx.assets.grain(scene, Grain::Stone);
            stone(0.16, 0.35, 0.16).fit(plain(0xc4c2ba, 0.26, 1.0), Some(grain))
        }
    })
}

/// The floor again a hair higher, with the coordinates of the picture of its dirt, which lies over
/// all of it once.
pub(super) fn worn(floor: &MeshData) -> MeshData {
    let mut mesh = floor.clone();
    let (long, deep) = (LONG.1 - LONG.0, DEEP.1 - DEEP.0);
    for v in &mut mesh.vertices {
        v.uv = [(v.pos[0] - LONG.0) / long, (-v.pos[2] - DEEP.0) / deep];
        v.pos[1] += 0.0012;
    }
    mesh
}

/// What lies on the floor: dust everywhere but where people walked, and the line of a tide.
pub(super) fn dirt(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<StandardMaterial> {
    let map = (ctx.assets).texture("links/office_wear.webp", TexKind::Color)?;
    Ok(plain(0xffffff, 0.92, 0.0)
        .with_albedo_map(register(scene, &map))
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false))
}
