//! The rail a ride follows, the ride's motion and its camera.

use std::f32::consts::{PI, TAU};

use relic::physics::SpringValue;
use relic::prelude::*;

use crate::input::Input;

/// A path sampled at even arc-length steps.
#[derive(Clone, Debug, PartialEq)]
pub struct Rail {
    points: Vec<Vec3>,
    spacing: f32,
    /// How far the cross-section is rolled into the bend at each point, in radians (positive
    /// in a right-hand bend). Empty for a level rail.
    bank: Vec<f32>,
    /// Whether whoever rides here stays level however it climbs, and their car with them.
    upright: bool,
}

impl Rail {
    /// Samples `curve` roughly every `spacing` metres.
    pub fn from_curve(curve: &dyn Curve<Vec3>, spacing: f32) -> Self {
        let length = curve.length().max(1e-3);
        let divisions = ((length / spacing.max(0.02)).ceil() as u32).clamp(2, 20_000);
        let points = curve.spaced_points(divisions);
        Self {
            spacing: length / divisions as f32,
            points,
            bank: Vec::new(),
            upright: false,
        }
    }

    /// The same rail for a car that stays level on it, as that of a funicular does.
    #[must_use]
    pub fn upright(mut self) -> Self {
        self.upright = true;
        self
    }

    /// Banks the rail's cross-section into its bends the way a flume is built: by the angle a
    /// rider at `speed` metres per second swings out to, at most `limit` radians, eased in and
    /// out over a few metres and level at both ends.
    #[must_use]
    pub fn banked(mut self, speed: f32, limit: f32) -> Self {
        let mut bank: Vec<f32> = (0..self.points.len())
            .map(|i| {
                (speed * speed * self.turn(i as f32 * self.spacing) / 9.81)
                    .atan()
                    .clamp(-limit, limit)
            })
            .collect();
        let reach = (3.0 / self.spacing.max(0.01)) as usize;
        for _ in 0..2 {
            let before = bank.clone();
            for (i, b) in bank.iter_mut().enumerate() {
                let (lo, hi) = (i.saturating_sub(reach), (i + reach).min(before.len() - 1));
                *b = before[lo..=hi].iter().sum::<f32>() / (hi - lo + 1) as f32;
            }
        }
        // Level where the rail meets a building.
        let length = self.length();
        for (i, b) in bank.iter_mut().enumerate() {
            let s = i as f32 * self.spacing;
            *b *= ((s - 3.0) / 5.0)
                .min((length - s - 3.0) / 5.0)
                .clamp(0.0, 1.0);
        }
        self.bank = bank;
        self
    }

    /// What is left of the rail from its sample next to `s` on, and where on this one that begins.
    #[must_use]
    pub fn rest(&self, s: f32) -> (Self, f32) {
        let last = self.points.len().saturating_sub(2);
        let first = ((s / self.spacing).round().max(0.0) as usize).min(last);
        let rest = Self {
            points: self.points[first..].to_vec(),
            spacing: self.spacing,
            bank: self.bank.get(first..).unwrap_or_default().to_vec(),
            upright: self.upright,
        };
        (rest, first as f32 * self.spacing)
    }

    /// The bank angle `s` metres along the rail, in radians.
    pub fn bank(&self, s: f32) -> f32 {
        if self.bank.is_empty() {
            return 0.0;
        }
        let last = self.bank.len() - 1;
        let f = (s / self.spacing).clamp(0.0, last as f32);
        let i = (f.floor() as usize).min(last.saturating_sub(1));
        self.bank[i] + (self.bank[(i + 1).min(last)] - self.bank[i]) * (f - i as f32)
    }

    /// Whether whoever rides here stays level, see [`Self::upright`].
    pub fn is_upright(&self) -> bool {
        self.upright
    }

    /// Total length in metres.
    pub fn length(&self) -> f32 {
        self.spacing * (self.points.len().saturating_sub(1)) as f32
    }

    /// The samples, start to end.
    pub fn points(&self) -> &[Vec3] {
        &self.points
    }

    /// The point `s` metres along the rail (clamped to its ends).
    pub fn position(&self, s: f32) -> Vec3 {
        let last = self.points.len().saturating_sub(1);
        let f = (s / self.spacing).clamp(0.0, last as f32);
        let i = (f.floor() as usize).min(last.saturating_sub(1));
        let (a, b) = (self.points[i], self.points[(i + 1).min(last)]);
        a.lerp(b, f - i as f32)
    }

