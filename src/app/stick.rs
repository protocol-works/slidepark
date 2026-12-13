//! How a game controller's sticks become walking and turning: dead zones, the response curve,
//! turn rates and the small aim assist. Pure and stepped with an explicit `dt`, so the feel is
//! the same at any frame rate and is tested directly.
//!
//! Every tuning constant is here.

/// Radius of the look stick's dead zone, as a fraction of full deflection. Below it the stick
/// reads as centred; above it the deflection is rescaled to start from zero, so there is no
/// jump at the edge. Radial, so a diagonal is not cut into a cross.
pub const LOOK_DEAD_ZONE: f32 = 0.15;
/// Deflection at which the look stick counts as fully pushed. Worn sticks rarely reach `1.0`.
pub const LOOK_OUTER_ZONE: f32 = 0.95;
/// Exponent of the look response curve: turn rate grows with deflection to this power, so
/// small movements aim finely and a full push turns quickly.
pub const LOOK_EXPONENT: f32 = 2.2;
/// Turn rate at full horizontal deflection, radians per second (210 degrees).
pub const YAW_RATE: f32 = 210.0 * std::f32::consts::PI / 180.0;
/// Pitch rate at full vertical deflection, radians per second (130 degrees). Lower than the
/// turn rate: looking up and down covers less angle and wants more control.
pub const PITCH_RATE: f32 = 130.0 * std::f32::consts::PI / 180.0;
/// Horizontal deflection beyond which the stick counts as held fully over, for turn
/// acceleration.
pub const BOOST_THRESHOLD: f32 = 0.92;
/// Seconds the stick must stay fully over before the turn speeds up: a flick does not.
pub const BOOST_DELAY: f32 = 0.2;
/// Seconds over which the extra turn rate then ramps in.
pub const BOOST_RAMP: f32 = 0.3;
/// Extra turn rate once fully ramped, radians per second (90 degrees, for 300 in all).
pub const BOOST_YAW_RATE: f32 = 90.0 * std::f32::consts::PI / 180.0;
/// Fraction of the look speed kept while the reticle is on something that can be used, so a
/// small target (a fuse clip) is easy to settle on.
pub const ASSIST_SCALE: f32 = 0.5;
/// Time constant of the slow-down coming in and going out, seconds: it eases rather than
/// snapping, which would feel like the stick sticking.
pub const ASSIST_EASE: f32 = 0.08;
/// Radius of the walk stick's dead zone.
pub const WALK_DEAD_ZONE: f32 = 0.2;
/// Deflection at which the walk stick counts as fully pushed (full walking speed).
pub const WALK_OUTER_ZONE: f32 = 0.92;
/// Walk deflection under which a sprint started by clicking the stick ends.
pub const SPRINT_RELEASE: f32 = 0.25;

/// Applies a radial dead zone to `stick` and rescales the rest so `dead` maps to `0` and
/// `outer` (and beyond) to `1`, keeping its direction.
pub fn radial(stick: [f32; 2], dead: f32, outer: f32) -> [f32; 2] {
    let length = stick[0].hypot(stick[1]);
    if !length.is_finite() || length <= dead {
        return [0.0; 2];
    }
    let scaled = ((length - dead) / (outer - dead).max(1e-3)).min(1.0);
    [stick[0] / length * scaled, stick[1] / length * scaled]
}

/// The walk stick as a movement axis pair `[strafe, forward]`, linear past its dead zone: the
/// player walks slower the less it is pushed.
pub fn walk(stick: [f32; 2]) -> [f32; 2] {
    radial(stick, WALK_DEAD_ZONE, WALK_OUTER_ZONE)
}

/// The look stick's state between ticks: how long it has been held fully over and how much
/// of the aim assist's slow-down is in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    /// Seconds the stick has been held fully over horizontally.
    held: f32,
    /// Look speed scale, easing toward `1.0` or [`ASSIST_SCALE`].
    assist: f32,
}

impl Default for Look {
    fn default() -> Self {
        Self {
            held: 0.0,
            assist: 1.0,
        }
    }
}

