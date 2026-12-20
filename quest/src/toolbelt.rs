//! Chest-mounted (heart height) hanging VR flashlight holster with a deterministic 2D damped
//! pendulum.
//!
//! When docked, the flashlight hangs downward by its tailcap D-ring from the left chest (heart
//! height) and sways naturally as the player walks, turns, and stops. Either hand can pull it
//! off the chest, toggle its beam with the trigger while held, and snap it back onto the chest
//! (or let it glide smoothly back if dropped away so it is never lost).

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::game::FlashlightOverride;
use slidepark::interact::spec::Pose3;
use slidepark::script::wrap_angle;
use slidepark::zone::yaw_forward;

/// Yaw deadband (radians) before the torso frame starts turning to follow head gaze (`35°`).
const BELT_DEADBAND: f32 = 35.0_f32.to_radians();
/// Exponential smoothing rate for torso yaw follow.
const BELT_YAW_RATE: f32 = 6.0;
/// Vertical drop from eye level to chest / heart height where the D-ring hangs (metres).
const CHEST_DROP: f32 = 0.25;
/// Lateral offset of the hanging loop to the left chest / heart side (metres).
const DOCK_LEFT: f32 = 0.14;
/// Forward offset of the hanging loop in front of the sternum (metres).
const DOCK_FORWARD: f32 = 0.17;
/// Distance from the tailcap D-ring pivot down to the torch's local origin (metres).
const HANG_PIVOT_LEN: f32 = 0.112;
/// Pendulum natural angular frequency (rad/s, `sqrt(g / L)` for `L ≈ 0.135 m`).
const PENDULUM_OMEGA: f32 = 8.5;
/// Pendulum damping ratio (`< 1` for lively underdamped dangle that settles cleanly).
const PENDULUM_ZETA: f32 = 0.28;
/// Coupling from horizontal anchor acceleration (m/s^2) to angular acceleration (rad/s^2).
const PENDULUM_ACCEL_GAIN: f32 = 0.72;
/// Maximum outward/lateral swing angle (radians).
const MAX_SWING_RAD: f32 = 0.52;
/// Minimum forward swing angle (negative tilts inward toward the chest; clamped to avoid clipping).
const MIN_FORWARD_SWING_RAD: f32 = -0.06;
/// Release distance within which the flashlight snaps directly into the chest holster (metres).
pub const DOCK_SNAP_RADIUS: f32 = 0.28;
/// Proximity grab radius around the hanging flashlight (metres).
pub const TORCH_GRAB_RADIUS: f32 = 0.22;
/// Seconds a dropped flashlight takes to glide back into the chest holster.
const RETURN_SECONDS: f32 = 0.45;
/// Distance from torch centre to its front lens muzzle along `-Z` (metres).
const MUZZLE_OFFSET: f32 = 0.105;

/// Where the grabbable flashlight currently is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TorchState {
    /// Hanging from the chest loop by its tailcap D-ring.
    Docked,
    /// Held in the given hand at `grab_offset` relative to the hand's grip pose.
    Held {
        /// Which hand holds the flashlight.
        hand: XrHand,
        /// Offset from hand grip pose to torch pose.
        grab_offset: Pose3,
    },
    /// Gliding back from `from` into the chest holster after being dropped away.
    Returning {
        /// World-space pose when released.
        from: Pose3,
        /// Elapsed seconds in `[0, RETURN_SECONDS]`.
        t: f32,
    },
}

/// Chest holster and hanging/dangling flashlight controller.
#[derive(Clone, Copy, Debug)]
pub struct Toolbelt {
    /// Smoothed torso heading in world space (radians; `0` faces `-Z`).
    yaw: f32,
    /// Current state of the flashlight.
    state: TorchState,
    /// Current world-space pose of the flashlight.
    pose: Pose3,
    /// Whether the flashlight beam is switched on.
    on: bool,
    /// Pendulum swing angles `(right_rad, forward_rad)` in torso-local frame.
    swing: Vec2,
    /// Angular velocity `(d_right, d_forward)` in rad/s.
    swing_vel: Vec2,
    /// Previous frame's chest anchor position for deterministic acceleration estimation.
    prev_anchor: Option<Vec3>,
    /// Previous frame's smoothed anchor horizontal velocity.
    prev_vel: Vec3,
}

impl Toolbelt {
    /// Starts hanging from the left chest at heart height relative to `eye`, beam off.
    pub fn new(eye: Vec3, initial_yaw: f32) -> Self {
        let anchor = chest_anchor(eye, initial_yaw);
        let pose = hanging_pose(anchor, initial_yaw, Vec2::ZERO);
        Self {
            yaw: initial_yaw,
            state: TorchState::Docked,
            pose,
            on: false,
            swing: Vec2::ZERO,
            swing_vel: Vec2::ZERO,
            prev_anchor: Some(anchor),
            prev_vel: Vec3::ZERO,
        }
    }