    /// The unit direction of travel `s` metres along the rail.
    pub fn tangent(&self, s: f32) -> Vec3 {
        let h = self.spacing;
        let s = s.clamp(h, (self.length() - h).max(h));
        (self.position(s + h) - self.position(s - h)).normalize_or(Vec3::NEG_Z)
    }

    /// The level frame at `s`: `(tangent, right, up)`, with `up` as close to world up as the
    /// tangent allows. Slides never run vertically, so this frame never flips.
    pub fn level_frame(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let tangent = self.tangent(s);
        let right = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
        (tangent, right, right.cross(tangent))
    }

    /// The frame of the rail's cross-section at `s`: the level frame rolled into the bend by
    /// the bank angle, so that the inside of the bend is the low side.
    pub fn frame(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let (tangent, right, up) = self.level_frame(s);
        let (sin, cos) = self.bank(s).sin_cos();
        (tangent, right * cos - up * sin, up * cos + right * sin)
    }

    /// Sideways curvature at `s` in `1/m`: positive when the rail turns right.
    pub fn turn(&self, s: f32) -> f32 {
        let h = 1.5;
        let (_, right, _) = self.level_frame(s);
        (self.tangent(s + h) - self.tangent(s - h)).dot(right) / (2.0 * h)
    }
}

/// What kind of vehicle the ride is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum RideKind {
    /// A body sliding under gravity: speed builds on drops and bleeds off on the flat.
    Slide,
    /// A motor-driven car that eases to a steady speed whatever the slope.
    Tram {
        /// Cruising speed in metres per second.
        cruise: f32,
    },
}

/// A scripted glance: where the rider looks at one point of the ride, relative to straight
/// ahead. Between glances the view eases from one to the next; the player's own look is added
/// on top.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gaze {
    /// Fraction of the rail's length, `0.0..=1.0`.
    pub at: f32,
    /// Radians to the left of straight ahead (negative looks right).
    pub yaw: f32,
    /// Radians above straight ahead.
    pub pitch: f32,
}

/// Height of a slider's eye above the floor of the tube, in metres: sitting up straight on
/// an inflated ring.
const SLIDER_EYE: f32 = 1.12;

/// How much of the body's lean in a bend a slider's head follows.
const HEAD_ROLL: f32 = 0.6;

/// The most glances one ride can script.
const MAX_GAZES: usize = 16;

/// How fast a slide is to be at one point of the ride; between two of them it changes softly.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pace {
    /// Fraction of the rail's length, `0.0..=1.0`.
    pub at: f32,
    /// Metres per second.
    pub speed: f32,
}

/// The most points a ride's pace can have.
const MAX_PACES: usize = 12;
/// How hard a slide with a set pace speeds up and slows down at most, in m/s²: a push nobody has
/// to hold on for.
const PUSH: f32 = 2.4;

/// How a ride moves and where its camera sits.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RideSpec {
    /// Slide or tram.
    pub kind: RideKind,
    /// Speed at the start of the rail, metres per second.
    pub start_speed: f32,
    /// The ride never goes slower than this (a slide always keeps moving).
    pub min_speed: f32,
    /// The ride never goes faster than this.
    pub max_speed: f32,
    /// Fraction of gravity that accelerates a slide along its slope.
    pub gravity: f32,
    /// Speed lost per second per metre per second (water and air drag).
    pub drag: f32,
    /// How far below the rail the eye sits, in metres; negative is above (a tram passenger,
    /// or a slider sitting up in a tube whose axis is the rail).
    pub eye_drop: f32,
    /// How far the rider's eyes turn into a bend, as a fraction of the bank angle.
    pub look_in: f32,
    /// How much the rider is shaken about: the swing of the view, in radians, at full speed.
    pub sway: f32,
    /// How strongly the rider swings up the wall in a bend: `1.0` is the physical angle.
    pub bank: f32,
    /// Vertical field of view at rest, radians; it widens a little with speed.
    pub fov_y: f32,
    /// Length in metres of the deep water at the end of a slide, which brakes the rider.
    pub splash: f32,
    /// Scripted glances in ride order; only the first `gaze_count` are used.
    gaze: [Gaze; MAX_GAZES],
    gaze_count: usize,
    /// How fast it is where, in ride order, instead of what slope and water make of it; only the
    /// first `pace_count` are used, and none leaves it to them.
    pace: [Pace; MAX_PACES],
    pace_count: usize,
    /// Whether the view keeps the horizon level however the rail falls.
    pub level: bool,
}

