//! The popcorn machine on its cart: enamelled tin with chips in it, a gilt sign on either side, a
//! glass case with a kettle in it, and a striped roof.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::corn::AT;
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;

/// How it stands (angled cleanly clear of the wooden stage steps).
const TURN: f32 = -0.35;
/// Small offset from `corn::AT` so the left spoked wheel clears the stage steps at x = 4.90.
const CLEAR: Vec3 = Vec3::new(0.16, 0.0, 0.08);
/// Half the size of the box, the case and the roof, across and deep.
const BODY: Vec2 = Vec2::new(0.35, 0.25);
/// Bottom and top of the box, the glass and the roof.
const BOX: (f32, f32) = (0.27, 0.86);
const CASE: (f32, f32) = (0.91, 1.56);
const ROOF: f32 = 1.79;
/// The gores of the roof, red and cream by turns.
const GORES: u8 = 16;

/// What it is made of.
#[derive(Clone, Copy, Debug)]
pub struct Looks {
    pub enamel: StandardMaterial,
    pub brass: StandardMaterial,
    /// The gilt sign.
    pub sign: StandardMaterial,
    pub wood: StandardMaterial,
}

/// The four corners of a rectangle of half size `half`.
fn corners(half: Vec2) -> [Vec2; 4] {
    [
        Vec2::new(-half.x, -half.y),
        Vec2::new(half.x, -half.y),
        Vec2::new(half.x, half.y),
        Vec2::new(-half.x, half.y),
    ]
}

/// One gore of the roof with its scallop, `k` of [`GORES`].
fn gore(roof: &mut Parts, k: u8) {
    let wide = TAU / f32::from(GORES);
    let start = f32::from(k) * wide;
    // An oval bell over the oblong case.
    let round = |angle: f32, share: f32| {
        Vec3::new(angle.cos() * 0.43 * share, 0.0, angle.sin() * 0.33 * share)
    };
    roof.sheet(4, 8, |u, v| {
        let share = 1.0 - 0.94 * v;
        // Tin over ribs: a little hollow between them.
        let hollow = 1.0 - 0.025 * (u * PI).sin() * (1.0 - v);
        let up = 0.27 * (1.0 - share.powf(1.7)) + 0.05 * v * v;
        let at = round(start + u * wide, share * hollow) + Vec3::Y * (ROOF + up);
        (at, [u * 0.17, v * 0.4])
    });
    // The scallop hangs from the edge.
    roof.sheet(6, 2, |u, v| {
        let drop = 0.035 + 0.04 * (u * PI).sin();
        let at = round(start + u * wide, 1.0 + 0.01 * (1.0 - v));
        (
            at + Vec3::Y * (ROOF - drop * (1.0 - v)),
            [u * 0.17, v * 0.07],
        )
    });
}

fn wheel(tyre: &mut Parts, spokes: &mut Parts, brass: &mut Parts, side: f32) {
    let hub = Vec3::new(side * 0.405, 0.3, 0.1);
    tyre.ring(hub, Vec3::X, 0.283, 0.017);
    spokes.ring(hub, Vec3::X, 0.262, 0.015);
    for spoke in 0..10_u8 {
        let a = f32::from(spoke) / 10.0 * TAU;
        let way = Vec3::new(0.0, a.sin(), a.cos());
        spokes.cone(hub + way * 0.03, hub + way * 0.26, 0.013, 0.009, 8);
    }
    let axle = Quat::from_rotation_z(-side * FRAC_PI_2);
    brass.turned(
        &[
            (0.001, -0.03),
            (0.036, -0.03),
            (0.04, 0.0),
            (0.03, 0.02),
            (0.018, 0.034),
            (0.001, 0.038),
        ],
        20,
        hub,
        axle,
    );
}

