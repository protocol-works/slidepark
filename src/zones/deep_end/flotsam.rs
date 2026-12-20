//! What floats on the long pool: an air bed, an inner tube and the floats of a lane rope that has
//! come apart, and the ring, the board and the duck somebody has thrown in since.

use relic::prelude::*;

use super::drift::{Afloat, Kind};
use super::duck::duck;
use super::{Baths, Mats, aged};
use crate::interact::kit::Parts;
use crate::interact::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::interact::things::Stuff;

/// How large the duck is, against one that fits a hand.
const DUCK_SCALE: f32 = 1.5;
/// How many of them come with the baths, the others after them in the order of [`thrown_in`].
pub(super) const OWN: usize = 14;

/// An air bed two metres long in two colours, about the middle of its tubes.
fn stripes() -> [Parts; 2] {
    let mut stripes = [Parts::new(), Parts::new()];
    for k in 0..5 {
        let x = -0.25 + 0.125 * k as f32;
        stripes[k % 2].bent(
            &[
                Vec3::new(x, 0.0, -0.86),
                Vec3::new(x, 0.012, -0.80),
                Vec3::new(x, 0.004, -0.3),
                Vec3::new(x, 0.004, 0.3),
                Vec3::new(x, 0.004, 0.48),
                Vec3::new(x, 0.0, 0.54),
            ],
            0.064,
            12,
        );
        for (z, r) in [(-0.86, 0.064), (0.54, 0.064)] {
            stripes[k % 2].egg(Vec3::new(r, r, 0.045), Vec3::new(x, 0.0, z), Quat::IDENTITY);
        }
    }
    // The pillow, blown up harder than the rest, and its valve.
    stripes[0].bent(
        &[
            Vec3::new(-0.25, 0.03, 0.68),
            Vec3::new(0.0, 0.034, 0.69),
            Vec3::new(0.25, 0.03, 0.68),
        ],
        0.095,
        14,
    );
    for s in [-1.0_f32, 1.0] {
        stripes[0].egg(
            Vec3::new(0.06, 0.095, 0.095),
            Vec3::new(s * 0.25, 0.03, 0.68),
            Quat::IDENTITY,
        );
    }
    stripes[0].turned(
        &[(0.009, 0.0), (0.009, 0.014), (0.006, 0.016), (0.0, 0.016)],
        12,
        Vec3::new(0.27, 0.11, 0.66),
        Quat::IDENTITY,
    );
    stripes
}

/// Adds another, for 1988, as two meshes.
pub(super) fn air_bed(
    scene: &mut Scene,
    stuff: &Stuff,
    colours: [u32; 2],
    name: &str,
) -> Vec<NodeId> {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    stripes()
        .into_iter()
        .zip(colours)
        .map(|(parts, colour)| parts.spawn(scene, stuff.plastic(colour), name, still))
        .collect()
}

