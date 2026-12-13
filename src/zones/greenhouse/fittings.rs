//! The repeated fittings the props are made of: railings, pots, valves, and the algae and
//! moss decals.

use relic::prelude::*;

use super::WATER_Y;
use super::geo::{Builder, Rng};
use super::shell::Rect;

/// An iron railing from `a` to `c`, a metre high, leaning by `lean` at the top.
pub(super) fn railing(b: &mut Builder, rng: &mut Rng, a: Vec3, c: Vec3, lean: Vec3) {
    let length = (c - a).length();
    let posts = (length / 1.15).ceil().max(1.0) as i32;
    let up = Vec3::Y * 0.98 + lean;
    for i in 0..=posts {
        let p = a.lerp(c, i as f32 / posts as f32);
        b.beam(p, p + up * 1.06, 0.045, 0.045, Vec3::X);
        b.cube(p + up * 1.1, Vec3::splat(0.07));
    }
    for h in [0.12, 0.98] {
        b.beam(a + up * h, c + up * h, 0.03, 0.045, Vec3::Y);
    }
    let bars = (length / 0.13) as i32;
    for i in 1..bars {
        if rng.chance(0.05) {
            continue;
        }
        let p = a.lerp(c, i as f32 / bars as f32);
        b.beam(p + up * 0.12, p + up * 0.98, 0.018, 0.018, Vec3::X);
    }
}

/// A terracotta pot of rim radius `r` standing at `base` along `axis`.
pub(super) fn pot(b: &mut Builder, base: Vec3, axis: Vec3, r: f32) {
    let h = r * 1.75;
    b.lathe_along(
        base,
        axis,
        &[
            (r * 0.62, 0.0),
            (r * 0.93, h * 0.8),
            (r * 1.02, h * 0.82),
            (r * 1.02, h),
            (r * 0.9, h),
            (r * 0.84, h * 0.84),
        ],
        12,
    );
    b.disc(base + axis.normalize() * (h * 0.84), axis, r * 0.85, 12);
    b.disc(base, -axis, r * 0.62, 12);
}

/// A handwheel valve on a pipe at `at`, its spindle along `axis`.
pub(super) fn valve(b: &mut Builder, at: Vec3, axis: Vec3) {
    let axis = axis.normalize();
    b.rod(at, at + axis * 0.16, 0.014, 6);
    b.cube(at, Vec3::splat(0.085));
    let hub = at + axis * 0.16;
    b.ring(hub, axis, 0.075, 0.011, 12);
    let pick = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
    let u = axis.cross(pick).normalize();
    let v = axis.cross(u);
    for spoke in [u, v] {
        b.beam(hub - spoke * 0.075, hub + spoke * 0.075, 0.012, 0.012, axis);
    }
}

/// Vertical strips of the waterline texture along the wall from `a` to `c`, facing `normal`.
pub(super) fn tide(b: &mut Builder, a: Vec3, c: Vec3, normal: Vec3, height: f32) {
    let length = (c - a).length();
    let (lo, hi) = (WATER_Y - 0.01, WATER_Y + height);
    let off = normal * 0.006;
    let u0 = a.x * 0.37 + a.z * 0.41;
    b.quad(
        [
            Vec3::new(a.x, lo, a.z) + off,
            Vec3::new(c.x, lo, c.z) + off,
            Vec3::new(c.x, hi, c.z) + off,
            Vec3::new(a.x, hi, a.z) + off,
        ],
        [
            Vec2::new(u0, 1.0),
            Vec2::new(u0 + length / 2.6, 1.0),
            Vec2::new(u0 + length / 2.6, 0.02),
            Vec2::new(u0, 0.02),
        ],
        normal,
    );
}

/// The waterline around the outside of `r`.
pub(super) fn tide_around(b: &mut Builder, r: Rect, height: f32) {
    let (x0, z0, x1, z1) = (r.min.x, r.min.y, r.max.x, r.max.y);
    tide(
        b,
        Vec3::new(x0, 0.0, z0),
        Vec3::new(x1, 0.0, z0),
        Vec3::NEG_Z,
        height,
    );
    tide(
        b,
        Vec3::new(x1, 0.0, z1),
        Vec3::new(x0, 0.0, z1),
        Vec3::Z,
        height,
    );
    tide(
        b,
        Vec3::new(x0, 0.0, z1),
        Vec3::new(x0, 0.0, z0),
        Vec3::NEG_X,
        height,
    );
    tide(
        b,
        Vec3::new(x1, 0.0, z0),
        Vec3::new(x1, 0.0, z1),
        Vec3::X,
        height,
    );
}

/// A flat moss patch of `size` on a surface at `at`.
pub(super) fn moss_patch(b: &mut Builder, yaw: f32, at: Vec3, size: Vec2) {
    let (s, c) = yaw.sin_cos();
    let corner = |x: f32, z: f32| {
        at + Vec3::new(
            (x * c - z * s) * size.x * 0.5,
            0.005,
            (x * s + z * c) * size.y * 0.5,
        )
    };
    b.card(
        [
            corner(-1.0, -1.0),
            corner(-1.0, 1.0),
            corner(1.0, 1.0),
            corner(1.0, -1.0),
        ],
        Vec2::ZERO,
        Vec2::ONE,
    );
}
