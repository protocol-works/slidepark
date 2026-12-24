//! What the goggles do to the takes: whoever looks back from the ground only looks, wherever they stand. What has run
//! back runs on again when the goggles come off, and only what has taken somebody along stays where it went.

use super::super::take::LONG;
use super::{Bay, Cutting};

/// How fast what somebody has only looked at runs on again, in seconds of the take per second, and how
/// near to where it stood that is over.
const RUNS_ON: f32 = 9.0;
const THERE: f32 = 0.003;
/// For how long after a hand was on its wheel a take does not run back.
const HELD: f32 = 2.0;
/// How far a take has to have run back for somebody to have seen it, in seconds of its wheel.
const SEEN: f32 = 0.3;

/// What the goggles have done to a take.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Glance {
    /// Nothing: it is where it was wound to.
    #[default]
    None,
    /// Somebody only looks. It stood here, in seconds of its wheel, and runs on to there afterwards.
    From(f32),
    /// It has taken somebody along, or on to what they needed, and that is for good.
    Taken,
}

impl Cutting {
    /// Goes by what the goggles do, where the hands on the wheels have gone by `hands` in `dt`. Returns how far each
    /// take runs on now because somebody has only looked.
    pub(super) fn looks(&mut self, dt: f32, hands: [f32; 3]) -> [f32; 3] {
        let mut on = [0.0; 3];
        for (index, bay) in Bay::ALL.into_iter().enumerate() {
            let hand = hands[index];
            let turns = hand.abs() > 1e-5;
            self.rests[index] = if turns { 0.0 } else { self.rests[index] + dt };
            let stood = self.reels[index].turned();
            // A hand on the wheel knows better, with the goggles on as well as without them.
            let from = |to: f32| {
                if turns {
                    (stood + hand).clamp(0.0, LONG)
                } else {
                    to
                }
            };
            self.glances[index] = match self.glances[index] {
                _ if self.beside && self.takes_along(bay) => Glance::Taken,
                Glance::None if self.beside => Glance::From(from(stood)),
                Glance::From(to) if self.beside => Glance::From(from(to)),
                Glance::From(to) => {
                    let to = from(to);
                    let left = to - stood;
                    if turns || left.abs() <= THERE {
                        Glance::None
                    } else {
                        let most = RUNS_ON * dt;
                        on[index] = (left * (1.0 - (-6.0 * dt).exp())).clamp(-most, most);
                        Glance::From(to)
                    }
                }
                Glance::Taken if self.beside => Glance::Taken,
                Glance::None | Glance::Taken => Glance::None,
            };
        }
        on
    }

    /// Whether the take of `bay` has somebody now, whom it takes back with it to what takes them on.
    fn takes_along(&self, bay: Bay) -> bool {
        self.feet.is_some_and(|feet| {
            Bay::at(feet).is_some() && self.runs_back(bay) && self.stops(bay, feet) > 0.0
        })
    }

    /// Whether the hand has let go of the wheel of `bay` for long enough for time to run back there.
    pub(super) fn let_go_of(&self, bay: Bay) -> bool {
        self.rests[bay as usize] > HELD
    }

    /// Whether something has run back only because somebody looks.
    pub(super) fn looks_back(&self) -> bool {
        self.beside
            && (self.glances.iter().zip(&self.reels)).any(
                |(glance, reel)| matches!(glance, Glance::From(to) if to - reel.turned() > SEEN),
            )
    }
}
