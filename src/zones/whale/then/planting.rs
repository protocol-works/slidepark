//! What grew there: palms, bananas, split leaves and flowers, every leaf a bent blade of its own,
//! in tubs of mosaic with white rims. No two tubs are planted alike.

use super::*;
use crate::zones::whale;

/// Where things are in `leaves.webp`: left, top, right, bottom. A leaf's tip is at the top.
const BROAD: [f32; 4] = leaf_cell(0);
const SPLIT: [f32; 4] = leaf_cell(1);
const CROTON: [f32; 4] = leaf_cell(2);
const PALM: [f32; 4] = leaf_cell(3);
const HIBISCUS: usize = 0;
const LILY: usize = 1;
const DAISY: usize = 2;
const GERANIUM: usize = 3;

const fn leaf_cell(k: usize) -> [f32; 4] {
    let left = k as f32 * 0.25;
    [left + 0.006, 0.006, left + 0.244, 0.744]
}

/// The golden angle: what grows goes round by it.
const ROUND: f32 = 2.399_963;

/// Everything green, by what it is made of.
#[derive(Default)]
struct Grown {
    leaves: Batch,
    stalks: Batch,
    trunks: Batch,
}

/// What a frond carries: pairs of leaflets, the cells each is bent in, and how wide they are.
struct Leaflets {
    pairs: usize,
    cells: u32,
    stout: f32,
}

const OF_A_PALM: Leaflets = Leaflets {
    pairs: 23,
    cells: 2,
    stout: 0.62,
};
const OF_A_FERN: Leaflets = Leaflets {
    pairs: 11,
    cells: 1,
    stout: 1.0,
};

/// A blade from `foot` along `way`, `long` and `wide`, that hangs over by `droop` and is folded
/// along its midrib.
struct Blade {
    cell: [f32; 4],
    foot: Vec3,
    way: Vec3,
    long: f32,
    wide: f32,
    droop: f32,
    /// Cells along it: more for the big ones.
    cells: u32,
}

impl Grown {
    fn blade(&mut self, b: &Blade) {
        let side = b.way.cross(Vec3::Y).normalize_or(Vec3::X);
        let point = |u: f32, v: f32| {
            let s = 1.0 - v;
            let x = u * 2.0 - 1.0;
            let fold = 0.16 * b.wide * (x.abs() - 0.5) * (1.0 - s * 0.6);
            let p = b.foot + b.way * (b.long * s) - Vec3::Y * (b.droop * b.long * s * s)
                + side * (x * b.wide * 0.5)
                + Vec3::Y * fold;
            (
                p,
                [
                    b.cell[0] + (b.cell[2] - b.cell[0]) * u,
                    b.cell[1] + (b.cell[3] - b.cell[1]) * v,
                ],
            )
        };
        let mut mesh = towards(sheet(2, b.cells, point), Vec3::Y);
        // Leaves let light through: none is as dark below as its slope would make it.
        for v in &mut mesh.vertices {
            let n = Vec3::from(v.normal);
            v.normal = (n + Vec3::Y * 0.35).normalize_or(Vec3::Y).to_array();
        }
        self.leaves.add(&mesh, Mat4::IDENTITY);
    }

    /// A clump of leaves from one foot: the youngest stand up, the oldest lie over.
    fn clump(
        &mut self,
        rng: &mut Rng,
        at: Vec3,
        cell: [f32; 4],
        count: usize,
        (long, wide): (f32, f32),
    ) {
        let start = rng.range(0.0, TAU);
        for k in 0..count {
            let age = (k as f32 + 0.5) / count as f32;
            let a = start + k as f32 * ROUND + rng.jitter(0.2);
            let rise = 1.36 - 0.95 * age + rng.jitter(0.10);
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let long = long * rng.range(0.78, 1.10) * (1.0 - 0.18 * age);
            self.blade(&Blade {
                cell,
                foot: at + out * (0.03 + 0.05 * age),
                way: out * rise.cos() + Vec3::Y * rise.sin(),
                long,
                wide,
                droop: 0.18 + 0.50 * age + rng.jitter(0.06),
                cells: 7,
            });
        }
    }

