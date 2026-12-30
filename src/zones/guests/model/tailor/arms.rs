//! The arms of a guest: sleeves, cuffs and the gloves in them.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::Style;
use super::super::cloth::{self, Piece};
use super::{Cloths, Grain, ball, bead};
use crate::interact::kit::Parts;

/// How the fingers of a glove are.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::zones::guests) enum Fingers {
    /// All bent alike: hardly at `0.0`, and round what they hold at `1.0`.
    Bent(f32),
    /// The first one out, the others shut under the thumb.
    Pointing,
}

/// Where a sleeve ends and the glove shows.
fn wrist(elbow: Vec3, palm: Vec3) -> Vec3 {
    elbow.lerp(palm, 0.76)
}

/// The upper half of an arm, from the shoulder to the elbow. A gown has a short sleeve, and gloves
/// that go up to that.
pub(in crate::zones::guests::model) fn upper(
    cloths: &mut Cloths,
    a: Vec3,
    b: Vec3,
    style: Style,
    grain: &Grain,
) {
    if style == Style::Gown {
        let short = (a, a.lerp(b, 0.42));
        let long = (a.lerp(b, 0.52), b);
        sleeve(
            &mut cloths.coat,
            cloth::SLEEVE,
            short,
            (0.066, 0.078),
            grain,
        );
        sleeve(
            &mut cloths.cotton,
            cloth::GLOVE,
            long,
            (0.042, 0.036),
            grain,
        );
    } else {
        sleeve(
            &mut cloths.coat,
            cloth::SLEEVE,
            (a, b),
            (0.072, 0.058),
            grain,
        );
    }
}

/// The lower half, from the elbow to a hand whose middle is at `palm`; `side` is `1.0` for a right
/// one.
pub(in crate::zones::guests::model) fn fore(
    cloths: &mut Cloths,
    elbow: Vec3,
    palm: Vec3,
    side: f32,
    style: Style,
    grain: &Grain,
) {
    let end = wrist(elbow, palm);
    if style == Style::Gown {
        let glove = &mut cloths.cotton;
        sleeve(glove, cloth::GLOVE, (elbow, end), (0.036, 0.030), grain);
    } else {
        let coat = &mut cloths.coat;
        sleeve(coat, cloth::FORE, (elbow, end), (0.058, 0.05), grain);
        // A finger's breadth of cuff.
        let way = (palm - elbow).normalize_or(Vec3::NEG_Y);
        let sides = grain.sleeve.0.max(8);
        cloth::GLOVE.cut(&mut cloths.cotton, |cotton| {
            cotton.cone(end - way * 0.02, end + way * 0.014, 0.041, 0.042, sides);
        });
    }
    cloth::GLOVE.cut(&mut cloths.cotton, |cotton| match grain.finger {
        Some(corners) => glove(cotton, elbow, palm, (side, Fingers::Bent(0.0)), corners, grain.ball),
        None => mitten(cotton, elbow, palm),
    });
}

/// A glove alone, at the end of an arm that hangs from the origin to `palm`, with its fingers as they are to be.
pub(in crate::zones::guests::model) fn hand(cotton: &mut Parts, palm: Vec3, side: f32, fingers: Fingers) {
    cloth::GLOVE.cut(cotton, |cotton| {
        glove(cotton, Vec3::ZERO, palm, (side, fingers), 6, (6, 9));
    });
}

