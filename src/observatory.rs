//! The observatory: a round stone room with a telescope, a desk and the mouth of the first slide.
//!
//! This is a blockout. Shapes and lights stand in for the final models and the baked lighting.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

/// Inner radius of the round room, in metres.
const ROOM_RADIUS: f32 = 5.0;
/// Height of the stone wall below the dome.
const WALL_HEIGHT: f32 = 3.2;
/// Number of flat panels that approximate the round wall.
const WALL_PANELS: u32 = 28;
/// Angle around the room where the slide leaves through the wall.
const SLIDE_ANGLE: f32 = 3.5;

const NIGHT: u32 = 0x05070c;

/// Builds the observatory scene.
pub fn build() -> Scene {
    let mut scene = Scene::new()
        .with_background(NIGHT)
        .with_ambient_light(AmbientLight::new(0x8fa6c8, 0.10))
        // Moonlight through the dome slit.
        .with_directional_light(
            DirectionalLight::new(Vec3::new(-0.35, 0.85, 0.40), 1.6)
                .with_color_hex(0xbfd4ff)
                .with_cast_shadow(true),
        )
        .with_fog(Fog::new(NIGHT, 6.0, 26.0));

    let stone = StandardMaterial::from_hex(0x6b6e72).with_roughness(0.92);
    let floor = StandardMaterial::from_hex(0x4b4e52).with_roughness(0.55);
    let brass = StandardMaterial::from_hex(0xb08a3c)
        .with_metallic(1.0)
        .with_roughness(0.32);
    let iron = StandardMaterial::from_hex(0x23262a)
        .with_metallic(0.8)
        .with_roughness(0.55);
    let wood = StandardMaterial::from_hex(0x5a3d26).with_roughness(0.7);
    let slide = StandardMaterial::from_hex(0x3fb8a8).with_roughness(0.25);

    scene.add(Mesh::new(
        CylinderGeometry::new(ROOM_RADIUS + 0.4, ROOM_RADIUS + 0.4, 0.2, 48),
        floor,
    ));

    add_wall(&mut scene, stone);
    add_telescope(&mut scene, brass, iron);
    add_desk(&mut scene, wood);
    add_slide_mouth(&mut scene, slide, iron);

    // Desk lamp and a wall lamp: warm against the cold moonlight.
    scene.add_point_light(PointLight::new(
        Vec3::new(3.1, 1.5, -2.2),
        0xffb060,
        2.4,
        6.0,
    ));
    scene.add_point_light(PointLight::new(
        Vec3::new(4.3, 2.3, 0.6),
        0xffa040,
        1.6,
        5.0,
    ));
    // Glow from inside the slide.
    let mouth = wall_point(SLIDE_ANGLE, ROOM_RADIUS - 0.6, 1.4);
    scene.add_point_light(PointLight::new(mouth, 0x40e0c8, 1.8, 4.5));

    scene
}

/// Camera looking across the room from beside the entrance.
pub fn camera(aspect: f32) -> Camera {
    let mut rig = SpringCamera::new(Vec3::new(0.0, 1.9, 0.0), 0.55, 0.10, 4.3).with_fov_y(1.05);
    rig.step(1.0 / 60.0);
    rig.camera(aspect)
}

fn wall_point(angle: f32, radius: f32, y: f32) -> Vec3 {
    Vec3::new(angle.cos() * radius, y, angle.sin() * radius)
}

fn add_wall(scene: &mut Scene, stone: StandardMaterial) {
    let step = TAU / WALL_PANELS as f32;
    let width = 2.0 * (ROOM_RADIUS + 0.25) * (step * 0.5).tan() + 0.02;
    for i in 0..WALL_PANELS {
        let angle = i as f32 * step;
        scene.add(
            Mesh::new(BoxGeometry::new(0.5, WALL_HEIGHT, width), stone)
                .with_position(wall_point(angle, ROOM_RADIUS + 0.25, WALL_HEIGHT * 0.5))
                .with_rotation(Quat::from_rotation_y(-angle)),
        );
    }
    // The ring the dome turns on.
    scene.add(
        Mesh::new(
            TorusGeometry::new(ROOM_RADIUS + 0.05, 0.14, 12, 64),
            StandardMaterial::from_hex(0x2c3036)
                .with_metallic(0.7)
                .with_roughness(0.6),
        )
        .with_xyz(0.0, WALL_HEIGHT + 0.1, 0.0)
        .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
    );
}

