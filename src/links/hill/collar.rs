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

/// A bolted steel flange round the tube, `offset` metres out from the skin, with stiffening
/// gusset ribs and a secondary outer retention band.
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
    // Secondary outer collar band and radial stiffening gussets gripping the tube sleeve.
    hoop(
        steel,
        centre + c.out * 0.22,
        c.out,
        right,
        up,
        (TUBE - 0.01, TUBE + width * 0.65),
        0.04,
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
        if k % 2 == 0 {
            steel.beam(
                centre + o * (TUBE + width * 0.72) + c.out * 0.02,
                centre + o * (TUBE + 0.05) + c.out * 0.24,
                0.04,
                0.06,
            );
        }
    }
}

/// A cut-stone breach arch (radiating voussoirs, projecting keystone, and heavy stone sill)
/// framing where a slide tube passes through a masonry wall.
pub(super) fn stone_arch(stone: &mut Batch, c: &Crossing, normal: Vec3) {
    let side = Vec3::Y.cross(normal).normalize_or(Vec3::X);
    let wall = c.at + normal * 0.08;
    let inner = TUBE + 0.14;
    // Nine radiating wedge voussoirs across the upper arch, with a proud keystone at the crown.
    const VOUSSOIRS: usize = 9;
    for i in 0..VOUSSOIRS {
        let a = PI * (i as f32 + 0.5) / VOUSSOIRS as f32;
        let radial = side * -a.cos() + Vec3::Y * a.sin();
        let tang = side * a.sin() + Vec3::Y * a.cos();
        let rot = Quat::from_mat4(&Mat4::from_cols(
            normal.extend(0.0),
            radial.extend(0.0),
            tang.extend(0.0),
            Vec3::ZERO.extend(1.0),
        ));
        let keystone = i == VOUSSOIRS / 2;
        let h_rad = if keystone { 0.25 } else { 0.19 };
        let depth = if keystone { 0.16 } else { 0.11 };
        let pos = wall + radial * (inner + h_rad * 0.92) + normal * (depth * 0.5);
        stone.cuboid(pos, Vec3::new(depth, h_rad, 0.21), rot);
    }
    // Flanking jamb quoins and a heavy projecting stone sill ledge under the breach.
    let turn = Quat::from_mat4(&Mat4::from_cols(
        normal.extend(0.0),
        Vec3::Y.extend(0.0),
        side.extend(0.0),
        Vec3::ZERO.extend(1.0),
    ));
    for s in [-1.0_f32, 1.0] {
        for y in [-0.32_f32, -0.78] {
            stone.cuboid(
                wall + side * (s * (inner + 0.19)) + Vec3::Y * y + normal * 0.055,
                Vec3::new(0.11, 0.21, 0.19),
                turn,
            );
        }
    }
    stone.cuboid(
        wall - Vec3::Y * (inner + 0.08) + normal * 0.11,
        Vec3::new(0.17, 0.13, inner + 0.42),
        turn,
    );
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
