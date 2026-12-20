//! Configurable VR locomotion and comfort: snap/smooth turning, smooth/teleport movement
//! (parabolic arc against walkable surfaces), and ride-comfort vignette intensity.

use relic::physics::PhysicsWorld;
use relic::prelude::*;
use relic_xr::{XrActions, XrPose};
use slidepark::script::wrap_angle;

/// Maximum slope cosine for a teleport landing surface (matches `player::MAX_SLOPE_COS`).
const MAX_SLOPE_COS: f32 = 0.69;
/// Number of parabolic segments sampled along a teleport arc.
pub const ARC_STEPS: usize = 12;
/// Initial launch speed of the teleport parabola (m/s).
const TELEPORT_SPEED: f32 = 6.2;
/// Gravity along the teleport parabola (m/s^2).
const TELEPORT_GRAVITY: f32 = 9.8;
/// Duration of each parabola step (seconds).
const ARC_DT: f32 = 0.085;
/// Thumbstick push threshold to start aiming a teleport.
const TELEPORT_ENGAGE: f32 = 0.55;
/// Thumbstick release threshold to execute a teleport.
const TELEPORT_RELEASE: f32 = 0.22;

/// How the right thumbstick rotates the player's tracked space.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TurnMode {
    /// Discrete snap turns of `degrees` per stick flick.
    Snap {
        /// Snap increment in degrees (typically 30 or 45).
        degrees: f32,
    },
    /// Continuous smooth turning at `rad_per_sec`.
    Smooth {
        /// Maximum turn speed in radians per second.
        rad_per_sec: f32,
    },
}

impl Default for TurnMode {
    fn default() -> Self {
        Self::Snap { degrees: 30.0 }
    }
}

impl TurnMode {
    /// Parses `snap`, `snap30`, `snap45`, or `smooth`.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "snap" | "snap30" | "30" => Some(Self::Snap { degrees: 30.0 }),
            "snap45" | "45" => Some(Self::Snap { degrees: 45.0 }),
            "smooth" | "continuous" => Some(Self::Smooth { rad_per_sec: 1.9 }),
            _ => None,
        }
    }
}

/// How the left thumbstick moves the player on foot.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum MoveMode {
    /// Continuous thumbstick walking.
    #[default]
    Smooth,
    /// Parabolic arc teleportation (push left stick forward to aim, release to teleport).
    Teleport,
}

impl MoveMode {
    /// Parses `smooth` or `teleport`.
    pub fn parse(text: &str) -> Option<Self> {
        match text.trim().to_ascii_lowercase().as_str() {
            "smooth" | "walk" => Some(Self::Smooth),
            "teleport" | "blink" => Some(Self::Teleport),
            _ => None,
        }
    }
}

/// User-facing VR locomotion and comfort preferences.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LocomotionConfig {
    /// Snap vs smooth turning on the right stick.
    pub turn: TurnMode,
    /// Smooth walking vs parabolic teleport on the left stick.
    pub movement: MoveMode,
    /// Subtle peripheral vignette during rides and smooth turning.
    pub comfort_vignette: bool,
}

impl Default for LocomotionConfig {
    fn default() -> Self {
        Self {
            turn: TurnMode::default(),
            movement: MoveMode::default(),
            comfort_vignette: true,
        }
    }
}

/// Current teleport arc state (explicit state machine, zero allocations).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum TeleportState {
    /// Not aiming a teleport.
    #[default]
    Idle,
    /// Aiming a parabolic arc from the left controller.
    Aiming {
        /// Sampled world-space points along the arc (`0..count`).
        points: [Vec3; ARC_STEPS + 1],
        /// Number of valid points in `points`.
        count: usize,
        /// Valid walkable landing point, if the arc hit a walkable floor.
        landing: Option<Vec3>,
    },
}

/// Stateful teleport controller and comfort vignette smoother.
#[derive(Clone, Copy, Debug)]
pub struct Locomotion {
    /// Active preferences.
    pub config: LocomotionConfig,
    /// Current teleport aiming state.
    pub teleport: TeleportState,
    /// Smoothed peripheral vignette strength (`0.0..=1.0`).
    vignette: f32,
}

impl Locomotion {
    /// Creates a locomotion controller with `config`.
    pub const fn new(config: LocomotionConfig) -> Self {
        Self {
            config,
            teleport: TeleportState::Idle,
            vignette: 0.0,
        }
    }

    /// Current peripheral comfort vignette strength (`0.0..=1.0`).
    pub const fn vignette(&self) -> f32 {
        self.vignette
    }

