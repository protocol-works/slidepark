//! The meadow: forty summers unmown. It is planted as tufts, each a handful of small cards of
//! many thin blades, and what a tuft is made of follows the ground (`cover::Biome`): short
//! dark grass in the damp, bleached seeding grass on the dry humps, flowers between, nettles
//! and cow parsley along walls and fences, bracken under the trees, litter where leaves fall.
//!
//! Tufts stand thick where this scene's camera passes and thin out with distance into ground
//! painted the colour they have, so there is no line where the planting stops.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{hash1, hash2, noise, smooth};
use super::cover::{self, Biome};
use super::terrain::{self, ground, ground_normal};
use super::veg::{self, Atlas, Plant, instanced_tufts};
use super::{Hour, KeepClear};
use crate::zone::{BuildCtx, BuildResult};

/// A kind of tuft: which cells of the meadow atlas its cards show.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tuft {
    Short,
    Seeding,
    Bleached,
    Flowers,
    Bracken,
    Nettles,
    Umbels,
    Litter,
}

impl Tuft {
    const ALL: [Tuft; 8] = [
        Tuft::Short,
        Tuft::Seeding,
        Tuft::Bleached,
        Tuft::Flowers,
        Tuft::Bracken,
        Tuft::Nettles,
        Tuft::Umbels,
        Tuft::Litter,
    ];

    /// The atlas cells of its cards as `(column, row)`, in the order they are dealt, and the
    /// size of a card in metres: least and most.
    fn cards(self) -> (&'static [(u32, u32)], (f32, f32)) {
        match self {
            Tuft::Short => (
                &[(0, 0), (0, 0), (0, 0), (3, 0), (0, 0), (1, 0)],
                (0.6, 0.95),
            ),
            Tuft::Seeding => (
                &[(1, 0), (1, 0), (0, 0), (1, 0), (2, 0), (0, 0)],
                (0.8, 1.25),
            ),
            Tuft::Bleached => (&[(2, 0), (2, 0), (1, 0), (2, 0), (0, 0)], (0.85, 1.3)),
            Tuft::Flowers => (
                &[(3, 0), (3, 0), (0, 0), (3, 0), (1, 0), (2, 1)],
                (0.65, 1.0),
            ),
            Tuft::Bracken => (&[(0, 1), (0, 1), (0, 1), (0, 1), (0, 0)], (1.0, 1.5)),
            Tuft::Nettles => (&[(1, 1), (1, 1), (1, 1), (0, 0), (1, 1)], (0.9, 1.35)),
            Tuft::Umbels => (&[(2, 1), (2, 1), (1, 0), (2, 1), (1, 0)], (0.95, 1.4)),
            Tuft::Litter => (&[(3, 1), (3, 1)], (1.1, 1.7)),
        }
    }
}

/// The mesh of one tuft, about a metre across: cards standing every way round, leaning out of
/// the clump, all shaded as `normal` so that no card's own facing shows.
fn tuft_mesh(tuft: Tuft, atlas: &Atlas, normal: Vec3, cards: usize) -> MeshData {
    let mut mesh = veg::empty();
    let (cells, (least, most)) = tuft.cards();
    let cells = &cells[..cards.min(cells.len())];
    let seed = 700 + tuft as u32 * 31;
    for (n, (col, row)) in cells.iter().enumerate() {
        let h = |k: u32| hash1(n as u32, seed + k);
        let size = least + (most - least) * h(0);
        if tuft == Tuft::Litter {
            // Lying on the ground, a little proud of it.
            let turn = h(1) * TAU;
            let half = Vec3::new(turn.cos(), 0.0, turn.sin()) * size * 0.5;
            let up = Vec3::new(-turn.sin(), 0.0, turn.cos()) * size;
            let at = Vec3::new(h(2) - 0.5, 0.05 + 0.02 * n as f32, h(3) - 0.5) * 0.9;
            veg::card(
                &mut mesh,
                at - up * 0.5,
                half,
                up,
                Vec3::Y,
                atlas.cell(*col, *row),
            );
            continue;
        }
        let around = (n as f32 + 0.7 * h(1)) / cells.len() as f32 * TAU;
        let out = Vec3::new(around.cos(), 0.0, around.sin());
        let at = out * (0.12 + 0.36 * h(2));
        let face = around + 1.57 + (h(3) - 0.5) * 1.8;
        let half = Vec3::new(face.cos(), 0.0, face.sin()) * size * 0.5;
        let up = (Vec3::Y + out * (0.1 + 0.3 * h(4))).normalize() * size;
        veg::card(
            &mut mesh,
            at - Vec3::Y * 0.04,
            half,
            up,
            normal,
            atlas.cell(*col, *row),
        );
    }
    mesh
}

