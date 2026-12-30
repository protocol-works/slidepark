//! Whoever stands on what hangs in a take: it keeps still for them, it lets them down gently if it does
//! not, and water that falls back up takes them along.

use relic::prelude::*;

use super::super::plan::{Bay, LEDGE, LEDGE_AT, TOP, TOP_AT, ease};
use super::super::take::{self, ARM, CLOTS, POOL, RIM, SPRING, WIDE};
use super::super::{gust, tower};
use super::{Cutting, DIAMOND, FLYERS, Hold, bay_of, perch};
use crate::player::RADIUS;

/// When the last of the splash has fallen in, and how much faster time runs back until then.
const CALM: f32 = 12.0;
const HURRY: f32 = 5.0;

impl Cutting {
    /// Whether `feet` are where only what hangs there would bear them.
    pub(super) fn over_nothing(feet: Vec3) -> Option<Bay> {
        let reach = RADIUS * 0.5;
        let pool = [POOL, ARM].iter().any(|(low, high)| {
            feet.x > low.x + reach
                && feet.x < high.x - reach
                && feet.z > low.z + reach
                && feet.z < high.z - reach
        });
        if pool && feet.y > 0.05 - take::DEEP {
            return Some(Bay::Pool);
        }
        let (low, high) = LEDGE_AT;
        let deck = feet.x > low.x && feet.x < TOP_AT.0.x && feet.z > low.y && feet.z < high.y;
        (deck && feet.y > LEDGE + 0.05).then_some(Bay::Deck)
    }

    /// Whether `feet` are on the water itself and on nothing that hangs over it.
    pub(super) fn on_water(feet: Vec3) -> bool {
        Self::over_nothing(feet) == Some(Bay::Pool) && (-0.10..0.06).contains(&feet.y)
    }

    /// Whether the take of `bay` runs back for whoever is here with the diamond on: all of them for whoever stands on
    /// the ground of the picture, and what has come down goes back up without them; for whoever stands on something
    /// it is only the one that has hold of them. For good it is only for whom it takes along (see [`super::looks`]).
    pub(super) fn runs_back(&self, bay: Bay) -> bool {
        let Some(feet) = self.feet else {
            return true;
        };
        match self.hold {
            Hold::Rides(_) => bay == Bay::Pool,
            // The airbed does not stay behind over the water, but what hangs up there waits for them.
            Hold::Treads => {
                bay == Bay::Pool
                    || (bay == Bay::Deck && self.reels[bay as usize].turned() > gust::GUST)
            }
            Hold::Flies => bay == Bay::Deck,
            Hold::Boards(..) => false,
            Hold::Firm | Hold::LetDown(..) => self.held_by(feet).is_none_or(|own| own == bay),
        }
    }

    /// The take that whoever stands at `feet` is in: whoever stands on something of one is in that, wherever it
    /// hangs, and whoever is on the ground is in none of them.
    fn held_by(&self, feet: Vec3) -> Option<Bay> {
        let over = Self::over_nothing(feet).filter(|_| !Self::on_water(feet));
        let up = Bay::at(feet).filter(|_| feet.y > LEDGE - 0.3);
        (self.stood_on(feet).map(bay_of)).or(over).or(up)
    }

    /// Whether the take of `bay` has somebody now, whom it takes back with it to what takes them on.
    pub(super) fn takes_along(&self, bay: Bay) -> bool {
        self.feet.is_some_and(|feet| {
            let own = match self.hold {
                Hold::Rides(_) => Some(Bay::Pool),
                Hold::Flies => Some(Bay::Deck),
                Hold::Treads | Hold::Boards(..) => None,
                Hold::Firm | Hold::LetDown(..) => self.held_by(feet),
            };
            own == Some(bay) && self.stops(bay, feet) > 0.0
        })
    }

    /// The moment before which the take of `bay` does not run back for whoever stands at `feet`, in
    /// seconds of its wheel: the one that takes them on from there, once it has been.
    pub(super) fn stops(&self, bay: Bay, feet: Vec3) -> f32 {
        let high = |at: f32| feet.y > at - 0.3;
        let on = match bay {
            Bay::Pool => matches!(self.hold, Hold::Rides(_)).then_some(SPRING),
            // What hangs in the wind, for whoever flies there and whoever is on the deck.
            Bay::Deck => {
                let there = matches!(self.hold, Hold::Flies | Hold::Treads);
                (there || high(LEDGE)).then_some(gust::GUST)
            }
            // The water in the slide. Whoever has the key has no use for anything before that.
            Bay::Tower => {
                let use_of = high(TOP) || self.unlocked || self.loans.key.is_kept();
                use_of.then_some(tower::WATER)
            }
        };
        let turned = self.reels[bay as usize].turned();
        // As near to it as the wheel would settle there by itself.
        let near = |at: f32| {
            let pulls = bay.moments().iter().zip(bay.pulls());
            pulls
                .filter(|(moment, _)| (**moment - at).abs() < 0.01)
                .fold(0.3_f32, |most, (_, pull)| most.max(*pull))
        };
        on.filter(|at| turned > at - near(*at))
            .map_or(0.0, |at| at.min(turned))
    }

