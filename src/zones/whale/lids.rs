//! Her upper eyelids: a cap over either ball, that she blinks with.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::body::{self, Skinned};
use super::kit::{Rng, fix_winding, sheet, smooth};
use super::swim::{self, Moment};

/// How far an upper lid turns back from over the eye, radians.
const OPEN: f32 = 2.0;

/// How the lid on `side` (`1.0` for the right one) is turned at the moment `now`, from closed.
pub fn open(side: f32, now: &Moment) -> Quat {
    Quat::from_axis_angle(hinge(side).0, OPEN * (1.0 - shut(now)))
}

/// What an eye's lid turns about, so that it goes up from over the ball, and which way up is there.
/// `side` is `1.0` for the right one.
fn hinge(side: f32) -> (Vec3, Vec3) {
    let (_, out) = body::eye(side);
    let up = (Vec3::Y - out * out.y).normalize_or(Vec3::Y);
    (out.cross(up), up)
}

/// How far her eyes are closed, `0.0..=1.0`: heavy lids when she lies still, and a blink every few
/// seconds, quick as she swims and slow as she rests.
fn shut(now: &Moment) -> f32 {
    const EVERY: f32 = 4.6;
    let round = (now.time / EVERY).floor();
    let began = Rng::new(round.max(0.0) as u32).unit() * (EVERY - 1.2);
    let gone = (now.time - round * EVERY - began) / (1.0 + 0.9 * now.calm);
    let blink = smooth(0.0, 0.13, gone) * smooth(0.46, 0.19, gone);
    let heavy = 0.05 + 0.10 * now.calm;
    heavy + (1.0 - heavy) * blink
}

/// The upper lids, closed: a cap over each ball, in the skin that is round it.
pub fn lids(skin: &mut Skinned) {
    for (bone, side) in [(swim::LIDS, 1.0_f32), (swim::LIDS + 1, -1.0)] {
        let (_, out) = body::eye(side);
        let (_, up) = hinge(side);
        let along = up.cross(out);
        let middle = swim::bind(bone);
        let cap = |u: f32, v: f32| {
            // From well over the ball down to its lower edge, and from corner to corner.
            let (a, b) = (1.25 - 2.42 * v, (u * 2.0 - 1.0) * 1.42);
            let ring = 0.0615 * body::GROWN * b.cos();
            let x = 0.0735 * body::GROWN * b.sin();
            let p = middle + along * x + (up * a.sin() + out * a.cos()) * ring;
            let from = if side > 0.0 {
                body::EYE.1
            } else {
                TAU - body::EYE.1
            };
            let s = body::EYE.0 + (along * x).z / body::LENGTH;
            (p, body::texel(s, from - side * (0.17 + 0.05 * a)))
        };
        let mut mesh = sheet(20, 18, cap);
        for v in &mut mesh.vertices {
            let p = Vec3::from(v.pos) - middle;
            v.normal = p.normalize_or(out).to_array();
        }
        fix_winding(&mut mesh);
        skin.add(mesh, |_| ([bone as u16, 0, 0, 0], [1.0, 0.0, 0.0, 0.0]));
    }
}
