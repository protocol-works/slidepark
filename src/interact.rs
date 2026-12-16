//! Interaction: the reticle, picking things up and carrying them, fitting them where they
//! belong, operating fixtures, and the puzzles all of that solves.
//!
//! A zone describes its interactive things as data ([`spec::Gameplay`]). [`Play`] is the one
//! piece of state the game owns: the session's puzzles, each visited zone's
//! [`runtime::ZoneRuntime`], what the player's [`carry::Hands`] are doing, what the reticle is
//! on, and the [`HudState`] the HUD reads. It is stepped with an explicit `dt` and reads no
//! clock, so a scripted run replays exactly.

pub mod carry;
pub mod kit;
pub mod runtime;
pub mod spec;

use relic::physics::PhysicsWorld;
use relic::prelude::*;

use crate::hud_state::{HudState, Phase, Prompt, PuzzleProgress, ZONE_COUNT};
use crate::input::Input;
use crate::player::Player;
use crate::puzzle::{Outcome, Session};
use crate::world::World;
use crate::zone::{Exit, Zone};

use carry::{Grip, Hands, HoldView, REACH};
use runtime::{Place, ZoneRuntime};
pub use spec::Gameplay;
use spec::Trigger;

/// Builds a zone's interactive things. It runs after the zone's light is baked, so nothing
/// it adds is in the lightmap or changes the bake cache; everything it adds is lit by the
/// irradiance volume.
pub type PuzzleBuilder = Box<dyn FnOnce(&mut Scene) -> Gameplay>;

/// Names of the zones on the HUD, by registry index.
const ZONE_NAMES: [&str; ZONE_COUNT] = ["Observatory", "Greenhouse", "Cinema", "Tram depot"];

/// Runs the zone's [`PuzzleBuilder`], if it has one: adds the puzzle's colliders to the zone
/// and puts the scene in its unsolved state. Call it once, after baking and before the
/// collision world is made.
pub fn install(zone: &mut Zone) {
    let Some(build) = zone.puzzle.take() else {
        return;
    };
    let gameplay = build(&mut zone.scene);
    zone.colliders.extend(gameplay.colliders.iter().cloned());
    for effect in &gameplay.effects {
        runtime::apply(&mut zone.scene, &effect.kind, 0.0, 0.0);
    }
    zone.gameplay = gameplay;
}

/// What the reticle is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Target {
    /// Nothing in reach.
    #[default]
    None,
    /// A loose item.
    Item(usize),
    /// A place for an item.
    Socket(usize),
    /// A fixture.
    Fixture(usize),
    /// The zone's exit.
    Exit,
}

/// All gameplay state outside the player's body.
pub struct Play {
    session: Session,
    zones: Vec<Option<ZoneRuntime>>,
    hands: Hands,
    target: Target,
    hud: HudState,
}

impl Play {
    /// A new game in `world`: every puzzle open, every item at home, every gate closed.
    pub fn new(world: &mut World) -> Self {
        let mut play = Self {
            session: Session::default(),
            zones: Vec::new(),
            hands: Hands::Empty,
            target: Target::None,
            hud: HudState {
                title: "SLIDEPARK",
                title_prompt: "Press Enter",
                ..HudState::default()
            },
        };
        play.reset(world);
        play
    }

    /// Starts over: see [`Self::new`]. The scene catches up at the next frame.
    pub fn reset(&mut self, world: &mut World) {
        for (runtime, loaded) in self.zones.iter_mut().zip(&mut world.zones) {
            if let (Some(runtime), Some(loaded)) = (runtime, loaded) {
                runtime.retire(&mut loaded.physics);
            }
        }
        self.session.reset();
        self.hands = Hands::Empty;
        self.target = Target::None;
        self.zones = world
            .zones
            .iter_mut()
            .map(|loaded| {
                loaded
                    .as_mut()
                    .map(|l| ZoneRuntime::new(&l.zone.gameplay, &mut l.physics))
            })
            .collect();
        self.hud.toasts.clear();
        for (index, slot) in self.hud.puzzles.iter_mut().enumerate() {
            *slot = PuzzleProgress {
                zone: zone_name(world, index),
                done: 0,
                total: world
                    .zone(index)
                    .map_or(0, |z| z.zone.gameplay.puzzle.len() as u8),
                solved: false,
            };
        }
    }

