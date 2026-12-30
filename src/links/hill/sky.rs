//! The golden-hour sky every ride shares: a painted cloud panorama on a dome with the sun's
//! disc burning in it, the sunlight, sky light and image-based light that match it, the distance
//! fog, and the mist lying in the valley.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{hash2, tint};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// The light of one time of day.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in super::super) struct Hour {
    /// Unit direction towards the sun.
    pub sun_dir: Vec3,
    /// Sunlight colour, sRGB.
    pub sun_color: u32,
    /// Sunlight strength.
    pub sun_intensity: f32,
    /// Linear multiplier on the sky panorama.
    pub sky_gain: [f32; 3],
    /// Colour of the air far away and opposite the sun, sRGB: the distance fog, and the sky
    /// below the horizon. Towards the sun the haze of [`super::outdoor_look`] glows over it.
    pub haze: u32,
    /// Distance fog range in metres.
    pub fog: (f32, f32),
    /// Sky light from above and bounce light from below, sRGB, with its strength.
    pub hemisphere: (u32, u32, f32),
    /// Strength of the image-based light.
    pub environment: f32,
    /// Multiplier on the colour of grass and ground plants.
    pub ground: f32,
}

/// Elevation of the sun in radians. `assets/links/tools/hill_sky.py` paints the panorama's
/// glow for the same angle.
const SUN_ELEVATION: f32 = 0.2;

/// Elevation in radians at which the panorama's horizon row is drawn: a little below level,
/// because the rides look out over the far ridges from above.
const HORIZON: f32 = -0.05;

/// The direction towards a sun `elevation` radians up, down the valley and a little west of
/// it: riders slide towards it.
const fn sun(elevation: f32) -> Vec3 {
    let (x, z) = (-0.66, 0.751);
    let (sin, cos) = (elevation, 1.0 - elevation * elevation * 0.5);
    Vec3::new(x * cos, sin, z * cos)
}

/// Golden hour, the sun a hand above the far ridge. Every ride shares it, so the hill is one
/// place at one moment: the slides and the tram's windows show the same sky and shadows.
pub(in super::super) const GOLDEN: Hour = Hour {
    sun_dir: sun(SUN_ELEVATION),
    sun_color: 0xffae6c,
    sun_intensity: 6.4,
    sky_gain: [1.3, 1.3, 1.3],
    haze: 0x8696b2,
    fog: (48.0, 1120.0),
    hemisphere: (0x7f9be0, 0x6c5a3c, 0.5),
    environment: 0.45,
    ground: 1.0,
};

const DOME_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let dir = normalize(in.world_pos - scene.camera_pos.xyz);
    let sun = model.custom[0].xyz;
    let horizon = model.custom[0].w;
    let azimuth = atan2(dir.z, dir.x) - model.custom[1].w;
    let u = fract(azimuth / 6.2831853 + 0.5);
    let elevation = asin(clamp(dir.y, -1.0, 1.0));
    let t = clamp((elevation - horizon) / (1.5707963 - horizon), 0.0, 1.0);
    let v = clamp(1.0 - t, 0.004, 0.996);
    var color = textureSampleLevel(tex0, tex_sampler, vec2<f32>(u, v), 0.0).rgb * model.custom[1].rgb;
    // Below the horizon the air thickens into the haze that lies in the valley.
    let sink = smoothstep(horizon, horizon - 0.3, elevation);
    color = mix(color, model.custom[2].rgb, sink * 0.8);
    // The sun's disc and the glare round it, far brighter than the panorama can hold.
    let toward = max(dot(dir, sun), 0.0);
    let warm = model.custom[3].rgb;
    let disc = smoothstep(0.99993, 0.99998, toward);
    color += warm * (disc * 120.0 + pow(toward, 3000.0) * 6.0 + pow(toward, 200.0) * 0.6);
    return vec4<f32>(color, 1.0);
}
"#;

const FOG_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let drift = vec2<f32>(scene.time.x * 0.0035, scene.time.x * 0.0011);
    let uv = in.world_pos.xz * model.custom[0].x + model.custom[0].yz + drift;
    let n = textureSample(tex0, tex_sampler, uv).r * 0.62
        + textureSample(tex0, tex_sampler, uv * 2.9 + vec2<f32>(0.37, 0.11)).r * 0.38;
    let e = in.uv;
    let fade = smoothstep(0.0, 0.3, e.x) * smoothstep(1.0, 0.7, e.x)
        * smoothstep(0.0, 0.3, e.y) * smoothstep(1.0, 0.7, e.y);
    let to_point = in.world_pos - scene.camera_pos.xyz;
    let dist = length(to_point);
    let graze = smoothstep(0.012, 0.11, abs(to_point.y) / max(dist, 0.001));
    let near = smoothstep(10.0, 45.0, dist);
    let alpha = clamp(smoothstep(0.2, 0.75, n) * fade * graze * near * model.custom[1].a, 0.0, 1.0);
    return vec4<f32>(model.custom[1].rgb, alpha);
}
"#;

