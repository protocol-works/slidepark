//! Interaction: the reticle, picking things up and carrying them, fitting them where they
//! belong, operating fixtures, and the puzzles all of that solves.
//!
//! A zone describes its interactive things as data ([`spec::Gameplay`]). [`Play`] is the one
//! piece of state the game owns: the session's puzzles, each visited zone's
//! [`runtime::ZoneRuntime`], what the player's [`carry::Hands`] are doing, what the reticle is
//! on, and the [`HudState`] the HUD reads. It is stepped with an explicit `dt` and reads no
//! clock, so a scripted run replays exactly.

mod aim;
pub mod bearer;
mod bodies;
pub mod carry;
pub mod current;
mod draw;
pub mod effects;
pub mod film;
mod filming;
mod float;
pub mod heard;
pub mod kit;
mod markers;
pub mod runtime;
pub mod spec;
pub mod things;
pub mod viewer;
mod vr;
pub mod wheel;

use relic::prelude::*;

use crate::hud_state::{Chapter, HudState, Phase, PuzzleProgress, STOP_COUNT};
use crate::input::Input;
use crate::player::Player;
use crate::puzzle::{Outcome, Pondering, Session};
use crate::world::World;
use crate::zone::Zone;

pub use aim::Target;
use aim::{aim, prompt};
use carry::{Grip, Handle, Hands, HoldView};
use effects::Signals;
use filming::Cover;
use heard::Heard;
use runtime::{Walker, ZoneRuntime, wheel_of};
pub use spec::Gameplay;
use spec::{Pose3, Trigger};
pub use vr::{VrLeverPreview, VrMechanism};
use wheel::Rim;

/// Builds a zone's interactive things. It runs after the zone's light is baked, so nothing
/// it adds is in the lightmap or changes the bake cache; everything it adds is lit by the
/// irradiance volume.
pub type PuzzleBuilder = Box<dyn FnOnce(&mut Scene) -> Gameplay + Send>;

/// Names of the zones on the HUD, by registry index.
const ZONE_NAMES: [&str; STOP_COUNT] = ["Observatory", "Greenhouse", "Cinema", "Tram depot"];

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
        // As the player first finds it, without the goggles.
        let now = effect.trigger.is_today() && effect.also.is_none();
        effects::apply(&mut zone.scene, &effect.kind, f32::from(u8::from(now)), 0.0);
    }
    for part in gameplay.goggles.iter().flat_map(|found| &found.parts) {
        zone.scene.set_visible(*part, false);
    }
    zone.gameplay = gameplay;
}

/// Puts the scene of an installed zone in the state the goggles show on the second lap, for
/// captures of its named shots.
pub fn show_then(zone: &mut Zone) {
    for effect in &zone.gameplay.effects {
        if effect.trigger.is_state() && effect.also.is_none() {
            let on = matches!(
                effect.trigger,
                Trigger::Then | Trigger::Past | Trigger::Astray
            );
            effects::apply(&mut zone.scene, &effect.kind, f32::from(u8::from(on)), 0.0);
        }
    }
}

/// Something the player did that the game has to act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Deed {
    /// Took this way out, by walking into it or by using it.
    Ride(usize),
    /// Found the goggles.
    Goggles,
    /// Found the lens that shows the summer of 1936.
    Lens,
}

/// All gameplay state outside the player's body.
pub struct Play {
    session: Session,
    zones: Vec<Option<ZoneRuntime>>,
    hands: Hands,
    target: Target,
    hud: HudState,
    /// What the game last said about the story and the goggles.
    signals: Signals,
    signals_synced: bool,
    /// How long the player has been looking for the next step.
    pondering: Pondering,
    vr_mode: bool,
    vr_highlights: Vec<NodeId>,
    vr_holding: Option<(usize, f32)>,
    vr_holding_toy: bool,
    vr_lever_preview: Option<VrLeverPreview>,
    vr_goggles_pose: Option<Pose3>,
    vr_exit_requested: Option<usize>,
    vr_found_goggles: bool,
    /// How far a moving floor has carried the player.
    drift: Vec3,
    /// Whether the player knows by now why grey things stay up.
    told_weight: bool,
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
            signals: Signals::default(),
            signals_synced: false,
            pondering: Pondering::default(),
            vr_mode: false,
            vr_highlights: Vec::new(),
            vr_holding: None,
            vr_holding_toy: false,
            vr_lever_preview: None,
            vr_goggles_pose: None,
            vr_exit_requested: None,
            vr_found_goggles: false,
            drift: Vec3::ZERO,
            told_weight: false,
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
        self.signals = Signals::default();
        self.signals_synced = false;
        self.pondering = Pondering::default();
        self.hands = Hands::Empty;
        self.target = Target::None;
        self.vr_highlights.clear();
        self.vr_holding = None;
        self.vr_holding_toy = false;
        self.vr_lever_preview = None;
        self.vr_goggles_pose = None;
        self.vr_exit_requested = None;
        self.vr_found_goggles = false;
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

