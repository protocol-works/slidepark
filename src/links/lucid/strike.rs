//! What rings when the rider of a slide puts a hand out: a rod of glass in the star tube, a rib in the
//! whale. It glows up softly and dies away; and several in a row are answered.

use relic::glam::Vec4;
use relic::prelude::*;

use super::super::cord::Aboard;
use super::super::meshkit::smooth;
use crate::shared::Shared;

/// The uniforms of what glows, see [`STRUCK_WGSL`]: where each is and how brightly.
const FIRST: usize = 8;
const PLACES: usize = 6;
/// How many of them are what was struck; the rest is the answer.
const RINGS: usize = 3;
/// This many in a row are answered, with no more than so many seconds from one to the next.
pub const IN_A_ROW: u32 = 3;
pub const PAUSE: f32 = 3.2;

/// How much light there is at `at` from what was struck. Uniforms 8 to 13 = (where, how brightly), 14 = how
/// closely it stays there: what was struck, and the answer.
pub const STRUCK_WGSL: &str = r#"
fn struck(at: vec3<f32>) -> f32 {
    var much = 0.0;
    for (var k = 8; k < 14; k++) {
        let place = model.custom[k];
        if (place.w > 0.002) {
            let off = at - place.xyz;
            much += place.w * exp(-dot(off, off) * select(model.custom[14].x, model.custom[14].y, k >= 11));
        }
    }
    return much;
}
"#;

/// Something that was struck `age` seconds ago.
#[derive(Clone, Copy, Debug)]
struct Ring {
    at: Vec3,
    age: f32,
}

/// What was struck on this ride, and whether it has been answered.
#[derive(Debug)]
pub struct Strikes {
    aboard: Shared<Aboard>,
    heard: u32,
    row: u32,
    rings: [Option<Ring>; RINGS],
    since: f32,
    answered: Option<f32>,
    /// Seconds since the first time: what stays as the answer made it goes by this.
    first: Option<f32>,
    then: f32,
}

impl Strikes {
    pub fn new(aboard: Shared<Aboard>) -> Self {
        Self {
            aboard,
            heard: 0,
            row: 0,
            rings: [None; RINGS],
            since: 0.0,
            answered: None,
            first: None,
            then: 0.0,
        }
    }

    /// `time` is the time of the ride's scene; `nearest` is what is struck now, as number so many.
    pub fn step(&mut self, time: f32, nearest: impl Fn(u32) -> Vec3) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        let pulls = self.aboard.borrow().pulls;
        if pulls < self.heard {
            // Another ride.
            (self.heard, self.row) = (0, 0);
            (self.rings, self.answered, self.first) = ([None; RINGS], None, None);
        }
        self.since += dt;
        for ring in self.rings.iter_mut().flatten() {
            ring.age += dt;
        }
        for age in [&mut self.answered, &mut self.first].into_iter().flatten() {
            *age += dt;
        }
        if pulls > self.heard {
            self.heard = pulls;
            self.row = if self.since < PAUSE { self.row + 1 } else { 1 };
            self.since = 0.0;
            self.rings[pulls as usize % RINGS] = Some(Ring {
                at: nearest(pulls),
                age: 0.0,
            });
            if self.row >= IN_A_ROW && self.answered.is_none_or(|age| age > 6.0) {
                self.answered = Some(0.0);
                self.first = self.first.or(self.answered);
            }
        }
    }

    /// Seconds since several in a row were answered, if they were on this ride.
    pub fn answered(&self) -> Option<f32> {
        self.answered
    }

    /// The same since the first time on this ride: three more later on do not begin it again.
    pub fn first_answered(&self) -> Option<f32> {
        self.first
    }

    /// Whether nothing was struck yet on this ride.
    pub fn untouched(&self) -> bool {
        self.heard == 0
    }

    /// How brightly the `k`th of [`IN_A_ROW`] shows itself to a rider who has struck nothing yet: one
    /// after the other they light up softly, and after the last there is a pause.
    pub fn beckon(&self, time: f32, k: u32) -> f32 {
        const BEAT: f32 = 0.75;
        if !self.untouched() {
            return 0.0;
        }
        let age = (time - k as f32 * BEAT).rem_euclid(BEAT * (IN_A_ROW + 2) as f32);
        smooth(0.0, 0.4, age) * smooth(1.7, 0.5, age)
    }

    /// Everything that glows: what was struck, and `answer` as far as it has come.
    pub fn glows(&self, answer: [Vec4; PLACES - RINGS]) -> [[f32; 4]; PLACES] {
        std::array::from_fn(|k| match self.rings.get(k) {
            Some(Some(ring)) => {
                // Up in a quarter of a second, and away in three.
                let much = smooth(0.0, 0.25, ring.age) * (-ring.age * 0.9).exp();
                ring.at.extend(much).to_array()
            }
            Some(None) => [0.0; 4],
            None => answer[k - RINGS].to_array(),
        })
    }
}

/// Hands `glows` to the shader of `node`, what was struck and the answer each `close` about its place.
pub fn glow(scene: &mut Scene, node: NodeId, glows: &[[f32; 4]; PLACES], close: (f32, f32)) {
    if let Some(shader) = scene.shader_mut(node) {
        shader.uniforms[FIRST..FIRST + PLACES].copy_from_slice(glows);
        shader.uniforms[FIRST + PLACES][..2].copy_from_slice(&[close.0, close.1]);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pull(strikes: &mut Strikes, time: f32) {
        strikes.aboard.borrow_mut().pulls += 1;
        strikes.step(time, |_| Vec3::X);
    }

    #[test]
    fn three_in_a_row_are_answered_and_the_next_ride_starts_anew() {
        let mut strikes = Strikes::new(Shared::default());
        let mut time = 0.0;
        let wait = |strikes: &mut Strikes, time: &mut f32, seconds: f32| {
            for _ in 0..(seconds * 60.0) as u32 {
                *time += 1.0 / 60.0;
                strikes.step(*time, |_| Vec3::X);
            }
        };
        for _ in 0..2 {
            pull(&mut strikes, time);
            wait(&mut strikes, &mut time, 1.0);
        }
        assert!(strikes.answered().is_none());
        assert!(strikes.glows([Vec4::ZERO; 3]).iter().any(|g| g[3] > 0.1));
        // Too long a pause, and it takes three again.
        wait(&mut strikes, &mut time, PAUSE);
        for _ in 0..2 {
            pull(&mut strikes, time);
            wait(&mut strikes, &mut time, 1.0);
        }
        assert!(strikes.answered().is_none());
        pull(&mut strikes, time);
        assert_eq!(strikes.answered(), Some(0.0));
        // Three more are answered again, but what the first answer changed stays.
        wait(&mut strikes, &mut time, 7.0);
        for _ in 0..3 {
            pull(&mut strikes, time);
            wait(&mut strikes, &mut time, 1.0);
        }
        assert!(strikes.answered().is_some_and(|age| age < 1.5));
        assert!(strikes.first_answered().is_some_and(|age| age > 9.0));
        *strikes.aboard.borrow_mut() = Aboard::default();
        strikes.step(time, |_| Vec3::X);
        assert!(strikes.answered().is_none() && strikes.first_answered().is_none());
        assert!(strikes.glows([Vec4::ZERO; 3]).iter().all(|g| g[3] == 0.0));
    }
}
