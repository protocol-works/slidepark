//! Turning a wheel by hand. The key takes hold of its rim, and from then on what would turn the
//! head (the mouse, a stick, a finger) moves the hand instead: going round with it turns the
//! wheel, as fast as the wheel's weight lets it. Who only keeps the key down turns it too, at a
//! steady, slow pace.
//!
//! All of it is pure state stepped with an explicit `dt`.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use crate::script::wrap_angle;

/// How a wheel follows the hand that turns it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Wheel {
    /// Radians it goes round, positive for anticlockwise as the player sees it: a fixture's from
    /// one end of its way to the other, a toy's from each state to the next.
    pub travel: f32,
    /// Teeth its pawl drops into in a whole turn, each of them heard, and the last of them holds it
    /// when it is let go; `0` if it has none and stays where it is. A toy settles in the nearest
    /// state instead, unless it runs freely ([`super::spec::Toy::runs_free`]).
    pub teeth: u8,
}

impl Wheel {
    /// A wheel that a pawl holds.
    pub const fn pawled(travel: f32, teeth: u8) -> Self {
        Self { travel, teeth }
    }

    /// How many teeth it has passed at `progress` of its way.
    pub fn tooth(&self, progress: f32) -> u32 {
        (progress.max(0.0) * self.travel.abs() / TAU * f32::from(self.teeth) + 1e-3) as u32
    }

    /// Which tooth a wheel that runs freely is at after `turns` of its travels, either way.
    pub fn notch(&self, turns: f32) -> i32 {
        (turns * self.travel.abs() / TAU * f32::from(self.teeth)).floor() as i32
    }

    /// Where a fixture at `progress` is `dt` seconds after it was let go.
    pub fn let_go(&self, progress: f32, dt: f32) -> f32 {
        // Back onto the last tooth, and there it stays.
        let teeth = self.travel.abs() / TAU * f32::from(self.teeth);
        if teeth < 1.0 {
            return progress;
        }
        let rest = (progress * teeth + 1e-3).floor() / teeth;
        (progress - dt * PAWL_DROP / teeth).max(rest.min(progress))
    }
}

/// Seconds for which a wheel that runs freely goes on when it is let go, evenly slower.
pub const RUN_ON: f32 = 0.6;
/// Teeth per second at which a wheel that was let go drops back onto its pawl.
const PAWL_DROP: f32 = 7.0;
/// How far from the middle of the rim the hand is, in radians of looking: a circle of the mouse at
/// least this big turns the wheel as fast as it goes round.
const GRIP: f32 = 0.045;
/// Seconds the wheel takes to catch up with the hand, and to come up to speed.
const LIGHT: (f32, f32) = (0.08, 0.035);
/// The same for a large one that runs freely.
const HEAVY: (f32, f32) = (0.14, 0.07);
/// How many times as fast as the key alone a hand can turn it.
const HASTE: f32 = 3.2;
/// Seconds a hand may rest before the key alone goes on.
const PATIENCE: f32 = 0.4;
/// Movement of less than this in one tick is no movement.
const STILL: f32 = 2e-4;

/// The hand on the rim.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rim {
    /// Where on the rim it is, radians anticlockwise from the right, once it has moved.
    at: Option<f32>,
    /// How far it is ahead of the wheel, radians.
    lead: f32,
    /// How fast the wheel turns, radians per second.
    speed: f32,
    /// Seconds since the hand last moved.
    idle: f32,
    /// Whether the key alone turns it.
    alone: bool,
    /// Seconds the wheel takes to catch up with the hand, and to come up to speed.
    heft: (f32, f32),
}

impl Rim {
    /// A hand that has just taken hold of something with one way to go: the key alone turns it at
    /// once, and whichever way the hand sets out is the way it opens.
    pub const fn on_wheel() -> Self {
        Self {
            at: None,
            lead: 0.0,
            speed: 0.0,
            idle: f32::INFINITY,
            alone: true,
            heft: LIGHT,
        }
    }

    /// A hand that has just taken hold of something that goes either way, at the top of its rim: to
    /// the right is clockwise. The key alone turns it only after a moment, so that a short press
    /// can mean something else.
    pub const fn on_dial() -> Self {
        Self {
            at: Some(FRAC_PI_2),
            idle: 0.0,
            ..Self::on_wheel()
        }
    }

    /// A hand that has just taken hold of a large wheel that runs freely, at the top of its rim. It
    /// turns as far as the hand goes, and the key alone does nothing but hold it.
    pub const fn on_flywheel() -> Self {
        Self {
            alone: false,
            heft: HEAVY,
            ..Self::on_dial()
        }
    }

    /// How fast the wheel turns, radians per second.
    pub const fn speed(&self) -> f32 {
        self.speed
    }

    /// Moves the hand by `drag` (right and up, in radians of looking) in `dt` seconds. The key
    /// alone turns the wheel by `pace` radians per second, whose sign is the way it opens. Returns
    /// how far the wheel turned.
    pub fn step(&mut self, dt: f32, drag: Vec2, pace: f32) -> f32 {
        if drag.length() > STILL {
            let at = (self.at).unwrap_or_else(|| drag.to_angle() - FRAC_PI_2 * pace.signum());
            let now = (Vec2::from_angle(at) * GRIP + drag).to_angle();
            self.lead = (self.lead + wrap_angle(now - at)).clamp(-PI, PI);
            self.at = Some(now);
            self.idle = 0.0;
        } else {
            self.idle += dt;
        }
        let (follow, heft) = self.heft;
        let wanted = if self.alone && self.idle > PATIENCE {
            self.lead = 0.0;
            self.at = self.at.map(|at| wrap_angle(at + pace * dt));
            pace
        } else {
            let most = pace.abs() * HASTE;
            (self.lead / follow).clamp(-most, most)
        };
        if self.at.is_none() {
            self.speed = wanted;
        } else {
            self.speed += (wanted - self.speed) * (1.0 - (-dt / heft).exp());
        }
        let turned = self.speed * dt;
        if !self.alone || self.idle <= PATIENCE {
            self.lead -= turned;
        }
        turned
    }

