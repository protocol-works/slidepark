//! The evening over the last ride, gold below and rose and violet above, and how it loses its colours until
//! it is the pale dawn over the sea of the last door.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::calm::BRIGHTEST;
use super::rose::HUES;
use crate::assets::{TexKind, register};
use crate::interact::spec::Pose3;
use crate::links::hill::{GOLDEN, Hour, add_light};
use crate::links::meshkit::{fbm, smooth, tint};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::{DAWN_WGSL, DAY, SUN, dawn_there};

/// The evening of the first lap, with the sun down the valley, where the rose is.
pub fn evening() -> Hour {
    Hour {
        sun_dir: Vec3::new(0.0, 0.22, 0.975).normalize(),
        haze: 0xb7a397,
        fog: (140.0, 1700.0),
        environment: 0.62,
        ..GOLDEN
    }
}

/// How far away the sky is drawn, and how high its picture has the horizon, in radians.
const AWAY: f32 = 870.0;
const HORIZON: f32 = -0.05;

/// What of the sky is to be seen along `dir` at the moment, for the sky itself and for all that mirrors it or
/// is lost in it: the painted sky of the rides, but without a disc: the rose is where the sun is. Uniforms: 0 =
/// towards the rose, and how large it looks (the tangent of its half); 1 = gain, and the azimuth of the
/// picture's middle; 3 = light, and seconds; 4 = how pale it is, and how near
/// the last door one is.
const NOW_WGSL: &str = r#"
fn sky_now(dir: vec3<f32>) -> vec3<f32> {
    let sun = model.custom[0].xyz;
    let pale = model.custom[4].x;
    let there = model.custom[4].y;
    // The dawn, whose sun is where the rose is.
    let over = normalize(vec3<f32>(dir.x, max(dir.y, 0.006 - there), dir.z));
    let dawn = dawn_there(over, sun, model.custom[3].w, there);
    // Of the evening there is less left by then than one can see.
    if (pale > 0.95) { return dawn; }
    let u = fract((atan2(dir.z, dir.x) - model.custom[1].w) / 6.2831853 + 0.5);
    // Under the horizon it is as it is just over it: there the water ends.
    let elevation = max(asin(clamp(dir.y, -1.0, 1.0)), 0.015);
    let v = clamp(1.0 - (elevation - HORIZON) / (1.5707963 - HORIZON), 0.004, 0.996);
    // The picture does not close on itself: about its seam it is its own mirror image.
    let own = textureSampleLevel(tex0, tex_sampler, vec2<f32>(u, v), 0.0).rgb;
    let other = textureSampleLevel(tex0, tex_sampler, vec2<f32>(1.0 - u, v), 0.0).rgb;
    let near = 0.5 * smoothstep(0.06, 0.0, min(u, 1.0 - u));
    var color = mix(own, other, near) * model.custom[1].rgb;
    // Low it is gold, and higher up the clouds are rose and what is between them violet.
    let light = dot(color, vec3<f32>(0.3, 0.5, 0.2));
    let dusk = mix(DUSK, FLUSH, smoothstep(0.10, 0.95, light)) * (0.45 + 0.75 * light);
    color = mix(color, dusk, 0.80 * smoothstep(0.08, 0.62, elevation));
    // Where the picture has its own sun there is only the glow of the air.
    let blot = smoothstep(0.075, 0.02, length(vec2<f32>((u - 0.5) * 6.2831853, elevation - 0.21) * vec2<f32>(0.5, 1.0)));
    color = mix(color, vec3<f32>(1.15, 0.72, 0.36) * model.custom[1].rgb, blot * 0.6);
    // Round the rose: a hem of light, and long soft rays that turn with it.
    let ahead = max(dot(dir, sun), 0.02);
    let side = normalize(cross(vec3<f32>(0.0, 1.0, 0.0), sun));
    let up = cross(sun, side);
    let p = vec2<f32>(dot(dir, side), dot(dir, up)) / ahead / model.custom[0].w;
    let r = length(p);
    let outside = max(r - 0.92, 0.0);
    let turn = atan2(p.y, p.x) + model.custom[3].w * 0.0157;
    let rays = 0.72 + 0.28 * sin(turn * 11.0) * sin(turn * 7.0);
    let front = smoothstep(0.02, 0.4, dot(dir, sun)) * (1.0 - model.custom[4].x);
    let hem = exp(-outside * 2.6) * 0.75 + exp(-outside * 0.55) * 0.30 * rays;
    color += (vec3<f32>(1.0, 0.42, 0.36) * exp(-outside * 1.8) * 0.5 + model.custom[3].rgb * hem) * front;
    return mix(color, dawn, smoothstep(0.0, 1.0, pale));
}
"#;
/// Which uniforms that needs. Whoever uses it as well has the others.
const NOW: [usize; 4] = [0, 1, 3, 4];