impl RideSpec {
    /// A waterslide in a tube of `radius`: the rider sits up, eyes just above the rim of an
    /// open flume, and swings high up the wall in a bend.
    pub fn slide(radius: f32) -> Self {
        Self {
            kind: RideKind::Slide,
            start_speed: 3.4,
            min_speed: 3.2,
            max_speed: 15.0,
            gravity: 0.62,
            drag: 0.075,
            eye_drop: radius - SLIDER_EYE,
            look_in: 0.4,
            sway: 0.035,
            bank: 1.0,
            fov_y: 1.08,
            splash: 9.0,
            gaze: [Gaze {
                at: 0.0,
                yaw: 0.0,
                pitch: 0.0,
            }; MAX_GAZES],
            gaze_count: 0,
            pace: [Pace {
                at: 0.0,
                speed: 0.0,
            }; MAX_PACES],
            pace_count: 0,
            level: false,
        }
    }

    /// A tram at `cruise` metres per second with the eye `eye_height` above the rail.
    pub fn tram(cruise: f32, eye_height: f32) -> Self {
        Self {
            kind: RideKind::Tram { cruise },
            start_speed: 0.2,
            min_speed: 0.2,
            max_speed: cruise,
            gravity: 0.0,
            drag: 0.0,
            eye_drop: -eye_height,
            look_in: 0.0,
            sway: 0.0,
            bank: 0.12,
            fov_y: 1.05,
            splash: 0.0,
            gaze: [Gaze {
                at: 0.0,
                yaw: 0.0,
                pitch: 0.0,
            }; MAX_GAZES],
            gaze_count: 0,
            pace: [Pace {
                at: 0.0,
                speed: 0.0,
            }; MAX_PACES],
            pace_count: 0,
            level: false,
        }
    }

    /// Scripts the rider's glances (at most sixteen, in ride order).
    pub fn with_gaze(mut self, gaze: &[Gaze]) -> Self {
        self.gaze_count = gaze.len().min(MAX_GAZES);
        self.gaze[..self.gaze_count].copy_from_slice(&gaze[..self.gaze_count]);
        self
    }

    /// Sets how fast a slide is where (at most twelve points, in ride order).
    pub fn with_pace(mut self, pace: &[Pace]) -> Self {
        self.pace_count = pace.len().min(MAX_PACES);
        self.pace[..self.pace_count].copy_from_slice(&pace[..self.pace_count]);
        self
    }

    /// The same ride on a rail on which what was at `at` is now at `to(at)`.
    pub fn moved(mut self, to: impl Fn(f32) -> f32) -> Self {
        for key in &mut self.pace[..self.pace_count] {
            key.at = to(key.at);
        }
        self
    }

    /// The pace set for `progress` along the ride, if there is one.
    fn pace_at(&self, progress: f32) -> Option<f32> {
        let keys = &self.pace[..self.pace_count];
        let (first, last) = (keys.first()?, keys.last()?);
        if progress <= first.at {
            return Some(first.speed);
        }
        for pair in keys.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if progress <= b.at {
                let t = ((progress - a.at) / (b.at - a.at).max(1e-4)).clamp(0.0, 1.0);
                return Some(a.speed + (b.speed - a.speed) * t * t * (3.0 - 2.0 * t));
            }
        }
        Some(last.speed)
    }

    /// The scripted `(yaw, pitch)` at `progress` along the ride.
    fn gaze_at(&self, progress: f32) -> (f32, f32) {
        let keys = &self.gaze[..self.gaze_count];
        let (Some(first), Some(last)) = (keys.first(), keys.last()) else {
            return (0.0, 0.0);
        };
        if progress <= first.at {
            return (first.yaw, first.pitch);
        }
        for pair in keys.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            if progress <= b.at {
                let t = ((progress - a.at) / (b.at - a.at).max(1e-4)).clamp(0.0, 1.0);
                let t = t * t * (3.0 - 2.0 * t);
                return (
                    a.yaw + (b.yaw - a.yaw) * t,
                    a.pitch + (b.pitch - a.pitch) * t,
                );
            }
        }
        (last.yaw, last.pitch)
    }
}

/// The state of one ride in progress.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rider {
    /// Distance travelled along the rail, metres.
    pub s: f32,
    /// Current speed, metres per second.
    pub speed: f32,
    /// Bank angle: a spring chasing the angle the bend calls for, so the view sways.
    roll: SpringValue,
    /// Where the player is looking, relative to straight ahead.
    look_yaw: f32,
    look_pitch: f32,
    /// Their own place, until they have sat down.
    own: Option<Own>,
}

