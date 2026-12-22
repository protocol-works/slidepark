//! Finding what of a scene stands in a tube, by casting rays along it.

use relic::prelude::*;

use super::super::{join, sweep};

/// The mesh nodes of `scene` from the `before`-th on.
pub(super) fn nodes_since(scene: &Scene, before: usize) -> Vec<NodeId> {
    scene.meshes()[before..].iter().map(|m| m.node).collect()
}

/// The nodes among `nodes` called `name`.
pub(super) fn named(scene: &Scene, nodes: &[NodeId], name: &str) -> Vec<NodeId> {
    nodes
        .iter()
        .copied()
        .filter(|node| scene.graph().node(*node).is_some_and(|n| n.name == name))
        .collect()
}

/// Largest side of the box around `node`, or nothing when it has no shape.
pub(super) fn extent(scene: &Scene, node: NodeId) -> Option<f32> {
    let aabb = scene.node_world_aabb(node)?;
    Some((aabb.max - aabb.min).max_element())
}

/// One polyline segment of a tube sweep with its precomputed ray ring offsets and world AABB.
struct SweepSegment {
    a: Vec3,
    b: Vec3,
    reach: f32,
    ahead: Vec3,
    along: f32,
    aabb: Aabb,
    shifts: [Vec3; 33],
    shift_count: usize,
}

fn aabb_overlaps(a: &Aabb, b: &Aabb) -> bool {
    a.min.x <= b.max.x
        && a.max.x >= b.min.x
        && a.min.y <= b.max.y
        && a.max.y >= b.min.y
        && a.min.z <= b.max.z
        && a.max.z >= b.min.z
}

fn build_sweep_segments(
    points: &[Vec3],
    radius: f32,
    close: bool,
) -> (Vec<SweepSegment>, Option<Aabb>) {
    let mut segments = Vec::with_capacity(points.len().saturating_sub(1));
    let mut tube_aabb: Option<Aabb> = None;
    let pad = Vec3::splat(radius + 1e-3);
    let mut along = 0.0;
    for pair in points.windows(2) {
        let (a, b) = (pair[0], pair[1]);
        let reach = (b - a).length();
        let ahead = (b - a).normalize_or(Vec3::Z);
        let right = ahead.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(ahead);
        let mut shifts = [Vec3::ZERO; 33];
        let mut shift_count = 1;
        for k in 0..8 {
            let angle = k as f32 * std::f32::consts::FRAC_PI_4;
            let out = right * angle.cos() + up * angle.sin();
            shifts[shift_count] = out * (radius * 0.45);
            shifts[shift_count + 1] = out * (radius * 0.86);
            shift_count += 2;
        }
        if close {
            for k in 0..16 {
                let angle = (k as f32 + 0.5) * std::f32::consts::TAU / 16.0;
                shifts[shift_count] = (right * angle.cos() + up * angle.sin()) * (radius * 0.97);
                shift_count += 1;
            }
        }
        let aabb = Aabb {
            min: a.min(b) - pad,
            max: a.max(b) + pad,
        };
        tube_aabb = Some(match tube_aabb {
            Some(acc) => Aabb {
                min: acc.min.min(aabb.min),
                max: acc.max.max(aabb.max),
            },
            None => aabb,
        });
        segments.push(SweepSegment {
            a,
            b,
            reach,
            ahead,
            along,
            aabb,
            shifts,
            shift_count,
        });
        along += reach;
    }
    (segments, tube_aabb)
}

/// The triangles of `mesh`, placed by `world`, that could be struck by a ray along `segments`,
/// as a mesh of their own. Every ray stays inside the box of its segment, so a triangle outside
/// all the boxes can be left out without changing what is struck, or where. The rays are cast at
/// this small mesh and it is thrown away: cast at the whole mesh, the engine would keep a search
/// tree with it that is several times its size, and the park would carry one for every wall.
fn near(mesh: &MeshData, world: Mat4, segments: &[SweepSegment], tube: &Aabb) -> MeshData {
    let placed: Vec<Vec3> = (mesh.vertices.iter())
        .map(|v| world.transform_point3(Vec3::from(v.pos)))
        .collect();
    let mut near = MeshData::default();
    // Where each vertex of `mesh` went, once a triangle has needed it.
    let mut moved: Vec<Option<u16>> = vec![None; mesh.vertices.len()];
    for tri in mesh.indices.as_chunks::<3>().0 {
        let corner = |k: usize| placed.get(usize::from(tri[k])).copied();
        let (Some(a), Some(b), Some(c)) = (corner(0), corner(1), corner(2)) else {
            continue;
        };
        let aabb = Aabb {
            min: a.min(b).min(c),
            max: a.max(b).max(c),
        };
        if !aabb_overlaps(&aabb, tube) || !segments.iter().any(|s| aabb_overlaps(&aabb, &s.aabb)) {
            continue;
        }
        for &index in tri {
            let from = usize::from(index);
            let to = *moved[from].get_or_insert_with(|| {
                near.vertices.push(mesh.vertices[from]);
                // No more vertices than `mesh` has, which 16 bits count.
                (near.vertices.len() - 1) as u16
            });
            near.indices.push(to);
        }
    }
    near
}

