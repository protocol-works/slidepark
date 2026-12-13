//! What is seen through the glass: the sunset sky, the hillside the greenhouse stands on and
//! the trees that have grown up around it.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::geo::{Builder, Rng, noise2};
use super::{Gh, HALF_L, HALF_W};

/// The engine hangs a cool, unshadowed fill light and a rim glow on a scene's environment
/// strength. Both flatten the shadows, so the scene's strength is set to this and the
/// image-based light is scaled back up by as much.
const ENGINE_FILL: f32 = 0.04;

/// How far the ground reaches from the middle of the greenhouse, in metres.
const REACH: f32 = 170.0;

/// The sky as an equirectangular map, from the panorama of the upper hemisphere in `sky.jpg`
/// (sun in the middle of its width, horizon along its bottom edge), turned so its sun stands
/// where the scene's sun does.
fn sky(panorama: &Texture2D, sun: Vec3) -> EnvironmentMap {
    let (w, h) = (1024_u32, 512_u32);
    let (pw, ph) = (panorama.width() as usize, panorama.height() as usize);
    let rgba = panorama.rgba();
    let sun_azimuth = sun.z.atan2(sun.x);
    let texel = |x: usize, y: usize| {
        let i = (y.min(ph - 1) * pw + x % pw) * 4;
        Vec3::new(
            (f32::from(rgba[i]) / 255.0).powf(2.2),
            (f32::from(rgba[i + 1]) / 255.0).powf(2.2),
            (f32::from(rgba[i + 2]) / 255.0).powf(2.2),
        )
    };
    let ground = Vec3::new(0.11, 0.1, 0.05);
    let mut pixels = Vec::with_capacity((w * h) as usize);
    for y in 0..h {
        let theta = (y as f32 + 0.5) / h as f32 * PI;
        for x in 0..w {
            let phi = ((x as f32 + 0.5) / w as f32 - 0.5) * TAU;
            let dir = Vec3::new(
                theta.sin() * phi.cos(),
                theta.cos(),
                theta.sin() * phi.sin(),
            );
            let u = ((phi - sun_azimuth) / TAU + 0.5).rem_euclid(1.0);
            let elevation = dir.y.clamp(-1.0, 1.0).asin();
            let t = (elevation / FRAC_PI_2).clamp(0.0, 1.0);
            let (fx, fy) = (u * pw as f32, (1.0 - t) * (ph - 1) as f32);
            let (x0, y0) = (fx as usize, fy as usize);
            let (ax, ay) = (fx.fract(), fy.fract());
            let top = texel(x0, y0).lerp(texel(x0 + 1, y0), ax);
            let bottom = texel(x0, y0 + 1).lerp(texel(x0 + 1, y0 + 1), ax);
            // Away from the sun the evening sky is cooler and deeper than the panorama's pink.
            let away = (0.5 - 0.5 * dir.dot(sun)).clamp(0.0, 1.0);
            let cool = Vec3::ONE.lerp(Vec3::new(0.74, 0.92, 1.14), away.sqrt());
            let mut rgb = top.lerp(bottom, ay) * cool * (1.9 + 0.5 * away);
            let toward = dir.dot(sun).clamp(0.0, 1.0);
            rgb += Vec3::new(1.6, 1.0, 0.45) * toward.powf(10.0) * 0.8;
            rgb += Vec3::new(3.4, 2.3, 1.1) * toward.powf(90.0);
            if dir.dot(sun) > 0.9993 {
                rgb += Vec3::new(34.0, 24.0, 12.0);
            }
            let below = (-dir.y * 9.0).clamp(0.0, 1.0);
            pixels.push(rgb.lerp(ground, below).to_array());
        }
    }
    EnvironmentMap::from_rgb_f32(w, h, pixels)
}

/// Height of the ground at `(x, z)`: level round the building, climbing to the west where the
/// slides come down, falling away gently to the east where the sun sets, rolling everywhere.
pub(super) fn ground(x: f32, z: f32) -> f32 {
    let out = (x.abs() - HALF_W - 1.5)
        .max(z.abs() - HALF_L - 1.5)
        .max(0.0);
    let free = (out / 22.0).clamp(0.0, 1.0);
    let free = free * free * (3.0 - 2.0 * free);
    let hill = (-x - 11.0).max(0.0).powf(1.08) * 0.36;
    let fall = (x - 14.0).max(0.0) * -0.07;
    let behind = (-z - 20.0).max(0.0) * -0.05;
    let roll = (noise2(x * 0.021 + 9.0, z * 0.021) - 0.5) * 9.0
        + (noise2(x * 0.07, z * 0.07 + 4.0) - 0.5) * 2.2;
    -0.22 + hill.min(46.0) + (fall + behind + roll) * free
}

