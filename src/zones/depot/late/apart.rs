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
    /// What parts when the car leaves.
    pub leaving: Leaving,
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
            leaving: Leaving {
                car: add("late-car"),
                below: add("late-below"),
                above: add("late-above"),
                rails: add("late-tracks"),
            },
            strings: add("late-strings"),
            today: add("late-today"),
            walls: add("late-built-walls"),
            roof: add("late-built-roof"),
            floor: add("late-built-floor"),
            bars: add("late-built-bars"),
        }
    }
}

/// The car with everybody in it, and what falls away below it, what rises over it, and the rails, which go last: all
/// that is in the shed hangs under one of these.
#[derive(Clone, Copy)]
pub struct Leaving {
    pub car: NodeId,
    pub below: NodeId,
    pub above: NodeId,
    pub rails: NodeId,
}

/// How far away what falls or rises is no longer drawn.
const LOST: f32 = 46.0;

impl Leaving {
    /// Hangs all that has nothing over it yet under one of them, but for what `stays`: `car` and `rails` under those,
    /// and of the rest what is called or is one of `high` over the car.
    pub fn sort(&self, scene: &mut Scene, stays: &[NodeId], [car, rails, high]: [&[NodeId]; 3]) {
        // The wall with the doorways goes up as well, or it would come down through the car on its way out, and so
        // would the cords of the flags.
        const HIGH: [&str; 10] = [
            "bunting-cord",
            "late-trusses",
            "late-boards",
            "late-beams",
            "late-skylights",
            "late-sheets",
            "late-wall",
            "late-wall-back",
            "late-bricks",
            "late-round-bars",
        ];
        let own = [self.car, self.below, self.above, self.rails];
        let all: Vec<(NodeId, NodeId)> = (scene.graph().iter())
            .filter(|(id, node)| node.parent.is_none() && !own.contains(id) && !stays.contains(id))
            .map(|(id, node)| {
                let under = if car.contains(&id) {
                    self.car
                } else if rails.contains(&id) {
                    self.rails
                } else if high.contains(&id) || HIGH.contains(&node.name.as_str()) {
                    self.above
                } else {
                    self.below
                };
                (id, under)
            })
            .collect();
        for (node, under) in all {
            scene.graph_mut().set_parent(node, Some(under));
        }
    }

    /// The car has gone `far`, and the shed and the rails have `fallen` so far.
    pub fn draw(&self, scene: &mut Scene, far: f32, [shed, rails]: [f32; 2]) {
        for (node, to) in [
            (self.car, Vec3::NEG_Z * far),
            (self.below, Vec3::NEG_Y * shed),
            (self.above, Vec3::Y * shed),
            (self.rails, Vec3::NEG_Y * rails),
        ] {
            if let Some(place) = scene.transform_mut(node) {
                place.position = to;
            }
            scene.set_visible(node, to.y.abs() < LOST);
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

    /// What hangs over everybody's heads and is not named.
    pub fn high(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.wheels.nodes().chain(self.roof.hung.iter().copied())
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