    /// Current flashlight state.
    pub const fn state(&self) -> TorchState {
        self.state
    }

    /// Current world-space pose of the flashlight mesh.
    pub const fn pose(&self) -> Pose3 {
        self.pose
    }

    /// Current pendulum swing angles `(right_rad, forward_rad)`.
    pub const fn swing(&self) -> Vec2 {
        self.swing
    }

    /// World-space pose of the hanging flashlight at rest on the chest relative to `eye`.
    pub fn dock_pose(&self, eye: Vec3) -> Pose3 {
        hanging_pose(chest_anchor(eye, self.yaw), self.yaw, self.swing)
    }

    /// Whether the flashlight beam is currently switched on.
    pub const fn is_on(&self) -> bool {
        self.on
    }

    /// Whether the flashlight can be grabbed right now (docked or returning).
    pub const fn is_grabbable(&self) -> bool {
        !matches!(self.state, TorchState::Held { .. })
    }

    /// Toggles the flashlight beam on/off and returns the new state.
    pub fn toggle(&mut self) -> bool {
        self.on = !self.on;
        self.on
    }

    /// Grabs the flashlight into `hand`, seating its knurled brass grip barrel inside the curled
    /// gloved palm with the sliding brass thumb switch right under the thumb and the bezel
    /// extending cleanly past the index knuckle.
    pub fn grab(&mut self, hand: XrHand) {
        let side = match hand {
            XrHand::Left => -1.0_f32,
            XrHand::Right => 1.0_f32,
        };
        let hand_rot = crate::visuals::gloved_hand::grip_to_hand_rotation(side);
        // Roll torch +Y (thumb switch) toward the thumb (-side * X in hand space) while keeping
        // torch -Z (beam) aligned straight along the hand's pointing direction.
        let torch_rot = (hand_rot * Quat::from_rotation_z(side * std::f32::consts::FRAC_PI_2))
            .normalize();
        // Seat the knurled barrel (torch local z ≈ +0.048) inside the curled palm hollow
        // (hand local y ≈ -0.028, z ≈ -0.010).
        let palm_hollow = hand_rot * Vec3::new(0.0, -0.028, -0.056);
        let grab_offset = Pose3::new(palm_hollow, torch_rot);
        self.state = TorchState::Held { hand, grab_offset };
    }

    /// Updates the world pose of the held flashlight directly (used by [`crate::hands::VrHands`]
    /// during smooth float-in and authored [`GraspPose`] tracking).
    pub fn set_held_pose(&mut self, hand: XrHand, pose: Pose3) {
        if matches!(self.state, TorchState::Held { hand: h, .. } if h == hand) {
            self.pose = pose;
        }
    }

    /// Releases the flashlight from `hand`. If within [`DOCK_SNAP_RADIUS`] of the chest dock it
    /// snaps immediately with a gentle pendulum catch; otherwise it glides smoothly back. Returns
    /// `true` if it snapped directly into the dock.
    pub fn release(&mut self, hand: XrHand, eye: Vec3) -> bool {
        if !matches!(self.state, TorchState::Held { hand: h, .. } if h == hand) {
            return false;
        }
        let anchor = chest_anchor(eye, self.yaw);
        let dock = hanging_pose(anchor, self.yaw, Vec2::ZERO);
        if self.pose.position.distance(dock.position) <= DOCK_SNAP_RADIUS {
            self.state = TorchState::Docked;
            self.swing = Vec2::new(0.0, 0.14);
            self.swing_vel = Vec2::new(0.6, 1.4);
            self.pose = hanging_pose(anchor, self.yaw, self.swing);
            true
        } else {
            self.state = TorchState::Returning {
                from: self.pose,
                t: 0.0,
            };
            false
        }
    }

    /// Forces the flashlight back to the chest holster (e.g. when entering a ride).
    pub fn dock_immediately(&mut self, eye: Vec3) {
        let anchor = chest_anchor(eye, self.yaw);
        self.state = TorchState::Docked;
        self.swing = Vec2::ZERO;
        self.swing_vel = Vec2::ZERO;
        self.prev_anchor = Some(anchor);
        self.prev_vel = Vec3::ZERO;
        self.pose = hanging_pose(anchor, self.yaw, Vec2::ZERO);
    }

