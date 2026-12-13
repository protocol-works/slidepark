//! The observatory: a round stone room under a slit dome, with a brass telescope, a curved
//! desk and the mouth of the first slide. It is night; moonlight falls through the slit.
//!
//! This is the worked example of the zone contract (see `AGENTS.md`). The geometry is still a
//! blockout: shapes stand in for the final models.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::uv;
use crate::look;
use crate::script::Step;
use crate::zone::{BakeSpec, BuildCtx, BuildResult, Collider, Exit, Pose, Shot, Zone, blank_scene};

/// Inner radius of the round room, in metres.
const ROOM_RADIUS: f32 = 5.0;
/// Height of the stone wall below the dome.
const WALL_HEIGHT: f32 = 3.2;
/// Angle around the room where the slide leaves through the wall.
const SLIDE_ANGLE: f32 = 3.5;
/// Angle around the room of the middle of the dome slit.
const SLIT_ANGLE: f32 = 0.9;
/// Half the angular width of the slit.
const SLIT_HALF_WIDTH: f32 = 0.2;
/// Height of the slide mouth's centre above the floor.
const MOUTH_HEIGHT: f32 = 1.4;

const NIGHT: u32 = 0x05070c;

/// The point at `angle` around the room, `radius` from the axis and `y` above the floor.
fn wall_point(angle: f32, radius: f32, y: f32) -> Vec3 {
    Vec3::new(angle.cos() * radius, y, angle.sin() * radius)
}

/// The dome, seen from inside: a hemisphere of facets with a slit from the rim to past the top.
fn dome_mesh(radius: f32) -> MeshData {
    const AROUND: u32 = 48;
    const UP: u32 = 12;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let point = |i: u32, k: u32| {
        let a = i as f32 / AROUND as f32 * TAU;
        let e = k as f32 / UP as f32 * FRAC_PI_2;
        Vec3::new(a.cos() * e.cos(), e.sin(), a.sin() * e.cos()) * radius
    };
    for k in 0..UP {
        for i in 0..AROUND {
            let mid = (i as f32 + 0.5) / AROUND as f32 * TAU;
            let off_slit = (crate::script::wrap_angle(mid - SLIT_ANGLE)).abs();
            // The slit starts a little above the rim and runs over the top.
            if off_slit < SLIT_HALF_WIDTH && k >= 2 {
                continue;
            }
            let corners = [
                point(i, k),
                point(i + 1, k),
                point(i + 1, k + 1),
                point(i, k + 1),
            ];
            let base = mesh.vertices.len() as u16;
            for p in corners {
                let inward = (-p).normalize();
                // UVs in metres: arc length around the rim, then up the dome.
                let uv = [p.z.atan2(p.x) * radius, (p.y / radius).asin() * radius];
                mesh.vertices
                    .push(Vertex::new(p.to_array(), inward.to_array(), uv));
            }
            let facing = (corners[1] - corners[0])
                .cross(corners[2] - corners[0])
                .dot(-corners[0]);
            let order: [u16; 6] = if facing >= 0.0 {
                [0, 1, 2, 0, 2, 3]
            } else {
                [0, 2, 1, 0, 3, 2]
            };
            mesh.indices.extend(order.map(|n| base + n));
            // The outer skin. The shadow pass draws front faces only, so without faces turned
            // to the moon the dome would cast no shadow and the whole room would be moonlit.
            let base = mesh.vertices.len() as u16;
            for p in corners {
                let outward = p.normalize();
                mesh.vertices.push(Vertex::new(
                    (p + outward * 0.08).to_array(),
                    outward.to_array(),
                    [0.0, 0.0],
                ));
            }
            let reversed = [order[0], order[2], order[1], order[3], order[5], order[4]];
            mesh.indices.extend(reversed.map(|n| base + n));
        }
    }
    mesh
}

