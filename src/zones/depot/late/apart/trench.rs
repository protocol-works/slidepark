//! Where the rails come out of the floor there is no floor any more: it is cut out of the concrete, as far as the
//! tear has run, and half a metre down there is earth.

use relic::prelude::*;

use super::super::super::TRACKS;
use super::super::path::{TORN, Tear, WALL};
use super::super::rails::OPEN;
use super::cut::{self, Triangle};

/// How far before the place where a track tore the hole begins.
pub const BEFORE: f32 = 0.45;
/// How many pieces the floor over each track is gone in, one after the other.
const PIECES: usize = 13;

/// What is cut out of the floor for track `track`: from and to across the shed, and from and to along it.
fn hole(track: usize) -> [f32; 4] {
    let half = OPEN - 0.04;
    [TRACKS[track] - half, TRACKS[track] + half, WALL - 0.05, TORN[track] + BEFORE]
}

/// What of `all` is round the hole of track `track`, and what in it.
fn cut_out(all: Vec<Triangle>, track: usize) -> [Vec<Triangle>; 2] {
    const FAR: f32 = 1.0e3;
    let [x0, x1, z0, z1] = hole(track);
    let mut parts = [Vec::new(), Vec::new()];
    for one in all {
        let (low, high) = cut::reach(&one);
        if low.x > x1 || high.x < x0 || low.z > z1 || high.z < z0 {
            parts[0].push(one);
            continue;
        }
        for cuts in [[-FAR, x0, -FAR, FAR], [x1, FAR, -FAR, FAR], [x0, x1, -FAR, z0], [x0, x1, z1, FAR]] {
            parts[0].extend(cut::between_floor_cuts(&one, cuts));
        }
        parts[1].extend(cut::between_floor_cuts(&one, [x0, x1, z0, z1]));
    }
    parts
}

pub struct Trench {
    /// The floor as it was laid, with the old rails in it.
    built: NodeId,
    /// What is round the holes, and the pieces that are still over them, from where the tracks tore on.
    round: Vec<NodeId>,
    lids: [Vec<NodeId>; TRACKS.len()],
}

impl Trench {
    /// Hangs both under `group` and cuts the holes into the `floor`, which has the `look` in 1988, and into the old `rails` in it.
    pub fn new(
        scene: &mut Scene,
        (group, floor, rails): (NodeId, &[NodeId], &[NodeId]),
        look: StandardMaterial,
    ) -> Self {
        let mut round = Vec::new();
        let mut lids: [Vec<NodeId>; TRACKS.len()] = Default::default();
        for node in floor.iter().chain(rails) {
            let Some((own, light)) = (scene.meshes().iter())
                .find(|mesh| mesh.node == *node)
                .map(|mesh| (mesh.material, mesh.lightmap))
            else {
                continue;
            };
            let paved = floor.contains(node);
            let look = if paved { look } else { own };
            let mut all = cut::triangles(scene, *node);
            let mut add = |all: &[Triangle], name: &str| -> Vec<NodeId> {
                (cut::meshes(all).into_iter())
                    .map(|mesh| {
                        let mesh = Mesh::new(Geometry::custom(mesh), look)
                            .with_name(name)
                            .with_cast_shadow(false)
                            .with_pickable(false);
                        let node = scene.add(mesh);
                        if let Some(entry) = scene.mesh_mut(node) {
                            entry.lightmap = light;
                        }
                        scene.set_visible(node, false);
                        node
                    })
                    .collect()
            };
            for (track, lids) in lids.iter_mut().enumerate() {
                let [left, out] = cut_out(all, track);
                all = left;
                if !paved {
                    continue;
                }
                let [x0, x1, z0, z1] = hole(track);
                let long = (z1 - z0) / PIECES as f32;
                for piece in 0..PIECES {
                    let to = z1 - long * piece as f32;
                    let some: Vec<Triangle> = (out.iter())
                        .flat_map(|one| cut::between_floor_cuts(one, [x0, x1, to - long, to]))
                        .collect();
                    lids.extend(add(&some, "late-floor-lid"));
                }
            }
            round.extend(add(&all, "late-floor-round"));
        }
        let all: Vec<NodeId> = floor.iter().chain(rails).copied().collect();
        cut::gathered(scene, group, &all);
        Self { built: group, round, lids }
    }

    /// What is round the holes, and what is over them.
    pub fn nodes(&self) -> impl Iterator<Item = NodeId> + '_ {
        self.round.iter().chain(self.lids.iter().flatten()).copied()
    }

    /// Shows it when the `tear` has run so far, or whole if it has not begun.
    pub fn draw(&self, scene: &mut Scene, tear: Option<Tear>) {
        scene.set_visible(self.built, tear.is_none());
        for node in &self.round {
            scene.set_visible(*node, tear.is_some());
        }
        for (track, lids) in self.lids.iter().enumerate() {
            let [_, _, z0, z1] = hole(track);
            for (piece, node) in lids.iter().enumerate() {
                let far = (z1 - z0) / PIECES as f32 * piece as f32 - BEFORE;
                scene.set_visible(*node, tear.is_some_and(|tear| tear.tracks[track] < far + 0.5));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::cut::Corner;
    use super::*;

    #[test]
    fn what_is_cut_out_and_what_is_left_are_the_whole_floor() {
        let at = |x: f32, z: f32| Corner { at: Vec3::new(x, 0.0, z), out: Vec3::Y, uv: Vec2::ZERO, lit: Vec2::ZERO };
        let whole = vec![
            [at(-7.0, -20.6), at(7.0, 20.0), at(7.0, -20.6)],
            [at(-7.0, -20.6), at(-7.0, 20.0), at(7.0, 20.0)],
        ];
        let area = |all: &[Triangle]| -> f32 {
            (all.iter())
                .map(|t| (t[1].at - t[0].at).cross(t[2].at - t[0].at).length() * 0.5)
                .sum()
        };
        let all = area(&whole);
        for track in 0..2 {
            let [round, out] = cut_out(whole.clone(), track);
            let [x0, x1, _, z1] = hole(track);
            assert!((area(&out) - (x1 - x0) * (z1 + 20.6)).abs() < 0.05);
            assert!((area(&round) + area(&out) - all).abs() < 0.05);
        }
    }
}
