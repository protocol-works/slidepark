//! What lies on and in the flood water: lily pads with curled, notched rims and a few flowers
//! among them, duckweed gathered along every wall, the dribble still running out of the coral
//! slide, and a garden chair that went over years ago.

use std::f32::consts::TAU;

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::flora::open_water;
use super::geo::{Builder, Rng, noise2};
use super::shell::{COPING_W, POOL, Rect, beds};
use super::{Gh, HALF_L, WATER_Y};

/// One lily pad of radius `r` centred on `at`: a disc with a wedge cut out of it, its rim
/// lifted off the water unevenly and, on some, curled right up along one side.
fn pad(b: &mut Builder, rng: &mut Rng, at: Vec3, r: f32) {
    let cell = rng.index(4);
    let middle = Vec2::new(
        0.25 + 0.5 * (cell % 2) as f32,
        0.25 + 0.5 * (cell / 2) as f32,
    );
    let turn = rng.range(0.0, TAU);
    let notch = rng.range(0.25, 0.6);
    let curl = if rng.chance(0.3) {
        rng.range(0.25, 0.5) * r
    } else {
        0.0
    };
    let curl_toward = rng.range(0.0, TAU);
    let steps = 14;
    let rim: Vec<(Vec3, Vec2)> = (0..=steps)
        .map(|i| {
            let around = notch * 0.5 + (TAU - notch) * i as f32 / steps as f32;
            let a = turn + around;
            let wobble = noise2(at.x * 9.0 + a.cos() * 2.0, at.z * 9.0 + a.sin() * 2.0);
            let facing = (a - curl_toward).cos().max(0.0);
            let lift = 0.003 + 0.016 * wobble + curl * facing * facing * facing;
            let reach = r * (0.93 + 0.1 * wobble) * (1.0 - 0.25 * curl / r * facing);
            (
                at + Vec3::new(a.cos() * reach, lift, a.sin() * reach),
                middle + Vec2::new(around.cos(), around.sin()) * 0.235,
            )
        })
        .collect();
    for i in (0..steps).step_by(2) {
        b.quad(
            [at, rim[i].0, rim[i + 1].0, rim[i + 2].0],
            [middle, rim[i].1, rim[i + 1].1, rim[i + 2].1],
            Vec3::Y,
        );
    }
}

/// A water-lily flower standing just clear of the water at `at`: two rings of pointed petals,
/// the outer ring open, the inner one cupped.
fn flower(b: &mut Builder, rng: &mut Rng, at: Vec3, size: f32) {
    let start = rng.range(0.0, TAU);
    for (count, tilt, length, offset) in [
        (9, 0.45_f32, 1.0, 0.0),
        (7, 1.0, 0.8, 0.4),
        (5, 1.35, 0.55, 0.9),
    ] {
        for k in 0..count {
            let a = start + offset + k as f32 / count as f32 * TAU;
            let out = Vec3::new(a.cos() * tilt.cos(), tilt.sin(), a.sin() * tilt.cos());
            let across = Vec3::new(-a.sin(), 0.0, a.cos());
            let (len, half) = (size * length, size * 0.2);
            let belly = at + out * (len * 0.5) - Vec3::Y * (len * 0.06);
            let corners = [
                at,
                belly + across * half,
                at + out * len,
                belly - across * half,
            ];
            b.card(corners, Vec2::ZERO, Vec2::ONE);
        }
    }
}

/// Duckweed along the outside of `r`: mats that are dense against the wall and thin out over
/// open water, each piece its own width.
fn duckweed(b: &mut Builder, rng: &mut Rng, r: Rect) {
    let y = WATER_Y + 0.006;
    let corners = [
        (
            Vec2::new(r.min.x, r.min.y),
            Vec2::new(r.max.x, r.min.y),
            Vec2::new(0.0, -1.0),
        ),
        (
            Vec2::new(r.max.x, r.min.y),
            Vec2::new(r.max.x, r.max.y),
            Vec2::new(1.0, 0.0),
        ),
        (
            Vec2::new(r.max.x, r.max.y),
            Vec2::new(r.min.x, r.max.y),
            Vec2::new(0.0, 1.0),
        ),
        (
            Vec2::new(r.min.x, r.max.y),
            Vec2::new(r.min.x, r.min.y),
            Vec2::new(-1.0, 0.0),
        ),
    ];
    for (from, to, out) in corners {
        let length = (to - from).length();
        let along = (to - from) / length.max(1e-4);
        let mut walked = -0.3;
        while walked < length {
            let piece = rng.range(0.9, 1.9);
            let depth = rng.range(0.3, 1.0);
            let (a, c) = (from + along * walked, from + along * (walked + piece));
            walked += piece * rng.range(0.7, 1.0);
            let probe = (a + c) * 0.5 + out * 0.25;
            if !rng.chance(0.8) || !open_water(probe.x, probe.y, 0.0) {
                continue;
            }
            let p = |v: Vec2| Vec3::new(v.x, y, v.y);
            let (u0, u1) = if rng.chance(0.5) {
                (0.0, 1.0)
            } else {
                (1.0, 0.0)
            };
            b.quad(
                [p(a), p(c), p(c + out * depth), p(a + out * depth)],
                [
                    Vec2::new(u0, 0.0),
                    Vec2::new(u1, 0.0),
                    Vec2::new(u1, 1.0),
                    Vec2::new(u0, 1.0),
                ],
                Vec3::Y,
            );
        }
    }
}

