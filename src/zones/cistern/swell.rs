//! What the waves do to the boats: they float as heavy hulls on the engine's shallow water, and
//! rock when something falls into the ceiling, the bell is struck or the bucket is emptied.
//!
//! It is worked out the right way up, in a basin that is turned over (half a turn round `Z`) and
//! has its rest level at zero, wherever the water stands in the hall. While nothing disturbs the
//! water both the waves and the hulls are at rest, and a frame costs nothing.

use std::f32::consts::PI;

use relic::core::{ShallowWaterBoundary, ShallowWaterConfig, ShallowWaterField};
use relic::glam::EulerRot;
use relic::physics::{
    BuoyancyConfig, BuoyantBody, PhysicsShape, PhysicsWorld, RigidBody, RigidBodyId,
    apply_buoyancy_step,
};
use relic::prelude::*;

use super::boat::Boat;
use super::{EAST, NORTH, SOUTH, WEST};

/// Half the breadth, depth and length of a hull in the water, and what it weighs. It is the box
/// that floats as the dinghy does, not the dinghy.
const HULL: Vec3 = Vec3::new(0.5, 0.2, 1.35);
const WEIGHT: f32 = 190.0;
/// Seconds of one step, and the most of them in one frame.
const STEP: f32 = 1.0 / 60.0;
const MOST: u32 = 6;
/// How hard the moorings pull a boat back, per metre and per radian, and how much they give.
const MOORED: f32 = 2.2;
const SLACK: f32 = 1.6;
/// Boats are heavy and the waves short: how much of what the hull does is shown at most.
const HEAVE: f32 = 0.05;
const TILT: f32 = 0.12;

/// How a boat lies because of the waves, over and above where it is moored.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Lie {
    /// Metres out of its place across, down out of the water, and along the hall.
    pub(super) off: Vec3,
    pub(super) roll: f32,
    pub(super) pitch: f32,
    pub(super) yaw: f32,
}

struct Hull {
    body: RigidBodyId,
    home: Vec2,
    yaw: f32,
}

/// The water of the hall and the boats on it.
pub(super) struct Swell {
    water: ShallowWaterField,
    world: PhysicsWorld,
    floats: Vec<BuoyantBody>,
    hulls: Vec<Hull>,
    /// Where the boats lie when nothing moves, which [`Lie`] is measured from.
    draft: f32,
    left: f32,
    awake: bool,
}

/// The middle of the hall.
fn middle() -> Vec2 {
    Vec2::new((WEST + EAST) * 0.5, (NORTH + SOUTH) * 0.5)
}

/// A place in the hall, in the basin.
fn turned(at: Vec2) -> Vec2 {
    let at = at - middle();
    Vec2::new(-at.x, at.y)
}

impl Swell {
    /// The water under `boats`, at rest.
    pub(super) fn new(boats: &[Boat]) -> Self {
        let size = Vec2::new(EAST - WEST, SOUTH - NORTH);
        let water = ShallowWaterField::new(
            ShallowWaterConfig::new()
                .with_world_size(size)
                .with_grid((size.x / 0.25) as u32, (size.y / 0.25) as u32)
                .with_wave_speed(1.5)
                .with_damping(0.55)
                .with_rest_epsilon(6e-4)
                // Beyond the railings the water goes on.
                .with_boundary(ShallowWaterBoundary::Absorbing),
        );
        let mut world = PhysicsWorld::new();
        let config = BuoyancyConfig::new()
            .with_linear_drag(1.6)
            .with_angular_drag(1.1);
        let volume = 8.0 * HULL.x * HULL.y * HULL.z;
        // What it weighs is the share of it that is under water.
        let draft = HULL.y * (1.0 - 2.0 * WEIGHT / (config.fluid_density * volume));
        let (mut floats, mut hulls) = (Vec::new(), Vec::new());
        for boat in boats {
            let home = turned(boat.at);
            let body = world.add_body(
                RigidBody::dynamic(PhysicsShape::box_shape(HULL), WEIGHT)
                    .with_position(Vec3::new(home.x, draft, home.y))
                    .with_rotation(Quat::from_rotation_y(-boat.yaw)),
            );
            floats.push(
                BuoyantBody::from_shape(body, &PhysicsShape::box_shape(HULL))
                    .with_config(config.clone())
                    .with_hull_radius(0.5),
            );
            hulls.push(Hull {
                body,
                home,
                yaw: -boat.yaw,
            });
        }
        Self {
            water,
            world,
            floats,
            hulls,
            draft,
            left: 0.0,
            awake: false,
        }
    }

    /// Something goes into the water at `at`, `hard` as a splash is.
    pub(super) fn struck(&mut self, at: Vec2, hard: f32) {
        let at = turned(at);
        (self.water).add_impulse(at.x, at.y, 0.45 + 0.25 * hard, -0.06 * hard);
        self.awake = true;
    }

