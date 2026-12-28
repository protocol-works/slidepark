//! Everybody who waits at Terminus is somebody to bump into: one does not walk through a jacket, and never ends up with
//! one's eyes in a collar.
//!
//! They are floors that move, in the sense of [`Deck`], one for all the guests of each visit, because there is no wall
//! left to be had. They are only there while no part of any of them is where the player is, so nobody is ever shut in by
//! one. The gardener steps out of the way instead (`cast/gardener.rs`).

use relic::prelude::*;

use super::people::{Part, Role, roles};
use super::state::Terminus;
use crate::interact::film::{Acts, Deck};
use crate::player::{HEIGHT, RADIUS};
use crate::zone::Collider;

/// How many of these floors there are: one for each visit. They are the first there are.
pub const VISITS: usize = 4;

/// How far a body reaches to either side, somebody's in a swimming ring, and how high it is.
const WIDE: f32 = 0.20;
const RINGED: f32 = 0.29;
const HIGH: f32 = 1.5;
/// How high somebody is who sits: up to their hair, too high to be stepped on from the bench beside them.
const SEATED: f32 = 1.35;
/// How much further off than its edge one has to be before it is there.
const CLEAR: f32 = 0.03;

/// The box somebody is, from corner to corner.
fn body(role: &Role) -> (Vec3, Vec3) {
    let wide = if role.wears.ring.is_some() {
        RINGED
    } else {
        WIDE
    };
    let half = Vec3::new(wide, 0.0, wide) * role.size;
    if matches!(role.part, Part::Sits | Part::Rests) {
        // They look along `-Z`. What is under the knees is free: somebody has a step there.
        let knees = Vec3::new(half.x, -0.36, 0.40);
        return (role.at - knees, role.at + Vec3::new(half.x, SEATED, half.z));
    }
    (role.at - half, role.at + half + Vec3::Y * HIGH * role.size)
}

/// Those who are there on visit `lit`.
fn there(lit: usize) -> impl Iterator<Item = (Vec3, Vec3)> {
    (roles().iter())
        .filter(move |role| (usize::from(role.from)..=usize::from(role.until)).contains(&lit))
        .map(body)
}

/// Everybody, by visit.
pub fn decks() -> impl Iterator<Item = Deck> {
    (0..VISITS).map(|lit| Deck {
        solids: there(lit)
            .map(|(low, high)| Collider::aabb(low, high))
            .collect(),
    })
}

/// Whether somebody whose feet are at `feet` is clear of everybody.
fn clear(lit: usize, feet: Vec3) -> bool {
    let reach = Vec3::new(RADIUS + CLEAR, 0.0, RADIUS + CLEAR);
    there(lit).all(|(low, high)| {
        let (low, high) = (low - reach, high + reach);
        (feet + Vec3::Y * HEIGHT).cmplt(low).any() || feet.cmpgt(high).any()
    })
}

impl Terminus {
    /// Lets everybody be there who is to be seen, as soon as nobody stands in them.
    pub(super) fn bumps(&mut self, acts: &mut Acts) {
        let lit = usize::from(self.lit).min(VISITS - 1);
        self.solid =
            !self.alone() && (self.solid || self.feet.is_some_and(|feet| clear(lit, feet)));
        for visit in 0..VISITS {
            acts.deck(visit as u32, !(self.solid && visit == lit));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Nobody stands so close to somebody else that one gets stuck between them, and everybody can be walked round.
    #[test]
    fn there_is_a_way_round_everybody() {
        for lit in 0..VISITS {
            let all: Vec<_> = there(lit).collect();
            assert!(!all.is_empty(), "somebody waits on visit {lit}");
            for (k, (low, high)) in all.iter().enumerate() {
                for (other_low, other_high) in &all[k + 1..] {
                    let gap = (*other_low - *high).max(*low - *other_high);
                    let gap = gap.x.max(gap.z);
                    let wide = 2.0 * RADIUS;
                    // Two who sit side by side, or stand as one queue, leave nothing between them to be shut in by.
                    assert!(
                        gap < wide - 0.05 || gap > wide + 0.05,
                        "{gap} between two on visit {lit}"
                    );
                }
            }
        }
    }

    /// Whoever is where somebody will be is let go first.
    #[test]
    fn nobody_is_there_before_one_is_out_of_the_way() {
        let role = roles()
            .iter()
            .find(|role| role.part == Part::Again && role.from == 3);
        let at = role.expect("she is there on the last visit").at;
        let mut now = Terminus {
            lit: 3,
            feet: Some(at),
            ..Terminus::default()
        };
        let mut acts = Acts::default();
        let gone = |acts: &Acts| acts.gone & 1 << 3 != 0;
        now.bumps(&mut acts);
        assert!(gone(&acts));
        now.feet = Some(at + Vec3::X * 0.75);
        now.bumps(&mut acts);
        assert!(
            !gone(&acts) && acts.gone & 1 != 0,
            "and only those of this visit"
        );
        // There is nobody on the first night, seen from the last.
        now.beside = true;
        now.bumps(&mut acts);
        assert!(gone(&acts));
    }
}
