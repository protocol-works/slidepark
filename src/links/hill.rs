//! The shared exterior set every link rides through: the hillside, the evening sky and sun,
//! and rough silhouettes of the four buildings where they stand on the slope.
//!
//! Link scenes use "hill space": metres, `+Y` up, the slope falling towards `+Z`. Zone scenes
//! have their own local coordinates and never appear here; only the silhouettes below do.

use relic::core::Vertex;
use relic::prelude::*;

use crate::zone::blank_scene;

/// Where each building stands, in hill space (ground level at its centre).
pub(super) const OBSERVATORY: Vec3 = Vec3::new(0.0, 0.0, 0.0);
pub(super) const GREENHOUSE: Vec3 = Vec3::new(34.0, 0.0, 62.0);
pub(super) const CINEMA: Vec3 = Vec3::new(-22.0, 0.0, 124.0);
pub(super) const DEPOT: Vec3 = Vec3::new(26.0, 0.0, 192.0);

/// Direction towards the low evening sun.
pub(super) const SUN_DIR: Vec3 = Vec3::new(-0.62, 0.36, 0.70);

/// Height of the ground at `(x, z)`.
pub(super) fn ground(x: f32, z: f32) -> f32 {
    let slope = 60.0 - 0.29 * z.clamp(-30.0, 230.0);
    let roll = (x * 0.045).sin() * (z * 0.031).cos() * 2.4 + (x * 0.11 + z * 0.07).sin() * 0.7;
    slope + roll
}

/// `site` with its height set to the ground there.
pub(super) fn on_ground(site: Vec3) -> Vec3 {
    Vec3::new(site.x, ground(site.x, site.z), site.z)
}

