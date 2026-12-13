//! The flood: one planar reflector at the water line, and thin translucent sheets a few
//! millimetres above it that give the water its body (silted quarry tiles outside the pool,
//! turquoise mosaic inside it). The reflector shows only the mirror image, so without the
//! sheets the water would be black wherever it reflects little.

use relic::prelude::*;

use crate::assets::TexKind;
use crate::zone::BuildResult;

use super::geo::Builder;
use super::shell::POOL;
use super::{Gh, HALF_L, HALF_W, WATER_Y};

/// Rings spreading from where something drips. `uv` runs 0..1 across the patch; slot 0 holds
/// the rings' speed, how many fit across the patch, their strength and a phase.
const RIPPLE_WGSL: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.uv * 2.0 - vec2<f32>(1.0);
    let r = length(p);
    let k = model.custom[0];
    let wave = sin(r * k.y * 6.2832 - scene.time.x * k.x + k.w);
    let fade = smoothstep(1.0, 0.25, r) * smoothstep(0.0, 0.08, r);
    // A crest mirrors the bright roof, a trough the dark far bank.
    let crest = smoothstep(0.35, 1.0, wave);
    let trough = smoothstep(0.35, 1.0, -wave);
    let color = mix(vec3<f32>(0.02, 0.03, 0.02), vec3<f32>(1.0, 0.93, 0.78), crest / max(crest + trough, 1e-3));
    let alpha = (crest * 0.07 + trough * 0.1) * fade * fade * k.z;
    return vec4<f32>(color, alpha);
}
"#;

/// Builds the water.
pub(super) fn build(gh: &mut Gh<'_, '_>) -> BuildResult<()> {
    gh.scene.add_reflector(
        Reflector::new(2.0 * HALF_W, 2.0 * HALF_L)
            .with_name("water")
            .with_position(Vec3::new(0.0, WATER_Y, 0.0))
            .with_color_hex(0xdfe8d4)
            .with_reflectivity(0.3)
            .with_resolution_scale(0.75),
    );

    let y = WATER_Y + 0.006;
    let sheet = |b: &mut Builder, x0: f32, z0: f32, x1: f32, z1: f32, scale: f32| {
        let corners = [
            Vec3::new(x0, y, z0),
            Vec3::new(x1, y, z0),
            Vec3::new(x1, y, z1),
            Vec3::new(x0, y, z1),
        ];
        b.quad(
            corners,
            corners.map(|p| Vec2::new(p.x, p.z) * scale),
            Vec3::Y,
        );
    };
    // The flood is green with silt and algae: a film over the mirror that takes the sun and
    // the shadow of the ironwork, with rafts of duckweed. In four strips around the pool.
    let mut silt = Builder::new();
    let s = 1.0 / 16.0;
    sheet(&mut silt, -HALF_W, -HALF_L, HALF_W, POOL.min.y, s);
    sheet(&mut silt, -HALF_W, POOL.max.y, HALF_W, HALF_L, s);
    sheet(&mut silt, -HALF_W, POOL.min.y, POOL.min.x, POOL.max.y, s);
    sheet(&mut silt, POOL.max.x, POOL.min.y, HALF_W, POOL.max.y, s);
    let mut pool = Builder::new();
    sheet(
        &mut pool, POOL.min.x, POOL.min.y, POOL.max.x, POOL.max.y, 1.0,
    );

    let murk_map = gh.ctx.texture(&mut gh.scene, "murk.png", TexKind::Color)?;
    let murk = StandardMaterial::from_hex(0xffffff)
        .with_albedo_map(murk_map)
        .with_roughness(0.5)
        .with_blend_mode(BlendMode::Alpha)
        .with_depth_write(false);
    let tiles = gh
        .material("pooltile", 1.0)?
        .with_color_hex(0x9fd6c4)
        .with_roughness(1.0)
        .with_normal_scale(0.0)
        .transparent(0.32);
    for (name, builder, material) in [("water-silt", silt, murk), ("water-pool", pool, tiles)] {
        for mesh in builder.finish() {
            gh.scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    }

    // Ripples: under the slide's dripping mouth, and where the roof drips into the flood.
    let rings = [
        (Vec3::new(0.15, 0.0, 1.55), 2.4, 2.2, 7.0, 0.9, 0.0),
        (Vec3::new(-1.3, 0.0, -1.9), 1.1, 2.6, 5.0, 0.55, 1.7),
        (Vec3::new(1.9, 0.0, -6.4), 1.3, 2.4, 6.0, 0.7, 0.6),
        (Vec3::new(-2.4, 0.0, 10.9), 1.2, 2.8, 5.0, 0.7, 2.9),
        (Vec3::new(3.3, 0.0, 9.2), 0.9, 2.5, 4.0, 0.6, 4.1),
        (Vec3::new(-3.2, 0.0, -9.6), 1.0, 2.3, 5.0, 0.6, 5.2),
    ];
    for (at, radius, speed, count, strength, phase) in rings {
        let mut b = Builder::new();
        let c = Vec3::new(at.x, WATER_Y + 0.014, at.z);
        b.card(
            [
                c + Vec3::new(-radius, 0.0, -radius),
                c + Vec3::new(-radius, 0.0, radius),
                c + Vec3::new(radius, 0.0, radius),
                c + Vec3::new(radius, 0.0, -radius),
            ],
            Vec2::ZERO,
            Vec2::ONE,
        );
        let shader = ShaderMaterial::from_fragment(RIPPLE_WGSL)
            .with_uniform(0, [speed, count, strength, phase])
            .transparent();
        for mesh in b.finish() {
            gh.scene.add(
                Mesh::new(Geometry::custom(mesh), StandardMaterial::default())
                    .with_shader(shader.clone())
                    .with_name("ripples")
                    .with_cast_shadow(false),
            );
        }
    }
    Ok(())
}