    /// Installs a zone built in the background during progressive web boot, initializing its
    /// puzzle runtime and progress strip entry without disturbing already-active zones.
    pub fn install_zone(&mut self, index: usize, loaded: &mut crate::world::LoadedZone) {
        if index >= self.zones.len() {
            self.zones.resize_with(index + 1, || None);
        }
        self.zones[index] = Some(ZoneRuntime::new(
            &loaded.zone.gameplay,
            &mut loaded.physics,
        ));
        if let Some(slot) = self.hud.puzzles.get_mut(index) {
            *slot = PuzzleProgress {
                zone: loaded.name,
                done: 0,
                total: loaded.zone.gameplay.puzzle.len() as u8,
                solved: false,
            };
        }
    }

    /// What the HUD shows.
    pub fn hud(&self) -> &HudState {
        &self.hud
    }

    /// The HUD state, for the parts the game shell fills in.
    pub fn hud_mut(&mut self) -> &mut HudState {
        &mut self.hud
    }

    /// Whether something drawn is highlighted this frame.
    pub fn highlights(&self) -> bool {
        matches!(self.target, Target::Item(_) | Target::Fixture(_))
    }

    /// One tick on foot in `zone`, after the player has moved. Returns `true` when the player
    /// starts the ride: by walking into the open exit or by using it.
    pub fn walk(
        &mut self,
        dt: f32,
        input: &Input,
        zone: usize,
        player: &Player,
        world: &mut World,
    ) -> bool {
        self.hud.age_toasts(dt);
        let (Some(loaded), Some(Some(runtime))) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get_mut(zone),
        ) else {
            return false;
        };
        let gameplay = &loaded.zone.gameplay;
        let exit = loaded.zone.exit;
        let walkers = &mut loaded.physics;
        let view = HoldView {
            eye: player.eye(),
            dir: player.look_dir(),
            yaw: player.yaw,
            velocity: player.velocity,
        };
        let puzzle = self.session.puzzle(zone);
        let solved = self.session.can_ride(zone, &gameplay.puzzle);
        self.target = aim(
            &view,
            gameplay,
            runtime,
            &self.hands,
            walkers,
            &exit,
            |step| puzzle.is_done(step),
        );

        let mut ride = exit.triggered_by(player.feet) && solved;
        let mut complete = None;
        let mut hands = self.hands;
        match &mut hands {
            Hands::Carrying { item, grip } => {
                let item = *item;
                if let Some(def) = gameplay.items.get(item) {
                    grip.step(
                        dt,
                        &view,
                        carry::sweep_radius(def.half),
                        def.hold,
                        runtime.props(),
                    );
                }
                if let Some(state) = runtime.items.get_mut(item) {
                    state.pose = grip.pose();
                }
                let fits = |socket: usize| {
                    gameplay.sockets.get(socket).filter(|s| {
                        s.accepts.contains(&item)
                            && puzzle.blocked(&gameplay.puzzle, s.step).is_none()
                    })
                };
                let mut let_go = input.drop || input.throw;
                if input.interact {
                    match self.target {
                        Target::Socket(socket) => {
                            if let Some(def) = fits(socket) {
                                runtime.place(gameplay, item, socket, walkers);
                                complete = Some(def.step);
                                hands = Hands::Empty;
                            }
                        }
                        Target::Fixture(fixture) => {
                            if let Some(def) = gameplay.fixtures.get(fixture) {
                                if def.hold <= 0.0 {
                                    complete = Some(def.step);
                                } else {
                                    self.hud.push_toast("Your hands are full");
                                }
                            }
                        }
                        Target::Exit if solved => ride = true,
                        Target::Exit => self.hud.push_toast(gameplay.puzzle.locked),
                        // E on nothing puts the thing down.
                        Target::None | Target::Item(_) => let_go = true,
                    }
                }
                if let Hands::Carrying { item, grip } = hands
                    && (let_go || ride)
                {
                    // Nothing comes along on a ride.
                    let (linear, angular) = grip.release(&view, input.throw && !ride);
                    runtime.release(gameplay, item, grip.pose(), linear, angular);
                    hands = Hands::Empty;
                }
            }
            Hands::Using { fixture, held } => {
                let def = gameplay.fixtures.get(*fixture);
                if !input.interact_held || self.target != Target::Fixture(*fixture) {
                    hands = Hands::Empty;
                } else if let Some(def) = def {
                    *held += dt;
                    if *held >= def.hold {
                        complete = Some(def.step);
                        hands = Hands::Empty;
                    }
                }
            }
            Hands::Empty => {
                if input.interact {
                    match self.target {
                        Target::Item(item) => {
                            if let Some(from) = runtime.pick_up(item) {
                                hands = Hands::Carrying {
                                    item,
                                    grip: Grip::take(from),
                                };
                            }
                        }
                        Target::Socket(socket) => {
                            if let Some(def) = gameplay.sockets.get(socket) {
                                self.hud.push_toast(def.missing);
                            }
                        }
                        Target::Fixture(fixture) => {
                            if let Some(def) = gameplay.fixtures.get(fixture) {
                                if let Some(why) = puzzle.blocked(&gameplay.puzzle, def.step) {
                                    self.hud.push_toast(why);
                                } else if def.hold <= 0.0 {
                                    complete = Some(def.step);
                                } else {
                                    hands = Hands::Using { fixture, held: 0.0 };
                                }
                            }
                        }
                        Target::Exit if solved => ride = true,
                        Target::Exit => self.hud.push_toast(gameplay.puzzle.locked),
                        Target::None => {}
                    }
                }
            }
        }
        self.hands = hands;

