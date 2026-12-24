//! The hillside of the first lap, as it lies under the last ride: the same four terraces one below the
//! other and the same fall towards the sun, but further apart, as everything here is larger. The river
//! has dug itself in, and mushrooms stand on it as high as houses.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::{Way, along};
use super::river::bank;
use super::shells::caps::{Kind, grow};
use super::shells::{Sites, flat};
use crate::links::hill::{Hour, Sprig, Sprout, sow};
use crate::links::meshkit::{Batch, add_batch, fbm, hash1, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// From west to east and from north to south, and metres between two points of it near by.
const BOUNDS: (f32, f32, f32, f32) = (-340.0, 500.0, -330.0, 700.0);
const CELL: f32 = 6.0;

/// Where the close-meshed part of it begins, and where that ends.
const CORE: [(f32, f32); 2] = [(-148.0, 290.0), (-162.0, 480.0)];

/// How high the hill is by metres down the valley.
const FALLS: [(f32, f32); 9] = [
    (-330.0, 40.0),
    (-120.0, 52.0),
    (20.0, 49.0),
    (110.0, 39.0),
    (200.0, 24.0),
    (300.0, 12.0),
    (420.0, 4.0),
    (520.0, -8.0),
    (700.0, -40.0),
];

/// The ground, for whoever stands something on it.
pub struct Ground {
    /// The middle of the river about every five metres, and how much it lies on the hill there.
    river: Vec<(Vec3, f32, f32)>,
    sites: Sites,
    /// Between the river and the rails: there one looks over the grass to the tram.
    view: Vec<Vec2>,
    /// Which way the river goes through the dome, as an angle in plan.
    dome_faces: f32,
}

impl Ground {
    pub fn new(way: &Way, sites: &Sites) -> Self {
        let many = (way.rail.length() / 5.0) as u32;
        let river = (0..=many)
            .map(|k| {
                let s = k as f32 * 5.0;
                (way.water(s).0, way.half(s), way.grounded(s))
            })
            .collect();
        Self {
            river,
            sites: *sites,
            view: (0..45)
                .map(|k| way.stops.hall.1 + 12.0 + k as f32 * 4.0)
                .take_while(|s| *s < way.stops.wide + super::shells::TURNS.0)
                .map(|s| flat(way.afloat(s, 0.0, super::shells::TURNS.1 - 3.0).0))
                .collect(),
            dome_faces: {
                let (_, on, _) = way.water(0.5 * (way.stops.dome.0 + way.stops.dome.1));
                on.z.atan2(on.x)
            },
        }
    }

    /// How far `(x, z)` is from the edge of the river, how high that is and how much it lies on the hill.
    fn river(&self, x: f32, z: f32) -> (f32, f32, f32) {
        (self.river.iter())
            .map(|(at, half, lies)| ((at.x - x).hypot(at.z - z) - half, at.y, *lies))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f32::MAX, 0.0, 0.0))
    }

    /// Its height at `(x, z)`.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let sides = 34.0 * smooth(170.0, 420.0, (x - 80.0).abs());
        let rough = 3.4 * fbm(x / 46.0, z / 46.0, 903) + 0.8 * fbm(x / 13.0, z / 13.0, 904);
        let mut high = along(&FALLS, z) + sides + rough;
        for site in self.sites.all() {
            let off = Vec2::new(
                ((x - site.at.x).abs() - site.half.x).max(0.0),
                ((z - site.at.z).abs() - site.half.y).max(0.0),
            )
            .length();
            // A little under their floors.
            high += (site.at.y - 0.45 - high) * smooth(38.0, 5.0, off);
        }
        let (off, level, lies) = self.river(x, z);
        // Under the banks it is out of the way of the river; from them on it goes over into the hill.
        high + (level - 2.7 - high) * smooth(46.0, 9.0, off) * lies
    }
}

