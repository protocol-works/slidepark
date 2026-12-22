//! Pure sound math: distance attenuation, panning, bed crossfades, footstep cadence and a
//! small deterministic variation source. No clocks, no randomness, no audio library.

use relic::prelude::Vec3;

use super::cue::Listener;

/// Distance within which a source plays at full level, metres.
pub const NEAR: f32 = 1.5;
/// Distance beyond which a source is silent, metres.
pub const FAR: f32 = 30.0;

/// Gain of a source `distance` metres away: full inside [`NEAR`], falling off inversely with
/// distance, and eased to silence at [`FAR`] so nothing pops in or out.
pub fn attenuation(distance: f32) -> f32 {
    if !distance.is_finite() {
        return 0.0;
    }
    let d = distance.max(0.0);
    if d >= FAR {
        return 0.0;
    }
    let inverse = NEAR / d.max(NEAR);
    // Fade the last third of the range out smoothly.
    let edge = ((FAR - d) / (FAR / 3.0)).clamp(0.0, 1.0);
    inverse * edge * edge * (3.0 - 2.0 * edge)
}

/// Stereo placement of a source at `at` for `listener`: `pan` in `-1.0..=1.0` (left to
/// right, kept off the hard edges) and a gain that drops a little for sources behind.
pub fn placement(listener: &Listener, at: Vec3) -> (f32, f32) {
    let to = at - listener.eye;
    let distance = to.length();
    let gain = attenuation(distance);
    if distance < 1e-3 {
        return (0.0, gain);
    }
    let dir = to / distance;
    let forward = Vec3::new(listener.forward.x, 0.0, listener.forward.z).normalize_or(Vec3::NEG_Z);
    let right = forward.cross(Vec3::Y);
    let side = dir.dot(right);
    let front = dir.dot(forward);
    // Close sources spread over both ears; behind is about 3 dB quieter.
    let spread = (distance / (NEAR * 2.0)).clamp(0.0, 1.0);
    let pan = (side * 0.8 * spread).clamp(-0.8, 0.8);
    let behind = 1.0 - 0.3 * (-front).max(0.0);
    (pan, gain * behind)
}

/// [`placement`] of something that carries `size` times as far as a thing in the hand: a slammed
/// shutter, a sea.
pub fn placed(listener: &Listener, at: Vec3, size: f32) -> (f32, f32) {
    placement(listener, listener.eye + (at - listener.eye) / size.max(1.0))
}

/// Moves crossfade weights towards `target` (an index into `weights`, or `None` for all
/// silent) by `dt / seconds` per call: linear in amplitude, so a fade between two beds
/// takes exactly `seconds` and never jumps.
pub fn crossfade(weights: &mut [f32], target: Option<usize>, dt: f32, seconds: f32) {
    let step = if seconds > 0.0 { dt / seconds } else { 1.0 };
    for (i, w) in weights.iter_mut().enumerate() {
        let goal = if Some(i) == target { 1.0 } else { 0.0 };
        *w = if *w < goal {
            (*w + step).min(goal)
        } else {
            (*w - step).max(goal)
        };
    }
}

/// Equal-power gain of a linear crossfade weight, so the sum of two crossing beds keeps a
/// steady loudness.
pub fn equal_power(weight: f32) -> f32 {
    (weight.clamp(0.0, 1.0) * std::f32::consts::FRAC_PI_2).sin()
}

/// Footsteps per second at walking speed `speed` (metres per second).
pub fn cadence(speed: f32) -> f32 {
    1.55 + 0.26 * speed.max(0.0)
}

/// Below this horizontal speed the player is standing still.
pub const STILL: f32 = 0.6;

/// Counts strides along the ground and says when a foot comes down.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Stride {
    /// Phase within the current step, `0.0..1.0`.
    phase: f32,
    /// Whether the player was moving last tick.
    moving: bool,
}

impl Stride {
    /// Advances by `dt` at horizontal `speed`; returns `true` when a footstep falls. The first
    /// step after starting comes a quarter step in, and stopping leaves no half step pending.
    pub fn advance(&mut self, dt: f32, speed: f32, grounded: bool) -> bool {
        if !grounded || speed < STILL || dt.is_nan() || dt <= 0.0 {
            if speed < STILL {
                self.moving = false;
                self.phase = 0.0;
            }
            return false;
        }
        if !self.moving {
            self.moving = true;
            self.phase = 0.75;
        }
        self.phase += dt * cadence(speed);
        if self.phase >= 1.0 {
            self.phase = self.phase.fract();
            return true;
        }
        false
    }
}

/// A deterministic sequence of numbers for variation: the variant to play and a slight pitch.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Vary {
    state: u32,
    last: u32,
}

impl Default for Vary {
    fn default() -> Self {
        Self {
            state: 0x9e37_79b9,
            last: u32::MAX,
        }
    }
}

impl Vary {
    /// The next raw number.
    fn next(&mut self) -> u32 {
        // xorshift32
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.state = x;
        x
    }

