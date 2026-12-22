//! What there is to be seen of a guest.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::{Bearing, Manner, Posture};
use crate::interact::kit::{Parts, plain};
use crate::interact::things::Stuff;

/// What somebody has on their head, or would.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hat {
    /// Round and stiff.
    Bowler,
    /// Tall, for an opening night.
    Top,
    /// Soft, with a dent.
    Trilby,
    /// Close, with a flower on the side.
    Cloche,
}

/// What they came in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Dress {
    /// The hat.
    pub hat: Hat,
    /// The cloth of the coat, sRGB. It is grey until somebody brings colour.
    pub coat: u32,
    /// The hat, sRGB.
    pub felt: u32,
}

/// The nodes of one guest.
#[derive(Clone, Debug)]
pub struct Figure {
    body: Vec<NodeId>,
    hat: Vec<NodeId>,
    upper: Vec<NodeId>,
    fore: Vec<NodeId>,
}

/// White cotton.
const GLOVE: u32 = 0xe9e6dc;

/// The shapes of somebody's body, for one bearing. Their origin is on the floor.
pub(super) struct Shapes {
    /// Coat, trousers and the left arm.
    pub coat: Geometry,
    /// The left glove.
    pub gloves: Geometry,
    /// See the name.
    pub shoes: Geometry,
}

/// The shapes of a right arm. They hang along `-Y`.
pub(super) struct Arm {
    /// From the shoulder down.
    pub upper: Geometry,
    /// From the elbow down.
    pub fore: Geometry,
    /// The glove, from the elbow down as well.
    pub hand: Geometry,
}

impl Shapes {
    /// Those for `bearing` of somebody in a full house: the same cut with far fewer stitches.
    pub fn plain(bearing: Bearing) -> Self {
        let (mut coat, mut gloves, mut shoes) = (Parts::new(), Parts::new(), Parts::new());
        coat_of(&mut coat, bearing, &PLAIN);
        let tube = |cloth: &mut Parts, a: Vec3, b: Vec3, (ra, rb): (f32, f32)| {
            cloth.cone(a, b, ra, rb, 8);
        };
        for side in [-1.0_f32, 1.0] {
            let [hip, knee, ankle] = leg(bearing, side);
            tube(&mut coat, hip, knee, (0.092, 0.074));
            tube(&mut coat, knee, ankle, (0.074, 0.062));
            if bearing == Bearing::Seated {
                coat.bead(0.074, knee, Quat::IDENTITY);
            }
            shoes.cuboid(
                Vec3::new(0.085, 0.075, 0.25),
                ankle.with_y(0.0375) - Vec3::Z * 0.06,
                Quat::from_rotation_y(-side * 0.12),
            );
        }
        let (shoulder, elbow, palm) = left_arm(bearing);
        tube(&mut coat, shoulder, elbow, (0.074, 0.058));
        coat.bead(0.072, shoulder, Quat::IDENTITY);
        tube(&mut coat, elbow, wrist(elbow, palm), (0.06, 0.05));
        mitten(&mut gloves, elbow, palm);
        Self {
            coat: Geometry::custom(coat.mesh()),
            gloves: Geometry::custom(gloves.mesh()),
            shoes: Geometry::custom(shoes.mesh()),
        }
    }

    /// The right arm that goes with [`Self::plain`].
    pub fn plain_arm() -> Arm {
        let (mut upper, mut fore, mut hand) = (Parts::new(), Parts::new(), Parts::new());
        let (a, b) = super::ARM;
        let palm = Vec3::NEG_Y * b;
        upper.bead(0.072, Vec3::ZERO, Quat::IDENTITY);
        upper.cone(Vec3::ZERO, Vec3::NEG_Y * a, 0.074, 0.058, 8);
        fore.bead(0.058, Vec3::ZERO, Quat::IDENTITY);
        fore.cone(Vec3::ZERO, wrist(Vec3::ZERO, palm), 0.06, 0.05, 8);
        mitten(&mut hand, Vec3::ZERO, palm);
        Arm {
            upper: Geometry::custom(upper.mesh()),
            fore: Geometry::custom(fore.mesh()),
            hand: Geometry::custom(hand.mesh()),
        }
    }

