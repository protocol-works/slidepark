//! What thirty years have let go of, there today only: the tiles that came off the walls (see
//! [`super::broken`]), a lane rope hung slack over the coping, and the last of the bunting.

use relic::prelude::*;

use super::{Mats, VAULT, WATER_Y, broken};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::Stuff;

pub(super) const NO_SHADOW: [&str; 5] = [
    "tiles-fallen",
    "tile-crumbs",
    "rope-slack",
    "bunting-old",
    "cord-old",
];

const STILL: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);

/// A number from 0 to 1 that is always the same for the same two.
fn chance(a: usize, b: usize) -> f32 {
    ((a as f32 * 12.9898 + b as f32 * 78.233 + 1.7).sin() * 43_758.547)
        .fract()
        .abs()
}

/// Adds it all.
pub(super) fn build(scene: &mut Scene, mats: &Mats, stuff: &Stuff) -> Vec<Effect> {
    let mut nodes = broken::build(scene, mats);
    nodes.extend(rope(scene, stuff));
    nodes.extend(bunting(scene, stuff));
    nodes
        .into_iter()
        .map(|node| Effect::new(Trigger::Now, 0.0, EffectKind::Show(node)))
        .collect()
}

/// A lane rope gone grey: in a heap on the deck by the steps, over the coping and into the water,
/// with the few floats still on it.
fn rope(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let mut line: Vec<Vec3> = Vec::new();
    // Three loose turns on the deck, none like the last.
    let heap = Vec3::new(-2.55, 0.0, 3.35);
    for k in 0..34 {
        let a = k as f32 * 0.56;
        let r = 0.17 + 0.055 * (a * 0.63).sin() + 0.02 * (a * 1.7).cos();
        let y = 0.011 + 0.0075 * (k as f32 / 11.0) + 0.004 * (a * 2.3).sin().abs();
        line.push(heap + Vec3::new(r * a.cos() * 1.25, y, r * a.sin()));
    }
    // Over the rounded edge, taut under its own weight, and in.
    line.extend(
        [
            [-2.30, 0.014, 3.12],
            [-2.20, 0.013, 2.93],
            [-2.14, 0.016, 2.72],
            [-2.11, 0.016, 2.50],
            [-2.105, 0.010, 2.43],
            [-2.10, -0.02, 2.388],
            [-2.10, -0.06, 2.378],
            [-2.10, -0.16, 2.374],
            [-2.10, WATER_Y, 2.366],
            [-2.10, WATER_Y - 0.16, 2.350],
            [-2.09, WATER_Y - 0.36, 2.345],
        ]
        .map(Vec3::from_array),
    );
    let mut cord = Parts::new();
    cord.bent(&line, 0.0075, 7);
    let mut floats = [Parts::new(), Parts::new()];
    for (n, at) in [4_usize, 5, 6, 12, 13, 21, 22, 27, 36, 37, 42]
        .into_iter()
        .enumerate()
    {
        let (a, b) = (line[at], line[at + 1]);
        let way = (b - a).normalize_or(Vec3::X);
        let turn = Quat::from_rotation_arc(Vec3::Y, way);
        // On the deck it lies on its rim.
        let lift = if at < 36 { 0.036 } else { 0.0 };
        floats[n % 2].turned(
            &[
                (0.011, -0.040),
                (0.033, -0.039),
                (0.043, -0.031),
                (0.045, 0.0),
                (0.043, 0.031),
                (0.033, 0.039),
                (0.011, 0.040),
            ],
            14,
            a.midpoint(b) + Vec3::Y * lift,
            turn,
        );
    }
    let [pink, grey] = floats;
    vec![
        cord.spawn(scene, stuff.matt(0x8d8672), "rope-slack", STILL),
        pink.spawn(scene, stuff.matt(0xb08479), "rope-slack", STILL),
        grey.spawn(scene, stuff.matt(0xb9b4a3), "rope-slack", STILL),
    ]
}

/// One string of the bunting of 1988, with one end down: it has caught on the next rib and hangs
/// from there, its flags bleached and limp.
fn bunting(scene: &mut Scene, stuff: &Stuff) -> Vec<NodeId> {
    let x = -VAULT.0 + 0.07;
    let (a, b) = (Vec3::new(x, 4.36, 4.3), Vec3::new(x, 4.34, 1.8));
    let mut line: Vec<Vec3> = (0..=14)
        .map(|k| {
            let t = k as f32 / 14.0;
            a.lerp(b, t) - Vec3::Y * (0.78 * 4.0 * t * (1.0 - t))
        })
        .collect();
    let end = [
        (0.02, 0.12),
        (0.03, 0.4),
        (0.02, 0.75),
        (0.035, 1.05),
        (0.03, 1.32),
    ];
    line.extend(end.map(|(out, down)| b + Vec3::new(out, -down, 0.02 * (down * 9.0).sin())));
    let mut cord = Parts::new();
    cord.bent(&line, 0.0035, 6);
    let mut flags = [Parts::new(), Parts::new(), Parts::new()];
    let mut along = 0.0;
    let mut next = 0.16;
    let mut count = 0;
    for pair in line.windows(2) {
        let long = (pair[1] - pair[0]).length();
        while next < along + long {
            let at = pair[0].lerp(pair[1], (next - along) / long.max(1e-4));
            let way = (pair[1] - pair[0]).normalize_or(Vec3::Z);
            let k = count;
            count += 1;
            next += 0.27;
            // Every so often one is gone.
            if chance(k, 3) < 0.22 {
                continue;
            }
            let curl = (chance(k, 5) - 0.5) * 2.4;
            let (wide, tall) = (0.17 - 0.05 * chance(k, 7), 0.24);
            flags[k % 3].sheet(4, 6, |u, v| {
                // A triangle that has folded in on itself and hangs.
                let s = (u - 0.5) * wide * (1.0 - v);
                let fold = curl * v * 0.9;
                let hang =
                    Vec3::NEG_Y * (tall * v) + Vec3::X * (0.035 * (v * 3.0 + curl).sin() * v);
                let side = way * (s * fold.cos())
                    + Vec3::X * (s * fold.sin() + 0.012 * (u * 9.0).sin() * v);
                (at + side + hang, [u, v])
            });
        }
        along += long;
    }
    let cloth = |hex| {
        stuff
            .matt(hex)
            .with_double_sided(true)
            .with_translucency(0.35, hex)
    };
    let [one, two, three] = flags;
    vec![
        cord.spawn(scene, stuff.matt(0x8f8a7c), "cord-old", STILL),
        one.spawn(scene, cloth(0xc2a097), "bunting-old", STILL),
        two.spawn(scene, cloth(0xc9c3ae), "bunting-old", STILL),
        three.spawn(scene, cloth(0x9aabb0), "bunting-old", STILL),
    ]
}