/// `geometry` without the search tree a ray cast at it would leave behind.
fn throwaway(geometry: &Geometry) -> Geometry {
    match geometry {
        Geometry::Custom(mesh) => {
            Geometry::custom(MeshData::new(mesh.vertices.clone(), mesh.indices.clone()))
        }
        shape => shape.clone(),
    }
}

struct GeometryRayTarget<'a> {
    geometry: &'a Geometry,
    local_aabb: Option<&'a Aabb>,
    world: Mat4,
    inv_world: Option<Mat4>,
    mirrored: bool,
    double_sided: bool,
}

impl<'a> GeometryRayTarget<'a> {
    fn new(
        geometry: &'a Geometry,
        local_aabb: Option<&'a Aabb>,
        world: Mat4,
        double_sided: bool,
    ) -> Self {
        let det = world.determinant();
        Self {
            geometry,
            local_aabb,
            world,
            inv_world: (det.abs() > 1e-12).then(|| world.inverse()),
            mirrored: det < 0.0,
            double_sided,
        }
    }

    fn raycast(&self, ray: &Ray, max_t: f32) -> Option<f32> {
        match self.geometry {
            Geometry::Custom(mesh) => {
                if let Some(inv) = self.inv_world {
                    let local_origin = inv.transform_point3(ray.origin);
                    let local_dir_raw = inv.transform_vector3(ray.dir);
                    let dir_len = local_dir_raw.length();
                    if dir_len <= 1e-12 {
                        return None;
                    }
                    let local_ray = Ray {
                        origin: local_origin,
                        dir: local_dir_raw / dir_len,
                    };
                    let local_max_t = max_t * dir_len;
                    if let Some(aabb) = self.local_aabb {
                        relic::core::raycast_aabb_distance(&local_ray, aabb, local_max_t)?;
                    }
                    if !self.mirrored {
                        let hit = mesh.raycast_sided(&local_ray, self.double_sided)?;
                        let world_t = hit.distance / dir_len;
                        return (world_t <= max_t).then_some(world_t);
                    }
                }
                let hit = mesh.raycast_world(ray, self.world, self.double_sided)?;
                (hit.distance <= max_t).then_some(hit.distance)
            }
            Geometry::Box(size) => ColliderShape::Obb {
                half_extents: size.abs() * 0.5,
                world: self.world,
            }
            .raycast(ray)
            .filter(|&d| d <= max_t),
            Geometry::Sphere { radius, .. } => ColliderShape::Ellipsoid {
                radius: radius.abs(),
                world: self.world,
            }
            .raycast(ray)
            .filter(|&d| d <= max_t),
            Geometry::Plane(ext) => ColliderShape::PlaneQuad {
                half_extents: ext.abs() * 0.5,
                world: self.world,
                double_sided: self.double_sided,
            }
            .raycast(ray)
            .filter(|&d| d <= max_t),
            Geometry::Cylinder { .. }
            | Geometry::Cone { .. }
            | Geometry::Torus { .. }
            | Geometry::Capsule { .. } => {
                if let (Some(inv), Some(aabb)) = (self.inv_world, self.local_aabb) {
                    let local_origin = inv.transform_point3(ray.origin);
                    let local_dir_raw = inv.transform_vector3(ray.dir);
                    let dir_len = local_dir_raw.length();
                    if dir_len <= 1e-12 {
                        return None;
                    }
                    let local_ray = Ray {
                        origin: local_origin,
                        dir: local_dir_raw / dir_len,
                    };
                    relic::core::raycast_aabb_distance(&local_ray, aabb, max_t * dir_len)?;
                }
                let hit = self.geometry.to_mesh_data().raycast_world(
                    ray,
                    self.world,
                    self.double_sided,
                )?;
                (hit.distance <= max_t).then_some(hit.distance)
            }
        }
    }
}

