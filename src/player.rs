//! The first-person player: an upright capsule moved by collide-and-slide against a zone's
//! static colliders, with gravity, jumping, stepping up low ledges and snapping down stairs.
//!
//! [`Player::step`] is a pure function of the previous state, the input and `dt`: no clocks and
//! no randomness, so a scripted input track always produces the same path.

use relic::physics::{PhysicsShape, PhysicsWorld, RigidBody};
use relic::prelude::*;

use crate::input::Input;
use crate::script::PlayerView;
use crate::zone::{Collider, Pose, yaw_forward};

/// Capsule radius in metres.
pub const RADIUS: f32 = 0.3;
/// Total standing height in metres.
pub const HEIGHT: f32 = 1.75;
/// Eye height above the feet.
pub const EYE_HEIGHT: f32 = 1.62;
/// Tallest ledge the player walks up without jumping.
pub const STEP_HEIGHT: f32 = 0.42;
/// Walking speed, metres per second.
pub const WALK_SPEED: f32 = 2.8;
/// Sprinting speed, metres per second.
pub const SPRINT_SPEED: f32 = 5.2;
/// Vertical field of view of the player camera, radians.
pub const FOV_Y: f32 = 1.082;

const GRAVITY: f32 = 18.0;
const JUMP_SPEED: f32 = 5.4;
const GROUND_ACCEL: f32 = 38.0;
const AIR_ACCEL: f32 = 7.0;
const PITCH_LIMIT: f32 = 1.5;
/// Surfaces at least this upright (`normal.y`) count as ground: about 46 degrees.
const MAX_SLOPE_COS: f32 = 0.69;
/// Half the length of the capsule's inner segment.
const HALF_SEGMENT: f32 = HEIGHT * 0.5 - RADIUS;

/// Builds the static collision world of a zone.
pub fn collision_world(colliders: &[Collider]) -> PhysicsWorld {
    let mut world = PhysicsWorld::new();
    for collider in colliders {
        let body = match collider {
            Collider::Box {
                center,
                half_extents,
                rotation,
            } => RigidBody::fixed(PhysicsShape::box_shape(
                half_extents.abs().max(Vec3::splat(0.005)),
            ))
            .with_position(*center)
            .with_rotation(*rotation),
            Collider::Mesh {
                mesh,
                position,
                rotation,
                scale,
            } => RigidBody::fixed(PhysicsShape::trimesh_scaled(mesh.clone(), *scale))
                .with_position(*position)
                .with_rotation(*rotation),
        };
        world.add_body(body);
    }
    world
}

/// The player's whole state.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Player {
    /// Feet position.
    pub feet: Vec3,
    /// Heading in radians (see [`Pose::yaw`]).
    pub yaw: f32,
    /// Pitch in radians, positive up.
    pub pitch: f32,
    /// Velocity in metres per second.
    pub velocity: Vec3,
    /// Whether the player stood on ground at the end of the last step.
    pub grounded: bool,
    /// Offset of the camera from the body, absorbing the jump of a step up or down so the
    /// view glides over stairs. It decays to zero within a fraction of a second.
    lag: Vec3,
    /// Distance walked on the ground, driving the head bob.
    stride: f32,
}

impl Player {
    /// A player standing at `pose`.
    pub fn at(pose: Pose) -> Self {
        Self {
            feet: pose.position,
            yaw: pose.yaw,
            pitch: 0.0,
            velocity: Vec3::ZERO,
            grounded: false,
            lag: Vec3::ZERO,
            stride: 0.0,
        }
    }

    fn center(feet: Vec3) -> Vec3 {
        feet + Vec3::Y * (HALF_SEGMENT + RADIUS)
    }

    /// Eye position, with step smoothing and a slight head bob.
    pub fn eye(&self) -> Vec3 {
        let bob = (self.stride * 3.6).sin() * 0.018;
        self.feet + self.lag + Vec3::Y * (EYE_HEIGHT + bob)
    }

    /// Unit view direction.
    pub fn look_dir(&self) -> Vec3 {
        let flat = yaw_forward(self.yaw);
        (flat * self.pitch.cos() + Vec3::Y * self.pitch.sin()).normalize_or(flat)
    }

    /// The player as a script sees it.
    pub fn view(&self) -> PlayerView {
        PlayerView {
            feet: self.feet,
            eye: self.eye(),
            yaw: self.yaw,
            pitch: self.pitch,
        }
    }

