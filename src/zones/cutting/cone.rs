//! An ice cream that falls out of its cone, at the foot of the slide. Wound back it jumps in again.

use std::f32::consts::PI;

use relic::prelude::*;

use super::mats::{STILL, Works, place};
use super::plan::{Bay, ease};
use super::state::Cutting;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;

/// Where the cone is held, and by when it is empty and let go of.
pub const HELD: Vec3 = Vec3::new(6.22, 1.10, -2.12);
pub const TIPS: f32 = 5.5;
pub const LET_GO: f32 = 5.9;
/// How high the cone is, and how large the ice cream on it.
const HIGH: f32 = 0.13;
const SCOOP: f32 = 0.036;
/// How hard things fall, in metres per second squared.
const PULL: f32 = 9.8;

/// The nodes that move.
#[derive(Clone, Copy, Debug)]
pub struct Cone {
    wafer: NodeId,
    scoops: [NodeId; 2],
}

/// Where the cone is at `t`: its upper edge.
fn wafer(t: f32) -> Pose3 {
    let s = (t - LET_GO).max(0.0);
    let down = (0.5 * PULL * s * s).min(HELD.y - 0.03);
    let k = down / (HELD.y - 0.03);
    // It tips slowly until what is on it goes.
    let leans = 0.75 * ease(t, TIPS - 1.4, TIPS) * (1.0 - k) + 0.5 * PI * k;
    Pose3::new(
        HELD + Vec3::new(0.10 * k, -down, 0.05 * k),
        Quat::from_rotation_x(leans),
    )
}

/// Where scoop `index` is at `t`, and how flat it lies.
fn scoop(index: usize, t: f32) -> (Vec3, f32) {
    let own = index as f32;
    let up = |t: f32| {
        let cone = wafer(t);
        cone.position + cone.rotation * Vec3::Y * (SCOOP * (0.5 + 1.35 * own))
    };
    let goes = TIPS + 0.10 * (1.0 - own);
    if t <= goes {
        return (up(t), 0.0);
    }
    let from = up(goes);
    let s = t - goes;
    let lies = 0.006 + 0.012 * own;
    let down = 0.5 * PULL * s * s;
    let long = (2.0 * (from.y - lies) / PULL).sqrt();
    let at = from + Vec3::new(0.03 * own, 0.0, 0.22) * s.min(long);
    let flat = ease(s, long - 0.01, long + 0.16);
    (at.with_y((from.y - down).max(lies)), flat)
}

/// Builds it.
pub fn build(works: &mut Works<'_>) -> Cone {
    let m = works.m;
    let mut cone = Parts::new();
    cone.turned(
        &[
            (0.0, -HIGH),
            (0.006, -HIGH),
            (0.030, -0.012),
            (0.034, -0.012),
            (0.034, 0.004),
            (0.029, 0.004),
            (0.0, -0.05),
        ],
        20,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let crisp = m.canvas.with_color_hex(0xd79a4a).with_roughness(0.8);
    let wafer = works.mover(cone, crisp, "cutting-wafer", HELD);
    let scoops = [0xf6d9c0, 0xe58a8a].map(|colour| {
        let mut ball = Parts::new();
        ball.egg(Vec3::splat(SCOOP), Vec3::ZERO, Quat::IDENTITY);
        let cold = m.white.with_color_hex(colour).with_roughness(0.4);
        works.mover(ball, cold, "cutting-scoop", STILL.position)
    });
    Cone { wafer, scoops }
}

impl Cone {
    /// Draws it as `room` has it.
    pub fn draw(&self, scene: &mut Scene, room: &Cutting) {
        let t = room.shown(Bay::Tower);
        place(scene, self.wafer, wafer(t));
        for (index, node) in self.scoops.into_iter().enumerate() {
            let (at, flat) = scoop(index, t);
            if let Some(shape) = scene.transform_mut(node) {
                shape.position = at;
                shape.scale = Vec3::new(1.0 + 1.5 * flat, 1.0 - 0.72 * flat, 1.0 + 1.2 * flat);
            }
        }
    }
}
