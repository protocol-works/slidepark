//! The floor of the shed, in pieces: what broke off along the rails and lies there tipped up, what hangs in
//! the air over them, and the gravel out of it. A piece has the worn concrete above, pebbles where it broke,
//! and under it some of the earth it lay on.

use std::f32::consts::TAU;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::TRACKS;
use super::Kit;
use super::bloom::dusk;
use super::path::{self, TORN, Tear, WALL};
use super::queue::DOOR_Z;
use super::rails::{OPEN, tumbles};
use super::state::ease;
use crate::interact::kit::Parts;

/// How many pieces lie along the open ground, and how many hang in the shed.
const EDGES: usize = 250;
const HANGING: usize = 120;
/// How many stones lie beside them, and how many hang.
const GRAVEL: usize = 1100;
const LOOSE: usize = 420;

/// A sort of piece: how far it reaches, how thick the concrete is and the earth under it, in metres.
struct Sort {
    reach: f32,
    thick: f32,
    earth: f32,
    corners: u32,
}

const fn sort(reach: f32, thick: f32, earth: f32, corners: u32) -> Sort {
    Sort {
        reach,
        thick,
        earth,
        corners,
    }
}

/// From the few large ones to the many small ones.
const SORTS: [Sort; 5] = [
    sort(0.40, 0.13, 0.12, 13),
    sort(0.25, 0.12, 0.07, 11),
    sort(0.18, 0.11, 0.09, 10),
    sort(0.115, 0.075, 0.03, 9),
    sort(0.07, 0.05, 0.02, 8),
];

/// How wide the picture of the broken edge is, in metres. Its upper half is concrete, and its lower earth.
const PICTURE: f32 = 1.5;

/// Corner `i` of the outline of a piece of sort `which`: a long one with a few corners bitten out of it.
fn rim(which: usize, i: u32) -> Vec3 {
    let Sort { reach, corners, .. } = SORTS[which];
    let i = (i % corners) as i32;
    let own = |salt: i32| hash(i + 40 * which as i32, 700 + salt);
    let turn = (i as f32 + 0.6 * (own(1) - 0.5)) / corners as f32 * TAU;
    let r = reach * (0.70 + 0.42 * own(2)) * (1.0 + 0.16 * (2.0 * turn).cos());
    Vec3::new(turn.sin() * r, 0.0, turn.cos() * r)
}

/// A piece of sort `which`: its top, and all the rest of it.
fn piece(which: usize) -> [Parts; 2] {
    let Sort {
        reach,
        thick,
        earth,
        corners,
    } = SORTS[which];
    let own = |i: i32, salt: i32| hash(i + 40 * which as i32, 700 + salt);
    // Down its side: how much of the way out it is there, and how deep.
    let at = |i: u32, ring: u32| {
        let k = (i % corners) as i32;
        let rough = own(k, 10 + ring as i32) - 0.5;
        let (out, down) = match ring {
            0 => (1.0, 0.0),
            1 => (1.0 + 0.10 * rough, -0.22 * thick),
            2 => (0.99 + 0.22 * rough, -thick * (0.60 + 0.2 * rough)),
            3 => (0.90 + 0.20 * rough, -thick * (1.0 + 0.15 * rough)),
            4 => (0.72 + 0.30 * rough, -thick - earth * (0.55 + 0.5 * rough)),
            _ => (0.34 + 0.24 * rough, -thick - earth * (1.0 + 0.5 * rough)),
        };
        rim(which, i) * out + Vec3::Y * down
    };
    // Each sort is out of another part of the floor.
    let from = Vec2::new(own(0, 5), own(0, 6)) * 7.0;
    let on = |p: Vec3| [from.x + p.x, from.y + p.z];
    let mut top = Parts::new();
    let mut rest = Parts::new();
    // Between two corners, from the next one back to this one: so it faces outwards.
    let edge = |i: u32, ring: u32, u: f32| at(i + 1, ring).lerp(at(i, ring), u);
    let under = |p: Vec3| [p.x / PICTURE + own(0, 8), 0.72 + p.z / PICTURE];
    for i in 0..corners {
        top.sheet(1, 1, |u, v| {
            let p = edge(i, 0, u) * (0.004 + 0.996 * v);
            (p, on(p))
        });
        for ring in 0..5 {
            rest.sheet(1, 1, |u, v| {
                let p = edge(i, ring, u).lerp(edge(i, ring + 1, u), v);
                if ring == 4 {
                    return (p, under(p));
                }
                let along = (i as f32 + 1.0 - u) / corners as f32 * reach * TAU / PICTURE;
                let deep = if ring < 3 {
                    0.04 - p.y / PICTURE
                } else {
                    0.55 - (p.y + thick) / PICTURE
                };
                (p, [along + own(0, 7), deep])
            });
        }
        rest.sheet(1, 1, |u, v| {
            let p = edge(i, 5, u);
            let p = (p * (1.0 - 0.99 * v)).with_y(p.y);
            (p, under(p))
        });
    }
    [top, rest]
}