    /// Advances the player by `dt` seconds against `world`.
    pub fn step(&mut self, dt: f32, input: &Input, world: &PhysicsWorld) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        self.yaw = crate::script::wrap_angle(self.yaw + input.look_yaw);
        self.pitch = (self.pitch + input.look_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);

        // Horizontal velocity eases towards the wished velocity.
        let forward = yaw_forward(self.yaw);
        let right = Vec3::new(-forward.z, 0.0, forward.x);
        let speed = if input.sprint {
            SPRINT_SPEED
        } else {
            WALK_SPEED
        };
        let wish = (forward * input.forward + right * input.strafe).clamp_length_max(1.0) * speed;
        let mut flat = Vec3::new(self.velocity.x, 0.0, self.velocity.z);
        let accel = if self.grounded {
            GROUND_ACCEL
        } else {
            AIR_ACCEL
        };
        flat += (wish - flat).clamp_length_max(accel * dt);

        let was_grounded = self.grounded;
        let mut vy = self.velocity.y;
        let mut jumped = false;
        if was_grounded {
            vy = 0.0;
            if input.jump {
                vy = JUMP_SPEED;
                jumped = true;
            }
        }
        vy -= GRAVITY * dt;

        let slide = |from: Vec3, by: Vec3| {
            world.move_character(from, RADIUS, HALF_SEGMENT, by, MAX_SLOPE_COS)
        };
        let flat_distance = |a: Vec3, b: Vec3| Vec3::new(b.x - a.x, 0.0, b.z - a.z).length();

        // 1. Horizontal move, with a step-up retry when something low is in the way.
        let start = Self::center(self.feet);
        let wanted = flat * dt;
        let mut pos = start;
        if wanted.length_squared() > 1e-12 {
            let plain = slide(start, wanted);
            pos = plain.position;
            let progress = flat_distance(start, plain.position);
            if was_grounded && !jumped && progress < wanted.length() * 0.92 {
                let up = slide(start, Vec3::Y * STEP_HEIGHT);
                let rise = up.position.y - start.y;
                // Is there walkable ground a body-width ahead, a little higher than here? A
                // wall or a steep bank fails this, so neither can be climbed.
                let reach = wanted.normalize_or_zero() * (RADIUS * 1.3) + wanted;
                let probe = slide(up.position, reach);
                let landing = slide(probe.position, Vec3::NEG_Y * (rise + 0.05));
                if rise > 0.02 && landing.grounded && landing.position.y > start.y + 0.01 {
                    // Step onto it in one move. The camera does not jump: the difference
                    // from where plain walking would have been goes into `lag` and eases out.
                    self.lag += start + wanted - landing.position;
                    pos = landing.position;
                }
            }
        }

        // 2. Vertical move.
        let before = pos;
        let fall = slide(pos, Vec3::Y * (vy * dt));
        pos = fall.position;
        let mut grounded = fall.grounded && vy <= 0.0;
        if vy > 0.0 && pos.y - before.y < vy * dt * 0.5 {
            // Bumped a ceiling.
            vy = 0.0;
        }

        // 3. Stay on the ground when walking down stairs and ramps.
        if was_grounded && !grounded && !jumped {
            let snap = slide(pos, Vec3::NEG_Y * STEP_HEIGHT);
            if snap.grounded {
                self.lag.y += pos.y - snap.position.y;
                pos = snap.position;
                grounded = true;
            }
        }

        let new_feet = pos - Vec3::Y * (HALF_SEGMENT + RADIUS);
        let moved = new_feet - self.feet;
        // Report the velocity that was actually achieved so walls stop the player cleanly.
        let achieved = Vec3::new(moved.x, 0.0, moved.z) / dt;
        let flat = if achieved.length() < flat.length() {
            achieved
        } else {
            flat
        };
        self.velocity = Vec3::new(flat.x, if grounded { 0.0 } else { vy }, flat.z);
        self.feet = new_feet;
        self.grounded = grounded;
        if grounded {
            self.stride += Vec3::new(moved.x, 0.0, moved.z).length();
        }

        self.lag = (self.lag * (-11.0 * dt).exp()).clamp_length_max(0.7);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    /// A 20 m floor at `y = 0`, a wall at `x = 4`, a 0.3 m step at `z = -3` and a 1 m ledge at
    /// `z = 3`.
    fn test_world() -> PhysicsWorld {
        collision_world(&[
            Collider::floor(0.0, 0.0, 20.0, 20.0, 0.0),
            Collider::aabb(Vec3::new(4.0, 0.0, -10.0), Vec3::new(4.5, 3.0, 10.0)),
            Collider::aabb(Vec3::new(-10.0, 0.0, -10.0), Vec3::new(4.0, 0.3, -3.0)),
            Collider::aabb(Vec3::new(-10.0, 0.0, 3.0), Vec3::new(4.0, 1.0, 10.0)),
        ])
    }

