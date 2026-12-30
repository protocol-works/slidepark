//! The way to the last door, which is as a rubber band is: whoever walks towards it goes at the pace they walk at, and
//! all of the tunnel comes past them, but the door comes hardly any nearer. Only in the end does it give, and
//! the last metres are gone in three steps.
//!
//! How far away the door is depends on nothing but how far somebody has walked, so that nothing moves for who
//! stands still, and whoever turns back finds everything as it was.

use super::FAR;

/// How much nearer the door comes with every metre at first, and at the most: at the end it is as far as one walks.
const SLOW: f32 = 0.034;
const FAST: f32 = 2.5;
/// Metres one walks before it gives, until it is at its fastest, and until it has come to rest.
const HOLDS: f32 = 90.0;
const GIVES: f32 = 4.3;
const RESTS: f32 = 2.4;
/// From how many metres on the tunnel's own pace dies away: only in the last steps, so that all of it comes past while
/// the door does.
const RUSHES: f32 = 93.4;
/// Metres to walk until one is there.
pub(super) const LONG: f32 = HOLDS + GIVES + RESTS;

/// The area under a curve that goes gently from nothing to all between `0.0` and `1.0`, up to `u`.
fn eased(u: f32) -> f32 {
    let k = u.clamp(0.0, 1.0);
    k * k * k * (1.0 - 0.5 * k) + (u - 1.0).max(0.0)
}

/// How far away the door is once somebody has walked `walked` metres towards it.
pub(super) fn distance(walked: f32) -> f32 {
    FAR - SLOW * walked.max(0.0) - (FAST - SLOW) * GIVES * eased((walked - HOLDS) / GIVES)
        + (FAST - 1.0) * RESTS * eased((walked - HOLDS - GIVES) / RESTS)
}

/// How much of the tunnel's own pace is left after `walked` metres: it stands still when one is there.
pub(super) fn flows(walked: f32) -> f32 {
    1.0 - super::state::smooth((walked - RUSHES) / (LONG - RUSHES))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_holds_and_then_it_gives() {
        assert!((distance(0.0) - FAR).abs() < 1e-4 && (distance(-30.0) - FAR).abs() < 1e-4);
        // After seven eighths of the way four fifths of it are still ahead.
        assert!(
            distance(LONG * 0.88) > FAR * 0.8,
            "{}",
            distance(LONG * 0.88)
        );
        // One comes to stand where the door and the table are both before one's eyes.
        let there = distance(LONG);
        assert!((3.0..3.6).contains(&there), "{there}");
    }

    /// It never goes back, and never jumps: each step is only a little longer or shorter than the last one.
    #[test]
    fn it_gives_without_a_jerk() {
        let step = 0.05;
        let pace = |k: i32| (distance(k as f32 * step) - distance((k + 1) as f32 * step)) / step;
        let mut fastest: f32 = 0.0;
        for k in 0..(LONG / step) as i32 + 20 {
            assert!(pace(k) > 0.028, "{k}");
            assert!((pace(k + 1) - pace(k)).abs() < 0.06, "{k}");
            fastest = fastest.max(pace(k));
        }
        assert!((2.3..2.55).contains(&fastest), "{fastest}");
        // From then on it is as far as one walks.
        assert!((pace((LONG / step) as i32 + 2) - 1.0).abs() < 0.01);
    }
}