    /// A frond: a rib that arches over with leaflets to both sides of it.
    fn frond(&mut self, foot: Vec3, way: Vec3, long: f32, droop: f32, leaflets: &Leaflets) {
        let Leaflets {
            pairs,
            cells,
            stout,
        } = *leaflets;
        let rib = |s: f32| foot + way * (long * s) - Vec3::Y * (droop * long * s * s);
        let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let spine: Vec<Vec3> = (0..=7).map(|k| rib(k as f32 / 7.0)).collect();
        self.stalks.add(
            &kit::wire(&spine, 0.0055 * long.max(0.4), 4),
            Mat4::IDENTITY,
        );
        for k in 0..pairs {
            let s = 0.16 + 0.84 * (k as f32 + 0.5) / pairs as f32;
            let on = (rib(s + 0.01) - rib(s - 0.01)).normalize_or(way);
            let full = (s * 1.12).min(1.0).powf(0.5) * smooth(1.10, 0.55, s).max(0.22);
            for hand in [-1.0_f32, 1.0] {
                let lift = side.cross(on) * 0.22 * -1.0_f32.copysign(side.cross(on).y);
                let out = (side * hand + on * (0.45 + 0.9 * s * s) - lift).normalize();
                self.blade(&Blade {
                    cell: PALM,
                    foot: rib(s),
                    way: out,
                    long: long * 0.34 * full,
                    wide: (long * 0.028 + 0.010) * stout,
                    droop: 0.34,
                    cells,
                });
            }
        }
    }

    /// A palm with a ringed trunk `high`, and `count` fronds `long` at the top of it.
    fn palm(&mut self, rng: &mut Rng, at: Vec3, high: f32, count: usize, long: f32) {
        let mut profile = vec![(0.085, 0.0)];
        let rings = (high / 0.075) as usize;
        for k in 0..rings {
            let y = high * (k as f32 + 0.5) / rings as f32;
            let r = 0.060 - 0.014 * y / high + 0.022 * (-y * 7.0).exp();
            profile.extend([(r + 0.005, y), (r, y + high * 0.38 / rings as f32)]);
        }
        profile.extend([(0.052, high + 0.03), (0.0, high + 0.12)]);
        let lean =
            Quat::from_rotation_x(rng.jitter(0.07)) * Quat::from_rotation_z(rng.jitter(0.07));
        self.trunks.at(&kit::lathe(&profile, 14), at, lean);
        let crown = at + lean * Vec3::Y * high;
        let start = rng.range(0.0, TAU);
        for k in 0..count {
            let age = (k as f32 + 0.5) / count as f32;
            let a = start + k as f32 * ROUND;
            let rise = 1.28 - 1.25 * age + rng.jitter(0.08);
            let way = Vec3::new(a.cos() * rise.cos(), rise.sin(), a.sin() * rise.cos());
            let long = long * rng.range(0.86, 1.08);
            self.frond(crown, way, long, 0.36 + 0.30 * age, &OF_A_PALM);
        }
    }

    /// A fern: the same fronds, small and many.
    fn fern(&mut self, rng: &mut Rng, at: Vec3, long: f32) {
        let start = rng.range(0.0, TAU);
        for k in 0..13 {
            let age = (k as f32 + 0.5) / 13.0;
            let a = start + k as f32 * ROUND;
            let rise = 1.25 - 0.95 * age;
            let way = Vec3::new(a.cos() * rise.cos(), rise.sin(), a.sin() * rise.cos());
            let long = long * rng.range(0.82, 1.12);
            self.frond(at, way, long, 0.55 + 0.25 * age, &OF_A_FERN);
        }
    }

