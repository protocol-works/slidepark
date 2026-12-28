//! The moving state of one zone's interactive things: where every item is, the rigid bodies
//! of the loose ones, how far each scene effect has run, and what the puzzle has made solid.

mod film;
mod kept;
mod passage;
mod show;
mod state;
mod work;

use relic::physics::{PhysicsWorld, RigidBodyId};
use relic::prelude::*;

use super::bearer::withheld;
use super::bodies::{STRIKE_PAUSE, fixed_body, loose_body, struck};
use super::effects::{Signals, ease, follow, progress};
use super::film::{Cue, FilmState};
use super::float;
use super::heard::Heard;
use super::spec::{EffectKind, Gameplay, Pose3, Trigger};
use super::wheel::detent;

pub use kept::Kept;
pub use passage::Passage;
pub use state::{Happened, ItemState, Place, ToyState, Walker};
pub use work::wheel_of;

/// Seconds a placed item takes to slide into its socket.
const SEAT_SECONDS: f32 = 0.22;
/// A thing faster than this, in metres per second, is out of the hand's reach.
const TOO_FAST: f32 = 2.2;
/// Seconds a dial takes to follow a turn.
const DIAL_SECONDS: f32 = 0.09;

/// Stands the gate of `gameplay` in `world`.
fn bar(gameplay: &Gameplay, world: &mut PhysicsWorld) -> Vec<RigidBodyId> {
    let solid = gameplay.gate.iter().map(fixed_body);
    solid.map(|body| world.add_body(body)).collect()
}

/// Whether `at` is in the box from `low` to `high`.
fn within(at: Vec3, low: Vec3, high: Vec3) -> bool {
    at.cmpge(low).all() && at.cmple(high).all()
}

/// What stands between the player and the exit.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Gate {
    /// Shut, until the puzzle is solved.
    Closed,
    /// On its way, with this many seconds to go.
    Opening(f32),
    /// Out of the way.
    Open,
}

/// The moving state of one zone.
pub struct ZoneRuntime {
    /// The zone's static colliders plus the bodies of the loose items. The player does not
    /// collide with it: loose things are small, and a carried one must not block the way.
    props: PhysicsWorld,
    /// Items, by index.
    pub items: Vec<ItemState>,
    /// Per effect: seconds since its trigger, `None` before.
    clocks: Vec<Option<f32>>,
    /// Per effect: accumulated phase of a scroll or spin.
    phases: Vec<f32>,
    /// How far the gate has come.
    gate: Gate,
    /// Bodies of the closed gate in the player's collision world.
    bars: Vec<RigidBodyId>,
    /// The same gate where the loose things are.
    stops: Vec<RigidBodyId>,
    /// Bodies of the floors the player treads water on, with their height at rest.
    treads: Vec<(RigidBodyId, f32)>,
    /// How far each water's surface was from its authored place at the last step.
    tides: [f32; float::MOST_WATERS],
    /// Per socket: the body it made solid in the player's collision world.
    solids: Vec<Option<RigidBodyId>>,
    /// Anything below this height has left the world.
    floor: f32,
    /// Anything above this height has left the world.
    roof: f32,
    /// Toys, by index.
    pub toys: Vec<ToyState>,
    /// Per fixture: how far it has been worked, `0.0..=1.0`.
    worked: Vec<f32>,
    /// The openings walled up since 1988.
    passages: Vec<Passage>,
    /// Per mark: seconds since it was last hit.
    marks: Vec<f32>,
    /// Per bearer: whether it was called since the last step.
    called: Vec<bool>,
    /// The two years of a room of the third lap.
    pub film: Option<FilmState>,
    /// Seconds this zone has been played, for things that bob.
    time: f32,
    /// What there was to hear.
    pub heard: Heard,
}

