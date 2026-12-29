//! The masonry of the greenhouse: floor, brick dwarf walls, column plinths, raised beds, the
//! splash pool, stepping stones and the exit platform with its steps. All of it is static and
//! receives a lightmap.

use relic::prelude::*;

use crate::assets::detail::{Grain, Surface};
use crate::assets::uv;
use crate::zone::{BuildResult, Collider};

use super::geo::{Builder, Rng};
use super::{BAY, BAYS, COL_X, Gh, HALF_L, HALF_W, WALL_H};

/// Height of the platform in front of the exit slide.
pub(super) const PLATFORM_Y: f32 = 1.0;
/// Thickness of the brick dwarf wall.
pub(super) const WALL_T: f32 = 0.46;
/// Height of the pool's coping above the floor.
pub(super) const COPING_Y: f32 = 0.3;

/// A rectangle on the floor: `(min_x, min_z, max_x, max_z)`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rect {
    pub(super) min: Vec2,
    pub(super) max: Vec2,
}

impl Rect {
    pub(super) const fn new(x0: f32, z0: f32, x1: f32, z1: f32) -> Self {
        Self {
            min: Vec2::new(x0, z0),
            max: Vec2::new(x1, z1),
        }
    }

    pub(super) fn center(&self) -> Vec2 {
        (self.min + self.max) * 0.5
    }

    pub(super) fn size(&self) -> Vec2 {
        self.max - self.min
    }

    /// Whether `(x, z)` lies inside, shrunk by `margin`.
    pub(super) fn contains(&self, x: f32, z: f32, margin: f32) -> bool {
        x > self.min.x + margin
            && x < self.max.x - margin
            && z > self.min.y + margin
            && z < self.max.y - margin
    }
}

/// The inside of the splash pool.
pub(super) const POOL: Rect = Rect::new(-2.5, -3.6, 2.5, 2.6);
/// Width of the pool's stone coping.
pub(super) const COPING_W: f32 = 0.48;

/// A raised planting bed.
#[derive(Clone, Copy, Debug)]
pub(super) struct Bed {
    /// Outer footprint.
    pub(super) rect: Rect,
    /// Height of the coping above the floor.
    pub(super) height: f32,
}

/// The raised beds: both side aisles, the island under the slide tower and one by the exit.
pub(super) fn beds() -> Vec<Bed> {
    let mut beds = Vec::new();
    for side in [-1.0_f32, 1.0] {
        for (z0, z1, h) in [
            (-14.6, -9.6, 0.62),
            (-8.5, -3.4, 0.7),
            (-2.4, 2.6, 0.62),
            (3.6, 8.5, 0.7),
            (9.6, 14.6, 0.62),
        ] {
            let (a, b) = (side * 5.55, side * 7.8);
            beds.push(Bed {
                rect: Rect::new(a.min(b), z0, a.max(b), z1),
                height: h,
            });
        }
    }
    // The island the slide tower stands in.
    beds.push(Bed {
        rect: Rect::new(-4.4, 3.5, -0.95, 8.3),
        height: 0.56,
    });
    // A bed on the right of the stepping stones.
    beds.push(Bed {
        rect: Rect::new(2.3, -10.6, 4.5, -6.8),
        height: 0.6,
    });
    beds
}

/// Centres of the stepping stones from the pool to the exit steps, in walking order.
pub(super) fn stepping_stones() -> Vec<Vec3> {
    [
        (0.25, -4.85),
        (-0.3, -5.75),
        (0.15, -6.6),
        (0.65, -7.5),
        (0.3, -8.4),
        (-0.25, -9.3),
        (0.1, -10.2),
        (0.0, -11.0),
    ]
    .iter()
    .map(|(x, z)| Vec3::new(*x, 0.0, *z))
    .collect()
}

/// Positions of the column bases, both rows, gable to gable.
pub(super) fn columns() -> Vec<Vec3> {
    let mut out = Vec::new();
    for side in [-1.0, 1.0] {
        for k in 0..=BAYS {
            out.push(Vec3::new(side * COL_X, 0.0, -HALF_L + k as f32 * BAY));
        }
    }
    out
}

