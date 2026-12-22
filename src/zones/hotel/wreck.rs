//! What ninety years have left of a grand piano on the safe it fell on. It has slid down over the
//! front: the iron frame stands on the mattresses and leans on the safe, the keyboard hangs over the
//! edge, the strings have let go, and ivy has it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::furniture::ivy;
use super::kit::{Skin, Skins, hash};
use super::piano::{frame, outline, prism};
use super::plan::{SAFE, SAFE_TOP};
use super::state::SINKS;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Builds it, in the space of the middle of the safe's foot, `z` out of its front. It is there
/// today, once the piano has landed.
pub fn build(scene: &mut Scene, stuff: &Stuff, skins: &Skins) -> Vec<NodeId> {
    let at = Pose3::new(SAFE.with_y(0.0), Quat::IDENTITY);
    let top = SAFE_TOP - SINKS;
    // The keyboard over the edge, lower on the right.
    let bed = Mat4::from_rotation_translation(
        Quat::from_rotation_z(-0.13) * Quat::from_rotation_y(-0.12) * Quat::from_rotation_x(0.42),
        v(0.42, top + 0.07, 0.03),
    );
    // The red is still there where no sun gets to it.
    let faded = plain(0x5a1712, 0.62, 0.0);
    vec![
        iron(top).spawn(scene, stuff.metal(0x7a5636, 0.6), "wreck-iron", at),
        wood(top, bed).spawn(scene, faded, "wreck-wood", at),
        keys(bed).spawn(scene, plain(0xcfc4a4, 0.55, 0.0), "wreck-keys", at),
        green(top).spawn(scene, skins.of(Skin::Ivy).0, "wreck-ivy", at),
    ]
}

fn iron(top: f32) -> Parts {
    let mut bare = Parts::new();
    frame(&mut bare, 8);
    let mut iron = Parts::new();
    // On its front edge on the mattresses, beside the door, its back against the corner.
    iron.add(
        &bare.mesh(),
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.42) * Quat::from_rotation_x(1.24) * Quat::from_rotation_y(0.10),
            v(-1.46, 0.52, 0.02),
        ),
    );
    // Strings that let go: they run out over the edge, hang, and curl up at their ends. Those over
    // the doorway stay above it.
    for k in 0..17_u32 {
        let h = |s: u32| hash(k, 2300 + s);
        let x = -1.08 + 0.135 * k as f32 + 0.05 * h(1);
        let over_door = 0.62 * (1.0 - (x / 0.93).powi(2)).max(0.0).sqrt();
        let long = (0.5 + 1.1 * h(2)).min(1.35 - over_door * 1.35);
        let curl = 0.03 + 0.05 * h(3);
        let line: Vec<Vec3> = (0..=18_u8)
            .map(|j| {
                let t = f32::from(j) / 18.0;
                let wind = ((t - 0.45) / 0.55).max(0.0);
                let a = wind * wind * (8.0 + 7.0 * h(4)) + h(5) * TAU;
                let r = curl * wind.sqrt();
                let out = 0.05 + 0.10 * (t * PI).sin();
                v(
                    x + a.cos() * r + 0.08 * (h(6) - 0.5) * t,
                    top + 0.07 - long * t,
                    -0.25 * (1.0 - (t * 6.0).min(1.0)) + out + a.sin() * r,
                )
            })
            .collect();
        iron.bent(&line, 0.0036, 5);
    }
    // Two of its castors.
    for (at, turn) in [
        (v(-0.98, 0.035, 1.55), 0.4_f32),
        (v(1.62, 0.035, 1.25), 2.0),
    ] {
        let way = Quat::from_rotation_y(turn) * Vec3::X * 0.016;
        iron.rod(at - way, at + way, 0.036, 20);
    }
    // The pedals.
    for k in 0..3_u8 {
        let x = -1.72 + 0.085 * f32::from(k);
        iron.rod(v(x, 0.05, 1.18), v(x + 0.02, 0.025, 1.40), 0.012, 8);
    }
    iron
}

