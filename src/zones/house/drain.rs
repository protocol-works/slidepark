//! The ball gives its colour away. One has to see that: it runs across to whatever gets it, drop by
//! drop, and what is left in the hand is grey, however much colour there is around it.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::rig::{BAGS, DOOR};
use super::state::{BALL, SPOT_BAGS, SPOT_DOOR};
use crate::interact::film::{Acts, Facts, Leak, Year};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zones::cinema::{hash, shash};

/// Drops of colour, and seconds one is on its way and the last sets out after the first.
const DROPS: usize = 34;
const FLIES: f32 = 0.75;
const TRAIN: f32 = 0.55;
/// What is left in the grey ball: seconds from one try to the next, how many drops get as far as its
/// valve, and where that is.
const TRIES: f32 = 2.6;
const LAST: usize = 7;
const VALVE: f32 = 0.205;

/// How much of its colour the ball has lost.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drain {
    /// Whether it had colour of its own when last seen, in 1936.
    had: Option<bool>,
    /// How grey it is, `0.0..=1.0`.
    pub grey: f32,
    /// Colour on its way: since when, from where and to where.
    stream: Option<(f32, Vec3, Vec3)>,
    /// Seconds it has been without, and where it is.
    empty: f32,
    ball: Option<Pose3>,
}

impl Drain {
    /// How much of a last bit of colour there is at the valve of the empty ball, `0.0..=1.0`: it comes
    /// up, trembles and dies again.
    fn tries(&self) -> f32 {
        let t = self.empty - 0.9;
        if t < 0.0 || self.grey < 0.8 {
            return 0.0;
        }
        let k = (t / TRIES).fract();
        let swell = (k / 0.22).min(1.0) * (1.0 - (k - 0.3) / 0.28).clamp(0.0, 1.0);
        swell * (0.82 + 0.18 * (t * 38.0).sin())
    }

    /// Moves on by `dt`.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let ball = facts.items.get(BALL).map(|ball| ball.pose.position);
        let tint = facts.tints.get(BALL).filter(|t| t.year == Year::Film);
        let (Some(at), Some(tint), Year::Film) = (ball, tint, facts.year) else {
            *self = Self::default();
            return;
        };
        self.grey = 1.0 - tint.shown;
        self.empty = if tint.colour { 0.0 } else { self.empty + dt };
        self.ball = facts.items.get(BALL).map(|ball| ball.pose);
        let tries = self.tries();
        if let Some(ball) = self.ball.filter(|_| tries > 0.0) {
            let valve = ball.position + ball.rotation * Vec3::Y * VALVE;
            acts.leaks.push(Leak::new(valve, 0.34).with_strength(tries));
        }
        if self.had == Some(!tint.colour) {
            // Whichever is nearer to where it is.
            let given = |spot: usize| facts.given.get(spot) == Some(&true);
            let door = given(SPOT_DOOR) && (!given(SPOT_BAGS) || at.distance(DOOR) < 2.0);
            let other = if door { DOOR } else { BAGS };
            if tint.colour {
                self.stream = Some((0.0, other, at));
                acts.cue("colour-back", at, 0.7);
            } else {
                self.stream = Some((0.0, at, other));
                acts.cue("ball-drains", at, 0.9);
            }
        }
        self.had = Some(tint.colour);
        self.stream = self.stream.and_then(|(t, from, to)| {
            let t = t + dt;
            let middle = ((t - 0.5 * TRAIN) / FLIES).clamp(0.0, 1.0);
            // Drops of colour are in colour.
            let leak = Leak::new(way(from, to, middle), 0.75);
            acts.leaks.push(leak.with_strength(1.0 - middle * 0.5));
            (t < FLIES + TRAIN).then_some((t, from, to))
        });
    }
}

/// A place on the way from `from` to `to`.
fn way(from: Vec3, to: Vec3, k: f32) -> Vec3 {
    from.lerp(to, k * k * (3.0 - 2.0 * k)) + Vec3::Y * (0.28 * 4.0 * k * (1.0 - k))
}

/// What of it is to be seen.
pub struct Drops {
    node: NodeId,
    /// The parts of the ball, each with its colour and with the grey of that.
    ball: Vec<(NodeId, [f32; 3], [f32; 3])>,
}

