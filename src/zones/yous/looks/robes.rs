//! Bathrobes with nobody in them, for now of a few simple shapes: everybody the player has been, on any
//! wall, the one in the mirror, and the player's own cuff.

use std::f32::consts::PI;

use relic::core::color::{hex_rgb, srgb_to_linear};
use relic::prelude::*;

use crate::interact::kit::{Parts, plain};
use crate::zones::yous::finale::AT_LAST;

/// Most robes at once.
const MOST: usize = AT_LAST + 6;
/// Where the shoulders are, for somebody at the origin who looks along `-Z`.
const SHOULDER: Vec3 = Vec3::new(0.19, 1.36, 0.0);

/// One robe and how it stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figure {
    /// Its feet.
    pub at: Vec3,
    /// Its own upright frame, looking along `-Z`, in the room.
    pub turn: Quat,
    /// How far it has walked, in metres, and whether it does so now, `0.0..=1.0`.
    pub walked: f32,
    pub walks: f32,
    /// Where its hands are, right and left, in its own frame.
    pub hands: [Vec3; 2],
    /// How far the collar is turned from the way it stands, in radians.
    pub looks: f32,
    /// Its colour, sRGB, and how large it is.
    pub colour: u32,
    pub size: f32,
}

/// Hands that hang.
pub const HANGS: [Vec3; 2] = [Vec3::new(0.29, 0.86, -0.06), Vec3::new(-0.29, 0.86, -0.06)];

impl Figure {
    /// Somebody who stands there and does nothing.
    pub fn new(at: Vec3, turn: Quat, colour: u32) -> Self {
        Self {
            at,
            turn,
            walked: 0.0,
            walks: 0.0,
            hands: HANGS,
            looks: 0.0,
            colour,
            size: 1.0,
        }
    }

    /// A place in the room in its own frame.
    pub fn own(&self, at: Vec3) -> Vec3 {
        self.turn.inverse() * (at - self.at)
    }
}

/// Everybody's bodies, collars, sleeves and slippers, one mesh each.
pub struct Robes {
    body: NodeId,
    collar: NodeId,
    sleeve: NodeId,
    cuff: NodeId,
    slipper: NodeId,
}

/// Where whoever is not there is: too small to be seen.
const NOWHERE: Mat4 = Mat4::from_cols_array(&[
    1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, 0.0, 0.0, 1e-4, 0.0, 0.0, -40.0, 0.0, 1.0,
]);

impl Robes {
    /// All of them under `room`.
    pub fn new(scene: &mut Scene, room: NodeId) -> Self {
        let up = Quat::IDENTITY;
        let mut body = Parts::new();
        body.turned(
            &[
                (0.27, 0.16),
                (0.255, 0.45),
                (0.215, 0.80),
                (0.185, 1.0),
                (0.19, 1.18),
                (0.20, 1.32),
                (0.13, 1.44),
                (0.075, 1.47),
                (0.065, 1.42),
            ],
            22,
            Vec3::ZERO,
            up,
        );
        // The belt, and the edge of the cloth that says where the front is.
        body.ring(Vec3::Y * 0.98, Vec3::Y, 0.19, 0.022);
        let mut collar = Parts::new();
        collar.ring(
            Vec3::new(0.0, 1.45, -0.01),
            Vec3::new(0.0, 1.0, 0.34).normalize(),
            0.105,
            0.036,
        );
        for side in [-1.0_f32, 1.0] {
            collar.bent(
                &[
                    Vec3::new(side * 0.09, 1.43, -0.07),
                    Vec3::new(side * 0.07, 1.25, -0.19),
                    Vec3::new(side * 0.01, 1.04, -0.2),
                ],
                0.03,
                8,
            );
        }
        let mut sleeve = Parts::new();
        sleeve.turned(&[(0.075, 0.0), (0.085, 0.5), (0.105, 1.0), (0.085, 0.97)], 16, Vec3::ZERO, up);
        let mut cuff = Parts::new();
        cuff.ring(Vec3::ZERO, Vec3::Y, 0.1, 0.022);
        let mut slipper = Parts::new();
        slipper.egg(Vec3::new(0.055, 0.045, 0.13), Vec3::Y * 0.045, up);
        let mut add = |parts: Parts, hex: u32, count: usize, name: &str| {
            let geometry = Geometry::custom(parts.mesh());
            let mesh = InstancedMesh::new(geometry, plain(hex, 0.95, 0.0).with_double_sided(true), count)
                .with_name(name)
                .with_pickable(false)
                .with_frustum_culled(false);
            scene.add_instanced_mesh_to(room, mesh)
        };
        Self {
            body: add(body, 0xffffff, MOST, "robe"),
            collar: add(collar, 0xf6f1e6, MOST, "robe-collar"),
            sleeve: add(sleeve, 0xffffff, MOST * 2 + 1, "robe-sleeve"),
            cuff: add(cuff, 0xf6f1e6, MOST * 2 + 1, "robe-cuff"),
            slipper: add(slipper, 0xf6f1e6, MOST * 2, "robe-slipper"),
        }
    }