    /// Whether anything still moves.
    #[cfg(test)]
    pub(super) fn awake(&self) -> bool {
        self.awake
    }

    /// Moves the water and the boats on by `dt`.
    pub(super) fn step(&mut self, dt: f32) {
        if !self.awake {
            return;
        }
        self.left = (self.left + dt).min(STEP * MOST as f32);
        while self.left >= STEP {
            self.left -= STEP;
            for hull in &self.hulls {
                let Some(body) = self.world.body_mut(hull.body) else {
                    continue;
                };
                let off = Vec2::new(body.position.x, body.position.z) - hull.home;
                let going = Vec2::new(body.linear_velocity.x, body.linear_velocity.z);
                let pull = (off * -MOORED - going * SLACK) * WEIGHT;
                let (yaw, ..) = body.rotation.to_euler(EulerRot::YXZ);
                let turn = -(yaw - hull.yaw + PI).rem_euclid(2.0 * PI) + PI;
                let turn = (turn * MOORED - body.angular_velocity.y * SLACK) * WEIGHT * 0.6;
                body.force_accum += Vec3::new(pull.x, 0.0, pull.y);
                body.torque_accum += Vec3::Y * turn;
            }
            apply_buoyancy_step(&mut self.world, &mut self.water, &self.floats, STEP);
            self.water.step(STEP);
            self.world.step(STEP);
        }
        self.awake = !self.water.is_at_rest() || self.world.bodies().any(|(_, b)| !b.sleeping);
    }

    /// How boat `index` lies now.
    pub(super) fn lie(&self, index: usize) -> Lie {
        let hull = self.hulls.get(index).filter(|_| self.awake);
        let Some((hull, body)) = hull.and_then(|h| Some((h, self.world.body(h.body)?))) else {
            return Lie::default();
        };
        let (yaw, pitch, roll) = body.rotation.to_euler(EulerRot::YXZ);
        let turn = (yaw - hull.yaw + PI).rem_euclid(2.0 * PI) - PI;
        let soft = |v: f32, most: f32| most * (v / most).tanh();
        // Out of the water is down.
        Lie {
            off: Vec3::new(
                hull.home.x - body.position.x,
                soft(self.draft - body.position.y, HEAVE),
                body.position.z - hull.home.y,
            ),
            roll: soft(roll, TILT),
            pitch: soft(pitch, TILT),
            yaw: -turn,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn boats() -> Vec<Boat> {
        let boat = |l: &super::super::boat::Livery| Boat {
            parts: Vec::new(),
            at: l.at,
            yaw: l.yaw,
            phase: 0.0,
        };
        super::super::boat::BOATS.iter().map(boat).collect()
    }

    fn most(swell: &mut Swell, index: usize, frames: u32) -> f32 {
        (0..frames).fold(0.0_f32, |most, _| {
            swell.step(STEP);
            let lie = swell.lie(index);
            most.max(lie.roll.abs()).max(lie.pitch.abs())
        })
    }

    #[test]
    fn a_calm_hall_costs_nothing_and_its_boats_lie_still() {
        let mut swell = Swell::new(&boats());
        for _ in 0..600 {
            swell.step(STEP);
        }
        assert!(!swell.awake());
        assert_eq!(swell.lie(0), Lie::default());
    }

    #[test]
    fn a_splash_rocks_the_boat_beside_it_and_then_all_is_calm_again() {
        let mut swell = Swell::new(&boats());
        swell.struck(Vec2::new(0.9, 0.35), 1.0);
        let near = most(&mut swell, 0, 240);
        assert!((0.01..TILT).contains(&near), "it rolls by {near}");
        let mut seconds = 4;
        while swell.awake() && seconds < 60 {
            most(&mut swell, 0, 60);
            seconds += 1;
        }
        println!("rolls by {near}, calm after {seconds} s");
        assert!(seconds < 45, "it never settles");
        assert!(swell.lie(0).off.length() < 1e-3);
    }

    #[test]
    fn boats_stay_at_their_moorings_however_much_falls_in() {
        let mut swell = Swell::new(&boats());
        for k in 0..60 {
            swell.struck(Vec2::new(0.9, 0.35), 1.35);
            most(&mut swell, 0, 12);
            for index in 0..3 {
                let lie = swell.lie(index);
                assert!(lie.off.length() < 0.35, "{k}: {index} drifts by {lie:?}");
                assert!(lie.yaw.abs() < 0.3, "{k}: {index} turns by {lie:?}");
            }
        }
    }

    #[test]
    fn the_same_splashes_rock_them_the_same_way() {
        let run = || {
            let mut swell = Swell::new(&boats());
            swell.struck(Vec2::new(1.1, -0.2), 0.8);
            most(&mut swell, 0, 200);
            (0..3).map(|i| swell.lie(i)).collect::<Vec<_>>()
        };
        assert_eq!(run(), run());
    }
}