/// Linear colour of the panorama `texture` in the direction `dir` for the dome drawn by `hour`.
fn sample_sky(texture: &Texture2D, hour: &Hour, dir: Vec3) -> [f32; 3] {
    let sun_azimuth = hour.sun_dir.z.atan2(hour.sun_dir.x);
    let u = ((dir.z.atan2(dir.x) - sun_azimuth) / TAU + 0.5).rem_euclid(1.0);
    let elevation = dir.y.clamp(-1.0, 1.0).asin();
    let t = ((elevation - HORIZON) / (FRAC_PI_2 - HORIZON)).clamp(0.0, 1.0);
    let (w, h) = (texture.width() as usize, texture.height() as usize);
    let x = ((u * w as f32) as usize).min(w - 1);
    let y = (((1.0 - t) * h as f32) as usize).min(h - 1);
    let px = &texture.rgba()[(y * w + x) * 4..(y * w + x) * 4 + 3];
    let lin = |v: u8, gain: f32| (f32::from(v) / 255.0).powf(2.2) * gain;
    [
        lin(px[0], hour.sky_gain[0]),
        lin(px[1], hour.sky_gain[1]),
        lin(px[2], hour.sky_gain[2]),
    ]
}

/// The image-based light that matches the dome: the panorama above, lit ground below.
fn environment(texture: &Texture2D, hour: &Hour) -> EnvironmentMap {
    const W: u32 = 256;
    const H: u32 = 128;
    let ground = tint(0x54482e, 0.55);
    let haze = tint(hour.haze, 1.0);
    let warm = tint(hour.sun_color, 1.0);
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for y in 0..H {
        let polar = (y as f32 + 0.5) / H as f32 * PI;
        for x in 0..W {
            let azimuth = ((x as f32 + 0.5) / W as f32 - 0.5) * TAU;
            let dir = Vec3::new(
                polar.sin() * azimuth.cos(),
                polar.cos(),
                polar.sin() * azimuth.sin(),
            );
            let mut c = sample_sky(texture, hour, dir);
            let toward = dir.dot(hour.sun_dir).max(0.0);
            let glare = toward.powf(300.0) * 14.0 + toward.powf(24.0) * 0.5;
            let sink = ((HORIZON - dir.y) / 0.3).clamp(0.0, 1.0) * 0.8;
            let below = (-dir.y * 6.0).clamp(0.0, 1.0);
            for i in 0..3 {
                c[i] += (haze[i] - c[i]) * sink;
                c[i] += warm[i] * glare;
                c[i] += (ground[i] - c[i]) * below;
            }
            pixels.push(c);
        }
    }
    EnvironmentMap::from_rgb_f32(W, H, pixels)
}

/// A tiling grey cloud-noise texture.
fn fog_noise() -> Texture2D {
    const SIZE: i32 = 256;
    let lattice = |x: f32, y: f32, cells: i32, seed: u32| {
        let (fx, fy) = (x * cells as f32, y * cells as f32);
        let (ix, iy) = (fx.floor() as i32, fy.floor() as i32);
        let (tx, ty) = (fx - fx.floor(), fy - fy.floor());
        let (sx, sy) = (tx * tx * (3.0 - 2.0 * tx), ty * ty * (3.0 - 2.0 * ty));
        let at = |i: i32, j: i32| hash2(i.rem_euclid(cells), j.rem_euclid(cells), seed);
        let (a, b, c, d) = (
            at(ix, iy),
            at(ix + 1, iy),
            at(ix, iy + 1),
            at(ix + 1, iy + 1),
        );
        a + (b - a) * sx + (c - a) * sy + (a - b - c + d) * sx * sy
    };
    let mut rgba = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    for y in 0..SIZE {
        for x in 0..SIZE {
            let (u, v) = (x as f32 / SIZE as f32, y as f32 / SIZE as f32);
            let n = lattice(u, v, 4, 5) * 0.5
                + lattice(u, v, 9, 6) * 0.27
                + lattice(u, v, 19, 7) * 0.15
                + lattice(u, v, 41, 8) * 0.08;
            let g = (n * 255.0) as u8;
            rgba.extend_from_slice(&[g, g, g, 255]);
        }
    }
    Texture2D::from_linear_rgba8(SIZE as u32, SIZE as u32, rgba)
        .with_wrap(TextureWrap::Repeat)
        .with_filter(TextureFilter::Linear)
}