    /// Advances torso yaw smoothing, 2D damped pendulum dangle, and flashlight world pose.
    pub fn step(
        &mut self,
        dt: f32,
        eye: Vec3,
        head_yaw: f32,
        left_grip: Option<Pose3>,
        right_grip: Option<Pose3>,
    ) {
        let dt = dt.clamp(0.0, 0.05);
        // Follow head yaw only outside the ±35° deadband so glancing around keeps the chest steady.
        let delta = wrap_angle(head_yaw - self.yaw);
        if delta.abs() > BELT_DEADBAND {
            let excess = delta - delta.signum() * BELT_DEADBAND;
            let alpha = 1.0 - (-BELT_YAW_RATE * dt).exp();
            self.yaw = wrap_angle(self.yaw + excess * alpha);
        }

        let anchor = chest_anchor(eye, self.yaw);
        if dt > 1e-4 {
            self.step_pendulum(dt, anchor);
        }
        let dock = hanging_pose(anchor, self.yaw, self.swing);

        match self.state {
            TorchState::Docked => {
                self.pose = dock;
            }
            TorchState::Held { hand, grab_offset } => {
                let hand_pose = match hand {
                    XrHand::Left => left_grip,
                    XrHand::Right => right_grip,
                };
                if let Some(hp) = hand_pose {
                    self.pose = Pose3::new(
                        hp.position + hp.rotation * grab_offset.position,
                        (hp.rotation * grab_offset.rotation).normalize(),
                    );
                }
            }
            TorchState::Returning { from, mut t } => {
                t += dt;
                if t >= RETURN_SECONDS {
                    self.state = TorchState::Docked;
                    self.swing = Vec2::new(0.0, 0.10);
                    self.swing_vel = Vec2::new(0.4, 1.1);
                    self.pose = hanging_pose(anchor, self.yaw, self.swing);
                } else {
                    let u = (t / RETURN_SECONDS).clamp(0.0, 1.0);
                    let k = u * u * (3.0 - 2.0 * u);
                    self.pose = Pose3::new(
                        from.position.lerp(dock.position, k),
                        from.rotation.slerp(dock.rotation, k),
                    );
                    self.state = TorchState::Returning { from, t };
                }
            }
        }
    }

    fn step_pendulum(&mut self, dt: f32, anchor: Vec3) {
        let prev = self.prev_anchor.replace(anchor).unwrap_or(anchor);
        let raw_vel = (anchor - prev) / dt;
        // Ignore teleports / huge discontinuities so the pendulum never explodes.
        if raw_vel.length() > 12.0 {
            self.prev_vel = Vec3::ZERO;
            return;
        }
        let horiz_vel = Vec3::new(raw_vel.x, 0.0, raw_vel.z);
        let smooth = 1.0 - (-18.0 * dt).exp();
        let vel = self.prev_vel.lerp(horiz_vel, smooth);
        let acc = ((vel - self.prev_vel) / dt).clamp_length_max(18.0);
        self.prev_vel = vel;

        let forward = yaw_forward(self.yaw);
        let right = Vec3::new(-forward.z, 0.0, forward.x);
        // Walking forward (+acc_fwd) swings the hanging bottom backward (-forward), and stopping
        // swings it forward (+forward); also add a subtle rhythmic stride impulse when walking.
        let acc_local = Vec2::new(acc.dot(right), acc.dot(forward));
        let force = -acc_local * PENDULUM_ACCEL_GAIN;

        // Semi-implicit Euler integration of the 2D damped pendulum.
        let spring = -PENDULUM_OMEGA * PENDULUM_OMEGA * self.swing
            - 2.0 * PENDULUM_ZETA * PENDULUM_OMEGA * self.swing_vel;
        self.swing_vel += (force + spring) * dt;
        self.swing += self.swing_vel * dt;

        // Prevent clipping inward into the player's chest (soft bounce on sternum).
        if self.swing.y < MIN_FORWARD_SWING_RAD {
            self.swing.y = MIN_FORWARD_SWING_RAD;
            if self.swing_vel.y < 0.0 {
                self.swing_vel.y = -self.swing_vel.y * 0.25;
            }
        }
        self.swing.x = self.swing.x.clamp(-MAX_SWING_RAD, MAX_SWING_RAD);
        self.swing.y = self.swing.y.clamp(MIN_FORWARD_SWING_RAD, MAX_SWING_RAD);
    }

