//! Where nobody walks, and when: the way out until it is open, those who stand somewhere, what is only
//! there in one of the years, and the steps on the right of the stage, which are not in use.

use relic::prelude::*;

use super::*;
use crate::zone::Collider;
use crate::zones::house::cord;
use crate::zones::house::rig;
use crate::zones::house::visits::{ASIDE, CROWD};

/// How many heaps of rubble there are today, and the leaf of a door.
pub const HEAP_COUNT: usize = 4;
/// The indices of all of them, in the order of [`walls`].
const WAY_OUT: u32 = 0;
const AUDIENCE: u32 = 1;
const MACHINE: u32 = 2;
const STEPS: u32 = 3;
const BESIDE: u32 = STEPS + cord::SIDES as u32;
const HEAPS: u32 = BESIDE + 1;
const LINES: u32 = HEAPS + HEAP_COUNT as u32;
const LADY: u32 = LINES + cast::LINES.len() as u32;

/// All of them, with what lies in `heaps` today.
pub fn walls(heaps: &[Collider]) -> Vec<Collider> {
    let door = Collider::aabb(
        Vec3::new(-7.2, 0.0, DOOR.z - rig::OPENING.0),
        Vec3::new(-7.0, rig::OPENING.1, DOOR.z + rig::OPENING.0),
    );
    // The popcorn machine is long gone today.
    let machine = Collider::cuboid_yaw(corn::AT + Vec3::Y * 0.85, Vec3::new(0.8, 1.7, 0.6), -0.5);
    [door, Collider::aabb(CROWD.0, CROWD.1), machine]
        .into_iter()
        .chain(cord::sides().map(|(low, high)| Collider::aabb(low, high)))
        .chain([Collider::aabb(ASIDE.0, ASIDE.1)])
        .chain(heaps.iter().take(HEAP_COUNT).cloned())
        // Those who have to stand on opening night, on either side of the hoist.
        .chain(cast::LINES.map(|(from, to)| {
            Collider::aabb(Vec3::new(from, 0.0, 10.12), Vec3::new(to, 3.4, 10.7))
        }))
        .chain([premiere::stand()].map(|(low, high)| Collider::aabb(low, high)))
        .collect()
}

impl House {
    /// Shuts and opens all of them.
    pub(super) fn wall_off(&self, facts: &Facts<'_>, acts: &mut Acts) {
        let film = facts.year == Year::Film;
        // Nobody walks through an audience, and nobody appears in the middle of one.
        acts.barrier(
            AUDIENCE,
            !(film && (self.pass.crowded() || self.pass.leaves())),
        );
        let aside = film && matches!(self.pass, Pass::Parted(_)) && !self.pass.leaves();
        acts.barrier(BESIDE, !aside);
        acts.barrier(MACHINE, !film);
        // Whoever went up there today, where no cord is, gets down again.
        for side in 0..cord::SIDES as u32 {
            acts.barrier(STEPS + side, !film || cord::is_behind(facts.feet));
        }
        for heap in 0..HEAP_COUNT as u32 {
            acts.barrier(HEAPS + heap, film);
        }
        for line in 0..cast::LINES.len() as u32 {
            acts.barrier(LINES + line, !(film && self.reels > 2));
        }
        acts.barrier(LADY, !(film && self.gala.is_forward()));
    }

    /// The film is over: it is today, whatever was done that evening, and the way out stands open.
    pub(super) fn after_the_film(&mut self, facts: &Facts<'_>, acts: &mut Acts) {
        self.year = Year::Today;
        self.reels = facts.reels;
        self.gala = Gala::default();
        (self.pass, self.paper, self.found) = (Pass::Nobody, None, true);
        (self.weight, self.shutter, self.speed) = (1.0, 1.0, 0.0);
        (self.hang, self.real, self.door, self.rattle) = (Hang::Up, 1.0, 1.0, 0.0);
        self.fed = reel::PREMIERE;
        self.lesson = Lesson::Learnt(0.0);
        acts.curtain = 0.0;
        acts.refuses = Some("The film is over");
        acts.objective = Some("The film is over. The door is open.");
        acts.shut = None;
        self.wall_off(facts, acts);
        self.let_out(acts);
    }

    /// Opens the way out as far as the door is.
    pub(super) fn let_out(&self, acts: &mut Acts) {
        acts.way = Some(self.door > 0.7);
        acts.barrier(WAY_OUT, self.door > 0.7);
        acts.flag(FLAG_OPEN, self.door > 0.0);
    }
}
