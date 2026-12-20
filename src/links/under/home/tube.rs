//! How the tube takes the light of the evening: green through the windows while the sea stands
//! over them, gold once it has gone; and past the end of the trough the sun on the coral.

use relic::prelude::*;

use super::Passage;
use super::evening::sun;
use crate::links::rail::Rail;

/// Between which places, in metres from the first window, the light in the tube turns.
const TURNS: (f32, f32) = (12.0, 36.0);
/// The evening, linear.
const GOLD: [f32; 3] = [1.15, 0.62, 0.30];
/// Over how many metres past the trough the sun still finds the tube.
const SUNLIT: f32 = 15.0;
/// And over how many metres before the end of the roof the stream begins to mirror the sky.
const OPENS: f32 = 3.5;

/// Tells the lining and the stream of every section.
pub(super) fn light(scene: &mut Scene, rail: &Rail, line: &Passage) {
    let s = sun(line);
    let (from, run) = (TURNS.0, TURNS.1 - TURNS.0);
    let a = line.along / run;
    let turn = [a.x, a.y, a.z, -(line.origin.dot(a)) - from / run];
    let mut told: Vec<(NodeId, (f32, f32))> = Vec::new();
    for mesh in scene.meshes() {
        let name = scene.graph().node(mesh.node).map(|n| n.name.as_str());
        if name == Some("tube-lining") {
            told.push((mesh.node, (f32::NAN, f32::NAN)));
        } else if name == Some("tube-water") {
            let data = mesh.geometry.to_mesh_data();
            let (Some(first), Some(last)) = (data.vertices.first(), data.vertices.last()) else {
                continue;
            };
            let (first, last) = (Vec3::from(first.pos), Vec3::from(last.pos));
            let on = line.on(first);
            let off = first - line.origin - line.along * on;
            if (-2.0..line.bend).contains(&on) && off.length() < 2.0 {
                told.push((mesh.node, (on, line.on(last))));
            }
        }
    }
    let after = rail.length() * super::OPEN.1;
    for (node, (on, to)) in told {
        let Some(shader) = scene.mesh_mut(node).and_then(|mesh| mesh.shader.as_mut()) else {
            continue;
        };
        let uniforms = &mut shader.uniforms;
        if on.is_nan() {
            let glazed = uniforms[8][3] > 0.5;
            let past = uniforms[6][3] - after;
            let strength = if glazed {
                1.0
            } else if past > 0.0 {
                (1.0 - past / SUNLIT).max(0.0)
            } else {
                0.0
            };
            uniforms[11] = [GOLD[0], GOLD[1], GOLD[2], 0.0];
            uniforms[12] = if glazed { turn } else { [0.0; 4] };
            uniforms[13] = [s.x, s.y, s.z, strength];
        } else {
            // The stream mirrors whatever is over it there when the rider gets to it: from one
            // light to the other along the way, and the sky from the last metres of the roof on.
            let colour = |c: [f32; 3], w: f32| [c[0], c[1], c[2], w];
            let own = *uniforms;
            uniforms[0] = [s.x, s.y, s.z, 0.0];
            uniforms[10] = uniforms[0];
            uniforms[1] = colour([0.30, 0.80, 0.72], 0.0);
            uniforms[4] = colour([0.24, 0.62, 0.58], 1.0);
            uniforms[5] = [a.x, a.y, a.z, (4.0 - from) / run - line.origin.dot(a)];
            uniforms[6] = colour([1.5, 0.82, 0.40], 0.0);
            uniforms[7] = uniforms[2];
            uniforms[8] = colour([1.0, 0.80, 0.62], 0.0);
            if on < line.glass - 1.0 {
                uniforms[2] = colour([0.10, 0.26, 0.24], uniforms[2][3]);
                uniforms[7] = colour([0.36, 0.24, 0.14], 0.0);
                let b = line.along / OPENS;
                uniforms[9] = [b.x, b.y, b.z, 1.0 - line.glass / OPENS - line.origin.dot(b)];
            }
            if to > line.bend {
                // The last of it comes out of the evening into the light the rest of the tube has.
                (uniforms[1], uniforms[4]) = (uniforms[6], uniforms[8]);
                let way = line.along / (to - on).max(1.0);
                uniforms[5] = [
                    way.x,
                    way.y,
                    way.z,
                    -on / (to - on).max(1.0) - line.origin.dot(way),
                ];
                (uniforms[6], uniforms[7], uniforms[8]) = (own[1], own[2], own[4]);
                uniforms[10] = own[0];
            }
        }
    }
}
