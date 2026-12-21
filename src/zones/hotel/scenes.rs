//! What goes on at the side: the desk bell that no porter answers, only his hats; the tea party on
//! the wall; and the bath on the ceiling with the ducks in it.

use relic::prelude::*;

use super::fall::smooth;
use super::plan::{BATH, BELL};
use super::state::{DUCKS, TOY_BELL, TOY_CORD};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

/// How many hats the porter has.
pub const HATS: usize = 6;
/// How high a hat jumps, in metres, and for how long it is up.
const UP: f32 = 2.6;
/// Seconds of one round of tea.
pub const ROUND: f32 = 14.0;

/// The state of the three.
#[derive(Clone, Copy, Debug, Default)]
pub struct Scenes {
    /// How often the bell was struck, and how long ago.
    pub rings: u32,
    pub since: f32,
    /// By hat: how far out it is.
    pub hats: [f32; HATS],
    speeds: [f32; HATS],
    /// Seconds of the tea party.
    pub tea: f32,
    /// Seconds since the plug was pulled, if it was.
    pub bath: Option<f32>,
}

/// Where duck `index` sits in the bath, upside down.
pub fn in_bath(index: usize) -> Pose3 {
    let x = (index as f32 - 1.0) * 0.36;
    Pose3::new(
        BATH + Vec3::new(x, -0.56, 0.05 * (index as f32 - 1.0)),
        Quat::from_rotation_x(std::f32::consts::PI) * Quat::from_rotation_y(0.7 * index as f32),
    )
}

impl Scenes {
    /// Moves on by `dt` seconds.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        self.since += dt;
        if facts.used == Some(TOY_BELL) {
            self.rings += 1;
            self.since = 0.0;
            acts.cue("hotel-desk-bell", BELL, 1.0);
        }
        for index in 0..HATS {
            // One more with every ring, each for a little longer.
            let turn = index as u32 + 1;
            let late = self.since - 0.14 * index as f32;
            let up = self.rings >= turn && late > 0.0 && late < UP;
            let to = f32::from(u8::from(up));
            let speed = &mut self.speeds[index];
            *speed += ((to - self.hats[index]) * 190.0 - *speed * 11.0) * dt;
            self.hats[index] = (self.hats[index] + *speed * dt).max(0.0);
        }
        if film {
            let was = self.tea;
            self.tea = (self.tea + dt).rem_euclid(ROUND);
            if was < 2.0 && self.tea >= 2.0 {
                acts.cue("hotel-tea", super::cast::TEA, 0.4);
            }
        }
        self.soak(dt, facts, acts);
    }

    fn soak(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        if facts.used == Some(TOY_CORD) && film && self.bath.is_none() {
            self.bath = Some(0.0);
            acts.cue("hotel-bath-plug", BATH, 0.9);
        }
        let Some(t) = self.bath else {
            if film {
                for (n, duck) in DUCKS.into_iter().enumerate() {
                    let mut pose = in_bath(n);
                    let wave = facts
                        .items
                        .get(duck)
                        .map_or(0.0, |d| d.pose.position.x * 9.0);
                    pose.position.y += 0.012 * (self.since * 1.3 + wave).sin();
                    acts.drives.push((duck, Drive::To(pose)));
                }
            }
            return;
        };
        if !film {
            return;
        }
        let now = t + dt;
        self.bath = Some(now);
        for (n, duck) in DUCKS.into_iter().enumerate() {
            // One after the other they let go, turn over and hang in the air at hand height.
            let start = 0.5 + 0.9 * n as f32;
            let long = 3.6;
            if now < start {
                acts.drives.push((duck, Drive::To(in_bath(n))));
            } else if now < start + long {
                let k = smooth((now - start) / long);
                let from = in_bath(n);
                let to = Vec3::new(from.position.x * 1.0 + 0.2 * (n as f32 - 1.0), 1.25, BATH.z);
                let level = Quat::from_rotation_y(0.7 * n as f32);
                let pose = Pose3::new(from.position.lerp(to, k), from.rotation.slerp(level, k));
                acts.drives.push((duck, Drive::To(pose)));
            } else if t < start + long {
                acts.drives.push((duck, Drive::Free(Vec3::ZERO)));
            }
        }
    }
}