impl Look {
    /// Advances by `dt` seconds with the raw stick at `stick` (`+x` right, `+y` up).
    /// `on_target` is whether the reticle is on something usable. Returns the turn this tick,
    /// `[yaw, pitch]` in radians, in [`crate::input::Input`]'s sense (positive yaw turns left,
    /// positive pitch looks up).
    pub fn step(&mut self, stick: [f32; 2], on_target: bool, dt: f32) -> [f32; 2] {
        let dt = dt.max(0.0);
        let v = radial(stick, LOOK_DEAD_ZONE, LOOK_OUTER_ZONE);
        let length = v[0].hypot(v[1]);
        // The curve acts on the deflection's length, so a diagonal keeps its direction.
        let gain = if length > 0.0 {
            length.powf(LOOK_EXPONENT) / length
        } else {
            0.0
        };

        if v[0].abs() >= BOOST_THRESHOLD {
            self.held += dt;
        } else {
            self.held = 0.0;
        }
        let boost = ((self.held - BOOST_DELAY) / BOOST_RAMP).clamp(0.0, 1.0);

        let target = if on_target { ASSIST_SCALE } else { 1.0 };
        self.assist += (target - self.assist) * (1.0 - (-dt / ASSIST_EASE).exp());

        let yaw_rate = v[0] * gain * YAW_RATE + v[0].signum() * boost * BOOST_YAW_RATE;
        let pitch_rate = v[1] * gain * PITCH_RATE;
        [-yaw_rate * self.assist * dt, pitch_rate * self.assist * dt]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;

    fn close(a: f32, b: f32, tolerance: f32) -> bool {
        (a - b).abs() <= tolerance
    }

    /// Turns for `seconds` at a fixed stick and assist, returning the total `[yaw, pitch]`.
    fn turn(look: &mut Look, stick: [f32; 2], on_target: bool, seconds: f32, dt: f32) -> [f32; 2] {
        let mut total = [0.0; 2];
        for _ in 0..(seconds / dt).round() as usize {
            let [y, p] = look.step(stick, on_target, dt);
            total[0] += y;
            total[1] += p;
        }
        total
    }

    #[test]
    fn the_dead_zone_is_radial_and_rescales_from_its_edge() {
        assert_eq!(
            radial([0.1, 0.1], 0.15, 0.95),
            [0.0; 2],
            "inside on the diagonal"
        );
        assert_eq!(radial([0.14, 0.0], 0.15, 0.95), [0.0; 2]);
        let [x, y] = radial([0.16, 0.0], 0.15, 0.95);
        assert!(
            x > 0.0 && x < 0.02 && y == 0.0,
            "no jump past the edge: {x}"
        );
        let [x, y] = radial([0.0, -1.0], 0.15, 0.95);
        assert!(
            close(x, 0.0, 1e-6) && close(y, -1.0, 1e-6),
            "full past the outer zone"
        );
        let [x, y] = radial([0.5, 0.5], 0.15, 0.95);
        assert!(close(x, y, 1e-6), "a diagonal keeps its direction");
        assert_eq!(radial([f32::NAN, 0.0], 0.15, 0.95), [0.0; 2]);
    }

    #[test]
    fn the_response_curve_is_fine_near_the_centre_and_full_at_the_edge() {
        let rate = |x: f32| -Look::default().step([x, 0.0], false, DT)[0] / DT;
        let half = rate(0.55); // half-way between the dead zone and the outer zone
        let full = rate(1.0);
        assert!(
            close(full, YAW_RATE, 1e-4),
            "full deflection turns at the top rate"
        );
        assert!(
            close(half / full, 0.5_f32.powf(LOOK_EXPONENT), 1e-3),
            "half deflection turns at half to the curve's power: {}",
            half / full
        );
        assert!(
            rate(0.2) < 0.01 * YAW_RATE,
            "just past the dead zone barely turns"
        );
        assert_eq!(rate(0.1), 0.0);
    }

    #[test]
    fn turning_is_frame_rate_independent_and_the_right_way() {
        let at_120 = turn(&mut Look::default(), [0.7, 0.6], false, 1.0, 1.0 / 120.0);
        let at_30 = turn(&mut Look::default(), [0.7, 0.6], false, 1.0, 1.0 / 30.0);
        assert!(close(at_120[0], at_30[0], 1e-3) && close(at_120[1], at_30[1], 1e-3));
        assert!(at_120[0] < 0.0, "right turns right (negative yaw)");
        assert!(at_120[1] > 0.0, "up looks up");
        let up = turn(&mut Look::default(), [0.0, 1.0], false, 1.0, DT);
        assert!(close(up[1], PITCH_RATE, 1e-3) && up[1] < YAW_RATE);
    }

    #[test]
    fn a_held_full_turn_speeds_up_but_a_flick_does_not() {
        let mut look = Look::default();
        // A flick: shorter than the delay, the rate stays at the top rate.
        let flick = turn(&mut look, [1.0, 0.0], false, 0.15, DT);
        assert!(close(-flick[0], YAW_RATE * 0.15, 1e-3));
        // Held: after the delay and the ramp the rate is the top rate plus the boost.
        let mut look = Look::default();
        turn(&mut look, [1.0, 0.0], false, BOOST_DELAY + BOOST_RAMP, DT);
        let sustained = -look.step([1.0, 0.0], false, DT)[0] / DT;
        assert!(
            close(sustained, YAW_RATE + BOOST_YAW_RATE, 1e-3),
            "{sustained}"
        );
        // Easing off the edge drops the boost at once.
        let eased = -look.step([0.8, 0.0], false, DT)[0] / DT;
        assert!(eased < YAW_RATE);
    }

    #[test]
    fn the_look_slows_on_a_target_and_eases_back() {
        let mut look = Look::default();
        let free = -look.step([1.0, 0.0], false, DT)[0];
        turn(&mut look, [0.0, 0.0], true, 0.6, DT);
        let assisted = -look.step([1.0, 0.0], true, DT)[0];
        assert!(
            close(assisted / free, ASSIST_SCALE, 0.01),
            "{}",
            assisted / free
        );
        // It eases rather than snapping back.
        let first = -look.step([1.0, 0.0], false, DT)[0];
        assert!(first < free * 0.7, "the slow-down lets go gradually");
        turn(&mut look, [0.0, 0.0], false, 0.6, DT);
        let back = -look.step([0.5, 0.0], false, DT)[0];
        let fresh = -Look::default().step([0.5, 0.0], false, DT)[0];
        assert!(close(back, fresh, fresh * 0.01));
    }

    #[test]
    fn walking_is_linear_past_its_dead_zone() {
        assert_eq!(walk([0.15, -0.1]), [0.0; 2]);
        let [_, slow] = walk([0.0, 0.56]);
        assert!(close(slow, 0.5, 1e-3), "{slow}");
        assert!(close(walk([0.0, 1.0])[1], 1.0, 1e-6));
    }
}
