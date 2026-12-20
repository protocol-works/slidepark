//! The grotto the river was to come out of: sprayed concrete rockwork over a cage of bar, left
//! off half way.

use relic::prelude::*;

use super::kit::{self, Batch, sheet, smooth};
use super::shell::{river, towards};
use super::{Set, WALL_X};
use crate::zone::Collider;

/// Where along the wall it stands, and where the finished coat stops.
const ALONG: (f32, f32) = (-6.6, 1.9);
const COATED: f32 = -4.6;
/// Half the width of the mouth over the channel, and the height of its arch.
const ARCH: (f32, f32) = (2.05, 1.62);

fn hash(x: i32, y: i32, z: i32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374_761_393)
        ^ (y as u32).wrapping_mul(668_265_263)
        ^ (z as u32).wrapping_mul(2_147_483_647);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    ((h ^ (h >> 16)) & 0xffff) as f32 / 65_535.0
}

fn noise(p: Vec3) -> f32 {
    let i = p.floor();
    let f = p - i;
    let u = f * f * (Vec3::splat(3.0) - 2.0 * f);
    let at = |x: i32, y: i32, z: i32| hash(i.x as i32 + x, i.y as i32 + y, i.z as i32 + z);
    let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
    let plane = |z: i32| {
        mix(
            mix(at(0, 0, z), at(1, 0, z), u.x),
            mix(at(0, 1, z), at(1, 1, z), u.x),
            u.y,
        )
    };
    mix(plane(0), plane(1), u.z) * 2.0 - 1.0
}

/// The smooth form under the rock, at `z` along the wall and `v` from the ground (or the crown
/// of the arch) over the top and back to the wall.
fn form(z: f32, v: f32) -> Vec3 {
    let (from, to) = ALONG;
    let t = ((z - from) / (to - from)).clamp(0.0, 1.0);
    let swell = (t * (1.0 - t) * 4.0).max(0.0).powf(0.45);
    let high = 0.35 + 2.35 * swell + 0.35 * (z * 1.3).sin();
    let deep = 0.25 + 1.25 * swell + 0.18 * (z * 2.1 + 1.0).sin();
    let (middle, _) = river(WALL_X);
    let off = ((z - middle) / ARCH.0).abs();
    let under = if off < 1.0 {
        ARCH.1 * (1.0 - off.powi(3)).sqrt()
    } else {
        0.0
    };
    let under = under.min(high - 0.5);
    // Out along the underside, up the face, back over the top.
    let a = v * 1.15 - 0.15;
    if a < 0.0 {
        let k = 1.0 + a / 0.15;
        return Vec3::new(WALL_X - deep * k, under, z);
    }
    let b = a * std::f32::consts::FRAC_PI_2;
    let (s, c) = b.sin_cos();
    Vec3::new(
        WALL_X - deep * c.max(0.0).powf(0.55),
        under + (high - under) * s.max(0.0).powf(0.75),
        z,
    )
}

/// The rock itself: the form broken into ledges.
fn rock(z: f32, v: f32) -> Vec3 {
    let p = form(z, v);
    let out = Vec3::new(-1.0, 0.35, 0.0).normalize();
    let warp = noise(p * 0.9) * 0.30;
    let beds = (p.y + warp) * 2.6 + noise(Vec3::new(3.0, p.y * 0.7, p.z * 0.8)) * 0.6;
    let step = beds - beds.floor();
    let ledge = smooth(0.0, 0.22, step) * (1.0 - 0.55 * step);
    let block = noise(Vec3::new(
        beds.floor() * 5.3,
        1.7,
        p.z * 1.5 + beds.floor() * 2.3,
    ));
    let rough = noise(p * 4.3) * 0.5 + noise(p * 9.7) * 0.22 + noise(p * 21.0) * 0.10;
    let amount = 0.17 * ledge + 0.15 * block + 0.075 * rough - 0.10;
    // Nothing is pushed into the wall or below the ground.
    let keep = smooth(0.0, 0.12, WALL_X - p.x);
    p + out * (amount * keep)
}

