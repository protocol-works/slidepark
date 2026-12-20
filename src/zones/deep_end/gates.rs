//! What stands in the way: the folding gate to the flooded rooms and the two halves of the
//! grating in the slide mouth.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::prelude::*;

use super::slide::BORE;
use super::{ARCH, Baths, MOUTH, ROOM_C};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};

/// Radius of the grating, and how far inside the tube it runs in its slot.
const LEAF: f32 = BORE - 0.006;
pub(super) const SLOT: f32 = 0.06;
/// When the halves start to part, as the last of the water leaves their foot, and how long they take.
const OPENS: (f32, f32) = (22.4, 3.2);
/// Seconds from the sluice until the way into the slide is free.
pub(super) const OPEN: f32 = OPENS.0 + OPENS.1;

/// The gate nobody has the key to, pulled across the last opening.
pub(super) fn lattice(baths: &mut Baths<'_, '_>) {
    let z = ROOM_C.1.0 - 0.2;
    let (half, high, corner) = ARCH;
    let mut iron = Parts::new();
    let top = |x: f32| {
        let over = (x.abs() - (half - corner)).max(0.0);
        high - corner + (corner * corner - over * over).max(0.0).sqrt() - 0.035
    };
    const POSTS: i32 = 14;
    let pitch = (half - 0.045) * 2.0 / POSTS as f32;
    for k in 0..=POSTS {
        let x = -half + 0.045 + pitch * k as f32;
        let post = Vec3::new(0.018, top(x) - 0.05, 0.03);
        iron.cuboid(post, Vec3::new(x, 0.05 + post.y * 0.5, z), Quat::IDENTITY);
        iron.turned(
            &[(0.0, -0.028), (0.016, -0.028), (0.016, 0.0), (0.0, 0.0)],
            12,
            Vec3::new(x, 0.05, z),
            Quat::IDENTITY,
        );
    }
    // Crossed flats between them, riveted where they meet.
    let rise = 0.42;
    for row in 0..5 {
        let y = 0.22 + rise * row as f32;
        for k in 0..POSTS {
            let x = -half + 0.045 + pitch * k as f32;
            for (s, dz) in [(1.0_f32, 0.021), (-1.0, -0.021)] {
                let (y0, y1) = if s > 0.0 {
                    (y, y + rise)
                } else {
                    (y + rise, y)
                };
                let way = Vec3::new(pitch, y1 - y0, 0.0);
                let mid = Vec3::new(x + pitch * 0.5, (y0 + y1) * 0.5, z + dz);
                if mid.y + rise * 0.5 > top(x).min(top(x + pitch)) {
                    continue;
                }
                let turn = Quat::from_rotation_z(way.y.atan2(way.x));
                iron.cuboid(Vec3::new(way.length() + 0.02, 0.016, 0.005), mid, turn);
            }
            for dz in [0.0235_f32, -0.0235] {
                let turn = Quat::from_rotation_x(FRAC_PI_2 * dz.signum());
                iron.turned(
                    &[(0.0075, 0.0), (0.006, 0.0025), (0.0, 0.0035)],
                    8,
                    Vec3::new(x + pitch * 0.5, y + rise * 0.5, z + dz),
                    turn,
                );
            }
        }
    }
    // The channel it runs in, and the lock.
    for s in [-1.0_f32, 1.0] {
        iron.block(
            Vec3::new(half * 2.0, 0.018, 0.012),
            0.003,
            Vec3::new(0.0, 0.009, z + s * 0.026),
            Quat::IDENTITY,
        );
    }
    let mut lock = Parts::new();
    let at = Vec3::new(half - 0.17, 1.06, z + 0.05);
    lock.block(
        Vec3::new(0.075, 0.09, 0.03),
        0.008,
        at - Vec3::Y * 0.06,
        Quat::IDENTITY,
    );
    lock.bent(
        &[
            at + Vec3::new(-0.024, -0.03, 0.0),
            at + Vec3::new(-0.024, 0.03, 0.0),
            at + Vec3::new(0.0, 0.056, 0.0),
            at + Vec3::new(0.024, 0.03, 0.0),
            at + Vec3::new(0.024, -0.03, 0.0),
        ],
        0.0055,
        10,
    );
    let (green, brass) = (baths.mats.green, baths.mats.brass);
    baths.fitting("lattice", iron.mesh(), green);
    baths.fitting("padlock", lock.mesh(), brass);
    baths.solid(
        Vec3::new(-half - 0.1, -0.6, z - 0.06),
        Vec3::new(half + 0.1, high + 0.1, z + 0.06),
    );
}

/// The two halves of the grating, and the effects that draw them aside into the wall once the
/// weight of the water is off them. They never leave their slot, so nothing in the pool is in
/// their way.
pub(super) fn leaves(scene: &mut Scene, steel: StandardMaterial) -> Vec<Effect> {
    let mut effects = Vec::new();
    for side in [-1.0_f32, 1.0] {
        let x = |from_middle: f32| side * from_middle;
        let mut leaf = Parts::new();
        let rim: Vec<Vec3> = (0..=28)
            .map(|k| {
                let a = -FRAC_PI_2 + PI * k as f32 / 28.0;
                let r = LEAF - 0.014;
                Vec3::new(x((r * a.cos()).max(0.018)), r * a.sin(), 0.0)
            })
            .collect();
        leaf.bent(&rim, 0.014, 12);
        leaf.rod(
            Vec3::new(x(0.018), -LEAF + 0.02, 0.0),
            Vec3::new(x(0.018), LEAF - 0.02, 0.0),
            0.016,
            12,
        );
        for k in 1..8 {
            let off = 0.018 + 0.101 * k as f32;
            let h = (LEAF * LEAF - off * off).max(0.0).sqrt() - 0.01;
            leaf.rod(
                Vec3::new(x(off), -h, 0.0),
                Vec3::new(x(off), h, 0.0),
                0.0095,
                10,
            );
        }
        for y in [-0.42_f32, 0.0, 0.42] {
            let w = (LEAF * LEAF - y * y).sqrt() - 0.01;
            leaf.cuboid(
                Vec3::new(w, 0.034, 0.008),
                Vec3::new(x(w * 0.5), y, 0.011),
                Quat::IDENTITY,
            );
        }
        let at = MOUTH - Vec3::Z * SLOT;
        let node = leaf.spawn(scene, steel, "grating", Pose3::new(at, Quat::IDENTITY));
        let aside = EffectKind::Move {
            node,
            from: at,
            to: at + Vec3::X * (side * (LEAF + 0.08)),
        };
        effects.push(Effect::new(Trigger::Solved, OPENS.1, aside).after(OPENS.0));
    }
    effects
}
