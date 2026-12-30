//! What the player moves in: which way is down, how hard it pulls, and whether it is water.
//!
//! The view never tilts. Where a wall is the floor, the player's own upright frame is turned
//! against the room ([`Footing::stance`]) and the picture with it, so that on the screen and in the
//! headset it is always the room that lies on its side, and only ever while nothing can be seen.

use relic::physics::{CharacterMoveResult, PhysicsWorld, SweepHit};
use relic::prelude::*;

/// What is all round the player.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Medium {
    /// Air: one stands and falls, with this many times the usual weight.
    Air {
        /// In multiples of the usual pull.
        pull: f32,
    },
    /// Water, or what is as good as that: one goes where one looks.
    Water,
}

/// How the player is held by the room.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Footing {
    /// From the player's own upright frame to the room's: the identity where the floor is the floor.
    pub stance: Quat,
    /// What they are in.
    pub medium: Medium,
    /// How fast somebody in water sinks who does nothing, in metres per second.
    pub sinks: f32,
}

impl Default for Footing {
    fn default() -> Self {
        Self {
            stance: Quat::IDENTITY,
            medium: Medium::Air { pull: 1.0 },
            sinks: 0.0,
        }
    }
}

impl Footing {
    /// Air with `pull` times the usual weight.
    pub const fn air(pull: f32) -> Self {
        Self {
            stance: Quat::IDENTITY,
            medium: Medium::Air { pull },
            sinks: 0.0,
        }
    }

    /// Water all round.
    pub const fn water() -> Self {
        Self {
            stance: Quat::IDENTITY,
            medium: Medium::Water,
            sinks: 0.0,
        }
    }

    /// The same where whoever does nothing sinks to the floor at that speed.
    pub const fn sinking(mut self, speed: f32) -> Self {
        self.sinks = speed;
        self
    }

    /// The same where `up` is up: a wall or the ceiling is the floor.
    pub fn on(mut self, up: Vec3) -> Self {
        self.stance = stance(up);
        self
    }

    /// Whether the floor is the floor.
    pub fn upright(&self) -> bool {
        self.stance == Quat::IDENTITY
    }

    /// The way things fall for the player, in the room.
    pub fn down(&self) -> Vec3 {
        self.stance * Vec3::NEG_Y
    }
}

/// The player's frame where `up` is up. One of the six ways along the room's axes gives a turn by
/// whole quarters without any rounding, so that the floor is exactly level.
pub fn stance(up: Vec3) -> Quat {
    let half = std::f32::consts::FRAC_1_SQRT_2;
    let up = up.normalize_or(Vec3::Y);
    match (up.x.round() as i8, up.y.round() as i8, up.z.round() as i8) {
        (0, 1, 0) => Quat::IDENTITY,
        (0, -1, 0) => Quat::from_xyzw(0.0, 0.0, 1.0, 0.0),
        (1, 0, 0) => Quat::from_xyzw(0.0, 0.0, -half, half),
        (-1, 0, 0) => Quat::from_xyzw(0.0, 0.0, half, half),
        (0, 0, 1) => Quat::from_xyzw(half, 0.0, 0.0, half),
        (0, 0, -1) => Quat::from_xyzw(-half, 0.0, 0.0, half),
        _ => Quat::from_rotation_arc(Vec3::Y, up),
    }
}

/// The room's solids as somebody feels them who stands in it with `stance`: everything that goes in
/// and comes out is in their own upright frame.
#[derive(Clone, Copy)]
pub(super) struct Ground<'a> {
    pub world: &'a PhysicsWorld,
    pub stance: Quat,
}

/// Kept between the capsule and what it touches, in metres.
const SKIN: f32 = 0.002;
/// How often a move is bent along what is in its way.
const BENDS: usize = 4;
/// Most a capsule is pushed out of a solid it is in, in metres a tick.
const PUSH: f32 = 0.03;

impl Ground<'_> {
    /// See [`PhysicsWorld::sweep_sphere`].
    pub fn sweep(&self, from: Vec3, radius: f32, dir: Vec3, far: f32) -> Option<SweepHit> {
        if self.stance == Quat::IDENTITY {
            return self.world.sweep_sphere(from, radius, dir, far, None);
        }
        let hit =
            (self.world).sweep_sphere(self.stance * from, radius, self.stance * dir, far, None);
        let back = self.stance.inverse();
        hit.map(|hit| SweepHit {
            point: back * hit.point,
            normal: back * hit.normal,
            center_at_hit: back * hit.center_at_hit,
            ..hit
        })
    }

    /// See [`PhysicsWorld::move_character`], which only knows capsules that stand along the room's
    /// own `+Y`. Where the floor is the floor this is that.
    pub fn slide(
        &self,
        from: Vec3,
        (radius, half): (f32, f32),
        by: Vec3,
        slope: f32,
    ) -> CharacterMoveResult {
        if self.stance == Quat::IDENTITY {
            return self.world.move_character(from, radius, half, by, slope);
        }
        let mut at = from;
        let mut ground = None;
        // Out of whatever has moved into the capsule since the last tick.
        for up in Self::cover(half) {
            let still = self.sweep(at + Vec3::Y * up, radius, Vec3::Y, 0.0);
            if let Some(hit) = still.filter(|hit| hit.distance <= 0.0) {
                let sunk = radius - (at + Vec3::Y * up - hit.point).length();
                at += hit.normal * sunk.clamp(0.0, PUSH);
            }
        }
        let mut left = by;
        let mut last: Option<Vec3> = None;
        for _ in 0..BENDS {
            let far = left.length();
            if far <= 1e-6 {
                break;
            }
            let way = left / far;
            let mut first: Option<SweepHit> = None;
            for up in Self::cover(half) {
                let limit = first.map_or(far + SKIN, |hit| hit.distance);
                let hit = self.sweep(at + Vec3::Y * up, radius, way, limit);
                // What one already touches and moves away from is not in the way.
                let hit = hit.filter(|hit| hit.normal.dot(way) < -1e-4);
                if let Some(hit) = hit
                    && first.is_none_or(|before| hit.distance < before.distance)
                {
                    first = Some(hit);
                }
            }
            let Some(hit) = first else {
                at += left;
                break;
            };
            let gone = (hit.distance - SKIN).clamp(0.0, far);
            at += way * gone;
            let mut normal = hit.normal.normalize_or(-way);
            if normal.y >= slope {
                ground = Some(normal);
            } else if normal.y > -0.2 {
                // Nobody walks up a steep wall.
                normal = Vec3::new(normal.x, 0.0, normal.z).normalize_or(normal);
            }
            let rest = way * (far - gone);
            let mut next = rest - normal * rest.dot(normal).min(0.0);
            if let Some(before) = last
                && next.dot(before) < -1e-4
            {
                let crease = before.cross(normal).normalize_or_zero();
                next = crease * rest.dot(crease);
            }
            last = Some(normal);
            left = next;
        }
        if ground.is_none() {
            let foot = at - Vec3::Y * half;
            let floor = self.sweep(foot, radius * 0.98, Vec3::NEG_Y, 0.03 + 2.0 * SKIN);
            ground = floor.map(|hit| hit.normal).filter(|n| n.y >= slope);
        }
        CharacterMoveResult {
            position: at,
            eye_position: at,
            grounded: ground.is_some(),
            ground_normal: ground.unwrap_or(Vec3::Y),
            stepped: false,
        }
    }

    /// The middles of the spheres a capsule is made of, over its own.
    fn cover(half: f32) -> [f32; 5] {
        [-half, -half * 0.5, 0.0, half * 0.5, half]
    }
}