/// The terrain as one grid mesh with UVs in metres.
fn terrain_mesh() -> MeshData {
    const CELLS: u32 = 96;
    const MIN: Vec3 = Vec3::new(-170.0, 0.0, -80.0);
    const SIZE: Vec3 = Vec3::new(340.0, 0.0, 380.0);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let at = |i: u32, k: u32| {
        let x = MIN.x + SIZE.x * i as f32 / CELLS as f32;
        let z = MIN.z + SIZE.z * k as f32 / CELLS as f32;
        Vec3::new(x, ground(x, z), z)
    };
    for k in 0..=CELLS {
        for i in 0..=CELLS {
            let p = at(i, k);
            let dx = ground(p.x + 0.5, p.z) - ground(p.x - 0.5, p.z);
            let dz = ground(p.x, p.z + 0.5) - ground(p.x, p.z - 0.5);
            let n = Vec3::new(-dx, 1.0, -dz).normalize();
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), [p.x, p.z]));
        }
    }
    let stride = (CELLS + 1) as u16;
    for k in 0..CELLS as u16 {
        for i in 0..CELLS as u16 {
            let a = k * stride + i;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// A scene holding the hillside under an evening sky, lit by a shadow-casting sun.
pub(super) fn hillside_scene() -> Scene {
    let mut scene = blank_scene(0x8fa3b8);
    let sky = EnvironmentMap::sunset_sky(512, 256, SUN_DIR);
    scene.set_environment(Some(
        EnvironmentConfig::new(sky)
            .with_intensity(0.55)
            .with_background_intensity(0.8),
    ));
    scene.environment_intensity = 1.0;
    scene.directional_light = DirectionalLight::new(SUN_DIR, 1.5)
        .with_color_hex(0xffd9a8)
        .with_csm(3, 110.0)
        .with_shadow_bias(0.002);
    scene.fog = Some(Fog::new(0xc9b8a6, 60.0, 520.0));

    scene.add(
        Mesh::new(
            Geometry::custom(terrain_mesh()),
            StandardMaterial::from_hex(0x4d5a34).with_roughness(0.95),
        )
        .with_name("terrain"),
    );

    let stone = StandardMaterial::from_hex(0x7b7a74).with_roughness(0.9);
    let glass = StandardMaterial::from_hex(0x8fb0a8)
        .with_roughness(0.25)
        .with_metallic(0.2);
    let plaster = StandardMaterial::from_hex(0xc9b8a2).with_roughness(0.85);
    let brick = StandardMaterial::from_hex(0x8a4a36).with_roughness(0.9);
    let roof = StandardMaterial::from_hex(0x4a3a30).with_roughness(0.7);

    // Observatory: a drum with a dome.
    let o = on_ground(OBSERVATORY);
    scene.add(
        Mesh::new(CylinderGeometry::new(6.2, 6.6, 9.0, 32), stone).with_position(o + Vec3::Y * 4.0),
    );
    scene.add(Mesh::new(SphereGeometry::new(6.3, 32), roof).with_position(o + Vec3::Y * 8.5));
    // Greenhouse: a long glass hall with a raised nave.
    let g = on_ground(GREENHOUSE);
    scene.add(Mesh::new(BoxGeometry::new(26.0, 6.0, 14.0), glass).with_position(g + Vec3::Y * 2.5));
    scene.add(Mesh::new(BoxGeometry::new(12.0, 4.0, 9.0), glass).with_position(g + Vec3::Y * 7.0));
    // Cinema: a stepped facade.
    let c = on_ground(CINEMA);
    scene.add(
        Mesh::new(BoxGeometry::new(16.0, 9.0, 20.0), plaster).with_position(c + Vec3::Y * 4.0),
    );
    scene.add(
        Mesh::new(BoxGeometry::new(6.0, 13.0, 3.0), plaster)
            .with_position(c + Vec3::new(0.0, 6.0, 10.0)),
    );
    // Depot: a long brick shed.
    let d = on_ground(DEPOT);
    scene.add(Mesh::new(BoxGeometry::new(20.0, 7.0, 38.0), brick).with_position(d + Vec3::Y * 3.0));
    scene.add(Mesh::new(BoxGeometry::new(21.0, 1.2, 39.0), roof).with_position(d + Vec3::Y * 7.0));

    // Trees as dark cones scattered by a fixed hash, kept off the building sites.
    let foliage = StandardMaterial::from_hex(0x2c3d22).with_roughness(1.0);
    for i in 0..150 {
        let x = -150.0 + relic::core::math::hash(i, 11) * 300.0;
        let z = -50.0 + relic::core::math::hash(i, 23) * 300.0;
        let clear = [OBSERVATORY, GREENHOUSE, CINEMA, DEPOT]
            .iter()
            .all(|s| Vec3::new(x - s.x, 0.0, z - s.z).length() > 26.0);
        if !clear || x.abs() < 14.0 + z * 0.02 {
            continue;
        }
        let height = 7.0 + relic::core::math::hash(i, 37) * 8.0;
        scene.add(
            Mesh::new(ConeGeometry::new(height * 0.28, height, 9), foliage).with_xyz(
                x,
                ground(x, z) + height * 0.5,
                z,
            ),
        );
    }
    scene
}

/// Adds a steel trestle under the path every `every` metres wherever it runs above the ground.
pub(super) fn add_supports(
    scene: &mut Scene,
    points: &[Vec3],
    spacing: f32,
    every: f32,
    drop: f32,
) {
    let steel = StandardMaterial::from_hex(0x5b4a40)
        .with_metallic(0.6)
        .with_roughness(0.7);
    let stride = ((every / spacing.max(0.01)).round() as usize).max(1);
    for p in points.iter().skip(stride).step_by(stride) {
        let top = p.y - drop;
        let base = ground(p.x, p.z) - 0.4;
        let height = top - base;
        if height < 0.6 {
            continue;
        }
        for side in [-0.55_f32, 0.55] {
            scene.add(
                Mesh::new(BoxGeometry::new(0.14, height, 0.14), steel).with_xyz(
                    p.x + side,
                    base + height * 0.5,
                    p.z,
                ),
            );
        }
        scene.add(Mesh::new(BoxGeometry::new(1.5, 0.12, 0.16), steel).with_xyz(p.x, top, p.z));
    }
}
