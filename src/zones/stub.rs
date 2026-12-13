//! A placeholder room used by the zones that have not been built yet: a lit box with a pillar,
//! a low platform and a slide mouth. Real zones do not use this file.

use relic::prelude::*;

use crate::look;
use crate::script::Step;
use crate::zone::{BakeSpec, Collider, Exit, Pose, Shot, Zone, blank_scene};

/// Colours that tell the placeholder rooms apart.
pub(super) struct StubLook {
    /// Wall colour, sRGB.
    pub(super) wall: u32,
    /// Floor colour, sRGB.
    pub(super) floor: u32,
    /// Colour of the ceiling light, sRGB.
    pub(super) light: u32,
    /// Colour of the slide mouth, sRGB.
    pub(super) slide: u32,
}

/// Builds the placeholder room: 10 m wide, 14 m long, 4 m high, entered at `+Z`, with the
/// slide mouth above a 0.3 m platform on the `-Z` wall.
pub(super) fn room(style: &StubLook) -> Zone {
    let mut scene = blank_scene(0x000000);
    // Dim sky light so nothing is ever pure black; it is baked and occluded.
    scene.ambient_light = AmbientLight::new(0xffffff, 0.03);
    let mut colliders = Vec::new();

    let wall = StandardMaterial::from_hex(style.wall).with_roughness(0.9);
    let floor = StandardMaterial::from_hex(style.floor).with_roughness(0.6);
    let mut solid = |scene: &mut Scene, size: Vec3, at: Vec3, material: StandardMaterial| {
        let node = scene
            .add(Mesh::new(BoxGeometry::new(size.x, size.y, size.z), material).with_position(at));
        colliders.extend(Collider::for_node(scene, node));
        node
    };
    solid(
        &mut scene,
        Vec3::new(10.4, 0.4, 14.4),
        Vec3::new(0.0, -0.2, 0.0),
        floor,
    );
    solid(
        &mut scene,
        Vec3::new(10.4, 0.4, 14.4),
        Vec3::new(0.0, 4.2, 0.0),
        wall,
    );
    solid(
        &mut scene,
        Vec3::new(0.4, 4.0, 14.4),
        Vec3::new(-5.2, 2.0, 0.0),
        wall,
    );
    solid(
        &mut scene,
        Vec3::new(0.4, 4.0, 14.4),
        Vec3::new(5.2, 2.0, 0.0),
        wall,
    );
    solid(
        &mut scene,
        Vec3::new(10.4, 4.0, 0.4),
        Vec3::new(0.0, 2.0, -7.2),
        wall,
    );
    solid(
        &mut scene,
        Vec3::new(10.4, 4.0, 0.4),
        Vec3::new(0.0, 2.0, 7.2),
        wall,
    );
    // A platform to step up onto and a pillar to walk around.
    solid(
        &mut scene,
        Vec3::new(4.0, 0.3, 2.2),
        Vec3::new(0.0, 0.15, -5.9),
        floor,
    );
    solid(
        &mut scene,
        Vec3::new(0.7, 4.0, 0.7),
        Vec3::new(-2.4, 2.0, 1.0),
        wall,
    );

    // The slide mouth: a rim, a short length of tube and a black back.
    let mouth = Vec3::new(0.0, 1.5, -7.0);
    let plastic = StandardMaterial::from_hex(style.slide)
        .with_roughness(0.3)
        .with_double_sided(true);
    let steel = StandardMaterial::from_hex(0x30343a)
        .with_metallic(0.9)
        .with_roughness(0.5);
    scene.add(
        Mesh::new(TorusGeometry::new(0.9, 0.1, 12, 40), steel)
            .with_position(mouth + Vec3::Z * 0.02),
    );
    scene.add(
        Mesh::new(
            Geometry::Cylinder {
                radius_top: 0.85,
                radius_bottom: 0.85,
                height: 0.6,
                radial_segments: 32,
                open_ended: true,
            },
            plastic,
        )
        .with_position(mouth + Vec3::Z * 0.3)
        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );
    scene.add(
        Mesh::new(
            CylinderGeometry::new(0.85, 0.85, 0.02, 32),
            StandardMaterial::from_hex(0x000000),
        )
        .with_position(mouth + Vec3::Z * 0.01)
        .with_rotation(Quat::from_rotation_x(std::f32::consts::FRAC_PI_2)),
    );

    // A spot on the mouth stays live (shadow map, highlights); the ceiling panel is baked only.
    scene.add_spot_light(
        SpotLight::look_at(
            Vec3::new(2.5, 3.6, -2.0),
            mouth,
            style.light,
            5.0,
            12.0,
            0.5,
        )
        .with_cast_shadow(true),
    );
    let spawn = Pose::new(Vec3::new(0.0, 0.0, 5.5), 0.0);
    let mut zone = Zone::new(scene, spawn, Exit::new(mouth, Vec3::NEG_Z, 0.3));
    zone.baked.rects.push(RectAreaLight::look_at(
        Vec3::new(0.0, 3.6, 0.5),
        Vec3::new(0.0, 0.0, 0.5),
        style.light,
        5.0,
        5.0,
        3.0,
    ));
    zone.colliders = colliders;
    zone.shots = vec![
        Shot::new("room", Vec3::new(3.8, 1.7, 6.0), Vec3::new(-0.5, 1.3, -6.0)),
        Shot::new("mouth", Vec3::new(-1.5, 1.6, -2.5), mouth),
    ];
    zone.post = look::base().with_exposure(1.0);
    zone.bake = BakeSpec::default()
        .with_texels_per_unit(12.0)
        .with_volume(Vec3::new(-4.6, 0.3, -6.6), Vec3::new(4.6, 3.7, 6.6));
    zone.script = vec![
        Step::Wait(0.4),
        Step::Shot("arrive"),
        Step::WalkTo(Vec3::new(2.0, 0.0, 0.5)),
        Step::LookAt(mouth),
        Step::Shot("room"),
        Step::WalkTo(Vec3::new(0.0, 0.0, -3.6)),
        Step::WalkTo(zone.exit.trigger_center),
    ];
    zone
}