impl ZoneRuntime {
    /// The starting state: every item at home and asleep, the gate closed. `walkers` is the
    /// collision world the player moves in.
    pub fn new(gameplay: &Gameplay, walkers: &mut PhysicsWorld) -> Self {
        let mut props = walkers.clone();
        let (low, high) = props
            .bodies()
            .map(|(_, body)| body.world_aabb())
            .fold((0.0_f32, 0.0_f32), |(low, high), b| {
                (low.min(b.min.y), high.max(b.max.y))
            });
        for carrier in &gameplay.bearers {
            carrier.by.borrow_mut().reset();
        }
        let mut items: Vec<ItemState> = (gameplay.items.iter().enumerate())
            .map(|(index, item)| {
                ItemState::at_home(item, gameplay.carrier(index).is_some(), &mut props)
            })
            .collect();
        let (bars, stops) = (bar(gameplay, walkers), bar(gameplay, &mut props));
        let passages = (gameplay.passages.iter())
            .map(|wall| Passage::walled_up(wall, walkers, &mut props))
            .collect();
        let treads = (gameplay.treads.iter())
            .map(|tread| {
                let body = fixed_body(&tread.floor);
                let rest = body.position.y;
                (walkers.add_body(body), rest)
            })
            .collect();
        let film = (gameplay.film.as_ref())
            .map(|set| FilmState::new(set, gameplay, &mut items, walkers, &mut props));
        Self {
            film,
            props,
            items,
            clocks: vec![None; gameplay.effects.len()],
            phases: vec![0.0; gameplay.effects.len()],
            gate: Gate::Closed,
            bars,
            stops,
            treads,
            tides: [0.0; float::MOST_WATERS],
            solids: vec![None; gameplay.sockets.len()],
            floor: low - 3.0,
            roof: high + 12.0,
            toys: gameplay
                .toys
                .iter()
                .map(|toy| ToyState {
                    state: toy.start,
                    turns: f32::from(toy.start),
                    shown: f32::from(toy.start),
                })
                .collect(),
            worked: vec![0.0; gameplay.fixtures.len()],
            passages,
            marks: vec![STRIKE_PAUSE; gameplay.marks.len()],
            called: vec![false; gameplay.bearers.len()],
            time: 0.0,
            heard: Heard::default(),
        }
    }

    /// Undoes everything this runtime added to the player's collision world.
    pub fn retire(&mut self, walkers: &mut PhysicsWorld) {
        self.open_gate(walkers);
        for id in self.solids.iter_mut().filter_map(Option::take) {
            walkers.remove_body(id);
        }
        for passage in &mut self.passages {
            passage.clear(walkers);
        }
        if let Some(film) = &mut self.film {
            film.retire(walkers);
        }
    }

    /// The world a carried item is kept out of.
    pub fn props(&self) -> &PhysicsWorld {
        &self.props
    }

    /// Whether item `index` is on its way somewhere: thrown, and too fast to take hold of.
    pub fn flies(&self, index: usize) -> bool {
        self.items
            .get(index)
            .is_some_and(|state| match state.place {
                Place::Loose(id) => (self.props.body(id))
                    .is_some_and(|b| !b.sleeping && b.linear_velocity.length() > TOO_FAST),
                _ => false,
            })
    }