/// What of the floor was not only floor: a white line that was painted on it, and a groove with a rail in it
/// that nobody has used for longer. They go from edge to edge: they broke where the floor did.
fn painted(line: bool) -> Parts {
    let mut strip = Parts::new();
    let half = if line { 0.045 } else { 0.03 };
    // Where the outline crosses `x`, behind and before.
    let ends = |x: f32| {
        let corners = SORTS[0].corners;
        (0..corners)
            .map(|i| (rim(0, i), rim(0, i + 1)))
            .filter(|(a, b)| (a.x - x) * (b.x - x) <= 0.0 && a.x != b.x)
            .map(|(a, b)| a.lerp(b, (x - a.x) / (b.x - a.x)).z)
            .fold((0.0f32, 0.0f32), |(low, high), z| (low.min(z), high.max(z)))
    };
    strip.sheet(4, 1, |u, v| {
        let x = (1.0 - 2.0 * u) * half + 0.05;
        let (behind, before) = ends(x);
        let p = Vec3::new(x, 0.004, behind + (before - behind) * v);
        (p, [p.x * 2.0, p.z * 2.0])
    });
    strip
}

/// A stone out of the concrete, a metre across.
fn stone() -> Parts {
    let mut stone = Parts::new();
    let at = |i: u32, ring: u32| {
        let i = (i % 6) as i32;
        let turn = (i as f32 + 0.5 * hash(i, 41)) / 6.0 * TAU;
        let (r, y) = [(0.01, 0.34), (0.40, 0.22), (0.48, -0.06), (0.01, -0.28)][ring as usize];
        let r = r * (0.8 + 0.4 * hash(i, 42 + ring as i32));
        Vec3::new(turn.sin() * r, y, turn.cos() * r)
    };
    for i in 0..6 {
        for ring in 0..3 {
            stone.sheet(1, 1, |u, v| {
                let edge = |ring: u32| at(i + 1, ring).lerp(at(i, ring), u);
                let p = edge(ring).lerp(edge(ring + 1), v);
                // A stone is a stone of the picture and not the picture of many.
                (p, [0.3 + p.x * 0.05, 0.2 + (p.z + p.y) * 0.05])
            });
        }
    }
    stone
}

/// Whether piece `index` is one of the large ones that stand up along the aisle, where the floor broke: nobody
/// takes that for a ramp.
fn kerb(index: usize) -> bool {
    index < EDGES && index % 4 == 2 && !(index / 4).is_multiple_of(3)
}

/// Which sort piece `index` is.
fn sort_of(index: usize) -> usize {
    if kerb(index) {
        return 0;
    }
    let own = hash(index as i32 + 900, 21);
    let share = if index < EDGES {
        [0.05, 0.22, 0.46, 0.76]
    } else {
        // Nothing large hangs where one walks past it: it would hide the way the rails go.
        [0.0, 0.0, 0.14, 0.50]
    };
    share.iter().filter(|upto| own > **upto).count()
}

