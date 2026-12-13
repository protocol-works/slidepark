//! Finding the small parts of a scene that stand in a tube.
//!
//! The rays the seams cast down a tube strike every surface that spans it, but a part smaller
//! than the gaps between them (a bolt, a leaf, a strand) can slip through. Many such parts are
//! merged into one mesh or drawn as instances of one, so a single one left in the tube puts a
//! whole set of them into the picture. This test looks at the corners of every triangle
//! instead: a mesh with any vertex well inside the tube stands in it.

use relic::prelude::*;

/// Fraction of the tube's radius a vertex must lie within to count as standing in it: about
/// as far out as the outermost rays, clear of the lining and the walls round it.
const REACH: f32 = 0.9;

/// The tube along `points` with inner radius `radius`.
struct Tube<'a> {
    points: &'a [Vec3],
    /// Distance along `points` at the start of each segment.
    starts: Vec<f32>,
    radius: f32,
    bounds: Aabb,
}

impl<'a> Tube<'a> {
    fn new(points: &'a [Vec3], radius: f32) -> Option<Self> {
        let first = *points.first()?;
        let mut starts = Vec::with_capacity(points.len());
        let mut along = 0.0;
        let (mut min, mut max) = (first, first);
        for pair in points.windows(2) {
            starts.push(along);
            along += (pair[1] - pair[0]).length();
        }
        for p in points {
            min = min.min(*p);
            max = max.max(*p);
        }
        let pad = Vec3::splat(radius);
        Some(Self {
            points,
            starts,
            radius: radius * REACH,
            bounds: Aabb::new(min - pad, max + pad),
        })
    }

    fn overlaps(&self, aabb: &Aabb) -> bool {
        aabb.min.cmple(self.bounds.max).all() && aabb.max.cmpge(self.bounds.min).all()
    }