    /// Computes the [`FlashlightOverride`] for `Game::set_flashlight_override`.
    /// Shadows stay off on Quest VR to respect the mobile 3-shadow-light budget.
    pub fn light_override(&self) -> FlashlightOverride {
        let dir = (self.pose.rotation * Vec3::NEG_Z).normalize_or(Vec3::NEG_Z);
        FlashlightOverride {
            position: self.pose.position + dir * MUZZLE_OFFSET,
            direction: dir,
            on: self.on,
            cast_shadow: false,
        }
    }
}

fn chest_anchor(eye: Vec3, yaw: f32) -> Vec3 {
    let forward = yaw_forward(yaw);
    let right = Vec3::new(-forward.z, 0.0, forward.x);
    eye - Vec3::Y * CHEST_DROP - right * DOCK_LEFT + forward * DOCK_FORWARD
}

/// Computes the world pose of the torch hanging downward from its tailcap D-ring at `anchor`.
fn hanging_pose(anchor: Vec3, yaw: f32, swing: Vec2) -> Pose3 {
    // At rest, torch local `-Z` (lens/beam) points straight down (`-Y`), local `+Z` (tailcap
    // D-ring at `+HANG_PIVOT_LEN`) points straight up (`+Y`), and switch (`+Y`) faces outward.
    // `Quat::from_rotation_x(-FRAC_PI_2)` maps local `-Z` -> `-Y`, `+Z` -> `+Y`, `+Y` -> `-Z` (forward).
    let base = Quat::from_rotation_y(yaw) * Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
    // Swing around torso-local axes:
    // - `swing.y` (+forward) tilts bottom forward (rotation about torso `+X` / right axis).
    // - `swing.x` (+right) tilts bottom right (rotation about torso `+Z` / back axis).
    let swing_rot = Quat::from_rotation_y(yaw)
        * Quat::from_rotation_x(swing.y)
        * Quat::from_rotation_z(swing.x)
        * Quat::from_rotation_y(-yaw);
    let rotation = (swing_rot * base).normalize();
    // Tailcap D-ring is at local `+Z * HANG_PIVOT_LEN`; place it right on `anchor`.
    let position = anchor - rotation * (Vec3::Z * HANG_PIVOT_LEN);
    Pose3::new(position, rotation)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chest_holster_hangs_downward_and_sways_on_walk() {
        let eye = Vec3::new(0.0, 1.62, 0.0);
        let mut belt = Toolbelt::new(eye, 0.0);
        let rest_dir = belt.pose().rotation * Vec3::NEG_Z;
        assert!(
            rest_dir.y < -0.99,
            "docked flashlight should hang straight down, got {rest_dir:?}"
        );

        // Accelerate forward along -Z for 0.25 s, then stop: pendulum should visibly swing.
        let mut eye_pos = eye;
        let mut max_swing = 0.0_f32;
        for i in 0..45 {
            let speed = if i < 15 { 2.8 } else { 0.0 };
            eye_pos.z -= speed / 60.0;
            belt.step(1.0 / 60.0, eye_pos, 0.0, None, None);
            max_swing = max_swing.max(belt.swing().length());
        }
        assert!(
            max_swing > 0.08,
            "flashlight did not sway when walking/stopping: max_swing={max_swing}"
        );

        // Let it settle back toward rest.
        for _ in 0..180 {
            belt.step(1.0 / 60.0, eye_pos, 0.0, None, None);
        }
        assert!(
            belt.swing().length() < 0.03,
            "pendulum did not damp out: {:?}",
            belt.swing()
        );
    }

    #[test]
    fn chest_holster_respects_yaw_deadband_and_returns_when_dropped() {
        let eye = Vec3::new(0.0, 1.62, 0.0);
        let mut belt = Toolbelt::new(eye, 0.0);
        for _ in 0..30 {
            belt.step(1.0 / 60.0, eye, 0.4, None, None);
        }
        assert!(belt.yaw.abs() < 1e-4, "holster moved inside deadband");

        for _ in 0..90 {
            belt.step(1.0 / 60.0, eye, std::f32::consts::FRAC_PI_2, None, None);
        }
        assert!(belt.yaw > 0.7, "holster did not follow large turn");

        belt.grab(XrHand::Left);
        assert!(belt.toggle());
        let far_hand = Pose3::new(Vec3::new(0.0, 1.4, -1.2), Quat::IDENTITY);
        belt.step(1.0 / 60.0, eye, std::f32::consts::FRAC_PI_2, Some(far_hand), None);
        assert!(!belt.release(XrHand::Left, eye));
        assert!(matches!(belt.state(), TorchState::Returning { .. }));
        for _ in 0..40 {
            belt.step(1.0 / 60.0, eye, std::f32::consts::FRAC_PI_2, None, None);
        }
        assert_eq!(belt.state(), TorchState::Docked);
    }
}
