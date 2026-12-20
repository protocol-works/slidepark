//! The inlet and the outlet: a standpipe each with a sluice valve on it, and on the pier beside
//! it the painted gauge whose pointer the valve's wheel winds up and down on a chain.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::geo;
use super::signs::{self, Sign};
use super::{SPRAY, Set, fx};
use crate::assets::TexKind;
use crate::interact::kit::Parts;
use crate::interact::spec::Pose3;
use crate::interact::wheel::Wheel;
use crate::zone::{BuildResult, Collider};

/// Painted bands on a gauge.
pub(super) const BANDS: u8 = 6;
/// Height of one, and of the lowest one's foot.
const BAND: f32 = 0.3;
const FOOT: f32 = 1.22;
/// Radius of the handwheels, the missing one too.
pub(super) const WHEEL: f32 = 0.2;
/// Top of the standpipes.
const LIP: f32 = 1.16;

/// How fast the water leaves the pipe, and how fast it drifts out from under the arch, or it would
/// end in the brick.
pub(super) const SPEED: f32 = 1.1;
pub(super) const LEANS: f32 = 0.55;

/// One of the two.
#[derive(Clone, Copy)]
pub(super) struct Valve {
    /// The pier's face the gauge is on, at floor level, and the way it looks.
    pub(super) face: Vec3,
    pub(super) out: Vec3,
    /// Turned by the game, a sixth of a turn for a band; the rest follows it.
    pub(super) dial: NodeId,
    pub(super) wheel: NodeId,
    pub(super) pointer: NodeId,
    pub(super) stream: NodeId,
    /// Centre of the wheel.
    pub(super) hub: Vec3,
}

impl Valve {
    pub(super) fn side(&self) -> Vec3 {
        Vec3::Y.cross(self.out)
    }

    /// The heights over the floor of the foot and the top of the painted scale.
    pub(super) fn scale(&self) -> (f32, f32) {
        (FOOT, FOOT + BAND * f32::from(BANDS))
    }

    /// Where the water leaves the pipe.
    pub(super) fn spout(&self) -> Vec3 {
        (self.hub - self.out * 0.31).with_y(LIP - 0.02)
    }

    /// How long its water is on its way to the surface at `level`, and where it gets there.
    pub(super) fn flight(&self, level: f32) -> (f32, Vec2) {
        let spout = self.spout();
        let rise = (level - spout.y).max(0.0);
        let seconds = ((SPEED * SPEED + 19.62 * rise).sqrt() - SPEED) / 9.81;
        let at = spout - self.side() * (LEANS * seconds);
        (seconds, Vec2::new(at.x, at.z))
    }

    pub(super) fn lands(&self, level: f32) -> Vec2 {
        self.flight(level).1
    }

    /// The middle of band `k` on the board.
    pub(super) fn band(&self, k: f32) -> Vec3 {
        self.face + self.out * 0.06 + Vec3::Y * (FOOT + BAND * (k + 0.5))
    }

    /// Where the keeper's tag hangs for band `k`: in the pair of holes beside it.
    pub(super) fn tag(&self, k: u8) -> Vec3 {
        self.band(f32::from(k)) + self.side() * 0.29 + self.out * 0.004
    }
}

