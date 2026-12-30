//! The lanterns: those that hang in the air, the one in the boat, and the one that burns where it
//! floats.

use std::f32::consts::PI;

use relic::prelude::*;

use super::HIGH;
use super::life::Added;
use super::play::{BOARDS, afloat};
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};
use crate::interact::things::Stuff;

/// A hurricane lantern that has stopped falling either way.
pub(super) fn lantern(scene: &mut Scene, stuff: &Stuff, home: Pose3) -> (Item, NodeId) {
    let mut tin = Parts::new();
    tin.turned(
        &[
            (0.0, -0.15),
            (0.072, -0.15),
            (0.08, -0.145),
            (0.082, -0.13),
            (0.08, -0.098),
            (0.066, -0.084),
            (0.036, -0.078),
            (0.036, -0.066),
            (0.05, -0.06),
            (0.05, -0.052),
            (0.0, -0.05),
        ],
        32,
        Vec3::ZERO,
        Quat::IDENTITY,
    )
    .turned(
        &[
            (0.034, 0.066),
            (0.047, 0.066),
            (0.05, 0.072),
            (0.05, 0.08),
            (0.036, 0.092),
            (0.032, 0.11),
            (0.052, 0.118),
            (0.054, 0.126),
            (0.032, 0.145),
            (0.012, 0.15),
            (0.0, 0.15),
        ],
        32,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for s in [-1.0_f32, 1.0] {
        let side = |x: f32, y: f32| Vec3::new(s * x, y, 0.0);
        tin.bent(
            &[
                side(0.062, -0.09),
                side(0.088, -0.07),
                side(0.094, -0.02),
                side(0.094, 0.05),
                side(0.084, 0.11),
                side(0.05, 0.126),
            ],
            0.0075,
            8,
        )
        .rod(side(0.0, 0.015), side(0.066, 0.015), 0.0022, 6);
    }
    for y in [-0.028_f32, 0.015, 0.05] {
        tin.ring(Vec3::Y * y, Vec3::Y, 0.063, 0.0022);
    }
    let bail: Vec<Vec3> = (0..=16)
        .map(|k| {
            let a = k as f32 / 16.0 * PI;
            Vec3::new(a.cos() * 0.1, 0.06 - a.sin() * 0.02, a.sin() * 0.16)
        })
        .collect();
    tin.bent(&bail, 0.0028, 6);
    let mut globe = Parts::new();
    globe.turned(
        &[
            (0.034, -0.056),
            (0.046, -0.04),
            (0.056, -0.012),
            (0.055, 0.016),
            (0.044, 0.046),
            (0.035, 0.066),
        ],
        32,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut flame = Parts::new();
    flame.egg(
        Vec3::new(0.011, 0.024, 0.006),
        Vec3::Y * -0.018,
        Quat::IDENTITY,
    );
    let glass = StandardMaterial::from_hex(0xffd9a0)
        .with_roughness(0.1)
        .with_rim(0.0)
        .with_opacity(0.28)
        .with_emissive(0.55)
        .with_double_sided(true);
    let fire = StandardMaterial::from_hex(0xffc065)
        .with_rim(0.0)
        .with_emissive(9.0);
    let body = tin.spawn(scene, stuff.metal(0x8c7644, 0.42), "lantern", home);
    let parts = vec![
        body,
        flame.spawn(scene, fire, "lantern-flame", home),
        globe.spawn(scene, glass, "lantern-glass", home),
    ];
    for node in &parts {
        if let Some(mesh) = scene.mesh_mut(*node) {
            mesh.cast_shadow = false;
        }
    }
    let item = Item {
        name: "lantern",
        parts,
        half: Vec3::new(0.1, 0.15, 0.085),
        home,
        mass: 0.9,
        hold: Quat::IDENTITY,
        nature: Nature::HOVERS.kicked(),
    };
    (item, body)
}

/// The lantern the boatman left burning in the boat at `boat`. It stands on the bottom boards, so
/// its head hangs down, and it lights the boat for whoever looks up into it.
pub(super) fn in_the_boat(scene: &mut Scene, stuff: &Stuff, boat: Vec2, loose: &mut Added) -> Item {
    let home = Pose3::new(
        Vec3::new(boat.x - 0.02, HIGH - BOARDS - 0.153, boat.y + 0.43),
        Quat::from_rotation_y(0.5) * Quat::from_rotation_x(PI),
    );
    let (mut item, body) = lantern(scene, stuff, home);
    item.nature = Nature::RISES.with_density(0.1).with_bounce(0.1).with_keel();
    let light = scene.add_point_light(PointLight::new(home.position, 0xffa54f, 0.85, 3.2));
    loose.lanterns.push((body, light));
    item
}

/// A lantern that burns where it floats, by its foot on the water, over the aisle beside the rack:
/// it lights the vault behind the water, and whatever is thrown at either.
pub(super) fn adrift(scene: &mut Scene, stuff: &Stuff, at: Vec2, loose: &mut Added) -> Item {
    let home = afloat(at.x, at.y, 0.15, 0.1, 0.9);
    let (mut item, body) = lantern(scene, stuff, home);
    item.nature = Nature::RISES.with_density(0.1).with_bounce(0.1).with_keel();
    let light = scene.add_point_light(PointLight::new(home.position, 0xffa54f, 6.5, 8.5));
    loose.lanterns.push((body, light));
    item
}
