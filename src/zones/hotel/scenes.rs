//! What goes on at the side: the desk bell that no porter answers, only his hats, until he has had
//! enough of it; the tea party on the wall, whose tea weighs nothing before there is some colour in
//! it; and the bath on the ceiling with the ducks in it.

use relic::prelude::*;

use super::cast::TEA;
use super::fall::smooth;
use super::plan::{BATH, BELL};
use super::state::{DUCKS, SPOT_SUGAR, TOY_BELL, TOY_CORD};
use crate::interact::film::{Acts, Drive, Facts, Year};
use crate::interact::spec::Pose3;

/// How many hats the porter has.
pub const HATS: usize = 6;
/// How high a hat jumps, in metres, and for how long it is up.
const UP: f32 = 2.6;
/// How long he stays once he comes himself.
const STAYS: f32 = 6.5;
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
    /// Seconds the porter has been there, if he is, and how far up he is.
    porter: Option<f32>,
    pub rises: f32,
    /// Seconds of the tea party, and since there has been colour in the sugar.
    pub tea: f32,
    pub sweet: Option<f32>,
    /// By duck: seconds since it was let out of the bath.
    out: [Option<f32>; DUCKS.len()],
    /// Seconds since the plug was pulled.
    pub plug: Option<f32>,
}

/// Where duck `index` sits in the bath, upside down.
pub fn in_bath(index: usize) -> Pose3 {
    let x = (index as f32 - 1.0) * 0.36;
    Pose3::new(
        BATH + Vec3::new(x, -0.56, 0.05 * (index as f32 - 1.0)),
        Quat::from_rotation_x(std::f32::consts::PI) * Quat::from_rotation_y(0.7 * index as f32),
    )
}

/// Where whatever else falls up into the bath floats: a duck in its own place, and the rest
/// between them.
pub fn berth(index: usize, slot: usize) -> Pose3 {
    if let Some(duck) = DUCKS.iter().position(|duck| *duck == index) {
        return in_bath(duck);
    }
    let own = in_bath(slot);
    let aside = Vec3::new(0.18, 0.0, if slot == 1 { -0.14 } else { 0.14 });
    Pose3::new(own.position + aside, own.rotation)
}

impl Scenes {
    /// Whether the porter has come himself.
    pub fn porter(&self) -> bool {
        self.rises > 0.01
    }

    /// Whether he lifts his hat just now.
    pub fn salutes(&self) -> bool {
        self.porter.is_some_and(|t| (1.1..1.3).contains(&t))
    }

    /// Moves on by `dt` seconds; the ducks in `gone` are somewhere else just now.
    pub fn step(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts, gone: [bool; 3]) {
        let film = facts.year == Year::Film;
        self.since += dt;
        if facts.used == Some(TOY_BELL) && self.porter.is_none() {
            self.rings += 1;
            self.since = 0.0;
            acts.cue("hotel-desk-bell", BELL, 1.0);
            if self.rings as usize > HATS {
                // All right, all right.
                self.porter = Some(0.0);
                acts.cue("hotel-porter", BELL - Vec3::Z * 0.5, 0.9);
            }
        }
        if let Some(t) = self.porter.filter(|_| film) {
            self.porter = Some(t + dt);
            if t > STAYS + 1.0 {
                (self.porter, self.rings) = (None, 0);
            }
        }
        let up = self.porter.is_some_and(|t| (0.35..STAYS).contains(&t));
        let to = f32::from(u8::from(up));
        self.rises += (to - self.rises) * (1.0 - (-5.0 * dt).exp());
        for index in 0..HATS {
            // One more with every ring, each for a little longer.
            let turn = index as u32 + 1;
            let late = self.since - 0.14 * index as f32;
            let up = self.rings >= turn && late > 0.0 && late < UP && self.porter.is_none();
            let to = f32::from(u8::from(up));
            let speed = &mut self.speeds[index];
            *speed += ((to - self.hats[index]) * 190.0 - *speed * 11.0) * dt;
            self.hats[index] = (self.hats[index] + *speed * dt).max(0.0);
        }
        if film {
            let was = self.tea;
            let half = ROUND * 0.5;
            self.tea = (self.tea + dt).rem_euclid(ROUND);
            if self.sweet.is_some() && was % half < 2.0 && self.tea % half >= 2.0 {
                acts.cue("hotel-tea", TEA, 0.6);
            }
            if facts.given.get(SPOT_SUGAR).copied().unwrap_or_default() {
                if self.sweet.is_none() {
                    // They were just about to pour.
                    self.tea = 0.6;
                    acts.cue("hotel-sugar", TEA, 0.8);
                }
                self.sweet = Some(self.sweet.unwrap_or(0.0) + dt);
            } else {
                self.sweet = None;
            }
        }
        self.soak(dt, facts, acts, gone);
    }

    fn soak(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts, gone: [bool; 3]) {
        if facts.year != Year::Film {
            if facts.used == Some(TOY_CORD) {
                acts.toast = Some("It has been dry for ninety years");
            }
            return;
        }
        self.plug = self.plug.map(|t| t + dt);
        if facts.used == Some(TOY_CORD) && self.plug.is_none_or(|t| t > 1.5) {
            self.plug = Some(0.0);
            acts.cue("hotel-bath-plug", BATH, 0.9);
            // Whoever comes with a bucket wants water.
            let full = (0..facts.items.len()).any(|index| facts.holds(index));
            if full {
                acts.toast = Some("No water in there. Only ducks");
            }
            for (n, out) in self.out.iter_mut().enumerate() {
                if out.is_none() || gone[n] {
                    // One after the other.
                    *out = Some(-0.5 - 0.9 * n as f32);
                }
            }
        }
        for (n, duck) in DUCKS.into_iter().enumerate() {
            let held = facts.holds(duck);
            if gone[n] || held {
                continue;
            }
            let Some(t) = &mut self.out[n] else {
                let mut pose = in_bath(n);
                pose.position.y += 0.012 * (self.tea * 1.3 + n as f32 * 1.7).sin();
                acts.drives.push((duck, Drive::To(pose)));
                continue;
            };
            let was = *t;
            *t += dt;
            // They let go, turn over and hang in the air at hand height.
            let long = 3.6;
            if *t < 0.0 {
                acts.drives.push((duck, Drive::To(in_bath(n))));
            } else if *t < long {
                let k = smooth(*t / long);
                let from = in_bath(n);
                let x = from.position.x + 0.2 * (n as f32 - 1.0);
                let to = Vec3::new(x, 1.25, BATH.z);
                let level = Quat::from_rotation_y(0.7 * n as f32);
                let pose = Pose3::new(from.position.lerp(to, k), from.rotation.slerp(level, k));
                acts.drives.push((duck, Drive::To(pose)));
            } else if was < long {
                acts.drives.push((duck, Drive::Free(Vec3::ZERO)));
            }
        }
    }
}