/// A cast handwheel about its axis (`Z`): a scalloped rim, five curved spokes and a boss with a
/// square eye.
pub(super) fn handwheel() -> Parts {
    let mut wheel = Parts::new();
    let mut rim = geo::empty();
    geo::patch(&mut rim, (90, 12), |a, b| {
        let (a, b) = (a * TAU, b * TAU);
        let out = Vec3::new(a.cos(), a.sin(), 0.0);
        let tube = 0.0165 * (1.0 + 0.1 * (a * 15.0).cos());
        let n = out * b.cos() + Vec3::Z * b.sin();
        (out * (WHEEL - 0.016) + n * tube, n, [a * WHEEL, b * 0.016])
    });
    wheel.add(&rim, Mat4::IDENTITY);
    for k in 0..5 {
        let a = k as f32 / 5.0 * TAU + 0.3;
        let spot =
            |r: f32, turn: f32, z: f32| Vec3::new((a + turn).cos() * r, (a + turn).sin() * r, z);
        wheel.bent(
            &[
                spot(0.026, 0.0, 0.012),
                spot(0.075, 0.1, 0.016),
                spot(0.13, 0.24, 0.008),
                spot(WHEEL - 0.02, 0.3, 0.0),
            ],
            0.0095,
            10,
        );
    }
    // The boss, hollow: the squared shaft shows through it.
    wheel.turned(
        &[
            (0.0215, -0.03),
            (0.036, -0.03),
            (0.04, -0.024),
            (0.04, 0.022),
            (0.034, 0.03),
            (0.0215, 0.03),
            (0.0215, -0.03),
        ],
        24,
        Vec3::ZERO,
        Quat::from_rotation_arc(Vec3::Y, Vec3::Z),
    );
    wheel
}