const SKY_WGSL: &str = r"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    return vec4<f32>(sky_now(normalize(in.world_pos - scene.camera_pos.xyz)), 1.0);
}
";

/// The sky.
pub struct Sky {
    /// What the river mirrors, as the root of its light over [`BRIGHTEST`].
    pub mirrored: TextureId,
    /// What a shader needs that asks for the sky: the painted one, and `sky_now`.
    painted: TextureId,
    now: String,
    dome: NodeId,
    hour: Hour,
    /// Towards the sun of the last door.
    sun: Vec3,
}

/// How much there is in the end of the light round it all that the evening has, which is another one than before the
/// last door; and what comes from above and from below then, so that both together are what there is there.
const ROUND: f32 = 0.10;
const LAST: [[f32; 3]; 2] = [[0.390, 0.442, 0.520], [0.453, 0.312, 0.183]];

/// The air of the dawn just over the water, linear.
pub const BONE: Vec3 = Vec3::new(0.66, 0.55, 0.47);
/// What is between the clouds high up, and the clouds, linear.
const DUSK: Vec3 = Vec3::new(0.21, 0.12, 0.52);
const FLUSH: Vec3 = Vec3::new(1.55, 0.62, 0.92);

/// The colour of the painted sky towards `dir`, linear. The sun in it is towards `+Z`.
fn painted(picture: &Texture2D, gain: [f32; 3], dir: Vec3) -> Vec3 {
    let around = ((dir.z.atan2(dir.x) - PI * 0.5) / TAU + 0.5).rem_euclid(1.0);
    let high = ((dir.y.clamp(-1.0, 1.0).asin() - HORIZON) / (PI * 0.5 - HORIZON)).clamp(0.0, 1.0);
    let (wide, tall) = (picture.width() as usize, picture.height() as usize);
    let texel = |u: f32| {
        let x = ((u * wide as f32) as usize).min(wide - 1);
        let y = (((1.0 - high) * tall as f32) as usize).min(tall - 1);
        let at = (y * wide + x) * 4;
        let part = |k: usize| {
            let raw = picture.rgba().get(at + k).copied().unwrap_or(0);
            (f32::from(raw) / 255.0).powf(2.2) * gain[k]
        };
        Vec3::new(part(0), part(1), part(2))
    };
    let near = 0.5 * smooth(0.06, 0.0, around.min(1.0 - around));
    let own = texel(around).lerp(texel(1.0 - around), near);
    let light = own.dot(Vec3::new(0.3, 0.5, 0.2));
    let dusk = DUSK.lerp(FLUSH, smooth(0.10, 0.95, light)) * (0.45 + 0.75 * light);
    let up = dir.y.clamp(-1.0, 1.0).asin();
    own.lerp(dusk, 0.80 * smooth(0.08, 0.62, up))
}

