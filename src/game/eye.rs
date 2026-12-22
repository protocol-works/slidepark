//! Camera poses ([`Eye`]) and smooth curve/easing helpers for on-rails entries, landings, and
//! tram doors.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use crate::links::door::SLIDE_SECONDS;
use crate::links::join::Placement;
use crate::player;

/// A point of view: where the eye is and how the head is turned.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    /// Eye position.
    pub at: Vec3,
    /// Orientation of the head: it looks along its `-Z` with `+Y` up.
    pub turn: Quat,
    /// Vertical field of view in radians.
    pub fov: f32,
}

impl Eye {
    /// The eye at `at` looking along `forward` with `up` overhead.
    pub fn looking(at: Vec3, forward: Vec3, up: Vec3, fov: f32) -> Self {
        let forward = forward.normalize_or(Vec3::NEG_Z);
        let right = forward.cross(up).normalize_or(Vec3::X);
        let turn = Quat::from_mat4(&Mat4::from_cols(
            right.extend(0.0),
            right.cross(forward).extend(0.0),
            (-forward).extend(0.0),
            Mat4::IDENTITY.w_axis,
        ));
        Self {
            at,
            turn: turn.normalize(),
            fov,
        }
    }

    /// The point of view of `camera`.
    pub fn of(camera: &Camera) -> Self {
        let fov = match camera.projection {
            Projection::Perspective { fov_y_rad, .. } => fov_y_rad,
            Projection::Orthographic { .. } | Projection::AsymmetricPerspective { .. } => {
                player::FOV_Y
            }
        };
        Self::looking(camera.eye, camera.target - camera.eye, camera.up, fov)
    }

    /// The direction of view.
    pub fn forward(&self) -> Vec3 {
        self.turn * Vec3::NEG_Z
    }

    /// This point of view moved by `place`.
    pub(super) fn placed(&self, place: &Placement) -> Self {
        Self {
            at: place.point(self.at),
            turn: (place.rotation * self.turn).normalize(),
            fov: self.fov,
        }
    }

    /// The head turned and the lens changed from `self` to `to` by `k`; the position is
    /// `at`.
    pub(super) fn turned(&self, to: &Self, k: f32, at: Vec3) -> Self {
        Self {
            at,
            turn: self.turn.slerp(to.turn, k),
            fov: self.fov + (to.fov - self.fov) * k,
        }
    }

    /// Like [`Self::turned`] between two level points of view, and level all the way: the head goes
    /// round and up by itself, so the horizon never tilts.
    pub(super) fn turned_level(&self, to: &Self, k: f32, at: Vec3) -> Self {
        let level = |eye: &Self| (eye.turn * Vec3::X).y.abs() < 0.02;
        if !(level(self) && level(to)) {
            return self.turned(to, k, at);
        }
        let angles = |eye: &Self| {
            let dir = eye.forward();
            ((-dir.x).atan2(-dir.z), dir.y.clamp(-1.0, 1.0).asin())
        };
        let ((yaw, pitch), (to_yaw, to_pitch)) = (angles(self), angles(to));
        let around = (to_yaw - yaw + PI).rem_euclid(TAU) - PI;
        Self {
            at,
            turn: Quat::from_rotation_y(yaw + around * k)
                * Quat::from_rotation_x(pitch + (to_pitch - pitch) * k),
            fov: self.fov + (to.fov - self.fov) * k,
        }
    }

    pub(super) fn camera(&self, aspect: f32) -> Camera {
        Camera::perspective(
            self.at,
            self.at + self.forward(),
            self.turn * Vec3::Y,
            self.fov,
            aspect,
            0.05,
            900.0,
        )
    }
}

