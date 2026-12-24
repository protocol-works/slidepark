//! The shed comes apart on the last evening, and nobody in it takes any harm. First the wall with the doorways
//! opens, brick by brick; then the roof goes, bay after bay from that end, and leaves its trusses standing against
//! the stars; and between them great wheels of iron and glass come down out of the night and turn.
//!
//! None of it is a crash. Everything drifts, slowly, and goes on drifting.

pub mod cut;
mod flock;
mod frames;
mod gable;
mod roof;
mod trench;
mod walls;
mod wheels;

use relic::prelude::*;

use super::super::roof::Roof;
use super::path::Tear;
use crate::vision::Stuff;
use frames::Frames;
use gable::Gable;
use trench::Trench;
use wheels::Wheels;

/// What the pieces are made of.
#[derive(Clone, Copy)]
pub struct Looks {
    pub floor: StandardMaterial,
    pub brick: StandardMaterial,
    pub boards: StandardMaterial,
    pub sheets: StandardMaterial,
    pub timber: StandardMaterial,
    pub steel: StandardMaterial,
    /// What is left of the bars of the windows.
    pub iron: StandardMaterial,
}

/// The nodes under which hangs what is there or not all at once. The engine wants a node to be older than what hangs
/// under it, so these come first of all.
#[derive(Clone, Copy)]
pub struct Groups {
    pub strings: NodeId,
    pub today: NodeId,
    walls: NodeId,
    roof: NodeId,
    floor: NodeId,
    bars: NodeId,
}

impl Groups {
    /// Adds them to an empty `scene`.
    pub fn new(scene: &mut Scene) -> Self {
        let mut add = |name: &str| scene.add_group(name, Transform::IDENTITY);
        Self {
            strings: add("late-strings"),
            today: add("late-today"),
            walls: add("late-built-walls"),
            roof: add("late-built-roof"),
            floor: add("late-built-floor"),
            bars: add("late-built-bars"),
        }
    }
}

/// What of the shed is taken apart: the brick of its walls, its roof, its floor and the old rails in that.
pub struct Built {
    pub groups: Groups,
    pub brick: Vec<NodeId>,
    pub roof: Roof,
    pub floor: Vec<NodeId>,
    pub rails: Vec<NodeId>,
    /// The bars in the windows, and where those are that have an arch.
    pub bars: Vec<NodeId>,
    pub windows: Vec<(f32, f32)>,
}

pub struct Apart {
    trench: Trench,
    gable: Gable,
    frames: Frames,
    roof: roof::Lid,
    wheels: Wheels,
}

impl Apart {
    /// Takes what is `built` apart.
    pub fn new(scene: &mut Scene, built: Built, looks: &Looks, stuff: &Stuff) -> Self {
        Self {
            trench: Trench::new(scene, (built.groups.floor, &built.floor, &built.rails), looks.floor),
            gable: Gable::new(scene, (built.groups.walls, &built.brick), looks.brick),
            frames: Frames::new(scene, (built.groups.bars, &built.bars), &built.windows, looks.iron),
            roof: roof::Lid::new(scene, (built.groups.roof, built.roof), looks),
            wheels: Wheels::new(scene, stuff),
        }
    }

    /// What there is of the floor once that is torn.
    pub fn floor(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.trench.nodes()
    }

    /// Draws it `t` seconds after the car let go, when the tear has run so far, at `time`, or as it is in the other
    /// years if there is no such time.
    pub fn draw(&mut self, scene: &mut Scene, now: Option<(f32, Tear)>, time: f32) {
        let t = now.map(|(t, _)| t);
        self.trench.draw(scene, now.filter(|(t, _)| *t > 0.0).map(|(_, tear)| tear));
        self.gable.draw(scene, t);
        self.frames.draw(scene, t);
        self.roof.draw(scene, t);
        self.wheels.draw(scene, t.unwrap_or(0.0), time);
    }
}

/// When all of it is as it stays: the tunnel is whole and the wheels are down.
pub const DONE: f32 = if super::tunnel::WHOLE > DOWN { super::tunnel::WHOLE } else { DOWN };

pub use trench::BEFORE;
pub use wheels::DOWN;
