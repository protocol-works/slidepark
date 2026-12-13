//! Where a slide passes through a wall or a roof: finding the place, and the steel that was
//! fitted round the tube when the hole was cut.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, hoop};
use super::super::slides;

/// Outer radius of a flume where it passes through a building.
pub(super) const TUBE: f32 = 1.0;

/// A place where a slide passes through the skin of a building.
#[derive(Clone, Copy, Debug)]
pub(super) struct Crossing {
    /// The centre of the tube at the skin.
    pub at: Vec3,
    /// The tube's direction there, pointing away from the building.
    pub out: Vec3,
}

impl Crossing {
    /// Distance from `p` to the tube's axis.
    pub(super) fn distance(&self, p: Vec3) -> f32 {
        let d = p - self.at;
        (d - self.out * d.dot(self.out)).length()
    }

    /// Two unit vectors across the tube.
    fn across(&self) -> (Vec3, Vec3) {
        let right = self.out.cross(Vec3::Y).normalize_or(Vec3::X);
        (right, right.cross(self.out))
    }
}

/// Where slide `index` leaves the building it starts in (`leaving`) or enters the one it ends
/// in, given a test for being `inside` that building.
pub(super) fn crossing(
    index: usize,
    leaving: bool,
    inside: impl Fn(Vec3) -> bool,
) -> Option<Crossing> {
    let rail = slides::rails().get(index)?;
    let length = rail.length();
    let at = |d: f32| if leaving { d } else { length - d };
    let mut d = 0.0;
    while d < 30.0 {
        if !inside(rail.position(at(d))) {
            let s = at(d);
            let tangent = rail.tangent(s);
            return Some(Crossing {
                at: rail.position(s),
                out: if leaving { tangent } else { -tangent },
            });
        }
        d += 0.05;
    }
    None
}

/// A bolted steel flange round the tube, `offset` metres out from the skin.
pub(super) fn flange(steel: &mut Batch, c: &Crossing, offset: f32, width: f32) {
    let (right, up) = c.across();
    let centre = c.at + c.out * offset;
    hoop(
        steel,
        centre,
        c.out,
        right,
        up,
        (TUBE - 0.02, TUBE + width),
        0.05,
        PI,
        24,
    );
    for k in 0..12 {
        let a = k as f32 / 12.0 * TAU;
        let o = right * a.cos() + up * a.sin();
        steel.cuboid(
            centre + o * (TUBE + width * 0.55) + c.out * 0.07,
            Vec3::splat(0.035),
            Quat::IDENTITY,
        );
    }
}

/// A point on the skin (the plane through the crossing with `normal`) straight along the
/// tube from the point at `angle` round it and `radius` from its axis.
fn on_skin(c: &Crossing, normal: Vec3, angle: f32, radius: f32) -> Vec3 {
    let (right, up) = c.across();
    let o = (right * angle.cos() + up * angle.sin()) * radius;
    let slope = c.out.dot(normal);
    let slope = slope.signum() * slope.abs().max(0.3);
    c.at + o - c.out * (o.dot(normal) / slope)
}

/// Sheet flashing lying on the skin round the tube, `width` wide and a little proud.
pub(super) fn flashing(steel: &mut Batch, c: &Crossing, normal: Vec3, width: f32) {
    const SEGMENTS: u32 = 28;
    let lift = normal * 0.04;
    for k in 0..SEGMENTS {
        let a = |j: u32| j as f32 / SEGMENTS as f32 * TAU;
        let (a0, a1) = (a(k), a(k + 1));
        let p = [
            on_skin(c, normal, a0, TUBE) + lift,
            on_skin(c, normal, a1, TUBE) + lift,
            on_skin(c, normal, a1, TUBE + width) + lift,
            on_skin(c, normal, a0, TUBE + width) + lift,
        ];
        steel.quad(p, [[a0, 0.0], [a1, 0.0], [a1, width], [a0, width]], normal);
    }
}
