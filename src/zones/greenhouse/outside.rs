//! What is seen through the glass: a golden-hour sky, the meadow the greenhouse stands in and
//! a hazy ring of trees.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::Gh;
use super::geo::{Builder, noise2};

/// The sky as an equirectangular map: pale blue overhead, cream at the horizon, a wide warm
/// glow around the sun.
fn sky(sun: Vec3) -> EnvironmentMap {
    let (w, h) = (1024_u32, 512_u32);
    let fbm = |x: f32, y: f32| {
        noise2(x, y) * 0.5
            + noise2(x * 2.1 + 3.0, y * 2.1) * 0.25
            + noise2(x * 4.3, y * 4.3 + 7.0) * 0.15
            + noise2(x * 9.1 + 1.0, y * 9.1) * 0.1
    };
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
            let toward = dir.dot(sun).clamp(-1.0, 1.0).max(0.0);
            let mut rgb = if dir.y >= 0.0 {
                let horizon = (1.0 - dir.y).powf(3.0);
                let zenith = Vec3::new(0.2, 0.4, 0.86);
                let low = Vec3::new(1.3, 1.0, 0.7) * (0.75 + 0.5 * toward * toward);
                let mut sky = zenith.lerp(low, horizon);
                // Streaks of high cloud, lit from the sun's side.
                let plane = Vec2::new(dir.x, dir.z) / (dir.y + 0.16);
                let density = fbm(plane.x * 0.55 + 20.0, plane.y * 1.3 + 4.0);
                let cover =
                    ((density - 0.5) / 0.16).clamp(0.0, 1.0) * (dir.y * 6.0).clamp(0.0, 1.0);
                let lit = Vec3::new(1.75, 1.42, 1.08).lerp(Vec3::new(2.3, 1.6, 0.95), toward);
                let shade = Vec3::new(0.62, 0.6, 0.72);
                let relief = fbm(plane.x * 1.4 + sun.x * 0.4, plane.y * 2.6 + 9.0);
                sky = sky.lerp(
                    shade.lerp(lit, (relief * 1.5 - 0.2).clamp(0.0, 1.0)),
                    cover * 0.85,
                );
                sky
            } else {
                Vec3::new(0.34, 0.3, 0.17).lerp(Vec3::new(0.1, 0.1, 0.06), (-dir.y).powf(0.5))
            };
            rgb += Vec3::new(1.5, 0.95, 0.45) * toward.powf(6.0) * 0.9;
            rgb += Vec3::new(3.2, 2.2, 1.1) * toward.powf(60.0);
            if dir.dot(sun) > 0.9992 {
                rgb += Vec3::new(30.0, 22.0, 12.0);
            }
            pixels.push(rgb.to_array());
        }
    }
    EnvironmentMap::from_rgb_f32(w, h, pixels)
}

/// Builds the surroundings.
pub(super) fn build(gh: &mut Gh<'_, '_>, sun: Vec3) -> BuildResult<()> {
    gh.scene.set_environment(Some(
        EnvironmentConfig::new(sky(sun))
            .with_intensity(0.3)
            .with_background_intensity(1.0),
    ));

    // The meadow. It is lit by the sun and glows a little, standing in for the sky light the
    // irradiance volume does not reach out here.
    let grass = gh
        .material("grass", 3.0)?
        .with_color_hex(0xc9c08a)
        .with_roughness(1.0);
    let mut ground = Builder::new();
    let half = 90.0;
    let corners = [
        Vec3::new(-half, -0.22, -half),
        Vec3::new(half, -0.22, -half),
        Vec3::new(half, -0.22, half),
        Vec3::new(-half, -0.22, half),
    ];
    ground.quad(corners, corners.map(|p| Vec2::new(p.x, p.z)), Vec3::Y);
    gh.add_probe_lit("meadow", ground.finish(), grass, false);

    // The tree line: a ring of cut-out foliage, self-lit as if backlit through haze.
    let trees = gh.ctx.texture(&mut gh.scene, "trees.png", TexKind::Color)?;
    let foliage = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(trees)
        .with_emissive_map(trees)
        .with_emissive(0.55)
        .with_roughness(1.0)
        .with_alpha_cutoff(0.5)
        .with_double_sided(true);
    let mut ring = Builder::new();
    for (radius, height, repeats, turn) in [(52.0, 17.0, 5.0, 0.0), (74.0, 30.0, 4.0, 1.3)] {
        let segments = 48;
        for i in 0..segments {
            let (a0, a1) = (
                i as f32 / segments as f32 * TAU + turn,
                (i + 1) as f32 / segments as f32 * TAU + turn,
            );
            let p = |a: f32, y: f32| Vec3::new(a.cos() * radius, y, a.sin() * radius);
            let u = |i: i32| i as f32 / segments as f32 * repeats;
            ring.quad(
                [p(a0, -1.0), p(a1, -1.0), p(a1, height), p(a0, height)],
                [
                    Vec2::new(u(i), 1.0),
                    Vec2::new(u(i + 1), 1.0),
                    Vec2::new(u(i + 1), 0.0),
                    Vec2::new(u(i), 0.0),
                ],
                -p((a0 + a1) * 0.5, 0.0).normalize(),
            );
        }
    }
    gh.add_probe_lit("tree-line", ring.finish(), foliage, false);
    Ok(())
}
