//! Towers of cloud a long way out, that stand up out of the great cloud and say how large it is: the
//! vapour of `puffs.rs`, forty times as large, in heads that get smaller towards their tops.

use relic::prelude::*;

use super::super::plan::{CLOUD, Puff};
use super::puffs::{self, round};
use super::{hash, unseen};

/// Where they stand, how high they are over the cloud, and how wide for that.
const TOWERS: [(f32, f32, f32, f32); 7] = [
    (120.0, -300.0, 62.0, 0.80),
    (-95.0, -330.0, 88.0, 0.66),
    (330.0, -120.0, 48.0, 0.95),
    (-340.0, -60.0, 70.0, 0.78),
    (300.0, 190.0, 82.0, 0.70),
    (-60.0, 350.0, 58.0, 0.90),
    (-300.0, 230.0, 44.0, 1.00),
];

/// The heads of tower `index`: three that make a broad foot, three that lean on one another over it, and
/// a crown of three small ones, all of it out of the plumb.
fn heads(index: u32, wide: f32) -> [[f32; 4]; 9] {
    let turn = index as f32 * 1.7;
    std::array::from_fn(|k| {
        let roll = |j: u32| hash(index * 23 + k as u32, 1100 + j);
        let a = k as f32 * 2.2 + turn + roll(1);
        let (out, high, size) = match k {
            0..=2 => (0.50 + 0.20 * roll(2), -0.92 + 0.10 * roll(3), 0.50),
            3..=5 => (0.26 + 0.24 * roll(2), -0.62 + 0.13 * k as f32 - 0.39, 0.40),
            _ => (0.10 + 0.24 * roll(2), -0.16 + 0.20 * roll(3), 0.24),
        };
        let lean = (high + 0.9) * 0.28;
        [
            (a.cos() * out + turn.cos() * lean) * wide,
            high,
            (a.sin() * out + turn.sin() * lean) * wide,
            size * (0.92 + 0.22 * roll(4)) * (0.5 + 0.5 * wide),
        ]
    })
}

/// Adds them.
pub fn add(scene: &mut Scene) -> Vec<NodeId> {
    let shape = round();
    (TOWERS.iter().enumerate())
        .map(|(k, (x, z, high, wide))| {
            // It lies in a round that is one and a half times as wide to either side, and half as high up.
            let radius = high * 0.95;
            let puff = Puff {
                at: Vec3::new(*x, CLOUD - 5.0 + radius * 1.02, *z),
                radius,
            };
            let mut look = puffs::vapour(&puff, k as u32);
            look.uniforms[5..14].copy_from_slice(&heads(k as u32, *wide));
            look.uniforms[14] = [44.0, 0.20, 4.0, 0.0];
            let mut mesh = unseen(shape.clone(), look, "cloud-tower");
            mesh.transform = Transform::from_translation(puff.at).with_scale(Vec3::splat(radius));
            scene.add(mesh)
        })
        .collect()
}