    /// Those for `bearing`.
    pub fn of(bearing: Bearing) -> Self {
        let mut coat = Parts::new();
        coat_of(&mut coat, bearing, &FINE);
        let mut gloves = Parts::new();
        let mut shoes = Parts::new();
        legs(&mut coat, &mut shoes, bearing);
        // The left arm does nothing but rest.
        let (shoulder, elbow, palm) = left_arm(bearing);
        sleeve(&mut coat, shoulder, elbow, (0.072, 0.058));
        sleeve(&mut coat, elbow, wrist(elbow, palm), (0.058, 0.05));
        glove(&mut gloves, elbow, palm, -1.0);
        Self {
            coat: Geometry::custom(coat.mesh()),
            gloves: Geometry::custom(gloves.mesh()),
            shoes: Geometry::custom(shoes.mesh()),
        }
    }

    /// The right arm, the same for everybody.
    pub fn arm() -> Arm {
        let (mut upper, mut fore, mut hand) = (Parts::new(), Parts::new(), Parts::new());
        let (a, b) = super::ARM;
        sleeve(&mut upper, Vec3::ZERO, Vec3::NEG_Y * a, (0.072, 0.058));
        let palm = Vec3::NEG_Y * b;
        sleeve(
            &mut fore,
            Vec3::ZERO,
            wrist(Vec3::ZERO, palm),
            (0.058, 0.05),
        );
        glove(&mut hand, Vec3::ZERO, palm, 1.0);
        Arm {
            upper: Geometry::custom(upper.mesh()),
            fore: Geometry::custom(fore.mesh()),
            hand: Geometry::custom(hand.mesh()),
        }
    }

    /// A hat and its band, as round as `sides` corners make it.
    pub fn hat(kind: Hat, sides: u32) -> (Geometry, Geometry) {
        let (mut hat, mut band) = (Parts::new(), Parts::new());
        hat_of(&mut hat, &mut band, kind, sides);
        (Geometry::custom(hat.mesh()), Geometry::custom(band.mesh()))
    }
}

/// White cotton gloves.
pub(super) fn cotton(stuff: &Stuff) -> StandardMaterial {
    stuff.matt(GLOVE)
}

/// Polished shoes.
pub(super) fn leather() -> StandardMaterial {
    plain(0x15110e, 0.28, 0.0).with_clearcoat(0.6, 0.2)
}

/// The band of a hat.
pub(super) fn ribbon() -> StandardMaterial {
    plain(0x0d0c0c, 0.5, 0.0)
}

/// A hat with nobody under it, and its band, about the middle of the brim.
pub fn hat(scene: &mut Scene, stuff: &Stuff, kind: Hat, felt: u32) -> [NodeId; 2] {
    let (crown, band) = Shapes::hat(kind, ROUND);
    let felt = stuff.matt(felt).with_double_sided(true);
    [
        scene.add(Mesh::new(crown, felt).with_name("loose-hat")),
        scene.add(Mesh::new(band, ribbon()).with_name("loose-hat-band")),
    ]
}

impl Figure {
    /// Makes one guest of `dress`, posed as `manner` has it.
    pub fn new(scene: &mut Scene, stuff: &Stuff, dress: Dress, manner: &Manner) -> Self {
        let cloth = stuff.matt(dress.coat).with_double_sided(true);
        let felt = stuff.matt(dress.felt).with_double_sided(true);
        let mut put = |shape: Geometry, material: StandardMaterial, name: &str| {
            scene.add(Mesh::new(shape, material).with_name(name))
        };
        let shapes = Shapes::of(manner.bearing);
        let arm = Shapes::arm();
        let (hat, band) = Shapes::hat(dress.hat, ROUND);
        let figure = Self {
            body: vec![
                put(shapes.coat, cloth, "guest-coat"),
                put(shapes.gloves, cotton(stuff), "guest-glove"),
                put(shapes.shoes, leather(), "guest-shoes"),
            ],
            hat: vec![
                put(hat, felt, "guest-hat"),
                put(band, ribbon(), "guest-band"),
            ],
            upper: vec![put(arm.upper, cloth, "guest-sleeve")],
            fore: vec![
                put(arm.fore, cloth, "guest-sleeve"),
                put(arm.hand, cotton(stuff), "guest-glove"),
            ],
        };
        figure.pose(scene, &manner.posture());
        figure
    }