/// A tube of cloth from `a` to `b` with a few creases, round at its start.
pub(in crate::zones::guests::model) fn sleeve(
    cloth: &mut Parts,
    piece: Piece,
    (a, b): (Vec3, Vec3),
    (ra, rb): (f32, f32),
    grain: &Grain,
) {
    // A long glove lies closer than a sleeve.
    let deep = if ra < 0.045 { 0.0011 } else { 0.0035 };
    let way = (b - a).normalize_or(Vec3::NEG_Y);
    let side = way.any_orthonormal_vector();
    let up = side.cross(way);
    let length = a.distance(b);
    ball(cloth, ra * 0.985, a, grain.ball);
    // The creases that a coarse one has no corners for are in the cloth.
    let metre = 1.0 / piece.scale();
    piece.cut(cloth, |cloth| {
        cloth.sheet(grain.sleeve.0, grain.sleeve.1, |u, v| {
            let turn = u * TAU;
            let crease = deep * (v * 21.0 + (turn * 2.0).sin() * 1.4).sin();
            let r = ra + (rb - ra) * v + crease;
            let round = side * turn.cos() + up * turn.sin();
            let uv = [turn * ra * metre, v * length * metre];
            (a + way * (length * v) + round * r, uv)
        });
    });
}

/// A glove from further off.
fn mitten(cotton: &mut Parts, elbow: Vec3, palm: Vec3) {
    let way = (palm - elbow).normalize_or(Vec3::NEG_Y);
    let turn = Quat::from_rotation_arc(Vec3::Y, way);
    cotton.add(
        &sphere_mesh(1.0, 5, 6),
        Mat4::from_scale_rotation_translation(
            Vec3::new(0.044, 0.105, 0.03),
            turn,
            palm + way * 0.025,
        ),
    );
}

/// A glove at the end of an arm that comes from `elbow`, with its middle at `palm`.
fn glove(cotton: &mut Parts, elbow: Vec3, palm: Vec3, (side, fingers): (f32, Fingers), corners: u32, knob: (u32, u32)) {
    let way = (palm - elbow).normalize_or(Vec3::NEG_Y);
    let out = (Vec3::X - way * way.x).normalize_or(Vec3::Z);
    let palmar = out.cross(-way);
    let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(out, -way, palmar));
    cotton
        .cone(
            wrist(elbow, palm) - way * 0.03,
            palm - way * 0.03,
            0.034,
            0.036,
            corners * 2,
        )
        .add(
            &sphere_mesh(1.0, knob.0 + 2, knob.1 + 2),
            Mat4::from_scale_rotation_translation(Vec3::new(0.043, 0.052, 0.021), turn, palm),
        );
    let small = (4, corners);
    let curl = match fingers {
        Fingers::Bent(by) => by,
        Fingers::Pointing => 1.35,
    };
    for finger in 0..4_u8 {
        let x = -0.03 + 0.02 * f32::from(finger);
        let long = [0.062, 0.074, 0.071, 0.054][usize::from(finger)];
        let root = palm + out * x + way * 0.034;
        // The first is beside the thumb. It is straight, and a little stouter than it would be: it is to be seen from
        // across a square.
        let points = fingers == Fingers::Pointing && usize::from(finger) == if side > 0.0 { 0 } else { 3 };
        if points {
            let tip = root + way * 0.092;
            cotton.rod(root - way * 0.01, tip, 0.0135, corners);
            bead(cotton, 0.0135, tip, small);
            continue;
        }
        // A little bent, as a hand is that holds nothing.
        let bent = |by: f32| way * (by * curl).cos() + palmar * (by * curl).sin();
        let knuckle = root + bent(0.75) * long * 0.55 + palmar * 0.006;
        let tip = knuckle + bent(1.85) * long * 0.45 + palmar * 0.018 * (1.0 - curl);
        cotton
            .rod(root, knuckle, 0.0105, corners)
            .rod(knuckle, tip, 0.0098, corners);
        bead(cotton, 0.0102, knuckle, small);
        bead(cotton, 0.0098, tip, small);
    }
    let thumb = palm - out * (0.036 * side) - way * 0.008;
    let end = thumb - out * (0.026 * side * (1.0 - 1.3 * curl)) + way * 0.042 + palmar * (0.034 * curl);
    cotton.rod(thumb, end, 0.0125, corners);
    bead(cotton, 0.0123, end, small);
    bead(cotton, 0.0132, thumb, small);
}
