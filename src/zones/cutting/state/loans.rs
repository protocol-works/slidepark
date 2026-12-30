//! Things that belong to a take until somebody has them. From then on they keep their moment, however
//! far the take is wound back; and wherever time stands still, what is let go of stays where it is.

use relic::prelude::*;

use super::super::plan::Bay;
use crate::interact::fall::Fall;
use crate::interact::film::{Acts, Drive, Facts};
use crate::interact::spec::Pose3;

/// What a take has to say about one of its things now.
#[derive(Clone, Copy, Debug)]
pub struct Loan {
    /// Which item it is.
    pub item: usize,
    /// Where it is, if it is there to be seen.
    pub pose: Option<Pose3>,
    /// Whether the take stands still.
    pub stands: bool,
    /// How fast it leaves the picture by itself when the take is through with it, if it does.
    pub leaves: Option<Vec3>,
}

/// Whose a thing is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Whose {
    /// The take's, and it moves with it.
    #[default]
    Take,
    /// The take's, which stands still: it hangs there for anybody to have.
    Offered,
    /// Out of the take for good.
    Kept,
    /// The same, and it hangs where it was let go, in a part of the picture that stands still.
    Hangs,
}

/// The things that can be had.
#[derive(Clone, Copy, Debug, Default)]
pub struct Loans {
    /// The key of the chain.
    pub key: Whose,
    /// The beach ball.
    pub toy: Whose,
}

impl Whose {
    /// Whether it is out of its take.
    pub const fn is_kept(self) -> bool {
        matches!(self, Self::Kept | Self::Hangs)
    }

    /// Moves it on; `still` says of every part of the picture whether it stands.
    pub fn step(&mut self, loan: &Loan, still: [bool; 3], facts: &Facts<'_>, acts: &mut Acts) {
        let item = loan.item;
        let held = facts.holds(item);
        let free = |acts: &mut Acts, weight: f32, speed: Vec3| {
            acts.fall(item, Fall::new(Vec3::NEG_Y, weight));
            acts.drives.push((item, Drive::Free(speed)));
        };
        let cradled = facts.cradled.contains(&Some(item));
        let hangs = || {
            let at = facts.items.get(item).filter(|_| !held && !cradled)?;
            let bay = Bay::at(at.pose.position)?;
            still[bay as usize].then_some(())
        };
        *self = match (*self, loan.pose) {
            (Self::Take | Self::Offered, _) if held => {
                acts.fall(item, Fall::new(Vec3::NEG_Y, 1.0));
                Self::Kept
            }
            (Self::Offered, Some(_)) if loan.stands => Self::Offered,
            (Self::Take, Some(pose)) if loan.stands => {
                // Out of the hands of the take first, and then it hangs there.
                acts.drives.push((item, Drive::To(pose)));
                free(acts, 0.0, Vec3::ZERO);
                Self::Offered
            }
            (Self::Take | Self::Offered, Some(pose)) => {
                acts.drives.push((item, Drive::To(pose)));
                Self::Take
            }
            (Self::Take | Self::Offered, None) => {
                if let Some(speed) = loan.leaves {
                    free(acts, 1.0, speed);
                    Self::Kept
                } else {
                    acts.drives.push((item, Drive::Away));
                    Self::Take
                }
            }
            (Self::Kept, _) if hangs().is_some() => {
                free(acts, 0.0, Vec3::ZERO);
                Self::Hangs
            }
            (Self::Kept, _) => Self::Kept,
            (Self::Hangs, _) if hangs().is_some() => {
                // Whoever walks into it does not push it off.
                acts.drives.push((item, Drive::Free(Vec3::ZERO)));
                Self::Hangs
            }
            (Self::Hangs, _) => {
                if !held && !cradled {
                    free(acts, 1.0, Vec3::ZERO);
                } else {
                    acts.fall(item, Fall::new(Vec3::NEG_Y, 1.0));
                }
                Self::Kept
            }
        };
    }
}
