//! The seams: where each ride meets the building at either end, and what the game needs to
//! carry the player across without a visible change of scene.
//!
//! [`join`] is called once per link after every scene is built and lit. For a slide it lays a
//! hidden bend of tube between the tube each building models and the slide's course, builds
//! it into both scenes, and lengthens the link's rail to run from the mouth in one room to
//! the lip in the next. For the tram it hangs the same door in the car and in each building.

use relic::prelude::*;

use super::door::{self, Leaf};
use super::join::{self, Approach, Placement};
use super::rail::{Gaze, Rail};
use super::{Link, slides, tram};
use crate::zone::{BuildCtx, BuildResult, Chute, Door, Gate, Zone};

/// How far the rail runs on past the lip of the last tube, in metres. The ride ends at the
/// lip; the rest only keeps the rider looking ahead rather than down at the end of the rail.
pub const RUN_ON: f32 = 2.0;
/// Length of the dark steel sleeve at each end of a slide's course, lined to match the
/// hidden bend it leads to, in metres.
pub const SLEEVE: f32 = 6.6;
/// Something of a scene that stands in the tube is hidden for good when it is smaller than
/// this in every direction (an end cap); anything larger only while the rider is inside.
const CAP_SIZE: f32 = 3.5;

/// A hidden bend of tube shared by a zone and a link.
#[derive(Clone, Debug, PartialEq)]
pub struct TubeEnd {
    /// Where the tube between room and course starts and ends, as distances along the
    /// link's rail.
    pub span: (f32, f32),
    /// Distance along the rail at which the scenes are exchanged.
    pub swap: f32,
    /// Hill space into the zone: the rider's camera in the zone is the camera on the rail
    /// moved by this.
    pub place: Placement,
    /// Things of the zone that cross the tube, hidden while the rider is inside it, each with
    /// the distance along the rail at which it crosses for the last time.
    pub zone_screens: Vec<(NodeId, f32)>,
    /// The zone's copy of the water in the hidden bend, shown only during the ride.
    pub zone_water: Vec<NodeId>,
    /// Things of the link that cross the tube or the sleeve it leads to, hidden while the
    /// rider is inside, each with the distance along the rail at which it crosses for the
    /// last time.
    pub link_screens: Vec<(NodeId, f32)>,
}

/// A door shared by a zone and the tram car.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DoorEnd {
    /// The leaf in the zone.
    pub zone_leaf: Leaf,
    /// The leaf in the car, in the car's coordinates.
    pub car_leaf: Leaf,
}

/// How one end of a ride meets its building.
#[derive(Clone, Debug, PartialEq)]
pub enum End {
    /// It does not: the building is not loaded.
    Open,
    /// Through a hidden bend of tube.
    Tube(TubeEnd),
    /// Through a door.
    Door(DoorEnd),
}

/// Both ends of a ride.
#[derive(Clone, Debug, PartialEq)]
pub struct Ends {
    /// The end in the zone the ride leaves.
    pub out: End,
    /// The end in the zone the ride arrives in.
    pub into: End,
}

impl Ends {
    /// A ride that is joined to nothing.
    pub const OPEN: Self = Self {
        out: End::Open,
        into: End::Open,
    };
}

/// A smooth curve through `points`, `per` points to a span: the curve the zones lay their
/// own tubes along.
fn smooth(points: &[Vec3], per: u32) -> Vec<Vec3> {
    let n = points.len() as isize;
    let at = |i: isize| points[i.clamp(0, n - 1) as usize];
    let mut out = Vec::new();
    for i in 0..n - 1 {
        let (p0, p1, p2, p3) = (at(i - 1), at(i), at(i + 1), at(i + 2));
        for k in 0..per {
            let t = k as f32 / per as f32;
            let (t2, t3) = (t * t, t * t * t);
            out.push(
                0.5 * ((2.0 * p1)
                    + (p2 - p0) * t
                    + (2.0 * p0 - 5.0 * p1 + 4.0 * p2 - p3) * t2
                    + (3.0 * p1 - p0 - 3.0 * p2 + p3) * t3),
            );
        }
    }
    out.push(at(n - 1));
    out
}

