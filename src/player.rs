//! The first-person player: an upright capsule moved by collide-and-slide against a zone's
//! static colliders, with gravity, jumping, stepping up low ledges and snapping down stairs.
//!
//! [`Player::step`] is a pure function of the previous state, the input and `dt`: no clocks and
//! no randomness, so a scripted input track always produces the same path.

mod footing;
#[cfg(test)]
mod footing_tests;

use relic::physics::{PhysicsShape, PhysicsWorld, RigidBody, SweepHit};
use relic::prelude::*;

use footing::Ground;
pub use footing::{Footing, Medium, stance};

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
/// Contact skin kept between the capsule bottom sphere and floor during vertical sweeps.
const VERTICAL_SKIN: f32 = 0.002;
/// Critically damped spring frequency (rad/s) for vertical eye smoothing over steps.
const EYE_SPRING_OMEGA: f32 = 18.0;
/// Swimming speeds, metres per second, and how fast one gets there and comes to rest, per second.
const SWIM_SPEED: f32 = 2.6;
const DASH_SPEED: f32 = 4.4;
const WATER_GRIP: f32 = 2.4;
/// What a kick with the feet adds upwards.
const KICK: f32 = 1.9;

/// Sweeps the capsule's bottom hemisphere straight down without lateral slide deflection.
fn drop_vertical(world: Ground<'_>, pos: Vec3, max_drop: f32) -> Option<(Vec3, SweepHit)> {
    let foot_sphere = pos - Vec3::Y * HALF_SEGMENT;
    let hit = world.sweep(foot_sphere, RADIUS, Vec3::NEG_Y, max_drop + VERTICAL_SKIN)?;
    let drop = (hit.distance - VERTICAL_SKIN).max(0.0).min(max_drop);
    Some((Vec3::new(pos.x, pos.y - drop, pos.z), hit))
}