    /// Puts everything where `posture` has it.
    pub fn pose(&self, scene: &mut Scene, posture: &Posture) {
        for (nodes, (at, turn)) in [
            (&self.body, posture.body),
            (&self.hat, posture.hat),
            (&self.upper, posture.upper),
            (&self.fore, posture.fore),
        ] {
            for node in nodes {
                if let Some(mut node) = scene.node_mut_by_id(*node) {
                    node.set_position(at);
                    node.set_rotation(turn);
                }
            }
        }
    }

    /// Every node.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        (self.body.iter())
            .chain(&self.hat)
            .chain(&self.upper)
            .chain(&self.fore)
            .copied()
    }
}

/// Where a sleeve ends and the glove shows.
fn wrist(elbow: Vec3, palm: Vec3) -> Vec3 {
    elbow.lerp(palm, 0.76)
}

/// Corners round a hat that is looked at.
pub(super) const ROUND: u32 = 30;

/// How finely a coat is made.
struct Grain {
    /// Its outside, its lining and a lapel: faces across and along.
    sheets: [(u32, u32); 3],
    buttons: bool,
}

const FINE: Grain = Grain {
    sheets: [(40, 20), (24, 12), (4, 14)],
    buttons: true,
};
const PLAIN: Grain = Grain {
    sheets: [(16, 9), (8, 4), (2, 5)],
    buttons: false,
};

/// The hip, the knee and the ankle on `side`.
fn leg(bearing: Bearing, side: f32) -> [Vec3; 3] {
    let x = side * 0.095;
    match bearing {
        Bearing::Standing => [
            Vec3::new(x, 0.86, 0.0),
            Vec3::new(x, 0.47, -0.01),
            Vec3::new(x, 0.085, 0.01),
        ],
        Bearing::Seated => [
            Vec3::new(x, 0.52, 0.02),
            Vec3::new(x * 1.35, 0.53, -0.43),
            Vec3::new(x * 1.25, 0.085, -0.44),
        ],
    }
}

/// The shoulder, the elbow and the palm of the arm that rests.
fn left_arm(bearing: Bearing) -> (Vec3, Vec3, Vec3) {
    let mirrored = |p: Vec3| p * Vec3::new(-1.0, 1.0, 1.0);
    let shoulder = Vec3::new(0.185, 1.375 - bearing.drop(), 0.0);
    let (elbow, palm) = super::bend(shoulder, bearing.rest());
    (mirrored(shoulder), mirrored(elbow), mirrored(palm))
}

/// A glove from further off.
fn mitten(cotton: &mut Parts, elbow: Vec3, palm: Vec3) {
    let way = (palm - elbow).normalize_or(Vec3::NEG_Y);
    let turn = Quat::from_rotation_arc(Vec3::Y, way);
    cotton.cone(wrist(elbow, palm) - way * 0.03, palm, 0.034, 0.036, 8);
    cotton.add(
        &sphere_mesh(1.0, 5, 8),
        Mat4::from_scale_rotation_translation(
            Vec3::new(0.044, 0.085, 0.028),
            turn,
            palm + way * 0.045,
        ),
    );
}

