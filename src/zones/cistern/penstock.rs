//! The penstock: an iron gate over the way out, riveted up from plates and braced corner to
//! corner, which a handwheel winds up its guides.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::prelude::*;

use super::geo::{self, hash};
use super::mouths::{EXIT_Z, HEIGHT};
use super::{SPRING, Set, WEST, gate, rust};
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::zone::Collider;

/// Where the missing handwheel goes: the squared end of the winding shaft, and the way it points.
pub(super) const SPINDLE: Vec3 = Vec3::new(WEST + 0.72, 1.2, EXIT_Z + 1.4);
/// Where the middle of the gate is while it is shut, and how far it is wound up.
pub(super) const GATE: Vec3 = Vec3::new(WEST - 0.08, HEIGHT, EXIT_Z);
pub(super) const GATE_RISE: f32 = 1.98;

/// What moves.
#[derive(Clone, Copy)]
pub(super) struct Gear {
    /// What goes up with the gate, each modelled about the gate's own centre: the gate, its rust
    /// and the screw that draws it.
    pub(super) rises: [NodeId; 3],
    /// The upright shaft that drives it, which turns about itself.
    pub(super) shaft: NodeId,
}

/// The gate over the way out, its guides, the screw that lifts it and the gearing beside it.
pub(super) fn build(set: &mut Set<'_, '_>) -> Gear {
    let face = WEST - 0.25;
    let up = Quat::IDENTITY;
    let mut frame = Parts::new();
    let top = SPRING + 0.36;
    for side in [-1.0_f32, 1.0] {
        let z = EXIT_Z + side * 1.1;
        // A channel: back, cheek and lip.
        frame
            .block(
                Vec3::new(0.035, top, 0.17),
                0.006,
                Vec3::new(face + 0.072, top * 0.5, z),
                up,
            )
            .block(
                Vec3::new(0.2, top, 0.03),
                0.006,
                Vec3::new(face + 0.16, top * 0.5, z + side * 0.07),
                up,
            )
            .block(
                Vec3::new(0.03, top, 0.1),
                0.006,
                Vec3::new(face + 0.262, top * 0.5, z + side * 0.036),
                up,
            );
        for k in 0..6 {
            let y = 0.22 + k as f32 * 0.78;
            frame.turned(
                &[
                    (0.0, 0.0),
                    (0.021, 0.0),
                    (0.021, 0.013),
                    (0.013, 0.015),
                    (0.013, 0.03),
                    (0.0, 0.032),
                ],
                6,
                Vec3::new(face + 0.277, y, z + side * 0.04),
                Quat::from_rotation_arc(Vec3::Y, Vec3::X),
            );
            let bolt = Vec3::new(face + 0.277, y, z + side * 0.04);
            let turn = Quat::from_rotation_arc(Vec3::Y, Vec3::X);
            set.rust.bolt(0.021, 0.03, bolt, turn).run(
                bolt - Vec3::Y * 0.018,
                Vec3::Z * 0.02,
                Vec3::Y * -(0.16 + 0.3 * hash(k * 2 + 8300)),
                Vec3::X,
            );
        }
        // The foot of the guide stands in the wet.
        let lip = Vec3::new(face + 0.277, 0.05, z + side * 0.036);
        let cheek = Vec3::new(face + 0.06, 0.05, z + side * 0.085);
        set.rust
            .edge(
                lip - Vec3::Z * 0.046,
                lip + Vec3::Z * 0.046,
                Vec3::Y * 0.55,
                Vec3::X,
            )
            .edge(cheek, cheek + Vec3::X * 0.2, Vec3::Y * 0.7, Vec3::Z * side)
            .edge(
                Vec3::new(face + 0.005, 0.0505, z + side * 0.02 - 0.145),
                Vec3::new(face + 0.005, 0.0505, z + side * 0.02 + 0.145),
                Vec3::X * 0.33,
                Vec3::Y,
            );
        frame.block(
            Vec3::new(0.34, 0.05, 0.3),
            0.01,
            Vec3::new(face + 0.17, 0.025, z + side * 0.02),
            up,
        );
        set.colliders.push(Collider::cuboid(
            Vec3::new(face + 0.14, top * 0.5, z + side * 0.04),
            Vec3::new(0.3, top, 0.2),
        ));
    }
    // The headstock across the top, with the nut the screw runs in.
    let beam = top + 0.07;
    frame
        .block(
            Vec3::new(0.2, 0.045, 2.5),
            0.01,
            Vec3::new(face + 0.17, beam + 0.07, EXIT_Z),
            up,
        )
        .block(
            Vec3::new(0.2, 0.045, 2.5),
            0.01,
            Vec3::new(face + 0.17, beam - 0.07, EXIT_Z),
            up,
        )
        .block(
            Vec3::new(0.03, 0.14, 2.46),
            0.008,
            Vec3::new(face + 0.17, beam, EXIT_Z),
            up,
        );
    // Cast-iron diagonal knee gussets bracing the headstock into both guide channels.
    for side in [-1.0_f32, 1.0] {
        let z = EXIT_Z + side * 0.96;
        frame.block(
            Vec3::new(0.026, 0.04, 0.36),
            0.005,
            Vec3::new(face + 0.17, beam - 0.18, z),
            Quat::from_rotation_x(side * 0.785),
        );
    }
    frame.turned(
            &[
                (0.0, -0.16),
                (0.07, -0.16),
                (0.07, -0.11),
                (0.12, -0.1),
                (0.12, 0.1),
                (0.085, 0.12),
                (0.07, 0.2),
                (0.0, 0.2),
            ],
            24,
            Vec3::new(GATE.x, beam, EXIT_Z),
            up,
        );
    // The line shaft along the beam, up from the bevel box on its pedestal.
    let post = Vec3::new(SPINDLE.x - 0.28, 0.0, SPINDLE.z);
    frame
        .turned(
            &[
                (0.0, 0.0),
                (0.2, 0.0),
                (0.2, 0.03),
                (0.17, 0.045),
                (0.1, 0.08),
                (0.075, 0.16),
                (0.068, 0.5),
                (0.07, 0.86),
                (0.095, 0.93),
                (0.13, 0.96),
                (0.13, 0.99),
                (0.0, 0.99),
            ],
            28,
            post,
            up,
        )
        .block(
            Vec3::new(0.27, 0.36, 0.29),
            0.045,
            post + Vec3::Y * 1.17,
            up,
        )
        .turned(
            &[
                (0.0, 0.0),
                (0.1, 0.0),
                (0.1, 0.02),
                (0.068, 0.03),
                (0.06, 0.075),
                (0.045, 0.09),
                (0.0, 0.09),
            ],
            24,
            post + Vec3::new(0.13, SPINDLE.y, 0.0),
            Quat::from_rotation_arc(Vec3::Y, Vec3::X),
        )
        .turned(
            &[
                (0.0, 0.0),
                (0.085, 0.0),
                (0.085, 0.02),
                (0.05, 0.035),
                (0.045, 0.09),
                (0.0, 0.09),
            ],
            24,
            post + Vec3::Y * 1.345,
            up,
        )
        .turned(
            &[
                (0.0, -0.11),
                (0.1, -0.11),
                (0.13, -0.07),
                (0.13, 0.07),
                (0.1, 0.11),
                (0.0, 0.11),
            ],
            24,
            Vec3::new(post.x, beam, post.z),
            up,
        )
        .block(
            Vec3::new((post.x - face - 0.1).abs(), 0.05, 0.12),
            0.01,
            Vec3::new((post.x + face) * 0.5, beam - 0.135, post.z),
            up,
        );
    for k in 0..4 {
        let a = k as f32 * FRAC_PI_2 + 0.785;
        frame.turned(
            &[
                (0.0, 0.03),
                (0.019, 0.03),
                (0.019, 0.045),
                (0.011, 0.047),
                (0.011, 0.06),
                (0.0, 0.062),
            ],
            6,
            post + Vec3::new(a.cos(), 0.0, a.sin()) * 0.172,
            up,
        );
        set.rust.bolt(
            0.019,
            0.016,
            post + Vec3::new(a.cos() * 0.172, 0.046, a.sin() * 0.172),
            up,
        );
        // Cover bolts of the bevel box.
        frame.turned(
            &[(0.0, 0.0), (0.012, 0.0), (0.012, 0.008), (0.0, 0.01)],
            6,
            post + Vec3::new(0.134, 1.17 + a.sin() * 0.19, a.cos() * 0.15),
            Quat::from_rotation_arc(Vec3::Y, Vec3::X),
        );
        set.rust.bolt(
            0.012,
            0.01,
            post + Vec3::new(0.1345, 1.17 + a.sin() * 0.19, a.cos() * 0.15),
            Quat::from_rotation_arc(Vec3::Y, Vec3::X),
        );
    }
    set.rust
        .round(
            &[
                (0.2, 0.0),
                (0.2, 0.03),
                (0.17, 0.045),
                (0.1, 0.08),
                (0.075, 0.16),
                (0.068, 0.5),
            ],
            0.42,
            post,
            up,
        )
        .round(&[(0.13, 0.96), (0.095, 0.93), (0.07, 0.86)], 0.1, post, up)
        .round(
            &[(0.1, 0.0), (0.1, 0.02), (0.068, 0.03)],
            0.06,
            post + Vec3::new(0.13, SPINDLE.y, 0.0),
            Quat::from_rotation_arc(Vec3::Y, Vec3::X),
        );
    for s in [-1.0_f32, 1.0] {
        let low = post + Vec3::new(0.0, 1.035, s * 0.145);
        let front = post + Vec3::new(s * 0.135, 1.035, 0.0);
        set.rust
            .edge(
                low - Vec3::X * 0.095,
                low + Vec3::X * 0.095,
                Vec3::Y * 0.12,
                Vec3::Z * s,
            )
            .edge(
                front - Vec3::Z * 0.105,
                front + Vec3::Z * 0.105,
                Vec3::Y * 0.12,
                Vec3::X * s,
            );
    }
    let soffit = Vec3::new(face + 0.271, beam - 0.09, EXIT_Z);
    set.rust
        .edge(
            soffit - Vec3::Z * 1.24,
            soffit + Vec3::Z * 1.24,
            Vec3::Y * 0.036,
            Vec3::X,
        )
        .edge(
            soffit + Vec3::new(-0.085, 0.045, -1.2),
            soffit + Vec3::new(-0.085, 0.045, 1.2),
            Vec3::Y * 0.1,
            Vec3::X,
        );
    set.colliders.push(Collider::cuboid(
        post + Vec3::Y * 0.75,
        Vec3::new(0.34, 1.5, 0.34),
    ));
    set.detail(frame.mesh(), set.mats.iron, "penstock");

    // The turning parts: the upright shaft and the square end that wants a wheel.
    let mut drive = Parts::new();
    drive
        .rod(Vec3::Y * 1.4, Vec3::Y * (beam - 0.08), 0.021, 14)
        .turned(
            &[(0.0, 0.0), (0.042, 0.0), (0.042, 0.11), (0.0, 0.11)],
            6,
            Vec3::Y * 2.7,
            up,
        );
    let shaft = drive.spawn(
        &mut set.scene,
        set.mats.steel,
        "line-shaft",
        Pose3::new(post, up),
    );
    let mut cross = Parts::new();
    cross.rod(
        Vec3::new(post.x, beam, post.z),
        Vec3::new(GATE.x, beam, EXIT_Z + 0.1),
        0.021,
        14,
    );
    set.detail(cross.mesh(), set.mats.steel, "cross-shaft");
    let mut square = Parts::new();
    square
        .rod(Vec3::X * -0.12, Vec3::X * 0.0, 0.024, 16)
        .block(Vec3::new(0.11, 0.034, 0.034), 0.004, Vec3::X * 0.03, up)
        .turned(
            &[(0.0, 0.085), (0.011, 0.085), (0.011, 0.11), (0.0, 0.112)],
            10,
            Vec3::ZERO,
            Quat::from_rotation_arc(Vec3::Y, Vec3::X),
        );
    square.spawn(
        &mut set.scene,
        set.mats.steel,
        "spindle",
        Pose3::new(SPINDLE, up),
    );

    // The screw: a square thread cut on a bar as thick as a wrist.
    let mut thread = Parts::new();
    thread.rod(Vec3::Y * 0.9, Vec3::Y * 4.3, 0.026, 16);
    let mut helix = geo::empty();
    geo::patch(&mut helix, (62 * 14, 4), |a, b| {
        let (turn, round) = (a * 62.0 * TAU, b * TAU);
        let out = Vec3::new(turn.cos(), 0.0, turn.sin());
        let n = out * round.cos() + Vec3::Y * round.sin();
        (
            out * 0.027 + Vec3::Y * (1.15 + a * 3.1) + n * 0.0085,
            n,
            [a * 10.5, b * 0.05],
        )
    });
    thread.add(&helix, Mat4::IDENTITY);
    let screw = thread.spawn(
        &mut set.scene,
        set.mats.steel,
        "screw",
        Pose3::new(GATE, up),
    );

    let (gate, stains) = gate::leaf();
    let gate = gate.spawn(&mut set.scene, set.mats.gate, "gate", Pose3::new(GATE, up));
    let stains = rust::skin(set, stains.mesh());
    if let Some(t) = set.scene.transform_mut(stains) {
        t.position = GATE;
    }
    Gear {
        rises: [gate, stains, screw],
        shaft,
    }
}
