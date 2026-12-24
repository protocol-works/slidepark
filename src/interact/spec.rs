//! What a zone tells the game about its interactive things: loose items, the places that take
//! them, fixtures to operate, the effects these have on the scene, and the puzzle they add up
//! to. A zone's `puzzle.rs` builds one [`Gameplay`] and stores it in `Zone::gameplay`.
//!
//! Everything here is data. The behaviour lives in the rest of [`crate::interact`].

use relic::prelude::*;

use super::bearer::Carrier;
use super::current::Current;
use super::film::FilmSet;
use super::wheel::Wheel;
use crate::puzzle::PuzzleDef;
use crate::script::Step;
use crate::zone::Collider;

mod effect;

pub use effect::{Effect, EffectKind, Trigger};

/// A position and an orientation.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose3 {
    /// World-space position.
    pub position: Vec3,
    /// World-space orientation.
    pub rotation: Quat,
}

impl Pose3 {
    /// A pose at `position` turned by `rotation`.
    pub const fn new(position: Vec3, rotation: Quat) -> Self {
        Self { position, rotation }
    }
}

/// Something the player can pick up, carry, drop and throw.
#[derive(Clone, Debug)]
pub struct Item {
    /// Lower-case name for prompts ("handwheel").
    pub name: &'static str,
    /// The meshes of the item. All are modelled around the item's centre and share one
    /// transform, which the game drives.
    pub parts: Vec<NodeId>,
    /// Half extents of its collision box, along its own axes.
    pub half: Vec3,
    /// Where it lies when the game starts, and where it returns if it leaves the world.
    pub home: Pose3,
    /// Mass in kilograms.
    pub mass: f32,
    /// Its orientation while carried, relative to the player's heading.
    pub hold: Quat,
    /// How it behaves when nothing holds it.
    pub nature: Nature,
}

/// How a loose [`Item`] behaves as a body.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    /// Which way and how hard it falls, in multiples of gravity: `1.0` falls, `0.0` hangs in the
    /// air and drifts, `-1.0` falls upwards.
    pub gravity: f32,
    /// A ball of radius `half.x` rather than a box: it rolls.
    pub ball: bool,
    /// How much of its speed it keeps off a hard surface, `0.0..1.0`.
    pub bounce: f32,
    /// Its density relative to water: below `1.0` it floats with that share of it submerged.
    pub density: f32,
    /// Light enough that walking into it pushes it along.
    pub light: bool,
    /// Heavier at the bottom: afloat it always comes upright, its own `+Y` up. Without a keel a
    /// thing floats on its broad side, whichever way up.
    pub keel: bool,
}

impl Nature {
    /// Falls, lands with a knock and stays put.
    pub const PLAIN: Self = Self {
        gravity: 1.0,
        ball: false,
        bounce: 0.12,
        density: 2.0,
        light: false,
        keel: false,
    };
    /// A ball full of air: rolls, bounces, floats high and can be kicked.
    pub const BALL: Self = Self {
        gravity: 1.0,
        ball: true,
        bounce: 0.72,
        density: 0.12,
        light: true,
        keel: false,
    };
    /// Hangs in the air where it is put and drifts when it is pushed.
    pub const HOVERS: Self = Self {
        gravity: 0.0,
        ball: false,
        bounce: 0.45,
        density: 0.5,
        light: true,
        keel: false,
    };
    /// Falls upwards and comes to rest under the ceiling.
    pub const RISES: Self = Self {
        gravity: -1.0,
        ..Self::PLAIN
    };

    /// Sets the density relative to water.
    pub const fn with_density(mut self, density: f32) -> Self {
        self.density = density;
        self
    }

    /// Sets how much speed is kept off a hard surface.
    pub const fn with_bounce(mut self, bounce: f32) -> Self {
        self.bounce = bounce;
        self
    }

    /// Sets the pull of gravity, in multiples of it.
    pub const fn with_gravity(mut self, gravity: f32) -> Self {
        self.gravity = gravity;
        self
    }

    /// Heavier at the bottom, so that it floats upright.
    pub const fn with_keel(mut self) -> Self {
        self.keel = true;
        self
    }

    /// Walking into it pushes it along.
    pub const fn kicked(mut self) -> Self {
        self.light = true;
        self
    }
}

impl Default for Nature {
    fn default() -> Self {
        Self::PLAIN
    }
}

/// A body of water that loose things float in. The player wades or swims by the colliders.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Water {
    /// Lowest corner of the box it fills.
    pub min: Vec3,
    /// Highest corner.
    pub max: Vec3,
    /// It lies on the ceiling: its surface is the underside, and things bob on that.
    pub flipped: bool,
    /// Index into [`Gameplay::effects`] of the [`EffectKind::Move`] that raises and lowers its
    /// surface, if it moves.
    pub follows: Option<usize>,
}

