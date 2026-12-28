//! The moon, once it can be had: the sea goes after it, and it goes through the sky.

use relic::prelude::*;

use super::*;
use crate::zones::pier::plan::RENT;

/// How fast the moon has to leave a hand to fly, and how straight for the seam.
const THROWN: f32 = 2.2;
const STRAIGHT: f32 = 0.82;
/// How straight at it, up and down as well, for somebody to have meant it.
const AIMED: f32 = 0.9;
/// How near to the canvas a moon in somebody's hands pushes it in, and how near it goes through.
const PUSHES: f32 = 0.95;
const THROUGH: f32 = 0.42;
/// How fast the seam pulls itself together again.
const CLOSES: f32 = 1.5;

/// How deep the sea of 1936 may be where the goggles are put on.
const SHALLOW: f32 = 0.6;
/// How far down the floor of today may be for the goggles to come off in the water.
const DROPS: f32 = 0.5;

impl Pier {
    /// How far the seam gapes, `0.0..=1.0`: from a push, or from something that hit it.
    pub fn gives(&self) -> f32 {
        self.gape
    }

    /// The moon in somebody's hands against the canvas, and out of them at it.
    fn push(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let moon = &facts.items[PAPER_MOON];
        let at = moon.pose.position;
        let film = facts.year == Year::Film;
        let whole = self.sky == Sky::Whole;
        // Until the sea is up there is nothing behind it that would hold a moon.
        let ready = film && whole && self.reaches(facts);
        self.held_out = (self.held_out + dt).min(60.0);
        let off = SEAM - at;
        let before = off.x.abs() < RENT.x && off.y.abs() < RENT.y + 0.2;
        let mut pressed = 0.0;
        // It is thrown when it leaves a hand with some speed.
        self.toss = match (self.toss, moon.place) {
            (_, Place::Held) => {
                let near = -off.z;
                if whole && film && before {
                    pressed = 0.8 * ease(PUSHES, THROUGH, near);
                    if ready && near < THROUGH {
                        // Pushed through as well as thrown.
                        self.tear(at, acts);
                    }
                }
                Some((at, 0.0))
            }
            (Some((was, t)), Place::Loose(_)) if t < 0.6 && whole => {
                let speed = (at - was) / dt;
                let way = off.with_y(0.0).normalize_or(Vec3::NEG_Z);
                let straight = speed.normalize_or_zero().with_y(0.0).dot(way);
                let aimed = speed.length() > THROWN
                    && speed.normalize_or_zero().dot(off.normalize_or_zero()) > AIMED;
                if film && !ready && aimed && t > 0.0 {
                    self.holds_out(acts);
                }
                if ready && t > 0.0 && speed.length() > THROWN && straight > STRAIGHT {
                    self.sky = Sky::Struck(at, 0.0);
                    acts.cue("pier-moon-flies", at, 1.0);
                } else if t > 0.0 && straight > 0.5 && off.length() < 3.2 && self.ripple < 0.05 {
                    // Too weak: the seam feels it all the same.
                    self.ripple = 0.55;
                    acts.cue("pier-canvas", SEAM, 0.6);
                }
                Some((at, t + dt))
            }
            _ => None,
        };
        if facts.struck == Some(0) && self.sky == Sky::Whole {
            if ready && matches!(moon.place, Place::Loose(_)) && off.length() < 2.5 {
                self.sky = Sky::Struck(at, 0.0);
            } else {
                // Too early, or the wrong thing: it opens, there is colour, and it closes.
                let early = facts.year == Year::Film && !ready && off.length() < 2.5;
                self.ripple = if early { 0.35 } else { 1.0 };
                acts.cue("pier-canvas", SEAM, 0.8);
                if early {
                    self.holds_out(acts);
                }
            }
        }
        self.ripple *= (-CLOSES * dt).exp();
        let flies = match self.sky {
            Sky::Struck(_, t) => ease(FLIGHT * 0.5, FLIGHT, t),
            _ => 0.0,
        };
        let to = self.ripple.max(pressed).max(flies);
        self.gape += (to - self.gape) * (1.0 - (-11.0 * dt).exp());
    }

    /// Says why the sky does not open for the moon yet, once for every throw.
    fn holds_out(&mut self, acts: &mut Acts) {
        if self.held_out > 4.0 {
            acts.toast = Some("The sky holds. The sea is still too low for it");
        }
        self.held_out = 0.0;
        self.voice.missed = Some(0.0);
    }

    /// The sky has just held against the moon.
    #[cfg(test)]
    pub fn throw_was_too_early(&mut self) {
        self.voice.missed = Some(0.0);
    }

    /// Opens the sky for the moon that is at `at`.
    fn tear(&mut self, at: Vec3, acts: &mut Acts) {
        self.sky = Sky::Torn(0.0);
        acts.step(STEP_SKY);
        acts.cue("pier-sky-tears", SEAM, 1.0);
        acts.cue("pier-surge", at, 1.0);
    }

    /// The sky from the throw on.
    fn sky(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let moon = &facts.items[PAPER_MOON];
        match self.sky {
            Sky::Whole => {}
            Sky::Struck(from, t) if t < FLIGHT => {
                let pose = Pose3::new(flight(from, t / FLIGHT), moon.pose.rotation);
                acts.drives.push((PAPER_MOON, Drive::To(pose)));
                self.sky = Sky::Struck(from, t + dt);
            }
            Sky::Struck(..) => self.tear(SEAM, acts),
            Sky::Torn(t) => self.sky = Sky::Torn(t + dt),
        }
        // Behind it the moon falls into its crate, as soon as nobody holds on to it any more.
        if self.through() {
            self.fell = match self.fell {
                Some((from, t)) => Some((from, t + dt)),
                None if moon.is_held() => None,
                None => {
                    acts.drives.push((PAPER_MOON, Drive::Away));
                    Some((moon.pose.position, 0.0))
                }
            };
        }
    }

