//! What the machine of a room does to it: things that move by themselves, walls that go out of the
//! way and floors that carry whoever stands on them.

use relic::physics::{PhysicsShape, PhysicsWorld, RigidBodyId, collide_shapes};
use relic::prelude::*;

use super::super::{Drive, FilmSet, Year};
use super::{FilmState, Tint};
use crate::interact::bodies::{fixed_body, loose_body};
use crate::interact::runtime::{ItemState, Place};
use crate::interact::spec::Gameplay;
use crate::player::{HEIGHT, RADIUS};
use crate::zone::Collider;

/// One moving floor.
pub(super) struct DeckState {
    bodies: Vec<(RigidBodyId, Option<RigidBodyId>, Vec3)>,
    /// The box to stand on, at the start.
    top: (Vec3, Vec3),
    at: Vec3,
    /// It is not there now.
    gone: bool,
}

/// How far down the bodies of a floor are kept that is not there.
const AWAY: f32 = 1000.0;

impl FilmState {
    /// Does to the items what the machine wanted.
    pub fn drive(
        &mut self,
        set: &FilmSet,
        gameplay: &Gameplay,
        items: &mut [ItemState],
        props: &mut PhysicsWorld,
    ) {
        for &(index, fall) in &self.acts.falls {
            let (Some(state), Some(item)) = (items.get_mut(index), gameplay.items.get(index))
            else {
                continue;
            };
            if state.fall == fall {
                continue;
            }
            state.fall = fall;
            if let Place::Loose(id) = state.place
                && let Some(body) = props.body_mut(id)
            {
                let as_new = loose_body(item, fall, state.pose);
                (
                    body.linear_damping,
                    body.angular_damping,
                    body.gravity_scale,
                ) = (
                    as_new.linear_damping,
                    as_new.angular_damping,
                    as_new.gravity_scale,
                );
                body.wake_up();
            }
        }
        for &(index, drive) in &self.acts.drives {
            let (Some(state), Some(item)) = (items.get_mut(index), gameplay.items.get(index))
            else {
                continue;
            };
            if state.is_held() {
                // Out of a hand nothing is taken.
                continue;
            }
            let brought = matches!(state.place, Place::Away);
            if let (true, Some(tint)) = (brought, self.tints.get_mut(index)) {
                tint.year = self.year;
                tint.colour = self.year != Year::Film;
            }
            match drive {
                Drive::To(pose) => {
                    state.take_away(props);
                    state.place = Place::Driven;
                    state.pose = pose;
                }
                Drive::Offer(pose) => {
                    state.take_away(props);
                    state.place = Place::Riding;
                    state.pose = pose;
                    // It is there for whoever is to take it.
                    if let Some(tint) = self.tints.get_mut(index) {
                        tint.year = self.year;
                    }
                }
                Drive::Free(velocity) => {
                    if !matches!(state.place, Place::Loose(_)) {
                        state.put_down(item, props);
                    }
                    if let Place::Loose(id) = state.place
                        && let Some(body) = props.body_mut(id)
                    {
                        body.wake_up();
                        body.linear_velocity = velocity;
                    }
                }
                Drive::Home => {
                    state.take_away(props);
                    state.pose = item.home;
                    state.put_down(item, props);
                    // What belongs to today goes back there, whichever year is on show, and where the
                    // years are kept apart so does everything.
                    let year = set.thing(index).year;
                    if let Some(tint) =
                        (self.tints.get_mut(index)).filter(|_| year == Year::Today || set.apart)
                    {
                        *tint = Tint::at_home(set, index);
                        if self.year != year {
                            state.take_away(props);
                            state.place = Place::Elsewhen;
                        }
                    }
                }
                Drive::Away => state.take_away(props),
            }
            for slot in &mut self.cradled {
                if *slot == Some(index) {
                    *slot = None;
                }
            }
        }
    }