    /// The wheel has come up against a stop.
    pub fn stopped(&mut self) {
        self.lead = 0.0;
        self.speed = 0.0;
    }

    /// Where on the rim the hand is, radians anticlockwise from the right; at the top until it has
    /// moved.
    pub fn at(&self) -> f32 {
        self.at.unwrap_or(FRAC_PI_2)
    }
}

/// Where a dial is drawn that has been turned by `turns` states: it drops into each of them.
pub fn detent(turns: f32) -> f32 {
    turns - 0.11 * (TAU * turns).sin()
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 120.0;

    /// How far a wheel turns whose hand goes round `turns` times, anticlockwise if positive, in
    /// circles of `radius` for `seconds`.
    fn circled(turns: f32, radius: f32, seconds: f32, pace: f32) -> f32 {
        let mut rim = Rim::on_wheel();
        let round = TAU * turns / seconds;
        let ticks = (seconds / DT) as usize;
        (0..ticks)
            .map(|k| {
                let way = Vec2::from_angle(round * k as f32 * DT + 0.7);
                rim.step(DT, way * (radius * round.abs() * DT), pace)
            })
            .sum()
    }

    #[test]
    fn the_wheel_goes_round_with_the_hand_whatever_the_size_of_the_circle() {
        for radius in [0.06, 0.12, 0.3] {
            for way in [1.0, -1.0] {
                let turned = circled(3.0 * way, radius, 4.0, 2.4 * way);
                // A hand that sets out in a wide circle is up to a quarter of a turn ahead, once.
                let off = turned - 3.0 * way * TAU;
                assert!(off.abs() < FRAC_PI_2, "{radius} {way}: {turned}");
            }
        }
    }

    #[test]
    fn going_round_the_other_way_turns_it_back() {
        assert!(circled(-2.0, 0.12, 3.0, 2.4) < -TAU);
    }

    #[test]
    fn the_key_alone_turns_it_steadily_and_a_moving_hand_faster() {
        let mut rim = Rim::on_wheel();
        let alone: f32 = (0..240).map(|_| rim.step(DT, Vec2::ZERO, 2.0)).sum();
        assert!((alone - 4.0).abs() < 1e-3);
        let hasty = circled(8.0, 0.12, 2.0, 2.0);
        assert!(hasty > alone * 2.0 && hasty <= 2.0 * 2.0 * HASTE, "{hasty}");
        // A short press is not yet a turn.
        let mut rim = Rim::on_dial();
        let press: f32 = (0..20).map(|_| rim.step(DT, Vec2::ZERO, 2.0)).sum();
        assert_eq!(press, 0.0);
    }

    #[test]
    fn a_dial_goes_to_the_side_the_hand_is_pushed_to() {
        for pace in [2.4, -2.4] {
            for side in [1.0, -1.0] {
                let mut rim = Rim::on_dial();
                let push = Vec2::new(side * 0.004, 0.0);
                let turned: f32 = (0..30).map(|_| rim.step(DT, push, pace)).sum();
                assert!(turned * side < -0.3, "{pace} {side}: {turned}");
            }
        }
    }

    #[test]
    fn a_flywheel_goes_exactly_as_far_as_the_hand_and_no_further() {
        let mut rim = Rim::on_flywheel();
        let still: f32 = (0..240).map(|_| rim.step(DT, Vec2::ZERO, 3.0)).sum();
        assert_eq!(still, 0.0, "the key alone only holds it");
        // Three quarters of a turn clockwise from the top, and then the hand rests.
        let round = -0.75 * TAU;
        let mut turned = 0.0;
        for k in 0..360 {
            let way = Vec2::from_angle(round * k as f32 / 120.0);
            let drag = if k < 120 {
                way * (GRIP * -round * DT)
            } else {
                Vec2::ZERO
            };
            turned += rim.step(DT, drag, 3.0);
        }
        assert!((turned - round).abs() < 0.15, "{turned}");
        assert!(rim.speed().abs() < 1e-3);
    }

    #[test]
    fn a_pawl_holds_it_at_the_last_tooth_and_without_one_it_stays() {
        let pawled = Wheel::pawled(3.0 * TAU, 8);
        let mut at = 0.52;
        for _ in 0..600 {
            at = pawled.let_go(at, DT);
        }
        assert!((at - 0.5).abs() < 1e-4, "12 of 24 teeth: {at}");
        assert_eq!(pawled.tooth(at), 12);
        assert_eq!(Wheel::pawled(TAU, 0).let_go(0.52, 1.0), 0.52);
    }

    #[test]
    fn a_dial_rests_in_every_state_and_never_goes_back_on_the_way() {
        for k in 0..5 {
            assert!((detent(k as f32) - k as f32).abs() < 1e-5);
        }
        let mut last = -1.0;
        for k in 0..400 {
            let at = detent(k as f32 * 0.01);
            assert!(at > last);
            last = at;
        }
    }
}