/// Builds it.
pub fn build(set: &mut Set<'_, '_>) {
    let (from, to) = ALONG;
    let mut coat = Batch::new();
    let edge = |v: f32| {
        COATED
            + 0.35 * noise(Vec3::new(2.0, v * 6.0, 0.5))
            + 0.14 * noise(Vec3::new(7.0, v * 19.0, 2.5))
    };
    let outside = |u: f32, v: f32| {
        let z = edge(v) + (to - edge(v)) * u;
        let p = rock(z, v);
        (p, [z * 0.92 + p.x * 0.35, -p.y - p.x * 0.35])
    };
    coat.add(
        &towards(sheet(112, 58, outside), Vec3::new(-1.0, 0.6, 0.0)),
        Mat4::IDENTITY,
    );
    set.solid(coat, set.mats.rock, "rockwork");
    // The broken edge of the coat: its thickness, seen in raw cement.
    let rim = |u: f32, v: f32| {
        let z = edge(v);
        let (outer, inner) = (rock(z, v), form(z, v) + Vec3::new(0.06, -0.05, 0.02));
        let p =
            outer.lerp(inner, u) + Vec3::Z * (0.02 * u * noise(Vec3::new(1.0, v * 40.0, u * 5.0)));
        (p, [u * 0.12, v * 3.0])
    };
    let mut edge_coat = Batch::new();
    edge_coat.add(&towards(sheet(3, 58, rim), Vec3::NEG_Z), Mat4::IDENTITY);
    // Back of the coat, dark.
    let back = |u: f32, v: f32| {
        let z = edge(v) + 0.9 * u;
        (form(z, v) + Vec3::new(0.06, -0.05, 0.0), [u, v * 3.0])
    };
    edge_coat.add(
        &towards(sheet(8, 40, back), Vec3::new(1.0, -0.4, 0.0)),
        Mat4::IDENTITY,
    );
    set.solid(edge_coat, set.mats.formed, "rockwork-edge");

    // The cage that was still to be sprayed, reaching under the coat.
    let mut cage = Batch::new();
    let steps = 11;
    for k in 0..=14 {
        let z = from + 0.15 + (COATED + 0.35 - from) * k as f32 / 14.0;
        let run: Vec<Vec3> = (0..=steps)
            .map(|j| form(z, 0.14 + 0.84 * j as f32 / steps as f32))
            .collect();
        cage.add(&kit::wire(&run, 0.0055, 5), Mat4::IDENTITY);
    }
    for j in 1..12 {
        let v = 0.14 + 0.84 * j as f32 / 12.0;
        let run: Vec<Vec3> = (0..=7)
            .map(|k| {
                form(from + 0.02 + (COATED + 0.5 - from) * k as f32 / 7.0, v) + Vec3::X * 0.011
            })
            .collect();
        cage.add(&kit::wire(&run, 0.0055, 5), Mat4::IDENTITY);
    }
    set.trim(cage, set.mats.rust, "rock-cage");

    // Solid as two jambs, a lintel and the cage's low end.
    let (middle, _) = river(WALL_X);
    let mut solid = |z0: f32, z1: f32, y0: f32, y1: f32, deep: f32| {
        set.colliders.push(Collider::aabb(
            Vec3::new(WALL_X - deep, y0, z0),
            Vec3::new(WALL_X, y1, z1),
        ));
    };
    let (l, r) = (middle - ARCH.0 + 0.1, middle + ARCH.0 - 0.1);
    solid(from, -5.6, 0.0, 1.6, 0.9);
    solid(-5.6, l, 0.0, 2.9, 1.55);
    solid(r, to - 0.4, 0.0, 2.6, 1.45);
    solid(to - 0.4, to, 0.0, 1.2, 0.8);
    solid(l, r, 1.42, 2.95, 1.55);
}

/// The rest of the coat, as it was to be: from the far end to where the builders stopped.
pub fn finished() -> MeshData {
    let (from, _) = ALONG;
    let edge = |v: f32| {
        COATED
            + 0.35 * noise(Vec3::new(2.0, v * 6.0, 0.5))
            + 0.14 * noise(Vec3::new(7.0, v * 19.0, 2.5))
    };
    let outside = |u: f32, v: f32| {
        // A hand further than that, just under what is there.
        let z = from + (edge(v) + 0.10 - from) * u;
        let p = rock(z, v) + Vec3::X * (0.006 * smooth(0.96, 0.99, u));
        (p, [z * 0.92 + p.x * 0.35, -p.y - p.x * 0.35])
    };
    towards(sheet(50, 68, outside), Vec3::new(-1.0, 0.6, 0.0))
}

/// The sheet of water that was to fall over the mouth of the grotto into the river.
pub fn fall() -> MeshData {
    let (middle, _) = river(WALL_X);
    let point = |u: f32, v: f32| {
        let z = middle + (u - 0.5) * 2.3;
        let lip = rock(z, 0.17);
        // It leaps clear of the rock and breaks up as it falls.
        let t = v * ((lip.y + 0.10) * 2.0 / 9.8).sqrt();
        let y = lip.y + 0.02 - 4.9 * t * t;
        let ragged = 0.05 * v * (z * 11.0).sin() + 0.02 * v * (z * 27.0 + 1.0).sin();
        (
            Vec3::new(lip.x - 0.03 - 0.55 * t + ragged, y, z),
            [z * 1.2, v * 1.8],
        )
    };
    towards(sheet(60, 24, point), Vec3::NEG_X)
}