/// The hill in one piece.
pub fn hill(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ground: &Ground) -> BuildResult<()> {
    // As on the first lap: grass is matt, or it turns white against the sun.
    let mut grass = ctx
        .material(scene, "ground_meadow", 6.5)?
        .with_color_hex(0xa6dcae)
        .with_hex_tiling(true);
    grass.roughness_map = None;
    grass.roughness = 1.0;
    let (west, east, north, south) = BOUNDS;
    // Close-meshed about the ride, wide at the sides.
    let lines = |low: f32, high: f32, core: (f32, f32)| -> Vec<f32> {
        let mut lines = Vec::new();
        let mut at = low;
        while at < high {
            lines.push(at);
            at += if (core.0..core.1).contains(&at) {
                CELL
            } else {
                4.0 * CELL
            };
        }
        lines.push(high);
        lines
    };
    let (xs, zs) = (lines(west, east, CORE[0]), lines(north, south, CORE[1]));
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for z in &zs {
        for x in &xs {
            let (dx, dz) = (
                ground.height(x + 2.0, *z) - ground.height(x - 2.0, *z),
                ground.height(*x, z + 2.0) - ground.height(*x, z - 2.0),
            );
            let normal = Vec3::new(-dx, 4.0, -dz).normalize();
            mesh.vertices.push(Vertex::new(
                [*x, ground.height(*x, *z), *z],
                normal.to_array(),
                [*x, *z],
            ));
        }
    }
    let row = xs.len() as u16;
    for k in 0..zs.len() as u16 - 1 {
        for i in 0..row - 1 {
            let a = k * row + i;
            mesh.indices
                .extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    scene.add(
        Mesh::new(Geometry::custom(mesh), grass)
            .with_name("again-hill")
            .with_cast_shadow(false),
    );
    Ok(())
}

/// The hill as it is drawn: straight between the points of its mesh near the ride.
fn drawn(ground: &Ground, x: f32, z: f32) -> f32 {
    // The wide steps from the edge of it lead to there.
    let first = |low: f32, core: f32| low + ((core - low) / (4.0 * CELL)).ceil() * 4.0 * CELL;
    let (west, north) = (first(BOUNDS.0, CORE[0].0), first(BOUNDS.2, CORE[1].0));
    let (i, k) = (((x - west) / CELL).floor(), ((z - north) / CELL).floor());
    let (x0, z0) = (west + i * CELL, north + k * CELL);
    let (u, v) = ((x - x0) / CELL, (z - z0) / CELL);
    let at = |i: f32, k: f32| ground.height(x0 + i * CELL, z0 + k * CELL);
    let (b, d) = (at(1.0, 0.0), at(0.0, 1.0));
    if u + v < 1.0 {
        let a = at(0.0, 0.0);
        a + (b - a) * u + (d - a) * v
    } else {
        let c = at(1.0, 1.0);
        c + (d - c) * (1.0 - u) + (b - c) * (1.0 - v)
    }
}

/// The same, or the bank of the river if that lies over it.
fn stands(ground: &Ground, x: f32, z: f32) -> f32 {
    let (off, level, lies) = ground.river(x, z);
    let hill = drawn(ground, x, z);
    if lies > 0.9 && off < 9.5 {
        hill.max(level + bank(off))
    } else {
        hill
    }
}

/// Which places are free: `clear` metres from the river's edge at the least, and not in a house.
fn free(ground: &Ground, (x, z): (f32, f32), clear: f32, wide: f32) -> bool {
    let (off, ..) = ground.river(x, z);
    off > clear
        && !(ground.sites.all().iter()).any(|site| {
            flat(site.at - Vec3::new(x, 0.0, z))
                .abs()
                .cmplt(site.half + wide)
                .all()
        })
}

/// Grass and flowers along the river, thick at its banks and thinner up the hill.
pub fn turf(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    ground: &Ground,
) -> BuildResult<()> {
    let mut sprigs = Vec::new();
    for k in 0..30_000_u32 {
        let (x, z) = (
            -140.0 + 420.0 * hash1(k, 931),
            -60.0 + 480.0 * hash1(k, 932),
        );
        let (off, _, lies) = ground.river(x, z);
        let near = smooth(34.0, 3.0, off);
        if lies < 0.4 || hash1(k, 933) > near * near || !free(ground, (x, z), 1.3, 1.0) {
            continue;
        }
        let here = Vec2::new(x, z);
        let seen = ground
            .view
            .iter()
            .any(|at| at.distance_squared(here) < 42.0);
        // Flowers stand together, and other ones further on.
        let bed = fbm(x / 17.0, z / 17.0, 934);
        let roll = hash1(k, 935);
        let what = if bed > 0.10 && roll < 0.75 {
            Sprout::Flowers
        } else if bed < -0.22 && roll < 0.5 {
            Sprout::Umbels
        } else if roll < 0.55 {
            Sprout::Grass
        } else {
            Sprout::Seeding
        };
        sprigs.push(Sprig {
            at: Vec3::new(x, stands(ground, x, z) - 0.05, z),
            yaw: 6.3 * hash1(k, 936),
            size: (1.1 + 1.1 * hash1(k, 937) + 0.5 * bed) * if seen { 0.4 } else { 1.0 },
            what,
        });
    }
    // Up the hill whole beds of tall ones, which one sees from the air.
    for k in 0..16_000_u32 {
        let (x, z) = (
            -140.0 + 420.0 * hash1(k, 951),
            -70.0 + 440.0 * hash1(k, 952),
        );
        let bed = fbm(x / 26.0 + 9.0, z / 26.0, 953);
        if bed < 0.16 + 0.12 * hash1(k, 954) || !free(ground, (x, z), 12.0, 1.0) {
            continue;
        }
        sprigs.push(Sprig {
            at: Vec3::new(x, drawn(ground, x, z) - 0.1, z),
            yaw: 6.3 * hash1(k, 955),
            size: 2.0 + 1.8 * hash1(k, 956),
            what: if fbm(x / 40.0, z / 40.0, 958) > 0.0 {
                Sprout::Flowers
            } else {
                Sprout::Umbels
            },
        });
    }
    sow(scene, ctx, hour, &sprigs)
}

/// Paths of pale gravel from house to house, as on the first lap.
pub fn paths(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ground: &Ground) -> BuildResult<()> {
    let gravel = ctx
        .material(scene, "hill_gravel", 3.0)?
        .with_color_hex(0xffe6cc)
        .with_hex_tiling(true);
    let sites = &ground.sites;
    let at = |site: &super::shells::Site, x: f32, z: f32| {
        Vec3::new(
            site.at.x + x * site.half.x,
            0.0,
            site.at.z + z * site.half.y,
        )
    };
    let ways = [
        [
            at(&sites.dome, 0.6, 1.3),
            at(&sites.house, -0.9, -1.5),
            at(&sites.house, -0.4, -1.05),
        ],
        [
            at(&sites.house, 0.6, 1.05),
            at(&sites.house, 1.1, 2.2),
            at(&sites.cinema, -1.3, 1.2),
        ],
        [
            at(&sites.cinema, 0.4, 1.1),
            at(&sites.cinema, -1.2, 2.4),
            at(&sites.depot, 1.4, -2.2),
        ],
        [
            at(&sites.dome, -1.2, 0.6),
            at(&sites.dome, -3.6, 2.4),
            at(&sites.house, -1.9, 0.6),
        ],
    ];
    let mut strip = Batch::new();
    for (n, [a, b, c]) in ways.into_iter().enumerate() {
        let along = |t: f32| {
            let p = a.lerp(b, t).lerp(b.lerp(c, t), t);
            let sway = 5.0 * (t * 9.0 + n as f32).sin() * smooth(0.0, 0.2, t) * smooth(1.0, 0.8, t);
            p + (c - a).cross(Vec3::Y).normalize_or(Vec3::X) * sway
        };
        let many = (a.distance(b) + b.distance(c)) as u32;
        for k in 0..many {
            let (p, q) = (
                along(k as f32 / many as f32),
                along((k + 1) as f32 / many as f32),
            );
            let side = (q - p).cross(Vec3::Y).normalize_or(Vec3::X);
            if !free(ground, (p.x, p.z), 1.5, 0.5) {
                continue;
            }
            // Four across, so that it lies on the hill as that is.
            for j in 0..4 {
                let wide = |j: i32, at: Vec3| {
                    let p = at + side * ((j - 2) as f32 * 0.85);
                    p.with_y(drawn(ground, p.x, p.z) + 0.05)
                };
                let corners = [wide(j, p), wide(j + 1, p), wide(j + 1, q), wide(j, q)];
                let start = (k / 15 * 15) as f32;
                let uv = |j: i32, k: u32| [(j - 2) as f32 * 0.85, k as f32 - start];
                strip.quad(
                    corners,
                    [uv(j, k), uv(j + 1, k), uv(j + 1, k + 1), uv(j, k + 1)],
                    Vec3::Y,
                );
            }
        }
    }
    add_batch(scene, strip, gravel, "again-paths", false);
    Ok(())
}

/// Mushrooms, from as high as a knee to as high as the dome: the largest by the river.
pub fn mushrooms(scene: &mut Scene, ground: &Ground) {
    let mut places: [Vec<Mat4>; 4] = Default::default();
    let mut plant = |kind: Kind, at: Vec3, high: f32, k: u32| {
        let lean = Quat::from_rotation_z(0.16 * (hash1(k, 915) - 0.5))
            * Quat::from_rotation_y(6.3 * hash1(k, 916));
        places[kind as usize].push(Mat4::from_scale_rotation_translation(
            Vec3::splat(high),
            lean,
            at,
        ));
    };
    let mut many = 0;
    for k in 0..900_u32 {
        let (x, z) = (
            -160.0 + 470.0 * hash1(k, 911),
            -90.0 + 540.0 * hash1(k, 912),
        );
        // Each kind keeps to itself, in woods of its own.
        let wood = fbm(x / 70.0 + 3.0, z / 70.0, 917) + 0.25 * (hash1(k, 918) - 0.5);
        let kind = if wood > 0.16 {
            Kind::Gold
        } else if wood > -0.10 {
            Kind::Ink
        } else if hash1(k, 919) < 0.5 {
            Kind::Fly
        } else {
            Kind::Ink
        };
        let tall = 3.0 + 17.0 * hash1(k, 913).powi(3) + 4.0 * hash1(k, 914);
        let (high, cap) = match kind {
            Kind::Ink => (tall * 1.25, 0.24 * tall),
            Kind::Gold => (tall * 0.72, 0.31 * tall),
            _ => (tall, 0.42 * tall),
        };
        let (off, level, lies) = ground.river(x, z);
        let clear = if lies > 0.5 { cap + 3.0 } else { cap + 6.0 };
        // On the arches one goes by over them, and none may stand up through the river.
        let foot = ground.height(x, z);
        if !free(ground, (x, z), clear, cap)
            || (lies < 0.5 && off < 14.0 && foot + high > level - 2.0)
        {
            continue;
        }
        plant(kind, Vec3::new(x, foot - 0.3, z), high, k);
        many += 1;
        if many == 200 {
            break;
        }
    }
    // Rings of small ones near the banks.
    for n in 0..60_u32 {
        let (x, z) = (
            -130.0 + 400.0 * hash1(n, 941),
            -40.0 + 440.0 * hash1(n, 942),
        );
        let (off, _, lies) = ground.river(x, z);
        let round = 2.2 + 2.6 * hash1(n, 943);
        if lies < 0.5 || off > 26.0 || !free(ground, (x, z), round + 1.6, round + 1.0) {
            continue;
        }
        let count = (round * 3.4) as u32;
        for j in 0..count {
            let k = 5000 + n * 40 + j;
            let a = (j as f32 + 0.6 * hash1(k, 944)) / count as f32 * std::f32::consts::TAU;
            let (px, pz) = (x + round * a.cos(), z + round * a.sin());
            let at = Vec3::new(px, stands(ground, px, pz) - 0.05, pz);
            plant(Kind::Bonnet, at, 0.9 + 1.5 * hash1(k, 945), k);
        }
    }
    // Those in the dome, round the telescope.
    let (radius, wall, _) = super::shells::DRUM;
    let base = ground.sites.dome.at + Vec3::Y * wall;
    for (k, (kind, around, out, high)) in [
        (Kind::Fly, 0.62_f32, 0.62, 12.5),
        (Kind::Gold, 1.15, 0.52, 6.5),
        (Kind::Ink, 1.75, 0.66, 17.0),
        (Kind::Bonnet, 2.10, 0.50, 6.0),
        (Kind::Ink, 2.50, 0.66, 13.0),
        (Kind::Gold, 3.85, 0.66, 8.0),
        (Kind::Ink, 4.25, 0.72, 14.5),
        (Kind::Fly, 5.60, 0.64, 11.0),
        (Kind::Bonnet, 5.15, 0.55, 5.0),
        (Kind::Bonnet, 5.02, 0.68, 7.0),
    ]
    .into_iter()
    .enumerate()
    {
        let a = ground.dome_faces + around;
        let at = base + Vec3::new(a.cos(), 0.0, a.sin()) * (radius * out);
        plant(kind, at, high, 9000 + k as u32);
    }
    grow(scene, places);
}