/// Builds the surroundings.
pub(super) fn build(gh: &mut Gh<'_, '_>, sun: Vec3) -> BuildResult<()> {
    let panorama = gh
        .ctx
        .assets
        .texture("greenhouse/sky.jpg", TexKind::Color)?;
    gh.scene.set_environment(Some(
        EnvironmentConfig::new(sky(&panorama, sun))
            .with_intensity(0.35 / ENGINE_FILL)
            .with_background_intensity(1.0),
    ));
    gh.scene.environment_intensity = ENGINE_FILL;

    // The ground, as a grid that is finer near the building.
    let grass = gh
        .material("grass", 5.0)?
        .with_color_hex(0xb9b078)
        .with_roughness(1.0);
    let mut land = Builder::new();
    let cells = 56;
    // Grid lines crowd towards the middle: a cubic spacing.
    let line = |i: i32| {
        let t = i as f32 / cells as f32 * 2.0 - 1.0;
        (t * 0.25 + t * t * t * 0.75) * REACH
    };
    let at = |x: f32, z: f32| Vec3::new(x, ground(x, z), z);
    for i in 0..cells {
        for j in 0..cells {
            let (x0, x1, z0, z1) = (line(i), line(i + 1), line(j), line(j + 1));
            let corners = [at(x0, z0), at(x0, z1), at(x1, z1), at(x1, z0)];
            let normal = (corners[1] - corners[0])
                .cross(corners[3] - corners[0])
                .normalize_or(Vec3::Y);
            land.quad(corners, corners.map(|p| Vec2::new(p.x, p.z)), normal);
        }
    }
    gh.add_probe_lit("hillside", land.finish(), grass, false);

    // Trees: single cut-outs turned to face the greenhouse, a few close enough to fill a
    // pane, most further up the hill and along the skyline.
    let species = [
        ("tree_oak.png", 1.08, 15.0),
        ("tree_beech.png", 0.98, 18.0),
        ("tree_birch.png", 0.61, 12.0),
    ];
    let mut stands = [Builder::new(), Builder::new(), Builder::new()];
    let mut rng = Rng::new(3301);
    let mut placed = 0;
    while placed < 120 {
        let angle = rng.range(0.0, TAU);
        let distance = 15.0 + rng.f().powf(1.6) * 125.0;
        let (x, z) = (angle.cos() * distance, angle.sin() * distance * 1.1);
        let clear_of_house = (x.abs() - HALF_W).max(z.abs() - HALF_L);
        // Keep the lanes the two slides run in open, and thin the trees towards the sun.
        let coral_lane = x < -HALF_W && (z - 7.0).abs() < 5.0;
        let teal_lane = z < -HALF_L && x.abs() < 6.0;
        let sunward = x > HALF_W && (distance < 40.0 || rng.chance(0.6));
        if clear_of_house < 7.0 || coral_lane || teal_lane || sunward {
            continue;
        }
        if noise2(x * 0.03 + 50.0, z * 0.03) < 0.36 {
            continue;
        }
        let kind = rng.index(3);
        let (_, aspect, tall) = species[kind];
        let height = tall * rng.range(0.7, 1.25);
        let half = height * aspect * 0.5;
        let foot = Vec3::new(x, ground(x, z) - 0.35, z);
        let facing = Vec3::new(-x, 0.0, -z).normalize();
        let side = Vec3::Y.cross(facing) * if rng.chance(0.5) { half } else { -half };
        // Lit as a round crown would be: from above and from the sun's side.
        let normal = (facing * 0.35 + Vec3::Y * 0.5 + sun * 0.6).normalize();
        stands[kind].quad(
            [
                foot - side,
                foot + side,
                foot + side + Vec3::Y * height,
                foot - side + Vec3::Y * height,
            ],
            [
                Vec2::new(0.0, 1.0),
                Vec2::new(1.0, 1.0),
                Vec2::new(1.0, 0.0),
                Vec2::new(0.0, 0.0),
            ],
            normal,
        );
        placed += 1;
    }
    for (stand, (file, _, _)) in stands.into_iter().zip(species) {
        let map = gh.ctx.texture(&mut gh.scene, file, TexKind::Color)?;
        let foliage = StandardMaterial::from_hex(0xd8d2b0)
            .with_albedo_map(map)
            .with_emissive_map(map)
            .with_emissive(0.16)
            .with_roughness(1.0)
            .with_alpha_cutoff(0.4)
            .with_alpha_to_coverage(true)
            .with_translucency(0.4, super::flora::LEAF_GLOW)
            .with_double_sided(true);
        gh.add_probe_lit("trees", stand.finish(), foliage, false);
    }
    Ok(())
}
