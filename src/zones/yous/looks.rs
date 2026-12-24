//! What the bathhouse looks like.
//!
//! The room is there once, in its own coordinates, under a node that is turned to wherever the player is: into one
//! of three copies ([`super::plan`]), so that whoever's turn it is stands on a level floor. Its light is baked for the
//! pink one and turned with it.

use relic::prelude::*;

use super::finale::Round;
use super::plan::{self, GUTTER, MOUTH, Side};
use super::state::{MOST, Time, Yous};
use crate::interact::spec::Item;
use crate::zone::{BakedLights, BuildCtx, BuildResult};
use clock::Clock;
use fittings::Fittings;
use lens::Lens;
use light::Lights;
use mats::{Mats, Of};
use robes::{Figure, Robes};
use row::Rooms;
use shell::Shapes;
use shell::way_out::{BACK, HIGH, WIDE};
use water::Waters;

mod clock;
mod fittings;
mod lens;
mod light;
mod mats;
pub mod robes;
mod row;
mod shell;
mod water;
mod who;

pub use light::{HAZE, reflected};

/// What is being built: the scene, the room in it, and everything that moves.
pub struct Works<'a> {
    scene: &'a mut Scene,
    room: NodeId,
    loose: Vec<NodeId>,
}

impl Works<'_> {
    /// Something that moves, or that is too small for baked light of its own.
    fn mover(&mut self, mesh: MeshData, material: StandardMaterial, name: &str) -> NodeId {
        self.mover_on(self.room, mesh, material, name)
    }

    /// The same on something else that moves.
    fn mover_on(
        &mut self,
        on: NodeId,
        mesh: MeshData,
        material: StandardMaterial,
        name: &str,
    ) -> NodeId {
        let mut mesh = Mesh::new(Geometry::custom(mesh), material).with_name(name);
        mesh.pickable = false;
        let node = self.scene.add_mesh_to(on, mesh);
        self.loose.push(node);
        node
    }

    /// Many of the same.
    fn crowd(&mut self, mesh: InstancedMesh) -> NodeId {
        self.scene.add_instanced_mesh_to(self.room, mesh)
    }

    /// What stands still and gets baked light.
    fn still(&mut self, on: NodeId, shapes: Shapes, m: &Mats, name: &str) -> Vec<(NodeId, Of)> {
        let mut nodes = Vec::new();
        for (of, mesh) in shapes.meshes() {
            let mut mesh = Mesh::new(Geometry::custom(mesh), m.of(of)).with_name(name);
            mesh.pickable = false;
            // The sky lets the sun through, and thin things are lit by the air round them.
            mesh.cast_shadow = of != Of::Sky;
            let node = self.scene.add_mesh_to(on, mesh);
            if matches!(of, Of::Sky | Of::Brass | Of::Thin | Of::Iron) {
                self.loose.push(node);
            }
            nodes.push((node, of));
        }
        nodes
    }
}

/// Everything that is drawn.
pub struct Looks {
    room: NodeId,
    /// What stands still in the room, for every other room.
    still: Vec<(NodeId, Of)>,
    rooms: Rooms,
    robes: Robes,
    figures: Vec<Figure>,
    round: Round,
    /// Where each of the three was at the last picture, and how far they have walked.
    steps: [(Vec3, f32, f32); 3],
    fittings: Fittings,
    clock: Clock,
    waters: Waters,
    lights: Lights,
    lens: Lens,
}

/// What the room needs beside its look.
pub struct Built {
    pub looks: Looks,
    /// What of the way out is solid.
    pub solids: Vec<plan::Block>,
    /// What gets no baked light of its own.
    pub loose: Vec<NodeId>,
    pub baked: BakedLights,
    /// The wheel and the taps, to be outlined.
    pub handles: [NodeId; 4],
}