/// Where the chair lies.
pub(super) const CHAIR: Vec3 = Vec3::new(-1.6, WATER_Y - 0.04, -7.0);

/// How it lies, for whoever stands it up again.
pub(super) fn chair_lies() -> Quat {
    Quat::from_rotation_y(2.3) * Quat::from_rotation_x(-1.05) * Quat::from_rotation_z(0.12)
}

/// A cast-iron garden chair, seat `0.42` m square, standing at `at` under `pose`.
fn chair(b: &mut Builder, at: Vec3, pose: Quat) {
    let p = |x: f32, y: f32, z: f32| at + pose * Vec3::new(x, y, z);
    let up = pose * Vec3::Y;
    let (half, seat, back) = (0.21, 0.44, 0.92);
    for (x, z) in [(-half, -half), (half, -half), (half, half), (-half, half)] {
        let top = if z < 0.0 { back } else { seat };
        b.rod(p(x * 1.12, 0.0, z * 1.15), p(x, top, z), 0.017, 6);
    }
    for z in [-half, half] {
        b.beam(p(-half, seat, z), p(half, seat, z), 0.025, 0.012, up);
    }
    for x in [-half, half] {
        b.beam(p(x, seat, -half), p(x, seat, half), 0.025, 0.012, up);
    }
    for k in 0..6 {
        let x = -half + 0.035 + k as f32 * 0.07;
        b.beam(
            p(x, seat + 0.008, -half),
            p(x, seat + 0.008, half),
            0.035,
            0.006,
            up,
        );
    }
    // The back: a hooped top rail and upright bars.
    let hoop: Vec<Vec3> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            p(
                -half + 2.0 * half * t,
                back + 0.09 * (t * std::f32::consts::PI).sin(),
                -half,
            )
        })
        .collect();
    for pair in hoop.windows(2) {
        b.rod(pair[0], pair[1], 0.016, 6);
    }
    for k in 1..5 {
        let x = -half + k as f32 * 0.084;
        b.rod(p(x, seat, -half), p(x, back + 0.05, -half), 0.01, 5);
    }
}