/// A floor for the player alone, at the depth they tread water in: things sink through it.
#[derive(Clone, Debug)]
pub struct Tread {
    /// The floor while the water stands at its authored height.
    pub floor: Collider,
    /// Index into [`Gameplay::waters`] of the water it sinks with.
    pub water: usize,
}

/// Something to throw things at: a bell, a tin duck, a sign on one hinge.
#[derive(Clone, Debug)]
pub struct Mark {
    /// Lower-case name for prompts ("bell").
    pub name: &'static str,
    /// Centre of the sphere that has to be hit.
    pub centre: Vec3,
    /// Its radius.
    pub radius: f32,
    /// The puzzle step that a hit completes, if it is part of the puzzle.
    pub step: Option<usize>,
    /// Meshes outlined while the player takes aim.
    pub parts: Vec<NodeId>,
}

/// Something to play with that settles into one of a few states: a tap, a light switch, a dial
/// with numbers, a bell push. It completes no step by itself; see [`Code`].
#[derive(Clone, Debug)]
pub struct Toy {
    /// Lower-case name for prompts ("dial").
    pub name: &'static str,
    /// What using it is called ("Turn").
    pub verb: &'static str,
    /// Centre of the sphere the reticle must be on.
    pub focus: Vec3,
    /// Radius of that sphere.
    pub radius: f32,
    /// Meshes outlined while the reticle is on it.
    pub parts: Vec<NodeId>,
    /// How many states a use steps through, in a ring. `1` is a push button, or with a
    /// [`Self::wheel`] a large wheel that runs freely: see [`Self::runs_free`].
    pub states: u8,
    /// The state it starts in.
    pub start: u8,
    /// How it is turned by hand, if it is a wheel or a knob. A short press still moves it on by one
    /// state, and wherever it is let go it settles in the nearest.
    pub wheel: Option<Wheel>,
}

impl Toy {
    /// Whether it is a wheel without states: it goes round as far as the hand turns it, runs on for a
    /// moment when it is let go, and stays there. What that means is up to the room's machine, by
    /// [`super::runtime::ToyState::turns`].
    pub const fn runs_free(&self) -> bool {
        self.states == 1 && self.wheel.is_some()
    }
}

/// A combination: the step is completed once every listed toy is in the given state.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Code {
    /// `(index into [`Gameplay::toys`], state)`.
    pub dials: Vec<(usize, u8)>,
    /// The puzzle step it completes.
    pub step: usize,
}

/// Where the then-and-now goggles lie until the player has them.
#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    /// Their meshes, shown only while they wait there.
    pub parts: Vec<NodeId>,
    /// Centre of the sphere the reticle must be on.
    pub focus: Vec3,
    /// Radius of that sphere.
    pub radius: f32,
    /// The HUD's objective while they lie there. The way out is shut again until they are taken:
    /// [`Gameplay::gate`] stands in it, and what [`Trigger::Unbarred`] holds up comes down.
    pub objective: &'static str,
    /// What the way out says in the meantime.
    pub locked: &'static str,
}

/// A place that takes one particular [`Item`].
#[derive(Clone, Debug)]
pub struct Socket {
    /// Lower-case name for prompts ("valve").
    pub name: &'static str,
    /// What putting the item here is called ("Fit").
    pub verb: &'static str,
    /// Indices into [`Gameplay::items`] of the items it takes (any one of them).
    pub accepts: &'static [usize],
    /// Where the item sits once placed.
    pub rest: Pose3,
    /// Centre of the sphere the reticle must be on.
    pub focus: Vec3,
    /// Radius of that sphere.
    pub radius: f32,
    /// The puzzle step that placing the item completes.
    pub step: usize,
    /// The prompt's reason when the player is not carrying the item ("It needs a handwheel").
    pub missing: &'static str,
    /// A collider that becomes solid once the item is placed (a plank to walk on).
    pub solid: Option<Collider>,
}

/// Something fixed that the player operates: a valve wheel, a lever, a switch.
#[derive(Clone, Debug)]
pub struct Fixture {
    /// Lower-case name for prompts ("valve").
    pub name: &'static str,
    /// What operating it is called ("Turn").
    pub verb: &'static str,
    /// Centre of the sphere the reticle must be on.
    pub focus: Vec3,
    /// Radius of that sphere.
    pub radius: f32,
    /// The puzzle step that operating it completes.
    pub step: usize,
    /// Seconds the interact key must be held; `0.0` for a single press.
    pub hold: f32,
    /// How it is turned by hand, if it is a wheel or a crank: `hold` is then the time the key
    /// alone takes, and a hand that goes round is quicker. What has been done stays done as far as
    /// the wheel lets it.
    pub wheel: Option<Wheel>,
    /// Meshes outlined while the reticle is on it.
    pub parts: Vec<NodeId>,
}

