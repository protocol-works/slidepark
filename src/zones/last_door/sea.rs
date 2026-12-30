//! The sea round the last door, and the sky over it: pale dawn, or the night the diamond shows.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::DOOR;
use super::state::smooth;
use crate::zone::{BuildCtx, BuildResult};

/// How far away the sky is.
pub(crate) const SKY: f32 = 330.0;
/// Where the sun has just come up.
pub(crate) const SUN: Vec3 = Vec3::new(0.42, 0.085, -0.9);
/// Where the evening star stands, as seen from the door: over it, a little to the left.
pub(super) const STAR: Vec3 = Vec3::new(-0.13, 0.36, -0.92);

/// What the air is like far away at night, in linear light.
const NIGHT_AIR: Vec3 = Vec3::new(0.115, 0.048, 0.120);

/// The light of a morning.
pub(crate) struct Day {
    /// The colour of the sun, and how strong it is.
    pub sun: (u32, f32),
    /// What comes from over the water and from under it, and how much.
    pub round: (u32, u32, f32),
    /// The air far away, in linear light, and from how far to how far it takes everything.
    pub air: Vec3,
    pub fog: (f32, f32),
}

/// The light there is before anybody looks through the diamond.
pub(crate) const DAY: Day = Day {
    sun: (0xff_d2_a4, 2.1),
    round: (0xbf_cd_de, 0xa8_92_7e, 0.62),
    air: Vec3::new(0.66, 0.55, 0.47),
    fog: (40.0, 320.0),
};
/// The least light on the sand: water without any is drawn as another kind of water.
pub(crate) const LEAST: f32 = 1e-4;
/// How much of the light round it all there is, of [`around`].
pub(super) const ROUND: (f32, f32) = (0.5, 0.42);

/// What there is more of between the two: it is a rose daybreak.
const ROSE: Vec3 = Vec3::new(1.38, 0.98, 1.06);

/// The sky at dawn, along `way`.
pub(crate) const DAWN_WGSL: &str = r"
fn hash(p: vec2<f32>) -> f32 {
    let q = fract(vec3<f32>(p.xyx) * vec3<f32>(0.1031, 0.1030, 0.0973));
    let r = q + dot(q, q.yzx + 33.33);
    return fract((r.x + r.y) * r.z);
}
fn noise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = mix(hash(i), hash(i + vec2<f32>(1.0, 0.0)), u.x);
    let b = mix(hash(i + vec2<f32>(0.0, 1.0)), hash(i + vec2<f32>(1.0, 1.0)), u.x);
    return mix(a, b, u.y);
}
fn cloud(p: vec2<f32>) -> f32 {
    return noise(p) * 0.5 + noise(p * 2.1 + 7.3) * 0.27 + noise(p * 4.3 + 1.7) * 0.15 + noise(p * 8.9) * 0.08;
}
fn sky_at_dawn(way: vec3<f32>, sun: vec3<f32>, time: f32) -> vec3<f32> {
    let up = max(way.y, 0.0);
    let to_sun = max(dot(way, sun), 0.0);
    // Dawn: bone near the water, washed blue overhead, and warm where the sun is.
    var dawn = mix(vec3<f32>(0.66, 0.55, 0.47), vec3<f32>(0.30, 0.40, 0.50), smoothstep(0.0, 0.5, up));
    dawn = mix(dawn, vec3<f32>(0.17, 0.26, 0.38), smoothstep(0.4, 1.0, up));
    dawn += vec3<f32>(0.75, 0.38, 0.17) * pow(to_sun, 18.0) * 0.5;
    dawn += vec3<f32>(1.0, 0.62, 0.34) * pow(to_sun, 260.0) * 1.1;
    let streak = cloud(vec2<f32>(way.x, way.z) / (up + 0.09) * vec2<f32>(0.35, 1.3) + time * 0.004);
    let veil = smoothstep(0.5, 0.78, streak) * smoothstep(0.015, 0.12, up) * (1.0 - smoothstep(0.3, 0.9, up));
    dawn = mix(dawn, dawn * 0.9 + vec3<f32>(0.24, 0.13, 0.10) * (0.35 + pow(to_sun, 5.0)), veil * 0.6);
    // High wispy cirrus catching the rose-gold dawn sun.
    let cirrus = cloud(vec2<f32>(way.x, way.z) / (up + 0.16) * vec2<f32>(0.9, 0.28) - vec2<f32>(time * 0.002, 1.7));
    let wisp = smoothstep(0.56, 0.84, cirrus) * smoothstep(0.06, 0.22, up) * (1.0 - smoothstep(0.45, 0.92, up));
    dawn += vec3<f32>(0.28, 0.17, 0.13) * (0.28 + 0.72 * pow(to_sun, 3.5)) * wisp * 0.34;
    // The haze takes the edge off the sun.
    dawn += vec3<f32>(1.0, 0.70, 0.42) * pow(to_sun, 1400.0) * 1.7;
    let disc = smoothstep(0.99955, 0.99993, dot(way, sun));
    dawn = mix(dawn, vec3<f32>(5.2, 3.9, 2.5), disc * disc);
    return dawn;
}
";