/// What grows at a place, by its ground: `roll` and `roll2` are uniform random numbers.
fn pick(b: &Biome, roll: f32, roll2: f32) -> Option<Tuft> {
    if roll > b.grass().max(b.wood * 0.5) {
        // Bare, or a path: at most what blew there.
        return (b.wood > 0.3 && roll2 < 0.5 || roll2 < 0.04).then_some(Tuft::Litter);
    }
    if b.wood > 0.45 {
        return Some(match roll2 {
            r if r < 0.42 => Tuft::Bracken,
            r if r < 0.72 => Tuft::Litter,
            r if r < 0.86 => Tuft::Short,
            _ => Tuft::Nettles,
        });
    }
    // Tall rank growth where nobody ever mowed.
    if roll2 < b.edge * 0.55 {
        return Some(if roll < 0.5 * b.grass() {
            Tuft::Nettles
        } else {
            Tuft::Umbels
        });
    }
    if roll2 < b.edge * 0.55 + b.rank * 0.2 {
        return Some(Tuft::Nettles);
    }
    let r = (roll2 - 0.3).max(0.0) / 0.7;
    Some(if r < b.dry * 0.75 {
        Tuft::Bleached
    } else if r < b.dry * 0.75 + b.damp * 0.5 {
        Tuft::Short
    } else if r < 0.72 {
        Tuft::Seeding
    } else if r < 0.9 {
        Tuft::Flowers
    } else {
        Tuft::Short
    })
}

/// Plants the meadow.
pub(super) fn add_meadow(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    clear: &KeepClear<'_>,
    hour: &Hour,
) -> BuildResult<()> {
    let atlas = veg::atlas(scene, ctx, "veg_meadow_atlas", (4, 2), 0.14, 0.4)?;
    let camera = clear.camera_field();
    let (west, east, north, south) = terrain::BOUNDS;
    let mut plants: [[Vec<Plant>; Tuft::ALL.len()]; 2] = Default::default();

    // Two plantings: tufts close-set where the camera passes, and broad sparse ones beyond,
    // which carry the meadow's height and colour out to where the painted ground takes over.
    for (step, reach, scale, seed) in [
        (0.8_f32, 23.0_f32, 1.0_f32, 400_u32),
        (2.25, 82.0, 2.1, 430),
    ] {
        let (cols, rows) = (
            ((east - west) / step) as i32,
            ((south - north) / step) as i32,
        );
        for k in 0..rows {
            let z0 = north + k as f32 * step;
            for i in 0..cols {
                let x0 = west + i as f32 * step;
                let near = camera.at(x0, z0);
                if near > reach {
                    continue;
                }
                let x = x0 + hash2(i, k, seed) * step;
                let z = z0 + hash2(i, k, seed + 1) * step;
                // Thinning out towards the edge of each planting; the sparse one starts
                // where the close one thins.
                let keep = if scale > 1.0 {
                    smooth(11.0, 24.0, near) * (1.0 - smooth(50.0, reach, near))
                } else {
                    1.0 - 0.8 * smooth(9.0, reach, near)
                };
                if hash2(i, k, seed + 2) > keep
                    || cover::built(x, z, 0.9)
                    || terrain::track_near(x, z).0 < 1.75
                {
                    continue;
                }
                let b = cover::biome(x, z);
                let Some(tuft) = pick(&b, hash2(i, k, seed + 3), hash2(i, k, seed + 4)) else {
                    continue;
                };
                // Far off, flowers are grass and cow parsley is nettles: fewer kinds to draw.
                let tuft = match tuft {
                    Tuft::Flowers if scale > 1.0 => Tuft::Seeding,
                    Tuft::Umbels if scale > 1.0 => Tuft::Nettles,
                    other => other,
                };
                let tall = matches!(tuft, Tuft::Bracken | Tuft::Nettles | Tuft::Umbels);
                if scale > 1.0 && tuft == Tuft::Litter || tall && terrain::track_near(x, z).0 < 3.4
                {
                    continue;
                }
                // Taller by walls, fences and the line, and in drifts.
                let drift = 0.8 + 0.5 * noise(x / 5.5, z / 5.5, seed + 5);
                let size = scale
                    * (drift * (0.8 + 0.45 * hash2(i, k, seed + 6)) * (1.0 + 0.3 * b.edge))
                        .min(if tall { 1.15 } else { 1.5 });
                // Tinted towards the colour the ground has here, and never all alike.
                let sward = b.sward();
                let base = [0.118, 0.168, 0.037];
                let light = (0.58 + 0.24 * hash2(i, k, seed + 7))
                    * hour.ground.max(0.8)
                    * if tuft == Tuft::Bleached { 0.86 } else { 1.0 };
                let tint = match tuft {
                    Tuft::Litter => [light * 0.9; 3],
                    Tuft::Bracken | Tuft::Nettles | Tuft::Umbels => [light; 3],
                    _ => [
                        light * (0.6 + 0.4 * (sward[0] / base[0]).min(1.6)),
                        light * (0.6 + 0.4 * (sward[1] / base[1]).min(1.4)),
                        light * (0.6 + 0.4 * (sward[2] / base[2]).min(1.6)),
                    ],
                };
                let litter = tuft == Tuft::Litter;
                plants[usize::from(scale > 1.0)][tuft as usize].push(Plant {
                    at: Vec3::new(x, ground(x, z), z),
                    up: if litter { ground_normal(x, z) } else { Vec3::Y },
                    yaw: hash2(i, k, seed + 8) * TAU,
                    width: size * (0.9 + 0.3 * hash2(i, k, seed + 9)),
                    height: if litter { 1.0 } else { size },
                    tint,
                });
            }
        }
    }

    // Grass is lit through its neighbours, not on its own face: every blade is shaded as if
    // it stood upright, tipped a little towards the sun so the meadow glows against it.
    let flat = Vec3::new(hour.sun_dir.x, 0.0, hour.sun_dir.z).normalize_or(Vec3::Z);
    let lie = (Vec3::Y + flat * 0.35).normalize();
    // The broad far tufts are half the cards of the close ones.
    for (cards, plants) in [(6, &plants[0]), (3, &plants[1])] {
        for tuft in Tuft::ALL {
            instanced_tufts(
                scene,
                tuft_mesh(tuft, &atlas, lie, cards),
                atlas.material,
                &plants[tuft as usize],
                "meadow",
                false,
            );
        }
    }
    Ok(())
}