    /// Solves the puzzle of `zone` as if the player had long been through it.
    pub fn finish(&mut self, zone: usize, world: &mut World) {
        let (Some(loaded), Some(Some(runtime))) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get_mut(zone),
        ) else {
            return;
        };
        let gameplay = &loaded.zone.gameplay;
        for (index, socket) in gameplay.sockets.iter().enumerate() {
            if let Some(item) = socket.accepts.first() {
                runtime.place(gameplay, *item, index, &mut loaded.physics);
            }
        }
        for step in 0..gameplay.puzzle.len() {
            self.session.complete(zone, &gameplay.puzzle, step);
            runtime.fire(gameplay, Trigger::Step(step));
        }
        runtime.fire(gameplay, Trigger::Solved);
        runtime.open_gate(&mut loaded.physics);
        runtime.restore_film(
            gameplay,
            self.session.puzzle(zone).mask(),
            self.signals.story.reels,
        );
    }

    /// Does the steps `done` of the puzzle of `zone`, a room of the film, as if the player had been
    /// there before and is back with `reels` reels.
    pub fn finish_steps(&mut self, zone: usize, done: u8, reels: u8, world: &mut World) {
        let (Some(loaded), Some(Some(runtime))) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get_mut(zone),
        ) else {
            return;
        };
        let gameplay = &loaded.zone.gameplay;
        for step in (0..gameplay.puzzle.len()).filter(|step| done & (1 << step) != 0) {
            self.session.complete(zone, &gameplay.puzzle, step);
            runtime.fire(gameplay, Trigger::Step(step));
        }
        runtime.restore_film(gameplay, self.session.puzzle(zone).mask(), reels);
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
        if self.vr_mode {
            !self.vr_highlights.is_empty()
        } else {
            matches!(
                self.target,
                Target::Item(_)
                    | Target::Fixture(_)
                    | Target::Toy(_)
                    | Target::Mark(_)
                    | Target::Goggles
                    | Target::Spot(_)
                    | Target::Cradle(_)
            )
        }
    }

    /// The item in the player's hands, an index into the items of the zone they are in.
    pub fn held(&self) -> Option<usize> {
        self.hands.item()
    }

    /// What the loose things of `zone` have been heard to do.
    pub fn heard(&self, zone: usize) -> Heard {
        self.zones
            .get(zone)
            .and_then(Option::as_ref)
            .map_or_else(Heard::default, |runtime| runtime.heard)
    }

    /// How many steps of the puzzle of `zone` are done, and whether the way out is open or opening.
    pub fn progress(&self, zone: usize, gameplay: &Gameplay) -> (usize, bool) {
        let puzzle = self.session.puzzle(zone);
        let way = (self.zones.get(zone).and_then(Option::as_ref)).and_then(ZoneRuntime::way);
        let open =
            way.unwrap_or_else(|| puzzle.solved(&gameplay.puzzle)) && self.bar(gameplay).is_none();
        (puzzle.count(), open)
    }

    /// What the way out of a room says while the story keeps it shut.
    fn bar(&self, gameplay: &Gameplay) -> Option<&'static str> {
        let found = gameplay.goggles.as_ref().map(|found| found.locked);
        (found.filter(|_| self.signals.waiting()))
            .or(gameplay.last_look.filter(|_| self.signals.last_look))
            .map(|line| match self.signals.story.chapter {
                // The look has been had, and what it was for is on its way.
                Chapter::Farewell => "Not yet. There is something in the air",
                _ => line,
            })
    }

    /// Tells every zone about the story and the goggles. Where the player is `watching` things
    /// change before their eyes; everywhere else they have changed already.
    pub fn sense(&mut self, dt: f32, signals: Signals, world: &World, watching: usize) {
        let sync_all = !self.signals_synced || signals != self.signals;
        self.signals_synced = true;
        self.signals = signals;
        for (zone, runtime) in self.zones.iter_mut().enumerate() {
            if zone != watching && !sync_all {
                continue;
            }
            let (Some(runtime), Some(loaded)) = (runtime, world.zone(zone)) else {
                continue;
            };
            let gameplay = &loaded.zone.gameplay;
            let puzzle = self.session.puzzle(zone);
            runtime.show_film(gameplay, signals.film);
            // Only the room that the last look is had in is shut for it.
            let signals = Signals {
                last_look: signals.last_look && gameplay.last_look.is_some(),
                ..signals
            };
            runtime.sense(
                dt,
                gameplay,
                &signals,
                |step| puzzle.is_done(step),
                puzzle.solved(&gameplay.puzzle),
                zone == watching,
            );
        }
    }

    /// The player has left `zone`, and it is out of sight: a room that tidies itself does.
    pub fn left(&mut self, zone: usize, world: &World) {
        if let (Some(Some(runtime)), Some(loaded)) = (self.zones.get_mut(zone), world.zone(zone))
            && loaded.zone.gameplay.tidies
        {
            runtime.tidy(&loaded.zone.gameplay);
        }
    }

    /// Keeps the loose things of `zone` moving while the player is on the way in or out of it.
    pub fn coast(&mut self, dt: f32, zone: usize, world: &World) {
        if let (Some(Some(runtime)), Some(loaded)) = (self.zones.get_mut(zone), world.zone(zone)) {
            let done = self.session.puzzle(zone).mask();
            runtime.roll(dt, &loaded.zone.gameplay, None, done, self.signals.story);
            runtime.step(dt, &loaded.zone.gameplay, None);
        }
    }

    /// One tick on foot in `zone`, after the player has moved. Returns what the player did that
    /// is the game's to act on.
    pub fn walk(
        &mut self,
        dt: f32,
        input: &Input,
        zone: usize,
        player: &Player,
        world: &mut World,
    ) -> Option<Deed> {
        self.hud.age_toasts(dt);
        let bar = self.bar(&world.zone(zone)?.zone.gameplay);
        let (Some(loaded), Some(Some(runtime))) = (
            world.zones.get_mut(zone).and_then(Option::as_mut),
            self.zones.get_mut(zone),
        ) else {
            return None;
        };
        let gameplay = &loaded.zone.gameplay;
        let waiting = gameplay.goggles.as_ref();
        let waiting = waiting.filter(|_| self.signals.waiting());
        let exits = &loaded.zone.exits;
        let walkers = &mut loaded.physics;
        let view = HoldView {
            eye: player.eye(),
            dir: player.look_dir(),
            yaw: player.yaw,
            velocity: player.velocity,
        };
        let puzzle = self.session.puzzle(zone);
        if puzzle.solved(&gameplay.puzzle) {
            if bar.is_some() {
                runtime.shut(gameplay, walkers);
            } else if runtime.unlock(gameplay)
                && !self.signals.home
                && !gameplay.puzzle.solved_toast.is_empty()
            {
                // Not over the last card.
                self.hud.push_toast(gameplay.puzzle.solved_toast);
            }
        }
        let shut = runtime.film.as_ref().and_then(|film| film.acts.shut);
        let locked = bar.or(shut).unwrap_or(gameplay.puzzle.locked);
        let way = runtime.way();
        let solved = way.unwrap_or_else(|| self.session.can_ride(zone, &gameplay.puzzle))
            && bar.is_none()
            && !runtime.opening();
        self.target = match self.hands {
            // A hand on a wheel stays on it: the head does not turn while it does.
            Hands::Using { what, .. } if wheel_of(gameplay, what).is_some() => what.into(),
            // Nothing else is in the way of a thing that is being held up.
            Hands::Covering { .. } => Target::None,
            _ => aim(
                &view,
                gameplay,
                runtime,
                &self.hands,
                walkers,
                exits,
                waiting.is_some(),
                solved,
                |step| puzzle.is_done(step),
            ),
        };
        let mut found = false;

        let mut ride = exits
            .iter()
            .position(|exit| solved && exit.triggered_by(player.feet))
            .or_else(|| {
                self.vr_exit_requested
                    .take()
                    .filter(|&index| solved && index < exits.len())
            });
        self.vr_exit_requested = None;
        let mut complete = None;
        let mut hands = self.hands;
        if input.drop || input.throw || ride.is_some() {
            hands = hands.lowered();
        }
        match &mut hands {
            Hands::Covering {
                item,
                grip,
                swap,
                t,
            } => {
                let (item, index) = (*item, *swap);
                *t += dt;
                let def = gameplay.items.get(item);
                let half = def.map_or(Vec3::splat(0.1), |def| def.half);
                match filming::cover(runtime, gameplay, (index, item), half, &view, *t) {
                    Cover::Rises(at, out) => {
                        let radius = carry::sweep_radius(half);
                        let hold = def.map_or(Quat::IDENTITY, |def| def.hold);
                        grip.cover(dt, &view, (at, out), radius, hold, runtime.props());
                        if let Some(state) = runtime.items.get_mut(item) {
                            state.pose = grip.pose();
                        }
                    }
                    Cover::Covers => {
                        let target = Target::Swap(index);
                        let done = filming::work(runtime, gameplay, puzzle, target, item);
                        complete = done.step;
                        // The other one comes down into the hand from there.
                        let grip = *grip;
                        hands = match done.holds {
                            Some(Some(item)) => Hands::Carrying { item, grip },
                            _ => hands.lowered(),
                        };
                        runtime.call_out("lookalikes-cut", grip.pose().position, 0.8);
                    }
                    Cover::Lowered => hands = hands.lowered(),
                }
            }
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
                let (mut let_go, mut throw) = (input.drop, input.throw);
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
                        Target::Toy(toy) => runtime.play(gameplay, toy),
                        Target::Goggles => found = true,
                        Target::Mark(_) => throw = true,
                        Target::Exit(exit) if solved => ride = Some(exit),
                        Target::Exit(_) => self.hud.push_toast(locked),
                        Target::Swap(swap) => {
                            match filming::mismatch(runtime, gameplay, puzzle, swap, item) {
                                Some(why) => self.hud.push_toast(why),
                                None => {
                                    let (grip, t) = (*grip, 0.0);
                                    runtime.call_out("held-up", grip.pose().position, 0.5);
                                    hands = Hands::Covering {
                                        item,
                                        grip,
                                        swap,
                                        t,
                                    };
                                }
                            }
                        }
                        Target::Item(_) | Target::Spot(_) | Target::Cradle(_) => {
                            let done = filming::work(runtime, gameplay, puzzle, self.target, item);
                            if let Some(why) = done.why {
                                self.hud.push_toast(why);
                            }
                            complete = done.step;
                            if done.holds == Some(None) {
                                hands = Hands::Empty;
                            }
                        }
                        Target::Remark(_) => {
                            if let Some(remark) = filming::remark(runtime, gameplay, self.target) {
                                self.hud.push_toast(remark.says);
                            }
                        }
                        // E on nothing puts the thing down.
                        Target::None | Target::Trace(_) => let_go = true,
                    }
                }
                let_go |= throw;
                if let Hands::Carrying { item, grip } = hands
                    && (let_go || ride.is_some())
                {
                    // Nothing comes along on a ride.
                    let throw = throw && ride.is_none();
                    let (mut linear, mut angular) = grip.release(&view, throw);
                    if let (true, Some(def)) = (throw, gameplay.items.get(item)) {
                        // A ring or a board leaves the hand spinning flat.
                        angular = float::spin(def, grip.pose().rotation).unwrap_or(angular);
                    }
                    if let (true, Target::Mark(mark)) = (throw, self.target)
                        && let (Some(mark), Some(def)) =
                            (gameplay.marks.get(mark), gameplay.items.get(item))
                    {
                        // Aimed at something: the arm finds the arc.
                        let from = grip.pose().position;
                        linear = float::lob(from, mark.centre, def.nature.gravity);
                    }
                    runtime.release(gameplay, item, grip.pose(), linear, angular);
                    hands = Hands::Empty;
                    if !self.told_weight && !runtime.is_real(item) {
                        self.told_weight = true;
                        self.hud.push_toast(filming::WEIGHTLESS);
                    }
                }
            }
            Hands::Using { what, rim, turned } => {
                let what = *what;
                if !input.interact_held || self.target != what.into() {
                    match (what, wheel_of(gameplay, what)) {
                        // Hardly touched: a press.
                        (Handle::Toy(toy), Some(wheel)) if *turned < 0.2 * wheel.travel.abs() => {
                            runtime.settle(toy);
                            runtime.play(gameplay, toy);
                        }
                        (Handle::Toy(toy), _) => runtime.settle(toy),
                        (Handle::Fixture(_), _) => {}
                    }
                    hands = Hands::Empty;
                } else {
                    let drag = Vec2::new(-input.look_yaw, input.look_pitch);
                    let worked = runtime.work(dt, gameplay, what, rim, drag);
                    *turned += worked.turned.abs();
                    if let (true, Handle::Fixture(fixture)) = (worked.done, what) {
                        complete = gameplay.fixtures.get(fixture).map(|def| def.step);
                        hands = Hands::Spent;
                    }
                }
            }
            Hands::Spent => {
                if !input.interact_held {
                    hands = Hands::Empty;
                }
            }
            Hands::Empty => {
                if input.interact {
                    match self.target {
                        Target::Item(item) => {
                            if let Some(why) = runtime.withheld(gameplay, item, view.eye) {
                                self.hud.push_toast(why);
                            } else if let Some(from) = runtime.pick_up(item) {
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
                                    hands = Hands::Using {
                                        what: Handle::Fixture(fixture),
                                        rim: Rim::on_wheel(),
                                        turned: 0.0,
                                    };
                                }
                            }
                        }
                        Target::Toy(toy) => {
                            if gameplay.toys.get(toy).is_some_and(|t| t.wheel.is_some()) {
                                hands = Hands::Using {
                                    what: Handle::Toy(toy),
                                    rim: Rim::on_dial(),
                                    turned: 0.0,
                                };
                            } else {
                                runtime.play(gameplay, toy);
                            }
                        }
                        Target::Goggles => found = true,
                        Target::Exit(exit) if solved => ride = Some(exit),
                        Target::Exit(_) => self.hud.push_toast(locked),
                        Target::None
                        | Target::Mark(_)
                        | Target::Spot(_)
                        | Target::Cradle(_)
                        | Target::Swap(_)
                        | Target::Trace(_)
                        | Target::Remark(_) => {}
                    }
                }
            }
        }
        self.hands = hands;
        if let Some((fixture, progress)) = self.vr_holding {
            runtime.set_worked(gameplay, fixture, progress);
        }
        let held_handle = self
            .vr_holding
            .map(|(fixture, _)| Handle::Fixture(fixture))
            .or_else(|| self.hands.on());
        runtime.relax(dt, gameplay, held_handle);
        runtime.pass(gameplay, walkers, self.signals.then, player.feet);

        let walker = Walker {
            feet: player.feet,
            velocity: player.velocity,
        };
        let eyes = Some((walker, view.eye, view.dir));
        runtime.roll(dt, gameplay, eyes, puzzle.mask(), self.signals.story);
        let (made, said) =
            (runtime.film.as_ref()).map_or((0, None), |film| (film.acts.steps, film.acts.toast));
        if let Some(said) = said {
            self.hud.push_toast(said);
        }
        let happened = runtime.step(dt, gameplay, Some(walker));
        let complete = complete
            .or_else(|| gameplay.marks.get(happened.struck?)?.step)
            .or_else(|| {
                // A combination is right once the last of it is let go, not in passing.
                let settled = self.hands.on().is_none() && !self.vr_holding_toy;
                settled.then(|| runtime.cracked(gameplay, |step| puzzle.is_done(step)))?
            });
        let made = (0..8).filter(|step| made & (1 << step) != 0);
        for step in complete.into_iter().chain(made) {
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
                        runtime.unlock(gameplay);
                        if !gameplay.puzzle.solved_toast.is_empty() {
                            self.hud.push_toast(gameplay.puzzle.solved_toast);
                        }
                    }
                }
                Outcome::Blocked(why) => self.hud.push_toast(why),
                Outcome::Nothing => {}
            }
        }
        runtime.attend(dt, gameplay, walkers);
        self.drift += runtime.carry_walker(gameplay, walkers, player.feet);
        // The goggles take the lens, once; what it came in stays in the hand, and comes along.
        let searching = self.signals.story.chapter != Chapter::Summer;
        let lens = runtime.lens(gameplay).filter(|_| searching);

        // The HUD.
        let puzzle = self.session.puzzle(zone);
        let solved = puzzle.solved(&gameplay.puzzle);
        let patience = puzzle.patience(&gameplay.puzzle);
        let stuck = self.pondering.step(dt, zone, puzzle.count(), patience);
        let carried = self.hands.item();
        self.hud.phase = Phase::Playing;
        self.hud.zone_index = zone;
        self.hud.zone_name = if gameplay.display_name.is_empty() {
            ZONE_NAMES.get(zone).copied().unwrap_or(loaded.name)
        } else {
            gameplay.display_name
        };
        self.hud.objective = match waiting {
            Some(found) if solved => found.objective,
            _ => (runtime.film.as_ref())
                .and_then(|film| film.acts.objective)
                .unwrap_or_else(|| puzzle.objective(&gameplay.puzzle, stuck)),
        };
        self.hud.reticle = true;
        let then = self.signals.then;
        let gives =
            (runtime.film.as_ref().zip(carried)).is_some_and(|(film, held)| film.has_colour(held));
        let carried = carried.and_then(|i| gameplay.items.get(i));
        self.hud.carrying = carried.map(|i| gameplay.called(i.name, then));
        let open = way.unwrap_or(solved) && bar.is_none() && !runtime.opening();
        self.hud.prompt = prompt(
            self.target,
            gameplay,
            &self.hands,
            gives,
            runtime
                .film
                .as_ref()
                .is_some_and(|film| film.year() == film::Year::Film),
            open,
            locked,
            |step| puzzle.blocked(&gameplay.puzzle, step),
            |item| runtime.withheld(gameplay, item, view.eye),
            |fixture| runtime.worked(fixture),
            |target, held| match target {
                Target::Spot(spot) => filming::refusal(runtime, gameplay, puzzle, spot, held),
                Target::Swap(swap) => filming::mismatch(runtime, gameplay, puzzle, swap, held),
                _ => None,
            },
        );
        if let Some(remark) = filming::remark(runtime, gameplay, self.target)
            && (carried.is_none() || matches!(self.target, Target::Remark(_)))
        {
            self.hud.prompt = Some(remark.prompt());
        }
        if let Some(prompt) = &mut self.hud.prompt {
            prompt.object = gameplay.called(prompt.object, then);
            let comes_in = gameplay.film.as_ref().and_then(|film| film.lens);
            if searching && comes_in.is_some_and(|item| self.target == Target::Item(item)) {
                prompt.object = "lens";
            }
        }
        if let Some(slot) = self.hud.puzzles.get_mut(zone) {
            slot.done = puzzle.count() as u8;
            slot.solved = solved;
        }
        if found || std::mem::take(&mut self.vr_found_goggles) {
            return Some(Deed::Goggles);
        }
        if lens.is_some() {
            return Some(Deed::Lens);
        }
        ride.map(Deed::Ride)
    }

    /// What is left of the player's `input` for the body, in the room they are in, while the hands
    /// have the rest: on the rim of a wheel it is the hand that goes round, not the head, and the
    /// feet stand still.
    pub fn body(&self, input: &Input, zone: usize, world: &World) -> Input {
        let busy = match self.hands {
            Hands::Spent => true,
            Hands::Using { what, .. } => world
                .zone(zone)
                .is_some_and(|loaded| wheel_of(&loaded.zone.gameplay, what).is_some()),
            Hands::Empty | Hands::Carrying { .. } | Hands::Covering { .. } => false,
        };
        if busy && input.interact_held {
            Input {
                interact_held: true,
                ..Input::default()
            }
        } else {
            *input
        }
    }

    /// Whether the player stands in a wall of `zone` that is only open through the goggles.
    pub fn in_passage(&self, zone: usize, feet: Vec3) -> bool {
        let runtime = self.zones.get(zone).and_then(Option::as_ref);
        runtime.is_some_and(|runtime| runtime.in_passage(feet))
    }

    /// One tick away from the walking game (riding, or climbing into the exit): the HUD
    /// shows no prompt. `place` names where the player is.
    pub fn away(&mut self, dt: f32, phase: Phase, place: &'static str) {
        self.hud.age_toasts(dt);
        self.hands = match self.hands {
            Hands::Using { .. } | Hands::Spent => Hands::Empty,
            other => other.lowered(),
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

#[cfg(test)]
#[path = "interact/play_tests.rs"]
mod tests;
