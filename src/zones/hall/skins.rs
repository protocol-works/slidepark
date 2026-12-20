//! The skins of the nine slides: a photograph of worn white gelcoat, dyed in each slide's own
//! colour. Dye alone would only darken it; here what has chalked is paler than the colour, what is
//! dirt, rust or bare glass fibre keeps its own, and the wear is where the water and the people
//! were.

use relic::prelude::*;

use super::geo::{hash, smooth};
use super::trough::{END, JOINTS, LIP, skin, station};
use crate::route::MOUTHS;

/// How bright clean gelcoat is in the photographs.
const CLEAN: f32 = 0.9;
/// What the sun and the chlorine made of every colour in the end, and lime.
const CHALK: [f32; 3] = [0.8, 0.795, 0.75];
/// The green that grows where it stays wet, and the black in the corners.
const ALGAE: [f32; 3] = [0.2, 0.235, 0.12];
const MOULD: [f32; 3] = [0.1, 0.105, 0.09];

/// Soft noise over a slide: one value for each cell of a grid, whole numbers of them each way.
struct Cloud {
    salt: u32,
    cells: Vec2,
}

impl Cloud {
    fn at(&self, u: f32, v: f32) -> f32 {
        let p = Vec2::new(u, v) * self.cells;
        let (i, f) = (p.floor(), p - p.floor());
        let f = f * f * (Vec2::splat(3.0) - 2.0 * f);
        // It closes in itself, as the photographs do.
        let cell = |x: f32, y: f32| {
            let at = (i + Vec2::new(x, y)).rem_euclid(self.cells);
            hash(at.x as i32, at.y as i32, self.salt)
        };
        let low = cell(0.0, 0.0) + (cell(1.0, 0.0) - cell(0.0, 0.0)) * f.x;
        let high = cell(0.0, 1.0) + (cell(1.0, 1.0) - cell(0.0, 1.0)) * f.x;
        low + (high - low) * f.y
    }
}

/// The slides whose skins tell a story of their own: the one by the windows, the one full of leaves,
/// the one somebody still polishes, and the one that is furred up.
const BLEACHED: usize = 0;
const LITTERED: usize = 1;
pub(super) const POLISHED: usize = 4;
const LIMED: usize = 7;

/// How worn a place is, each `0..1`.
#[derive(Default)]
struct Wear {
    chalk: f32,
    algae: f32,
    mould: f32,
    /// How much of the dirt has been rubbed off.
    clean: f32,
}

/// What is left of a swimming ring that lay at `(z, s)` while everything round it bleached.
fn ring(z: f32, s: f32) -> f32 {
    let d = Vec2::new(z + 5.0, s - 0.42).length();
    smooth(0.43, 0.4, d) * smooth(0.17, 0.2, d)
}

fn mix(a: [f32; 3], b: [f32; 3], k: f32) -> [f32; 3] {
    std::array::from_fn(|c| a[c] + (b[c] - a[c]) * k)
}

/// `photo` in `colour`, worn at each place of it as `wear` says.
fn dyed(photo: &Texture2D, colour: u32, wear: impl Fn(f32, f32) -> Wear) -> Texture2D {
    let (wide, high) = (photo.width() as usize, photo.height() as usize);
    let dye = relic::core::color::hex_rgb(colour);
    let mut out = Vec::with_capacity(wide * high * 4);
    for (k, texel) in photo.rgba().as_chunks::<4>().0.iter().enumerate() {
        let (x, y) = (k % wide, k / wide);
        let p: [f32; 3] = std::array::from_fn(|c| f32::from(texel[c]) / 255.0);
        let wear = wear(
            (x as f32 + 0.5) / wide as f32,
            (y as f32 + 0.5) / high as f32,
        );
        let light = (p[0] * 0.3 + p[1] * 0.59 + p[2] * 0.11) / CLEAN;
        let tint = p[0].max(p[1]).max(p[2]) - p[0].min(p[1]).min(p[2]);
        let dirt = smooth(0.07, 0.3, tint + (0.72 - light).max(0.0) * 1.1);
        let grain = light.min(1.06);
        let skin = mix(dye, CHALK, wear.chalk).map(|c| c * grain);
        let skin = mix(skin, p, dirt * (1.0 - wear.clean));
        let skin = mix(skin, ALGAE.map(|c| c * grain), wear.algae);
        let skin = mix(skin, MOULD, wear.mould);
        out.extend(skin.map(|c| (c.clamp(0.0, 1.0) * 255.0 + 0.5) as u8));
        out.push(255);
    }
    Texture2D::from_rgba8(photo.width(), photo.height(), out).with_anisotropy(photo.anisotropy())
}

