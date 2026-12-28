//! The frame that sticks: as large as the house, with the holes of the film at its sides. It jumps,
//! stands, blisters and burns open while the ride waits before it; behind it there are only scraps.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::line::Line;
use crate::interact::kit::Parts;
use crate::links::meshkit::hash1;

/// How many scraps of film fly about behind it, and over how many metres.
const SCRAPS: u32 = 150;
const SCATTER: f32 = 13.0;

/// From how far off the frame is on fire, in metres, and how fast that goes on by itself: it takes
/// a second for what would take so many metres.
const HOT: f32 = 7.0;
const BURNS: f32 = 1.35;

/// How far the frame has burnt, told as how far off the rider would be if they came at it steadily.
/// It is on fire once they are near, and does not wait for somebody who stands still.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Heat {
    off: f32,
    then: f32,
}

impl Heat {
    /// Goes on to `time` with the rider `ahead` metres before the frame.
    pub(super) fn step(&mut self, ahead: f32, time: f32) -> f32 {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        self.off = if ahead > HOT {
            ahead
        } else {
            (self.off - BURNS * dt).max(-HOT).min(ahead)
        };
        self.off
    }
}

/// Adds the frame at `at` metres, and what is left of it. Returns the frame.
pub(super) fn build(
    scene: &mut Scene,
    line: &Line,
    at: f32,
    shared: &dyn Fn(&str) -> ShaderMaterial,
    nodes: &mut Vec<NodeId>,
) -> NodeId {
    let mut frame = Parts::new();
    frame.card(
        Vec3::new(at, 1.2, 0.0),
        Vec3::Z * 13.0,
        Vec3::Y * 7.0,
        [0.0, 0.0, 1.0, 1.0],
    );
    let look = shared(include_str!("burn.wgsl"))
        .transparent()
        .with_double_sided(true);
    let frame = line.put(scene, frame.mesh(), look, "film-burns");
    nodes.push(frame);

    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..SCRAPS {
        let x = at + 0.6 + SCATTER * hash1(i, 61).powf(1.4);
        let turn = hash1(i, 62) * std::f32::consts::TAU;
        // None in the rider's face.
        let far = 1.05 + 3.2 * hash1(i, 63);
        let middle = Vec3::new(x, 0.3 + far * turn.sin(), far * turn.cos());
        let base = mesh.vertices.len() as u16;
        for corner in 0..4_u8 {
            mesh.vertices.push(Vertex::new(
                middle.to_array(),
                [0.0, 1.0, 0.0],
                [f32::from(corner), hash1(i, 64)],
            ));
        }
        mesh.indices.extend([0, 1, 3, 0, 3, 2].map(|k| base + k));
    }
    let mut look = ShaderMaterial::new(include_str!("scraps.wgsl"))
        .transparent()
        .with_double_sided(true);
    look.uniforms = shared("").uniforms;
    nodes.push(line.put(scene, mesh, look, "light-scraps"));
    frame
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_film_burns_while_the_ride_stands_still() {
        let mut heat = Heat::default();
        assert_eq!(heat.step(12.0, 0.0), 12.0);
        assert_eq!(heat.step(6.9, 0.1), 6.9);
        let mut last = 6.9;
        for i in 0..60 {
            let off = heat.step(4.4, 0.1 + i as f32 * 0.1);
            assert!(off <= last && last - off < 2.6, "{last} to {off}");
            last = off;
        }
        assert!(last < 0.0, "{last}");
        assert_eq!(
            heat.step(20.0, 9.0),
            20.0,
            "and the next time it is whole again"
        );
    }
}