    /// How far the take of `bay` runs back in `dt` with the diamond on. It does not while somebody
    /// stands on something of it, or is on their way from one thing to the next, unless they stand on
    /// water that falls back up under them; and that goes on until it is as high as it gets.
    pub(super) fn unwinds(&self, bay: Bay, dt: f32) -> f32 {
        if !self.runs_back(bay) {
            return 0.0;
        }
        // Where nothing happens any more it is quickly gone by.
        let calm = match bay {
            Bay::Pool => CALM,
            Bay::Deck => gust::DOWN + 0.2,
            // There is always something, up to its end.
            Bay::Tower => take::LONG,
        };
        let by = DIAMOND * dt * (1.0 + HURRY * ease(self.t(bay), calm, calm + 1.2));
        let Some(feet) = self.feet else {
            return -by;
        };
        let hangs = self.hold == Hold::Firm && Self::over_nothing(feet) == Some(bay);
        if hangs && !Self::on_water(feet) {
            return 0.0;
        }
        let left = self.reels[bay as usize].turned() - self.stops(bay, feet);
        -by.min(left.max(0.0))
    }

    /// Where lump `index` is at `t`, or where in the surface it has fallen in.
    fn bobs(index: usize, t: f32) -> Vec3 {
        let at = take::lump(index, t.min(take::lands(index)));
        at.with_y(at.y.max(0.0))
    }

    /// The lump that comes up out of the water under `feet` when time runs back from now.
    fn lifts(&self, feet: Vec3) -> Option<usize> {
        let t = self.t(Bay::Pool);
        if !(SPRING + 0.02..SPRING + 6.0).contains(&t) {
            return None;
        }
        let near = |index: usize| {
            let at = Self::bobs(index, t);
            let apart = (feet - at).with_y(0.0).length();
            let on = apart < WIDE.1 + 0.20 && (feet.y - at.y).abs() < 0.12;
            on.then_some((index, apart))
        };
        (RIM..CLOTS)
            .filter_map(near)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(index, _)| index)
    }

    /// Where the upper side of thing `index` is and how far it reaches, if it bears somebody now.
    pub(super) fn bears(&self, index: usize) -> Option<(Vec3, f32)> {
        let bay = bay_of(index);
        let t = self.t(bay);
        if self.hold == Hold::Rides(index) {
            // Already while it is under the water.
            return Some((take::lump(index, t), WIDE.1));
        }
        if index == FLYERS + gust::CARPET {
            let (_, wide) = perch(index, t)?;
            let there = self.hold == Hold::Flies || self.stands(bay);
            return there.then(|| (self.bed().position, wide));
        }
        perch(index, t).filter(|_| self.stands(bay))
    }

    /// Lets down gently whoever stands on what gives way, and takes up whoever stands on what rises.
    pub(super) fn let_down(&mut self, dt: f32, beside: bool) {
        let Some(feet) = self.feet else {
            self.hold = Hold::Firm;
            return;
        };
        let over = Self::over_nothing(feet);
        self.hold = match self.hold {
            Hold::Boards(from, since) => Hold::Boards(from, since),
            Hold::Firm | Hold::Treads if self.aboard(feet) && beside => Hold::Flies,
            // The water may do what it likes under that.
            Hold::Firm if self.aboard(feet) && self.stands(Bay::Deck) => Hold::Firm,
            Hold::Flies => match (self.has(feet), self.stands(Bay::Deck)) {
                (true, stands) if beside || !stands => Hold::Flies,
                (false, false) if over.is_some() => Hold::LetDown(feet.y, 0.0),
                _ => Hold::Firm,
            },
            Hold::Firm | Hold::Treads => match over {
                Some(Bay::Pool) if beside && self.lifts(feet).is_some() => {
                    self.lifts(feet).map_or(Hold::Firm, Hold::Rides)
                }
                // It bears them from when time runs back until it stands still again.
                Some(Bay::Pool)
                    if Self::on_water(feet)
                        && (beside || (self.hold == Hold::Treads && !self.stands(Bay::Pool))) =>
                {
                    Hold::Treads
                }
                Some(bay) if !self.stands(bay) => Hold::LetDown(feet.y, 0.0),
                _ => Hold::Firm,
            },
            Hold::Rides(index) => {
                let at = Self::bobs(index, self.t(Bay::Pool));
                let on = (feet - at).with_y(0.0).length() < WIDE.1 + RADIUS + 0.05
                    && feet.y > at.y - 0.25;
                match (on, self.stands(Bay::Pool)) {
                    (true, stands) if beside || !stands => Hold::Rides(index),
                    (_, true) => Hold::Firm,
                    (_, false) if over.is_some() => Hold::LetDown(feet.y, 0.0),
                    _ => Hold::Firm,
                }
            }
            Hold::LetDown(low, rests) => {
                let sinks = feet.y < low - 0.02 * dt;
                let rests = if sinks { 0.0 } else { rests + dt };
                if over.is_none() || rests > 0.12 {
                    Hold::Firm
                } else {
                    Hold::LetDown(feet.y, rests)
                }
            }
        };
    }
}
