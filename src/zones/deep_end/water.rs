//! Water: the still surfaces of the pools, and the light the swell overhead throws about.

use relic::prelude::*;

use super::{Baths, HALL_H, HALL_X, HALL_Z, VAULT};

/// How sunlight gathers where the swell acts as a lens: the surface is a sum of long waves, and
/// the light on a spot is the inverse of how much the rays round it have spread. Where they all
/// but meet it is held down, as the width of the sun does: broad soft light, no threads. Its
/// mean is about one.
pub(super) const CAUSTIC_WGSL: &str = r#"
const SWELL = array<vec4<f32>, 5>(
    vec4<f32>(2.1, 1.2, 0.62, 0.066), vec4<f32>(-1.7, 2.8, 0.80, 0.038), vec4<f32>(3.9, -1.6, 0.95, 0.0215),
    vec4<f32>(0.9, -5.1, 1.10, 0.0118), vec4<f32>(-6.2, -2.4, 1.25, 0.0062));
fn caustic(p: vec2<f32>, t: f32, lens: f32) -> f32 {
    var s = p;
    for (var turn = 0; turn < 3; turn++) {
        var slope = vec2<f32>(0.0);
        for (var i = 0; i < 5; i++) {
            let w = SWELL[i];
            slope += w.xy * (w.w * cos(dot(w.xy, s) + w.z * t + f32(i) * 1.9));
        }
        s = p - slope * lens;
    }
    var h = vec3<f32>(0.0);
    for (var i = 0; i < 5; i++) {
        let w = SWELL[i];
        h -= vec3<f32>(w.x * w.x, w.x * w.y, w.y * w.y) * (w.w * sin(dot(w.xy, s) + w.z * t + f32(i) * 1.9));
    }
    let spread = (1.0 + lens * h.x) * (1.0 + lens * h.z) - lens * lens * h.y * h.y;
    return 1.0 / sqrt(spread * spread + 0.13);
}
"#;

/// What still water reflects where it is not given a mirror of its own: a tiled hall with the
/// sea in its roof.
fn hall_environment() -> EnvironmentMap {
    const W: u32 = 256;
    const H: u32 = 128;
    let eye = Vec3::new(0.0, 1.0, -3.2);
    let mut pixels = Vec::with_capacity((W * H) as usize);
    for j in 0..H {
        let polar = (j as f32 + 0.5) / H as f32 * std::f32::consts::PI;
        for i in 0..W {
            let turn = (i as f32 + 0.5) / W as f32 * std::f32::consts::TAU;
            let d = Vec3::new(
                polar.sin() * turn.cos(),
                polar.cos(),
                polar.sin() * turn.sin(),
            );
            let reach = |lo: f32, hi: f32, o: f32, d: f32| {
                if d > 1e-4 {
                    (hi - o) / d
                } else if d < -1e-4 {
                    (lo - o) / d
                } else {
                    1e6
                }
            };
            let tx = reach(-HALL_X, HALL_X, eye.x, d.x);
            let ty = reach(0.0, HALL_H, eye.y, d.y);
            let tz = reach(HALL_Z.0, HALL_Z.1, eye.z, d.z);
            let p = eye + d * tx.min(ty).min(tz);
            let cream = Vec3::new(0.52, 0.55, 0.47);
            let rgb = if ty <= tx.min(tz) {
                if d.y < 0.0 {
                    Vec3::new(0.34, 0.36, 0.32)
                } else if p.x.abs() < VAULT.0 {
                    // The sea between the ribs.
                    let rib = ((p.z / 1.755).fract().abs() - 0.5).abs();
                    let bar = if rib > 0.46 { 0.35 } else { 1.0 };
                    Vec3::new(0.34, 0.66, 0.66) * (1.6 - p.x.abs() * 0.12) * bar
                } else {
                    cream * 0.42
                }
            } else if p.y < 1.2 {
                Vec3::new(0.06, 0.15, 0.11)
            } else {
                cream * 0.8
            };
            pixels.push(rgb.to_array());
        }
    }
    EnvironmentMap::from_rgb_f32(W, H, pixels)
}

/// Still, clear water a little green with depth.
pub(super) fn still() -> WaterSurface {
    WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(1.0, 0.3), 2.6, 0.05).with_strength(0.16),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.4, 1.0), 0.9, 0.035).with_strength(0.10),
        )
        // Where a bent ray would meet the coping the engine shows the floor unbent: the more it
        // bends, the more the lanes break into steps along the edge.
        .with_distortion(0.02)
        .with_colors_hex(0xc6ecdf, 0x2c7f7c)
        .with_clarity(6.5)
        .with_shore_softness(0.0)
        .with_reflectivity(0.022)
        .with_roughness(0.03)
        .with_caustics(0.06)
}

/// Adds what water reflects that has no surface of its own, and the water nobody gets to: the
/// rooms behind the gate are flooded to the sills.
pub(super) fn build(baths: &mut Baths<'_, '_>) {
    baths.scene.set_environment(Some(
        EnvironmentConfig::new(hall_environment())
            .with_intensity(0.8)
            .with_background_intensity(0.0),
    ));
    baths.scene.set_studio_fill_intensity(0.0);
    baths.scene.add_water(
        Water::new(8.1, 19.0)
            .with_name("far-water")
            .with_position(Vec3::new(0.0, -0.06, -30.00))
            .with_surface(still().with_caustics(0.0).with_clarity(2.0)),
    );
}