/// Somebody who is in the car already when the ride takes over: they stay where they stand and look where they look, and
/// sit down much later, and slowly.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    /// Their eye from the middle of the car on its rails, for a car that heads along `-Z`.
    at: Vec3,
    /// Where they look from there, to the left of ahead and up, and their field of view.
    yaw: f32,
    pitch: f32,
    fov: f32,
    /// Seconds since the ride took over, and how far they have sat down, `0.0..=1.0`.
    since: f32,
    sat: f32,
    /// Where the middle of the car was then in the room it comes from.
    pub room: Vec3,
}

impl Own {
    /// When they begin to sit down, in seconds after the ride took over, and how long they take.
    const SITS: (f32, f32) = (9.5, 7.0);
    /// How far from ahead somebody looks who is let finish that first, in radians.
    const ASIDE: f32 = 1.5;

    /// Somebody whose eye is at `eye` in the room they come from, where the middle of the car is at `room`, and who looks
    /// along `dir`.
    pub fn new(eye: Vec3, dir: Vec3, fov: f32, room: Vec3) -> Self {
        Self {
            at: eye - room,
            yaw: (-dir.x).atan2(-dir.z),
            pitch: dir.y.clamp(-1.0, 1.0).asin(),
            fov,
            since: 0.0,
            sat: 0.0,
            room,
        }
    }

    /// Seconds since the ride took over.
    pub fn since(&self) -> f32 {
        self.since
    }

    fn step(&mut self, dt: f32, input: &Input) {
        self.since += dt;
        self.yaw = (self.yaw + input.look_yaw + PI).rem_euclid(TAU) - PI;
        self.pitch = (self.pitch + input.look_pitch).clamp(-1.4, 1.4);
        if self.since > Self::SITS.0 && (self.sat > 0.0 || self.yaw.abs() < Self::ASIDE) {
            self.sat += dt / Self::SITS.1;
        }
    }
}

impl Rider {
    /// A rider at the start of a rail.
    pub fn new(spec: &RideSpec) -> Self {
        Self {
            s: 0.0,
            speed: spec.start_speed,
            roll: SpringValue::underdamped(0.0, 26.0, 0.42),
            look_yaw: 0.0,
            look_pitch: 0.0,
            own: None,
        }
    }

    /// Somebody who is in the car when `seconds` of the ride have gone by, at a place of their `own`.
    pub fn aboard(rail: &Rail, spec: &RideSpec, seconds: f32, own: Own) -> Self {
        const TICK: f32 = 1.0 / 120.0;
        let mut rider = Self::new(spec);
        for _ in 0..(seconds / TICK).round() as u32 {
            rider.step(TICK, &Input::default(), rail, spec);
        }
        Self { own: Some(own), ..rider }
    }

    /// Their own place, for as long as they have not sat down.
    pub fn own(&self) -> Option<&Own> {
        self.own.as_ref()
    }

    /// Fraction of the rail covered, `0.0..=1.0`.
    pub fn progress(&self, rail: &Rail) -> f32 {
        (self.s / rail.length().max(1e-3)).clamp(0.0, 1.0)
    }

    /// Whether the ride has reached the end of the rail.
    pub fn finished(&self, rail: &Rail) -> bool {
        self.s >= rail.length() - 1e-3
    }