fn wood(top: f32, bed: Mat4) -> Parts {
    let mut wood = Parts::new();
    // Half the lid, over the edge like a tongue.
    wood.add(
        &prism(&outline(0.1), 0.0, 0.026, 0.02),
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.22) * Quat::from_rotation_z(0.06) * Quat::from_rotation_x(0.5),
            v(-0.52, top + 0.045, 0.02),
        ),
    );
    // The bed of the keys and the lip in front of it.
    let mut board = Parts::new();
    board
        .block(
            v(1.36, 0.045, 0.30),
            0.008,
            v(0.0, -0.03, 0.0),
            Quat::IDENTITY,
        )
        .block(
            v(1.36, 0.075, 0.03),
            0.008,
            v(0.0, -0.01, 0.165),
            Quat::IDENTITY,
        )
        .block(
            v(0.05, 0.16, 0.34),
            0.012,
            v(0.70, 0.02, 0.0),
            Quat::IDENTITY,
        );
    wood.add(&board.mesh(), bed);
    // A leg on the floor and one that still holds up the back of the lid.
    let leg = [
        (0.028, -0.60),
        (0.04, -0.57),
        (0.032, -0.52),
        (0.05, -0.44),
        (0.036, -0.34),
        (0.062, -0.17),
        (0.075, -0.05),
        (0.06, 0.0),
    ];
    for (at, turn) in [
        (
            v(-1.0, 0.078, 1.32),
            Quat::from_rotation_y(-0.5) * Quat::from_rotation_z(-1.53),
        ),
        (
            v(-0.05, top + 0.075, -0.55),
            Quat::from_rotation_y(0.2) * Quat::from_rotation_z(1.5),
        ),
    ] {
        wood.turned(&leg, 22, at, turn);
    }
    // The rim: what is on top, and the curved side against the wall.
    for (at, yaw, roll, long) in [
        (v(-0.95, top + 0.12, -0.35), 0.2_f32, 0.3_f32, 0.8_f32),
        (v(0.85, top + 0.12, -0.42), -0.5, 0.2, 0.6),
        (v(-1.98, 0.36, 0.62), 0.25, -0.35, 0.75),
    ] {
        wood.block(
            v(0.03, 0.26, long),
            0.008,
            at,
            Quat::from_rotation_y(yaw) * Quat::from_rotation_z(roll),
        );
    }
    wood
}

fn keys(bed: Mat4) -> Parts {
    let mut keys = Parts::new();
    let key = v(0.021, 0.018, 0.145);
    for k in 0..52_u32 {
        let h = |s: u32| hash(k, 2400 + s);
        let x = -0.65 + 1.3 * k as f32 / 51.0;
        // Most are where they were; some hang, some are gone.
        let gone = h(1) > 0.86;
        let hangs = h(2) > 0.62;
        if !gone {
            let droop = if hangs {
                0.15 + 0.5 * h(3)
            } else {
                0.03 * h(3)
            };
            let turn = Quat::from_rotation_y((h(4) - 0.5) * 0.06 * (1.0 + 4.0 * droop))
                * Quat::from_rotation_x(droop);
            let own = v(x, 0.012, 0.0) + turn * v(0.0, 0.0, 0.075);
            let mut one = Parts::new();
            one.block(key, 0.002, own, turn);
            keys.add(&one.mesh(), bed);
        }
    }
    // The rest lie on the mattresses and on the floor, up to the door.
    for k in 0..46_u32 {
        let h = |s: u32| hash(k, 2460 + s);
        let (x, z) = (-1.9 + 3.6 * h(1), 0.1 + 2.0 * h(2).powf(1.4));
        // On the upper mattress, on the lower one, or down.
        let high = if x.abs() < 1.3 && z < 0.42 {
            0.355
        } else if x.abs() < 1.42 && z < 0.60 {
            0.205
        } else if x.abs() < 1.6 && z < 0.85 {
            continue;
        } else {
            0.012
        };
        keys.block(
            key,
            0.002,
            v(x, high, z),
            Quat::from_rotation_y(h(3) * PI) * Quat::from_rotation_z((h(4) - 0.5) * 0.3),
        );
    }
    keys
}

fn green(top: f32) -> Parts {
    let mut green = Parts::new();
    for (k, (at, wide, long)) in [
        (v(-1.62, 1.42, 0.12), 0.7_f32, 1.0_f32),
        (v(-0.62, top + 0.02, 0.36), 0.7, 0.45),
        (v(0.9, top - 0.03, 0.14), 0.5, 1.1),
        (v(-1.0, top + 0.05, 0.05), 0.4, 0.9),
    ]
    .into_iter()
    .enumerate()
    {
        ivy(&mut green, at, Vec3::X * wide, Vec3::Z, long, k as u32 + 60);
    }
    green
}
