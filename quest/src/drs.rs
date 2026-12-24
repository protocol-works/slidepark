//! Deterministic hysteresis Dynamic Resolution Scaling (DRS) governor paired with Fixed Foveated
//! Rendering (`XR_FB_foveation` / `VK_EXT_fragment_density_map`).
//!
//! Starts at `1.00` (full swapchain extent) with the configured FFR level (`High` on
//! `Quest3Crisp`). If rolling frame interval exceeds the half-rate AppSW budget (e.g. `27.78 ms`
//! for `36→72 Hz`) across a sustained window, steps down in `5%` increments (`0.95 -> 0.90 -> ...
//! -> 0.65`) and disables center-anchored FFR whenever `scale < 0.95` so top-left `image_rect`
//! sub-viewports are shaded uniformly. When frame times settle back on budget with ample headroom,
//! steps smoothly back up toward `1.00` and restores FFR.

use relic_xr::XrFoveationLevel;
use slidepark::vr::VrFoveation;

/// Minimum dynamic sub-viewport scale fraction relative to the allocated swapchain.
const MIN_SCALE: f32 = 0.65;
/// Step increment (5% per step).
const STEP: f32 = 0.05;
/// Warmup grace period on startup and scene transitions so initial pipeline compilation never
/// triggers a resolution step-down.
const WARMUP_SECONDS: f32 = 3.0;
/// Cooldown seconds after any scale change to prevent oscillation.
const COOLDOWN_SECONDS: f32 = 0.75;
/// Sustained overload seconds required before stepping down one tier.
const DOWN_WINDOW_SECONDS: f32 = 0.50;
/// Sustained on-budget headroom seconds required before stepping up one tier.
const UP_WINDOW_SECONDS: f32 = 2.00;

/// Converts Slidepark's GPU-free [`VrFoveation`] enum to `relic-xr`'s [`XrFoveationLevel`].
pub const fn to_xr_foveation(level: VrFoveation) -> XrFoveationLevel {
    match level {
        VrFoveation::Off => XrFoveationLevel::Off,
        VrFoveation::Low => XrFoveationLevel::Low,
        VrFoveation::Medium => XrFoveationLevel::Medium,
        VrFoveation::High => XrFoveationLevel::High,
        VrFoveation::HighTop => XrFoveationLevel::HighTop,
    }
}

/// Deterministic hysteresis Dynamic Resolution Scaling controller.
#[derive(Clone, Copy, Debug)]
pub struct DrsGovernor {
    enabled: bool,
    base_foveation: XrFoveationLevel,
    target_frame_ms: f32,
    scale: f32,
    manual_ceiling: f32,
    scene_share: f32,
    ema_ms: f32,
    cooldown: f32,
    slow_accum: f32,
    fast_accum: f32,
    last_slot: Option<usize>,
}

impl DrsGovernor {
    /// Creates a governor for the given target refresh rate and SpaceWarp mode.
    pub fn new(
        enabled: bool,
        foveation: VrFoveation,
        refresh_hz: Option<f32>,
        space_warp: bool,
    ) -> Self {
        let hz = refresh_hz.unwrap_or(72.0).max(30.0);
        let target_fps = if space_warp { hz * 0.5 } else { hz };
        let target_frame_ms = 1000.0 / target_fps;
        Self {
            enabled,
            base_foveation: to_xr_foveation(foveation),
            target_frame_ms,
            scale: 1.0,
            manual_ceiling: 1.0,
            scene_share: 1.0,
            ema_ms: target_frame_ms,
            cooldown: WARMUP_SECONDS,
            slow_accum: 0.0,
            fast_accum: 0.0,
            last_slot: None,
        }
    }

    /// Current effective dynamic scale fraction (`0.65..=1.00`).
    pub const fn scale(&self) -> f32 {
        if self.enabled && self.scale < self.manual_ceiling {
            self.scale
        } else {
            self.manual_ceiling
        }
    }

    /// Caps the active sub-viewport fraction relative to the allocated swapchain (used when the
    /// player lowers Render Scale live in the VR Settings Menu).
    pub fn set_manual_ceiling(&mut self, ceiling: f32) {
        self.manual_ceiling = ceiling.clamp(MIN_SCALE, 1.0);
    }

    /// How wide the picture of the scene on screen is, as a part of what it would be otherwise. The
    /// foveation stays on: so close to its full width the sharp middle is hardly off.
    pub fn set_scene_share(&mut self, share: f32) {
        self.scene_share = share.clamp(MIN_SCALE, 1.0);
    }

    /// Updates automatic DRS and base Fixed Foveated Rendering level after a live preset switch.
    pub fn reconfigure(&mut self, enabled: bool, foveation: VrFoveation) {
        self.enabled = enabled;
        self.base_foveation = to_xr_foveation(foveation);
        if !enabled {
            self.scale = 1.0;
        }
    }

    /// Desired `XrFoveationLevel` for the current scale (`Off` when `< 0.95` so a top-left
    /// `image_rect` sub-viewport is never shaded with an off-center density map).
    pub fn desired_foveation(&self) -> XrFoveationLevel {
        if self.scale() >= 0.949 {
            self.base_foveation
        } else {
            XrFoveationLevel::Off
        }
    }