/// Builds one at the pier face `face`, looking `out`, with its pipe to the left of the gauge.
pub(super) fn build(
    set: &mut Set<'_, '_>,
    face: Vec3,
    out: Vec3,
    name: Sign,
) -> BuildResult<Valve> {
    let side = Vec3::Y.cross(out);
    let turn = Quat::from_rotation_arc(Vec3::Z, out);
    let mut iron = Parts::new();

    // The board: an iron tray that holds the enamel strip, with a slotted rail on either side.
    let mid = face + Vec3::Y * (FOOT + BAND * 3.0);
    let tall = BAND * 6.0;
    iron.block(
        Vec3::new(0.3, tall + 0.07, 0.03),
        0.006,
        mid + out * 0.02,
        turn,
    );
    for s in [-1.0, 1.0] {
        iron.block(
            Vec3::new(0.022, tall + 0.07, 0.034),
            0.005,
            mid + out * 0.044 + side * (s * 0.133),
            turn,
        );
        iron.block(
            Vec3::new(0.3, 0.022, 0.034),
            0.005,
            mid + out * 0.044 + Vec3::Y * (s * (tall * 0.5 + 0.018)),
            turn,
        );
    }
    // The tag rail: the same two holes beside every band.
    let rail = mid + side * 0.29 + out * 0.012;
    iron.block(
        Vec3::new(0.05, tall, 0.01),
        0.003,
        rail - side * 0.075,
        turn,
    )
    .block(
        Vec3::new(0.05, tall, 0.01),
        0.003,
        rail + side * 0.075,
        turn,
    );
    for k in 0..BANDS {
        for s in [-0.075, 0.075] {
            iron.turned(
                &[
                    (0.0045, 0.0),
                    (0.013, 0.0),
                    (0.012, 0.004),
                    (0.0045, 0.004),
                    (0.0045, 0.0),
                ],
                12,
                face + Vec3::Y * (FOOT + BAND * (f32::from(k) + 0.5))
                    + side * (0.29 + s)
                    + out * 0.016,
                Quat::from_rotation_arc(Vec3::Y, out),
            );
        }
    }
    // The guide rod the pointer slides on, and the chain pulleys at its ends.
    let rod = mid - side * 0.185 + out * 0.055;
    iron.rod(
        rod - Vec3::Y * (tall * 0.5 + 0.05),
        rod + Vec3::Y * (tall * 0.5 + 0.05),
        0.007,
        10,
    );
    for s in [-1.0, 1.0] {
        let y = Vec3::Y * (s * (tall * 0.5 + 0.06));
        iron.block(
            Vec3::new(0.05, 0.05, 0.07),
            0.006,
            rod + y - out * 0.02,
            turn,
        )
        .turned(
            &[
                (0.0, -0.01),
                (0.034, -0.01),
                (0.034, -0.006),
                (0.027, 0.0),
                (0.034, 0.006),
                (0.034, 0.01),
                (0.0, 0.01),
            ],
            20,
            rod + y - side * 0.035,
            Quat::from_rotation_arc(Vec3::Y, out),
        );
    }

    // The standpipe: up through the floor, a valve body at hand height, and an open bell lip.
    let pipe = face - side * 0.82 + out * 0.02;
    let up = Quat::IDENTITY;
    iron.turned(
        &[
            (0.0, 0.0),
            (0.19, 0.0),
            (0.19, 0.022),
            (0.105, 0.03),
            (0.09, 0.06),
            (0.08, 0.1),
            (0.08, 0.56),
            (0.088, 0.585),
            (0.15, 0.59),
            (0.15, 0.612),
            (0.146, 0.615),
            (0.15, 0.618),
            (0.15, 0.64),
            (0.118, 0.65),
            (0.125, 0.72),
            (0.13, 0.81),
            (0.125, 0.9),
            (0.118, 0.97),
            (0.15, 0.98),
            (0.15, 1.002),
            (0.146, 1.005),
            (0.15, 1.008),
            (0.15, 1.03),
            (0.085, 1.036),
            (0.08, 1.07),
            (0.092, 1.12),
            (0.106, LIP),
            (0.1, LIP + 0.004),
            (0.085, 1.12),
            (0.07, 1.06),
            (0.0, 1.05),
        ],
        40,
        pipe,
        up,
    );
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + 0.2;
        for y in [0.64, 1.03, 0.022] {
            let r = if y < 0.1 { 0.16 } else { 0.133 };
            iron.turned(
                &[
                    (0.0, 0.0),
                    (0.0125, 0.0),
                    (0.0125, 0.01),
                    (0.007, 0.012),
                    (0.007, 0.019),
                    (0.0, 0.02),
                ],
                6,
                pipe + Vec3::new(a.cos() * r, y, a.sin() * r),
                up,
            );
        }
    }
    // Rust: up from the floor, round both flanges and down from them, and over the lip.
    set.rust
        .round(
            &[
                (0.19, 0.0),
                (0.19, 0.022),
                (0.105, 0.03),
                (0.09, 0.06),
                (0.08, 0.1),
                (0.08, 0.5),
            ],
            0.36,
            pipe,
            up,
        )
        .round(
            &[
                (0.15, 0.59),
                (0.15, 0.612),
                (0.146, 0.615),
                (0.15, 0.618),
                (0.15, 0.64),
                (0.125, 0.648),
            ],
            0.075,
            pipe,
            up,
        )
        .round(&[(0.08, 0.58), (0.08, 0.3)], 0.16, pipe, up)
        .round(
            &[
                (0.15, 0.98),
                (0.15, 1.002),
                (0.146, 1.005),
                (0.15, 1.008),
                (0.15, 1.03),
                (0.1, 1.034),
            ],
            0.075,
            pipe,
            up,
        )
        .round(&[(0.118, 0.97), (0.125, 0.9), (0.13, 0.81)], 0.11, pipe, up)
        .round(
            &[(0.106, LIP), (0.092, 1.12), (0.08, 1.07)],
            0.085,
            pipe,
            up,
        );
    for k in 0..8 {
        let a = k as f32 / 8.0 * TAU + 0.2;
        for y in [0.0225, 0.6405, 1.0305] {
            let r = if y < 0.1 { 0.16 } else { 0.133 };
            let at = pipe + Vec3::new(a.cos() * r, y, a.sin() * r);
            set.rust.bolt(0.0125, 0.019, at, up);
        }
    }
    let across = Quat::from_rotation_arc(Vec3::Y, out);
    set.rust.round(
        &[
            (0.11, 0.1),
            (0.11, 0.13),
            (0.125, 0.135),
            (0.125, 0.155),
            (0.07, 0.165),
            (0.05, 0.2),
        ],
        0.11,
        pipe + Vec3::Y * 0.81,
        across,
    );
    // The gauge's tray weeps at its foot, and where its rail is screwed on.
    let foot = mid - Vec3::Y * (tall * 0.5 + 0.034) + out * 0.0355;
    set.rust
        .edge(
            foot - side * 0.149,
            foot + side * 0.149,
            Vec3::Y * 0.07,
            out,
        )
        .edge(
            foot + side * 0.149 + Vec3::Y * (tall + 0.067),
            foot - side * 0.149 + Vec3::Y * (tall + 0.067),
            Vec3::Y * -0.03,
            out,
        );
    for s in [-1.0, 1.0] {
        let low = rail + side * (s * 0.075) - Vec3::Y * (tall * 0.5 - 0.001) + out * 0.005;
        set.rust
            .edge(low - side * 0.025, low + side * 0.025, Vec3::Y * 0.2, out);
        let long = mid + side * (s * 0.144) + out * 0.0615;
        set.rust.edge(
            long - Vec3::Y * (tall * 0.5 + 0.03),
            long + Vec3::Y * (tall * 0.5 + 0.03),
            side * (s * -0.018),
            out,
        );
    }
    // The bonnet reaches out to the wheel.
    let hub = pipe + Vec3::Y * 0.81 + out * 0.31;
    iron.turned(
        &[
            (0.0, 0.08),
            (0.11, 0.08),
            (0.11, 0.13),
            (0.125, 0.135),
            (0.125, 0.155),
            (0.07, 0.165),
            (0.05, 0.2),
            (0.042, 0.25),
            (0.03, 0.262),
            (0.0, 0.262),
        ],
        28,
        pipe + Vec3::Y * 0.81,
        Quat::from_rotation_arc(Vec3::Y, out),
    );
    // The chain from the wheel's sprocket to the pointer's pulley.
    let low = rod - Vec3::Y * (tall * 0.5 + 0.06) - side * 0.035;
    for s in [-1.0, 1.0] {
        let a = hub - out * 0.07 + Vec3::Y * (s * 0.03);
        let b = low + Vec3::Y * (s * 0.028);
        iron.rod(a, b, 0.0045, 6);
    }
    iron.turned(
        &[(0.0, -0.008), (0.034, -0.008), (0.034, 0.008), (0.0, 0.008)],
        18,
        hub - out * 0.07,
        Quat::from_rotation_arc(Vec3::Y, out),
    );
    iron.rod(hub - out * 0.06, hub + out * 0.035, 0.014, 12);
    for s in [-1.0, 1.0] {
        iron.rod(
            rod - side * (0.035 + s * 0.03) - Vec3::Y * (tall * 0.5 + 0.06),
            rod - side * (0.035 + s * 0.03) + Vec3::Y * (tall * 0.5 + 0.06),
            0.0035,
            6,
        );
    }
    set.detail(iron.mesh(), set.mats.iron, "valve");
    set.colliders.push(Collider::cuboid(
        pipe + Vec3::Y * 0.8,
        Vec3::new(0.26, 1.6, 0.26),
    ));
    set.colliders.push(Collider::cuboid(
        pipe + Vec3::Y * 0.8 + out * 0.2,
        Vec3::new(0.2, 1.6, 0.2),
    ));

    // The strip, worn and new.
    for (when, rough) in [("now", 0.6), ("then", 0.22)] {
        let map = set.ctx.texture(
            &mut set.scene,
            &format!("gauge{when}_albedo.jpg"),
            TexKind::Color,
        )?;
        let mut strip = geo::empty();
        geo::patch(&mut strip, (2, 12), |a, b| {
            let p = mid
                + side * ((a - 0.5) * 0.246)
                + Vec3::Y * ((0.5 - b) * tall)
                + out * (0.037 + 0.004 * (1.0 - (a * 2.0 - 1.0).powi(2)));
            (p, (out + side * ((a - 0.5) * 0.12)).normalize(), [a, b])
        });
        let enamel = StandardMaterial::new([1.0; 3], 0.0, rough)
            .with_albedo_map(map)
            .with_rim(0.0)
            .with_clearcoat(0.5, if rough > 0.4 { 0.5 } else { 0.1 });
        let node = set.detail(strip, enamel, &format!("{when}-gauge"));
        set.scene.set_visible(node, when == "now");
    }
    signs::put(set, name, face + Vec3::Y * 3.2 + out * 0.006, out, 0.42)?;

    // What turns.
    let mut arrow = Parts::new();
    arrow
        .block(Vec3::new(0.034, 0.06, 0.03), 0.006, Vec3::ZERO, up)
        .turned(
            &[(0.0, 0.0), (0.011, 0.0), (0.011, 0.01), (0.0, 0.012)],
            12,
            Vec3::Z * 0.015,
            Quat::from_rotation_arc(Vec3::Y, Vec3::Z),
        );
    let mut head = geo::empty();
    for (z, n) in [(0.008, Vec3::Z), (0.002, Vec3::NEG_Z)] {
        geo::patch(&mut head, (6, 1), |a, b| {
            let half = if a < 0.45 {
                0.011
            } else {
                0.034 * (1.0 - (a - 0.45) / 0.55)
            };
            let p = Vec3::new(0.012 + a * 0.15, (b * 2.0 - 1.0) * half, z);
            (p, n, [p.x, p.y])
        });
    }
    arrow.add(&head, Mat4::IDENTITY);
    let brass = set.mats.brass;
    let pointer = arrow.spawn(&mut set.scene, brass, "pointer", Pose3::new(rod, turn));
    let wheel = handwheel().spawn(
        &mut set.scene,
        set.mats.red,
        "gauge-wheel",
        Pose3::new(hub + out * 0.02, turn),
    );
    set.probe_lit.extend([pointer, wheel]);
    let dial = set.scene.add_group("dial", Transform::default());
    let stream = fx::stream(set, pipe + Vec3::Y * (LIP - 0.02), SPRAY);
    Ok(Valve {
        face,
        out,
        dial,
        wheel,
        pointer,
        stream,
        hub,
    })
}