    /// `count` blossoms of one kind over a cushion of small leaves, within `spread` of `at`.
    fn flowers(
        &mut self,
        rng: &mut Rng,
        at: Vec3,
        kind: usize,
        count: usize,
        (spread, high, wide): (Vec2, f32, f32),
        turn: Quat,
    ) {
        let left = kind as f32 * 0.25;
        for k in 0..count {
            let r = ((k as f32 + 0.5) / count as f32).sqrt();
            let a = k as f32 * ROUND;
            let off = Vec3::new(a.cos() * r * spread.x, 0.0, a.sin() * r * spread.y);
            let foot = at + turn * (off * 0.72);
            let lean = (turn * off) * 0.55 + Vec3::new(rng.jitter(0.05), 0.0, rng.jitter(0.05));
            let top = foot + lean + Vec3::Y * (high * rng.range(0.78, 1.14));
            self.stalks.add(
                &kit::wire(&[foot, (foot + top) * 0.5 + Vec3::Y * 0.02, top], 0.0035, 4),
                Mat4::IDENTITY,
            );
            // Three leaves up every stalk.
            for j in 0..3 {
                let b = a * 1.7 + j as f32 * 2.1;
                let out = Vec3::new(b.cos(), 0.62, b.sin()).normalize();
                self.blade(&Blade {
                    cell: BROAD,
                    foot: foot.lerp(top, 0.18 + 0.27 * j as f32),
                    way: out,
                    long: rng.range(0.11, 0.17),
                    wide: 0.062,
                    droop: 0.45,
                    cells: 2,
                });
            }
            // The blossom, a shallow bowl turned out and up.
            let face = (Vec3::Y * 0.85
                + lean.normalize_or(Vec3::Z) * 0.8
                + Vec3::new(rng.jitter(0.25), 0.0, rng.jitter(0.25)))
            .normalize();
            let x = face.cross(Vec3::Y).normalize_or(Vec3::X);
            let y = x.cross(face);
            let wide = wide * rng.range(0.82, 1.14) * 0.5;
            let deep = if kind == GERANIUM { -0.55 } else { 0.30 };
            let bowl = |u: f32, v: f32| {
                let d = Vec2::new(u * 2.0 - 1.0, 1.0 - v * 2.0);
                let p =
                    top + (x * d.x + y * d.y) * wide + face * (d.length_squared() * wide * deep);
                (p, [left + 0.006 + 0.238 * u, 0.756 + 0.238 * v])
            };
            self.leaves
                .add(&towards(sheet(4, 4, bowl), face), Mat4::IDENTITY);
        }
    }

    /// A shrub of coloured leaves on woody stems.
    fn croton(&mut self, rng: &mut Rng, at: Vec3, high: f32) {
        for k in 0..5 {
            let a = k as f32 * ROUND + rng.jitter(0.3);
            let lean = if k == 0 { 0.04 } else { 0.30 };
            let top =
                at + Vec3::new(a.cos() * lean, 1.0, a.sin() * lean) * (high * rng.range(0.7, 1.0));
            self.stalks.add(
                &kit::wire(&[at, at.lerp(top, 0.5), top], 0.007, 5),
                Mat4::IDENTITY,
            );
            for j in 0..9 {
                let s = 0.30 + 0.70 * j as f32 / 8.0;
                let b = a + j as f32 * ROUND;
                let rise = 0.15 + 0.85 * s * s;
                self.blade(&Blade {
                    cell: CROTON,
                    foot: at.lerp(top, s),
                    way: Vec3::new(b.cos() * rise.cos(), rise.sin(), b.sin() * rise.cos()),
                    long: rng.range(0.22, 0.31),
                    wide: 0.088,
                    droop: 0.42,
                    cells: 4,
                });
            }
        }
    }
}