/// `0..=1` eased at both ends.
pub(super) fn ease(k: f32) -> f32 {
    let k = k.clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The point at `k` of a path that leaves `p0` with velocity `v0` and reaches `p1` with
/// velocity `v1` after `seconds`.
pub(super) fn hermite(p0: Vec3, v0: Vec3, p1: Vec3, v1: Vec3, seconds: f32, k: f32) -> Vec3 {
    let k = k.clamp(0.0, 1.0);
    let (k2, k3) = (k * k, k * k * k);
    p0 * (2.0 * k3 - 3.0 * k2 + 1.0)
        + v0 * (seconds * (k3 - 2.0 * k2 + k))
        + p1 * (3.0 * k2 - 2.0 * k3)
        + v1 * (seconds * (k3 - k2))
}

/// The point at `k` of a smooth path through `p`, from the first point to the last.
pub(super) fn through(p: [Vec3; 4], k: f32) -> Vec3 {
    let x = k.clamp(0.0, 1.0) * 3.0;
    let i = (x.floor() as usize).min(2);
    let t = x - i as f32;
    let at = |j: isize| p[j.clamp(0, 3) as usize];
    let i = i as isize;
    let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
    0.5 * ((2.0 * p1)
        + (p2 - p0) * t
        + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t * t
        + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t * t * t)
}

/// A value from `0.0` to `1.0` over `u` in `0..=1` that leaves `0.0` with slope `from` and
/// reaches `1.0` with slope `to`: a walk that starts or ends in motion.
pub(super) fn paced(u: f32, from: f32, to: f32) -> f32 {
    let u = u.clamp(0.0, 1.0);
    let (u2, u3) = (u * u, u * u * u);
    (3.0 * u2 - 2.0 * u3) + from * (u3 - 2.0 * u2 + u) + to * (u3 - u2)
}

/// `y`, kept above `floor`: unchanged well above it, levelling out smoothly over `soft`
/// metres as it nears it.
pub(super) fn soft_floor(y: f32, floor: f32, soft: f32) -> f32 {
    let over = y - floor;
    if over >= soft {
        y
    } else {
        // A smooth curve from (−∞, floor) to (soft, floor + soft) with slope 1 at the end.
        floor + soft * (((over - soft) / soft).exp())
    }
}

/// How far a door stands open `t` seconds after it began to open, shutting again after
/// `shut_at`.
pub(super) fn door_open(t: f32, shut_at: f32) -> f32 {
    (t / SLIDE_SECONDS)
        .min(1.0 - (t - shut_at) / SLIDE_SECONDS)
        .clamp(0.0, 1.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_hermite_path_keeps_its_ends_and_its_speeds() {
        let (p0, v0) = (Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.0, 0.0, -2.0));
        let (p1, v1) = (Vec3::new(4.0, 1.0, -2.0), Vec3::new(3.0, 0.0, 0.0));
        let at = |k: f32| hermite(p0, v0, p1, v1, 2.0, k);
        assert!((at(0.0) - p0).length() < 1e-5 && (at(1.0) - p1).length() < 1e-5);
        let h = 1e-3;
        assert!(((at(h) - at(0.0)) / (h * 2.0) - v0).length() < 0.02);
        assert!(((at(1.0) - at(1.0 - h)) / (h * 2.0) - v1).length() < 0.02);
    }

    #[test]
    fn a_path_through_points_starts_and_ends_on_them() {
        let p = [
            Vec3::ZERO,
            Vec3::X,
            Vec3::new(2.0, 1.0, 0.0),
            Vec3::new(3.0, 1.0, 1.0),
        ];
        assert!((through(p, 0.0) - p[0]).length() < 1e-5);
        assert!((through(p, 1.0 / 3.0) - p[1]).length() < 1e-4);
        assert!((through(p, 1.0) - p[3]).length() < 1e-5);
    }

    #[test]
    fn an_eye_keeps_its_view_through_a_camera() {
        let eye = Eye::looking(
            Vec3::new(1.0, 2.0, 3.0),
            Vec3::new(0.3, -0.2, -0.9),
            Vec3::Y,
            1.0,
        );
        let back = Eye::of(&eye.camera(1.6));
        assert!((back.forward() - eye.forward()).length() < 1e-4);
        assert!((back.at - eye.at).length() < 1e-6 && (back.fov - 1.0).abs() < 1e-6);
    }

    #[test]
    fn a_head_that_turns_level_never_tilts() {
        let look = |dir: Vec3| Eye::looking(Vec3::ZERO, dir, Vec3::Y, 1.0);
        let (down, aside) = (look(Vec3::new(0.0, -0.8, -1.0)), look(Vec3::X));
        for step in 0..=10 {
            let eye = down.turned_level(&aside, step as f32 / 10.0, Vec3::ZERO);
            assert!((eye.turn * Vec3::X).y.abs() < 1e-5);
        }
        let end = down.turned_level(&aside, 1.0, Vec3::ZERO);
        assert!((end.forward() - aside.forward()).length() < 1e-4);
        let start = down.turned_level(&aside, 0.0, Vec3::ZERO);
        assert!((start.forward() - down.forward()).length() < 1e-4);
    }

    #[test]
    fn a_soft_floor_keeps_above_and_joins_smoothly() {
        assert_eq!(soft_floor(3.0, 1.0, 0.2), 3.0);
        assert!((soft_floor(1.2, 1.0, 0.2) - 1.2).abs() < 1e-6);
        assert!(soft_floor(-5.0, 1.0, 0.2) >= 1.0);
        let h = 1e-3;
        let slope = (soft_floor(1.2, 1.0, 0.2) - soft_floor(1.2 - h, 1.0, 0.2)) / h;
        assert!((slope - 1.0).abs() < 0.01);
    }

    #[test]
    fn a_door_opens_then_shuts() {
        assert_eq!(door_open(0.0, 2.0), 0.0);
        assert_eq!(door_open(1.0, 2.0), 1.0);
        assert!(door_open(2.0 + SLIDE_SECONDS * 0.5, 2.0) < 0.6);
        assert_eq!(door_open(4.0, 2.0), 0.0);
    }
}