/// How the ride that leaves `zone` joins it. A zone says so itself with
/// [`Zone::way_out`]; until it does, the tube or door it models is described here.
fn way_out(name: &str, zone: &Zone) -> Gate {
    if let Some(gate) = &zone.way_out {
        return gate.clone();
    }
    let (mouth, ahead) = (zone.exit.mouth, zone.exit.direction);
    let right = ahead.cross(Vec3::Y);
    match name {
        "observatory" => {
            // The stub runs straight out through the wall, then falls away to the right.
            let at = |s: f32, down: f32, across: f32| {
                mouth + ahead * (s - 4.52) - Vec3::Y * down + right * across
            };
            Gate::Chute(Chute::new(vec![
                mouth,
                at(5.4, 0.0, 0.0),
                at(6.5, 0.12, 0.0),
                at(7.7, 0.55, 0.3),
                at(8.8, 1.3, 1.0),
                at(9.6, 2.3, 2.0),
            ]))
        }
        "greenhouse" => Gate::Chute(
            Chute::new(vec![mouth, Vec3::new(mouth.x, mouth.y, -16.5)]).with_radius(0.72),
        ),
        "cinema" => {
            let run = |s: f32| {
                let d = (s - 2.3_f32).max(0.0);
                mouth + Vec3::new(-s, -0.09 * d * d, -0.07 * d * d)
            };
            Gate::Chute(Chute::new((0..=23).map(|i| run(i as f32 * 0.2)).collect()))
        }
        // The tram: the door in the rear bulkhead of the car, half a metre behind the place
        // the zone gives as the start of the ride.
        "depot" => Gate::Door(Door::new(
            Vec3::new(mouth.x, mouth.y - 1.56, mouth.z + 0.5 + 0.075),
            ahead,
        )),
        _ => Gate::Chute(Chute::new(vec![mouth, mouth + ahead * 1.5])),
    }
}

/// How the ride that arrives in `zone` joins it; see [`way_out`].
fn way_in(name: &str, zone: &Zone) -> Gate {
    if let Some(gate) = &zone.way_in {
        return gate.clone();
    }
    let v = Vec3::new;
    match name {
        "observatory" => {
            // No door is modelled: one is hung on the wall behind the place of arrival.
            let feet = zone.arrival.position;
            let out = Vec3::new(feet.x, 0.0, feet.z).normalize_or(Vec3::X);
            Gate::Door(Door::new(out * 4.9 + Vec3::Y * feet.y, -out))
        }
        "greenhouse" => {
            // Down through the roof and once and a quarter round the tower.
            let (tower, helix, top, pitch, turns) = (Vec2::new(-1.9, 5.7), 1.9, 5.35, 2.5, 1.25);
            let z = tower.y + helix;
            let mut points = vec![v(-9.4, 9.9, z), v(-6.6, 8.25, z), v(-4.5, 6.95, z)];
            points.push(v(-3.05, 5.85, z));
            for i in 0..=20 {
                let theta = turns * std::f32::consts::TAU * (1.0 - i as f32 / 20.0);
                points.push(v(
                    tower.x + helix * theta.cos(),
                    top - pitch * (turns - theta / std::f32::consts::TAU),
                    tower.y + helix * theta.sin(),
                ));
            }
            points.extend([v(0.0, 1.78, 4.5), v(0.0, 1.32, 3.3), v(0.0, 1.06, 2.3)]);
            Gate::Chute(Chute::new(smooth(&points, 4)).with_radius(0.72))
        }
        "cinema" => {
            let (a, b, c) = (v(8.4, 5.55, -3.7), v(5.3, 4.5, -5.5), v(3.15, 2.1, -7.75));
            let path = (0..=24)
                .map(|i| {
                    let t = i as f32 / 24.0;
                    a.lerp(b, t).lerp(b.lerp(c, t), t)
                })
                .collect();
            Gate::Chute(Chute::new(path).with_turn(-2.0))
        }
        "depot" => {
            let p = [
                v(-0.6, 6.5, 21.2),
                v(-0.6, 6.4, 17.8),
                v(-0.6, 2.9, 17.6),
                v(-0.6, 1.72, 15.4),
            ];
            let path = (0..=30)
                .map(|i| {
                    let t = i as f32 / 30.0;
                    let s = 1.0 - t;
                    p[0] * s * s * s
                        + p[1] * 3.0 * s * s * t
                        + p[2] * 3.0 * s * t * t
                        + p[3] * t * t * t
                })
                .collect();
            Gate::Chute(Chute::new(path).with_radius(0.74))
        }
        _ => {
            let pose = zone.arrival;
            let ahead = crate::zone::yaw_forward(pose.yaw);
            let lip = pose.position + Vec3::Y * 1.0 - ahead * 1.2;
            Gate::Chute(Chute::new(vec![lip - ahead * 1.5, lip]))
        }
    }
}