fn add_telescope(scene: &mut Scene, brass: StandardMaterial, iron: StandardMaterial) {
    scene.add(Mesh::new(CylinderGeometry::new(0.22, 0.42, 1.7, 24), iron).with_xyz(0.0, 0.95, 0.0));
    scene.add(Mesh::new(BoxGeometry::new(1.1, 0.12, 1.1), iron).with_xyz(0.0, 0.16, 0.0));
    let tilt = Quat::from_rotation_y(0.6) * Quat::from_rotation_z(0.95);
    let axis = tilt * Vec3::Y;
    let pivot = Vec3::new(0.0, 2.0, 0.0);
    scene.add(
        Mesh::new(CylinderGeometry::new(0.19, 0.17, 3.4, 32), brass)
            .with_position(pivot + axis * 0.4)
            .with_rotation(tilt),
    );
    scene.add(
        Mesh::new(CylinderGeometry::new(0.25, 0.25, 0.3, 32), brass)
            .with_position(pivot + axis * 2.15)
            .with_rotation(tilt),
    );
    scene.add(
        Mesh::new(CylinderGeometry::new(0.07, 0.06, 0.5, 16), brass)
            .with_position(pivot - axis * 1.5)
            .with_rotation(tilt),
    );
    scene.add(Mesh::new(SphereGeometry::new(0.24, 24), iron).with_position(pivot));
}

fn add_desk(scene: &mut Scene, wood: StandardMaterial) {
    for k in 0..4 {
        let angle = -0.95 + k as f32 * 0.24;
        scene.add(
            Mesh::new(BoxGeometry::new(0.75, 0.08, 1.05), wood)
                .with_position(wall_point(angle, ROOM_RADIUS - 0.75, 0.9))
                .with_rotation(Quat::from_rotation_y(-angle)),
        );
        scene.add(
            Mesh::new(BoxGeometry::new(0.6, 0.86, 0.9), wood)
                .with_position(wall_point(angle, ROOM_RADIUS - 0.75, 0.43))
                .with_rotation(Quat::from_rotation_y(-angle)),
        );
    }
}

fn add_slide_mouth(scene: &mut Scene, slide: StandardMaterial, iron: StandardMaterial) {
    let facing = Quat::from_rotation_y(-SLIDE_ANGLE) * Quat::from_rotation_z(FRAC_PI_2);
    // The rim set into the wall, and a short length of tube running back out of the room.
    scene.add(
        Mesh::new(TorusGeometry::new(0.85, 0.12, 12, 40), iron)
            .with_position(wall_point(SLIDE_ANGLE, ROOM_RADIUS - 0.05, 1.4))
            .with_rotation(Quat::from_rotation_y(-SLIDE_ANGLE + FRAC_PI_2)),
    );
    scene.add(
        Mesh::new(CylinderGeometry::new(0.8, 0.8, 0.5, 32), slide)
            .with_position(wall_point(SLIDE_ANGLE, ROOM_RADIUS - 0.3, 1.4))
            .with_rotation(facing),
    );
    // Ladder rails up to the mouth.
    for side in [-0.3_f32, 0.3] {
        let base = wall_point(SLIDE_ANGLE, ROOM_RADIUS - 0.75, 0.45);
        let across = Vec3::new(-SLIDE_ANGLE.sin(), 0.0, SLIDE_ANGLE.cos()) * side;
        scene.add(
            Mesh::new(CylinderGeometry::new(0.03, 0.03, 0.9, 8), iron).with_position(base + across),
        );
    }
}