/// Builds the observatory.
pub(super) fn build(ctx: &mut BuildCtx<'_>) -> BuildResult<Zone> {
    let mut scene = blank_scene(NIGHT);
    // Night sky through the slit: baked as occluded sky light, then switched off.
    scene.ambient_light = AmbientLight::new(0x8fa6c8, 0.7);
    // The moon stays a runtime light: it casts the shadow map that forms the light shafts.
    let moon = wall_point(SLIT_ANGLE, 0.62, 0.78).normalize();
    scene.directional_light = DirectionalLight::new(moon, 3.2)
        .with_color_hex(0xbfd4ff)
        .with_cast_shadow(true)
        .with_shadow_extent(9.0);
    scene.fog = Some(Fog::new(0x1a2230, 6.0, 70.0));

    // Stone from `assets/observatory/stone_*`: one repeat of the texture covers 2 m.
    let stone = ctx.material(&mut scene, "stone", 2.0)?;
    let flagstone = ctx
        .material(&mut scene, "stone", 3.0)?
        .with_color_hex(0x9a9a9a)
        .with_roughness(0.7);
    let dome_metal = StandardMaterial::from_hex(0x4a5258)
        .with_metallic(0.6)
        .with_roughness(0.7);
    let brass = StandardMaterial::from_hex(0xb08a3c)
        .with_metallic(1.0)
        .with_roughness(0.32);
    let iron = StandardMaterial::from_hex(0x23262a)
        .with_metallic(0.8)
        .with_roughness(0.55);
    let wood = StandardMaterial::from_hex(0x5a3d26).with_roughness(0.7);
    let plastic = StandardMaterial::from_hex(0x3fb8a8)
        .with_roughness(0.25)
        .with_double_sided(true);

    let mut colliders = vec![Collider::floor(0.0, 0.0, 12.0, 12.0, 0.0)];
    let mut probe_lit = Vec::new();

    // Shell: floor disc, the inside of the drum wall, the dome and the ring it turns on.
    scene.add(
        Mesh::new(
            Geometry::custom(uv::disc_m(ROOM_RADIUS + 0.3, 64)),
            flagstone,
        )
        .with_name("floor"),
    );
    scene.add(
        Mesh::new(
            Geometry::custom(uv::cylinder_m(
                ROOM_RADIUS,
                WALL_HEIGHT,
                64,
                (0.0, TAU),
                true,
            )),
            stone,
        )
        .with_name("wall")
        .with_xyz(0.0, WALL_HEIGHT * 0.5, 0.0),
    );
    scene.add(
        Mesh::new(Geometry::custom(dome_mesh(ROOM_RADIUS + 0.1)), dome_metal)
            .with_name("dome")
            .with_xyz(0.0, WALL_HEIGHT, 0.0),
    );
    // The outside of the drum: never seen, but it is what shadows the room from the moon.
    scene.add(
        Mesh::new(
            Geometry::custom(uv::cylinder_m(
                ROOM_RADIUS + 0.3,
                WALL_HEIGHT,
                48,
                (0.0, TAU),
                false,
            )),
            StandardMaterial::from_hex(0x6a6a6a),
        )
        .with_name("wall-outside")
        .with_xyz(0.0, WALL_HEIGHT * 0.5, 0.0),
    );
    probe_lit.push(
        scene.add(
            Mesh::new(TorusGeometry::new(ROOM_RADIUS - 0.05, 0.14, 12, 64), iron)
                .with_xyz(0.0, WALL_HEIGHT + 0.05, 0.0)
                .with_rotation(Quat::from_rotation_x(FRAC_PI_2)),
        ),
    );
    // The round wall collides as a ring of flat panels just outside the visible surface.
    const PANELS: u32 = 28;
    let width = 2.0 * (ROOM_RADIUS + 0.25) * (TAU / PANELS as f32 * 0.5).tan() + 0.05;
    for i in 0..PANELS {
        let angle = i as f32 / PANELS as f32 * TAU;
        colliders.push(Collider::cuboid_yaw(
            wall_point(angle, ROOM_RADIUS + 0.25, 2.5),
            Vec3::new(0.5, 5.0, width),
            -angle,
        ));
    }

    // Telescope on its pier.
    let mut pier = |scene: &mut Scene, mesh: Mesh| {
        let node = scene.add(mesh);
        colliders.extend(Collider::for_node(scene, node));
    };
    pier(
        &mut scene,
        Mesh::new(CylinderGeometry::new(0.22, 0.42, 1.7, 24), iron).with_xyz(0.0, 0.95, 0.0),
    );
    pier(
        &mut scene,
        Mesh::new(BoxGeometry::new(1.1, 0.12, 1.1), iron).with_xyz(0.0, 0.06, 0.0),
    );
    let tilt = Quat::from_rotation_y(0.6) * Quat::from_rotation_z(0.95);
    let axis = tilt * Vec3::Y;
    let pivot = Vec3::new(0.0, 2.0, 0.0);
    for (radius_top, radius_bottom, length, along) in [
        (0.19, 0.17, 3.4, 0.4),
        (0.25, 0.25, 0.3, 2.15),
        (0.07, 0.06, 0.5, -1.5),
    ] {
        probe_lit.push(
            scene.add(
                Mesh::new(
                    CylinderGeometry::new(radius_top, radius_bottom, length, 32),
                    brass,
                )
                .with_position(pivot + axis * along)
                .with_rotation(tilt),
            ),
        );
    }
    probe_lit.push(scene.add(Mesh::new(SphereGeometry::new(0.24, 24), iron).with_position(pivot)));

    // Curved desk against the wall: four segments, each a top on a carcass.
    for k in 0..4 {
        let angle = -0.95 + k as f32 * 0.24;
        for (size, y) in [
            (Vec3::new(0.75, 0.08, 1.05), 0.9),
            (Vec3::new(0.6, 0.86, 0.9), 0.43),
        ] {
            let node = scene.add(
                Mesh::new(BoxGeometry::new(size.x, size.y, size.z), wood)
                    .with_position(wall_point(angle, ROOM_RADIUS - 0.75, y))
                    .with_rotation(Quat::from_rotation_y(-angle)),
            );
            colliders.extend(Collider::for_node(&scene, node));
        }
    }
    // A glowing lamp shade on the desk; its light is the baked point light below.
    let lamp = wall_point(-0.6, ROOM_RADIUS - 0.8, 1.25);
    probe_lit.push(
        scene.add(
            Mesh::new(
                SphereGeometry::new(0.09, 16),
                StandardMaterial::emissive_hex(0xffb060, 6.0),
            )
            .with_position(lamp)
            .with_cast_shadow(false),
        ),
    );

    // Slide mouth: a rim, a short length of tube and a black back. The wall is not cut, so
    // all three sit just inside its curve.
    let mouth = wall_point(SLIDE_ANGLE, ROOM_RADIUS - 0.3, MOUTH_HEIGHT);
    let outward = wall_point(SLIDE_ANGLE, 1.0, 0.0);
    let facing = Quat::from_rotation_arc(Vec3::Y, outward);
    probe_lit.push(
        scene.add(
            Mesh::new(TorusGeometry::new(0.9, 0.11, 12, 40), iron)
                .with_position(mouth - outward * 0.3)
                .with_rotation(Quat::from_rotation_arc(Vec3::Z, outward)),
        ),
    );
    probe_lit.push(
        scene.add(
            Mesh::new(
                Geometry::Cylinder {
                    radius_top: 0.85,
                    radius_bottom: 0.85,
                    height: 0.5,
                    radial_segments: 32,
                    open_ended: true,
                },
                plastic,
            )
            .with_position(mouth - outward * 0.05)
            .with_rotation(facing),
        ),
    );
    scene.add(
        Mesh::new(
            CylinderGeometry::new(0.86, 0.86, 0.02, 32),
            StandardMaterial::from_hex(0x000000).with_roughness(1.0),
        )
        .with_position(mouth + outward * 0.19)
        .with_rotation(facing),
    );

    let spawn_at = wall_point(1.9, 3.4, 0.0);
    let spawn = Pose::facing(spawn_at, Vec3::new(0.0, 0.0, -0.5));
    let mut zone = Zone::new(scene, spawn, Exit::new(mouth, outward, 0.0));
    zone.colliders = colliders;

    // Baked-only lights: the desk lamp, a wall lamp and the glow from inside the slide.
    zone.baked
        .points
        .push(PointLight::new(lamp, 0xffb060, 2.6, 7.0));
    zone.baked.points.push(PointLight::new(
        wall_point(0.15, ROOM_RADIUS - 0.5, 2.3),
        0xffa040,
        1.4,
        5.0,
    ));
    zone.baked
        .points
        .push(PointLight::new(mouth - outward * 1.3, 0x40e0c8, 1.2, 5.0));

    zone.shots = vec![
        Shot::new(
            "wide",
            wall_point(1.75, 4.2, 1.9),
            Vec3::new(-0.6, 1.9, -1.2),
        )
        .with_fov(70.0),
        Shot::new(
            "telescope",
            wall_point(2.7, 3.6, 1.3),
            Vec3::new(0.2, 2.5, 0.2),
        ),
        Shot::new(
            "desk",
            wall_point(0.5, 2.2, 1.7),
            wall_point(-0.6, ROOM_RADIUS - 0.8, 0.9),
        ),
        Shot::new("slide-mouth", wall_point(2.6, 2.0, 1.6), mouth),
    ];
    zone.post = look::with_shafts(look::base().with_exposure(1.6), 0.3, 0.03);
    zone.bake = BakeSpec::default()
        .with_texels_per_unit(14.0)
        .with_volume(Vec3::new(-4.3, 0.3, -4.3), Vec3::new(4.3, 5.5, 4.3));
    zone.bake.probe_lit = probe_lit;

    let before_mouth = wall_point(SLIDE_ANGLE, 1.6, 0.0);
    zone.script = vec![
        Step::Wait(0.5),
        Step::Shot("start"),
        Step::LookAt(pivot + axis * 1.6),
        Step::Shot("telescope"),
        Step::WalkTo(wall_point(-0.2, 3.0, 0.0)),
        Step::LookAt(lamp - Vec3::Y * 0.3),
        Step::Shot("desk"),
        Step::Flashlight,
        Step::WalkTo(before_mouth),
        Step::Flashlight,
        Step::LookAt(mouth),
        Step::Shot("slide-mouth"),
        Step::WalkTo(zone.exit.trigger_center),
    ];
    Ok(zone)
}