    /// Moves the walls and the floors to where the machine wants them. Returns how far whoever
    /// stands at `feet` is carried along.
    pub fn attend(
        &mut self,
        set: &FilmSet,
        gameplay: &Gameplay,
        items: &[ItemState],
        walkers: &mut PhysicsWorld,
        props: &mut PhysicsWorld,
        feet: Vec3,
    ) -> Vec3 {
        for (index, (passage, wall)) in self.barriers.iter_mut().zip(&set.barriers).enumerate() {
            let open = self.acts.open & 1_u32.checked_shl(index as u32).unwrap_or(0) != 0;
            passage.keep(open, wall, gameplay, items, walkers, props, feet);
        }
        let mut carried = Vec3::ZERO;
        for (index, (deck, to)) in self.decks.iter_mut().zip(self.acts.decks).enumerate() {
            let wanted = self.acts.gone & 1_u32.checked_shl(index as u32).unwrap_or(0) == 0;
            let there = wanted && !(deck.gone && deck.meets(to, feet, walkers));
            let by = to - deck.at;
            if there != deck.gone && (!there || by.length_squared() < 1e-12) {
                continue;
            }
            if there && !deck.gone && deck.bears(feet) {
                carried += by;
            }
            deck.gone = !there;
            deck.at = to;
            let to = if there { to } else { to - Vec3::Y * AWAY };
            for &(walk, prop, home) in &deck.bodies {
                for (world, id) in [(&mut *walkers, Some(walk)), (&mut *props, prop)] {
                    if let Some(body) = id.and_then(|id| world.body_mut(id)) {
                        body.position = home + to;
                    }
                }
            }
        }
        carried
    }

    /// Takes everything this state added to the player's world out of it.
    pub fn retire(&mut self, walkers: &mut PhysicsWorld) {
        for passage in &mut self.barriers {
            passage.clear(walkers);
        }
        for deck in self.decks.drain(..) {
            for (walk, _, _) in deck.bodies {
                walkers.remove_body(walk);
            }
        }
    }

    /// Whether somebody at `feet` stands in a wall that is out of the way just now.
    pub fn in_barrier(&self, feet: Vec3) -> bool {
        self.barriers.iter().any(|passage| passage.stands(feet))
    }
}

impl DeckState {
    pub(super) fn new(
        solids: &[Collider],
        walkers: &mut PhysicsWorld,
        mut props: Option<&mut PhysicsWorld>,
    ) -> Self {
        let mut top = (Vec3::ZERO, Vec3::ZERO);
        let bodies = solids
            .iter()
            .enumerate()
            .map(|(index, solid)| {
                let body = fixed_body(solid);
                if index == 0 {
                    let bounds = body.world_aabb();
                    top = (bounds.min, bounds.max);
                }
                let home = body.position;
                let walk = walkers.add_body(body.clone());
                let prop = props.as_deref_mut().map(|props| props.add_body(body));
                (walk, prop, home)
            })
            .collect();
        Self {
            bodies,
            top,
            at: Vec3::ZERO,
            gone: false,
        }
    }

    /// Whether somebody at `feet` would be in it at `to`: who only touches it is not, nor who stands next to one that
    /// hangs askew or is round.
    fn meets(&self, to: Vec3, feet: Vec3, walkers: &PhysicsWorld) -> bool {
        const TOUCH: f32 = 0.01;
        let reach = Vec3::new(RADIUS, 0.0, RADIUS) - TOUCH;
        let (low, high) = (self.top.0 + to - reach, self.top.1 + to + reach);
        let near = (feet + Vec3::Y * HEIGHT).cmpgt(low).all() && feet.cmplt(high).all();
        let Some(&(id, _, home)) = self.bodies.first().filter(|_| near) else {
            return false;
        };
        walkers.body(id).is_some_and(|body| {
            let own = PhysicsShape::capsule(RADIUS, HEIGHT * 0.5 - RADIUS);
            let at = feet + Vec3::Y * HEIGHT * 0.5;
            let (shape, there) = (&body.shape, home + to);
            collide_shapes(
                id,
                &own,
                at,
                Quat::IDENTITY,
                id,
                shape,
                there,
                body.rotation,
            )
            .iter()
            .flat_map(|touched| touched.points.as_slice())
            .any(|point| point.penetration > TOUCH)
        })
    }

    /// Whether somebody at `feet` stands on it.
    fn bears(&self, feet: Vec3) -> bool {
        let (low, high) = (self.top.0 + self.at, self.top.1 + self.at);
        let over = feet.x > low.x && feet.x < high.x && feet.z > low.z && feet.z < high.z;
        over && (feet.y - high.y).abs() < 0.12
    }
}
