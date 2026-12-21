//! World-space diegetic hover and blocked/success feedback halo rings rendered in `Finish::Direct`.

use relic::prelude::*;

/// Duration of the amber-red blocked/withheld ring pulse (seconds).
pub(super) const BLOCKED_FLASH_SECONDS: f32 = 0.45;
/// Duration of the verdigris-green completion ring flash (seconds).
pub(super) const SUCCESS_FLASH_SECONDS: f32 = 0.35;

/// World-space diegetic hover / feedback halo ring rendered in `Finish::Direct`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct HoverHint {
    /// World-space centre of the hovered or triggered target.
    pub position: Vec3,
    /// Halo ring radius in metres.
    pub radius: f32,
    /// Linear RGB tint (warm gold when available, amber-red when blocked, verdigris on completion).
    pub tint: [f32; 3],
}

/// Short-lived diegetic feedback flash after pressing a blocked or completed target.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) enum FeedbackCue {
    /// No active post-click flash.
    #[default]
    None,
    /// Target was locked, blocked by an earlier step, or withheld out of reach.
    Blocked {
        position: Vec3,
        radius: f32,
        remaining: f32,
    },
    /// Puzzle step, toy, exit, or socket placement succeeded.
    Success {
        position: Vec3,
        radius: f32,
        remaining: f32,
    },
}

impl FeedbackCue {
    pub(super) const fn blocked(position: Vec3, radius: f32) -> Self {
        Self::Blocked {
            position,
            radius,
            remaining: BLOCKED_FLASH_SECONDS,
        }
    }

    pub(super) const fn success(position: Vec3, radius: f32) -> Self {
        Self::Success {
            position,
            radius,
            remaining: SUCCESS_FLASH_SECONDS,
        }
    }

    pub(super) fn step(&mut self, dt: f32) {
        match self {
            Self::None => {}
            Self::Blocked { remaining, .. } | Self::Success { remaining, .. } => {
                *remaining -= dt.max(0.0);
                if *remaining <= 0.0 {
                    *self = Self::None;
                }
            }
        }
    }

    pub(super) fn hint(self) -> Option<HoverHint> {
        match self {
            Self::None => None,
            Self::Blocked {
                position,
                radius,
                remaining,
            } => {
                let pulse = 0.72 + 0.28 * (remaining * 28.0).sin().abs();
                Some(HoverHint {
                    position,
                    radius: radius * (0.94 + 0.10 * pulse),
                    tint: [0.96, 0.24, 0.16],
                })
            }
            Self::Success {
                position,
                radius,
                remaining,
            } => {
                let expand = 1.12 - 0.18 * (remaining / SUCCESS_FLASH_SECONDS).clamp(0.0, 1.0);
                Some(HoverHint {
                    position,
                    radius: radius * expand,
                    tint: [0.42, 0.96, 0.68],
                })
            }
        }
    }
}