/// The mesh nodes of `scene` from the `before`-th on.
fn nodes_since(scene: &Scene, before: usize) -> Vec<NodeId> {
    scene.meshes()[before..].iter().map(|m| m.node).collect()
}

/// The nodes among `nodes` called `name`.
fn named(scene: &Scene, nodes: &[NodeId], name: &str) -> Vec<NodeId> {
    nodes
        .iter()
        .copied()
        .filter(|node| scene.graph().node(*node).is_some_and(|n| n.name == name))
        .collect()
}

/// Largest side of the box around `node`, or nothing when it has no shape.
fn extent(scene: &Scene, node: NodeId) -> Option<f32> {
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

fn build_sweep_segments(points: &[Vec3], radius: f32, close: bool) -> (Vec<SweepSegment>, Option<Aabb>) {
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
                let hit = self
                    .geometry
                    .to_mesh_data()
                    .raycast_world(ray, self.world, self.double_sided)?;
                (hit.distance <= max_t).then_some(hit.distance)
            }
        }
    }
}

fn raycast_instanced(
    mesh: &InstancedMesh,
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
    let geometry = mesh.geometry();
    let matrices = mesh.matrices();
    let (_, hit_t) = mesh
        .spatial_index()
        .raycast(local_origin, local_dir, local_max_t, |idx, best_t| {
            let m = *matrices.get(idx as usize)?;
            GeometryRayTarget::new(geometry, geom_aabb, m, double_sided).raycast(&local_ray, best_t)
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
        let local_aabb = entry.geometry.local_aabb();
        let target = GeometryRayTarget::new(
            &entry.geometry,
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
        let geom_aabb = entry.mesh.geometry().local_aabb();
        if let Some((at, far)) = sweep_candidate(&segments, &world_aabb, |ray, max_t| {
            raycast_instanced(&entry.mesh, geom_aabb.as_ref(), inv_world, ray, max_t)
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
fn intruders(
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
        for (node, at, far) in super::sweep::standing(scene, points, radius, own) {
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
            let small = super::sweep::standing(scene, part, radius, own);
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

/// Sorts what stands in a zone's tube into end caps, which stay hidden for good, and screens,
/// which are shown again and hidden only while the rider is inside.
fn screens(scene: &mut Scene, found: Vec<(NodeId, f32, f32)>, what: &str) -> Vec<(NodeId, f32)> {
    let mut kept = Vec::new();
    for (node, at, last) in found {
        let name = scene
            .graph()
            .node(node)
            .map_or_else(String::new, |n| n.name.clone());
        let size = extent(scene, node).unwrap_or(0.0);
        if size < CAP_SIZE {
            println!("  {what}: '{name}' ({size:.1} m) stands in the tube at {at:.1} m: removed");
        } else {
            println!(
                "  {what}: '{name}' ({size:.1} m) crosses the tube from {at:.1} to {last:.1} m: hidden while inside"
            );
            scene.set_visible(node, true);
            kept.push((node, last));
        }
    }
    kept
}

/// Removes the dark length and the plug with which the tube builder closes the end of the
/// link's own tube at `at`, where `back` points out of the tube: the ride carries on there.
fn open_course_end(scene: &mut Scene, at: Vec3, back: Vec3) {
    let doomed: Vec<NodeId> = scene
        .meshes()
        .iter()
        .map(|m| m.node)
        .filter(|node| {
            let name = scene.graph().node(*node).map(|n| n.name.as_str());
            if !matches!(name, Some("tube-sleeve" | "tube-end")) {
                return false;
            }
            scene.node_world_aabb(*node).is_some_and(|aabb| {
                let mid = (aabb.min + aabb.max) * 0.5 - at;
                let along = mid.dot(back);
                (2.0..=9.5).contains(&along) && (mid - back * along).length() < 2.5
            })
        })
        .collect();
    for node in doomed {
        scene.remove_node(node);
    }
}

/// Builds one tube end into the zone and the link. Returns the laid-out approach, the
/// zone's nodes and the link's nodes.
struct Built {
    way: Approach,
    zone_water: Vec<NodeId>,
    zone_screens: Vec<(NodeId, f32)>,
    link_screens: Vec<(NodeId, f32)>,
}

#[allow(
    clippy::too_many_arguments,
    reason = "one call per end; a struct would only rename them"
)]
fn build_tube_end(
    ctx: &mut BuildCtx<'_>,
    what: &str,
    zone: &mut Scene,
    link: &mut Scene,
    way: Approach,
    leaving: bool,
    ends: &slides::Ends,
    sleeve: &[Vec3],
) -> BuildResult<Built> {
    let course_radius = ends.style.radius;
    let color = if leaving {
        ends.colors.0
    } else {
        ends.colors.1
    };
    let light = way.light();
    let home = way.place.inverse();
    let style = super::tube::TubeStyle {
        radius: way.radius,
        sun_dir: light,
        ..ends.style
    };
    // The zone: a lining in the tube it models, and the hidden bend. Neither has an outer
    // wall there: the lining shows only from inside, so nothing new is seen from the room.
    let before = zone.meshes().len();
    let mut zone_nodes = join::add_tunnel(zone, ctx, way.modelled(leaving), &style, color)?;
    let bend_from = zone.meshes().len();
    zone_nodes.extend(join::add_tunnel(zone, ctx, way.bend(), &style, color)?);
    let all = nodes_since(zone, before);
    for node in named(zone, &all, "tube-section") {
        zone.remove_node(node);
    }
    zone_nodes.retain(|node| zone.graph().node(*node).is_some());
    let zone_water = named(zone, &nodes_since(zone, bend_from), "tube-water");
    let found = intruders(zone, &way.path, way.radius, &zone_nodes, way.hidden);
    let zone_screens = screens(zone, found, what);

    // The link: the same bend, moved to the end of the course, with its outer wall.
    let points: Vec<Vec3> = way.bend().iter().map(|p| home.point(*p)).collect();
    let style = super::tube::TubeStyle {
        sun_dir: home.direction(light),
        ..style
    };
    let mut link_nodes = join::add_tunnel(link, ctx, &points, &style, color)?;
    let (at, back) = if leaving {
        let n = points.len();
        (
            points[n - 1],
            (points[n - 2] - points[n - 1]).normalize_or(Vec3::Z),
        )
    } else {
        (points[0], (points[1] - points[0]).normalize_or(Vec3::Z))
    };
    open_course_end(link, at, back);
    // The course begins and ends in a dark steel sleeve. The lining carries on through it,
    // so the rider comes out of the building in a lit tube rather than through a black one.
    link_nodes.extend(join::add_tunnel(link, ctx, sleeve, &style, color)?);
    let (open, facing) = if leaving {
        let n = sleeve.len();
        (
            sleeve[n - 1],
            (sleeve[n - 1] - sleeve[n - 2]).normalize_or(Vec3::Z),
        )
    } else {
        (sleeve[0], (sleeve[0] - sleeve[1]).normalize_or(Vec3::Z))
    };
    if course_radius - way.radius > 0.01 {
        join::add_flange(link, ctx, open, facing, (way.radius, course_radius + 0.02))?;
    }
    // Whatever of the hillside stands in the bend or in the sleeve is found along both.
    let mut probe = points.clone();
    if leaving {
        probe.extend_from_slice(sleeve);
    } else {
        probe.splice(0..0, sleeve.iter().copied());
    }
    // Distances are wanted from the start of the approach: the sleeve at the top of an
    // arrival comes before it.
    let before = if leaving {
        way.length() - join::length(&points)
    } else {
        -SLEEVE
    };
    let link_screens: Vec<(NodeId, f32)> =
        intruders(link, &probe, way.radius, &link_nodes, (0, probe.len() - 1))
            .into_iter()
            .map(|(node, _, last)| (node, before + last))
            .collect();
    for (node, _) in &link_screens {
        link.set_visible(*node, true);
    }
    if !link_screens.is_empty() {
        println!(
            "  {what}: {} parts of the hillside cross the hidden bend: hidden while inside",
            link_screens.len()
        );
    }
    Ok(Built {
        way,
        zone_water,
        zone_screens,
        link_screens,
    })
}

/// Joins slide `index` to the zones at its ends.
fn join_slide(
    ctx: &mut BuildCtx<'_>,
    index: usize,
    link: &mut Link,
    from: Option<(&str, &mut Zone)>,
    to: Option<(&str, &mut Zone)>,
) -> BuildResult<Ends> {
    let ends = slides::ends(index);
    let course = link.rail.clone();
    let length = course.length();
    let section = ends.style.section_len;
    // The course's first and last metres, inside its steel sleeves.
    let sleeve = |from: f32| -> Vec<Vec3> {
        (0..=22)
            .map(|i| course.position(from + SLEEVE * i as f32 / 22.0))
            .collect()
    };

    let mut out = None;
    if let Some((name, zone)) = from
        && let Gate::Chute(chute) = way_out(name, zone)
    {
        let way = join::leave(&chute, course.position(0.0), course.tangent(0.0), section);
        let what = format!("{name} way out");
        out = Some(build_tube_end(
            ctx,
            &what,
            &mut zone.scene,
            &mut link.scene,
            way,
            true,
            &ends,
            &sleeve(0.0),
        )?);
    }
    let mut into = None;
    if let Some((name, zone)) = to
        && let Gate::Chute(chute) = way_in(name, zone)
    {
        let way = join::arrive(
            &chute,
            course.position(length),
            course.tangent(length),
            section,
        );
        let what = format!("{name} way in");
        into = Some(build_tube_end(
            ctx,
            &what,
            &mut zone.scene,
            &mut link.scene,
            way,
            false,
            &ends,
            &sleeve(length - SLEEVE),
        )?);
    }

    // One rail from the mouth in the first room to the lip in the second, in hill space.
    let mut points: Vec<Vec3> = Vec::new();
    let mut push = |p: Vec3| {
        if points.last().is_none_or(|last| (p - *last).length() > 0.08) {
            points.push(p);
        }
    };
    let mut lead = 0.0;
    if let Some(built) = &out {
        let home = built.way.place.inverse();
        built.way.path.iter().for_each(|p| push(home.point(*p)));
        lead = built.way.length();
    }
    course.points().iter().for_each(|p| push(*p));
    if let Some(built) = &into {
        let home = built.way.place.inverse();
        built.way.path.iter().for_each(|p| push(home.point(*p)));
        let n = points.len();
        let on = (points[n - 1] - points[n - 2]).normalize_or(Vec3::Z);
        let lip = points[n - 1];
        for k in 1..=4 {
            points.push(lip + on * (RUN_ON * k as f32 / 4.0));
        }
    }
    let rail = Rail::from_curve(&CatmullRomCurve::new(points), 0.3);
    let total = rail.length();
    let tail = into.as_ref().map_or(0.0, |b| b.way.length() + RUN_ON);
    // The course keeps its place between the two approaches, whatever resampling did.
    let course_len = total - lead - tail;
    let at = |metres: f32| (lead + metres / length * course_len) / total;
    let gaze: Vec<Gaze> = ends
        .gaze
        .iter()
        .map(|(s, yaw, pitch)| Gaze {
            at: at(*s),
            yaw: *yaw,
            pitch: *pitch,
        })
        .collect();
    link.ride = link.ride.with_gaze(&gaze);
    for mark in &mut link.marks {
        mark.at = at(mark.at * length);
    }
    link.rail = rail;

    let finish = |built: Built, start: f32| {
        End::Tube(TubeEnd {
            span: (start, start + built.way.length()),
            swap: start + built.way.swap,
            place: built.way.place,
            zone_screens: built
                .zone_screens
                .into_iter()
                .map(|(node, at)| (node, start + at))
                .collect(),
            zone_water: built.zone_water,
            link_screens: built
                .link_screens
                .into_iter()
                .map(|(node, at)| (node, start + at))
                .collect(),
        })
    };
    Ok(Ends {
        out: out.map_or(End::Open, |b| finish(b, 0.0)),
        into: into.map_or(End::Open, |b| finish(b, lead + course_len)),
    })
}

/// Joins the tram to the zones at its ends: one door in the car, and its twin in each zone.
fn join_tram(
    ctx: &mut BuildCtx<'_>,
    link: &mut Link,
    from: Option<(&str, &mut Zone)>,
    to: Option<(&str, &mut Zone)>,
) -> BuildResult<Ends> {
    let Some(car) = link.carriage else {
        return Ok(Ends::OPEN);
    };
    let car_leaf = door::add_leaf(&mut link.scene, ctx, Some(car), &tram::boarding_door())?;
    let mut ends = Ends::OPEN;
    if let Some((name, zone)) = from
        && let Gate::Door(door) = way_out(name, zone)
    {
        let zone_leaf = door::add_leaf(&mut zone.scene, ctx, None, &door)?;
        ends.out = End::Door(DoorEnd {
            zone_leaf,
            car_leaf,
        });
    }
    if let Some((name, zone)) = to
        && let Gate::Door(door) = way_in(name, zone)
    {
        // Passengers leave the car against the way its door was hung, so the zone's leaf is
        // hung against the way they walk in: both are then seen from the same face.
        let hung = Door {
            through: -door.through,
            ..door
        };
        let zone_leaf = door::add_leaf(&mut zone.scene, ctx, None, &hung)?;
        ends.into = End::Door(DoorEnd {
            zone_leaf,
            car_leaf,
        });
    }
    Ok(ends)
}

/// Joins link `index` to the zone it leaves and the zone it arrives in (each with its name),
/// where they are loaded. Call after the scenes are lit: nothing added here is baked.
pub fn join(
    ctx: &mut BuildCtx<'_>,
    index: usize,
    link: &mut Link,
    from: Option<(&str, &mut Zone)>,
    to: Option<(&str, &mut Zone)>,
) -> BuildResult<Ends> {
    if link.carriage.is_some() {
        join_tram(ctx, link, from, to)
    } else {
        join_slide(ctx, index, link, from, to)
    }
}

#[cfg(test)]
#[path = "seam_tests.rs"]
mod tests;
