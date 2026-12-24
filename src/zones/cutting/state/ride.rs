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

    /// The take that runs back for whoever is here with the diamond on, and how far it does so at most.
    /// Out of the picture it is all of them, and one watches them go; in the picture it is only the one
    /// that has hold of somebody. For good it is only for whom it takes along (see [`super::looks`]).
    pub(super) fn runs_back(&self, bay: Bay) -> bool {
        let Some(feet) = self.feet else {
            return true;
        };
        match self.hold {
            Hold::Rides(_) | Hold::Treads => bay == Bay::Pool,
            Hold::Flies => bay == Bay::Deck,
            // Whoever stands on something of a take is in that, wherever it hangs.
            Hold::Firm | Hold::LetDown(..) => (self.stood_on(feet).map(bay_of))
                .or_else(|| Bay::at(feet))
                .is_none_or(|own| own == bay),
        }
    }

    /// The moment before which the take of `bay` does not run back for whoever stands at `feet`, in
    /// seconds of its wheel: the one that takes them on from there, once it has been.
    pub(super) fn stops(&self, bay: Bay, feet: Vec3) -> f32 {
        let high = |at: f32| feet.y > at - 0.3;
        let on = match bay {
            Bay::Pool => matches!(self.hold, Hold::Rides(_)).then_some(SPRING),
            // What hangs in the wind, for whoever flies there and whoever is on the deck.
            Bay::Deck => (self.hold == Hold::Flies || high(LEDGE)).then_some(gust::GUST),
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

    /// Whether `feet` are on the airbed that the gust has carried out over the pool.
    pub(super) fn aboard(&self, feet: Vec3) -> bool {
        let t = self.t(Bay::Deck);
        t > gust::GUST + 0.02 && Self::on_bed(feet, t, 0.12) && self.off_bed(feet).y > -0.12
    }

    /// Whether `feet` are on that airbed or in a leap over it, once it has left the deck.
    pub(super) fn over_bed(&self, feet: Vec3) -> bool {
        let t = self.t(Bay::Deck);
        t > gust::GUST + 0.3 && Self::on_bed(feet, t, 1.2) && self.off_bed(feet).y > -0.25
    }

    /// Where `feet` are, seen from the middle of that airbed.
    fn off_bed(&self, feet: Vec3) -> Vec3 {
        feet - gust::flyer(gust::CARPET, self.t(Bay::Deck)).position
    }

    /// Whether `feet` are over that airbed at `t` or `high` over it at most.
    fn on_bed(feet: Vec3, t: f32, high: f32) -> bool {
        let off = feet - gust::flyer(gust::CARPET, t).position;
        let own = Quat::from_rotation_y(-gust::heading(gust::CARPET)) * off;
        let reach = gust::BED + Vec2::splat(RADIUS * 0.7);
        own.x.abs() < reach.x && own.z.abs() < reach.y && off.y < high
    }

    /// Where the upper side of thing `index` is and how far it reaches, if it bears somebody now.
    pub(super) fn bears(&self, index: usize) -> Option<(Vec3, f32)> {
        let bay = bay_of(index);
        let t = self.t(bay);
        if self.hold == Hold::Rides(index) {
            // Already while it is under the water.
            return Some((take::lump(index, t), WIDE.1));
        }
        if self.hold == Hold::Flies && index == FLYERS + gust::CARPET {
            return perch(index, t);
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
            Hold::Firm | Hold::Treads if self.aboard(feet) && beside => Hold::Flies,
            // The water may do what it likes under that.
            Hold::Firm if self.aboard(feet) && self.stands(Bay::Deck) => Hold::Firm,
            Hold::Flies => {
                let on = Self::on_bed(feet, self.t(Bay::Deck), 1.2) && self.off_bed(feet).y > -0.25;
                match (on, self.stands(Bay::Deck)) {
                    (true, stands) if beside || !stands => Hold::Flies,
                    (false, false) if over.is_some() => Hold::LetDown(feet.y, 0.0),
                    _ => Hold::Firm,
                }
            }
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