impl Drops {
    /// Makes it for the ball with these `parts`.
    pub fn build(scene: &mut Scene, parts: &[NodeId]) -> Self {
        let mut drop = Parts::new();
        drop.bead(1.0, Vec3::ZERO, Quat::IDENTITY);
        let look = StandardMaterial::from_hex(0xffffff)
            .with_roughness(0.18)
            .with_clearcoat(1.0, 0.1)
            .with_rim(0.0);
        let mut mesh = InstancedMesh::new(Geometry::custom(drop.mesh()), look, DROPS)
            .with_name("colour-drops")
            .with_cast_shadow(false)
            .with_pickable(false)
            .with_frustum_culled(false);
        for slot in 0..DROPS {
            let hex = [0xd0281a, 0xe8ac24, 0xf2ece0, 0xd0281a][slot % 4];
            mesh.set_color_at(slot, StandardMaterial::from_hex(hex).color);
        }
        let node = scene.add_instanced_mesh(mesh);
        let ball = (parts.iter())
            .filter_map(|node| {
                let own = scene.material_mut(*node)?.color;
                let grey = 0.2126 * own[0] + 0.7152 * own[1] + 0.0722 * own[2];
                // A little of the difference between its panels stays.
                Some((*node, own, [0.06 + grey * 0.8; 3]))
            })
            .collect();
        Self { node, ball }
    }

    /// Draws it.
    pub fn draw(&self, scene: &mut Scene, drain: &Drain) {
        let tries = drain.tries();
        let grey = drain.grey * (1.0 - 0.30 * tries);
        for (node, own, pale) in &self.ball {
            if let Some(look) = scene.material_mut(*node) {
                look.color = std::array::from_fn(|k| own[k] + (pale[k] - own[k]) * grey);
            }
        }
        scene.set_visible(self.node, drain.stream.is_some() || tries > 0.0);
        if let (None, Some(ball), Some(mesh)) = (
            drain.stream,
            drain.ball.filter(|_| tries > 0.0),
            scene.instanced_mesh_mut(self.node),
        ) {
            // They well up round the valve, and sink back.
            mesh.refit_matrices(|slot, matrix| {
                let id = slot as u32;
                let turn = slot as f32 * 2.4;
                let out = 0.012 + 0.030 * hash(id, 94);
                let own = Vec3::new(out * turn.cos(), 0.0, out * turn.sin()) * tries;
                let size = if slot < LAST {
                    (0.006 + 0.007 * hash(id, 95)) * tries
                } else {
                    1e-4
                };
                let up = Vec3::Y * (VALVE + 0.004 + 0.022 * hash(id, 96) * tries);
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat(size.max(1e-4)),
                    Quat::IDENTITY,
                    ball.position + ball.rotation * (own + up),
                );
            });
            return;
        }
        let (Some((t, from, to)), Some(mesh)) = (drain.stream, scene.instanced_mesh_mut(self.node))
        else {
            return;
        };
        let along = (to - from).normalize_or(Vec3::X);
        let side = along.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = side.cross(along);
        mesh.refit_matrices(|slot, matrix| {
            let id = slot as u32;
            let late = TRAIN * slot as f32 / DROPS as f32;
            let k = ((t - late) / FLIES).clamp(0.0, 1.0);
            // They come off the whole of it, swirl, and go in at one place.
            let turn = hash(id, 91) * TAU + k * 5.0;
            let wide = 0.17 * (1.0 - k).powf(0.7) + 0.05 * (k * 3.1).sin();
            let off = (side * turn.cos() + up * turn.sin()) * wide;
            let size =
                (0.011 + 0.012 * hash(id, 92)) * (k * 12.0).min(1.0) * ((1.0 - k) * 9.0).min(1.0);
            let stretch = Vec3::new(1.0, 1.0, 1.0 + 1.6 * (k * 3.1).sin());
            *matrix = Mat4::from_scale_rotation_translation(
                stretch * size.max(1e-4),
                Quat::from_rotation_arc(Vec3::Z, along) * Quat::from_rotation_z(shash(id, 93)),
                way(from, to, k) + off,
            );
        });
    }
}