        if let Some(step) = complete {
            match self.session.complete(zone, &gameplay.puzzle, step) {
                Outcome::Done { solved } => {
                    runtime.fire(gameplay, Trigger::Step(step));
                    if let Some(toast) = gameplay.puzzle.steps.get(step).map(|s| s.toast)
                        && !toast.is_empty()
                    {
                        self.hud.push_toast(toast);
                    }
                    if solved {
                        runtime.fire(gameplay, Trigger::Solved);
                        runtime.open_gate(walkers);
                        if !gameplay.puzzle.solved_toast.is_empty() {
                            self.hud.push_toast(gameplay.puzzle.solved_toast);
                        }
                    }
                }
                Outcome::Blocked(why) => self.hud.push_toast(why),
                Outcome::Nothing => {}
            }
        }
        runtime.step(dt, gameplay);

        // The HUD.
        let puzzle = self.session.puzzle(zone);
        let solved = puzzle.solved(&gameplay.puzzle);
        let carried = self.hands.item();
        self.hud.phase = Phase::Playing;
        self.hud.zone_index = zone;
        self.hud.zone_name = if gameplay.display_name.is_empty() {
            ZONE_NAMES.get(zone).copied().unwrap_or(loaded.name)
        } else {
            gameplay.display_name
        };
        self.hud.objective = puzzle.objective(&gameplay.puzzle);
        self.hud.reticle = true;
        self.hud.carrying = carried.and_then(|i| gameplay.items.get(i)).map(|i| i.name);
        self.hud.prompt = prompt(self.target, gameplay, &self.hands, solved, |step| {
            puzzle.blocked(&gameplay.puzzle, step)
        });
        if let Some(slot) = self.hud.puzzles.get_mut(zone) {
            slot.done = puzzle.count() as u8;
            slot.solved = solved;
        }
        ride
    }

    /// One tick away from the walking game (riding, or climbing into the exit): the HUD
    /// shows no prompt. `place` names where the player is.
    pub fn away(&mut self, dt: f32, phase: Phase, place: &'static str) {
        self.hud.age_toasts(dt);
        self.hands = match self.hands {
            Hands::Using { .. } => Hands::Empty,
            other => other,
        };
        self.target = Target::None;
        self.hud.phase = phase;
        if !place.is_empty() {
            self.hud.zone_name = place;
        }
        self.hud.prompt = None;
        self.hud.reticle = false;
        self.hud.carrying = None;
        if phase == Phase::Riding {
            self.hud.objective = "";
        }
    }

    /// Writes the items, the effects and the highlight of `zone` into its scene. Call once
    /// per drawn frame, after the zone's own animation hook.
    pub fn write(&self, zone: usize, world: &mut World, highlight: bool) {
        let (Some(loaded), Some(Some(runtime))) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get(zone),
        ) else {
            return;
        };
        let zone_ref = &mut loaded.zone;
        let gameplay = &zone_ref.gameplay;
        let scene = &mut zone_ref.scene;
        let holding = match self.hands {
            Hands::Using { fixture, held } => gameplay
                .fixtures
                .get(fixture)
                .map(|f| (fixture, (held / f.hold.max(1e-3)).clamp(0.0, 1.0))),
            _ => None,
        };
        let puzzle = self.session.puzzle(zone);
        runtime.write(scene, gameplay, holding, |step| puzzle.is_done(step));
        let parts: &[NodeId] = match self.target {
            Target::Item(i) if highlight => gameplay.items.get(i).map_or(&[], |i| &i.parts),
            Target::Fixture(f) if highlight => gameplay.fixtures.get(f).map_or(&[], |f| &f.parts),
            _ => &[],
        };
        scene.set_outlined_nodes(parts.iter().copied());
    }
}