    /// Steps teleport aiming (when `MoveMode::Teleport` and walking) and smooths the comfort
    /// vignette. Returns `Some(feet_pos)` on the frame a valid teleport commits.
    pub fn step(
        &mut self,
        dt: f32,
        walking: bool,
        riding: bool,
        actions_world: &XrActions,
        world: Option<&PhysicsWorld>,
    ) -> Option<Vec3> {
        let mut commit = None;
        if walking && self.config.movement == MoveMode::Teleport {
            let stick_y = actions_world.left.thumbstick.y;
            match self.teleport {
                TeleportState::Idle => {
                    if stick_y > TELEPORT_ENGAGE
                        && let Some(pose) = actions_world
                            .left
                            .aim_pose
                            .or(actions_world.left.grip_pose)
                        && let Some(physics) = world
                    {
                        self.teleport = sample_arc(pose, physics);
                    }
                }
                TeleportState::Aiming { landing, .. } => {
                    if stick_y < TELEPORT_RELEASE {
                        commit = landing;
                        self.teleport = TeleportState::Idle;
                    } else if let Some(pose) = actions_world
                        .left
                        .aim_pose
                        .or(actions_world.left.grip_pose)
                        && let Some(physics) = world
                    {
                        self.teleport = sample_arc(pose, physics);
                    } else {
                        self.teleport = TeleportState::Idle;
                    }
                }
            }
        } else {
            self.teleport = TeleportState::Idle;
        }

        // Comfort vignette target: subtle peripheral framing during rides or smooth turning.
        let target_vignette = if !self.config.comfort_vignette {
            0.0
        } else if riding {
            0.55
        } else if matches!(self.config.turn, TurnMode::Smooth { .. })
            && actions_world.right.thumbstick.x.abs() > 0.2
        {
            0.35 * actions_world.right.thumbstick.x.abs().min(1.0)
        } else {
            0.0
        };
        let alpha = 1.0 - (-8.0 * dt.max(0.0)).exp();
        self.vignette += (target_vignette - self.vignette) * alpha;
        if self.vignette < 0.005 && target_vignette == 0.0 {
            self.vignette = 0.0;
        }

        commit
    }
}

/// Computes a smooth-turn yaw delta (radians) for `TurnMode::Smooth`.
pub fn smooth_turn_delta(dt: f32, stick_x: f32, rad_per_sec: f32, dead_zone: f32) -> f32 {
    if stick_x.abs() <= dead_zone {
        return 0.0;
    }
    let mag = ((stick_x.abs() - dead_zone) / (1.0 - dead_zone)).clamp(0.0, 1.0);
    wrap_angle(-stick_x.signum() * mag * rad_per_sec * dt)
}

/// Samples a parabolic teleport arc from `origin_pose` against static `physics`.
fn sample_arc(origin_pose: XrPose, physics: &PhysicsWorld) -> TeleportState {
    let mut points = [Vec3::ZERO; ARC_STEPS + 1];
    let mut p = origin_pose.position;
    let mut v = (origin_pose.orientation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z) * TELEPORT_SPEED;
    points[0] = p;
    let mut count = 1;
    let mut landing = None;
    for (step, slot) in points.iter_mut().enumerate().skip(1) {
        let next = p + v * ARC_DT + Vec3::NEG_Y * (0.5 * TELEPORT_GRAVITY * ARC_DT * ARC_DT);
        let seg = next - p;
        let len = seg.length();
        if len > 1e-4
            && let Some(hit) = physics.raycast(&Ray::new(p, seg), len, None)
        {
            *slot = hit.point;
            count = step + 1;
            if hit.normal.y >= MAX_SLOPE_COS {
                // Verify headroom above the landing spot so the player cannot teleport into a wall.
                let headroom = physics.sweep_sphere(
                    hit.point + Vec3::Y * 0.45,
                    0.26,
                    Vec3::Y,
                    1.1,
                    None,
                );
                if headroom.is_none() {
                    landing = Some(hit.point);
                }
            }
            break;
        }
        p = next;
        v.y -= TELEPORT_GRAVITY * ARC_DT;
        *slot = p;
        count = step + 1;
    }
    TeleportState::Aiming {
        points,
        count,
        landing,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use slidepark::player::collision_world;
    use slidepark::zone::Collider;

    #[test]
    fn turn_and_move_modes_parse_cleanly() {
        assert_eq!(TurnMode::parse("snap"), Some(TurnMode::Snap { degrees: 30.0 }));
        assert_eq!(TurnMode::parse("snap45"), Some(TurnMode::Snap { degrees: 45.0 }));
        assert!(matches!(TurnMode::parse("smooth"), Some(TurnMode::Smooth { .. })));
        assert_eq!(MoveMode::parse("smooth"), Some(MoveMode::Smooth));
        assert_eq!(MoveMode::parse("teleport"), Some(MoveMode::Teleport));
        assert_eq!(MoveMode::parse("nope"), None);
    }

    #[test]
    fn teleport_arc_finds_flat_floor_and_rejects_wall() {
        let physics = collision_world(&[
            Collider::floor(0.0, 0.0, 20.0, 20.0, 0.0),
            Collider::aabb(Vec3::new(-5.0, 0.0, -2.0), Vec3::new(5.0, 4.0, -1.8)),
        ]);
        // Aim slightly down towards +Z (clear floor).
        let clear = sample_arc(
            XrPose::new(
                Vec3::new(0.0, 1.2, 0.0),
                Quat::from_rotation_y(std::f32::consts::PI) * Quat::from_rotation_x(-0.2),
            ),
            &physics,
        );
        match clear {
            TeleportState::Aiming { landing, .. } => {
                let pt = landing.expect("clear floor landing");
                assert!(pt.y.abs() < 0.05 && pt.z > 0.5);
            }
            TeleportState::Idle => panic!("expected aiming state"),
        }
        // Aim straight at the vertical wall at z = -1.8.
        let wall = sample_arc(XrPose::new(Vec3::new(0.0, 1.2, 0.0), Quat::IDENTITY), &physics);
        match wall {
            TeleportState::Aiming { landing, .. } => assert!(landing.is_none()),
            TeleportState::Idle => panic!("expected aiming state"),
        }
    }
}