    /// The moon, and the sea after it.
    pub(super) fn follow(&mut self, dt: f32, facts: &Facts<'_>, acts: &mut Acts) {
        let moon = &facts.items[PAPER_MOON];
        let at = moon.pose.position;
        let grey = facts.tints.get(PAPER_MOON).is_some_and(|t| !t.colour);
        let held = moon.is_held();
        self.lay_down(dt, facts, acts);
        self.moon = at;
        self.moon_there = f32::from(u8::from(!moon.gone()));
        self.push(dt, facts, acts);
        self.sky(dt, facts, acts);

        let who = self.passenger(facts);
        let feet = facts.feet.unwrap_or(Vec3::Y * 20.0);
        let afloat = who == Passenger::Aboard || (facts.year == Year::Film && self.on_board(feet));
        // Once the boat is off to the bridge the sea sees it there, however the moon is held.
        let along = who == Passenger::Aboard
            && (self.moon_aboard() || self.ferry.carries(at - Vec3::Y * 0.6, self.tide.level));
        let bound = self.ferry.for_bridge() && self.swapped && along;
        let height_of = |at: Vec3| match held && moon.tracked {
            true => crate::zones::pier::tide::in_hand(at.y, feet.y),
            false => at.y,
        };
        let pull = if self.through() || bound {
            Pull::Through
        } else if !matches!(self.sea, Sea::Real(_)) || matches!(moon.place, Place::Away) {
            Pull::None
        } else if self.moon_aboard() {
            // Neither goes after the other.
            Pull::Moon(self.tide.level + UNDER)
        } else if held && afloat {
            Pull::Afloat(feet.y, height_of(at))
        } else {
            // What has been put down is as good as in a hand.
            Pull::Moon(height(
                at.with_y(height_of(at)),
                (grey || held) && self.rests.is_none(),
            ))
        };
        let floor = (!afloat).then_some(feet.y);
        self.waits = match pull {
            // While it flies it is on its way down.
            Pull::Moon(at) if !held && (self.toss.is_none() || self.rests.is_some()) => {
                let to = (at - UNDER).clamp(REST, HIGH);
                (to - (feet.y + WASH).max(REST)).max(0.0)
            }
            _ => 0.0,
        };
        match self.sea {
            Sea::Painted => self.tide.fill(dt, DRY),
            Sea::Flood(_, t) => self.tide.fill(dt, risen(t)),
            Sea::Real(_) => self.tide.step(dt, pull, floor),
        }
        let level = self.tide.level;
        self.wet = (self.wet - DRIES * dt).max(level);
        if let Some(feet) = facts.feet {
            let past = Vec2::new(at.x - feet.x, at.z - feet.z);
            if past.length() > 0.1 {
                self.led = (Vec2::new(feet.x, feet.z), past.normalize());
            }
        }
        // Whoever has put it down up there, or in the boat, has got as far.
        if self.swapped && level > HIGH - 0.35 {
            acts.step(STEP_TIDE);
        }
        // A splash at every landing it comes up to.
        let mark = (1..4).filter(|m| level > landing(*m).y - 0.4).count();
        if mark != self.mark {
            if mark > self.mark {
                acts.cue("pier-tide", landing(mark), 0.8);
            }
            self.mark = mark;
        }
        if let Passenger::Wading(at) = who
            && facts.year != self.year
        {
            self.ferry.clear(at);
        }
        let boarded = matches!(self.ferry.duty, ferry::Duty::Boarded(_));
        self.ferry.step(dt, level, who, self.through());
        let off = boarded && matches!(self.ferry.duty, ferry::Duty::Carrying(_));
        let pulls = self.call(dt, facts, acts);
        self.ferry.strain(
            dt,
            self.time,
            self.tide.speed,
            pulls,
            who == Passenger::Aboard,
        );
        self.tell(off, facts, acts);
        self.comes_down(dt, facts, acts);
        self.reel = match self.reel {
            Reel::Lying
                if self.through()
                    && facts
                        .feet
                        .is_some_and(|f| f.z < CLOTH - 0.5 && f.y > BRIDGE_TOP) =>
            {
                acts.cue("pier-reel", REEL, 0.9);
                acts.toast = Some("The lost reel. It rolls ahead, down the slide");
                Reel::Rolling(0.0)
            }
            Reel::Rolling(t) => Reel::Rolling(t + dt),
            Reel::Lying => Reel::Lying,
        };
        let wades = matches!(who, Passenger::Wading(_)) && feet.y > FLOOR + DROPS;
        // And today, on the bottom of the tank, one would stand up to the chest in the sea of 1936. The
        // steps lead out of there.
        let drowns = facts.year == Year::Today
            && facts
                .feet
                .is_some_and(|f| f.z < EDGE && f.y < level - SHALLOW);
        acts.refuses = if afloat || wades {
            Some("There is nothing to stand on today")
        } else {
            drowns.then_some("In 1936 the sea is over your waist here. Go up the steps first")
        };
    }
}

/// Where the moon is on its way from `from` to the seam in the sky.
pub fn flight(from: Vec3, k: f32) -> Vec3 {
    let k = k.clamp(0.0, 1.0);
    let on = k * (0.55 + 0.45 * k);
    from.lerp(SEAM + Vec3::Z * 0.2, on) + Vec3::Y * (0.9 * (k * std::f32::consts::PI).sin())
}