    fn settle(player: &mut Player, world: &PhysicsWorld) {
        for _ in 0..90 {
            player.step(DT, &Input::default(), world);
        }
    }

    fn walk(player: &mut Player, world: &PhysicsWorld, yaw: f32, seconds: f32) {
        player.yaw = yaw;
        let input = Input {
            forward: 1.0,
            ..Input::default()
        };
        for _ in 0..(seconds / DT) as usize {
            player.step(DT, &input, world);
        }
    }

    #[test]
    fn falls_and_lands_on_the_floor() {
        let world = test_world();
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 1.5, 0.0), 0.0));
        settle(&mut player, &world);
        assert!(player.grounded);
        assert!(player.feet.y.abs() < 0.02, "feet at {}", player.feet.y);
    }

    #[test]
    fn a_wall_stops_the_player() {
        let world = test_world();
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.05, 0.0), 0.0));
        settle(&mut player, &world);
        // Heading -PI/2 looks down +X, towards the wall at x = 4.
        walk(&mut player, &world, -std::f32::consts::FRAC_PI_2, 4.0);
        assert!(
            player.feet.x > 3.5 && player.feet.x < 4.0 - RADIUS + 0.02,
            "x = {}",
            player.feet.x
        );
        assert!(player.feet.y.abs() < 0.02);
    }

    #[test]
    fn walks_up_a_low_step_but_not_a_tall_ledge() {
        let world = test_world();
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.05, 0.0), 0.0));
        settle(&mut player, &world);
        // Heading 0 looks down -Z, towards the 0.3 m step at z = -3.
        walk(&mut player, &world, 0.0, 2.5);
        assert!(player.feet.z < -3.5, "z = {}", player.feet.z);
        assert!((player.feet.y - 0.3).abs() < 0.03, "y = {}", player.feet.y);

        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.05, 0.0), 0.0));
        settle(&mut player, &world);
        // Heading PI looks down +Z, towards the 1 m ledge at z = 3.
        walk(&mut player, &world, std::f32::consts::PI, 2.5);
        assert!(player.feet.z < 3.0 - RADIUS + 0.02, "z = {}", player.feet.z);
        assert!(player.feet.y.abs() < 0.03);
    }

    #[test]
    fn walks_back_down_a_step_without_leaving_the_ground() {
        let world = test_world();
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.35, -5.0), 0.0));
        settle(&mut player, &world);
        assert!((player.feet.y - 0.3).abs() < 0.03);
        player.yaw = std::f32::consts::PI;
        let input = Input {
            forward: 1.0,
            ..Input::default()
        };
        let mut airborne = 0;
        for _ in 0..150 {
            player.step(DT, &input, &world);
            airborne += usize::from(!player.grounded);
        }
        assert!(player.feet.z > -2.5);
        assert!(player.feet.y.abs() < 0.03);
        assert_eq!(airborne, 0, "the player left the ground on the way down");
    }

    #[test]
    fn jump_leaves_and_returns_to_the_ground() {
        let world = test_world();
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.05, 0.0), 0.0));
        settle(&mut player, &world);
        player.step(
            DT,
            &Input {
                jump: true,
                ..Input::default()
            },
            &world,
        );
        let mut peak = 0.0_f32;
        for _ in 0..90 {
            player.step(DT, &Input::default(), &world);
            peak = peak.max(player.feet.y);
        }
        assert!(peak > 0.5, "peak {peak}");
        assert!(player.grounded && player.feet.y.abs() < 0.02);
    }

    #[test]
    fn the_same_input_gives_the_same_path() {
        let world = test_world();
        let run = || {
            let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.5, 0.0), 0.3));
            let mut path = Vec::new();
            for i in 0..400 {
                let input = Input {
                    forward: 1.0,
                    strafe: if i % 90 < 45 { 0.4 } else { -0.4 },
                    look_yaw: 0.004,
                    sprint: i > 200,
                    jump: i == 120,
                    ..Input::default()
                };
                player.step(DT, &input, &world);
                path.push(player);
            }
            path
        };
        assert_eq!(run(), run());
    }
}