fn raycast_instanced(
    mesh: &InstancedMesh,
    geometry: &Geometry,
    geom_aabb: Option<&Aabb>,
    inv_world: Mat4,
    ray: &Ray,
    max_t: f32,
) -> Option<f32> {
    let local_origin = inv_world.transform_point3(ray.origin);
    let local_dir_raw = inv_world.transform_vector3(ray.dir);
    let dir_len = local_dir_raw.length();
    if dir_len <= 1e-12 {
        return None;
    }
    let local_dir = local_dir_raw / dir_len;
    let local_ray = Ray {
        origin: local_origin,
        dir: local_dir,
    };
    let local_max_t = max_t * dir_len;
    let double_sided = mesh.material.double_sided;
    let matrices = mesh.matrices();
    let (_, hit_t) =
        mesh.spatial_index()
            .raycast(local_origin, local_dir, local_max_t, |idx, best_t| {
                let m = *matrices.get(idx as usize)?;
                GeometryRayTarget::new(geometry, geom_aabb, m, double_sided)
                    .raycast(&local_ray, best_t)
            })?;
    let world_t = hit_t / dir_len;
    (world_t <= max_t).then_some(world_t)
}

fn sweep_candidate(
    segments: &[SweepSegment],
    cand_aabb: &Aabb,
    mut hit: impl FnMut(&Ray, f32) -> Option<f32>,
) -> Option<(f32, f32)> {
    let mut first_at = None;
    'forward: for seg in segments {
        if !aabb_overlaps(&seg.aabb, cand_aabb) {
            continue;
        }
        for shift in &seg.shifts[..seg.shift_count] {
            let ray = Ray {
                origin: seg.a + *shift,
                dir: seg.ahead,
            };
            if let Some(d) = hit(&ray, seg.reach) {
                first_at = Some(seg.along + d);
                break 'forward;
            }
        }
    }
    let mut last_at = None;
    'backward: for seg in segments.iter().rev() {
        if !aabb_overlaps(&seg.aabb, cand_aabb) {
            continue;
        }
        for shift in &seg.shifts[..seg.shift_count] {
            let ray = Ray {
                origin: seg.b + *shift,
                dir: -seg.ahead,
            };
            if let Some(d) = hit(&ray, seg.reach) {
                last_at = Some((seg.along + seg.reach) - d);
                break 'backward;
            }
        }
    }
    match (first_at, last_at) {
        (Some(a), Some(b)) => Some((a.min(b), a.max(b))),
        (Some(a), None) => Some((a, a)),
        (None, Some(b)) => Some((b, b)),
        (None, None) => None,
    }
}

/// Casts the rays along `points` from both ends: each node struck, with the distances along
/// `points` at which it first and last crosses. The nodes struck are left hidden.
fn crossings(
    scene: &mut Scene,
    points: &[Vec3],
    radius: f32,
    close: bool,
) -> Vec<(NodeId, f32, f32)> {
    let (segments, Some(tube_aabb)) = build_sweep_segments(points, radius, close) else {
        return Vec::new();
    };
    let mut found: Vec<(NodeId, f32, f32)> = Vec::new();

    for entry in scene.meshes() {
        if !entry.pickable || !scene.graph().world_visible(entry.node) {
            continue;
        }
        let Some(world_aabb) = scene.node_world_aabb(entry.node) else {
            continue;
        };
        if !aabb_overlaps(&world_aabb, &tube_aabb) {
            continue;
        }
        let world = scene.world_matrix(entry.node);
        let geometry = match &entry.geometry {
            Geometry::Custom(mesh) => Geometry::custom(near(mesh, world, &segments, &tube_aabb)),
            shape => shape.clone(),
        };
        if geometry.is_empty() {
            continue;
        }
        let local_aabb = geometry.local_aabb();
        let target = GeometryRayTarget::new(
            &geometry,
            local_aabb.as_ref(),
            world,
            entry.material.double_sided,
        );
        if let Some((at, far)) = sweep_candidate(&segments, &world_aabb, |ray, max_t| {
            target.raycast(ray, max_t)
        }) {
            found.push((entry.node, at, far));
        }
    }

    for entry in scene.instanced_meshes() {
        if !entry.mesh.pickable || !scene.graph().world_visible(entry.node) {
            continue;
        }
        let Some(world_aabb) = scene.node_world_aabb(entry.node) else {
            continue;
        };
        if !aabb_overlaps(&world_aabb, &tube_aabb) {
            continue;
        }
        let world = scene.world_matrix(entry.node);
        if world.determinant().abs() <= 1e-12 {
            continue;
        }
        let inv_world = world.inverse();
        let geometry = throwaway(entry.mesh.geometry());
        let geom_aabb = geometry.local_aabb();
        if let Some((at, far)) = sweep_candidate(&segments, &world_aabb, |ray, max_t| {
            raycast_instanced(
                &entry.mesh,
                &geometry,
                geom_aabb.as_ref(),
                inv_world,
                ray,
                max_t,
            )
        }) {
            found.push((entry.node, at, far));
        }
    }

    for &(node, ..) in &found {
        scene.set_visible(node, false);
    }
    found
}

