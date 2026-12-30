//! The bell cord: the rope along the ceiling, and what a pull sends down the car.
//!
//! Each pull lets a ring of colour go from where the passenger sits, both ways along the car. It
//! needs a second and a half to pass a place, comes on softly and goes the same way. A pull while the
//! last ring has hardly set out waits its turn, so that there is never a flicker of them.

use relic::prelude::*;

use super::train::LENGTH;
use crate::links::meshkit::{Batch, smooth};
use crate::links::tram::car::BULKHEAD;

/// Metres a second.
const PACE: f32 = 2.7;
/// Seconds between two rings, at least.
const APART: f32 = 2.4;
/// How far a ring gets before it has faded.
const FAR: f32 = 30.0;
/// The colours of one ring after the other, on [`wheel`].
const HUES: [f32; 3] = [0.333, 0.667, 0.0];
/// Seconds it takes to come up.
const COMES: f32 = 0.9;

/// The rings on their way.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub(super) struct Rings {
    /// When each of the last three set out, in seconds of the ride, and which of [`HUES`] it has.
    out: [Option<(f32, usize)>; 3],
    /// How many pulls have been seen, and how many still wait.
    seen: u32,
    waiting: u32,
    now: f32,
}

impl Rings {
    /// It is `ride` seconds into the ride and the cord has been pulled `pulls` times.
    pub(super) fn step(&mut self, ride: f32, pulls: u32) {
        if pulls < self.seen || ride + 1.0 < self.now {
            // Another ride.
            *self = Self::default();
        }
        self.now = ride;
        // More than two in hand are forgotten: nobody wants to be answered half a minute later.
        self.waiting = (self.waiting + (pulls - self.seen)).min(2);
        self.seen = pulls;
        let last = (self.out.iter().flatten()).fold(f32::MIN, |last, (at, _)| last.max(*at));
        if self.waiting > 0 && ride - last >= APART {
            self.waiting -= 1;
            self.out.rotate_right(1);
            self.out[0] = Some((ride, (self.seen - self.waiting) as usize % HUES.len()));
        }
    }

    /// How far a ring that set out at `at` is, metres to either side.
    fn far(&self, at: f32) -> f32 {
        (self.now - at) * PACE
    }

    /// Each of them for the shaders: its light, and how many metres ahead and behind it is.
    pub(super) fn uniforms(&self) -> [[f32; 4]; 3] {
        self.out.map(|ring| match ring {
            Some((at, which)) => {
                let (far, much) = self.goes(at);
                (wheel(HUES[which]) * much).extend(far).to_array()
            }
            None => [0.0; 4],
        })
    }

    /// How far a ring that set out at `at` is, and how much there is of it.
    fn goes(&self, at: f32) -> (f32, f32) {
        let far = self.far(at);
        let much = smooth(0.0, COMES, self.now - at) * (1.0 - smooth(FAR * 0.6, FAR, far));
        (far, much)
    }

    /// The same for the ring of colour `which` that is on its way, if there is one.
    pub(super) fn hoop(&self, which: usize) -> (f32, f32) {
        (self.out.iter().flatten())
            .find(|(_, own)| *own == which)
            .map_or((0.0, 0.0), |(at, _)| self.goes(*at))
    }

    /// Seconds since the ring that came last to a place `ahead` metres before the passenger (or behind)
    /// got there, if one has.
    pub(super) fn passed(&self, ahead: f32) -> Option<f32> {
        (self.out.iter().flatten())
            .filter(|(at, _)| self.far(*at) < FAR + 12.0)
            .map(|(at, _)| self.now - at - ahead.abs() / PACE)
            .filter(|since| *since >= -0.35)
            .fold(None, |least: Option<f32>, since| {
                Some(least.map_or(since, |least| least.min(since)))
            })
    }

    /// Seconds since the cord was last seen to be pulled.
    fn pulled(&self) -> Option<f32> {
        let (at, _) = self.out[0]?;
        Some(self.now - at)
    }
}

/// The rope.
pub(super) struct Rope {
    pull: NodeId,
    light: usize,
}

/// The rope along the car, and the eyes it runs through.
pub(super) fn strung() -> [Batch; 2] {
    let (x, y) = RUNS;
    let mut rope = Batch::new();
    let mut eyes = Batch::new();
    let hooks = 6;
    for k in 0..hooks {
        let z = |k: u32| BULKHEAD - LENGTH * k as f32 / hooks as f32;
        // It hangs a little between two eyes.
        const PIECES: u32 = 6;
        for piece in 0..PIECES {
            let at = |piece: u32| {
                let t = piece as f32 / PIECES as f32;
                let sag = 0.035 * 4.0 * t * (1.0 - t);
                Vec3::new(x, y - sag, z(k) + (z(k + 1) - z(k)) * t)
            };
            rope.rod(at(piece), at(piece + 1), 0.007, 6);
        }
        let eye = Vec3::new(x, y, z(k));
        eyes.rod(eye, eye + Vec3::Y * 0.26, 0.004, 6);
        // Flanged ceiling rosette and turned eyelet collar.
        eyes.cone(
            eye + Vec3::Y * 0.235,
            eye + Vec3::Y * 0.26,
            0.009,
            0.022,
            10,
        );
        eyes.cone(
            eye - Vec3::Z * 0.012,
            eye + Vec3::Z * 0.012,
            0.015,
            0.015,
            10,
        );
    }
    [rope, eyes]
}