const SKY_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let night = model.custom[0].x;
    let star = model.custom[0].y;
    let time = model.custom[0].z;
    let sun = normalize(model.custom[1].xyz);
    let at = normalize(model.custom[2].xyz);
    let way = normalize(in.world_pos - model.custom[3].xyz);
    let up = max(way.y, 0.0);
    let dawn = sky_at_dawn(way, sun, time);
    // The night of the diamond.
    var dark = mix(vec3<f32>(0.045, 0.020, 0.075), vec3<f32>(0.006, 0.006, 0.022), smoothstep(0.0, 0.55, up));
    dark += vec3<f32>(0.070, 0.028, 0.045) * exp(-up * 7.0);
    let neb = cloud(vec2<f32>(atan2(way.x, way.z) * 2.0, up * 5.0) + 3.1);
    dark += vec3<f32>(0.05, 0.015, 0.09) * smoothstep(0.45, 0.8, neb);
    // Many small stars and few large ones, and none in the haze.
    let cell = vec2<f32>(atan2(way.x, way.z) * 105.0, asin(way.y) * 105.0);
    let pick = hash(floor(cell));
    let size = pow(hash(floor(cell) + 17.0), 6.0);
    let off = length(fract(cell) - 0.5);
    dark += mix(vec3<f32>(0.75, 0.85, 1.0), vec3<f32>(1.0, 0.86, 0.7), hash(floor(cell) + 5.0))
        * step(0.975, pick) * smoothstep(0.10 + 0.16 * size, 0.0, off) * (0.10 + 1.3 * size) * smoothstep(0.06, 0.4, up)
        // They are the first to go.
        * smoothstep(0.5, 0.92, night);
    // As the eye sees it, and not as a lamp would: or all of the night would be grey as soon as it begins to go.
    var c = dawn * pow(dark / dawn, vec3<f32>(night));
    c *= mix(vec3<f32>(1.0), vec3<f32>(1.38, 0.98, 1.06), 4.0 * night * (1.0 - night));
    // The evening star.
    let near = max(dot(way, at), 0.0);
    let far = acos(min(near, 1.0));
    // Four long thin rays, as one sees them with tears in one's eyes.
    let side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), at));
    let over = cross(at, side);
    let on = vec2<f32>(dot(way, side), dot(way, over));
    let rays = exp(-abs(on.x) * 1500.0) * exp(-abs(on.y) * 130.0) + exp(-abs(on.y) * 1500.0) * exp(-abs(on.x) * 190.0);
    c += vec3<f32>(0.80, 0.91, 1.0) * star * step(0.0, near) * (smoothstep(0.0062, 0.0022, far) * 18.0
        + 0.00006 / (far * far + 0.0001) * 0.9 + rays * 3.2);
    return vec4<f32>(c, 1.0);
}
";

