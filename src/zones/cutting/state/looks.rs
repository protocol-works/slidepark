//! What the goggles do to the takes: whoever looks back from the ground of the picture only looks, and from outside of
//! it nothing runs at all. What has run back runs on again when the goggles come off, and only what has taken somebody
//! along stays where it went. The needles of the wheels show all the while where a hand has left them.

use super::super::plan::DEEP;
use super::super::take::LONG;
use super::super::tower;
use super::{Bay, Cutting, Hold};

/// How fast what somebody has only looked at runs on again, in seconds of the take per second, and how
/// near to where it stood that is over.
const RUNS_ON: f32 = 9.0;
const THERE: f32 = 0.003;
/// For how long after a hand was on its wheel a take does not run back.
const HELD: f32 = 2.0;
/// Up to where along Z somebody in the gate is in the picture.
const SILL: f32 = 0.45;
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
                // Nobody looks back to a slide that has run dry once it is open.
                _ if self.unlocked && bay == Bay::Tower => Glance::None,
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

    /// How far the take of the slide goes by itself in `dt` once the padlock is open: to when there is water in it, from
    /// before as well as from after that, unless there is a hand on one of its two handles.
    pub(super) fn runs_again(&self, dt: f32) -> f32 {
        if !self.let_go_of(Bay::Tower) {
            return 0.0;
        }
        let left = tower::WATER - self.reels[Bay::Tower as usize].turned();
        let most = RUNS_ON * dt;
        (left * (1.0 - (-6.0 * dt).exp())).clamp(-most, most)
    }

    /// Whether the hand has let go of the wheel of `bay` for long enough for time to run back there.
    pub(super) fn let_go_of(&self, bay: Bay) -> bool {
        self.rests[bay as usize] > HELD
    }

    /// Whether whoever is here, or what they stand on, is in the picture.
    pub(super) fn is_in_it(&self) -> bool {
        self.hold != Hold::Firm
            || self
                .feet
                .is_some_and(|feet| (DEEP - 2.0..SILL).contains(&feet.z))
    }

    /// Moves the needles on, where the takes have moved by `moved` and the hands on the wheels by `hands`: they show
    /// where a hand has left a wheel for as long as time only runs back to be looked at, and then where it is.
    pub(super) fn point(&mut self, dt: f32, moved: [f32; 3], hands: [f32; 3]) {
        for index in 0..3 {
            let turned = self.reels[index].turned();
            let needle = &mut self.needles[index];
            let waits = self.beside || matches!(self.glances[index], Glance::From(_));
            *needle = if waits {
                (*needle + hands[index]).clamp(0.0, LONG)
            } else {
                let left = turned - (*needle + moved[index]);
                turned - left * (-10.0 * dt).exp()
            };
        }
    }

    /// Whether something has run back only because somebody looks.
    pub(super) fn looks_back(&self) -> bool {
        self.beside
            && (self.glances.iter().zip(&self.reels)).any(
                |(glance, reel)| matches!(glance, Glance::From(to) if to - reel.turned() > SEEN),
            )
    }
}