/// A puzzle thing the HUD may label in the scene.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Marker {
    /// Where it is, in the zone's coordinates.
    pub at: Vec3,
    /// Its name ("handwheel").
    pub name: &'static str,
    /// What can be done with it ("Pick up", "Turn"), or "Not yet" while its step is blocked.
    pub note: &'static str,
}

impl Play {
    /// Calls `f` with every thing in `zone` still waiting for the player, in authored order:
    /// loose items an open socket takes, then open sockets, then open fixtures. Allocates
    /// nothing.
    pub fn markers(&self, zone: usize, world: &World, mut f: impl FnMut(Marker)) {
        let (Some(loaded), Some(Some(runtime))) = (world.zone(zone), self.zones.get(zone)) else {
            return;
        };
        let gameplay = &loaded.zone.gameplay;
        let puzzle = self.session.puzzle(zone);
        let note = |step: usize, verb: &'static str| {
            if puzzle.blocked(&gameplay.puzzle, step).is_some() {
                "Not yet"
            } else {
                verb
            }
        };
        let wanted = |index: usize| {
            gameplay
                .sockets
                .iter()
                .any(|s| !puzzle.is_done(s.step) && s.accepts.contains(&index))
        };
        for (index, (state, item)) in runtime.items.iter().zip(&gameplay.items).enumerate() {
            if matches!(state.place, Place::Loose(_)) && wanted(index) {
                f(Marker {
                    at: state.pose.position,
                    name: item.name,
                    note: "Pick up",
                });
            }
        }
        for socket in gameplay.sockets.iter().filter(|s| !puzzle.is_done(s.step)) {
            f(Marker {
                at: socket.focus,
                name: socket.name,
                note: note(socket.step, socket.verb),
            });
        }
        for fixture in gameplay.fixtures.iter().filter(|x| !puzzle.is_done(x.step)) {
            f(Marker {
                at: fixture.focus,
                name: fixture.name,
                note: note(fixture.step, fixture.verb),
            });
        }
    }
}

/// The HUD name of the zone at `index`.
fn zone_name(world: &World, index: usize) -> &'static str {
    let custom = world
        .zone(index)
        .map_or("", |z| z.zone.gameplay.display_name);
    if custom.is_empty() {
        ZONE_NAMES.get(index).copied().unwrap_or("")
    } else {
        custom
    }
}

/// What the reticle of `view` is on: the candidate whose pick sphere the view ray passes
/// closest to the middle of, among those in reach and not behind a wall.
fn aim(
    view: &HoldView,
    gameplay: &Gameplay,
    runtime: &ZoneRuntime,
    hands: &Hands,
    walkers: &PhysicsWorld,
    exit: &Exit,
    done: impl Fn(usize) -> bool,
) -> Target {
    let carried = hands.item();
    let mut best = (f32::INFINITY, Target::None);
    let mut consider = |target: Target, centre: Vec3, radius: f32| {
        let to = centre - view.eye;
        let distance = to.length();
        let along = to.dot(view.dir);
        if along <= 0.0 || distance - radius > REACH {
            return;
        }
        let off = (to - view.dir * along).length();
        if off > radius {
            return;
        }
        // Something solid between the eye and the thing?
        let clear = distance - radius - 0.05;
        if clear > 0.0
            && walkers
                .raycast(&Ray::new(view.eye, to), clear, None)
                .is_some()
        {
            return;
        }
        let score = off / radius.max(1e-3) + along * 0.05;
        if score < best.0 {
            best = (score, target);
        }
    };
    if carried.is_none() {
        for (index, (state, item)) in runtime.items.iter().zip(&gameplay.items).enumerate() {
            if matches!(state.place, Place::Loose(_)) {
                let radius = (item.half.length() * 0.9).max(0.2);
                consider(Target::Item(index), state.pose.position, radius);
            }
        }
    }
    for (index, socket) in gameplay.sockets.iter().enumerate() {
        let wanted = carried.is_none_or(|item| socket.accepts.contains(&item));
        if wanted && !done(socket.step) {
            consider(Target::Socket(index), socket.focus, socket.radius);
        }
    }
    for (index, fixture) in gameplay.fixtures.iter().enumerate() {
        if !done(fixture.step) {
            consider(Target::Fixture(index), fixture.focus, fixture.radius);
        }
    }
    if best.1 == Target::None {
        let to = exit.mouth - view.eye;
        if to.length() <= exit.interact_radius && to.normalize_or_zero().dot(view.dir) > 0.6 {
            return Target::Exit;
        }
    }
    best.1
}