/// A rectangular ring of four boxes around `inner`, `width` wide, from `y0` to `y1`.
fn ring(b: &mut Builder, inner: Rect, width: f32, y0: f32, y1: f32) {
    let (min, max) = (inner.min, inner.max);
    let (yc, h) = ((y0 + y1) * 0.5, y1 - y0);
    let long = max.x - min.x + 2.0 * width;
    for z in [min.y - width * 0.5, max.y + width * 0.5] {
        b.cube(
            Vec3::new((min.x + max.x) * 0.5, yc, z),
            Vec3::new(long, h, width),
        );
    }
    for x in [min.x - width * 0.5, max.x + width * 0.5] {
        b.cube(
            Vec3::new(x, yc, (min.y + max.y) * 0.5),
            Vec3::new(width, h, max.y - min.y),
        );
    }
}

/// Builds the masonry and its colliders.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    // Grain at a scale unrelated to the textures', so their repeat does not show up close.
    let brick = gh
        .material_with("brick", 2.0, Surface::grain(Grain::Stone, 0.53, 0.3, 0.6))?
        .with_wetness(0.35);
    let stone = gh
        .material_with("stone", 1.4, Surface::grain(Grain::Stone, 0.47, 0.35, 0.6))?
        .with_roughness(0.9)
        .with_wetness(0.42);
    let floor = gh.material("floor", 2.2)?;
    let pool_tile = gh
        .material("pooltile", 1.0)?
        .with_roughness(0.55)
        .with_wetness(0.72)
        .with_glints(0.18, 96.0);
    let soil = gh.material("soil", 1.6)?.with_hex_tiling(true);

    // Floor. It lies under the water; it is here for the light it bounces.
    gh.scene.add(
        Mesh::new(
            Geometry::custom(uv::plane_m(2.0 * HALF_W + 1.0, 2.0 * HALF_L + 1.0)),
            floor,
        )
        .with_name("floor"),
    );
    gh.colliders
        .push(Collider::floor(0.0, 0.0, 40.0, 50.0, 0.0));

    let mut bricks = Builder::new();
    let mut stones = Builder::new();
    let mut tiles = Builder::new();
    let mut soils = Builder::new();

    // Dwarf walls with a stone sill, their inner faces on the building line.
    let outer = Rect::new(-HALF_W, -HALF_L, HALF_W, HALF_L);
    ring(&mut bricks, outer, WALL_T, -0.2, WALL_H);
    ring(
        &mut stones,
        Rect::new(-HALF_W + 0.05, -HALF_L + 0.05, HALF_W - 0.05, HALF_L - 0.05),
        WALL_T + 0.12,
        WALL_H,
        WALL_H + 0.08,
    );
    // The walls collide to the roof: the glass above them is solid too.
    for (min, max) in [
        (
            Vec3::new(HALF_W, -1.0, -HALF_L - 1.0),
            Vec3::new(HALF_W + 1.0, 12.0, HALF_L + 1.0),
        ),
        (
            Vec3::new(-HALF_W - 1.0, -1.0, -HALF_L - 1.0),
            Vec3::new(-HALF_W, 12.0, HALF_L + 1.0),
        ),
        (
            Vec3::new(-HALF_W - 1.0, -1.0, HALF_L),
            Vec3::new(HALF_W + 1.0, 12.0, HALF_L + 1.0),
        ),
        (
            Vec3::new(-HALF_W - 1.0, -1.0, -HALF_L - 1.0),
            Vec3::new(HALF_W + 1.0, 12.0, -HALF_L),
        ),
    ] {
        gh.block(min, max);
    }

    // Column plinths.
    for base in columns() {
        stones.cube(base + Vec3::Y * 0.26, Vec3::new(0.5, 0.52, 0.5));
        stones.cube(base + Vec3::Y * 0.56, Vec3::new(0.4, 0.08, 0.4));
        gh.block(
            base + Vec3::new(-0.25, 0.0, -0.25),
            base + Vec3::new(0.25, 5.0, 0.25),
        );
    }

    // Raised beds: brick walls, stone coping, soil.
    let mut rng = Rng::new(31);
    for bed in beds() {
        let r = bed.rect;
        let inner = Rect::new(
            r.min.x + 0.23,
            r.min.y + 0.23,
            r.max.x - 0.23,
            r.max.y - 0.23,
        );
        ring(&mut bricks, inner, 0.23, 0.0, bed.height - 0.07);
        // Coping stones, each a little out of line.
        let coping = |b: &mut Builder, from: Vec3, to: Vec3, rng: &mut Rng| {
            let length = (to - from).length();
            let count = (length / 0.75).round().max(1.0) as i32;
            for i in 0..count {
                if rng.chance(0.06) {
                    continue; // a missing stone
                }
                let (t0, t1) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
                let a = from.lerp(to, t0 + 0.004);
                let c = from.lerp(to, t1 - 0.004);
                let drop = Vec3::new(rng.jitter(0.012), rng.jitter(0.008), rng.jitter(0.012));
                b.beam(a + drop, c + drop, 0.3, 0.07, Vec3::Y);
            }
        };
        let y = bed.height - 0.035;
        let (x0, x1, z0, z1) = (
            r.min.x + 0.12,
            r.max.x - 0.12,
            r.min.y + 0.12,
            r.max.y - 0.12,
        );
        coping(
            &mut stones,
            Vec3::new(r.min.x, y, z0),
            Vec3::new(r.max.x, y, z0),
            &mut rng,
        );
        coping(
            &mut stones,
            Vec3::new(r.min.x, y, z1),
            Vec3::new(r.max.x, y, z1),
            &mut rng,
        );
        coping(
            &mut stones,
            Vec3::new(x0, y, z0 + 0.15),
            Vec3::new(x0, y, z1 - 0.15),
            &mut rng,
        );
        coping(
            &mut stones,
            Vec3::new(x1, y, z0 + 0.15),
            Vec3::new(x1, y, z1 - 0.15),
            &mut rng,
        );
        // Soil, mounded a little towards the middle.
        let (c, s) = (inner.center(), inner.size());
        let top = bed.height - 0.1;
        let n = 4;
        for i in 0..n {
            for j in 0..n {
                let at = |i: i32, j: i32| {
                    let (u, v) = (i as f32 / n as f32, j as f32 / n as f32);
                    let mound = (u * (1.0 - u) * v * (1.0 - v)) * 16.0 * 0.12;
                    Vec3::new(
                        inner.min.x + u * s.x,
                        top + mound + 0.02 * ((i * 7 + j * 3) % 5) as f32 / 5.0,
                        inner.min.y + v * s.y,
                    )
                };
                let corners = [at(i, j), at(i + 1, j), at(i + 1, j + 1), at(i, j + 1)];
                let uvs = corners.map(|p| Vec2::new(p.x + c.x * 0.3, p.z + c.y * 0.3));
                soils.quad(corners, uvs, Vec3::Y);
            }
        }
        gh.block(
            Vec3::new(r.min.x, 0.0, r.min.y),
            Vec3::new(r.max.x, bed.height, r.max.y),
        );
    }

    // The splash pool: segmented weathered stone coping slabs with subtle joints, a mosaic tiled
    // inner rim band, and a turquoise mosaic tiled pool floor visible through the clear water.
    let pool_coping = |b: &mut Builder, from: Vec3, to: Vec3, rng: &mut Rng| {
        let length = (to - from).length();
        let count = (length / 0.82).round().max(1.0) as i32;
        for i in 0..count {
            let (t0, t1) = (i as f32 / count as f32, (i + 1) as f32 / count as f32);
            let a = from.lerp(to, t0 + 0.004);
            let c = from.lerp(to, t1 - 0.004);
            let drop = Vec3::new(rng.jitter(0.006), rng.jitter(0.006), rng.jitter(0.006));
            b.beam(a + drop, c + drop, COPING_W + 0.02, 0.075, Vec3::Y);
        }
    };
    // Solid masonry curb under the coping slabs so no gaps show beneath the slab joints.
    ring(&mut stones, POOL, COPING_W - 0.02, 0.0, COPING_Y - 0.07);
    let cy = COPING_Y - 0.036;
    let half_c = COPING_W * 0.5;
    pool_coping(
        &mut stones,
        Vec3::new(POOL.min.x - COPING_W, cy, POOL.min.y - half_c),
        Vec3::new(POOL.max.x + COPING_W, cy, POOL.min.y - half_c),
        &mut rng,
    );
    pool_coping(
        &mut stones,
        Vec3::new(POOL.min.x - COPING_W, cy, POOL.max.y + half_c),
        Vec3::new(POOL.max.x + COPING_W, cy, POOL.max.y + half_c),
        &mut rng,
    );
    pool_coping(
        &mut stones,
        Vec3::new(POOL.min.x - half_c, cy, POOL.min.y),
        Vec3::new(POOL.min.x - half_c, cy, POOL.max.y),
        &mut rng,
    );
    pool_coping(
        &mut stones,
        Vec3::new(POOL.max.x + half_c, cy, POOL.min.y),
        Vec3::new(POOL.max.x + half_c, cy, POOL.max.y),
        &mut rng,
    );
    ring(
        &mut tiles,
        Rect::new(
            POOL.min.x + 0.02,
            POOL.min.y + 0.02,
            POOL.max.x - 0.02,
            POOL.max.y - 0.02,
        ),
        0.03,
        0.0,
        COPING_Y - 0.035,
    );
    // Mosaic tiled floor inside the splash pool, sitting cleanly above the nave quarry floor.
    let pf_corners = [
        Vec3::new(POOL.min.x, 0.006, POOL.min.y),
        Vec3::new(POOL.max.x, 0.006, POOL.min.y),
        Vec3::new(POOL.max.x, 0.006, POOL.max.y),
        Vec3::new(POOL.min.x, 0.006, POOL.max.y),
    ];
    tiles.quad(
        pf_corners,
        pf_corners.map(|p| Vec2::new(p.x, p.z)),
        Vec3::Y,
    );
    for (x0, z0, x1, z1) in [
        (
            POOL.min.x - COPING_W,
            POOL.min.y - COPING_W,
            POOL.max.x + COPING_W,
            POOL.min.y,
        ),
        (
            POOL.min.x - COPING_W,
            POOL.max.y,
            POOL.max.x + COPING_W,
            POOL.max.y + COPING_W,
        ),
        (POOL.min.x - COPING_W, POOL.min.y, POOL.min.x, POOL.max.y),
        (POOL.max.x, POOL.min.y, POOL.max.x + COPING_W, POOL.max.y),
    ] {
        gh.block(Vec3::new(x0, 0.0, z0), Vec3::new(x1, COPING_Y, z1));
    }

    // Stepping stones: thick slabs, none quite level.
    for (i, at) in stepping_stones().iter().enumerate() {
        let yaw = rng.range(-0.6, 0.6);
        let tilt = Quat::from_rotation_y(yaw)
            * Quat::from_rotation_x(rng.jitter(0.035))
            * Quat::from_rotation_z(rng.jitter(0.035));
        let size = Vec3::new(rng.range(0.72, 0.9), 0.24, rng.range(0.56, 0.7));
        stones.obox(
            *at + Vec3::Y * 0.1,
            size * 0.5,
            tilt,
            Vec2::new(i as f32 * 0.37, i as f32 * 0.71),
        );
        gh.colliders.push(Collider::cuboid_yaw(
            *at + Vec3::Y * 0.1,
            Vec3::new(size.x, 0.22, size.z),
            yaw,
        ));
    }

    // The exit platform against the far gable, with two steps up to it.
    let (px, pz) = (3.0, -12.25);
    bricks.cube(
        Vec3::new(0.0, (PLATFORM_Y - 0.08) * 0.5, (pz - HALF_L) * 0.5),
        Vec3::new(2.0 * px, PLATFORM_Y - 0.08, HALF_L + pz),
    );
    stones.cube(
        Vec3::new(0.0, PLATFORM_Y - 0.04, (pz - HALF_L) * 0.5 + 0.03),
        Vec3::new(2.0 * px + 0.1, 0.08, HALF_L + pz + 0.06),
    );
    gh.block(Vec3::new(-px, 0.0, -HALF_L), Vec3::new(px, PLATFORM_Y, pz));
    // Two steps, each laid from separate worn blocks: none the same length, none quite square
    // to its neighbour, the joints between them open.
    for (step, (top, z0, z1)) in [(0.36_f32, -11.5_f32, -11.88_f32), (0.68, -11.88, pz)]
        .into_iter()
        .enumerate()
    {
        let mut x = -1.3;
        while x < 1.28 {
            let length = rng.range(0.5, 0.95_f32).min(1.3 - x);
            let sink = rng.range(0.0, 0.025);
            let size = Vec3::new(
                length - 0.014,
                top - sink,
                (z0 - z1) + rng.range(-0.02, 0.03),
            );
            stones.obox(
                Vec3::new(
                    x + length * 0.5,
                    size.y * 0.5,
                    (z0 + z1) * 0.5 + rng.jitter(0.012),
                ),
                size * 0.5,
                Quat::from_rotation_y(rng.jitter(0.025)) * Quat::from_rotation_z(rng.jitter(0.012)),
                Vec2::new(x * 1.7 + step as f32 * 3.1, step as f32 * 2.3),
            );
            x += length;
        }
        gh.block(Vec3::new(-1.3, 0.0, z1), Vec3::new(1.3, top, z0));
    }

    gh.add_baked("brick", bricks.finish(), brick);
    gh.add_baked("stone", stones.finish(), stone);
    gh.add_baked_unreflected("pool-tile", tiles.finish(), pool_tile);
    gh.add_baked_unreflected("soil", soils.finish(), soil);
    Ok(())
}