/// The coat: open down the front, held by a button, with a dark hollow where a neck would be.
fn coat_of(coat: &mut Parts, bearing: Bearing, grain: &Grain) {
    let drop = bearing.drop();
    let hem = match bearing {
        Bearing::Standing => 0.56,
        // It is folded under them.
        Bearing::Seated => 0.86,
    };
    // Height, half the width, half the depth, and how far the front is open, in radians.
    let rings: [(f32, f32, f32, f32); 9] = [
        (hem, 0.245, 0.165, 0.10),
        (0.78_f32.max(hem + 0.02), 0.235, 0.155, 0.04),
        (0.92_f32.max(hem + 0.04), 0.215, 0.145, 0.015),
        (1.06, 0.195, 0.132, 0.01),
        (1.18, 0.205, 0.138, 0.30),
        (1.30, 0.225, 0.135, 0.48),
        (1.39, 0.222, 0.118, 0.62),
        (1.435, 0.140, 0.098, 0.74),
        (1.475, 0.088, 0.088, 0.80),
    ];
    let ring = |v: f32| {
        let at = v * (rings.len() - 1) as f32;
        let i = (at as usize).min(rings.len() - 2);
        let (k, a, b) = (at - i as f32, rings[i], rings[i + 1]);
        let mix = |a: f32, b: f32| a + (b - a) * k;
        (
            mix(a.0, b.0) - drop,
            mix(a.1, b.1),
            mix(a.2, b.2),
            mix(a.3, b.3),
        )
    };
    let shell = |u: f32, v: f32, inset: f32| {
        let (y, w, d, open) = ring(v);
        // From one edge of the front (-Z) round the back to the other.
        let a = open + (TAU - 2.0 * open) * u;
        let (s, c) = a.sin_cos();
        // Squarer than an ellipse: shoulders and a flat back.
        let square = |x: f32| x.signum() * x.abs().powf(0.82);
        // Cloth hangs in folds towards the hem.
        let fold = 0.007 * (a * 7.0).sin() * (1.0 - v).powi(2);
        let at = Vec3::new(
            (w + fold - inset) * square(s),
            y,
            -(d + fold - inset) * square(c),
        );
        (at, [a * 0.2, y])
    };
    let [outside, inside, lapel] = grain.sheets;
    coat.sheet(outside.0, outside.1, |u, v| shell(1.0 - u, v, 0.0));
    coat.sheet(inside.0, inside.1, |u, v| shell(u, v, 0.012));
    // The collar stands up behind and falls into lapels.
    for side in [-1.0_f32, 1.0] {
        coat.sheet(lapel.0, lapel.1, |u, v| {
            let (y, w, d, open) = ring(0.42 + 0.56 * v);
            let a = open + 0.5 * u * (0.35 + v);
            let (s, c) = a.sin_cos();
            let out = 1.05 + 0.05 * u;
            let u_side = side * w * out * s.powf(0.82);
            let at = Vec3::new(
                u_side,
                y + 0.006,
                -d * out * c.abs().powf(0.82) * c.signum(),
            );
            (at, [u * 0.1, v * 0.4])
        });
    }
    if !grain.buttons {
        return;
    }
    for y in [1.04_f32, 0.93] {
        if y - drop > hem - drop + 0.05 {
            coat.rod(
                Vec3::new(0.018, y - drop, -0.142),
                Vec3::new(0.018, y - drop, -0.152),
                0.013,
                12,
            );
        }
    }
}

/// Trousers and shoes.
fn legs(coat: &mut Parts, shoes: &mut Parts, bearing: Bearing) {
    for side in [-1.0_f32, 1.0] {
        let [hip, knee, ankle] = leg(bearing, side);
        sleeve(coat, hip, knee, (0.092, 0.074));
        sleeve(coat, knee, ankle, (0.074, 0.062));
        if bearing == Bearing::Seated {
            coat.egg(Vec3::new(0.074, 0.074, 0.074), knee, Quat::IDENTITY);
        }
        let sole = Vec3::new(ankle.x, 0.0, ankle.z);
        shoes
            .egg(
                Vec3::new(0.047, 0.05, 0.135),
                sole + Vec3::new(0.0, 0.045, -0.065),
                Quat::from_rotation_y(-side * 0.12),
            )
            .cuboid(
                Vec3::new(0.08, 0.014, 0.25),
                sole + Vec3::new(0.0, 0.007, -0.06),
                Quat::from_rotation_y(-side * 0.12),
            );
    }
}

/// A tube of cloth from `a` to `b` with a few creases, round at its start.
fn sleeve(cloth: &mut Parts, a: Vec3, b: Vec3, (ra, rb): (f32, f32)) {
    let way = (b - a).normalize_or(Vec3::NEG_Y);
    let side = way.any_orthonormal_vector();
    let up = side.cross(way);
    let length = a.distance(b);
    cloth.add(
        &sphere_mesh(1.0, 9, 14),
        Mat4::from_scale_rotation_translation(Vec3::splat(ra * 0.985), Quat::IDENTITY, a),
    );
    cloth.sheet(14, 10, |u, v| {
        let turn = u * TAU;
        let crease = 0.0035 * (v * 21.0 + (turn * 2.0).sin() * 1.4).sin();
        let r = ra + (rb - ra) * v + crease;
        let round = side * turn.cos() + up * turn.sin();
        (a + way * (length * v) + round * r, [turn * ra, v * length])
    });
}