/// Where the rope runs, and where its pull hangs, in the car's coordinates.
const RUNS: (f32, f32) = (0.24, 2.80);
const PULL: Vec3 = Vec3::new(0.24, 2.80, -1.05);

impl Rope {
    /// Strings it along the car whose body is `body`, from `cloth` with `brass` eyes.
    pub(super) fn new(
        scene: &mut Scene,
        body: NodeId,
        cloth: StandardMaterial,
        brass: StandardMaterial,
    ) -> Self {
        let [rope, eyes] = strung();
        let mut hang = Batch::new();
        hang.rod(Vec3::ZERO, Vec3::NEG_Y * 0.36, 0.007, 6);
        // A plaited grip with a tassel.
        hang.cone(Vec3::NEG_Y * 0.36, Vec3::NEG_Y * 0.38, 0.008, 0.019, 10);
        hang.cone(Vec3::NEG_Y * 0.38, Vec3::NEG_Y * 0.47, 0.019, 0.017, 10);
        hang.cone(Vec3::NEG_Y * 0.47, Vec3::NEG_Y * 0.485, 0.017, 0.010, 10);
        hang.cone(Vec3::NEG_Y * 0.485, Vec3::NEG_Y * 0.56, 0.010, 0.020, 10);
        let pull = scene.add_group_to(body, "bell-pull", Transform::from_translation(PULL));
        let mut ferrule = Batch::new();
        ferrule.cone(Vec3::NEG_Y * 0.34, Vec3::NEG_Y * 0.37, 0.010, 0.017, 10);
        ferrule.cone(Vec3::NEG_Y * 0.465, Vec3::NEG_Y * 0.492, 0.018, 0.014, 10);
        let mut hangs = |parent: NodeId, batch: Batch, look: StandardMaterial, name: &str| {
            for mesh in batch.finish() {
                let mesh = Mesh::new(Geometry::custom(mesh), look)
                    .with_name(name)
                    .with_cast_shadow(false);
                scene.add_mesh_to(parent, mesh);
            }
        };
        hangs(body, rope, cloth, "bell-cord");
        hangs(body, eyes, brass, "bell-cord-eyes");
        hangs(pull, hang, cloth, "bell-pull");
        hangs(pull, ferrule, brass, "bell-pull-ferrule");
        let light = scene.add_point_light(PointLight::new(Vec3::ZERO, 0xffffff, 0.0, 3.4));
        Self { pull, light }
    }

    /// Moves the pull, and the light that goes along with the first ring. `body` is where the car is.
    pub(super) fn draw(&self, scene: &mut Scene, body: Mat4, rings: &Rings, time: f32) {
        let since = rings.pulled().unwrap_or(99.0);
        // Down with the hand, and back with a swing.
        let down = smooth(0.0, 0.16, since) * (1.0 - smooth(0.24, 0.8, since));
        let swing = 0.03 * (time * 1.9).sin() + 0.16 * (since * 4.2).sin() * (-since * 0.9).exp();
        if let Some(pull) = scene.transform_mut(self.pull) {
            pull.position = PULL - Vec3::Y * (0.10 * down);
            pull.rotation = Quat::from_rotation_z(swing);
        }
        let [r, g, b, far] = rings.uniforms()[0];
        if let Some(light) = scene.point_lights_mut().get_mut(self.light) {
            light.position = body.transform_point3(Vec3::new(0.0, 1.9, -far));
            light.color = [r, g, b];
            light.intensity = 1.5 * (1.0 - smooth(9.0, 16.0, far));
        }
    }
}

/// The light of a ring: its colour on a wheel of six, linear.
pub(super) fn wheel(hue: f32) -> Vec3 {
    const COLOURS: [[f32; 3]; 6] = [
        [0.62, 0.16, 0.85],
        [1.0, 0.13, 0.26],
        [1.0, 0.46, 0.10],
        [1.0, 0.82, 0.52],
        [0.12, 0.92, 0.76],
        [0.20, 0.32, 1.0],
    ];
    let k = hue.rem_euclid(1.0) * 6.0;
    let at = |k: usize| Vec3::from(COLOURS[k % 6]);
    let i = k as usize;
    at(i).lerp(at(i + 1), smooth(0.12, 0.88, k.fract()))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// However fast somebody pulls, a place is never lit up faster than once in two seconds.
    #[test]
    fn a_pull_sends_one_ring_and_hasty_pulls_wait_their_turn() {
        let mut rings = Rings::default();
        rings.step(9.9, 0);
        let mut starts = Vec::new();
        for tick in 0..900 {
            let ride = 10.0 + tick as f32 / 60.0;
            let before = rings.out[0];
            rings.step(ride, 1 + (tick / 6).min(40));
            if rings.out[0] != before {
                starts.push(ride);
            }
        }
        assert!(starts.len() >= 3, "{starts:?}");
        assert!(starts.windows(2).all(|pair| pair[1] - pair[0] >= 2.0));
        // Those in hand when the pulling stops are few.
        assert!(starts.last().is_some_and(|last| *last < 20.0), "{starts:?}");
    }

    #[test]
    fn a_ring_reaches_the_guests_one_after_the_other_and_every_ride_starts_anew() {
        let mut rings = Rings::default();
        rings.step(5.0, 1);
        rings.step(6.2, 1);
        assert!(rings.passed(1.0).is_some_and(|since| since > 0.5));
        assert!(rings.passed(9.0).is_none());
        rings.step(0.0, 0);
        assert_eq!(rings, Rings::default());
    }
}
