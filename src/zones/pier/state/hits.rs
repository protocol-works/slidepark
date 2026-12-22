//! A thing of today that is thrown at the lighthouse leaves its colour there, just as if it had been held
//! up to it.

use relic::prelude::*;

use super::{BEACH_BALL, LIFEBUOY, Pier, STEP_LIGHT, STEP_WATER, Sea};
use crate::interact::film::{Acts, Drive, Facts, Leak, Year};
use crate::interact::runtime::Place;
use crate::zones::pier::plan::{FLOOR, STAIR, TOWER, WALL, ease};

/// How thick the tower is to what is thrown at it, and how high it goes.
const THICK: f32 = 1.38;
const TALL: f32 = 7.8;
/// How near counts as a hit, besides half the thing.
const NEAR: f32 = 0.09;
/// How much the way of a thing changes at once when it hits something, in metres a second, and how high
/// over the rock that has to be for it to have been thrown at the stairs.
const KNOCK: f32 = 1.2;
const STAIRS: f32 = 0.3;
/// How far from the stairs it may be by the time that is noticed, and seconds it has to have flown: what
/// leaves a hand has not hit anything.
const OFF: f32 = 0.3;
const FLOWN: f32 = 0.06;
/// How far it has to have come for the rock to count as well: what is put down there was not thrown at it.
const CAME: f32 = 1.5;
/// Seconds what fell on the painted sea bounces about there.
const BOUNCES: f32 = 2.5;
/// How low over the sea and how slow something is that lies in it.
const LIES: (f32, f32) = (0.35, 1.5);
/// How far the colour it leaves goes, as far as that of the painted lantern.
const LEFT: f32 = 3.3;

/// How a thing of today flies.
#[derive(Clone, Copy, Debug, Default)]
pub struct Flown {
    /// Where it was a moment ago, and how fast it went.
    at: Vec3,
    goes: Vec3,
    /// Seconds since it left a hand.
    since: f32,
    /// Where that was.
    left: Vec3,
}

/// Whether a thing with its middle at `at`, half as large as `half`, touches the tower; or, if it was
/// `knocked` just now, the stairs round it, or the rock if it `came` from elsewhere.
fn hits(at: Vec3, half: f32, knocked: bool, came: bool) -> bool {
    let off = at - TOWER;
    let far = Vec2::new(off.x, off.z).length();
    let tower = off.y > -0.05 && off.y < TALL && far < THICK + half + NEAR;
    let wide = STAIR.1 + half + OFF;
    let low = if came { FLOOR } else { STAIRS };
    let round = off.x.abs() < wide && off.z.abs() < wide && off.y > low && off.y < 5.4;
    tower || (round && knocked)
}

impl Pier {
    /// Lets the lighthouse have the colour of what hits it.
    pub(super) fn hits(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        self.hit = self.hit.map(|(at, t)| (at, (t + dt).min(60.0)));
        // What has just made the water still bounces about in it.
        let fresh = matches!(self.sea, Sea::Flood(_, t) if t < BOUNCES);
        for (item, half) in [(LIFEBUOY, 0.33), (BEACH_BALL, 0.2)] {
            let state = &facts.items[item];
            let at = state.pose.position;
            let flies = matches!(state.place, Place::Loose(_)) && facts.year == Year::Film;
            let was = self.flown[item];
            let goes = (at - was.at) / dt;
            // What has fallen in and lies there is not thrown any more, whatever the sea does with it.
            let lies = at.y < self.tide.level + LIES.0 && goes.length() < LIES.1;
            self.flown[item] = Flown {
                at,
                goes,
                since: if flies {
                    (was.since + dt).min(1.0)
                } else {
                    0.0
                },
                left: if flies && !lies { was.left } else { at },
            };
            // Before there is a sea it falls down onto the painted one, and that takes the colour.
            let wants = facts.is_done(STEP_WATER) && !fresh && !self.through();
            let knocked = was.since > FLOWN && goes.distance(was.goes) > KNOCK;
            let came = (at - was.left).with_y(0.0).length() > CAME;
            if !(flies && wants && facts.coloured(item) && hits(at, half, knocked, came)) {
                continue;
            }
            self.hit = Some((at, 0.0));
            if !facts.is_done(STEP_LIGHT) {
                acts.step(STEP_LIGHT);
            }
            // What is brought in 1936 has no colour: it goes and comes back in the same moment.
            acts.drives.push((item, Drive::Away));
            acts.drives.push((item, Drive::Free(goes * 0.6)));
            (self.flown[item].since, self.flown[item].left) = (0.0, at);
        }
    }

    /// The colour that was left there: it runs from where it was hit to where one would have held it.
    pub(super) fn left(&self) -> Option<Leak> {
        let (at, t) = self.hit?;
        let to = at.lerp(WALL.0, ease(0.3, 1.6, t));
        Some(Leak::new(to, LEFT * ease(0.0, 0.7, t)))
    }
}