    /// Draws `all`, and the player's own sleeve from the first to the second place of `own`.
    pub fn show(&self, scene: &mut Scene, all: &[Figure], own: ([Vec3; 2], u32)) {
        let frame = |figure: &Figure| {
            let swing = (figure.walked * 4.2).sin() * 0.035 * figure.walks;
            let bob = (figure.walked * 8.4).cos().abs() * 0.03 * figure.walks;
            Mat4::from_scale_rotation_translation(
                Vec3::splat(figure.size),
                figure.turn * Quat::from_rotation_z(swing),
                figure.at + figure.turn * Vec3::Y * bob,
            )
        };
        let tint = |hex: u32| srgb_to_linear(hex_rgb(hex));
        // Only as many as there are.
        let all = &all[..all.len().min(MOST)];
        let one = all.len().max(1);
        for (node, count) in [
            (self.body, one),
            (self.collar, one),
            (self.sleeve, 1 + all.len() * 2),
            (self.cuff, 1 + all.len() * 2),
            (self.slipper, one * 2),
        ] {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.set_instance_count(count);
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.body) {
            mesh.refit_matrices(|i, m| *m = all.get(i).map_or(NOWHERE, frame));
            for (i, figure) in all.iter().enumerate() {
                mesh.set_color_at(i, tint(figure.colour));
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.collar) {
            mesh.refit_matrices(|i, m| {
                *m = all.get(i).map_or(NOWHERE, |figure| {
                    frame(figure) * Mat4::from_rotation_y(figure.looks)
                });
            });
        }
        // The player's own, and then everybody's right and left.
        let sleeves = |i: usize| {
            let Some(i) = i.checked_sub(1) else {
                return Some((Mat4::IDENTITY, own.0[0], own.0[1], own.1));
            };
            let figure = all.get(i / 2)?;
            let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
            let shoulder = SHOULDER * Vec3::new(side, 1.0, 1.0);
            Some((frame(figure), shoulder, figure.hands[i % 2], figure.colour))
        };
        let along = |from: Vec3, to: Vec3| {
            let way = to - from;
            let turn = Quat::from_rotation_arc(Vec3::Y, way.normalize_or(Vec3::NEG_Y));
            (turn, way.length())
        };
        if let Some(mesh) = scene.instanced_mesh_mut(self.sleeve) {
            mesh.refit_matrices(|i, m| {
                *m = sleeves(i).map_or(NOWHERE, |(frame, from, to, _)| {
                    let (turn, long) = along(from, to);
                    frame
                        * Mat4::from_scale_rotation_translation(Vec3::new(1.0, long, 1.0), turn, from)
                });
            });
            for i in 0..=all.len() * 2 {
                if let Some((.., colour)) = sleeves(i) {
                    mesh.set_color_at(i, tint(colour));
                }
            }
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.cuff) {
            mesh.refit_matrices(|i, m| {
                *m = sleeves(i).map_or(NOWHERE, |(frame, from, to, _)| {
                    let (turn, _) = along(from, to);
                    frame * Mat4::from_rotation_translation(turn, to)
                });
            });
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.slipper) {
            mesh.refit_matrices(|i, m| {
                *m = all.get(i / 2).map_or(NOWHERE, |figure| {
                    let side = if i.is_multiple_of(2) { 1.0 } else { -1.0 };
                    let step = (figure.walked * 4.2 + if side > 0.0 { 0.0 } else { PI }).sin();
                    let off = Vec3::new(
                        0.09 * side,
                        (step * 0.08 * figure.walks).max(0.0),
                        -0.05 - step * 0.2 * figure.walks,
                    );
                    Mat4::from_scale_rotation_translation(
                        Vec3::splat(figure.size),
                        figure.turn,
                        figure.at,
                    ) * Mat4::from_translation(off)
                });
            });
        }
    }
}