/// A tub in mosaic between a white plinth and a white rim: `size` on the floor at `at`. Returns the
/// height of its soil.
fn tub(
    (white, tile, soil): (&mut Batch, &mut Batch, &mut Batch),
    at: Vec3,
    size: Vec3,
    turn: Quat,
) -> f32 {
    const WALL: f32 = 0.085;
    let ring = |batch: &mut Batch, wide: Vec2, wall: f32, y: f32, high: f32, r: f32| {
        for (dx, dz, sx, sz) in [
            (0.0, (wide.y - wall) * 0.5, wide.x, wall),
            (0.0, (wall - wide.y) * 0.5, wide.x, wall),
            ((wide.x - wall) * 0.5, 0.0, wall, wide.y - 2.0 * wall),
            ((wall - wide.x) * 0.5, 0.0, wall, wide.y - 2.0 * wall),
        ] {
            batch.block(
                Vec3::new(sx, high, sz),
                r,
                at + turn * Vec3::new(dx, y, dz),
                turn,
            );
        }
    };
    let across = Vec2::new(size.x, size.z);
    ring(
        tile,
        across - 0.03,
        WALL,
        size.y * 0.5 + 0.03,
        size.y - 0.08,
        0.004,
    );
    ring(white, across, WALL + 0.03, size.y - 0.032, 0.064, 0.020);
    ring(white, across, WALL + 0.02, 0.05, 0.10, 0.010);
    soil.cuboid(
        Vec3::new(size.x - 0.2, 0.03, size.z - 0.2),
        at + Vec3::Y * (size.y - 0.075),
        turn,
    );
    size.y - 0.06
}

