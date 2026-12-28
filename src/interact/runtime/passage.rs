//! Openings that were walled up after 1988. The wall stands in the way of the player and of what
//! they throw, except through the goggles.

use relic::physics::{PhysicsWorld, RigidBodyId};
use relic::prelude::*;

use super::{ItemState, ZoneRuntime};
use crate::interact::bodies::fixed_body;
use crate::interact::spec::Gameplay;
use crate::player::{HEIGHT, RADIUS};
use crate::zone::Collider;

/// How far into a wall something reaches before it counts as in it: what only touches it does not.
const TOUCH: f32 = 0.01;

/// One such opening.
#[derive(Clone, Debug)]
pub struct Passage {
    /// The box its wall fills.
    low: Vec3,
    high: Vec3,
    /// The wall in the player's collision world, and where the loose things are.
    wall: Option<RigidBodyId>,
    stop: Option<RigidBodyId>,
}

impl Passage {
    /// The opening as it is today.
    pub fn walled_up(
        wall: &Collider,
        walkers: &mut PhysicsWorld,
        props: &mut PhysicsWorld,
    ) -> Self {
        let body = fixed_body(wall);
        let filled = body.world_aabb();
        Self {
            low: filled.min,
            high: filled.max,
            wall: Some(walkers.add_body(body.clone())),
            stop: Some(props.add_body(body)),
        }
    }

    /// Takes the wall out of the player's collision world for good.
    pub fn clear(&mut self, walkers: &mut PhysicsWorld) {
        if let Some(id) = self.wall.take() {
            walkers.remove_body(id);
        }
    }

    /// Whether a box reaching `half` from `at` is in it, at least in part.
    fn holds(&self, at: Vec3, half: Vec3) -> bool {
        (at + half - TOUCH).cmpgt(self.low).all() && (at - half + TOUCH).cmplt(self.high).all()
    }

    /// Whether somebody whose feet are at `feet` stands in it.
    pub fn stands(&self, feet: Vec3) -> bool {
        let half = Vec3::new(RADIUS, HEIGHT * 0.5, RADIUS);
        self.holds(feet + Vec3::Y * half.y, half)
    }
}

impl Passage {
    /// Takes the wall out of the way while `open` and puts it back after, but never where the player
    /// stands or something lies.
    #[allow(
        clippy::too_many_arguments,
        reason = "two callers, and all of it the room"
    )]
    pub fn keep(
        &mut self,
        open: bool,
        wall: &Collider,
        gameplay: &Gameplay,
        items: &[ItemState],
        walkers: &mut PhysicsWorld,
        props: &mut PhysicsWorld,
        feet: Vec3,
    ) {
        // What is thrown at a wall that stands there does not open it.
        let lies = self.stop.is_none()
            && (items.iter().zip(&gameplay.items)).any(|(state, item)| {
                let turn = state.pose.rotation;
                let reach = (turn * Vec3::X).abs() * item.half.x
                    + (turn * Vec3::Y).abs() * item.half.y
                    + (turn * Vec3::Z).abs() * item.half.z;
                !state.gone() && self.holds(state.pose.position, reach)
            });
        let stands = self.wall.is_none() && self.stands(feet);
        set(&mut self.wall, !open && !stands, wall, walkers);
        set(&mut self.stop, !open && !lies, wall, props);
    }
}

/// Puts `wall` into `world` or takes it out, so that it is there if `shut`.
fn set(slot: &mut Option<RigidBodyId>, shut: bool, wall: &Collider, world: &mut PhysicsWorld) {
    match (*slot, shut) {
        (None, true) => *slot = Some(world.add_body(fixed_body(wall))),
        (Some(id), false) => {
            world.remove_body(id);
            *slot = None;
        }
        _ => {}
    }
}

impl ZoneRuntime {
    /// Whether somebody whose feet are at `feet` stands in a wall that is not there in 1988.
    pub fn in_passage(&self, feet: Vec3) -> bool {
        self.passages.iter().any(|passage| passage.stands(feet))
    }

    /// Opens the passages while the goggles show 1988 (`then`) and shuts them again after. No wall
    /// comes back where the player stands, whose feet are at `feet`, or where something lies.
    pub fn pass(
        &mut self,
        gameplay: &Gameplay,
        walkers: &mut PhysicsWorld,
        then: bool,
        feet: Vec3,
    ) {
        let Self {
            passages,
            props,
            items,
            ..
        } = self;
        for (passage, wall) in passages.iter_mut().zip(&gameplay.passages) {
            passage.keep(then, wall, gameplay, items, walkers, props, feet);
        }
    }
}