/// Builds it. Returns its nodes.
pub fn build(scene: &mut Scene, stuff: &Stuff, looks: &Looks) -> Vec<NodeId> {
    let origin = Pose3::new(AT + CLEAR, Quat::from_rotation_y(TURN));
    let none = Quat::IDENTITY;
    let cream = stuff.paint(0xe8d9b4).with_clearcoat(0.7, 0.12);
    let mut red = Parts::new();
    let mut pale = Parts::new();
    let mut brass = Parts::new();
    let mut wood = Parts::new();
    let mut tyre = Parts::new();

    // The box: a sheet over a frame, with a panel pressed into every side.
    let middle = (BOX.0 + BOX.1) * 0.5;
    let high = BOX.1 - BOX.0;
    red.block(
        Vec3::new(BODY.x * 2.0, high, BODY.y * 2.0),
        0.028,
        Vec3::Y * middle,
        none,
    );
    for (turn, out, wide) in [
        (0.0, BODY.y, BODY.x),
        (PI, BODY.y, BODY.x),
        (FRAC_PI_2, BODY.x, BODY.y),
        (-FRAC_PI_2, BODY.x, BODY.y),
    ] {
        let turn = Quat::from_rotation_y(turn);
        // A gilt moulding round the panel, and a thin one inside that.
        for (inset, bore) in [(0.05, 0.006), (0.072, 0.0028)] {
            let half = Vec2::new(wide - inset, high * 0.5 - inset);
            let around = corners(half).map(|p| turn * Vec3::new(p.x, middle + p.y, out + 0.001));
            for k in 0..4 {
                brass.rod(around[k], around[(k + 1) % 4], bore, 8).bead(
                    bore * 1.02,
                    around[k],
                    none,
                );
            }
        }
        // Rivets along the seams.
        for k in 0..9_u8 {
            let x = (f32::from(k) / 8.0 * 2.0 - 1.0) * (wide - 0.03);
            for y in [BOX.0 + 0.022, BOX.1 - 0.022] {
                brass.bead(0.0055, turn * Vec3::new(x, y, out), none);
            }
        }
    }
    // The counter and the cornice, cream with a brass edge.
    for (y, thick) in [(0.885, 0.042), (1.575, 0.035)] {
        let size = Vec2::new(BODY.x + 0.045, BODY.y + 0.045);
        pale.block(
            Vec3::new(size.x * 2.0, thick, size.y * 2.0),
            0.014,
            Vec3::Y * y,
            none,
        );
        let around = corners(size).map(|p| Vec3::new(p.x, y, p.y));
        for k in 0..4 {
            brass
                .rod(around[k], around[(k + 1) % 4], 0.0085, 8)
                .bead(0.009, around[k], none);
        }
    }
    // The board the signs hang on, under the roof.
    red.block(
        Vec3::new(0.71, 0.2, 0.5),
        0.01,
        Vec3::Y * (1.592 + 0.1),
        none,
    );
    let mut sign = Parts::new();
    for (turn, wide, out) in [(0.0, 0.688, 0.254), (PI, 0.688, 0.254)] {
        let turn = Quat::from_rotation_y(turn);
        sign.card(
            turn * Vec3::Z * out + Vec3::Y * 1.692,
            turn * Vec3::X * wide,
            Vec3::Y * 0.196,
            [0.0, 0.0, 1.0, 1.0],
        );
    }
    // Posts, the kettle on its arm, and a rail to push it by.
    for x in [-1.0_f32, 1.0] {
        for z in [-1.0_f32, 1.0] {
            let post = Vec3::new(x * (BODY.x - 0.012), 0.0, z * (BODY.y - 0.012));
            brass
                .rod(post + Vec3::Y * CASE.0, post + Vec3::Y * CASE.1, 0.0105, 12)
                .bead(0.017, post + Vec3::Y * (CASE.0 + 0.012), none)
                .bead(0.017, post + Vec3::Y * (CASE.1 - 0.012), none)
                // Corner cornice bracket under the top frame.
                .rod(
                    post + Vec3::Y * (CASE.1 - 0.055),
                    post + Vec3::new(-x * 0.048, CASE.1 - 0.012, 0.0),
                    0.0045,
                    6,
                )
                .rod(
                    post + Vec3::Y * (CASE.1 - 0.055),
                    post + Vec3::new(0.0, CASE.1 - 0.012, -z * 0.048),
                    0.0045,
                    6,
                );
        }
        wheel(&mut tyre, &mut red, &mut brass, x);
        let grip = Vec3::new(x * 0.27, 0.72, -BODY.y);
        brass.bent(
            &[
                grip,
                grip - Vec3::Z * 0.12,
                grip + Vec3::new(0.0, 0.1, -0.2),
            ],
            0.011,
            10,
        );
        pale.rod(
            Vec3::new(x * 0.3, 0.0, -0.17),
            Vec3::new(x * 0.3, 0.3, -0.17),
            0.02,
            12,
        );
        // Brass foot ferrule on each front support leg.
        brass.turned(
            &[
                (0.001, 0.0),
                (0.028, 0.0),
                (0.026, 0.016),
                (0.023, 0.048),
                (0.021, 0.055),
            ],
            14,
            Vec3::new(x * 0.3, 0.0, -0.17),
            none,
        );
    }
    // Axle shaft connecting the two spoked wheels beneath the box.
    brass.rod(
        Vec3::new(-0.38, 0.3, 0.1),
        Vec3::new(0.38, 0.3, 0.1),
        0.014,
        10,
    );
    // Brass warming-tray rim inside the glass case floor.
    let tray = corners(Vec2::new(BODY.x - 0.045, BODY.y - 0.045))
        .map(|p| Vec3::new(p.x, CASE.0 + 0.006, p.y));
    for k in 0..4 {
        brass.rod(tray[k], tray[(k + 1) % 4], 0.0055, 8);
    }
    wood.rod(
        Vec3::new(-0.31, 0.82, -BODY.y - 0.2),
        Vec3::new(0.31, 0.82, -BODY.y - 0.2),
        0.017,
        14,
    );
    let kettle_tilt = Quat::from_rotation_z(0.16);
    brass
        .turned(
            &[
                (0.001, 0.0),
                (0.09, 0.004),
                (0.125, 0.04),
                (0.132, 0.12),
                (0.139, 0.124),
                (0.139, 0.13),
                (0.128, 0.13),
                (0.12, 0.05),
                (0.08, 0.014),
                (0.001, 0.012),
            ],
            32,
            Vec3::new(0.05, 1.26, 0.0),
            kettle_tilt,
        )
        // Hinged domed lid & tilt-dump handle on the kettle.
        .turned(
            &[
                (0.001, 0.132),
                (0.126, 0.132),
                (0.112, 0.146),
                (0.04, 0.156),
                (0.012, 0.162),
                (0.018, 0.174),
                (0.001, 0.18),
            ],
            20,
            Vec3::new(0.05, 1.26, 0.0),
            kettle_tilt * Quat::from_rotation_x(0.28),
        )
        .rod(
            Vec3::new(-0.09, 1.33, 0.0),
            Vec3::new(0.26, 1.33, 0.0),
            0.007,
            8,
        )
        .bead(0.014, Vec3::new(0.265, 1.33, 0.0), none)
        .rod(
            Vec3::new(-0.09, 1.33, 0.0),
            Vec3::new(-0.09, 1.56, 0.0),
            0.009,
            10,
        )
        .rod(
            Vec3::new(0.19, 1.33, 0.0),
            Vec3::new(0.19, 1.56, 0.0),
            0.009,
            10,
        );
    // The roof and the ball on top of it.
    for k in 0..GORES {
        gore(if k % 2 == 0 { &mut red } else { &mut pale }, k);
    }
    brass.turned(
        &[
            (0.001, 0.0),
            (0.05, 0.0),
            (0.04, 0.012),
            (0.014, 0.022),
            (0.012, 0.045),
            (0.03, 0.062),
            (0.032, 0.08),
            (0.018, 0.1),
            (0.001, 0.106),
        ],
        24,
        Vec3::Y * (ROOF + 0.305),
        none,
    );
    let mut glass = Parts::new();
    for (turn, out, wide) in [
        (0.0, BODY.y - 0.012, BODY.x),
        (PI, BODY.y - 0.012, BODY.x),
        (FRAC_PI_2, BODY.x - 0.012, BODY.y),
        (-FRAC_PI_2, BODY.x - 0.012, BODY.y),
    ] {
        let turn = Quat::from_rotation_y(turn);
        glass.card(
            turn * Vec3::Z * out + Vec3::Y * ((CASE.0 + CASE.1) * 0.5),
            turn * Vec3::X * (wide * 2.0 - 0.03),
            Vec3::Y * (CASE.1 - CASE.0),
            [0.0, 0.0, 1.0, 1.0],
        );
    }
    let pane = plain(0xe8f0ee, 0.03, 0.0)
        .with_opacity(0.13)
        .with_double_sided(true)
        .with_clearcoat(1.0, 0.03);
    let nodes = vec![
        red.spawn(
            scene,
            looks.enamel.with_double_sided(true),
            "corn-cart",
            origin,
        ),
        pale.spawn(scene, cream.with_double_sided(true), "corn-cream", origin),
        brass.spawn(scene, looks.brass, "corn-brass", origin),
        wood.spawn(scene, looks.wood, "corn-wood", origin),
        tyre.spawn(scene, stuff.matt(0x1d1b1a), "corn-tyres", origin),
        sign.spawn(scene, looks.sign, "corn-sign", origin),
        glass.spawn(scene, pane, "corn-glass", origin),
    ];
    if let Some(mut pane) = nodes.last().and_then(|n| scene.node_mut_by_id(*n)) {
        pane.set_cast_shadow(false);
    }
    nodes
}