    /// Distance along the tube of the point of its centreline nearest `p`, when `p` lies
    /// inside it.
    fn inside(&self, p: Vec3) -> Option<f32> {
        if p.cmplt(self.bounds.min).any() || p.cmpgt(self.bounds.max).any() {
            return None;
        }
        let r2 = self.radius * self.radius;
        let mut best: Option<(f32, f32)> = None;
        for (i, pair) in self.points.windows(2).enumerate() {
            let (a, b) = (pair[0], pair[1]);
            let ab = b - a;
            let len2 = ab.length_squared();
            let t = if len2 > 0.0 {
                ((p - a).dot(ab) / len2).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let d2 = (a + ab * t - p).length_squared();
            if d2 < r2 && best.is_none_or(|(d, _)| d2 < d) {
                best = Some((d2, self.starts[i] + t * len2.sqrt()));
            }
        }
        best.map(|(_, along)| along)
    }
}

/// Where the vertices of `mesh`, moved by `world`, stand in `tube`: the least and greatest
/// distance along it, or nothing.
fn span(tube: &Tube<'_>, mesh: &MeshData, world: Mat4) -> Option<(f32, f32)> {
    let mut found: Option<(f32, f32)> = None;
    for vertex in &mesh.vertices {
        let p = world.transform_point3(Vec3::from_array(vertex.pos));
        if let Some(along) = tube.inside(p) {
            found = Some(found.map_or((along, along), |(lo, hi)| (lo.min(along), hi.max(along))));
        }
    }
    found
}

/// The world box of `local` moved by `world`.
fn moved(local: Aabb, world: Mat4) -> Aabb {
    let mut min = Vec3::splat(f32::INFINITY);
    let mut max = Vec3::splat(f32::NEG_INFINITY);
    for k in 0..8 {
        let corner = Vec3::new(
            if k & 1 == 0 { local.min.x } else { local.max.x },
            if k & 2 == 0 { local.min.y } else { local.max.y },
            if k & 4 == 0 { local.min.z } else { local.max.z },
        );
        let p = world.transform_point3(corner);
        min = min.min(p);
        max = max.max(p);
    }
    Aabb::new(min, max)
}

/// Every visible mesh and instanced mesh of `scene`, other than `skip`, with a vertex inside
/// the tube of inner radius `radius` along `points`: each with the least and greatest
/// distance along `points` at which it stands in it.
pub fn standing(
    scene: &Scene,
    points: &[Vec3],
    radius: f32,
    skip: &[NodeId],
) -> Vec<(NodeId, f32, f32)> {
    let Some(tube) = Tube::new(points, radius) else {
        return Vec::new();
    };
    let wanted = |node: NodeId| scene.graph().world_visible(node) && !skip.contains(&node);
    let mut found = Vec::new();
    for entry in scene.meshes() {
        if !wanted(entry.node) {
            continue;
        }
        let world = scene.world_matrix(entry.node);
        let Some(local) = entry.geometry.local_aabb() else {
            continue;
        };
        if !tube.overlaps(&moved(local, world)) {
            continue;
        }
        let mesh = entry.geometry.to_mesh_data();
        if let Some((lo, hi)) = span(&tube, &mesh, world) {
            found.push((entry.node, lo, hi));
        }
    }
    for entry in scene.instanced_meshes() {
        if !wanted(entry.node) {
            continue;
        }
        let geometry = entry.mesh.geometry();
        let Some(local) = geometry.local_aabb() else {
            continue;
        };
        let node_world = scene.world_matrix(entry.node);
        let mut mesh: Option<MeshData> = None;
        let mut hit: Option<(f32, f32)> = None;
        for i in 0..entry.mesh.instance_count() {
            let Some(instance) = entry.mesh.matrix_at(i) else {
                continue;
            };
            let world = node_world * instance;
            if !tube.overlaps(&moved(local, world)) {
                continue;
            }
            let data = mesh.get_or_insert_with(|| geometry.to_mesh_data());
            if let Some((lo, hi)) = span(&tube, data, world) {
                hit = Some(hit.map_or((lo, hi), |(a, b)| (a.min(lo), b.max(hi))));
            }
        }
        if let Some((lo, hi)) = hit {
            found.push((entry.node, lo, hi));
        }
    }
    found
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_small_part_inside_the_tube_is_found_and_one_outside_is_not() {
        let points = [
            Vec3::ZERO,
            Vec3::new(0.0, 0.0, -4.0),
            Vec3::new(4.0, 0.0, -8.0),
        ];
        let mut scene = crate::zone::blank_scene(0);
        let tiny = || Geometry::Box(Vec3::splat(0.03));
        // A bolt off the centreline, between where any ray down the tube would pass.
        let inside =
            scene.add(Mesh::new(tiny(), StandardMaterial::default()).with_xyz(0.1, 0.42, -2.0));
        let outside =
            scene.add(Mesh::new(tiny(), StandardMaterial::default()).with_xyz(0.0, 0.8, -2.0));
        let found = standing(&scene, &points, 0.68, &[]);
        assert!(
            found
                .iter()
                .any(|(n, lo, _)| *n == inside && (*lo - 2.0).abs() < 0.1)
        );
        assert!(!found.iter().any(|(n, _, _)| *n == outside));
    }

    #[test]
    fn instances_count_as_parts() {
        let points = [Vec3::ZERO, Vec3::new(0.0, 0.0, -6.0)];
        let mut scene = crate::zone::blank_scene(0);
        let tiny = Geometry::Box(Vec3::splat(0.03));
        let far = Mat4::from_translation(Vec3::new(5.0, 0.0, -3.0));
        let near = Mat4::from_translation(Vec3::new(-0.3, 0.2, -5.0));
        let set = scene.add_instanced_mesh(InstancedMesh::from_matrices(
            tiny,
            StandardMaterial::default(),
            vec![far, near],
        ));
        let found = standing(&scene, &points, 0.68, &[]);
        assert!(
            found
                .iter()
                .any(|(n, lo, _)| *n == set && (*lo - 5.0).abs() < 0.1)
        );
    }
}