/// Where piece `index` is `t` seconds after the car let go, when the `tear` has run so far. The first [`EDGES`] of them stay where they were,
/// tipped up along the open ground; the others hang over it.
fn floor(index: usize, tear: Tear, t: f32) -> Mat4 {
    let own = |salt: i32| hash(index as i32 + 900, salt);
    let size = 0.85 + 0.35 * own(2);
    let turn = Quat::from_rotation_y(own(4) * TAU);
    if index < EDGES {
        let (track, right) = (index % 2, (index / 2) % 2 == 1);
        let side = if right { 1.0 } else { -1.0 };
        let nth = (index / 4) as f32;
        let d = (nth + own(1)) * (TORN[track] - WALL) / (EDGES / 4) as f32;
        // Not where the step of the car comes down.
        let step = track == 1 && !right && (TORN[1] - d - DOOR_Z).abs() < 1.1;
        let up = ease((tear.tracks[track] - d) / 3.4);
        let size = if kerb(index) { size * (0.85 + 0.25 * own(9)) } else { size };
        let reach = SORTS[sort_of(index)].reach * size;
        // It leans on the edge, away from the rails. The small ones fell where they liked.
        let tip = up * side * if kerb(index) { 0.60 + 0.35 * own(3) } else { 0.12 + 0.55 * own(3) };
        let out = OPEN - 0.10 + 0.9 * reach * own(5) + (0.42 - reach).max(0.0) * own(6);
        let high = -0.012 + up * (0.03 + 0.8 * reach * tip.abs().sin());
        let at = Vec3::new(TRACKS[track] + side * out, high, TORN[track] - d);
        return Mat4::from_scale_rotation_translation(
            Vec3::splat(if step { 0.0 } else { size }),
            Quat::from_rotation_z(-tip) * turn,
            at,
        );
    }
    let nth = index - EDGES;
    // Most of them over the empty track, and a few round the nose of the car.
    let nose = nth.is_multiple_of(5);
    let (home, over) = if nose {
        let side = if own(3) > 0.5 { 1.0 } else { -1.0 };
        let at = Vec3::new(
            TRACKS[1] + side * (0.45 + 0.75 * own(1)),
            0.0,
            -6.2 + 1.3 * own(2),
        );
        let high = 0.45 + 1.2 * own(4) * own(4);
        (at, at.with_y(high) + Vec3::X * side * 0.35)
    } else {
        let d = 1.0 + (own(1) * 0.92) * (TORN[0] - WALL);
        let aside = (own(2) - 0.5) * 2.0;
        let at = Vec3::new(TRACKS[0] + aside * 1.1, 0.0, TORN[0] - d);
        // Beside the rails and over them, never in them, nor before them for whoever looks along them.
        let (rail, _) = path::at(0, d, Tear::DONE);
        let round = 0.45 + (own(4) - 0.5) * 3.0;
        let far = 1.65 + 1.0 * own(5);
        let to = rail + Vec3::new(-round.sin().abs() * 1.35, round.cos(), 0.0) * far;
        // Not over the aisle, unless it is over everybody's head.
        let aisle = if to.y > 2.6 { 2.0 } else { -1.5 };
        (at, Vec3::new(to.x.clamp(-6.3, aisle), to.y.max(0.4), to.z))
    };
    let front = tear.tracks[usize::from(nose)];
    let up = ease((front - (TORN[0] - home.z).max(0.0) - 1.0 - 3.0 * own(6)) / 9.0);
    let bob = 0.05 * (t * (0.35 + 0.3 * own(7)) + own(8) * TAU).sin();
    Mat4::from_scale_rotation_translation(
        // Until it comes loose it is part of the floor.
        Vec3::splat(if up > 0.0 { size } else { 0.0 }),
        tumbles(index, t, up) * turn,
        home.with_y(-0.01).lerp(over, up) + Vec3::Y * bob * up,
    )
}