/// Lights `scene` for `hour`, without anything to be seen of the sky. Returns its picture.
pub(in super::super) fn add_light(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
) -> BuildResult<Texture2D> {
    let panorama = ctx.assets.texture("links/hill_sky.jpg", TexKind::Color)?;
    let read = ctx.assets.pixels("links/hill_sky.jpg", TexKind::Color)?;
    scene.set_environment(Some(
        EnvironmentConfig::new(environment(&read, hour))
            .with_intensity(1.0)
            .with_skybox(false),
    ));
    scene.environment_intensity = hour.environment;
    scene.set_studio_fill_intensity(0.0);
    scene.directional_light = DirectionalLight::new(hour.sun_dir, hour.sun_intensity)
        .with_color_hex(hour.sun_color)
        .with_csm(4, 220.0)
        .with_shadow_bias(0.0025);
    scene.hemisphere_light = Some(HemisphereLight::new(
        hour.hemisphere.0,
        hour.hemisphere.1,
        hour.hemisphere.2,
    ));
    scene.fog = Some(Fog::new(hour.haze, hour.fog.0, hour.fog.1));
    Ok(panorama)
}

/// Lights `scene` for `hour` and adds the sky dome and the valley fog.
pub(super) fn add_sky(scene: &mut Scene, ctx: &mut BuildCtx<'_>, hour: &Hour) -> BuildResult<()> {
    let panorama = add_light(scene, ctx, hour)?;
    let sky = register(scene, &panorama);
    let haze = tint(hour.haze, 1.0);
    let warm = tint(hour.sun_color, 1.0);
    let dome = ShaderMaterial::from_fragment(DOME_WGSL)
        .with_uniform(0, [hour.sun_dir.x, hour.sun_dir.y, hour.sun_dir.z, HORIZON])
        .with_uniform(
            1,
            [
                hour.sky_gain[0],
                hour.sky_gain[1],
                hour.sky_gain[2],
                hour.sun_dir.z.atan2(hour.sun_dir.x),
            ],
        )
        .with_uniform(2, [haze[0], haze[1], haze[2], 1.0])
        .with_uniform(3, [warm[0], warm[1], warm[2], 1.0])
        .with_texture(0, sky)
        // Leaving depth untouched keeps the far sky out of the ambient-occlusion pass, whose
        // depth precision runs out long before the dome.
        .with_depth_write(false)
        .with_double_sided(true);
    scene.add(
        Mesh::new(SphereGeometry::new(640.0, 32), StandardMaterial::default())
            .with_shader(dome)
            .with_name("sky-dome")
            .with_xyz(0.0, 30.0, 150.0)
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false)
            .with_frustum_culled(false),
    );

    // Fog pooling on the valley floor and curling softly along the lower wooded ridge.
    let noise = scene.add_texture(fog_noise());
    for (i, (y, z, depth, scale, strength)) in [
        (6.2_f32, 236.0_f32, 92.0_f32, 0.0041_f32, 0.68_f32),
        (8.8, 246.0, 82.0, 0.0063, 0.56),
        (12.2, 256.0, 72.0, 0.0052, 0.46),
        (16.5, 266.0, 86.0, 0.0068, 0.38),
        (21.5, 272.0, 110.0, 0.0046, 0.30),
        (27.5, 286.0, 125.0, 0.0038, 0.24),
    ]
    .into_iter()
    .enumerate()
    {
        let bank = ShaderMaterial::from_fragment(FOG_WGSL)
            .with_uniform(0, [scale, i as f32 * 0.31, i as f32 * 0.17, 0.0])
            .with_uniform(
                1,
                // Mist takes the low golden sun: warm amber-peach lifted over cool valley air.
                [
                    haze[0] * 0.48 + warm[0] * 0.72,
                    haze[1] * 0.50 + warm[1] * 0.65,
                    haze[2] * 0.52 + warm[2] * 0.55,
                    strength * 0.30,
                ],
            )
            .with_texture(0, noise)
            .transparent()
            .with_double_sided(true);
        scene.add(
            Mesh::new(
                Geometry::custom(crate::assets::uv::plane_m(1.0, 1.0)),
                StandardMaterial::default(),
            )
            .with_shader(bank)
            .with_name("valley-fog")
            .with_xyz(0.0, y, z)
            .with_scale(Vec3::new(560.0, 1.0, depth))
            .with_cast_shadow(false)
            .with_receive_shadow(false)
            .with_pickable(false),
        );
    }
    Ok(())
}
