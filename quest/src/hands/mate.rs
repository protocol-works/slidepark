//! Two hands on one thing. Each hand knows where it would have the wheel or the lever; without a word
//! between them, whichever comes last in a frame would undo what the other has done.

use super::slot::HandSlot;
use super::{HandState, LeverOwner, WheelOwner};

/// What the other hand does, as far as it matters to this one.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Mate {
    /// Whether its controller is there.
    pub is_there: bool,
    /// The wheel it is on, and how far it has turned that in this frame already.
    wheel: Option<(WheelOwner, f32)>,
    /// The lever it is on, and how far along it would have that.
    lever: Option<(LeverOwner, f32)>,
}

impl Mate {
    /// What `slot` does, whose controller `is_there`.
    pub fn of(slot: &HandSlot, is_there: bool) -> Self {
        let (mut wheel, mut lever) = (None, None);
        match slot.state {
            HandState::AttachedWheel { owner, .. } => wheel = Some((owner, slot.turned)),
            HandState::AttachedLever { owner, .. } => lever = Some((owner, slot.pull)),
            _ => {}
        }
        Self {
            is_there,
            wheel,
            lever,
        }
    }

    /// How far it has turned the wheel of `owner` in this frame, if it is on it.
    pub fn turns(self, owner: WheelOwner) -> Option<f32> {
        (self.wheel.filter(|(on, _)| *on == owner)).map(|(_, turned)| turned)
    }

    /// How far along it would have the lever of `owner`, if it is on it.
    pub fn pulls(self, owner: LeverOwner) -> Option<f32> {
        (self.lever.filter(|(on, _)| *on == owner)).map(|(_, pull)| pull)
    }

    /// How far along the lever of `owner` is that this hand would have at `pull`: as far from where it
    /// was as either of them has it.
    pub fn furthest(self, owner: LeverOwner, pull: f32) -> f32 {
        let back = matches!(owner, LeverOwner::Toy { start_state: 1, .. });
        match self.pulls(owner) {
            Some(other) if back => pull.min(other),
            Some(other) => pull.max(other),
            None => pull,
        }
    }
}

/// How far a hand that turns by `own` takes a wheel on that the other one has turned by `other` in the
/// same frame. Together they turn it no faster than one of them does, and against each other they hold it.
pub(super) fn joint(own: f32, other: f32) -> f32 {
    if own * other > 0.0 {
        own.signum() * (own.abs() - other.abs()).max(0.0)
    } else {
        own
    }
}

impl HandSlot {
    /// A hand on the wheel that `other` has just turned goes round with it.
    pub(super) fn carry_along(&mut self, other: &Self) {
        if let HandState::AttachedWheel { owner: wheel, .. } = other.state
            && let HandState::AttachedWheel {
                owner, accum_angle, ..
            } = &mut self.state
            && *owner == wheel
        {
            *accum_angle += other.turned;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn two_hands_turn_as_far_as_the_one_that_turns_further() {
        for (left, right, both) in [
            (0.1, 0.0, 0.1),
            (0.0, 0.1, 0.1),
            (0.1, 0.1, 0.1),
            (-0.1, -0.3, -0.3),
            (0.1, -0.1, 0.0),
        ] {
            let turned = left + joint(right, left);
            assert!((turned - both).abs() < 1e-6, "{left} and {right}: {turned}");
        }
    }
}