/// Builds everything on the water.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    let mut rng = Rng::new(4021);
    let (mut pads, mut petals, mut hearts) = (Builder::new(), Builder::new(), Builder::new());
    let (mut weed, mut iron) = (Builder::new(), Builder::new());

    // Lily pads in colonies, each colony spreading from one root.
    let mut colonies = 0;
    while colonies < 16 {
        let (x, z) = (rng.range(-4.6, 4.6), rng.range(-HALF_L + 1.2, HALF_L - 1.2));
        if !open_water(x, z, 0.5) || POOL.contains(x, z, -1.0) {
            continue;
        }
        colonies += 1;
        let count = 7 + rng.index(12);
        for k in 0..count {
            let (a, d) = (rng.range(0.0, TAU), rng.range(0.0, 1.0_f32).sqrt() * 1.1);
            let (px, pz) = (x + a.cos() * d, z + a.sin() * d);
            let r = rng.range(0.09, 0.24);
            if !open_water(px, pz, r) {
                continue;
            }
            let at = Vec3::new(px, WATER_Y + 0.008 + 0.0015 * (k % 5) as f32, pz);
            pad(&mut pads, &mut rng, at, r);
        }
        if rng.chance(0.7) {
            let at = Vec3::new(
                x + rng.jitter(0.3),
                WATER_Y + rng.range(0.03, 0.09),
                z + rng.jitter(0.3),
            );
            if open_water(at.x, at.z, 0.15) {
                let size = rng.range(0.07, 0.11);
                flower(&mut petals, &mut rng, at, size);
                hearts.cube(at + Vec3::Y * (size * 0.3), Vec3::splat(size * 0.3));
            }
        }
    }
    // A few pads have found the splash pool.
    for _ in 0..9 {
        let (x, z) = (rng.range(-2.2, 2.2), rng.range(-3.3, -0.4));
        let r = rng.range(0.1, 0.2);
        pad(&mut pads, &mut rng, Vec3::new(x, WATER_Y + 0.009, z), r);
    }

    // Duckweed against the beds, the pool surround and the platform.
    for bed in beds() {
        duckweed(&mut weed, &mut rng, bed.rect);
    }
    duckweed(
        &mut weed,
        &mut rng,
        Rect::new(
            POOL.min.x - COPING_W,
            POOL.min.y - COPING_W,
            POOL.max.x + COPING_W,
            POOL.max.y + COPING_W,
        ),
    );
    duckweed(&mut weed, &mut rng, Rect::new(-3.0, -HALF_L, 3.0, -11.4));

    // The chair, on its side with two legs in the air.
    let chair_at = CHAIR;
    chair(&mut iron, chair_at, chair_lies());
    gh.block(
        chair_at - Vec3::new(0.45, 0.2, 0.45),
        chair_at + Vec3::new(0.45, 0.6, 0.45),
    );

    let pad_map = gh.ctx.texture(&mut gh.scene, "pad.png", TexKind::Color)?;
    let pad_material = StandardMaterial::from_hex(0xbcc8a4)
        .with_albedo_map(pad_map)
        .with_alpha_cutoff(0.5)
        .with_alpha_to_coverage(true)
        .with_translucency(0.2, super::flora::LEAF_GLOW)
        .with_roughness(0.28)
        .with_emissive_map(pad_map)
        .with_emissive(0.015)
        .with_double_sided(true);
    gh.add_probe_lit_unreflected("lily-pads", pads.finish(), pad_material, false);
    let petal = StandardMaterial::from_hex(0xf3e3e6)
        .with_roughness(0.55)
        .with_translucency(0.4, 0xfff0e8)
        .with_double_sided(true);
    gh.add_probe_lit_unreflected("lily-flowers", petals.finish(), petal, false);
    let heart = StandardMaterial::from_hex(0xd9a520).with_roughness(0.7);
    gh.add_probe_lit_unreflected("lily-hearts", hearts.finish(), heart, false);

    let weed_map = gh
        .ctx
        .texture(&mut gh.scene, "duckweed.png", TexKind::Color)?;
    let weed_material = StandardMaterial::from_hex(0x8f9a6c)
        .with_albedo_map(weed_map)
        .with_alpha_cutoff(0.3)
        .with_alpha_to_coverage(true)
        .with_roughness(0.55)
        .with_emissive_map(weed_map)
        .with_emissive(0.04);
    gh.add_probe_lit_unreflected("duckweed", weed.finish(), weed_material, false);

    let paint = gh.material("iron", 0.6)?.with_color_hex(0xb4b9aa);
    gh.add_probe_lit("chair", iron.finish(), paint, true);

    // The coral slide still dribbles: a thin sheet off its lip and the froth where it lands.
    let lip = Vec3::new(0.0, 0.98 - 0.7, 1.74);
    let mut sheet = Builder::new();
    sheet.card(
        [
            lip + Vec3::new(-0.035, 0.0, 0.0),
            lip + Vec3::new(0.03, 0.0, 0.0),
            Vec3::new(0.018, WATER_Y, lip.z - 0.04),
            Vec3::new(-0.022, WATER_Y, lip.z - 0.04),
        ],
        Vec2::ZERO,
        Vec2::ONE,
    );
    let water = StandardMaterial::from_hex(0xe8f4ee)
        .with_roughness(0.06)
        .with_emissive(0.04)
        .with_double_sided(true)
        .transparent(0.42);
    gh.add_probe_lit_unreflected("dribble", sheet.finish(), water, false);
    let mut froth = Builder::new();
    let (c, half) = (Vec3::new(0.0, WATER_Y + 0.004, lip.z - 0.12), 0.42);
    froth.card(
        [
            c + Vec3::new(-half, 0.0, -half),
            c + Vec3::new(half, 0.0, -half),
            c + Vec3::new(half, 0.0, half),
            c + Vec3::new(-half, 0.0, half),
        ],
        Vec2::ZERO,
        Vec2::ONE,
    );
    let foam_map = gh.ctx.texture(&mut gh.scene, "foam.png", TexKind::Color)?;
    let foam = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(foam_map)
        .with_roughness(0.6)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    gh.add_probe_lit_unreflected("froth", froth.finish(), foam, false);
    Ok(())
}