    /// A variant index in `0..count` that differs from the previous one when `count > 1`.
    pub fn variant(&mut self, count: u32) -> u32 {
        if count <= 1 {
            return 0;
        }
        let mut pick = self.next() % count;
        if pick == self.last {
            pick = (pick + 1 + self.next() % (count - 1)) % count;
        }
        self.last = pick;
        pick
    }

    /// A playback rate within `1.0 ± spread`.
    pub fn rate(&mut self, spread: f32) -> f32 {
        let unit = (self.next() >> 8) as f32 / (1u32 << 24) as f32;
        1.0 + (unit * 2.0 - 1.0) * spread
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn attenuation_is_full_near_falls_with_distance_and_ends_at_far() {
        assert_eq!(attenuation(0.0), 1.0);
        assert_eq!(attenuation(NEAR), 1.0);
        let mut last = 1.0;
        for d in 2..40 {
            let g = attenuation(d as f32);
            assert!(g <= last, "rises at {d} m");
            last = g;
        }
        assert!(
            (attenuation(NEAR * 2.0) - 0.5).abs() < 0.01,
            "inverse distance"
        );
        assert_eq!(attenuation(FAR), 0.0);
        assert_eq!(attenuation(f32::NAN), 0.0);
        // No step at the start of the fade.
        let fade_start = FAR * 2.0 / 3.0;
        assert!((attenuation(fade_start - 0.01) - attenuation(fade_start + 0.01)).abs() < 0.01);
    }

    #[test]
    fn sources_pan_to_their_side_and_behind_is_quieter() {
        let listener = Listener {
            eye: Vec3::ZERO,
            forward: Vec3::NEG_Z,
        };
        let (right, _) = placement(&listener, Vec3::new(5.0, 0.0, 0.0));
        let (left, _) = placement(&listener, Vec3::new(-5.0, 0.0, 0.0));
        let (ahead, g_front) = placement(&listener, Vec3::new(0.0, 0.0, -5.0));
        let (_, g_back) = placement(&listener, Vec3::new(0.0, 0.0, 5.0));
        assert!(right > 0.5 && left < -0.5, "right {right}, left {left}");
        assert!(ahead.abs() < 1e-4);
        assert!(g_back < g_front && g_back > g_front * 0.6);
        // A source in the player's hands is centred.
        let (close, _) = placement(&listener, Vec3::new(0.3, 0.0, 0.0));
        assert!(close.abs() < 0.1);
    }

    #[test]
    fn what_is_large_carries_far_and_comes_from_the_same_side() {
        let listener = Listener::default();
        let at = Vec3::new(20.0, 0.0, -20.0);
        let (pan, gain) = placed(&listener, at, 8.0);
        assert!(gain > 0.3 && pan > 0.3, "{gain} {pan}");
        assert!(placed(&listener, at, 1.0).1 < 0.05);
        assert_eq!(placed(&listener, at, 0.0), placement(&listener, at));
    }

    #[test]
    fn crossfades_are_gradual_and_complete() {
        let mut w = [1.0, 0.0, 0.0];
        crossfade(&mut w, Some(1), 0.5, 2.0);
        assert_eq!(w, [0.75, 0.25, 0.0]);
        for _ in 0..3 {
            crossfade(&mut w, Some(1), 0.5, 2.0);
        }
        assert_eq!(w, [0.0, 1.0, 0.0]);
        crossfade(&mut w, None, 10.0, 2.0);
        assert_eq!(w, [0.0, 0.0, 0.0]);
        // Equal power: halfway through, the sum of the two gains is above 1 (no dip).
        assert!(equal_power(0.5) * 2.0 > 1.4);
        assert_eq!(equal_power(1.0), 1.0);
    }

    #[test]
    fn footsteps_follow_walking_speed() {
        let count = |speed: f32, seconds: f32| {
            let mut stride = Stride::default();
            let dt = 1.0 / 120.0;
            (0..(seconds / dt) as usize)
                .filter(|_| stride.advance(dt, speed, true))
                .count()
        };
        let walk = count(2.8, 10.0);
        let sprint = count(5.2, 10.0);
        // About two steps a second walking, close to three sprinting.
        assert!((21..=24).contains(&walk), "{walk}");
        assert!((27..=31).contains(&sprint), "{sprint}");
        assert_eq!(count(0.2, 10.0), 0, "standing still");
        // In the air: no steps.
        let mut stride = Stride::default();
        assert!((0..240).all(|_| !stride.advance(1.0 / 120.0, 2.8, false)));
        // The first step comes soon after starting off.
        let mut stride = Stride::default();
        let first = (0..120).position(|_| stride.advance(1.0 / 120.0, 2.8, true));
        assert!(first.is_some_and(|i| i < 20), "{first:?}");
    }

    #[test]
    fn variation_never_repeats_a_variant_back_to_back() {
        let mut vary = Vary::default();
        let mut last = u32::MAX;
        for _ in 0..200 {
            let v = vary.variant(4);
            assert!(v < 4 && v != last);
            last = v;
            let r = vary.rate(0.05);
            assert!((0.95..=1.05).contains(&r));
        }
        assert_eq!(vary.variant(1), 0);
    }
}
