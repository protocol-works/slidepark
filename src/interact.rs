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
pub mod fall;
pub mod film;
mod filming;
mod float;
pub mod heard;
mod hint;
pub mod kit;
mod markers;
pub mod runtime;
pub mod spec;
pub mod things;
pub mod viewer;
mod vr;
mod walk;
pub mod wheel;

use relic::prelude::*;

use crate::hud_state::{Chapter, HudState, Phase, PuzzleProgress, STOP_COUNT};
use crate::input::Input;
use crate::interact::film::Story;
use crate::puzzle::{Pondering, Session};
use crate::world::World;
use crate::zone::Zone;

pub use aim::Target;
use carry::Hands;
use effects::Signals;
use heard::Heard;
use runtime::{Kept, ZoneRuntime, wheel_of};
pub use spec::Gameplay;
use spec::{Pose3, Trigger};
pub use vr::{THROWN, VrLeverPreview, VrMechanism, VrUsed};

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
    let mut gameplay = build(&mut zone.scene);
    gameplay.bounds = gameplay.bounds.or(zone.gameplay.bounds);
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
    /// What the hint key has said.
    hints: hint::Hints,
    vr_mode: bool,
    vr_highlights: Vec<NodeId>,
    vr_holding: Option<(usize, f32)>,
    vr_holding_toy: bool,
    vr_lever_preview: Option<VrLeverPreview>,
    vr_goggles_pose: Option<Pose3>,
    vr_exit_requested: Option<usize>,
    vr_found_goggles: bool,
    /// The item in a VR hand.
    vr_held: Option<usize>,
    /// The rooms that are unloaded just now, for when they are back.
    kept: Vec<(usize, Kept)>,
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
            hints: hint::Hints::new(),
            vr_mode: false,
            vr_highlights: Vec::new(),
            vr_holding: None,
            vr_holding_toy: false,
            vr_lever_preview: None,
            vr_goggles_pose: None,
            vr_exit_requested: None,
            vr_found_goggles: false,
            vr_held: None,
            kept: Vec::new(),
            drift: Vec3::ZERO,
            told_weight: false,
        };
        play.reset(world);
        play
    }

    /// Takes everything out of `world` that this game has put into it: the gates and the walls that come and go.
    pub fn retire(&mut self, world: &mut World) {
        for (runtime, loaded) in self.zones.iter_mut().zip(&mut world.zones) {
            if let (Some(runtime), Some(loaded)) = (runtime, loaded) {
                runtime.retire(&mut loaded.physics);
            }
        }
    }

    /// Starts over: see [`Self::new`]. The scene catches up at the next frame.
    pub fn reset(&mut self, world: &mut World) {
        self.retire(world);
        self.session.reset();
        self.signals = Signals::default();
        self.signals_synced = false;
        self.pondering = Pondering::default();
        self.hints = hint::Hints::new();
        self.hands = Hands::Empty;
        self.target = Target::None;
        self.vr_highlights.clear();
        self.vr_holding = None;
        self.vr_holding_toy = false;
        self.vr_lever_preview = None;
        self.vr_goggles_pose = None;
        self.vr_exit_requested = None;
        self.vr_found_goggles = false;
        self.vr_held = None;
        self.kept.clear();
        self.zones = world
            .zones
            .iter_mut()
            .map(|loaded| {
                loaded
                    .as_mut()
                    .map(|l| ZoneRuntime::new(&l.zone.gameplay, &mut l.physics))
            })
            .collect();
        self.hud.hint = None;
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
            self.signals.story,
        );
    }

    /// Whether the puzzle of `zone` is solved, or cannot be told to be because the room is not there.
    pub fn solved(&self, zone: usize, world: &World) -> bool {
        (world.zone(zone)).is_none_or(|loaded| {
            let puzzle = &loaded.zone.gameplay.puzzle;
            self.session.puzzle(zone).solved(puzzle)
        })
    }

    /// Does the steps `done` of the puzzle of `zone`, a room of the film, as if the player had been
    /// there before and is back as far on as `story`.
    pub fn finish_steps(&mut self, zone: usize, done: u8, story: Story, world: &mut World) {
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
        runtime.restore_film(gameplay, self.session.puzzle(zone).mask(), story);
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

    /// Bit mask of the steps done of the puzzle of `zone`.
    pub fn steps(&self, zone: usize) -> u8 {
        self.session.puzzle(zone).mask()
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
            runtime.show_year(gameplay, signals.year());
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
        self.hands = self.hands.off();
        self.target = Target::None;
        self.hud.phase = phase;
        if !place.is_empty() {
            self.hud.zone_name = place;
        }
        self.hud.prompt = None;
        self.hud.reticle = false;
        self.hud.carrying = None;
        self.hints.hush();
        self.hud.hint = None;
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