/// A glove at the end of an arm that comes from `elbow`, with its middle at `palm`.
fn glove(cotton: &mut Parts, elbow: Vec3, palm: Vec3, side: f32) {
    let way = (palm - elbow).normalize_or(Vec3::NEG_Y);
    let out = (Vec3::X - way * way.x).normalize_or(Vec3::Z);
    let back = out.cross(-way);
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(out, -way, back));
    cotton
        .cone(
            wrist(elbow, palm) - way * 0.03,
            palm - way * 0.03,
            0.034,
            0.036,
            16,
        )
        .egg(Vec3::new(0.043, 0.052, 0.021), palm, turn);
    for finger in 0..4_u8 {
        let x = -0.03 + 0.02 * f32::from(finger);
        let long = [0.062, 0.074, 0.071, 0.054][usize::from(finger)];
        let root = palm + out * x + way * 0.034;
        // A little bent, as a hand is that holds nothing.
        let knuckle = root + way * long * 0.55 - back * 0.006 * side;
        let tip = knuckle + way * long * 0.45 - back * 0.018 * side;
        cotton
            .rod(root, knuckle, 0.0105, 10)
            .rod(knuckle, tip, 0.0098, 10)
            .bead(0.0102, knuckle, turn)
            .bead(0.0098, tip, turn);
    }
    let thumb = palm - out * (0.036 * side) - way * 0.008;
    let end = thumb - out * (0.026 * side) + way * 0.042;
    cotton
        .rod(thumb, end, 0.0125, 10)
        .bead(0.0123, end, turn)
        .bead(0.0132, thumb, turn);
}

/// A hat whose brim lies in the plane of its origin, and its band.
fn hat_of(hat: &mut Parts, band: &mut Parts, kind: Hat, sides: u32) {
    // Radius and height, from the inside of the crown out over the brim to the top.
    let (profile, round, tall): (&[(f32, f32)], f32, f32) = match kind {
        Hat::Bowler => (
            &[
                (0.088, 0.004),
                (0.128, 0.004),
                (0.144, 0.016),
                (0.146, 0.024),
                (0.128, 0.014),
                (0.096, 0.012),
                (0.095, 0.05),
                (0.092, 0.085),
                (0.077, 0.115),
                (0.045, 0.131),
                (0.001, 0.135),
            ],
            0.097,
            0.034,
        ),
        Hat::Top => (
            &[
                (0.088, 0.002),
                (0.132, 0.004),
                (0.148, 0.018),
                (0.149, 0.024),
                (0.130, 0.012),
                (0.093, 0.010),
                (0.089, 0.07),
                (0.092, 0.15),
                (0.099, 0.176),
                (0.094, 0.182),
                (0.001, 0.180),
            ],
            0.094,
            0.042,
        ),
        Hat::Trilby => (
            &[
                (0.090, 0.004),
                (0.136, -0.004),
                (0.154, 0.004),
                (0.153, 0.010),
                (0.128, 0.008),
                (0.097, 0.012),
                (0.093, 0.06),
                (0.084, 0.106),
                (0.062, 0.118),
                (0.030, 0.104),
                (0.001, 0.098),
            ],
            0.098,
            0.038,
        ),
        Hat::Cloche => (
            &[
                (0.098, -0.030),
                (0.112, -0.034),
                (0.118, -0.024),
                (0.112, 0.006),
                (0.106, 0.040),
                (0.094, 0.080),
                (0.070, 0.108),
                (0.036, 0.120),
                (0.001, 0.122),
            ],
            0.113,
            0.030,
        ),
    };
    hat.turned(profile, sides, Vec3::ZERO, Quat::IDENTITY);
    // Its inside, seen from below.
    let inside: Vec<(f32, f32)> = (0..=8)
        .map(|k| {
            let a = f32::from(k as u8) / 8.0 * PI * 0.5;
            (0.0885 * a.cos().max(0.01), 0.004 + 0.1 * a.sin())
        })
        .collect();
    band.turned(&inside, sides.min(16), Vec3::ZERO, Quat::IDENTITY);
    band.turned(
        &[
            (round, tall - 0.016),
            (round + 0.003, tall - 0.014),
            (round + 0.002, tall + 0.014),
            (round - 0.002, tall + 0.016),
        ],
        sides,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    if kind == Hat::Cloche && sides == ROUND {
        for petal in 0..5_u8 {
            let a = f32::from(petal) / 5.0 * TAU;
            band.egg(
                Vec3::new(0.008, 0.02, 0.014),
                Vec3::new(0.118, tall + 0.02 * a.sin(), 0.02 * a.cos()),
                Quat::from_rotation_x(-a),
            );
        }
    }
}