/// The prompt for `target`.
fn prompt(
    target: Target,
    gameplay: &Gameplay,
    hands: &Hands,
    solved: bool,
    blocked: impl Fn(usize) -> Option<&'static str>,
) -> Option<Prompt> {
    let offer = |verb, object, reason: Option<&'static str>, hold| Prompt {
        verb,
        object,
        available: reason.is_none(),
        reason: reason.unwrap_or(""),
        hold,
    };
    match target {
        Target::None => None,
        Target::Item(index) => {
            let item = gameplay.items.get(index)?;
            Some(offer("Pick up", item.name, None, 0.0))
        }
        Target::Socket(index) => {
            let socket = gameplay.sockets.get(index)?;
            let reason = if hands.item().is_some_and(|i| socket.accepts.contains(&i)) {
                blocked(socket.step)
            } else {
                Some(socket.missing)
            };
            Some(offer(socket.verb, socket.name, reason, 0.0))
        }
        Target::Fixture(index) => {
            let fixture = gameplay.fixtures.get(index)?;
            let reason = blocked(fixture.step).or_else(|| {
                (hands.item().is_some() && fixture.hold > 0.0).then_some("Your hands are full")
            });
            let hold = match hands {
                Hands::Using { fixture: f, held } if *f == index => {
                    (held / fixture.hold.max(1e-3)).clamp(0.0, 1.0)
                }
                _ => 0.0,
            };
            Some(offer(fixture.verb, fixture.name, reason, hold))
        }
        Target::Exit => {
            let name = if gameplay.exit_name.is_empty() {
                "slide"
            } else {
                gameplay.exit_name
            };
            let reason = (!solved).then_some(gameplay.puzzle.locked);
            Some(offer("Ride", name, reason, 0.0))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::bake::BakeQuality;
    use crate::world::LoadOptions;

    /// Every loose thing in every zone lies where it was put: let go exactly at home, it
    /// neither falls nor rolls away. (Catches an item authored inside a table or in mid-air.)
    #[test]
    fn every_item_rests_where_it_is_authored() {
        for zone in 0..crate::zones::ZONES.len() {
            let mut world = World::load(&LoadOptions {
                quality: BakeQuality::Off,
                cache_dir: std::env::temp_dir().join("slidepark-test-cache"),
                only_zone: Some(zone),
                only_link: None,
                ..LoadOptions::default()
            })
            .expect("the zone builds");
            let mut play = Play::new(&mut world);
            let gameplay = &world.zone(zone).expect("loaded").zone.gameplay;
            let runtime = play.zones[zone].as_mut().expect("a runtime");
            assert!(
                !gameplay.items.is_empty(),
                "zone {zone} has nothing to carry"
            );
            for index in 0..gameplay.items.len() {
                let from = runtime.pick_up(index).expect("loose at the start");
                runtime.release(gameplay, index, from, Vec3::ZERO, Vec3::ZERO);
            }
            for _ in 0..360 {
                runtime.step(1.0 / 120.0, gameplay);
            }
            for (state, item) in runtime.items.iter().zip(&gameplay.items) {
                let drift = (state.pose.position - item.home.position).length();
                let turn = state.pose.rotation.dot(item.home.rotation).abs();
                assert!(
                    drift < 0.08 && turn > 0.98,
                    "zone {zone}: the {} moved {drift:.3} m (turn {turn:.3}) from {:?} to {:?}",
                    item.name,
                    item.home.position,
                    state.pose.position
                );
            }
        }
    }
}
