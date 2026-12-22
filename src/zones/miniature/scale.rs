//! The two sizes. Everything on the table is there once more outside the window, twenty times as
//! big and at the same instant. One map does it: the model of this loft, on the edge of the table,
//! lands exactly on the loft itself, and the loft on a far larger one that stands round it all.

use relic::prelude::*;

use crate::interact::spec::Pose3;

/// How many times as big everything is out there.
pub const TIMES: f32 = 20.0;
/// The one point that is in the same place at both sizes: just over the front edge of the table.
pub const FIX: Vec3 = Vec3::new(0.35, 0.9, 0.95);

/// The loft: half its width, where its front (the window) and its back are, the height of its low
/// side walls and of its ridge.
pub const LOFT_X: f32 = 4.6;
pub const LOFT_FRONT: f32 = -2.7;
pub const LOFT_BACK: f32 = 3.6;
pub const KNEE: f32 = 1.5;
pub const RIDGE: f32 = 5.0;

/// The table: its far corner and its near one, and how high it stands.
pub const TABLE_MIN: Vec2 = Vec2::new(-1.7, -1.25);
pub const TABLE_MAX: Vec2 = Vec2::new(1.7, 0.75);
pub const TABLE_TOP: f32 = 0.7;

/// The point the table rocks about, where the track of the tram leaves it for the tiny loft.
pub const HINGE: Vec3 = Vec3::new(0.36, 0.885, 0.0);
/// How far it rocks, in radians.
pub const ROCK: f32 = 0.078;

/// Where a point of the model is on the set outside.
pub fn outside(p: Vec3) -> Vec3 {
    FIX + (p - FIX) * TIMES
}

/// Where a point of the loft is in the model of the loft.
pub fn inside(p: Vec3) -> Vec3 {
    FIX + (p - FIX) / TIMES
}

/// The transform that makes `size` of what is modelled in the coordinates of the loft: `1.0` leaves
/// it, [`TIMES`] puts it outside, and one over that into the tiny loft.
pub fn grown(size: f32) -> Transform {
    Transform {
        position: FIX * (1.0 - size),
        scale: Vec3::splat(size),
        ..Transform::IDENTITY
    }
}

/// How the table stands, rocked by `tilt` radians: positive lowers its right end.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Rocked {
    /// Radians.
    pub tilt: f32,
}

impl Rocked {
    /// The turn.
    pub fn turn(self) -> Quat {
        Quat::from_rotation_z(-self.tilt)
    }

    /// Where a point fixed to the table is in the loft.
    pub fn place(self, p: Vec3) -> Vec3 {
        HINGE + self.turn() * (p - HINGE)
    }

    /// Where a point of the loft is on the table.
    pub fn back(self, p: Vec3) -> Vec3 {
        HINGE + self.turn().inverse() * (p - HINGE)
    }

    /// [`Self::place`] for something that also points somewhere.
    pub fn pose(self, pose: Pose3) -> Pose3 {
        Pose3::new(self.place(pose.position), self.turn() * pose.rotation)
    }

    /// The transform of everything that stands on the table, `size` times as big (see [`grown`]).
    pub fn transform(self, size: f32) -> Transform {
        let at = self.place(Vec3::ZERO);
        Transform {
            position: FIX + (at - FIX) * size,
            rotation: self.turn(),
            scale: Vec3::splat(size),
            ..Transform::IDENTITY
        }
    }
}

/// Whether something `radius` wide at `p`, a point of the loft, has its giant twin clear of the loft
/// itself: over the very edge of the table it would stand in the room.
pub fn has_twin(p: Vec3, radius: f32) -> bool {
    let low = inside(Vec3::new(-LOFT_X, 0.0, LOFT_FRONT)) - Vec3::splat(radius);
    let high = inside(Vec3::new(LOFT_X, RIDGE, LOFT_BACK)) + Vec3::splat(radius);
    let here = p.cmpge(low).all() && p.cmple(high).all();
    !here && outside(p).is_finite()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tiny_loft_is_the_loft_outside() {
        for p in [Vec3::ZERO, Vec3::new(-4.0, 2.0, -2.7), FIX] {
            assert!((outside(inside(p)) - p).length() < 1e-4);
            assert!((grown(TIMES).local_matrix().transform_point3(p) - outside(p)).length() < 1e-3);
        }
        assert!(!has_twin(FIX, 0.1) && has_twin(Vec3::new(-0.8, 1.0, 0.0), 0.13));
    }

    #[test]
    fn a_rocked_table_is_rocked_the_same_at_both_sizes() {
        let rocked = Rocked { tilt: 0.05 };
        let p = Vec3::new(-1.2, 1.0, -0.4);
        assert!((rocked.back(rocked.place(p)) - p).length() < 1e-5);
        let (model, set) = (rocked.transform(1.0), rocked.transform(TIMES));
        assert!((model.local_matrix().transform_point3(p) - rocked.place(p)).length() < 1e-4);
        let far = set.local_matrix().transform_point3(p);
        assert!((far - outside(rocked.place(p))).length() < 2e-3);
        assert!(
            rocked.place(Vec3::new(1.6, 0.8, 0.0)).y < 0.8,
            "its right end is down"
        );
    }
}