    /// Active sub-viewport extent (`None` when at full `1.00` swapchain resolution).
    pub fn sub_extent(&self, swapchain_extent: [u32; 2]) -> Option<[u32; 2]> {
        let eff = (self.scale() * self.scene_share).max(MIN_SCALE);
        if eff >= 0.995 {
            return None;
        }
        let even = |dim: u32| {
            let scaled = ((dim as f32 * eff).round() as u32).clamp(2, dim);
            (scaled & !1).max(2)
        };
        Some([even(swapchain_extent[0]), even(swapchain_extent[1])])
    }

    /// Observes one completed frame (`dt` seconds between headset display timestamps, `cpu_ms`
    /// spent in app CPU game+draw, and current scene `slot`). Returns `true` if `scale` changed.
    pub fn observe(&mut self, dt: f32, cpu_ms: f32, slot: usize) -> bool {
        if !self.enabled || !(dt.is_finite() && dt > 0.0) {
            return false;
        }
        if self.last_slot.replace(slot) != Some(slot) {
            self.cooldown = WARMUP_SECONDS;
            self.slow_accum = 0.0;
            self.fast_accum = 0.0;
            self.ema_ms = self.target_frame_ms;
            return false;
        }

        if self.cooldown > 0.0 {
            self.cooldown = (self.cooldown - dt).max(0.0);
            self.ema_ms = self.target_frame_ms;
            return false;
        }

        let frame_ms = (dt * 1000.0).clamp(4.0, 80.0);
        let alpha = 1.0 - (-dt / 0.25).exp();
        self.ema_ms += (frame_ms - self.ema_ms) * alpha;

        if self.ema_ms > self.target_frame_ms * 1.06 {
            self.slow_accum += dt;
            self.fast_accum = 0.0;
            if self.slow_accum >= DOWN_WINDOW_SECONDS && self.scale > MIN_SCALE + 1e-3 {
                self.scale = ((self.scale - STEP) * 20.0).round() / 20.0;
                self.scale = self.scale.clamp(MIN_SCALE, 1.0);
                self.cooldown = COOLDOWN_SECONDS;
                self.slow_accum = 0.0;
                return true;
            }
        } else if self.ema_ms <= self.target_frame_ms * 1.02 && cpu_ms < self.target_frame_ms * 0.60
        {
            self.fast_accum += dt;
            self.slow_accum = 0.0;
            if self.fast_accum >= UP_WINDOW_SECONDS && self.scale < 1.0 - 1e-3 {
                self.scale = ((self.scale + STEP) * 20.0).round() / 20.0;
                self.scale = self.scale.clamp(MIN_SCALE, 1.0);
                self.cooldown = COOLDOWN_SECONDS;
                self.fast_accum = 0.0;
                return true;
            }
        } else {
            self.slow_accum = (self.slow_accum - dt * 0.5).max(0.0);
            self.fast_accum = (self.fast_accum - dt * 0.5).max(0.0);
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_heavy_scene_is_drawn_smaller_and_stays_foveated() {
        let mut drs = DrsGovernor::new(false, VrFoveation::High, Some(80.0), true);
        drs.set_scene_share(0.875);
        assert_eq!(drs.sub_extent([1075, 1126]), Some([940, 984]));
        assert_eq!(drs.desired_foveation(), XrFoveationLevel::High);
        drs.set_scene_share(1.0);
        assert_eq!(drs.sub_extent([1075, 1126]), None);
    }

    #[test]
    fn drs_steps_down_under_sustained_load_disables_ffr_and_recovers() {
        let mut drs = DrsGovernor::new(true, VrFoveation::High, Some(72.0), true);
        assert_eq!(drs.scale(), 1.0);
        assert_eq!(drs.desired_foveation(), XrFoveationLevel::High);
        assert_eq!(drs.sub_extent([1680, 1760]), None);

        // During the 3.0 s startup/scene-cut warmup, a huge shader-compile spike is ignored!
        drs.observe(0.080, 50.0, 0);
        for _ in 0..75 {
            drs.observe(0.038, 5.0, 0);
        }
        assert_eq!(drs.scale(), 1.0, "must stay at 1.0 during 3s warmup");

        // Past the 3.0 s warmup, sustained 38 ms/frame (~26 fps) steps scale down cleanly.
        for _ in 0..35 {
            drs.observe(0.038, 5.0, 0);
        }
        assert!(drs.scale() < 1.0, "expected step-down, scale={}", drs.scale());

        // Keep running at 38 ms/frame to step below 0.95 -> FFR automatically turns Off!
        for _ in 0..45 {
            drs.observe(0.038, 5.0, 0);
        }
        assert!(drs.scale() <= 0.90, "expected <= 0.90, got {}", drs.scale());
        assert_eq!(drs.desired_foveation(), XrFoveationLevel::Off);
        let sub = drs.sub_extent([1680, 1760]).expect("sub-extent active");
        assert_eq!(sub[0] % 2, 0);
        assert_eq!(sub[1] % 2, 0);
        assert!(sub[0] < 1680 && sub[1] < 1760);

        // Now settle cleanly at locked 36 Hz (27.7 ms) with low CPU (4 ms) -> steps back to 1.0!
        for _ in 0..260 {
            drs.observe(1.0 / 36.0, 4.0, 0);
        }
        assert!((drs.scale() - 1.0).abs() < 1e-4, "expected recovery to 1.0, got {}", drs.scale());
        assert_eq!(drs.desired_foveation(), XrFoveationLevel::High);
        assert_eq!(drs.sub_extent([1680, 1760]), None);
    }
}