impl Gameplay {
    /// What the thing called `name` today is called, through the goggles if `then`.
    pub fn called(&self, name: &'static str, then: bool) -> &'static str {
        let other = self.then_names.iter().find(|(now, _)| then && *now == name);
        other.map_or(name, |(_, then)| then)
    }

    /// Whether an effect says when `node` is shown.
    pub fn shows(&self, node: NodeId) -> bool {
        self.effects
            .iter()
            .any(|effect| matches!(effect.kind, EffectKind::Show(shown) if shown == node))
    }

    /// The meshes that the game moves about: what is carried, operated or hit, and what effects
    /// turn and shift.
    pub fn moving(&self) -> Vec<NodeId> {
        let moved = self.effects.iter().filter_map(|effect| match effect.kind {
            EffectKind::Move { node, .. }
            | EffectKind::Turn { node, .. }
            | EffectKind::Scale { node, .. }
            | EffectKind::Swing { node, .. }
            | EffectKind::Dial { node, .. } => Some(node),
            _ => None,
        });
        let parts = (self.items.iter().map(|i| &i.parts))
            .chain(self.fixtures.iter().map(|f| &f.parts))
            .chain(self.toys.iter().map(|t| &t.parts))
            .chain(self.marks.iter().map(|m| &m.parts));
        moved.chain(parts.flatten().copied()).collect()
    }
}

/// The title moment of the zone the game opens in.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TitleSpot {
    /// Centre of the floating logo.
    pub logo: Vec3,
    /// Unit horizontal direction the logo faces; the title camera drifts on that side.
    pub facing: Vec3,
    /// How far from the logo the title camera drifts, horizontally.
    pub distance: f32,
    /// Height of the title camera.
    pub eye_height: f32,
}

/// Everything interactive in one zone.
#[derive(Clone, Debug, Default)]
pub struct Gameplay {
    /// The zone's name on the HUD ("Observatory"). Empty falls back to the registry name.
    pub display_name: &'static str,
    /// What the exit is called in prompts ("slide", "tram").
    pub exit_name: &'static str,
    /// Loose things.
    pub items: Vec<Item>,
    /// What things go by through the goggles, where that is something else: today's name and
    /// the one of August 1988.
    pub then_names: &'static [(&'static str, &'static str)],
    /// Whether every loose thing is back in its place when the player comes in again.
    pub tidies: bool,
    /// Places that take an item.
    pub sockets: Vec<Socket>,
    /// Things to operate.
    pub fixtures: Vec<Fixture>,
    /// Things to play with.
    pub toys: Vec<Toy>,
    /// Combinations of toys that complete a step.
    pub codes: Vec<Code>,
    /// Things to throw things at.
    pub marks: Vec<Mark>,
    /// Water that loose things float in.
    pub waters: Vec<Water>,
    /// Which of them run, and how.
    pub currents: Vec<Current>,
    /// A vessel that tips over by itself, time and again, for who listens.
    pub pail: Option<NodeId>,
    /// Where the goggles lie, if they can be found here.
    pub goggles: Option<Found>,
    /// What the way out says while it is shut for the last look through them, if that is to be
    /// had here.
    pub last_look: Option<&'static str>,
    /// What all of these do to the scene. At most one [`EffectKind::Show`] per node.
    pub effects: Vec<Effect>,
    /// What the room has of the summer of 1936, if it is one of the third lap.
    pub film: Option<FilmSet>,
    /// The puzzle.
    pub puzzle: PuzzleDef,
    /// Solid things the puzzle adds for good (a valve stand, a switchboard).
    pub colliders: Vec<Collider>,
    /// What blocks the way to the exit until the puzzle is solved, for the player and for what
    /// they throw.
    pub gate: Vec<Collider>,
    /// Openings that were walled up after 1988: what fills them today, as boxes, for the player and
    /// for what they throw. With the goggles on one walks through, and the goggles do not go off
    /// while one is in the wall.
    pub passages: Vec<Collider>,
    /// Seconds from the solution until the gate is out of the way and the exit can be taken.
    pub opens: f32,
    /// Places nothing can be fetched back from, as two opposite corners each: what comes to rest
    /// in one is back where it started.
    pub pits: Vec<(Vec3, Vec3)>,
    /// Two opposite corners of the room, low and high, where it is not simply everything that is solid:
    /// whoever gets out of there has fallen out of the world and is back at the spawn, and so are the
    /// things that do not fall to the floor.
    pub bounds: Option<(Vec3, Vec3)>,
    /// Items that start on something that moves.
    pub bearers: Vec<Carrier>,
    /// Where the player treads water until the gate opens.
    pub treads: Vec<Tread>,
    /// The scripted solution for the playthrough. It starts and must end at the pose the
    /// zone's own script starts from (the arrival, or the spawn in the first zone), so that
    /// script can follow it unchanged.
    pub solve: Vec<Step>,
    /// Where the logo floats if the game opens in this zone.
    pub title: Option<TitleSpot>,
}
