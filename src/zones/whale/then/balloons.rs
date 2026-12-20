//! Balloons: a bunch wherever somebody could tie one, and those that got away, under the roof with
//! their strings hanging down.

use super::corner::{BLUE, CREAM, RED, TEAL};
use super::furniture::stripe;
use super::*;

/// Where bunches are tied, how many there are to each, and how long the longest string is.
const TIED: [(Vec3, usize, f32); 5] = [
    // A post of the awning.
    (Vec3::new(8.72, 2.20, 6.9), 3, 0.95),
    // The bar, the stall with the cans, a deckchair.
    (Vec3::new(-6.62, 1.10, 0.95), 5, 1.15),
    (Vec3::new(2.35, 0.47, 8.02), 3, 1.75),
    (Vec3::new(0.42, 0.86, 10.0), 1, 1.20),
    // His arm rest.
    (Vec3::new(13.76, 2.60, 2.60), 2, 0.95),
];
/// And at the rail of the river: how far along.
const RAIL: f32 = 3.75;
/// Where the others went: under which bay, how many, and how long a string hangs from them. It is
/// short where she swims by close under the roof.
const AWAY: [(f32, f32, usize, f32); 6] = [
    (1.6, 2.2, 5, 1.5),
    (6.4, -5.8, 3, 0.35),
    (10.2, 5.9, 3, 0.35),
    (-3.0, -2.1, 4, 1.3),
    (-5.8, 6.2, 3, 0.35),
    (3.6, 9.6, 2, 0.35),
];

/// Lets them go.
pub(super) fn balloons(past: &mut Past<'_>, props: &Props) {
    let (mut skins, mut strings) = (Batch::new(), Batch::new());
    let mut rng = Rng::new(814);
    let mut many = 0;
    let mut one = |skins: &mut Batch, at: Vec3, lean: Quat, rng: &mut Rng| {
        let colours = [RED, stripe(0, 0.33, 0.5), BLUE, MUSTARD, TEAL, CREAM];
        many += 1 + usize::from(rng.unit() < 0.3);
        balloon(
            skins,
            at,
            lean,
            rng.range(0.88, 1.12),
            colours[many % colours.len()],
        );
    };
    let rail = bank(RAIL, HALF + 0.167).0.with_y(RIM + 0.96);
    for (tie, count, long) in TIED.into_iter().chain([(rail, 4, 0.72)]) {
        for k in 0..count {
            let a = k as f32 * 2.4 + tie.x;
            let aside = if count == 1 {
                0.05
            } else {
                0.17 + 0.03 * k as f32
            };
            let up = long - 0.11 * k as f32;
            let knot = tie + Vec3::new(a.cos() * aside, up, a.sin() * aside);
            let lean = Quat::from_rotation_arc(Vec3::Y, (knot - tie + Vec3::Y * 0.4).normalize());
            one(&mut skins, knot, lean, &mut rng);
            let bow = Vec3::new(a.cos(), -0.6, a.sin()) * (aside * 0.28);
            let line = [
                tie,
                tie.lerp(knot, 0.35) + bow,
                tie.lerp(knot, 0.75) + bow * 0.6,
                knot,
            ];
            strings.add(&kit::wire(&line, 0.0016, 5), Mat4::IDENTITY);
        }
    }
    for (x, z, count, string) in AWAY {
        for k in 0..count {
            let a = k as f32 * 2.2 + x;
            let r = if k == 0 { 0.0 } else { 0.24 + 0.09 * k as f32 };
            let (x, z) = (x + a.cos() * r, z + a.sin() * r);
            let knot = Vec3::new(x, roof::soffit(x) - 0.375, z);
            let lean =
                Quat::from_rotation_x(rng.jitter(0.22)) * Quat::from_rotation_z(rng.jitter(0.22));
            one(&mut skins, knot, lean, &mut rng);
            let long = string * rng.range(0.6, 1.0);
            let curl: Vec<Vec3> = (0..=10)
                .map(|i| {
                    let t = i as f32 / 10.0;
                    let b = t * 7.0 + a;
                    let wide = 0.030 * t;
                    knot - Vec3::Y * (t * long) + Vec3::new(b.cos() * wide, 0.0, b.sin() * wide)
                })
                .collect();
            strings.add(&kit::wire(&curl, 0.0016, 5), Mat4::IDENTITY);
        }
    }
    // The light goes through them.
    let rubber = (props.signs)
        .with_roughness(0.16)
        .with_clearcoat(0.5, 0.08)
        .with_normal_scale(0.0)
        .with_translucency(0.55, 0xffe2c4);
    let skins = past.add(skins, rubber, "then-balloons");
    kit::shadowless(past.scene, &skins);
    past.matt(strings, 0xe8e2d2);
}

/// A yellow in `signs.jpg`.
const MUSTARD: [f32; 2] = [0.40, 0.385];

/// One with its knot at `at`.
fn balloon(into: &mut Batch, at: Vec3, lean: Quat, size: f32, uv: [f32; 2]) {
    let profile = [
        (0.0, -0.016),
        (0.012, -0.014),
        (0.005, 0.0),
        (0.018, 0.012),
        (0.060, 0.070),
        (0.098, 0.135),
        (0.121, 0.200),
        (0.124, 0.250),
        (0.106, 0.305),
        (0.066, 0.345),
        (0.0, 0.360),
    ];
    let mut mesh = kit::lathe(&profile, 18);
    mesh.vertices.iter_mut().for_each(|v| v.uv = uv);
    let world = Mat4::from_scale_rotation_translation(Vec3::splat(size), lean, at);
    into.add(&mesh, world);
}
