//! What ninety years have left of a grand piano on the safe it fell on: the iron, a few strings, a
//! leg, half the lid, and ivy.

use relic::prelude::*;

use super::furniture::ivy;
use super::kit::{Skin, Skins};
use super::piano::{frame, outline, prism};
use super::plan::{SAFE, SAFE_TOP};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;

/// Builds it. It is there today, once the piano has landed.
pub fn build(scene: &mut Scene, stuff: &Stuff, skins: &Skins) -> Vec<NodeId> {
    let top = Vec3::new(0.0, SAFE_TOP, SAFE.z - 0.62);
    let at = Pose3::new(top, Quat::IDENTITY);
    // The frame leans on what is left of the lid, its strings to the front.
    let lean = Mat4::from_rotation_translation(
        Quat::from_rotation_z(0.10) * Quat::from_rotation_x(0.98),
        Vec3::new(0.06, 0.26, 0.12),
    );
    let mut bare = Parts::new();
    frame(&mut bare, 6);
    let mut iron = Parts::new();
    iron.add(&bare.mesh(), lean);
    // Strings that let go, and curled up.
    for k in 0..9_u8 {
        let n = f32::from(k);
        let foot = Vec3::new(-0.62 + 0.15 * n, 0.02, 0.45 + 0.05 * (n * 2.3).sin());
        let line: Vec<Vec3> = (0..=12_u8)
            .map(|j| {
                let t = f32::from(j) / 12.0;
                let a = t * (5.0 + n) + n;
                let r = 0.05 + 0.16 * t;
                foot + Vec3::new(a.cos() * r, 0.1 + 0.62 * t - 0.4 * t * t, a.sin() * r * 0.7)
            })
            .collect();
        iron.bent(&line, 0.0032, 4);
    }
    for (x, turn) in [(-0.86_f32, 0.4_f32), (0.88, 2.0)] {
        let wheel = Vec3::new(x, 0.03, 0.5);
        let way = Quat::from_rotation_y(turn) * Vec3::X * 0.016;
        iron.rod(wheel - way, wheel + way, 0.036, 16);
    }
    let mut wood = Parts::new();
    let half = outline(0.1);
    wood.add(
        &prism(&half, 0.0, 0.026, 0.02),
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.5) * Quat::from_rotation_x(-0.12),
            Vec3::new(0.16, 0.05, -0.12),
        ),
    );
    wood.turned(
        &[
            (0.028, -0.44),
            (0.04, -0.42),
            (0.032, -0.38),
            (0.05, -0.32),
            (0.036, -0.24),
            (0.062, -0.12),
            (0.075, -0.03),
            (0.06, 0.0),
        ],
        18,
        Vec3::new(-0.42, 0.075, 0.5),
        Quat::from_rotation_y(0.35) * Quat::from_rotation_z(1.5),
    );
    // The rim, in three pieces.
    for (x, z, yaw, long) in [
        (-0.7_f32, -0.1_f32, 0.2_f32, 0.8_f32),
        (0.62, 0.38, -0.5, 0.6),
        (0.2, 0.55, 1.4, 0.5),
    ] {
        wood.block(
            Vec3::new(0.03, 0.24, long),
            0.008,
            Vec3::new(x, 0.12, z),
            Quat::from_rotation_y(yaw) * Quat::from_rotation_z(0.3),
        );
    }
    let mut green = Parts::new();
    for (k, (x, y, z, wide, long)) in [
        (-0.75_f32, 0.62_f32, 0.42_f32, 0.8_f32, 1.0_f32),
        (0.5, 0.12, 0.66, 0.9, 0.9),
        (0.05, 0.98, 0.05, 0.7, 0.8),
    ]
    .into_iter()
    .enumerate()
    {
        ivy(
            &mut green,
            Vec3::new(x, y, z),
            Vec3::X * wide,
            Vec3::Z,
            long,
            k as u32 + 60,
        );
    }
    // The red is still there where no sun gets to it.
    let faded = plain(0x4c1512, 0.62, 0.0);
    vec![
        iron.spawn(scene, stuff.metal(0x7a5636, 0.6), "wreck-iron", at),
        wood.spawn(scene, faded, "wreck-wood", at),
        green.spawn(scene, skins.of(Skin::Ivy).0, "wreck-ivy", at),
    ]
}