impl Looks {
    pub fn build(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Built> {
        let mats = Mats::load(ctx, scene)?;
        let place =
            Transform::from_translation(Side::Pink.middle()).with_rotation(Side::Pink.turn());
        let room = scene.add_group("yous-room", place);
        let out = scene.add_group("yous-out", Transform::IDENTITY);
        let mut works = Works {
            scene,
            room,
            loose: Vec::new(),
        };
        let still = works.still(room, shell::build(), &mats, "yous-shell");
        let solids = gutter();
        let mut pipe = Shapes::default();
        shell::way_out::way_out(&mut pipe);
        works.still(out, pipe, &mats, "yous-gutter");

        let rooms = Rooms::new();
        rooms.waters(&mut works);
        let cloth = crate::zones::guests::robe::towelling(works.scene, mats.loops);
        let robes = Robes::new(&mut works, cloth).ok_or("a robe is cut for no distance")?;
        let fittings = Fittings::new(&mut works, &mats);
        let clock = Clock::new(&mut works, &mats);
        let waters = Waters::new(&mut works, &mats);
        let lens = Lens::new(works.scene);
        let loose = works.loose;
        let (lights, baked) = Lights::new(scene, &mats);
        let handles = fittings.handles;
        let looks = Self {
            room,
            still,
            rooms,
            robes,
            figures: Vec::with_capacity(MOST + 8),
            round: Round::new(),
            steps: [(Vec3::ZERO, 0.0, 0.0); 3],
            fittings,
            clock,
            waters,
            lights,
            lens,
        };
        Ok(Built {
            looks,
            solids,
            loose,
            baked,
            handles,
        })
    }

    /// What can only be done once the light has been baked.
    pub fn baked(&mut self, scene: &mut Scene) {
        self.lights.turn(scene);
        let again = self.rooms.furnish(scene, self.room, &self.still);
        self.lights
            .falls_on(scene, &[self.still.as_slice(), &again].concat());
        // The sun's own lamp shines through the windows only: no wall has to stop it.
        for (node, of) in &self.still {
            let wall = matches!(
                of,
                Of::Tile | Of::Mosaic | Of::Skirting(_) | Of::Gold | Of::Brass | Of::Dark
            );
            if let Some(mesh) = scene.mesh_mut(*node).filter(|_| wall) {
                mesh.cast_shadow = false;
            }
        }
    }

    /// The balls, which are there only now.
    pub fn balls(&self, scene: &mut Scene, items: &[Item]) {
        self.lens
            .takes(scene, items.iter().map(|item| item.parts.as_slice()));
    }

    /// Brings everything to where `yous` has it.
    pub fn show(&mut self, scene: &mut Scene, time: f32, yous: &Yous) {
        let side = yous.side;
        put(scene, self.room, side.middle(), side.turn());
        self.lights.show(scene, time, side, yous.time == Time::Out);
        self.waters.show(scene, time, yous);
        self.fittings.show(scene, time, yous);
        self.clock.show(scene, yous);
        self.everybody(yous, time);
        if yous.time != Time::Out {
            for figure in &mut self.figures {
                lens::swims(figure, yous.eye);
            }
        }
        self.lens.show(scene, yous);
        let up = -side.down();
        let right = yous.look.cross(up).normalize_or(Vec3::Z);
        let hand = yous.hand_at();
        let elbow = yous.eye + right * 0.42 - up * 0.74 + yous.look * 0.05;
        self.robes.show(
            scene,
            &self.figures,
            ([elbow, hand], side.colour()),
            // The way out is there once.
            Some(&self.rooms).filter(|_| yous.time != Time::Out),
        );
    }
}

/// The walls of the way out.
fn gutter() -> Vec<plan::Block> {
    let mut solids = Vec::new();
    let (wide, high, back, end) = (WIDE, HIGH, BACK, MOUTH.z);
    let mut add = |a: [f32; 3], b: [f32; 3]| {
        solids.push(plan::Block::between(
            GUTTER + Vec3::from_array(a),
            GUTTER + Vec3::from_array(b),
        ));
    };
    add([-wide - 0.3, -0.3, end], [wide + 0.3, 0.0, back]);
    add([-wide - 0.3, high, end], [wide + 0.3, high + 0.3, back]);
    add([-wide - 0.3, 0.0, end], [-wide, high, back]);
    add([wide, 0.0, end], [wide + 0.3, high, back]);
    add([-wide - 0.3, 0.0, back], [wide + 0.3, high, back + 0.3]);
    // Round the mouth.
    let hole = 0.95;
    add([-wide, 0.0, end - 0.3], [-hole, high, end]);
    add([hole, 0.0, end - 0.3], [wide, high, end]);
    add([-hole, MOUTH.y + hole, end - 0.3], [hole, high, end]);
    solids
}

/// Places a node.
fn put(scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat) {
    if let Some(place) = scene.graph_mut().transform_mut(node) {
        place.position = at;
        place.rotation = turn;
    }
}