/// Where stone `index` is `t` seconds after the car let go: spilt over the edge of the open ground, or in the
/// air with the pieces.
fn gravel(index: usize, tear: Tear, t: f32) -> Mat4 {
    let own = |salt: i32| hash(index as i32 + 5000, salt);
    let turn = Quat::from_euler(relic::glam::EulerRot::XYZ, own(1) * TAU, own(2) * TAU, own(3) * TAU);
    let track = index % 2;
    let d = own(4) * (TORN[track] - WALL + 0.4);
    if index < GRAVEL {
        let side = if own(5) > 0.5 { 1.0 } else { -1.0 };
        let up = ease((tear.tracks[track] - d) / 2.4);
        let size = 0.012 + 0.045 * own(6).powi(3);
        let step = track == 1 && side < 0.0 && (TORN[1] - d - DOOR_Z).abs() < 0.8;
        // Most of it close to the edge, on both sides of it.
        let spills = 0.62 * own(7).powi(2) * if own(8) > 0.32 { 1.0 } else { -0.7 };
        let out = OPEN - 0.12 + spills * up;
        let hop = 0.14 * own(9) * (up * TAU * 0.5).sin();
        let at = Vec3::new(TRACKS[track] + side * out, 0.042 + size * 0.2 + hop, TORN[track] - d);
        let there = up > 0.0 && !step;
        return Mat4::from_scale_rotation_translation(
            Vec3::splat(if there { size } else { 0.0 }),
            turn,
            at,
        );
    }
    // The dust of it rises round the empty track and goes on turning there, slowly.
    let up = ease((tear.tracks[0] - d - 1.0 - 4.0 * own(6)) / 8.0);
    let (rail, _) = path::at(0, d.min(TORN[0] - WALL), Tear::DONE);
    let round = own(7) * TAU + t * (0.03 + 0.03 * own(8));
    let far = 0.9 + 1.9 * own(9).sqrt();
    let to = rail + Vec3::new(round.cos(), round.sin(), 0.0) * far;
    let to = Vec3::new(to.x.clamp(-6.5, -1.5), to.y.max(0.3), to.z);
    let home = Vec3::new(TRACKS[0] + (own(5) - 0.5) * 2.4, 0.0, TORN[0] - d);
    let size = 0.007 + 0.030 * own(10).powi(4);
    Mat4::from_scale_rotation_translation(
        Vec3::splat(if up > 0.0 { size } else { 0.0 }),
        turn * Quat::from_rotation_y(0.3 * t * (own(11) - 0.5)),
        home.lerp(to, up),
    )
}

/// All of it.
pub struct Rubble {
    /// The two meshes of each sort, and which pieces are of it.
    sorts: Vec<([NodeId; 2], Vec<usize>)>,
    /// The line and the groove, and the pieces that have them.
    marked: [(NodeId, Vec<usize>); 2],
    gravel: NodeId,
    /// The colour of their upper side by day.
    worn: [f32; 3],
}

impl Rubble {
    pub fn new(scene: &mut Scene, kit: &Kit) -> Self {
        let mut many = |part: Parts, look, count: usize, name: &str| {
            let mesh = InstancedMesh::new(Geometry::custom(part.mesh()), look, count)
                .with_name(name)
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_reflect_in_mirrors(false);
            scene.add_instanced_mesh(mesh)
        };
        // They lie in the light that comes in flat, and none of it was baked for them: they are darker for that.
        let worn = kit.floor.with_normal_scale(0.8).with_color_hex(0x8e8a82);
        let sorts: Vec<_> = (0..SORTS.len())
            .map(|which| {
                let all: Vec<usize> = (0..EDGES + HANGING)
                    .filter(|index| sort_of(*index) == which)
                    .collect();
                let [top, rest] = piece(which);
                let nodes = [
                    many(top, worn, all.len(), "late-floor"),
                    many(rest, kit.broken, all.len(), "late-broken"),
                ];
                (nodes, all)
            })
            .collect();
        // Some of the large ones have more on them.
        let large = |nth: usize| -> Vec<usize> {
            let all = sorts.first().map_or(&[][..], |(_, all)| all.as_slice());
            all.iter().copied().skip(nth).step_by(4).collect()
        };
        let (lined, grooved) = (large(1), large(3));
        let line = many(painted(true), kit.line, lined.len(), "late-line");
        let groove = many(painted(false), kit.rail, grooved.len(), "late-groove");
        let gravel = many(stone(), kit.broken, GRAVEL + LOOSE, "late-gravel");
        Self {
            sorts,
            marked: [(line, lined), (groove, grooved)],
            gravel,
            worn: worn.color,
        }
    }

    pub fn nodes(&self) -> Vec<NodeId> {
        (self.sorts.iter().flat_map(|(nodes, _)| *nodes))
            .chain(self.marked.iter().map(|(node, _)| *node))
            .chain([self.gravel])
            .collect()
    }

