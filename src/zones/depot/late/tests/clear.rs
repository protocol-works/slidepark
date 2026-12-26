//! Nothing of the shed comes through the car on its way out: whoever stands in it sees where it goes.

use std::collections::BTreeMap;

use super::super::super::{TRAM_Z, tram};
use super::newcomer::Newcomer;
use super::*;
use crate::input::Input;

/// The room in the car, about the middle of its floor where that stands on its rails: as wide as its walls leave it,
/// and from the seats up to under its roof.
const ROOM: (Vec3, Vec3) = (
    Vec3::new(-tram::HALF_WID + 0.10, 0.35, -tram::HALF_LEN + 0.55),
    Vec3::new(tram::HALF_WID - 0.10, 2.10, tram::HALF_LEN - 0.55),
);

/// Whether the way from `a` to `b` leads through what is between `low` and `high`.
fn crosses(a: Vec3, b: Vec3, (low, high): (Vec3, Vec3)) -> bool {
    let way = b - a;
    let (mut from, mut to) = (0.0_f32, 1.0_f32);
    for k in 0..3 {
        if way[k].abs() < 1e-6 {
            if a[k] < low[k] || a[k] > high[k] {
                return false;
            }
            continue;
        }
        let (one, two) = ((low[k] - a[k]) / way[k], (high[k] - a[k]) / way[k]);
        from = from.max(one.min(two));
        to = to.min(one.max(two));
    }
    from <= to
}

/// A shape as the check wants it: its corners, how they hang together, and the box round them.
struct Shape {
    corners: Vec<Vec3>,
    edges: Vec<[u16; 3]>,
    round: (Vec3, Vec3),
}

impl Shape {
    fn of(mesh: &MeshData) -> Self {
        let corners: Vec<Vec3> = mesh.vertices.iter().map(|vertex| Vec3::from(vertex.pos)).collect();
        let low = corners.iter().fold(Vec3::MAX, |low, at| low.min(*at));
        let high = corners.iter().fold(Vec3::MIN, |high, at| high.max(*at));
        let edges = mesh.indices.as_chunks::<3>().0.to_vec();
        Self { corners, edges, round: (low, high) }
    }

    /// Where it is in `room`, when it stands as `place` says.
    fn within(&self, place: Mat4, room: (Vec3, Vec3)) -> Option<Vec3> {
        let (low, high) = self.round;
        let ends = (0..8).map(|k| {
            let pick = |axis: usize| if k >> axis & 1 == 0 { low[axis] } else { high[axis] };
            place.transform_point3(Vec3::new(pick(0), pick(1), pick(2)))
        });
        let (from, to) = ends.fold((Vec3::MAX, Vec3::MIN), |(from, to), at| (from.min(at), to.max(at)));
        if from.cmpgt(room.1).any() || to.cmplt(room.0).any() {
            return None;
        }
        let at = |corner: u16| place.transform_point3(self.corners[usize::from(corner)]);
        self.edges.iter().find_map(|&[a, b, c]| {
            let (a, b, c) = (at(a), at(b), at(c));
            [(a, b), (b, c), (c, a)].into_iter().find(|&(a, b)| crosses(a, b, room)).map(|(a, _)| a)
        })
    }
}

/// What is in there all the same: the stars that drift through everything, and what the guests have on or in hand.
const AT_HOME: [&str; 3] = ["late-stars", "cap-", "phones-"];

/// Lets the car go with the `player` in it, until the ride takes over, and looks at everything that is drawn and does
/// not belong to the car.
pub fn stays_clear(player: &mut Newcomer) {
    let mut shapes: BTreeMap<NodeId, Shape> = BTreeMap::new();
    let mut met: BTreeMap<String, Vec<String>> = BTreeMap::new();
    let start = Vec3::new(TRACKS[1], tram::FLOOR, TRAM_Z);
    loop {
        for _ in 0..6 {
            player.game.step(1.0 / 60.0, &Input::default());
        }
        let Call::Goes { .. } = player.night().call else { break };
        let night = player.night();
        if night.drives() > state::leave::THERE - 0.2 {
            break;
        }
        player.game.prepare_frame();
        let view = player.game.view(16.0 / 9.0).expect("a view");
        let scene = view.scene;
        let room = (ROOM.0 + start + night.moved(), ROOM.1 + start + night.moved());
        let own = |node: NodeId| {
            let mut at = Some(node);
            while let Some(one) = at.and_then(|id| scene.graph().node(id)) {
                if one.name == "late-car" {
                    return true;
                }
                at = one.parent;
            }
            false
        };
        let mut meets = |name: String, at: Vec3| {
            if AT_HOME.iter().any(|own| name.starts_with(own)) {
                return;
            }
            let when = format!("{:.1} s at {:.2}", night.drives(), at - start - night.moved());
            met.entry(name).or_default().push(when);
        };
        for mesh in scene.meshes() {
            if own(mesh.node) || !scene.graph().world_visible(mesh.node) {
                continue;
            }
            let shape = shapes.entry(mesh.node).or_insert_with(|| Shape::of(&mesh.geometry.to_mesh_data()));
            if let Some(at) = shape.within(scene.graph().world_matrix(mesh.node), room) {
                let name = scene.graph().node(mesh.node).map_or("?", |node| node.name.as_str());
                meets(format!("{name} of {:.2?}", shape.round), at);
            }
        }
        for entry in scene.instanced_meshes() {
            if own(entry.node) || !scene.graph().world_visible(entry.node) {
                continue;
            }
            let shape = shapes.entry(entry.node).or_insert_with(|| Shape::of(&entry.mesh.geometry().to_mesh_data()));
            let place = scene.graph().world_matrix(entry.node);
            for (i, one) in entry.mesh.matrices().iter().enumerate() {
                if let Some(at) = shape.within(place * *one, room) {
                    meets(format!("{} #{i}", entry.mesh.name), at);
                }
            }
        }
    }
    let list: Vec<String> = (met.iter())
        .map(|(name, when)| format!("{name}: {} times, {} .. {}", when.len(), when[0], when[when.len() - 1]))
        .collect();
    assert!(list.is_empty(), "in the car on its way:\n{}", list.join("\n"));
}