    /// Advances the ride by `dt` seconds. The player can only look around.
    pub fn step(&mut self, dt: f32, input: &Input, rail: &Rail, spec: &RideSpec) {
        if !(dt.is_finite() && dt > 0.0) {
            return;
        }
        let tangent = rail.tangent(self.s);
        match (spec.kind, spec.pace_at(self.progress(rail))) {
            (RideKind::Slide, Some(pace)) => {
                let deep = rail.length() - self.s < spec.splash;
                let pace = if deep {
                    pace.min(spec.start_speed)
                } else {
                    pace
                };
                self.speed += (pace - self.speed).clamp(-PUSH * dt, PUSH * dt);
            }
            (RideKind::Slide, None) => {
                let pull = 9.81 * spec.gravity * -tangent.y;
                // The deep water of the run-out takes the speed off again.
                let wade = if rail.length() - self.s < spec.splash {
                    0.55
                } else {
                    0.0
                };
                self.speed += (pull - (spec.drag + wade) * self.speed) * dt;
            }
            (RideKind::Tram { cruise }, _) => {
                // Ease away from the stop and into the terminus.
                let remaining = rail.length() - self.s;
                let target = cruise.min(0.4 + remaining * 0.45);
                self.speed += (target - self.speed).clamp(-2.5 * dt, 1.2 * dt);
            }
        }
        self.speed = self
            .speed
            .clamp(spec.min_speed, spec.max_speed.max(spec.min_speed));
        self.s = (self.s + self.speed * dt).min(rail.length());

        let lean = (self.speed * self.speed * rail.turn(self.s) / 9.81).atan() * spec.bank;
        self.roll.set_target(lean.clamp(-1.25, 1.25));
        self.roll.step(dt);

        // Free look, pulled gently back to straight ahead.
        self.look_yaw = (self.look_yaw + input.look_yaw).clamp(-1.3, 1.3);
        self.look_pitch = (self.look_pitch + input.look_pitch).clamp(-0.7, 0.9);
        let relax = (-0.8 * dt).exp();
        self.look_yaw *= relax;
        self.look_pitch *= relax;
        if let Some(own) = &mut self.own {
            own.step(dt, input);
            if own.sat >= 1.0 {
                self.own = None;
            }
        }
    }

    /// The direction from the rail to the rider: straight down on a straight, swung towards the
    /// outside wall in a bend.
    fn hang(&self, rail: &Rail) -> Vec3 {
        let (_, right, up) = rail.level_frame(self.s);
        let angle = self.roll.value;
        (-up * angle.cos() - right * angle.sin()).normalize_or(Vec3::NEG_Y)
    }

    /// The camera for this instant of the ride.
    pub fn camera(&self, rail: &Rail, spec: &RideSpec, aspect: f32) -> Camera {
        let hang = self.hang(rail);
        let sliding = matches!(spec.kind, RideKind::Slide);
        let pace = (self.speed / spec.max_speed.max(1.0)).clamp(0.0, 1.0);
        // The water throws a slider about a little: two slow swings that never line up.
        let shake = spec.sway * pace * ((self.s * 0.83).sin() + 0.6 * (self.s * 1.91 + 1.3).sin());
        // In a tube the head points at the tube's axis; on a tram it stays nearly upright.
        let up = if spec.level {
            Vec3::Y
        } else if sliding {
            // The body leans all the way over in a bend; the head rights itself part of the way.
            let (tangent, _, level) = rail.level_frame(self.s);
            Quat::from_axis_angle(tangent, shake) * level.lerp(-hang, HEAD_ROLL).normalize()
        } else {
            Vec3::Y.lerp(-hang, 0.5).normalize()
        };
        // `hang` points away from the rail on the rider's side; a negative drop puts the eye
        // above the rail instead.
        let eye = rail.position(self.s) + hang * spec.eye_drop;
        // Look a few metres down the rail, towards the middle of the tube.
        let ahead = (3.0 + self.speed * 0.35)
            .min(rail.length() - self.s)
            .max(0.5);
        // A slider looks down the middle of the tube; a tram passenger looks level.
        let level = if sliding { 0.0 } else { 1.0 };
        let mut aim = rail.position(self.s + ahead) + hang * (spec.eye_drop * level);
        if rail.upright {
            aim.y = eye.y;
        }
        let forward = (aim - eye).normalize_or(rail.tangent(self.s));
        let side = forward.cross(up).normalize_or(Vec3::X);
        let (gaze_yaw, gaze_pitch) = spec.gaze_at(self.progress(rail));
        // Eyes lead into the bend: the bank angle is positive in a right-hand bend, yaw to the left.
        let lead = -self.roll.value * spec.look_in;
        // A slider turns the head level with the ground however far over the body is leaning,
        // or every glance into a bend would be a glance at the floor.
        let axis = if sliding && !spec.level {
            rail.level_frame(self.s).2
        } else {
            up
        };
        let turned = Quat::from_axis_angle(axis, self.look_yaw + gaze_yaw + lead)
            * Quat::from_axis_angle(side, self.look_pitch + gaze_pitch + shake * 0.4);
        let fov = spec.fov_y + pace * 0.2;
        let seat = Camera::perspective(eye, eye + turned * forward, up, fov, aspect, 0.06, 900.0);
        let Some(own) = &self.own else { return seat };
        // From where they stand down into the seat, and from what they look at to what there is to see from there.
        let (car, heads) = self.carriage_transform(rail);
        let looks = heads * Quat::from_rotation_y(own.yaw) * Quat::from_rotation_x(own.pitch);
        let k = own.sat * own.sat * (3.0 - 2.0 * own.sat);
        let sits = Quat::from_mat3(&relic::glam::Mat3::from_cols(
            (turned * forward).cross(up).normalize_or(Vec3::X),
            (turned * forward).cross(up).normalize_or(Vec3::X).cross(turned * forward).normalize_or(Vec3::Y),
            -(turned * forward).normalize_or(Vec3::NEG_Z),
        ));
        let at = (car + heads * own.at).lerp(eye, k);
        let turn = looks.slerp(sits, k);
        let fov = own.fov + (fov - own.fov) * k;
        Camera::perspective(at, at + turn * Vec3::NEG_Z, turn * Vec3::Y, fov, aspect, 0.06, 900.0)
    }