/// Where the pointer stands, in bands from the lowest, and how many turns the wheel has made.
fn shown(scene: &Scene, valve: &Valve) -> (f32, f32) {
    let turned = scene.graph().node(valve.dial).map_or(0.0, |n| {
        2.0 * n.transform.rotation.z.atan2(n.transform.rotation.w)
    });
    let band = turned.rem_euclid(TAU) / TAU * f32::from(BANDS);
    // Past the last band the chain runs back to the first.
    let top = f32::from(BANDS - 1);
    let back = if band > top {
        top * (f32::from(BANDS) - band)
    } else {
        band
    };
    (back, band)
}

/// The wheel as the hand turns it: half way round, clockwise, winds the pointer up a band.
pub(super) const TURN: Wheel = Wheel {
    travel: -std::f32::consts::PI,
    teeth: 0,
};

/// How far `valve` is open, `0.0..=1.0`.
pub(super) fn opened(scene: &Scene, valve: &Valve) -> f32 {
    shown(scene, valve).0 / f32::from(BANDS - 1)
}

/// The height at which the pointer of `valve` stands.
pub(super) fn stands(scene: &Scene, valve: &Valve) -> f32 {
    valve.band(shown(scene, valve).0).y
}

/// How many bands the wheel of `valve` has been turned on by, `0.0..6.0`.
pub(super) fn turned(scene: &Scene, valve: &Valve) -> f32 {
    shown(scene, valve).1
}

/// Moves what follows the dial: the wheel as the hand does, and the pointer climbs.
pub(super) fn follow(scene: &mut Scene, valve: &Valve) {
    let (band, turns) = shown(scene, valve);
    let turn = Quat::from_rotation_arc(Vec3::Z, valve.out);
    if let Some(t) = scene.transform_mut(valve.wheel) {
        t.rotation = turn * Quat::from_rotation_z(turns * TURN.travel);
    }
    let height = valve.band(band).y;
    if let Some(t) = scene.transform_mut(valve.pointer) {
        t.position.y = height;
    }
}
