//! What a room does to somebody who looks at one spot for long: the view begins to swim round it.
//!
//! A room of the last lap says how far at most ([`crate::look::with_swim`]). Of that a player who
//! walks or looks about gets a little, [`MILD`]; whoever stands and rests their eyes on one spot
//! gets more and more, until it is all there. A step or a glance elsewhere and it lets go again.
//! What is looked at keeps still, and nothing turns the view itself: it can always be read, aimed at
//! and used.

use relic::prelude::*;

/// What is left of it for somebody on the move.
pub const MILD: f32 = 0.2;

/// How far the eyes may stray and still rest on the same spot, in radians.
const SPOT: f32 = 0.1;

/// How far the head may, in metres.
const STANCE: f32 = 0.25;

/// Seconds of rest before it begins, and until all of it is there.
const BEGINS: f32 = 1.5;
const WHOLE: f32 = 16.0;

/// Seconds in which all of it goes.
const LETS_GO: f32 = 2.0;

/// Where the player's eyes rest, and what has come of it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gaze {
    /// The spot: where from, and which way.
    from: Vec3,
    towards: Vec3,
    /// Seconds on it.
    rested: f32,
    /// How deep it has gone, `0.0..=1.0`.
    depth: f32,
    /// Seconds the waves have been running.
    waves: f32,
}

impl Gaze {
    /// Moves on by `dt` seconds with the eye at `eye`, looking along the unit vector `towards`.
    pub fn step(&mut self, dt: f32, eye: Vec3, towards: Vec3) {
        self.waves += dt;
        // By chords: the angle between two nearly equal vectors is mostly rounding.
        let strayed = (towards - self.towards).length() > SPOT
            || (eye - self.from).length_squared() > STANCE * STANCE;
        if strayed {
            (self.from, self.towards, self.rested) = (eye, towards, 0.0);
        } else {
            self.rested += dt;
        }
        let k = ((self.rested - BEGINS) / (WHOLE - BEGINS)).clamp(0.0, 1.0);
        let due = k * k * (3.0 - 2.0 * k);
        self.depth = due.max(self.depth - dt / LETS_GO);
    }

    /// How deep the player has looked, `0.0..=1.0`: for the patterns of a room, which come and go
    /// with the swimming.
    pub fn depth(&self) -> f32 {
        self.depth
    }

    /// `post`, with as much of the room's swimming as the player gets now.
    pub fn seen(&self, mut post: PostProcessConfig) -> PostProcessConfig {
        post.cinematic.swim *= MILD + (1.0 - MILD) * self.depth;
        post.cinematic.swim_time = self.waves;
        post
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const TICK: f32 = 1.0 / 60.0;

    fn swim(gaze: &Gaze) -> f32 {
        gaze.seen(crate::look::with_swim(crate::look::base(), 0.5))
            .cinematic
            .swim
    }

    /// Steps `gaze` for `seconds`, looking where `towards` says at each second.
    fn looks(gaze: &mut Gaze, seconds: f32, at: impl Fn(f32) -> (Vec3, Vec3)) {
        for tick in 0..(seconds / TICK) as u32 {
            let (eye, towards) = at(tick as f32 * TICK);
            gaze.step(TICK, eye, towards.normalize());
        }
    }

    #[test]
    fn it_grows_on_somebody_who_looks_at_one_spot_and_lets_go_at_a_glance() {
        let mut gaze = Gaze::default();
        // A hand on a mouse is never quite still.
        let still = |t: f32| (Vec3::Y, Vec3::new(0.02 * (t * 3.0).sin(), 0.0, -1.0));
        looks(&mut gaze, 1.0, still);
        assert_eq!(swim(&gaze), 0.5 * MILD);
        looks(&mut gaze, 6.0, still);
        let some = swim(&gaze);
        assert!(some > 0.5 * MILD + 0.02 && some < 0.4, "{some}");
        looks(&mut gaze, 12.0, still);
        assert_eq!(swim(&gaze), 0.5);
        looks(&mut gaze, 2.1, |_| (Vec3::Y, Vec3::X));
        assert!((swim(&gaze) - 0.5 * MILD).abs() < 0.01);
    }

    #[test]
    fn it_stays_mild_for_somebody_on_the_move() {
        let mut gaze = Gaze::default();
        looks(&mut gaze, 60.0, |t| (Vec3::X * t, Vec3::NEG_Z));
        assert_eq!(swim(&gaze), 0.5 * MILD, "walking with the eyes ahead");
        looks(&mut gaze, 60.0, |t| {
            (Vec3::Y, Vec3::new((t * 0.4).sin(), 0.0, (t * 0.4).cos()))
        });
        assert_eq!(swim(&gaze), 0.5 * MILD, "looking about");
    }

    #[test]
    fn it_never_jumps() {
        let mut gaze = Gaze::default();
        let mut last = 0.0;
        for tick in 0..60 * 60 {
            let t = tick as f32 * TICK;
            // Rests for seventeen seconds, then looks elsewhere.
            let turn = (t / 17.0).floor();
            gaze.step(TICK, Vec3::ZERO, Vec3::new(turn.sin(), 0.0, turn.cos()));
            assert!((gaze.depth() - last).abs() < 0.012, "at {t}");
            last = gaze.depth();
        }
    }

    #[test]
    fn a_room_that_does_not_swim_is_left_alone() {
        let mut gaze = Gaze::default();
        looks(&mut gaze, 30.0, |_| (Vec3::Y, Vec3::X));
        assert!(!gaze.seen(crate::look::base()).cinematic.active());
    }
}
