//! The rail a ride follows, the ride's motion and its camera.

use relic::physics::SpringValue;
use relic::prelude::*;

use crate::input::Input;

/// A path sampled at even arc-length steps.
#[derive(Clone, Debug, PartialEq)]
pub struct Rail {
    points: Vec<Vec3>,
    spacing: f32,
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
        }
    }

    /// Total length in metres.
    pub fn length(&self) -> f32 {
        self.spacing * (self.points.len().saturating_sub(1)) as f32
    }

    /// Distance between samples in metres.
    pub fn spacing(&self) -> f32 {
        self.spacing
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

    /// The frame at `s`: `(tangent, right, up)`, with `up` as close to world up as the tangent
    /// allows. Slides never run vertically, so this frame never flips.
    pub fn frame(&self, s: f32) -> (Vec3, Vec3, Vec3) {
        let tangent = self.tangent(s);
        let right = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
        (tangent, right, right.cross(tangent))
    }

    /// Sideways curvature at `s` in `1/m`: positive when the rail turns right.
    pub fn turn(&self, s: f32) -> f32 {
        let h = 1.5;
        let (_, right, _) = self.frame(s);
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

/// The most glances one ride can script.
const MAX_GAZES: usize = 8;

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
    /// How far below the rail the eye sits, in metres; negative is above (a tram passenger).
    pub eye_drop: f32,
    /// How strongly the rider swings up the wall in a bend: `1.0` is the physical angle.
    pub bank: f32,
    /// Vertical field of view at rest, radians; it widens a little with speed.
    pub fov_y: f32,
    /// Length in metres of the deep water at the end of a slide, which brakes the rider.
    pub splash: f32,
    /// Scripted glances in ride order; only the first `gaze_count` are used.
    gaze: [Gaze; MAX_GAZES],
    gaze_count: usize,
}

impl RideSpec {
    /// A waterslide in a tube of `radius`: the eye rides low, just above the water.
    pub fn slide(radius: f32) -> Self {
        Self {
            kind: RideKind::Slide,
            start_speed: 3.0,
            min_speed: 2.6,
            max_speed: 14.0,
            gravity: 0.62,
            drag: 0.085,
            eye_drop: radius - 0.56,
            bank: 0.8,
            fov_y: 1.15,
            splash: 9.0,
            gaze: [Gaze {
                at: 0.0,
                yaw: 0.0,
                pitch: 0.0,
            }; MAX_GAZES],
            gaze_count: 0,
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
            bank: 0.12,
            fov_y: 1.05,
            splash: 0.0,
            gaze: [Gaze {
                at: 0.0,
                yaw: 0.0,
                pitch: 0.0,
            }; MAX_GAZES],
            gaze_count: 0,
        }
    }

    /// Scripts the rider's glances (at most eight, in ride order).
    pub fn with_gaze(mut self, gaze: &[Gaze]) -> Self {
        self.gaze_count = gaze.len().min(MAX_GAZES);
        self.gaze[..self.gaze_count].copy_from_slice(&gaze[..self.gaze_count]);
        self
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
        }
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
        match spec.kind {
            RideKind::Slide => {
                let pull = 9.81 * spec.gravity * -tangent.y;
                // The deep water of the run-out takes the speed off again.
                let wade = if rail.length() - self.s < spec.splash {
                    0.55
                } else {
                    0.0
                };
                self.speed += (pull - (spec.drag + wade) * self.speed) * dt;
            }
            RideKind::Tram { cruise } => {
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
    }

    /// The direction from the rail to the rider: straight down on a straight, swung towards the
    /// outside wall in a bend.
    fn hang(&self, rail: &Rail) -> Vec3 {
        let (_, right, up) = rail.frame(self.s);
        let angle = self.roll.value;
        (-up * angle.cos() - right * angle.sin()).normalize_or(Vec3::NEG_Y)
    }

    /// The camera for this instant of the ride.
    pub fn camera(&self, rail: &Rail, spec: &RideSpec, aspect: f32) -> Camera {
        let hang = self.hang(rail);
        // In a tube the head points at the tube's axis; on a tram it stays nearly upright.
        let up = if spec.eye_drop >= 0.0 {
            -hang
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
        let level = if spec.eye_drop >= 0.0 { 0.35 } else { 1.0 };
        let aim = rail.position(self.s + ahead) + hang * (spec.eye_drop * level);
        let forward = (aim - eye).normalize_or(rail.tangent(self.s));
        let side = forward.cross(up).normalize_or(Vec3::X);
        let (gaze_yaw, gaze_pitch) = spec.gaze_at(self.progress(rail));
        let turned = Quat::from_axis_angle(up, self.look_yaw + gaze_yaw)
            * Quat::from_axis_angle(side, self.look_pitch + gaze_pitch);
        let fov = spec.fov_y + (self.speed / spec.max_speed.max(1.0)).clamp(0.0, 1.0) * 0.22;
        Camera::perspective(eye, eye + turned * forward, up, fov, aspect, 0.06, 900.0)
    }

    /// Position and orientation of a carriage under the rider.
    pub fn carriage_transform(&self, rail: &Rail) -> (Vec3, Quat) {
        let (tangent, _, _) = rail.frame(self.s);
        let flat = Vec3::new(tangent.x, 0.0, tangent.z).normalize_or(Vec3::NEG_Z);
        let yaw = Quat::from_rotation_arc(Vec3::NEG_Z, flat);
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