/// An air bed, an inner tube and the floats of a lane rope that has come apart.
pub(super) fn build(baths: &mut Baths<'_, '_>) -> Vec<Afloat> {
    let mut things = Vec::new();
    let group =
        |baths: &mut Baths<'_, '_>, name: &str, pieces: Vec<(MeshData, StandardMaterial)>| {
            // One node carries the rest.
            let mut lead: Option<NodeId> = None;
            for (mesh, material) in pieces {
                let node = baths.fitting(name, mesh, material);
                match lead {
                    Some(parent) => {
                        baths.scene.graph_mut().set_parent(node, Some(parent));
                    }
                    None => lead = Some(node),
                }
            }
            lead
        };

    let bed = vec![(aged::air_bed(stripes()), baths.mats.things)];
    if let Some(node) = group(baths, "air-bed", bed) {
        things.push(Afloat {
            node,
            at: Vec2::new(-1.6, -4.2),
            yaw: 0.5,
            wide: 0.33,
            lies: Vec2::new(0.27, 0.72),
            near: (1.66, 1.50),
            pull: 1.0,
            ride: 0.038,
            rest: 0.064,
            kind: Kind::Long(0.50),
        });
    }

    let tube = aged::inner_tube(0.36, 0.115);
    let mut valve = Parts::new();
    valve.turned(
        &[
            (0.006, 0.0),
            (0.006, 0.03),
            (0.004, 0.031),
            (0.004, 0.038),
            (0.0, 0.038),
        ],
        10,
        Vec3::new(0.0, 0.0, 0.25),
        Quat::from_rotation_x(-2.2),
    );
    let inner = vec![
        (tube.mesh(), baths.mats.things),
        (valve.mesh(), baths.mats.brass),
    ];
    if let Some(node) = group(baths, "inner-tube", inner) {
        things.push(Afloat {
            node,
            at: Vec2::new(1.3, -5.4),
            yaw: 0.0,
            wide: 0.48,
            lies: Vec2::splat(0.38),
            near: (0.92, 1.00),
            pull: 1.0,
            ride: 0.062,
            rest: 0.115,
            kind: Kind::Round,
        });
    }

    // Where each is, how much of the pull it feels, how near the drain it gets, and whether it
    // rolls down the slope once it is aground. Those that feel little are left behind on the
    // slope, one after another.
    const FLOATS: [(f32, f32, f32, f32, bool); 12] = [
        (0.35, -2.2, 0.16, 1.5, true),
        (0.62, -2.6, 0.22, 1.5, false),
        (0.5, -3.3, 0.34, 1.5, true),
        (2.2, -2.9, 0.30, 1.5, false),
        (-2.5, -5.6, 0.9, 2.02, false),
        (-2.2, -6.3, 1.0, 1.34, false),
        (0.2, -5.8, 1.0, 1.74, false),
        (-0.6, -6.1, 1.0, 0.34, false),
        (2.5, -7.7, 0.9, 1.90, false),
        (2.4, -8.6, 1.0, 1.46, false),
        (-1.9, -8.8, 1.0, 1.60, false),
        (-0.4, -9.0, 1.0, 0.40, false),
    ];
    let colours = aged::FLOATS.map(|hex| aged::float_skin(&baths.mats, hex));
    for (k, (x, z, pull, near, rolls)) in FLOATS.into_iter().enumerate() {
        let mut float = Parts::new();
        // A disc with a hole for the rope, on its flat side.
        float.turned(
            &[
                (0.012, -0.022),
                (0.04, -0.024),
                (0.05, -0.018),
                (0.053, -0.008),
                (0.053, 0.008),
                (0.05, 0.018),
                (0.04, 0.024),
                (0.012, 0.022),
                (0.012, -0.022),
            ],
            24,
            Vec3::ZERO,
            Quat::IDENTITY,
        );
        let node = baths.fitting("lane-float", aged::lane_float(float), colours[k % 3]);
        things.push(Afloat {
            node,
            at: Vec2::new(x, z),
            yaw: k as f32,
            wide: 0.058,
            lies: Vec2::splat(0.045),
            near: (near, near * 0.86),
            pull,
            ride: 0.008,
            rest: 0.024,
            kind: if rolls { Kind::Rolls } else { Kind::Round },
        });
    }
    things
}

/// A swimming ring, a board and a duck. They are there today only.
pub(super) fn thrown_in(scene: &mut Scene, mats: &Mats) -> (Vec<Afloat>, Vec<Effect>) {
    let still = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
    let mut add = |parts: Parts, skin| parts.spawn(scene, skin, "thrown-in", still);
    let things = vec![
        Afloat {
            node: add(aged::swim_ring(), mats.things),
            at: Vec2::new(-1.75, -1.0),
            yaw: 0.9,
            wide: 0.455,
            lies: Vec2::splat(0.36),
            near: (2.2, 2.0),
            pull: 0.36,
            ride: 0.066,
            rest: 0.112,
            kind: Kind::Round,
        },
        Afloat {
            node: add(aged::kickboard(1), mats.foam),
            at: Vec2::new(1.55, 0.35),
            yaw: 1.1,
            wide: 0.15,
            lies: Vec2::new(0.13, 0.2),
            near: (2.2, 2.0),
            pull: 0.13,
            ride: 0.012,
            rest: 0.017,
            kind: Kind::Long(0.07),
        },
        Afloat {
            node: add(
                duck(DUCK_SCALE, 3, aged::DUCK_NOW),
                aged::vinyl(mats.things),
            ),
            at: Vec2::new(1.1, -4.2),
            yaw: 2.2,
            wide: 0.075,
            lies: Vec2::new(0.045, 0.06),
            near: (0.50, 0.12),
            pull: 1.0,
            ride: 0.036,
            rest: 0.043 * DUCK_SCALE,
            kind: Kind::Round,
        },
    ];
    let effects = things
        .iter()
        .map(|thing| Effect::new(Trigger::Now, 0.0, EffectKind::Show(thing.node)))
        .collect();
    (things, effects)
}