    /// Draws it `t` seconds after the car let go, when the `tear` has run so far.
    pub fn draw(&self, scene: &mut Scene, tear: Tear, t: f32) {
        let left = 1.0 - 0.75 * dusk(t);
        for (nodes, _) in &self.sorts {
            if let Some(mesh) = scene.instanced_mesh_mut(nodes[0]) {
                mesh.material.color = self.worn.map(|c| c * left);
            }
        }
        let mut set = |node: NodeId, of: &[usize]| {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                mesh.refit_matrices(|i, matrix| {
                    *matrix = of.get(i).map_or(Mat4::ZERO, |index| floor(*index, tear, t));
                });
            }
        };
        for (nodes, all) in &self.sorts {
            for node in nodes {
                set(*node, all);
            }
        }
        for (node, all) in &self.marked {
            set(*node, all);
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.gravel) {
            mesh.refit_matrices(|index, matrix| *matrix = gravel(index, tear, t));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::{HALF_L, HALF_W};
    use super::*;

    #[test]
    fn the_floor_stays_in_the_shed_and_out_of_the_way() {
        for index in EDGES..EDGES + HANGING {
            for t in [18.0, 60.0, 900.0] {
                let at = floor(index, Tear::DONE, t).w_axis.truncate();
                assert!(at.y > 0.2, "{index} at {t}: {at}");
                assert!(at.x.abs() < HALF_W - 0.4 && at.z > -HALF_L - 0.6, "{index}: {at}");
                // Nobody in the aisle runs their head into one.
                assert!(at.x.abs() > 1.3 || at.y > 2.4, "{index} at {t}: {at}");
            }
        }
    }

    #[test]
    fn what_lies_beside_the_rails_leaves_the_aisle_free() {
        for index in 0..EDGES {
            let place = floor(index, Tear::DONE, 60.0);
            let at = place.w_axis.truncate();
            assert!(at.x.abs() > 1.1, "{index}: {at}");
        }
        for index in 0..GRAVEL {
            let at = gravel(index, Tear::DONE, 60.0).w_axis.truncate();
            assert!((0.0..0.12).contains(&at.y), "{index}: {at}");
        }
    }

    /// How much a closed mesh holds: less than nothing if it is inside out. Its normals face as it does.
    fn holds(parts: Vec<Parts>) -> f32 {
        let mut all = 0.0;
        for mesh in parts.into_iter().map(Parts::mesh) {
            for three in mesh.indices.chunks(3) {
                let [a, b, c] = [0, 1, 2].map(|i| mesh.vertices[three[i] as usize]);
                let [p, q, r] = [a, b, c].map(|v| Vec3::from_array(v.pos));
                let face = (q - p).cross(r - p);
                all += p.dot(q.cross(r)) / 6.0;
                if face.length() > 1e-4 {
                    let given = [a, b, c].map(|v| Vec3::from_array(v.normal)).iter().sum::<Vec3>();
                    assert!(face.dot(given) > 0.0, "{face} is lit as {given}");
                }
            }
        }
        all
    }

    #[test]
    fn no_piece_is_inside_out() {
        for (which, sort) in SORTS.iter().enumerate() {
            let much = holds(piece(which).into());
            assert!(much > sort.reach * sort.reach * sort.thick, "{which}: {much}");
        }
        assert!(holds(vec![stone()]) > 0.05);
        for line in [true, false] {
            let mesh = painted(line).mesh();
            assert!(mesh.vertices.iter().all(|v| v.normal[1] > 0.9), "it is painted on top");
            let far = |sign: f32| mesh.vertices.iter().map(|v| v.pos[2] * sign).fold(0.0, f32::max);
            assert!(far(1.0) > 0.25 && far(-1.0) > 0.25, "from edge to edge");
        }
    }

    #[test]
    fn there_are_many_small_ones_and_few_large() {
        let count = |which| (0..EDGES + HANGING).filter(|i| !kerb(*i) && sort_of(*i) == which).count();
        assert!((4..24).contains(&count(0)), "{}", count(0));
        assert!(count(3) + count(4) > 4 * count(0));
    }
}