/// What the river and all that is smooth mirrors. The rose is in it far larger than it is, higher and
/// lower: the river tilts, and what it mirrors tilts twice as much. Once more as a picture, for [`super::calm`].
fn mirrored(picture: &Texture2D, hour: &Hour) -> (EnvironmentMap, Texture2D) {
    const WIDE: u32 = 384;
    const HIGH: u32 = 192;
    let hues = HUES.map(|hex| Vec3::from(tint(hex, 1.0)));
    let ground = Vec3::from(tint(0x5d6f86, 0.7));
    let haze = Vec3::from(tint(hour.haze, 1.0)).lerp(Vec3::from(tint(hour.sun_color, 1.0)), 0.5);
    let mut pixels = Vec::with_capacity((WIDE * HIGH) as usize);
    for y in 0..HIGH {
        let polar = (y as f32 + 0.5) / HIGH as f32 * PI;
        for x in 0..WIDE {
            let azimuth = ((x as f32 + 0.5) / WIDE as f32 - 0.5) * TAU;
            let dir = Vec3::new(
                polar.sin() * azimuth.cos(),
                polar.cos(),
                polar.sin() * azimuth.sin(),
            );
            // Water has the colder half of the evening in it.
            let sky = painted(picture, hour.sky_gain, dir) * Vec3::new(0.92, 0.92, 1.02);
            let base = sky.lerp(
                haze.lerp(ground, smooth(0.1, 0.7, -dir.y)),
                smooth(0.02, -0.12, dir.y),
            );
            // High up it is of many colours, in long swirls, as oil is: that is what the waves show of it.
            let swirl = fbm(azimuth * 2.2 + 2.0 * dir.y, polar * 3.0, 961)
                + 0.5 * fbm(azimuth * 5.0, polar * 7.0 + azimuth, 962);
            let oil = [
                Vec3::new(0.22, 0.70, 0.66),
                Vec3::new(1.05, 0.52, 0.64),
                Vec3::new(1.10, 0.76, 0.36),
                Vec3::new(0.34, 0.42, 0.90),
            ];
            let hue = (swirl * 3.2 + azimuth * 4.0 / TAU).rem_euclid(4.0);
            let (one, two) = (oil[hue as usize % 4], oil[(hue as usize + 1) % 4]);
            let film = one.lerp(two, smooth(0.2, 0.8, hue.fract()));
            let base = base.lerp(film, 0.42 * smooth(0.10, 0.55, dir.y));
            // Radians to the side of the rose and over its middle.
            let aside = (azimuth - PI * 0.5 + PI).rem_euclid(TAU) - PI;
            let over = dir.y.clamp(-1.0, 1.0).asin() - 0.24;
            let r = (aside / 0.52).hypot(over / if over > 0.0 { 0.92 } else { 0.52 });
            let at = (r * (hues.len() - 1) as f32).min(hues.len() as f32 - 1.001);
            let hue = hues[at as usize].lerp(hues[at as usize + 1], at.fract());
            let hue = hue.lerp(Vec3::new(1.0, 0.70, 0.38), 0.32);
            // As glass is: rows of petals with lead between them.
            let row = 0.86 + 0.14 * (r * 10.0 * TAU).cos();
            let light = hue * (1.5 + 3.4 * (1.0 - r).max(0.0).powi(2)) * row;
            pixels.push(base.lerp(light, smooth(1.0, 0.72, r)).to_array());
        }
    }
    let root = |light: f32| ((light / BRIGHTEST).clamp(0.0, 1.0).sqrt() * 255.0).round() as u8;
    let roots: Vec<u8> = (pixels.iter())
        .flat_map(|&[r, g, b]: &[f32; 3]| [root(r), root(g), root(b), 255])
        .collect();
    (
        EnvironmentMap::from_rgb_f32(WIDE, HIGH, pixels),
        Texture2D::from_linear_rgba8(WIDE, HIGH, roots),
    )
}

/// A stuff with the shader `own` in which there is `sky_now`.
fn under(now: &str, own: &str, painted: TextureId) -> ShaderMaterial {
    ShaderMaterial::from_fragment(format!("{now}{own}")).with_texture(0, painted)
}

