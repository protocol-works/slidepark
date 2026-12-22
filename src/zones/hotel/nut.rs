//! A coconut, which is in somebody's hand for most of the visit: an egg that is not quite round, in
//! its coir, with three eyes at one end.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::fall::smooth;
use super::kit::hash;
use crate::interact::kit::Parts;
use crate::interact::spec::{Item, Nature, Pose3};

/// Radius of a coconut.
pub const NUT: f32 = 0.084;
/// The eyes: how far from the pole, where round it, and how big.
const EYES: [(f32, f32, f32); 3] = [
    (0.50, 0.3, 0.0138),
    (0.44, 2.3, 0.0122),
    (0.50, 4.3, 0.0122),
];

fn eye(index: usize) -> Vec3 {
    let (polar, turn, _) = EYES[index];
    Vec3::new(
        polar.sin() * turn.cos(),
        polar.cos(),
        polar.sin() * turn.sin(),
    )
}

/// How far its shell is from its middle towards `way`; the eyes look along `+Y`.
fn reach(way: Vec3) -> f32 {
    let a = way.z.atan2(way.x);
    let waist = (1.0 - way.y * way.y).max(0.0).sqrt();
    // Three soft edges from pole to pole, one flat side, and a blunt tip.
    let ridges = 0.042 * (3.0 * a + 0.9).cos() + 0.022 * (2.0 * a + 0.4).sin();
    let lumps = 0.010 * (7.0 * a + 5.0 * way.y).sin() + 0.008 * (11.0 * way.y - 2.0 * a).sin();
    let tip = 0.115 * smooth((-way.y - 0.35) / 0.65);
    let brow = -0.03 * smooth((way.y - 0.5) / 0.5);
    let dents = (0..3).fold(0.0_f32, |deep, k| {
        let off = way.dot(eye(k)).clamp(-1.0, 1.0).acos();
        deep + 0.13 * smooth(1.35 * (1.0 - off / 0.33))
    });
    NUT * (0.97 + (ridges + lumps) * waist + tip + brow - dents)
}

/// The shell, `sides` round.
pub fn shell(parts: &mut Parts, at: Vec3, turn: Quat, sides: u32) {
    parts.sheet(sides, sides * 2 / 3, |u, w| {
        let (a, b) = (-u * TAU, 0.03 + w * (PI - 0.06));
        let way = Vec3::new(a.cos() * b.sin(), -b.cos(), a.sin() * b.sin());
        // The coir runs from pole to pole.
        (at + turn * (way * reach(way)), [a * NUT, -b * NUT * 1.2])
    });
    // What grows out of either end.
    for way in [Vec3::Y, Vec3::NEG_Y] {
        let end = at + turn * (way * (reach(way) - 0.0004));
        parts.bead(0.0044, end - turn * (way * 0.003), turn);
    }
}

/// Loose ends of the coir: most lie close, and the tip has a beard.
fn hair(parts: &mut Parts) {
    for k in 0..150_u32 {
        let h = |s: u32| hash(k, 2100 + s);
        let beard = k % 3 == 0;
        let high = if beard {
            -0.82 - 0.17 * h(1)
        } else {
            1.7 * h(1) - 0.9
        };
        let a = h(2) * TAU;
        let waist = (1.0_f32 - high * high).max(0.0).sqrt();
        let way = Vec3::new(a.cos() * waist, high, a.sin() * waist);
        if (0..3).any(|k| way.dot(eye(k)) > 0.945) {
            continue;
        }
        let root = way * (reach(way) - 0.001);
        let round = way.cross(Vec3::Y).normalize_or(Vec3::X);
        let down = round.cross(way).normalize_or(Vec3::Y);
        let down = if down.y > 0.0 { -down } else { down };
        let stands = if beard { 0.9 } else { 0.22 + 0.3 * h(3) };
        let ahead = (down + round * (h(4) - 0.5) * 1.3 + way * stands).normalize_or(down);
        let long = 0.014 + 0.026 * h(5);
        let middle = root + ahead * (long * 0.55) + way * (0.004 * h(6));
        let end = root + ahead * long + (round * (h(7) - 0.5) - way * 0.3) * 0.012;
        parts
            .cone(root, middle, 0.0006, 0.0005, 3)
            .cone(middle, end, 0.0005, 0.0001, 3);
    }
}

/// A coconut that starts at `home`; `coats` are the coir and what the eyes are made of.
pub fn coconut(
    scene: &mut Scene,
    [coir, dark]: [StandardMaterial; 2],
    home: Vec3,
    turn: Quat,
) -> Item {
    let mut nut = Parts::new();
    shell(&mut nut, Vec3::ZERO, Quat::IDENTITY, 48);
    hair(&mut nut);
    let mut eyes = Parts::new();
    for (k, (_, _, size)) in EYES.into_iter().enumerate() {
        let way = eye(k);
        let at = way * (reach(way) + 0.0004);
        let turn = Quat::from_rotation_arc(Vec3::Y, way);
        // A shallow bowl with a rim of its own shadow.
        eyes.turned(
            &[
                (size, 0.0062),
                (size * 0.8, 0.0034),
                (size * 0.5, 0.0012),
                (0.0004, 0.0004),
            ],
            22,
            at,
            turn,
        );
    }
    let home = Pose3::new(home, turn);
    let parts = vec![
        nut.spawn(scene, coir, "coconut", home),
        eyes.spawn(scene, dark, "coconut-eyes", home),
    ];
    Item {
        name: "coconut",
        parts,
        half: Vec3::splat(NUT),
        home,
        mass: 1.4,
        // In the hand it looks back.
        hold: Quat::from_rotation_y(-0.55) * Quat::from_rotation_x(1.15),
        nature: Nature {
            ball: true,
            ..Nature::PLAIN.with_bounce(0.3).with_density(0.7).kicked()
        },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_coconut_is_as_big_as_it_says_and_has_sunken_eyes() {
        for k in 0..2000_u32 {
            let (a, y) = (hash(k, 1) * TAU, 2.0 * hash(k, 2) - 1.0);
            let waist = (1.0 - y * y).sqrt();
            let way = Vec3::new(a.cos() * waist, y, a.sin() * waist);
            let far = reach(way);
            // The dents of the eyes may go deeper than the shell between them.
            let in_eye = (0..3).any(|k| way.dot(eye(k)).clamp(-1.0, 1.0).acos() < 0.33);
            let least = if in_eye { 0.74 } else { 0.82 };
            // What keeps a grey one grey reaches 1.12 of its size.
            assert!((least..1.12).contains(&(far / NUT)), "{far} at {a}, {y}");
        }
        for k in 0..3 {
            let beside = eye(k) + Vec3::new(0.0, -0.4, 0.0);
            assert!(reach(eye(k)) < reach(beside.normalize()) - 0.004);
        }
    }
}
