//! The pieces a tube's wall is assembled from: shells and the strips that run along them.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::Batch;
use super::super::rail::Rail;
use super::TubeStyle;
use super::ribs::{add_lamplit, bolt_head, lamplit};

/// The cross-section of a wall: a full circle or, for an open flume, the arc left standing.
#[derive(Clone, Copy, Debug)]
pub(super) struct Ring {
    pub radius: f32,
    /// Half the arc kept, measured from the bottom: `PI` is a closed tube.
    pub half_arc: f32,
    pub segments: u32,
}

/// The point and direction `s` metres along `rail`, carried on straight past either end.
pub(super) fn sample(rail: &Rail, s: f32) -> (Vec3, Vec3) {
    let length = rail.length();
    let clamped = s.clamp(0.0, length);
    let tangent = rail.tangent(clamped);
    (rail.position(clamped) + tangent * (s - clamped), tangent)
}

/// The frame at `s` (see [`sample`]): `(centre, right, up)`.
pub(super) fn frame(rail: &Rail, s: f32) -> (Vec3, Vec3, Vec3) {
    let (center, _) = sample(rail, s);
    let (_, right, up) = rail.frame(s.clamp(0.0, rail.length()));
    (center, right, up)
}

/// The direction from the axis towards the wall at `phi` radians round from the bottom.
pub(super) fn outward(right: Vec3, up: Vec3, phi: f32) -> Vec3 {
    -up * phi.cos() + right * phi.sin()
}

/// How far a wall may cut the corner of a bend, in metres.
const STRAYS: f32 = 0.002;

/// How many pieces a wall or the water in it needs between rail distances `from` and `to`: one where
/// the rail runs straight, and one for every 0.3 m at most.
pub(super) fn pieces(rail: &Rail, from: f32, to: f32) -> u32 {
    let most = (((to - from) / 0.3).ceil() as u32).clamp(1, 400);
    let around = |s: f32| {
        let (center, right, up) = frame(rail, s);
        [right, up, -right, -up].map(|out| center + out)
    };
    let at = |k: f32| around(from + (to - from) * k);
    let near = |pieces: u32| {
        (0..pieces).all(|i| {
            let (a, b) = (i as f32 / pieces as f32, (i + 1) as f32 / pieces as f32);
            let (start, end) = (at(a), at(b));
            (1..8).all(|j| {
                let k = j as f32 / 8.0;
                let true_to_it = at(a + (b - a) * k);
                (0..4)
                    .all(|side| start[side].lerp(end[side], k).distance(true_to_it[side]) < STRAYS)
            })
        })
    };
    (1..most).find(|n| near(*n)).unwrap_or(most)
}

/// One length of wall between rail distances `from` and `to`. `u` is metres along the tube and
/// `v` runs once around it. With `inside_out` the triangles face the axis but keep their
/// outward normals: the additive layer that glows where the sun strikes the tube from outside.
pub(super) fn shell(rail: &Rail, from: f32, to: f32, ring: &Ring, inside_out: bool) -> MeshData {
    let rings = pieces(rail, from, to).min(64);
    let radial = ring.segments.clamp(6, 96);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for i in 0..=rings {
        let s = from + (to - from) * (i as f32 / rings as f32);
        let (center, right, up) = frame(rail, s);
        for k in 0..=radial {
            let turn = k as f32 / radial as f32 * 2.0 - 1.0;
            let out = outward(right, up, turn * ring.half_arc);
            let p = center + out * ring.radius;
            let v = turn * ring.half_arc / TAU;
            mesh.vertices
                .push(Vertex::new(p.to_array(), out.to_array(), [s, v]));
        }
    }
    let stride = (radial + 1) as u16;
    for i in 0..rings as u16 {
        for k in 0..radial as u16 {
            let (a, b) = (i * stride + k, i * stride + k + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, b, c, b, d, c]);
        }
    }
    // Wind the triangles to face outward (or inward for the glow layer).
    let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
    let n = Vec3::from(mesh.vertices[0].normal);
    let faces_out = (p(mesh.indices[1]) - p(mesh.indices[0]))
        .cross(p(mesh.indices[2]) - p(mesh.indices[0]))
        .dot(n)
        > 0.0;
    if faces_out == inside_out {
        for tri in mesh.indices.as_chunks_mut::<3>().0 {
            tri.swap(1, 2);
        }
    }
    mesh
}