/// Sets out all of it.
pub(super) fn planting(past: &mut Past<'_>, props: &Props) {
    let (mut white, mut tile, mut soil) = (Batch::new(), Batch::new(), Batch::new());
    let mut green = Grown::default();
    let mut rng = Rng::new(1988);
    let rng = &mut rng;
    let mut plant = |at: Vec3, size: Vec3, yaw: f32| {
        let turn = Quat::from_rotation_y(yaw);
        let high = tub((&mut white, &mut tile, &mut soil), at, size, turn);
        (at + Vec3::Y * high, turn)
    };

    // Under the picture: low enough to see that over them. Bananas, split leaves, geraniums.
    let (at, turn) = plant(Vec3::new(11.45, 0.0, 5.2), Vec3::new(2.9, 0.78, 1.76), 0.10);
    let on = |x: f32, z: f32| at + turn * Vec3::new(x, 0.0, z);
    green.clump(rng, on(0.85, 0.20), BROAD, 9, (1.15, 0.34));
    green.clump(rng, on(0.05, 0.30), SPLIT, 10, (0.95, 0.44));
    green.croton(rng, on(-0.60, 0.30), 0.60);
    green.fern(rng, on(-1.08, -0.05), 0.56);
    green.flowers(
        rng,
        on(-0.05, -0.52),
        GERANIUM,
        15,
        (Vec2::new(0.95, 0.17), 0.24, 0.13),
        turn,
    );

    // In the corner: two palms with red flowers at their feet.
    let (at, turn) = plant(Vec3::new(13.1, 0.0, 9.4), Vec3::new(1.94, 0.9, 2.2), 0.0);
    let on = |x: f32, z: f32| at + turn * Vec3::new(x, 0.0, z);
    green.palm(rng, on(0.30, 0.45), 2.15, 13, 1.50);
    green.palm(rng, on(-0.15, -0.40), 1.15, 11, 1.25);
    green.clump(rng, on(0.50, -0.55), SPLIT, 8, (0.80, 0.38));
    green.flowers(
        rng,
        on(-0.55, 0.45),
        HIBISCUS,
        9,
        (Vec2::new(0.22, 0.45), 0.42, 0.15),
        turn,
    );
    green.flowers(
        rng,
        on(-0.40, -0.70),
        HIBISCUS,
        7,
        (Vec2::new(0.38, 0.18), 0.34, 0.15),
        turn,
    );

    // A low trough of daisies.
    let (at, turn) = plant(Vec3::new(8.4, 0.0, 10.6), Vec3::new(1.2, 0.8, 0.62), 0.5);
    green.flowers(
        rng,
        at,
        DAISY,
        24,
        (Vec2::new(0.46, 0.18), 0.26, 0.085),
        turn,
    );
    green.fern(rng, at + turn * Vec3::new(0.34, 0.0, 0.04), 0.36);

    // Across the river: lilies over coloured leaves, and ferns with geraniums beside them.
    let (at, turn) = plant(Vec3::new(10.9, 0.0, -5.1), Vec3::new(1.2, 1.0, 1.02), -0.22);
    let on = |x: f32, z: f32| at + turn * Vec3::new(x, 0.0, z);
    green.croton(rng, on(-0.20, -0.10), 0.70);
    green.croton(rng, on(0.26, 0.20), 0.50);
    green.flowers(
        rng,
        on(0.16, 0.30),
        LILY,
        8,
        (Vec2::new(0.34, 0.14), 0.52, 0.16),
        turn,
    );
    let (at, turn) = plant(Vec3::new(12.35, 0.0, -4.5), Vec3::new(1.2, 0.55, 1.02), 0.5);
    let on = |x: f32, z: f32| at + turn * Vec3::new(x, 0.0, z);
    green.fern(rng, on(-0.22, 0.10), 0.66);
    green.fern(rng, on(0.30, -0.16), 0.50);
    green.flowers(
        rng,
        on(0.22, 0.28),
        GERANIUM,
        8,
        (Vec2::new(0.28, 0.14), 0.24, 0.13),
        turn,
    );

    // Under the deck's edge, where one comes off the stairs: a palm by itself.
    let (at, turn) = plant(
        Vec3::new(-7.97, 0.0, -5.5),
        Vec3::new(1.65, 0.8, 0.95),
        0.35,
    );
    let on = |x: f32, z: f32| at + turn * Vec3::new(x, 0.0, z);
    green.palm(rng, on(-0.25, 0.0), 0.95, 12, 1.15);
    green.clump(rng, on(0.48, 0.05), SPLIT, 8, (0.72, 0.34));
    green.flowers(
        rng,
        on(0.10, 0.28),
        LILY,
        7,
        (Vec2::new(0.50, 0.08), 0.34, 0.13),
        turn,
    );

    // By the way out, in front of the pier.
    let (at, turn) = plant(whale::corner::POINT, whale::corner::ROOM.with_y(0.52), 0.0);
    let on = |x: f32, z: f32| at + turn * Vec3::new(x, 0.0, z);
    green.clump(rng, on(0.0, 0.02), BROAD, 8, (0.86, 0.25));
    green.flowers(
        rng,
        on(0.0, 0.08),
        HIBISCUS,
        5,
        (Vec2::new(0.17, 0.05), 0.22, 0.12),
        turn,
    );

    let cast = props
        .mats
        .formed
        .with_color_hex(0xffffff)
        .with_normal_scale(0.12);
    past.add(white, kit_white(cast), "then-tubs");
    past.add(
        tile,
        props_kit::scrubbed(props.green.tile.with_color_hex(0xd6ecf2), 1.7).with_uv_scale(1.5, 1.5),
        "then-tubs-tile",
    );
    past.add(
        soil,
        props
            .mats
            .screed
            .with_color_hex(0x4a3526)
            .with_normal_scale(1.0),
        "then-soil",
    );
    past.add(green.leaves, props.green.leaves, "then-leaves");
    let stalks = past.add(green.stalks, props.stuff.matt(0x5f7d33), "then-stalks");
    // The leaves on them throw shadow enough.
    kit::shadowless(past.scene, &stalks);
    past.add(
        green.trunks,
        props
            .mats
            .timber
            .with_color_hex(0x8c7357)
            .with_uv_scale(3.0, 3.0),
        "then-trunks",
    );
}

/// Limewash over cast concrete.
fn kit_white(mut cast: StandardMaterial) -> StandardMaterial {
    cast.albedo_map = None;
    cast.with_color_hex(0xf3efe4).with_roughness(0.62)
}