impl Sky {
    /// Lights `scene`, in which the last door stands at `door`, and puts the sky round it.
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        hour: &Hour,
        door: &Pose3,
    ) -> BuildResult<Self> {
        let panorama = add_light(scene, ctx, hour)?;
        let picture = ctx.assets.pixels("links/hill_sky.jpg", TexKind::Color)?;
        let (all_round, roots) = mirrored(&picture, hour);
        scene.set_environment(Some(EnvironmentConfig::new(all_round).with_skybox(false)));
        let mirrored = register(scene, &roots);
        let texture = register(scene, &panorama);
        let warm = tint(hour.sun_color, 1.0);
        let [r, g, b] = hour.sky_gain;
        let now = format!(
            "const HORIZON = {HORIZON:.4}; const DUSK = vec3<f32>({}, {}, {}); const FLUSH = vec3<f32>({}, {}, {});{DAWN_WGSL}{}{NOW_WGSL}",
            DUSK.x,
            DUSK.y,
            DUSK.z,
            FLUSH.x,
            FLUSH.y,
            FLUSH.z,
            dawn_there(door)
        );
        let look = under(&now, SKY_WGSL, texture)
            .with_uniform(0, [0.0, 0.0, 1.0, 0.2])
            .with_uniform(1, [r, g, b, PI * 0.5])
            .with_uniform(3, [warm[0], warm[1], warm[2], 0.0])
            .with_depth_write(false)
            .with_double_sided(true);
        let dome = scene.add(
            Mesh::from_shader(SphereGeometry::new(AWAY, 32), look)
                .with_name("again-sky")
                .with_cast_shadow(false)
                .with_receive_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false),
        );
        Ok(Self {
            mirrored,
            painted: texture,
            now,
            dome,
            hour: *hour,
            sun: door.rotation * SUN.normalize(),
        })
    }

    /// The stuff of something in whose `own` shader there is `sky_now`. It has to be told of the sky by [`Self::tell`].
    pub fn stuff(&self, own: &str) -> ShaderMaterial {
        under(&self.now, own, self.painted)
    }

    /// Tells `node`, which is made of such a [`Self::stuff`], how the sky is now.
    pub fn tell(&self, scene: &mut Scene, node: NodeId) {
        let Some(sky) = scene.shader_mut(self.dome).map(|sky| sky.uniforms) else {
            return;
        };
        if let Some(shader) = scene.shader_mut(node) {
            for k in NOW {
                shader.uniforms[k] = sky[k];
            }
        }
    }

    /// Goes with the rider `at`, and glows round the sun, which is towards `to` and looks so `large`. So far
    /// everything is `pale`, and so `near` the last door one is.
    pub fn show(
        &self,
        scene: &mut Scene,
        at: Vec3,
        (to, large): (Vec3, f32),
        (pale, near): (f32, f32),
        time: f32,
    ) {
        if let Some(transform) = scene.transform_mut(self.dome) {
            transform.position = at;
        }
        if let Some(shader) = scene.shader_mut(self.dome) {
            shader.uniforms[0] = to.extend(large).to_array();
            shader.uniforms[3][3] = time;
            shader.uniforms[4] = [pale, near, 0.0, 0.0];
        }
        // The air takes the hills, and the sun is lower and weaker.
        let hour = &self.hour;
        let mix = |a: f32, b: f32| a + (b - a) * pale;
        // And in the end it is the light there is before the last door.
        let last = |a: f32, b: f32| a + (b - a) * near;
        let mut fog = Fog::new(
            hour.haze,
            last(mix(hour.fog.0, 30.0), DAY.fog.0),
            last(mix(hour.fog.1, 460.0), DAY.fog.1),
        );
        fog.color = Vec3::from(fog.color).lerp(BONE, pale).to_array();
        scene.fog = Some(fog);
        let low = to.with_y(to.y.max(0.13)).normalize_or(Vec3::Y);
        let low = low.lerp(self.sun, near).normalize_or(Vec3::Y);
        let mut sun = DirectionalLight::new(
            low,
            last(
                mix(hour.sun_intensity, 0.30 * hour.sun_intensity),
                DAY.sun.1,
            ),
        )
        .with_csm(4, last(220.0, 60.0))
        .with_shadow_bias(0.0025);
        let blend = |a: [f32; 3], b: [f32; 3]| Vec3::from(a).lerp(Vec3::from(b), near).to_array();
        sun.color = blend(tint(hour.sun_color, 1.0), tint(DAY.sun.0, 1.0));
        scene.directional_light = sun;
        scene.environment_intensity = last(mix(hour.environment, 0.8 * hour.environment), ROUND);
        scene.studio_fill_intensity = near;
        if let Some(light) = &mut scene.hemisphere_light {
            let (over, under, strong) = hour.hemisphere;
            light.intensity = 1.0;
            light.sky_color = blend(tint(over, strong), LAST[0]);
            light.ground_color = blend(tint(under, strong), LAST[1]);
        }
    }
}