/// The window in each side of a [`super::Form::Glazed`] section.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(in crate::links) struct Opening {
    /// Half its length along the tube, metres.
    pub half: f32,
    /// Where its middle is round the tube, from the bottom, radians.
    pub middle: f32,
    /// Half its height round the tube, radians.
    pub reach: f32,
    /// Radius of its corners, metres.
    pub corner: f32,
}

impl Opening {
    /// As the wall's shader wants it, for a tube of `radius`.
    pub(super) fn uniform(&self, radius: f32) -> [f32; 4] {
        [
            self.half,
            self.middle * radius,
            self.reach * radius,
            self.corner,
        ]
    }
}

impl TubeStyle {
    /// The windows of a glazed section `step` metres long, in the middle of it.
    pub(in crate::links) fn window(&self, step: f32) -> Opening {
        Opening {
            half: 0.5 * step - 0.17,
            middle: 1.86,
            reach: 0.66 / self.radius,
            corner: 0.26,
        }
    }
}

/// What is bolted to the closed sections of a tube lit by lamps, gathered to be put right once
/// the whole tube is there: the instanced bolt heads along the seams carry no shader, so they
/// are exchanged for modelled ones, and a seam does not cross a window.
#[derive(Default)]
pub(super) struct Fixings {
    heads: Batch,
    /// Where the plain bolt heads are.
    plain: Vec<Vec3>,
    /// The glazed sections, in pieces: middle, the axes along and up, and half the length.
    glazed: Vec<(Vec3, Vec3, Vec3, f32)>,
}

impl Fixings {
    /// Notes the section of `rail` between `from` and `to`.
    pub(super) fn add(&mut self, rail: &Rail, (from, to): (f32, f32), radius: f32, glazed: bool) {
        let mut s = from + 0.2;
        while s < to - 0.1 {
            let (center, right, _) = frame(rail, s);
            for side in [-1.0_f32, 1.0] {
                let at = center + right * (side * (radius - 0.006));
                self.plain.push(at);
                if !glazed {
                    let at = center + right * (side * (radius - SEAM_LIFT));
                    bolt_head(&mut self.heads, at, -right * side, 0.013, 0.010, s);
                }
            }
            s += 0.4;
        }
        if glazed {
            // In short pieces, as the tube may bank along the way; the ribs at both ends stay.
            const PIECES: u32 = 12;
            let (from, long) = (from + 0.055, (to - from - 0.11) / PIECES as f32);
            for i in 0..PIECES {
                let mid = from + (i as f32 + 0.5) * long;
                let (center, _, up) = frame(rail, mid);
                self.glazed
                    .push((center, rail.tangent(mid), up, long * 0.5 + 0.002));
            }
        }
    }