    /// Why somebody whose eyes are at `eye` cannot take item `index`, which rides on something.
    pub fn withheld(&self, gameplay: &Gameplay, index: usize, eye: Vec3) -> Option<&'static str> {
        match self.items.get(index)?.place {
            Place::Riding => withheld(gameplay.carrier(index)?, eye),
            _ => None,
        }
    }

    /// Takes item `index` out of the world and into the hands. Returns where it was.
    pub fn pick_up(&mut self, index: usize) -> Option<Pose3> {
        let state = self.items.get_mut(index)?;
        match state.place {
            Place::Loose(body) => {
                self.props.remove_body(body);
            }
            Place::Riding => {}
            Place::Resting { .. } => {
                if let Some(film) = &mut self.film {
                    film.uncradle(index);
                }
            }
            Place::Held | Place::Placed { .. } | Place::Elsewhen | Place::Away | Place::Driven => {
                return None;
            }
        }
        state.place = Place::Held;
        Some(state.pose)
    }

    /// Lets item `index` go at `pose` with the given velocities.
    pub fn release(
        &mut self,
        gameplay: &Gameplay,
        index: usize,
        pose: Pose3,
        linear: Vec3,
        angular: Vec3,
    ) {
        let (Some(state), Some(item)) = (self.items.get_mut(index), gameplay.items.get(index))
        else {
            return;
        };
        let body = loose_body(item, pose)
            .with_velocity(linear)
            .with_angular_velocity(angular);
        state.pose = pose;
        state.still = 0.0;
        state.water = None;
        state.place = Place::Loose(self.props.add_body(body));
    }

    /// Puts every loose thing back where it started, at rest. What is fitted somewhere stays.
    pub fn tidy(&mut self, gameplay: &Gameplay) {
        for (index, (state, item)) in self.items.iter_mut().zip(&gameplay.items).enumerate() {
            state.go_home(item, gameplay.carrier(index).is_some(), &mut self.props);
        }
    }

    /// Fits item `index` into `socket`, making the socket's collider solid for the player.
    pub fn place(
        &mut self,
        gameplay: &Gameplay,
        index: usize,
        socket: usize,
        walkers: &mut PhysicsWorld,
    ) {
        let Some(state) = self.items.get_mut(index) else {
            return;
        };
        if let Place::Loose(body) = state.place {
            self.props.remove_body(body);
        }
        state.place = Place::Placed {
            socket,
            from: state.pose,
            t: 0.0,
        };
        if let (Some(slot), Some(collider)) = (
            self.solids.get_mut(socket),
            gameplay.sockets.get(socket).and_then(|s| s.solid.as_ref()),
        ) && slot.is_none()
        {
            *slot = Some(walkers.add_body(fixed_body(collider)));
            self.props.add_body(fixed_body(collider));
        }
    }

    /// Puts the gate back in the way.
    pub fn shut(&mut self, gameplay: &Gameplay, walkers: &mut PhysicsWorld) {
        if self.gate == Gate::Open {
            self.bars = bar(gameplay, walkers);
            self.stops = bar(gameplay, &mut self.props);
        }
        self.gate = Gate::Closed;
    }

    /// Takes the gate out of the way.
    pub fn open_gate(&mut self, walkers: &mut PhysicsWorld) {
        let treads = self.treads.drain(..).map(|(id, _)| id);
        for id in self.bars.drain(..).chain(treads) {
            walkers.remove_body(id);
        }
        for id in self.stops.drain(..) {
            self.props.remove_body(id);
        }
        self.gate = Gate::Open;
    }

    /// Starts opening the gate, which takes as long as the zone says. Returns whether it was shut.
    pub fn unlock(&mut self, gameplay: &Gameplay) -> bool {
        let shut = self.gate == Gate::Closed;
        if shut {
            self.gate = Gate::Opening(gameplay.opens);
        }
        shut
    }

    /// Whether the gate has begun to open and still stands in the way.
    pub fn opening(&self) -> bool {
        matches!(self.gate, Gate::Opening(_))
    }

    /// Advances an opening gate by `dt`, and lets the player down with the water they tread.
    pub fn attend(&mut self, dt: f32, gameplay: &Gameplay, walkers: &mut PhysicsWorld) {
        for (&(id, rest), tread) in self.treads.iter().zip(&gameplay.treads) {
            let y = rest + self.tide(gameplay, tread.water).1;
            if let Some(body) = walkers.body_mut(id) {
                body.position.y = y;
            }
        }
        if let Gate::Opening(left) = self.gate {
            if left > dt {
                self.gate = Gate::Opening(left - dt);
            } else {
                self.open_gate(walkers);
            }
        }
    }

    /// Starts every effect waiting on `trigger`, again if it is a thing that can happen again.
    pub fn fire(&mut self, gameplay: &Gameplay, trigger: Trigger) {
        let again = matches!(
            trigger,
            Trigger::Struck(_) | Trigger::Used(_) | Trigger::Splash(_)
        );
        for (clock, effect) in self.clocks.iter_mut().zip(&gameplay.effects) {
            if effect.trigger == trigger && !effect.follows_state() && (again || clock.is_none()) {
                *clock = Some(0.0);
            }
        }
        self.call(gameplay, trigger);
    }

    /// Calls whatever comes for `trigger`.
    fn call(&mut self, gameplay: &Gameplay, trigger: Trigger) {
        for (called, carrier) in self.called.iter_mut().zip(&gameplay.bearers) {
            *called |= carrier.calls.contains(&trigger);
        }
    }

    /// Moves what carries things on by `dt`, and what lies on it along.
    fn carry(&mut self, dt: f32, gameplay: &Gameplay) {
        for (called, carrier) in self.called.iter_mut().zip(&gameplay.bearers) {
            let Some(state) = self.items.get_mut(carrier.item) else {
                continue;
            };
            let laden = matches!(state.place, Place::Riding);
            let mut by = carrier.by.borrow_mut();
            by.step(dt, std::mem::take(called), laden);
            let seat = by.seat();
            if laden {
                state.pose = seat;
            }
            self.heard.bear(by.bearing(), seat.position);
        }
    }

    /// Lets the cue `name` be heard at `at`, `gain` loud.
    pub fn call_out(&mut self, name: &'static str, at: Vec3, gain: f32) {
        self.heard.score.note(Cue { name, at, gain });
    }

    /// Uses toy `index`: it moves on to its next state.
    pub fn play(&mut self, gameplay: &Gameplay, index: usize) {
        if let (Some(toy), Some(def)) = (self.toys.get_mut(index), gameplay.toys.get(index)) {
            toy.state = (toy.state + 1) % def.states.max(1);
            toy.turns += 1.0;
            let state = toy.state;
            self.heard.play(def, state);
            if let Some(film) = &mut self.film {
                film.note(None, Some(index));
            }
            self.fire(gameplay, Trigger::Used(index));
            self.call(gameplay, Trigger::Toy { toy: index, state });
        }
    }

    /// The step of a combination that has just come right and is not `done` yet.
    pub fn cracked(&self, gameplay: &Gameplay, done: impl Fn(usize) -> bool) -> Option<usize> {
        let right =
            |&(toy, state): &(usize, u8)| self.toys.get(toy).is_some_and(|t| t.state == state);
        gameplay
            .codes
            .iter()
            .find(|code| !done(code.step) && code.dials.iter().all(right))
            .map(|code| code.step)
    }

    /// Moves the effects that follow a state towards what `signals` says. `done` and `solved`
    /// are the zone's puzzle, and `watching` whether the player can see the change happen: if
    /// not, it has happened already.
    pub fn sense(
        &mut self,
        dt: f32,
        gameplay: &Gameplay,
        signals: &Signals,
        done: impl Fn(usize) -> bool,
        solved: bool,
        watching: bool,
    ) {
        for ((clock, phase), effect) in self
            .clocks
            .iter_mut()
            .zip(&mut self.phases)
            .zip(&gameplay.effects)
            .filter(|(_, effect)| effect.follows_state())
        {
            let holds = |trigger: Trigger| match trigger {
                Trigger::Toy { toy, state } => self.toys.get(toy).is_some_and(|t| t.state == state),
                Trigger::Flag(_) | Trigger::Warm(_) | Trigger::Given(_) | Trigger::Swapped(_) => {
                    (self.film.as_ref()).is_some_and(|film| film.holds(trigger))
                }
                _ => signals.hold(trigger, &done, solved),
            };
            let on = holds(effect.trigger) && effect.also.is_none_or(holds);
            *clock = follow(effect, *clock, on, dt, watching);
            *phase += dt * progress(effect, *clock);
        }
    }

    /// How far along its way water `index` is, `0.0..=1.0`, and how far its surface is above or
    /// below its authored place.
    fn tide(&self, gameplay: &Gameplay, index: usize) -> (f32, f32) {
        let moved = || {
            let effect = gameplay.waters.get(index)?.follows?;
            let clock = *self.clocks.get(effect)?;
            let effect = gameplay.effects.get(effect)?;
            let EffectKind::Move { from, to, .. } = effect.kind else {
                return None;
            };
            let k = progress(effect, clock);
            Some((k, (to.y - from.y) * ease(k)))
        };
        let (way, level) = moved().unwrap_or_default();
        let risen = (self.film.as_ref()).and_then(|film| film.acts.tides.get(index));
        (way, level + risen.copied().unwrap_or_default())
    }

    /// Advances the loose items, the seating of placed ones and the effects by `dt`. `walker`
    /// is the player, if they are in the room.
    pub fn step(&mut self, dt: f32, gameplay: &Gameplay, walker: Option<Walker>) -> Happened {
        let mut happened = Happened::default();
        self.time += dt;
        for since in &mut self.marks {
            *since += dt;
        }
        for toy in &mut self.toys {
            toy.shown += (detent(toy.turns) - toy.shown) * (1.0 - (-dt / DIAL_SECONDS).exp());
        }
        self.carry(dt, gameplay);
        let tides = std::array::from_fn(|water| self.tide(gameplay, water).1);
        let were = std::mem::replace(&mut self.tides, tides);
        for (index, item) in gameplay.items.iter().enumerate() {
            let Some(ItemState {
                place: Place::Loose(id),
                water,
                ..
            }) = self.items.get(index).copied()
            else {
                continue;
            };
            let set = gameplay.film.as_ref();
            let real = self.is_real(index);
            let floor = if real {
                None
            } else {
                self.floor_under(index, id)
            };
            let Some(body) = self.props.body_mut(id) else {
                continue;
            };
            if water.is_some_and(|w| tides.get(w) != were.get(w)) {
                // What floats goes up and down with the water, asleep or not.
                body.wake_up();
            }
            // What has no weight makes way as well.
            if (item.nature.light || !real)
                && let Some(walker) = walker
            {
                float::push(body, item, &walker);
            }
            let (waters, currents) = (&gameplay.waters, &gameplay.currents);
            let mut wading = tides;
            if let (Some(film), Some(set)) = (&self.film, set) {
                film.dry(set, real, &mut wading);
            }
            let wet = float::water(body, item, waters, &wading, currents, dt);
            if let Some(film) = &self.film {
                film.weigh(item, body, real, floor);
            }
            if let (Some(now), None) = (wet, water)
                && body.linear_velocity.y.abs() > 0.8
            {
                happened.splash = Some(now);
                self.heard.splash(body.position);
            }
            self.items[index].water = wet;
        }
        let awake = self.items.iter().any(|s| match s.place {
            Place::Loose(id) => self.props.body(id).is_some_and(|b| !b.sleeping),
            _ => false,
        });
        if awake {
            self.props.step(dt);
        }
        for (index, (state, item)) in self.items.iter_mut().zip(&gameplay.items).enumerate() {
            match &mut state.place {
                Place::Loose(id) => {
                    let Some(body) = self.props.body(*id) else {
                        continue;
                    };
                    let inside = self.floor..self.roof;
                    let lost = body.sleeping
                        && (gameplay.pits.iter())
                            .any(|&(a, b)| within(body.position, a.min(b), a.max(b)));
                    if body.position.is_finite() && inside.contains(&body.position.y) && !lost {
                        state.still += dt;
                        let adrift = item.nature.gravity == 0.0 || state.water.is_some();
                        let bob = if adrift {
                            float::bob(self.time, index, state.still, state.water.is_some())
                        } else {
                            Vec3::ZERO
                        };
                        let pose = Pose3::new(body.position + bob, body.rotation);
                        if !body.sleeping
                            && let Some(mark) = struck(
                                gameplay,
                                item,
                                state.pose.position,
                                pose.position,
                                dt,
                                &self.marks,
                            )
                        {
                            happened.struck = Some(mark);
                        }
                        state.pose = pose;
                    } else {
                        // Out of the world, or of reach: back where it started.
                        state.go_home(item, gameplay.carrier(index).is_some(), &mut self.props);
                        if let (Some(film), Some(set)) = (&mut self.film, &gameplay.film) {
                            film.went_home(set, index);
                            film.settle_years(index, state, &mut self.props);
                        }
                    }
                }
                Place::Held | Place::Riding | Place::Elsewhen | Place::Away | Place::Driven => {}
                Place::Resting { from, t } => {
                    *t += dt;
                    let rest = (self.film.as_ref().zip(gameplay.film.as_ref()))
                        .and_then(|(film, set)| film.rest(set, index));
                    if let Some(rest) = rest {
                        let k = ease(*t / SEAT_SECONDS);
                        state.pose = Pose3::new(
                            from.position.lerp(rest.position, k),
                            from.rotation.slerp(rest.rotation, k),
                        );
                    }
                }
                Place::Placed { socket, from, t } => {
                    *t += dt;
                    if let Some(rest) = gameplay.sockets.get(*socket).map(|s| s.rest) {
                        let k = ease(*t / SEAT_SECONDS);
                        state.pose = Pose3::new(
                            from.position.lerp(rest.position, k),
                            from.rotation.slerp(rest.rotation, k),
                        );
                    }
                }
            }
        }
        for ((clock, phase), effect) in self
            .clocks
            .iter_mut()
            .zip(&mut self.phases)
            .zip(&gameplay.effects)
            .filter(|(_, effect)| !effect.follows_state())
        {
            if let Some(t) = clock {
                *t += dt;
                *phase += dt * progress(effect, Some(*t));
            }
        }
        if let Some(mark) = happened.struck {
            if let Some(since) = self.marks.get_mut(mark) {
                *since = 0.0;
            }
            if let Some(def) = gameplay.marks.get(mark) {
                self.heard.strike(def);
            }
            if let Some(film) = &mut self.film {
                film.note(Some(mark), None);
            }
            self.fire(gameplay, Trigger::Struck(mark));
        }
        if let Some(water) = happened.splash {
            self.fire(gameplay, Trigger::Splash(water));
        }
        let mut heard = self.heard;
        heard.flow(gameplay, |water| self.tide(gameplay, water));
        heard.pour(gameplay, |toy| self.toys.get(toy).map_or(0, |t| t.state));
        self.heard = heard;
        happened
    }

    /// Whether any loose item is still moving.
    #[cfg(test)]
    pub fn busy(&self) -> bool {
        self.items.iter().any(|s| match s.place {
            Place::Loose(id) => self.props.body(id).is_some_and(|b| !b.sleeping),
            Place::Held => true,
            Place::Riding
            | Place::Elsewhen
            | Place::Away
            | Place::Driven
            | Place::Resting { .. } => false,
            Place::Placed { t, .. } => t < SEAT_SECONDS,
        })
    }
}

#[cfg(test)]
#[path = "runtime_tests.rs"]
mod tests;