/// How bright the sand is by day, and its colour when it is so bright.
const BRIGHT: f32 = 0.34;
fn sand_in(light: f32) -> [f32; 3] {
    [light, light * 0.86, light * 0.68]
}

/// The sand under the water, as it is by day.
pub(super) fn sand(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<StandardMaterial> {
    let mut sand = (ctx.assets.material(scene, "links", "beach_sand", 1.4)?)
        .with_normal_scale(0.4)
        .with_rim(0.0);
    sand.hex_tiling = true;
    sand.color = sand_in(BRIGHT);
    Ok(sand)
}

/// How far the sand reaches to every side of the door.
pub(super) const WIDE: f32 = 350.0;

/// What is under the player's feet and over their head.
#[derive(Clone, Copy, Debug)]
pub(super) struct Sea {
    dome: NodeId,
    sand: NodeId,
    water: NodeId,
}

/// What is `dawn` by day and `dark` at night, when it is so far `night`: as the eye sees it, like the sky.
fn between(dawn: f32, dark: f32, night: f32) -> f32 {
    dawn * (dark / dawn).powf(night)
}

/// How far one sees into the water, in metres, while one is carried over it, and once one stands in it. Low over the water
/// the ripples of the sand would go past so fast that they flicker: there is none to be seen until one has come to rest.
const CLEAR: (f32, f32) = (0.03, 0.8);
/// In how many seconds it clears then.
const CLEARS: f32 = 3.5;

/// How far one sees into it when it has cleared by so much, `0.0..=1.0`.
pub(crate) fn clarity(cleared: f32) -> f32 {
    CLEAR.0 * (CLEAR.1 / CLEAR.0).powf(cleared.clamp(0.0, 1.0))
}

/// The water, but for what the sun does with its waves on the sand: see [`Sea::sparkle`].
pub(crate) fn surface() -> WaterSurface {
    WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(0.8, 0.6), 3.4, 0.035).with_strength(0.24),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.5, 0.9), 1.3, 0.03).with_strength(0.15),
        )
        // Any more, and what has straight edges is mirrored with teeth.
        .with_distortion(0.05)
        .with_colors_hex(0xe2_e4_dc, 0x7c_8a_8b)
        .with_clarity(CLEAR.1)
        .with_shore_softness(0.03)
        .with_reflectivity(0.2)
        .with_roughness(0.02)
        .with_planar_reflection(true)
        .with_resolution_scale(0.85)
        .with_shoreline_foam(0.0)
        // So calm that it is averaged like solid ground: or the door in it and the horizon flicker.
        .with_taa_reactivity(0.0)
}

impl Sea {
    /// Lays the sea, up to `level`, on a floor of `sand` at `floor`, under its sky.
    pub fn new(scene: &mut Scene, sand: StandardMaterial, floor: f32) -> Self {
        let sky =
            ShaderMaterial::from_fragment(format!("{DAWN_WGSL}{SKY_WGSL}")).with_double_sided(true);
        let dome = scene.add(
            Mesh::from_shader(SphereGeometry::new(SKY, 64), sky)
                .with_name("dawn")
                .with_cast_shadow(false),
        );
        let sand = scene.add(
            Mesh::new(
                Geometry::custom(crate::assets::uv::plane_m(2.0 * WIDE, 2.0 * WIDE)),
                sand,
            )
            .with_name("sand")
            .with_position(Vec3::Y * floor),
        );
        let water = scene.add_water(
            Water::new(700.0, 700.0)
                .with_name("sea")
                .with_transform(Transform::from_translation(DOOR))
                .with_surface(surface()),
        );
        scene.directional_light = DirectionalLight::new(SUN.normalize(), 0.0)
            .with_color_hex(DAY.sun.0)
            .with_cast_shadow(true)
            .with_csm(2, 40.0)
            .with_shadow_bias(0.002);
        scene.hemisphere_light = Some(HemisphereLight::new(DAY.round.0, DAY.round.1, 0.0));
        scene.fog = Some(Fog::new(0xff_ff_ff, DAY.fog.0, DAY.fog.1));
        let sea = Self { dome, sand, water };
        sea.light(scene, 0.0, 0.0, 0.0, Vec2::ZERO);
        sea
    }

