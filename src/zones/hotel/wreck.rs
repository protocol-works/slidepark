//! What ninety years have left of a grand piano on the safe it fell on. It has slid down over the
//! front: the iron frame stands on the mattresses and leans on the safe, the keyboard hangs over the
//! edge, the strings have let go, and ivy has it.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::fall::smooth;
use super::furniture::ivy;
use super::kit::{Skin, Skins, hash};
use super::piano::{outline, prism};
use super::plan::{SAFE, SAFE_TOP};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;

fn v(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

/// Builds it, in the space of the middle of the safe's foot, `z` out of its front. It is there
/// today, once the piano has landed.
pub fn build(
    scene: &mut Scene,
    stuff: &Stuff,
    skins: &Skins,
    lacquer: StandardMaterial,
) -> Vec<NodeId> {
    let at = Pose3::new(SAFE.with_y(0.0), Quat::IDENTITY);
    let top = SAFE_TOP;
    // The keyboard over the edge, lower on the right.
    let bed = Mat4::from_rotation_translation(
        Quat::from_rotation_z(-0.13) * Quat::from_rotation_y(-0.12) * Quat::from_rotation_x(0.85),
        v(0.38, top + 0.09, 0.09),
    );
    let [ivory, black] = keys(bed);
    vec![
        iron(top).spawn(scene, stuff.metal(0x9a7440, 0.45), "wreck-iron", at),
        wood(top, bed).spawn(scene, lacquer, "wreck-wood", at),
        ivory.spawn(scene, plain(0xb9ac88, 0.5, 0.0), "wreck-keys", at),
        black.spawn(scene, plain(0x14100e, 0.45, 0.0), "wreck-keys-black", at),
        green(top).spawn(scene, skins.of(Skin::Ivy).0, "wreck-ivy", at),
    ]
}

fn iron(top: f32) -> Parts {
    let mut iron = Parts::new();
    // The frame on its front edge on the mattresses, beside the door, its back against the corner:
    // a harp now, for there is nothing left behind the strings.
    let mut harp = Parts::new();
    let front = 0.27;
    let mut rim: Vec<Vec3> = (outline(front).iter()).map(|p| v(p.x, 0.0, p.y)).collect();
    rim.push(rim[0]);
    harp.bent(&rim, 0.024, 8);
    harp.block(
        v(1.44, 0.03, 0.13),
        0.01,
        v(0.0, 0.0, front - 0.06),
        Quat::IDENTITY,
    );
    let tail = |x: f32| -0.66 + 0.80 * smooth((x + 0.1) / 0.8);
    for k in 0..5_u8 {
        let x = -0.56 + 0.26 * f32::from(k);
        harp.rod(
            v(x, 0.012, front - 0.06),
            v(x - 0.06, 0.012, tail(x - 0.06) + 0.02),
            0.017,
            8,
        );
    }
    for k in 0..30_u32 {
        let x = -0.64 + 0.043 * k as f32;
        if hash(k, 2280) > 0.7 {
            continue;
        }
        harp.rod(
            v(x, 0.022, front - 0.07),
            v(x - 0.03, 0.022, tail(x - 0.03) + 0.03),
            0.003,
            4,
        );
    }
    iron.add(
        &harp.mesh(),
        Mat4::from_scale_rotation_translation(
            Vec3::splat(1.25),
            Quat::from_rotation_y(0.34)
                * Quat::from_rotation_x(1.27)
                * Quat::from_rotation_z(-0.07),
            v(-1.30, 0.67, 0.30),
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
    // Half the lid, upright at the back.
    wood.add(
        &prism(&outline(0.1), 0.0, 0.026, 0.02),
        Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.16) * Quat::from_rotation_z(0.05) * Quat::from_rotation_x(1.22),
            v(-0.35, top + 0.13, -0.62),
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
        (0.001, -0.605),
        (0.028, -0.60),
        (0.04, -0.57),
        (0.032, -0.52),
        (0.05, -0.44),
        (0.036, -0.34),
        (0.062, -0.17),
        (0.075, -0.05),
        (0.06, 0.0),
        (0.02, 0.025),
        (0.001, 0.01),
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

/// What is left of the keys, the ivory ones and the black.
fn keys(bed: Mat4) -> [Parts; 2] {
    let (mut keys, mut black) = (Parts::new(), Parts::new());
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
        // A black one between two of them, but for two gaps in every seven.
        if ![2, 6].contains(&(k % 7)) && h(6) < 0.84 && k < 51 {
            let turn = Quat::from_rotation_x(if h(7) > 0.7 { 0.3 * h(8) } else { 0.0 });
            let mut one = Parts::new();
            one.block(
                v(0.012, 0.02, 0.095),
                0.002,
                v(x + 0.0127, 0.028, 0.0) + turn * v(0.0, 0.0, 0.048),
                turn,
            );
            black.add(&one.mesh(), bed);
        }
    }
    // The rest lie on the mattresses and on the floor, up to the door.
    for k in 0..46_u32 {
        let h = |s: u32| hash(k, 2460 + s);
        let (x, z) = (-1.9 + 3.6 * h(1), 0.1 + 2.0 * h(2).powf(1.4));
        // On the upper mattress, on the lower one, or down.
        let high = if x.abs() < 1.3 && z < 0.42 {
            0.345
        } else if x.abs() < 1.42 && z < 0.60 {
            0.24
        } else if x.abs() < 1.6 && z < 0.85 {
            continue;
        } else {
            0.012
        };
        let (into, size) = if k % 3 == 1 {
            (&mut black, v(0.013, 0.02, 0.095))
        } else {
            (&mut keys, key)
        };
        into.block(
            size,
            0.002,
            v(x, high, z),
            Quat::from_rotation_y(h(3) * PI) * Quat::from_rotation_z((h(4) - 0.5) * 0.3),
        );
    }
    [keys, black]
}

fn green(top: f32) -> Parts {
    let mut green = Parts::new();
    for (k, (at, wide, long)) in [
        (v(-1.62, 1.38, 0.10), 0.45_f32, 0.8_f32),
        (v(-0.75, top + 0.02, 0.06), 0.6, 0.4),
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
