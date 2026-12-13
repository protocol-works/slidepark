//! What a zone tells the game about its interactive things: loose items, the places that take
//! them, fixtures to operate, the effects these have on the scene, and the puzzle they add up
//! to. A zone's `puzzle.rs` builds one [`Gameplay`] and stores it in `Zone::gameplay`.
//!
//! Everything here is data. The behaviour lives in the rest of [`crate::interact`].

use relic::prelude::*;

use crate::puzzle::PuzzleDef;
use crate::script::Step;
use crate::zone::Collider;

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

    /// An upright pose at `position` turned about the vertical by `yaw`.
    pub fn yaw(position: Vec3, yaw: f32) -> Self {
        Self::new(position, Quat::from_rotation_y(yaw))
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
}

/// A place that takes one particular [`Item`].
#[derive(Clone, Debug)]
pub struct Socket {
    /// Lower-case name for prompts ("valve").
    pub name: &'static str,
    /// What putting the item here is called ("Fit").
    pub verb: &'static str,
    /// Index into [`Gameplay::items`] of the item it takes.
    pub accepts: usize,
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
    /// Meshes outlined while the reticle is on it.
    pub parts: Vec<NodeId>,
}

/// When an [`Effect`] starts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Trigger {
    /// When this puzzle step is completed.
    Step(usize),
    /// When the puzzle is solved.
    Solved,
    /// While the fixture at this index is being held, following its progress exactly (a
    /// wheel that turns as long as the key is down). Stays at the end once the step is done.
    Holding(usize),
}

/// What an [`Effect`] does as its progress `k` runs from `0` to `1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum EffectKind {
    /// Moves a node from one position to another.
    Move {
        /// The node.
        node: NodeId,
        /// Position at `k = 0`.
        from: Vec3,
        /// Position at `k = 1`.
        to: Vec3,
    },
    /// Turns a node about a world-space axis through its own origin, from `base`.
    Turn {
        /// The node.
        node: NodeId,
        /// Orientation at `k = 0`.
        base: Quat,
        /// Unit axis.
        axis: Vec3,
        /// Angle at `k = 1`, radians.
        angle: f32,
    },
    /// Turns an item about a world-space axis, on top of wherever the item is (a wheel
    /// turning on its spindle). Progress is taken as it comes, not eased.
    TurnItem {
        /// Index into [`Gameplay::items`].
        item: usize,
        /// Unit axis.
        axis: Vec3,
        /// Angle at `k = 1`, radians.
        angle: f32,
    },
    /// Scales a node.
    Scale {
        /// The node.
        node: NodeId,
        /// Scale at `k = 0`.
        from: Vec3,
        /// Scale at `k = 1`.
        to: Vec3,
    },
    /// Shows a node once the effect has started (hidden before).
    Show(NodeId),
    /// Hides a node once the effect has finished (shown before).
    Hide(NodeId),
    /// Sets a material's emissive strength.
    Glow {
        /// The node.
        node: NodeId,
        /// Strength at `k = 0`.
        from: f32,
        /// Strength at `k = 1`.
        to: f32,
    },
    /// Sets a material's opacity.
    Fade {
        /// The node.
        node: NodeId,
        /// Opacity at `k = 0`.
        from: f32,
        /// Opacity at `k = 1`.
        to: f32,
    },
    /// Scrolls a material's texture while the effect is on, `rate` UV units per second
    /// (running water).
    Scroll {
        /// The node.
        node: NodeId,
        /// UV units per second.
        rate: [f32; 2],
    },
    /// Keeps a node spinning about a world-space axis once the effect is on (film reels).
    Spin {
        /// The node.
        node: NodeId,
        /// Orientation at rest.
        base: Quat,
        /// Unit axis.
        axis: Vec3,
        /// Radians per second at `k = 1`.
        rate: f32,
    },
    /// Sets the intensity of the point light at `index` in the scene.
    PointLight {
        /// Index among the scene's point lights.
        index: usize,
        /// Intensity at `k = 0`.
        from: f32,
        /// Intensity at `k = 1`.
        to: f32,
    },
    /// Sets the intensity of the spot light at `index` in the scene.
    SpotLight {
        /// Index among the scene's spot lights.
        index: usize,
        /// Intensity at `k = 0`.
        from: f32,
        /// Intensity at `k = 1`.
        to: f32,
    },
}

/// A change in the scene driven by the puzzle: a gate lifting, water starting, lamps coming on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Effect {
    /// What starts it.
    pub trigger: Trigger,
    /// Seconds after the trigger before it begins.
    pub delay: f32,
    /// Seconds it takes; `0.0` is instant.
    pub seconds: f32,
    /// What it does.
    pub kind: EffectKind,
}

impl Effect {
    /// An effect that starts at once and takes `seconds`.
    pub const fn new(trigger: Trigger, seconds: f32, kind: EffectKind) -> Self {
        Self {
            trigger,
            delay: 0.0,
            seconds,
            kind,
        }
    }

    /// Starts `delay` seconds after the trigger.
    pub const fn after(mut self, delay: f32) -> Self {
        self.delay = delay;
        self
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
    /// Places that take an item.
    pub sockets: Vec<Socket>,
    /// Things to operate.
    pub fixtures: Vec<Fixture>,
    /// What the puzzle does to the scene.
    pub effects: Vec<Effect>,
    /// The puzzle.
    pub puzzle: PuzzleDef,
    /// Solid things the puzzle adds for good (a valve stand, a switchboard).
    pub colliders: Vec<Collider>,
    /// What blocks the way to the exit until the puzzle is solved.
    pub gate: Vec<Collider>,
    /// The scripted solution for the playthrough. It starts and must end at the pose the
    /// zone's own script starts from (the arrival, or the spawn in the first zone), so that
    /// script can follow it unchanged.
    pub solve: Vec<Step>,
    /// Where the logo floats if the game opens in this zone.
    pub title: Option<TitleSpot>,
}