    /// Lets the water clear and draws the net of light on the sand, once somebody has stood here for `since` seconds. Both
    /// come slowly: on the ride from which one glides in here there is neither.
    pub fn sparkle(&self, scene: &mut Scene, since: f32) {
        if let Some(water) = scene.water_mut(self.water) {
            water.surface.clarity = clarity(smooth(since / CLEARS));
            water.surface.caustics = LEAST + 0.06 * smooth(since / 3.0);
        }
    }

    /// Lights it: how much of it is `night`, and how bright the `star` is, once the sand has gone by for `gone` metres.
    pub fn light(&self, scene: &mut Scene, night: f32, star: f32, time: f32, gone: Vec2) {
        if let Some(sky) = scene.shader_mut(self.dome) {
            sky.uniforms[0] = [night, star, time, 0.0];
            sky.uniforms[1] = SUN.extend(0.0).to_array();
            sky.uniforms[2] = STAR.extend(0.0).to_array();
            sky.uniforms[3] = [0.0; 4];
        }
        let (dawn, dark) = (DAY.air, NIGHT_AIR);
        if let Some(fog) = &mut scene.fog {
            let rose = Vec3::ONE.lerp(ROSE, 4.0 * night * (1.0 - night)).to_array();
            fog.color = std::array::from_fn(|c| between(dawn[c], dark[c], night) * rose[c]);
            (fog.near, fog.far) = (
                between(DAY.fog.0, 8.0, night),
                between(DAY.fog.1, 82.0, night),
            );
        }
        if let Some(sand) = scene.material_mut(self.sand) {
            // At night there is no telling how deep it is.
            sand.color = sand_in(between(BRIGHT, 0.027, night));
            // It repeats nowhere, so there is no going back to where it began.
            sand.uv_offset = [-gone.x * sand.uv_scale[0], -gone.y * sand.uv_scale[1]];
        }
        scene.directional_light.intensity = DAY.sun.1 * (1.0 - night).powf(1.4);
        if let Some(sky) = &mut scene.hemisphere_light {
            sky.intensity = between(DAY.round.2, 0.12, night);
        }
        scene.environment_intensity = ROUND.1;
    }
}

/// What shines on things from all round: the sky over the sea, and behind whoever looks at the door some tall soft
/// lights with dark between them, without which gold has nothing to be golden with.
pub(super) fn around() -> EnvironmentMap {
    let (wide, high) = (256, 128);
    let sun = SUN.with_y(0.12).normalize();
    let sky = EnvironmentMap::sunset_sky(wide, high, sun);
    let texels = (0..high).flat_map(|y| (0..wide).map(move |x| (x, y)));
    let texels = texels.zip(sky.pixels()).map(|((x, y), texel)| {
        let turn = ((x as f32 + 0.5) / wide as f32 - 0.5) * TAU;
        let (out, up) = ((y as f32 + 0.5) / high as f32 * PI).sin_cos();
        let way = Vec3::new(out * turn.cos(), up, out * turn.sin());
        let round = way.x.atan2(way.z);
        // Only on the side that is behind them.
        let there =
            smooth(way.z * 2.2) * smooth((way.y + 0.25) * 3.0) * smooth((0.92 - way.y) * 3.0);
        let strip = (round * 7.0 + 0.6).cos().max(0.0).powi(8);
        std::array::from_fn(|c| {
            texel[c] * (1.0 - 0.55 * there) + [9.5, 7.0, 4.4][c] * strip * there
        })
    });
    EnvironmentMap::from_rgb_f32(wide, high, texels.collect())
}
