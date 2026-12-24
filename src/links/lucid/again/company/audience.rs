//! The rows before the screen of the cinema: guests as large as their seats, all of them clothes with
//! nobody in them. They watch the rider's shadow, and when that lifts its arms they clap.

use relic::prelude::*;

use super::super::course::Way;
use super::super::shells::Site;
use super::super::shells::cinema::{ROWS, SEATS};
use crate::links::meshkit::hash1;
use crate::zones::guests::summer::aboard::{CAST, OUTFITS, like};
use crate::zones::guests::summer::{Casual, Holiday, Outfit};
use crate::zones::guests::{Act, Bearing};

/// How many times as large as anybody else they are.
const LARGE: f32 = 2.9;
/// How many there are.
const MANY: usize = 14;
/// How long the rider's arms stay up, and how long the applause goes on, in seconds.
pub const LIFTS: f32 = 3.2;
const CLAPS: f32 = 7.0;

/// See the head of the file.
pub struct Audience {
    crowd: Holiday,
    seats: [Casual; MANY],
    /// Where the screen is that they look at.
    screen: Vec3,
    there: bool,
    then: bool,
}

impl Audience {
    pub fn new(scene: &mut Scene, site: &Site) -> Self {
        let who = |k: usize| 1 + (k * 5 + 2) % (CAST - 1);
        let cast: Vec<Outfit> = (0..MANY).map(|k| OUTFITS[who(k)]).collect();
        let crowd = Holiday::new(scene, &cast);
        crowd.shade(scene, false);
        // What they throw on the screen is the light's, and nobody else's.
        let mut places = ROWS.iter().flat_map(|(z, y, many)| {
            (-many..=*many).map(move |k| Vec3::new(k as f32 * SEATS, *y, *z))
        });
        let seats = std::array::from_fn(|k| {
            let at = places.next().unwrap_or(Vec3::ZERO);
            let guest = like(
                Casual::new(site.at + at - Vec3::Y * 0.05, 0.0, Bearing::Seated),
                who(k),
            );
            let own = guest.manner.size();
            guest.sized(own * LARGE).holding(None).ringed(false)
        });
        Self {
            crowd,
            seats,
            screen: site.at + Vec3::new(0.0, 12.0, -19.6),
            there: false,
            then: true,
        }
    }

    /// Whether they are there for a rider at `s`.
    pub fn show(&mut self, way: &Way, s: f32) {
        let hall = way.stops.hall;
        self.there = (hall.0 - 40.0..hall.1 + 24.0).contains(&s);
    }

    /// Moves them on by `dt`. `since` is how long ago the rider lifted their arms, and `shadow` how far
    /// along the screen their shadow is.
    pub fn step(&mut self, since: f32, shadow: Vec3, dt: f32) {
        if !self.there {
            return;
        }
        let at = self.screen.with_x(shadow.x);
        for (k, guest) in self.seats.iter_mut().enumerate() {
            // The first begins, and then more and more of them.
            let late = 0.35 + 1.5 * hash1(k as u32, 981);
            let ends = CLAPS - 1.6 * hash1(k as u32, 982);
            guest.watch(Some(at));
            guest.act(if (late..ends).contains(&since) {
                if hash1(k as u32, 983) < 0.6 {
                    Act::ClapHigh
                } else {
                    Act::Clap
                }
            } else {
                Act::Rest
            });
            // As slow as anybody of that size.
            guest.step(dt * 0.6, 0.0);
        }
    }

    pub fn draw(&mut self, scene: &mut Scene) {
        if self.there || self.then {
            let (seats, there) = (&self.seats, self.there);
            (self.crowd).draw(scene, |k| seats.get(k).copied().filter(|_| there));
        }
        self.then = self.there;
    }
}
