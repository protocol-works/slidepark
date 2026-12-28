//! Touch Plus haptic pulse queue and 6-frame tracked-hand velocity estimator (`PoseRing`).

use relic::prelude::*;
use relic_xr::XrHand;
use slidepark::interact::spec::Pose3;

/// Maximum physical throw speed (m/s).
const MAX_THROW_SPEED: f32 = 7.5;
/// No hand is this fast (m/s): the tracked space was turned or moved under it.
const JUMPS: f32 = 16.0;

/// A Touch Plus haptic pulse emitted by the interaction step.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HapticPulse {
    /// Target controller hand.
    pub hand: XrHand,
    /// Strength in `0.0..=1.0`.
    pub amplitude: f32,
    /// Duration in seconds.
    pub duration: f32,
    /// LRA frequency in Hz (`~180` crisp hover tick, `~80` deeper grab/snap thump).
    pub frequency_hz: f32,
}

/// Stack-allocated queue of haptic pulses emitted in one frame (zero heap allocations).
#[derive(Clone, Copy, Debug, Default)]
pub struct HapticQueue {
    items: [Option<HapticPulse>; 6],
    len: usize,
}

impl HapticQueue {
    /// Appends a pulse if space remains.
    pub fn push(&mut self, hand: XrHand, amplitude: f32, duration: f32, frequency_hz: f32) {
        if self.len < self.items.len() {
            self.items[self.len] = Some(HapticPulse {
                hand,
                amplitude,
                duration,
                frequency_hz,
            });
            self.len += 1;
        }
    }

    /// Iterates over queued pulses.
    pub fn iter(&self) -> impl Iterator<Item = HapticPulse> + '_ {
        self.items[..self.len].iter().copied().flatten()
    }
}

/// Fixed 6-frame world-space pose ring buffer for smooth physical throw velocities.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct PoseRing {
    samples: [Option<(Pose3, f32)>; 6],
    cursor: usize,
}

impl PoseRing {
    /// Forgets where the hand has been: what comes next has nothing to do with it.
    pub(super) fn clear(&mut self) {
        *self = Self::default();
    }

    pub(super) fn record(&mut self, pose: Pose3, dt: f32) {
        let last = (self.cursor + self.samples.len() - 1) % self.samples.len();
        if let Some((before, _)) = self.samples[last]
            && before.position.distance(pose.position) > JUMPS * dt.max(1e-4)
        {
            self.clear();
        }
        self.samples[self.cursor] = Some((pose, dt.max(1e-4)));
        self.cursor = (self.cursor + 1) % self.samples.len();
    }

    pub(super) fn velocity(&self) -> (Vec3, Vec3) {
        let mut total_dt = 0.0_f32;
        let mut oldest: Option<Pose3> = None;
        let mut newest: Option<Pose3> = None;
        for step in 0..self.samples.len() {
            let idx = (self.cursor + step) % self.samples.len();
            if let Some((pose, dt)) = self.samples[idx] {
                if oldest.is_none() {
                    oldest = Some(pose);
                } else {
                    total_dt += dt;
                }
                newest = Some(pose);
            }
        }
        let (Some(a), Some(b)) = (oldest, newest) else {
            return (Vec3::ZERO, Vec3::ZERO);
        };
        if total_dt < 1e-3 {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        let linear = ((b.position - a.position) / total_dt).clamp_length_max(MAX_THROW_SPEED);
        let dq = (b.rotation * a.rotation.conjugate()).normalize();
        let (axis, mut angle) = dq.to_axis_angle();
        if angle > std::f32::consts::PI {
            angle -= std::f32::consts::TAU;
        }
        let angular = (axis * (angle / total_dt)).clamp_length_max(12.0);
        (linear, angular)
    }

    /// Short-window (`<= 3` newest samples) linear and angular velocity for crisp wrist-flick
    /// detection without diluting short impulses over the full throw buffer.
    pub(super) fn flick_velocity(&self) -> (Vec3, Vec3) {
        let n = self.samples.len();
        let mut recent: [Option<(Pose3, f32)>; 3] = [None; 3];
        let mut count = 0;
        for back in 1..=n {
            let idx = (self.cursor + n - back) % n;
            if let Some(sample) = self.samples[idx] {
                recent[count] = Some(sample);
                count += 1;
                if count == 3 {
                    break;
                }
            }
        }
        if count < 2 {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        let newest = recent[0];
        let oldest = recent[count - 1];
        let mut total_dt = 0.0_f32;
        for item in recent.iter().take(count - 1).flatten() {
            total_dt += item.1;
        }
        let (Some((b, _)), Some((a, _))) = (newest, oldest) else {
            return (Vec3::ZERO, Vec3::ZERO);
        };
        if total_dt < 1e-3 {
            return (Vec3::ZERO, Vec3::ZERO);
        }
        let linear = (b.position - a.position) / total_dt;
        let dq = (b.rotation * a.rotation.conjugate()).normalize();
        let (axis, mut angle) = dq.to_axis_angle();
        if angle > std::f32::consts::PI {
            angle -= std::f32::consts::TAU;
        }
        let angular = axis * (angle / total_dt);
        (linear, angular)
    }
}