    /// Position and orientation of a carriage under the rider.
    pub fn carriage_transform(&self, rail: &Rail) -> (Vec3, Quat) {
        let (tangent, _, _) = rail.frame(self.s);
        let flat = Vec3::new(tangent.x, 0.0, tangent.z).normalize_or(Vec3::NEG_Z);
        let yaw = Quat::from_rotation_arc(Vec3::NEG_Z, flat);
        if rail.upright {
            return (rail.position(self.s), yaw);
        }
        let pitch =
            Quat::from_axis_angle(flat.cross(Vec3::Y).normalize_or(Vec3::X), tangent.y.asin());
        (rail.position(self.s), pitch * yaw)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn drop_rail() -> Rail {
        let curve = CatmullRomCurve::new(vec![
            Vec3::new(0.0, 20.0, 0.0),
            Vec3::new(0.0, 16.0, -15.0),
            Vec3::new(10.0, 9.0, -30.0),
            Vec3::new(10.0, 8.0, -45.0),
        ]);
        Rail::from_curve(&curve, 0.25)
    }

    #[test]
    fn rail_samples_are_evenly_spaced_and_cover_the_curve() {
        let rail = drop_rail();
        assert!((rail.position(0.0) - Vec3::new(0.0, 20.0, 0.0)).length() < 1e-3);
        assert!((rail.position(rail.length()) - Vec3::new(10.0, 8.0, -45.0)).length() < 0.05);
        let step = (rail.position(10.25) - rail.position(10.0)).length();
        assert!((step - 0.25).abs() < 0.02, "step {step}");
    }

    #[test]
    fn a_banked_rail_leans_into_its_bends_and_is_level_at_its_ends() {
        let rail = drop_rail().banked(8.0, 0.7);
        assert_eq!(rail.frame(0.5), rail.level_frame(0.5));
        assert_eq!(
            rail.frame(rail.length() - 0.5),
            rail.level_frame(rail.length() - 0.5)
        );
        // The rail bends right half way down: the right-hand side is the low side there.
        let s = (0..200)
            .map(|i| i as f32 * 0.2)
            .max_by(|a, b| rail.turn(*a).total_cmp(&rail.turn(*b)))
            .expect("samples");
        assert!(rail.turn(s) > 0.0 && rail.bank(s) > 0.1);
        assert!(rail.frame(s).1.y < -0.1);
        assert!(rail.bank(s) <= 0.7);
    }

    #[test]
    fn a_slide_speeds_up_on_the_drop_and_reaches_the_end() {
        let rail = drop_rail();
        let spec = RideSpec::slide(0.85);
        let mut rider = Rider::new(&spec);
        let mut fastest = 0.0_f32;
        let mut ticks = 0;
        while !rider.finished(&rail) && ticks < 10_000 {
            rider.step(1.0 / 60.0, &Input::default(), &rail, &spec);
            fastest = fastest.max(rider.speed);
            ticks += 1;
        }
        assert!(rider.finished(&rail));
        assert!(fastest > spec.start_speed * 1.5, "fastest {fastest}");
        assert!(fastest <= spec.max_speed);
    }

    #[test]
    fn the_ride_camera_stays_inside_the_tube_and_is_reproducible() {
        let rail = drop_rail();
        let spec = RideSpec::slide(0.85);
        let run = || {
            let mut rider = Rider::new(&spec);
            let mut eyes = Vec::new();
            for _ in 0..400 {
                rider.step(1.0 / 60.0, &Input::default(), &rail, &spec);
                let eye = rider.camera(&rail, &spec, 16.0 / 9.0).eye;
                assert!((eye - rail.position(rider.s)).length() < 0.85);
                eyes.push(eye);
            }
            eyes
        };
        assert_eq!(run(), run());
    }
}