/// Makes the meshes and instanced meshes `nodes` pickable or not.
fn set_pickable(scene: &mut Scene, nodes: &[NodeId], pickable: bool) {
    for node in nodes {
        if let Some(mesh) = scene.mesh_mut(*node) {
            mesh.pickable = pickable;
        } else if let Some(mesh) = scene.instanced_mesh_mut(*node) {
            mesh.pickable = pickable;
        }
    }
}

/// Finds everything of `scene` that stands in the tube along `points`, other than `own`:
/// each node with the distances along `points` at which it first and last crosses. Along the
/// points in the index range `hidden`, the enclosed length no one sees from outside, instanced
/// meshes (foliage, strands) are struck too, rays graze the wall, and parts too small for the
/// rays (bolts, leaves) are found by their corners. Elsewhere, in a tube the zone models and the rider sees the
/// room from, what stands in it is the zone's own business (the gate across a mouth, say).
/// The nodes found are left hidden.
pub(super) fn intruders(
    scene: &mut Scene,
    points: &[Vec3],
    radius: f32,
    own: &[NodeId],
    hidden: (usize, usize),
) -> Vec<(NodeId, f32, f32)> {
    // The tube's own parts are out of the way while the rays are cast, and everything else
    // can be struck, whether or not the scene lets the player's pointer strike it.
    for node in own {
        scene.set_visible(*node, false);
    }
    let shy_meshes: Vec<NodeId> = scene
        .meshes()
        .iter()
        .filter(|m| !m.pickable)
        .map(|m| m.node)
        .collect();
    let (from, to) = (hidden.0, hidden.1.min(points.len().saturating_sub(1)));
    let whole_hidden = from == 0 && to + 1 == points.len() && from < to;
    let mut found = if whole_hidden {
        // When the entire polyline is hidden (every link bend + sleeve), run one combined
        // close-ring pass covering both meshes and instanced meshes instead of sweeping twice.
        let shy_instanced: Vec<NodeId> = scene
            .instanced_meshes()
            .iter()
            .filter(|m| !m.mesh.pickable)
            .map(|m| m.node)
            .collect();
        set_pickable(scene, &shy_meshes, true);
        set_pickable(scene, &shy_instanced, true);
        let mut struck = crossings(scene, points, radius, true);
        set_pickable(scene, &shy_instanced, false);
        set_pickable(scene, &shy_meshes, false);
        for (node, at, far) in sweep::standing(scene, points, radius, own) {
            scene.set_visible(node, false);
            struck.push((node, at, far));
        }
        struck
    } else {
        set_pickable(scene, &shy_meshes, true);
        let mut found = crossings(scene, points, radius, false);
        set_pickable(scene, &shy_meshes, false);
        if from < to {
            let part = &points[from..=to];
            let offset = join::length(&points[..=from]);
            let shy_instanced: Vec<NodeId> = scene
                .instanced_meshes()
                .iter()
                .filter(|m| !m.mesh.pickable)
                .map(|m| m.node)
                .collect();
            set_pickable(scene, &shy_instanced, true);
            let struck = crossings(scene, part, radius, true);
            set_pickable(scene, &shy_instanced, false);
            // What is found is hidden, so nothing is found twice.
            let small = sweep::standing(scene, part, radius, own);
            for (node, at, far) in struck.into_iter().chain(small) {
                scene.set_visible(node, false);
                found.push((node, offset + at, offset + far));
            }
        }
        found
    };
    let _ = &mut found;
    for node in own {
        scene.set_visible(*node, true);
    }
    found
}