/// What a [`Sprig`] is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(in super::super) enum Sprout {
    Grass,
    Seeding,
    Flowers,
    Umbels,
}

/// A tuft of the meadow for another ride's hill: where, turned how, and how many metres high.
#[derive(Clone, Copy, Debug)]
pub(in super::super) struct Sprig {
    pub at: Vec3,
    pub yaw: f32,
    pub size: f32,
    pub what: Sprout,
}

/// Plants `sprigs`, whole ones of the same tufts as here.
pub(in super::super) fn sow(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    sprigs: &[Sprig],
) -> BuildResult<()> {
    let atlas = veg::atlas(scene, ctx, "veg_meadow_atlas", (4, 2), 0.14, 0.4)?;
    let flat = Vec3::new(hour.sun_dir.x, 0.0, hour.sun_dir.z).normalize_or(Vec3::Z);
    let lie = (Vec3::Y + flat * 0.35).normalize();
    for (what, tuft) in [
        (Sprout::Grass, Tuft::Short),
        (Sprout::Seeding, Tuft::Seeding),
        (Sprout::Flowers, Tuft::Flowers),
        (Sprout::Umbels, Tuft::Umbels),
    ] {
        let plants: Vec<Plant> = (sprigs.iter().enumerate())
            .filter(|(_, sprig)| sprig.what == what)
            .map(|(k, sprig)| {
                let light = 0.72 + 0.26 * hash1(k as u32, 957);
                Plant {
                    at: sprig.at,
                    up: Vec3::Y,
                    yaw: sprig.yaw,
                    width: sprig.size,
                    height: sprig.size,
                    tint: [light, light * 1.02, light * 0.98],
                }
            })
            .collect();
        let mesh = tuft_mesh(tuft, &atlas, lie, 5);
        instanced_tufts(scene, mesh, atlas.material, &plants, "meadow", false);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn nothing_grows_on_a_path_and_bracken_grows_under_trees() {
        let path = Biome {
            path: 1.0,
            ..Biome::default()
        };
        let wood = Biome {
            wood: 1.0,
            ..Biome::default()
        };
        let (mut on_path, mut bracken) = (0, 0);
        for i in 0..200 {
            let (a, b) = (hash1(i, 1), hash1(i, 2));
            if pick(&path, a, b).is_some_and(|t| t != Tuft::Litter) {
                on_path += 1;
            }
            if pick(&wood, a, b) == Some(Tuft::Bracken) {
                bracken += 1;
            }
        }
        assert_eq!(on_path, 0);
        assert!(bracken > 20, "{bracken}");
    }

    #[test]
    fn a_tuft_stands_on_the_ground_a_metre_or_two_across() {
        let mut scene = crate::zone::blank_scene(0);
        let id = scene.add_texture(Texture2D::solid_rgba8([255; 4], true));
        let atlas = veg::test_atlas(id, (4, 2));
        for tuft in Tuft::ALL {
            let mesh = tuft_mesh(tuft, &atlas, Vec3::Y, 6);
            for v in &mesh.vertices {
                let p = Vec3::from(v.pos);
                assert!(p.y > -0.1 && p.y < 2.0, "{tuft:?} {p}");
                assert!(p.x.abs() < 2.0 && p.z.abs() < 2.0, "{tuft:?} {p}");
            }
        }
    }
}