/// Whether `hit` from a vertical downward sweep is walkable ground: either its own contact normal
/// is shallow enough, or it rests on the sharp top edge of a flat walkable tread.
fn is_walkable_support(world: Ground<'_>, pos: Vec3, hit: SweepHit) -> bool {
    if hit.normal.y >= MAX_SLOPE_COS {
        return true;
    }
    if hit.normal.y <= 0.05 {
        return false;
    }
    // Probe 2 cm past the contact edge into the supporting surface: a stair tread is flat there,
    // while a steep unwalkable ramp stays steep.
    let inward = Vec3::new(hit.point.x - pos.x, 0.0, hit.point.z - pos.z).normalize_or_zero();
    if inward.length_squared() < 1e-6 {
        return false;
    }
    let probe = hit.point + inward * 0.02 + Vec3::Y * 0.05;
    world
        .sweep(probe, 0.015, Vec3::NEG_Y, 0.08)
        .is_some_and(|tread| tread.normal.y >= MAX_SLOPE_COS)
}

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
    /// Vertical-only camera eye offset absorbing discrete step-up / step-down changes so the
    /// view glides smoothly over stairs without horizontal lag.
    eye_y_offset: f32,
    /// Velocity of [`Self::eye_y_offset`] for critically damped spring smoothing.
    eye_y_vel: f32,
    /// Distance walked on the ground, driving the head bob.
    stride: f32,
    /// What the room holds the player by. [`Self::yaw`] and [`Self::pitch`] are in the frame it gives.
    footing: Footing,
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
            eye_y_offset: 0.0,
            eye_y_vel: 0.0,
            stride: 0.0,
            footing: Footing::default(),
        }
    }

    /// What the room holds the player by.
    pub fn footing(&self) -> Footing {
        self.footing
    }

    /// Holds the player by `footing` from now on, where they are.
    pub fn stand(&mut self, footing: Footing) {
        if self.footing != footing {
            self.footing = footing;
            self.grounded = false;
        }
    }

    /// Puts the player somewhere else at once, at rest. Heading and pitch are in the frame their
    /// footing gives them.
    pub fn put(&mut self, feet: Vec3, yaw: f32, pitch: f32) {
        (self.feet, self.yaw, self.pitch) = (feet, yaw, pitch);
        self.velocity = Vec3::ZERO;
        self.grounded = false;
    }

    /// Has the player move at `velocity` from here on, off the ground if they stood on it.
    pub fn fling(&mut self, velocity: Vec3) {
        self.velocity = velocity;
        self.grounded = false;
    }

    /// Has the player stand with their feet at `height`, whatever is there.
    pub fn rest(&mut self, height: f32) {
        self.feet.y = height;
        self.velocity.y = 0.0;
        self.grounded = true;
    }

    /// Up for the player, in the room.
    pub fn up(&self) -> Vec3 {
        self.footing.stance * Vec3::Y
    }

    /// Whether the player swims.
    pub fn swims(&self) -> bool {
        self.footing.medium == Medium::Water
    }

    fn center(feet: Vec3) -> Vec3 {
        feet + Vec3::Y * (HALF_SEGMENT + RADIUS)
    }

    /// Eye position, with vertical step smoothing and a slight head bob.
    pub fn eye(&self) -> Vec3 {
        let bob = (self.stride * 3.6).sin() * 0.018;
        self.feet + self.up() * (EYE_HEIGHT + self.eye_y_offset + bob)
    }

    /// Unit view direction.
    pub fn look_dir(&self) -> Vec3 {
        let flat = yaw_forward(self.yaw);
        let own = (flat * self.pitch.cos() + Vec3::Y * self.pitch.sin()).normalize_or(flat);
        self.footing.stance * own
    }

    /// The player as a script sees it.
    pub fn view(&self) -> PlayerView {
        PlayerView {
            feet: self.feet,
            eye: self.eye(),
            yaw: self.yaw,
            pitch: self.pitch,
            stance: self.footing.stance,
            item: None,
        }
    }

    /// Advances the player by `dt` seconds against `world`.
    pub fn step(&mut self, dt: f32, input: &Input, world: &PhysicsWorld) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        self.yaw = crate::script::wrap_angle(self.yaw + input.look_yaw);
        self.pitch = (self.pitch + input.look_pitch).clamp(-PITCH_LIMIT, PITCH_LIMIT);

        let stance = self.footing.stance;
        let ground = Ground { world, stance };
        // From here to the end everything is in the player's own upright frame.
        let own = stance.inverse();
        (self.feet, self.velocity) = (own * self.feet, own * self.velocity);
        match self.footing.medium {
            Medium::Air { pull } => self.walk(dt, input, ground, GRAVITY * pull),
            Medium::Water => self.swim(dt, input, ground),
        }
        (self.feet, self.velocity) = (stance * self.feet, stance * self.velocity);
        self.settle_eye(dt);
    }

    /// One tick in water: one goes where one looks, backs off on the level, and comes to rest or sinks.
    fn swim(&mut self, dt: f32, input: &Input, ground: Ground<'_>) {
        let flat = yaw_forward(self.yaw);
        let ahead = if input.forward < 0.0 {
            // Whoever steps back from something they look down at does not want to go up.
            flat
        } else {
            flat * self.pitch.cos() + Vec3::Y * self.pitch.sin()
        };
        let right = Vec3::new(-flat.z, 0.0, flat.x);
        let speed = if input.sprint { DASH_SPEED } else { SWIM_SPEED };
        let mut wish = (ahead * input.forward + right * input.strafe).clamp_length_max(1.0) * speed;
        if input.forward == 0.0 && input.strafe == 0.0 && !input.jump {
            wish.y = -self.footing.sinks;
        }
        let mut velocity = wish + (self.velocity - wish) * (-WATER_GRIP * dt).exp();
        if input.jump {
            velocity.y = (velocity.y + KICK).min(KICK + SWIM_SPEED);
        }
        let start = Self::center(self.feet);
        // No slope is ground in water.
        let moved = ground.slide(start, (RADIUS, HALF_SEGMENT), velocity * dt, 2.0);
        let achieved = (moved.position - start) / dt;
        self.velocity = if achieved.length() < velocity.length() {
            achieved
        } else {
            velocity
        };
        self.feet = moved.position - Vec3::Y * (HALF_SEGMENT + RADIUS);
        self.grounded = false;
    }

    /// One tick on foot, or in the air, with `gravity` metres per second squared.
    fn walk(&mut self, dt: f32, input: &Input, world: Ground<'_>, gravity: f32) {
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
        vy -= gravity * dt;

        let slide =
            |from: Vec3, by: Vec3| world.slide(from, (RADIUS, HALF_SEGMENT), by, MAX_SLOPE_COS);
        let flat_distance = |a: Vec3, b: Vec3| Vec3::new(b.x - a.x, 0.0, b.z - a.z).length();

        // 1. Horizontal move, with an exact-distance step-up retry when a low riser blocks it.
        let start = Self::center(self.feet);
        let wanted = flat * dt;
        let mut pos = start;
        let mut stepped_up = false;
        if wanted.length_squared() > 1e-12 {
            let plain = slide(start, wanted);
            pos = plain.position;
            let progress = flat_distance(start, plain.position);
            if was_grounded && !jumped && progress < wanted.length() * 0.92 {
                let up = slide(start, Vec3::Y * STEP_HEIGHT);
                let rise = up.position.y - start.y;
                if rise > 0.02 {
                    let over = slide(up.position, wanted);
                    if flat_distance(start, over.position) > progress + 1e-4
                        && let Some((landed, hit)) =
                            drop_vertical(world, over.position, rise + 0.02)
                        && landed.y > start.y + 0.0005
                        && is_walkable_support(world, landed, hit)
                    {
                        pos = landed;
                        stepped_up = true;
                    }
                }
            }
        }

        // 2. Vertical move & step-down snap. When staying on the ground, drop strictly
        //    vertically so sharp stair edges never deflect the player sideways.
        let mut grounded = stepped_up;
        if !stepped_up {
            if was_grounded && !jumped {
                if let Some((snapped, hit)) = drop_vertical(world, pos, STEP_HEIGHT)
                    && is_walkable_support(world, snapped, hit)
                {
                    pos = snapped;
                    grounded = true;
                } else {
                    let fall = slide(pos, Vec3::Y * (vy * dt));
                    pos = fall.position;
                    grounded = fall.grounded && vy <= 0.0;
                }
            } else {
                let before = pos;
                let fall = slide(pos, Vec3::Y * (vy * dt));
                pos = fall.position;
                grounded = fall.grounded && vy <= 0.0;
                if vy > 0.0 && pos.y - before.y < vy * dt * 0.5 {
                    // Bumped a ceiling.
                    vy = 0.0;
                }
            }
        }

        let new_feet = pos - Vec3::Y * (HALF_SEGMENT + RADIUS);
        let moved = new_feet - self.feet;
        if was_grounded && grounded && moved.y.abs() > 0.002 {
            self.eye_y_offset = (self.eye_y_offset - moved.y).clamp(-STEP_HEIGHT, STEP_HEIGHT);
        }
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
    }

    /// Lets the eye come to rest at its height over the feet.
    fn settle_eye(&mut self, dt: f32) {
        // Exact analytic critically damped spring toward 0.0: C¹ smooth, zero overshoot.
        let decay = (-EYE_SPRING_OMEGA * dt).exp();
        let c = self.eye_y_vel + EYE_SPRING_OMEGA * self.eye_y_offset;
        self.eye_y_offset = (self.eye_y_offset + c * dt) * decay;
        self.eye_y_vel = (self.eye_y_vel - EYE_SPRING_OMEGA * c * dt) * decay;
        if self.eye_y_offset.abs() < 1e-4 && self.eye_y_vel.abs() < 1e-4 {
            self.eye_y_offset = 0.0;
            self.eye_y_vel = 0.0;
        }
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

    /// A 3-step staircase matching the cinema stage steps (0.30 m tread, 0.275 m rise) leading
    /// to a landing at y = 0.825 m.
    fn staircase_world() -> PhysicsWorld {
        staircase(0.275)
    }

    /// Three steps of `rise` and the landing above them.
    fn staircase(rise: f32) -> PhysicsWorld {
        let mut colliders = vec![Collider::floor(0.0, 0.0, 20.0, 20.0, 0.0)];
        for k in 0..3 {
            let top = rise * (k + 1) as f32;
            let z_front = -2.0 - 0.30 * k as f32;
            colliders.push(Collider::aabb(
                Vec3::new(-2.0, 0.0, z_front - 0.30),
                Vec3::new(2.0, top, z_front),
            ));
        }
        colliders.push(Collider::aabb(
            Vec3::new(-2.0, 0.0, -8.0),
            Vec3::new(2.0, 3.0 * rise, -2.90),
        ));
        collision_world(&colliders)
    }

    #[test]
    fn climbs_and_descends_narrow_stairs_without_lunging() {
        let world = staircase_world();
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.05, -0.8), 0.0));
        settle(&mut player, &world);

        let max_step_xz = WALK_SPEED * DT + 0.005;
        let input = Input {
            forward: 1.0,
            ..Input::default()
        };
        for _ in 0..90 {
            let prev = player.feet;
            player.step(DT, &input, &world);
            let dxz = Vec2::new(player.feet.x - prev.x, player.feet.z - prev.z).length();
            assert!(
                dxz <= max_step_xz,
                "horizontal lunge on ascent: {dxz:.4} > {max_step_xz:.4}"
            );
            assert!(
                (player.eye().x - player.feet.x).abs() < 1e-5
                    && (player.eye().z - player.feet.z).abs() < 1e-5,
                "horizontal camera lag detected"
            );
        }
        assert!(
            (player.feet.y - 0.825).abs() < 0.03,
            "failed to reach landing: y = {}",
            player.feet.y
        );

        // Walk back down the same staircase without leaving the ground or lunging.
        player.yaw = std::f32::consts::PI;
        let mut airborne = 0;
        for _ in 0..100 {
            let prev = player.feet;
            player.step(DT, &input, &world);
            let dxz = Vec2::new(player.feet.x - prev.x, player.feet.z - prev.z).length();
            assert!(
                dxz <= max_step_xz,
                "horizontal lunge on descent: {dxz:.4} > {max_step_xz:.4}"
            );
            airborne += usize::from(!player.grounded);
        }
        assert!(
            player.feet.y.abs() < 0.03,
            "failed to descend: y = {}",
            player.feet.y
        );
        assert_eq!(airborne, 0, "left ground while descending stairs");
    }

    /// The faster the ticks, the less of a step one tick gets up from a standstill: the window
    /// ticks at 120 Hz, a headset at 72 or 90.
    #[test]
    fn walks_on_from_wherever_one_has_stopped_on_the_stairs() {
        let ahead = Input {
            forward: 1.0,
            ..Input::default()
        };
        let mut stuck = Vec::new();
        for rise in [0.08, 0.12, 0.16, 0.20, 0.24, 0.275] {
            let world = staircase(rise);
            for rate in [60.0_f32, 72.0, 90.0, 120.0] {
                for k in 0..150 {
                    let z = -1.6 - 0.0086 * k as f32;
                    let yaw = [0.0, 0.3, 0.45][k % 3];
                    let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.9, z), yaw));
                    settle(&mut player, &world);
                    let stood = player.feet;
                    for _ in 0..(1.2 * rate) as usize {
                        player.step(1.0 / rate, &ahead, &world);
                    }
                    if player.feet.y < 3.0 * rise - 0.03 {
                        stuck.push((rise, rate, stood, player.feet));
                    }
                }
            }
        }
        assert!(
            stuck.is_empty(),
            "{} stuck: {:?}",
            stuck.len(),
            stuck.first()
        );
    }

    #[test]
    fn stopping_on_a_stair_edge_does_not_slide_laterally() {
        let world = test_world();
        // Start on the 0.30 m step at z = -3.3 and walk toward the edge at z = -3.0 until
        // overhanging by ~15 cm, then stop completely.
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.32, -3.3), std::f32::consts::PI));
        settle(&mut player, &world);
        let walk_in = Input {
            forward: 1.0,
            ..Input::default()
        };
        while player.feet.z < -2.86 {
            player.step(DT, &walk_in, &world);
        }
        // Let horizontal walking velocity decelerate to zero.
        for _ in 0..12 {
            player.step(DT, &Input::default(), &world);
        }
        let perched = player.feet;
        for _ in 0..60 {
            player.step(DT, &Input::default(), &world);
            assert!(player.grounded, "slipped off stair edge while standing");
        }
        let drift = Vec2::new(player.feet.x - perched.x, player.feet.z - perched.z).length();
        assert!(drift < 0.005, "lateral drift on stair edge: {drift:.4} m");
    }

    #[test]
    fn eye_height_glides_smoothly_across_a_step() {
        let world = test_world();
        let mut player = Player::at(Pose::new(Vec3::new(0.0, 0.05, -2.2), 0.0));
        settle(&mut player, &world);
        let input = Input {
            forward: 1.0,
            ..Input::default()
        };
        let mut max_eye_jump = 0.0_f32;
        let mut prev_eye_y = player.eye().y;
        for _ in 0..80 {
            player.step(DT, &input, &world);
            let eye_y = player.eye().y;
            max_eye_jump = max_eye_jump.max((eye_y - prev_eye_y).abs());
            prev_eye_y = eye_y;
        }
        assert!(
            (player.feet.y - 0.3).abs() < 0.03,
            "did not climb step: y = {}",
            player.feet.y
        );
        assert!(
            max_eye_jump < 0.055,
            "eye height popped too sharply: {max_eye_jump:.4} m in one tick"
        );
        settle(&mut player, &world);
        assert!(
            (player.eye().y - (player.feet.y + EYE_HEIGHT)).abs() < 0.025,
            "eye did not settle to standing height"
        );
    }
}