    /// Puts them right in `scene`, on the wall of a tube of `radius` lit from `sun` in the colour
    /// `light`.
    pub(super) fn finish(self, scene: &mut Scene, radius: f32, sun: Vec3, light: [f32; 3]) {
        if self.plain.is_empty() {
            return;
        }
        let bolts: Vec<NodeId> = (scene.instanced_meshes().iter())
            .filter(|entry| entry.mesh.name == "tube-bolts")
            .map(|entry| entry.node)
            .collect();
        for node in bolts {
            if let Some(mesh) = scene.instanced_mesh_mut(node) {
                let left: Vec<Mat4> = (mesh.matrices().iter().copied())
                    .filter(|m| {
                        let at = m.w_axis.truncate();
                        !(self.plain.iter()).any(|p| p.distance_squared(at) < 1e-4)
                    })
                    .collect();
                mesh.set_instance_count(left.len());
                mesh.update_matrices(|i, m| *m = left[i]);
            }
        }
        let steel = lamplit([0.20, 0.20, 0.18], radius, sun, light);
        add_lamplit(scene, self.heads, &steel, "tube-heads");
        if self.glazed.is_empty() {
            return;
        }
        let in_a_window = |p: Vec3| {
            self.glazed.iter().any(|(middle, along, up, half)| {
                let d = p - *middle;
                d.dot(*along).abs() < *half && d.dot(*up).abs() < 0.07
            })
        };
        let seams: Vec<NodeId> = (scene.meshes().iter())
            .filter(|mesh| {
                let name = scene.graph().node(mesh.node).map(|n| n.name.as_str());
                matches!(name, Some("tube-ribs" | "tube-flanges"))
            })
            .map(|mesh| mesh.node)
            .collect();
        for node in seams {
            let Some(entry) = scene.mesh_mut(node) else {
                continue;
            };
            let mut mesh = entry.geometry.to_mesh_data();
            let before = mesh.indices.len();
            let mut left = Vec::with_capacity(before);
            for tri in mesh.indices.as_chunks::<3>().0 {
                let middle = (tri.iter())
                    .map(|i| Vec3::from(mesh.vertices[usize::from(*i)].pos))
                    .sum::<Vec3>()
                    / 3.0;
                if !in_a_window(middle) {
                    left.extend_from_slice(tri);
                }
            }
            if left.len() < before {
                mesh.indices = left;
                entry.geometry = Geometry::custom(mesh);
            }
        }
    }
}

/// How far the seam strips inside stand off the wall.
pub(super) const SEAM_LIFT: f32 = 0.014;

/// A ribbon along the tube at `phi` radians round from the bottom on `radius`, `half_width`
/// either side, facing the axis (`inward`), with its edges turned down to the wall, or away from
/// it.
#[allow(
    clippy::too_many_arguments,
    reason = "a ribbon on a tube has this many dimensions"
)]
pub(super) fn strip(
    batch: &mut Batch,
    rail: &Rail,
    from: f32,
    to: f32,
    radius: f32,
    phi: f32,
    half_width: f32,
    inward: bool,
) {
    let steps = pieces(rail, from, to);
    let spread = half_width / radius;
    let edge = |s: f32, side: f32| {
        let (center, right, up) = frame(rail, s);
        let out = outward(right, up, phi + side * spread);
        (center + out * radius, out)
    };
    for i in 0..steps {
        let (a, b) = (
            from + (to - from) * i as f32 / steps as f32,
            from + (to - from) * (i + 1) as f32 / steps as f32,
        );
        let (p0, n0) = edge(a, -1.0);
        let (p1, n1) = edge(a, 1.0);
        let (p2, n2) = edge(b, 1.0);
        let (p3, n3) = edge(b, -1.0);
        let sign = if inward { -1.0 } else { 1.0 };
        batch.quad_n(
            [p0, p1, p2, p3],
            [
                [a, 0.0],
                [a, 2.0 * half_width],
                [b, 2.0 * half_width],
                [b, 0.0],
            ],
            [n0 * sign, n1 * sign, n2 * sign, n3 * sign],
            (n0 + n1) * sign,
        );
        if !inward {
            continue;
        }
        // The edges, rounded off by their normals.
        for (p, q, n, side) in [(p0, p3, n0, -1.0_f32), (p1, p2, n1, 1.0)] {
            let away = n.cross(q - p).normalize_or(n) * side;
            let away = if away.dot(p1 - p0) * side < 0.0 {
                -away
            } else {
                away
            };
            batch.quad_n(
                [p, q, q + n * SEAM_LIFT, p + n * SEAM_LIFT],
                [[a, 0.0], [b, 0.0], [b, 0.01], [a, 0.01]],
                [away - n, away - n, away, away].map(|v| v.normalize_or(away)),
                away,
            );
        }
    }
}