/// The inside of slide `index` in `colour`.
pub(super) fn inside(photo: &Texture2D, index: usize, colour: u32) -> Texture2D {
    let salt = 40 + 7 * index as u32;
    let cloud = |k: u32, x: f32, y: f32| Cloud {
        salt: salt + k,
        cells: Vec2::new(x, y),
    };
    let (broad, spots) = (cloud(0, 7.0, 5.0), cloud(1, 60.0, 34.0));
    let (streaks, banks) = (cloud(2, 9.0, 90.0), cloud(3, 13.0, 2.0));
    dyed(photo, colour, |u, v| {
        let (z, s) = station(index, u, v);
        let (_, out) = skin(z.clamp(LIP, END), s);
        let patch = broad.at(u, v);
        let speck = spots.at(u, v);
        let side = s.abs();
        // For thirty summers the water ran down the middle, and left its lime at either bank.
        let bank = 0.4 + 0.12 * (banks.at(u, if s < 0.0 { 0.2 } else { 1.2 }) - 0.5);
        let lime = smooth(0.1, 0.0, (side - bank).abs()) * (0.35 + 0.65 * streaks.at(u, v));
        let bed = smooth(bank, bank - 0.12, side) * streaks.at(u, v);
        // People sat down on the last metre, and stood up from it.
        let seat = smooth(END - 1.5, END - 0.5, z) * smooth(0.55, 0.25, side);
        let up = 1.0 - out.y.clamp(0.0, 1.0);
        let chalk = 0.1 + 0.34 * patch * patch + 0.5 * lime + 0.16 * bed + 0.16 * seat;
        // It stays wet under the last of the water and in every joint.
        let joint = JOINTS
            .iter()
            .chain(&[LIP, END])
            .map(|at| (z - at).abs())
            .fold(1.0, f32::min);
        let low = smooth(0.5, 0.0, up) * smooth(bank - 0.16, bank + 0.02, side);
        let damp = low * smooth(0.35, 0.8, patch + 0.5 * speck - 0.2);
        let crack = smooth(0.09, 0.0, joint) * (0.25 + 0.75 * speck);
        let mut wear = Wear {
            chalk: chalk.min(0.85),
            algae: (0.55 * damp * speck + 0.3 * crack * smooth(0.9, 0.3, up)).min(0.8),
            mould: (0.55 * crack * crack + 0.5 * smooth(0.82, 1.0, speck) * low).min(0.75),
            clean: 0.0,
        };
        match index {
            // The sun from the windows falls on its far side.
            BLEACHED => {
                let sun = smooth(-0.25, 0.4, s) * smooth(-7.9, -6.6, z) * (1.0 - ring(z, s));
                wear.chalk = (wear.chalk + sun * (0.6 + 0.2 * speck)).min(0.93);
                wear.algae *= 1.0 - sun;
            }
            // Tea, after thirty autumns.
            LITTERED => wear.algae = (wear.algae + 0.4 * patch * speck + 0.25 * low).min(0.85),
            POLISHED => {
                let left = smooth(-6.4, -7.4, z) * 0.6 + 0.25 * crack;
                wear = Wear {
                    chalk: 0.12 * wear.chalk,
                    algae: wear.algae * left,
                    mould: wear.mould * left,
                    clean: 0.95 * (1.0 - left),
                };
            }
            LIMED => {
                let run = smooth(0.2, 0.36, side) * (0.4 + 0.6 * streaks.at(u, v));
                wear.chalk = (wear.chalk + run * smooth(-3.6, -6.4, z)).min(0.96);
            }
            _ => {}
        }
        wear
    })
}

/// The outside of slide `index` in `colour`: `v` runs from the rim to the floor.
pub(super) fn outside(photo: &Texture2D, index: usize, colour: u32) -> Texture2D {
    let salt = 120 + 7 * index as u32;
    let broad = Cloud {
        salt,
        cells: Vec2::new(4.0, 3.0),
    };
    let spots = Cloud {
        salt: salt + 1,
        cells: Vec2::new(40.0, 24.0),
    };
    dyed(photo, colour, |u, v| {
        let (patch, speck) = (broad.at(u, v), spots.at(u, v));
        // Hands and the light have had the rim, the mop and the damp the foot.
        let rim = smooth(0.16, 0.02, v);
        let foot = smooth(0.84, 1.0, v);
        let sun = if index == BLEACHED { 0.45 } else { 0.0 };
        let clean = if index == POLISHED { 0.8 } else { 0.0 };
        Wear {
            chalk: ((0.1 + 0.32 * patch * patch + 0.3 * rim * speck) * (1.0 - clean)
                + sun * smooth(1.0, 0.7, v))
            .min(0.85),
            algae: (0.5 * foot * speck).min(0.7) * (1.0 - clean),
            mould: 0.5 * smooth(0.95, 1.0, v) * speck * (1.0 - clean),
            clean,
        }
    })
}

/// The tenth slide in `colour`, inside and out: nobody has ever gone down it, but it has hung there
/// as long as the others have stood.
pub(super) fn tenth(photo: &Texture2D, colour: u32) -> Texture2D {
    let broad = Cloud {
        salt: 190,
        cells: Vec2::new(9.0, 4.0),
    };
    let bands = Cloud {
        salt: 191,
        cells: Vec2::new(40.0, 3.0),
    };
    dyed(photo, colour, |u, v| {
        let patch = broad.at(u, v);
        Wear {
            chalk: 0.06 + 0.3 * patch * patch + 0.14 * bands.at(u, v),
            ..Wear::default()
        }
    })
}

/// Both skins of all nine slides, registered with `scene`.
pub(super) fn all(
    scene: &mut Scene,
    (within, without): (&Texture2D, &Texture2D),
    colours: &[u32; MOUTHS],
) -> [[TextureId; 2]; MOUTHS] {
    std::array::from_fn(|index| {
        [
            scene.add_texture(inside(within, index, colours[index])),
            scene.add_texture(outside(without, index, colours[index])),
        ]
    })
}
