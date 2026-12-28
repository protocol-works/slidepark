//! Small modelling helpers for puzzle props, shared by every zone's `puzzle.rs`: merge a few
//! primitives into one mesh and add it to the scene as a prop that can move.

#![allow(
    dead_code,
    reason = "a toolkit for the zones' puzzle files; not every helper is used by every zone"
)]

use relic::core::{Vertex, cylinder_mesh, lathe_mesh, sphere_mesh, torus_mesh, tube_mesh};
use relic::prelude::*;

use super::spec::{Effect, EffectKind, Pose3, Trigger};
use crate::assets::uv;

/// Primitives merged into one mesh, modelled around the origin.
#[derive(Default)]
pub struct Parts {
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Parts {
    /// Nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds `mesh` placed by `world`. A mesh that would overflow the index range is skipped.
    pub fn add(&mut self, mesh: &MeshData, world: Mat4) -> &mut Self {
        if self.vertices.len() + mesh.vertices.len() > u16::MAX as usize {
            return self;
        }
        let base = self.vertices.len() as u16;
        let normal_matrix = world.inverse().transpose();
        for v in &mesh.vertices {
            let p = world.transform_point3(Vec3::from(v.pos));
            let n = normal_matrix
                .transform_vector3(Vec3::from(v.normal))
                .normalize_or(Vec3::Y);
            self.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), v.uv));
        }
        self.indices.extend(mesh.indices.iter().map(|i| base + i));
        self
    }

    /// A box of `size` (metre UVs) centred on `at`.
    pub fn cuboid(&mut self, size: Vec3, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(
            &uv::box_m(size),
            Mat4::from_rotation_translation(rotation, at),
        )
    }

    /// A box of `size` with its edges rounded to `radius` (metre UVs) centred on `at`.
    pub fn block(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(
            &uv::rounded_box_m(size, radius, 3),
            Mat4::from_rotation_translation(rotation, at),
        )
    }

    /// An ellipsoid with the half extents `half`.
    pub fn egg(&mut self, half: Vec3, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(
            &sphere_mesh(1.0, 14, 22),
            Mat4::from_scale_rotation_translation(half, rotation, at),
        )
    }

    /// A small ball of radius `r`, such as a knuckle or a rivet, with few corners.
    pub fn bead(&mut self, r: f32, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(
            &sphere_mesh(1.0, 6, 10),
            Mat4::from_scale_rotation_translation(Vec3::splat(r), rotation, at),
        )
    }

    /// A solid turned on a lathe: `profile` lists `(radius, height)` from the bottom up, standing
    /// at `at` with its axis turned from `+Y` by `rotation` (metre UVs).
    pub fn turned(
        &mut self,
        profile: &[(f32, f32)],
        sides: u32,
        at: Vec3,
        rotation: Quat,
    ) -> &mut Self {
        let points: Vec<Vec2> = profile.iter().map(|(r, y)| Vec2::new(*r, *y)).collect();
        let mut mesh = lathe_mesh(&points, &LatheOptions::new(sides));
        let widest = profile.iter().fold(0.0_f32, |m, (r, _)| m.max(*r));
        let length: f32 = points.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] * std::f32::consts::TAU * widest, v.uv[1] * length];
        }
        self.add(&mesh, Mat4::from_rotation_translation(rotation, at))
    }

    /// A round pipe, hose, rope or bent rail through `points` in a smooth curve.
    pub fn bent(&mut self, points: &[Vec3], radius: f32, sides: u32) -> &mut Self {
        if points.len() < 2 {
            return self;
        }
        let length: f32 = points.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        let options = TubeOptions::new(radius)
            .with_radial_segments(sides)
            .with_tubular_segments((points.len() as u32 * 7).min(160));
        let mut mesh = tube_mesh(&CatmullRomCurve::new(points.to_vec()), &options);
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] * length, v.uv[1] * std::f32::consts::TAU * radius];
        }
        self.add(&mesh, Mat4::IDENTITY)
    }

    /// A flat band (webbing, a leather strap, a steel hoop) through `points`, `width` wide along
    /// `side` and `thick` through.
    pub fn strap(&mut self, points: &[Vec3], side: Vec3, width: f32, thick: f32) -> &mut Self {
        let side = side.normalize_or(Vec3::Y);
        let last = points.len().saturating_sub(1);
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        let mut along = 0.0;
        for (i, p) in points.iter().enumerate() {
            let way = points[(i + 1).min(last)] - points[i.saturating_sub(1)];
            let out = way.cross(side).normalize_or(Vec3::Y);
            if i > 0 {
                along += (*p - points[i - 1]).length();
            }
            for (normal, a, b) in [
                (out, -1.0, 1.0),
                (side, 1.0, 1.0),
                (-out, 1.0, -1.0),
                (-side, -1.0, -1.0),
            ] {
                // Each face has its own two vertices, so its edges stay crisp.
                let edge = |s: f32, o: f32| *p + side * (s * width * 0.5) + out * (o * thick * 0.5);
                let (from, to) = if normal == out || normal == -out {
                    (edge(a, b), edge(-a, b))
                } else {
                    (edge(a, b), edge(a, -b))
                };
                mesh.vertices.push(Vertex::new(
                    from.to_array(),
                    normal.to_array(),
                    [along, 0.0],
                ));
                mesh.vertices.push(Vertex::new(
                    to.to_array(),
                    normal.to_array(),
                    [along, width],
                ));
            }
        }
        for i in 0..last as u16 {
            for face in 0..4 {
                let a = i * 8 + face * 2;
                let (b, c, d) = (a + 1, a + 8, a + 9);
                let corner = |k: u16| Vec3::from(mesh.vertices[usize::from(k)].pos);
                let facing = (corner(b) - corner(a)).cross(corner(c) - corner(a));
                let normal = Vec3::from(mesh.vertices[usize::from(a)].normal);
                if facing.dot(normal) > 0.0 {
                    mesh.indices.extend([a, b, c, c, b, d]);
                } else {
                    mesh.indices.extend([a, c, b, c, d, b]);
                }
            }
        }
        self.add(&mesh, Mat4::IDENTITY)
    }

    /// A round bar from `a` to `b`.
    pub fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32) -> &mut Self {
        self.cone(a, b, radius, radius, sides)
    }

    /// A round bar from `a` (radius `ra`) to `b` (radius `rb`).
    pub fn cone(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, sides: u32) -> &mut Self {
        let length = (b - a).length();
        if length < 1e-5 {
            return self;
        }
        let rotation = Quat::from_rotation_arc(Vec3::Y, (b - a) / length);
        let mut mesh = cylinder_mesh(rb, ra, length, sides, false);
        // Metre UVs: around the bar and along it.
        let around = std::f32::consts::TAU * ra.max(rb);
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] * around, v.uv[1] * length];
        }
        self.add(
            &mesh,
            Mat4::from_rotation_translation(rotation, (a + b) * 0.5),
        )
    }

    /// A ring of `radius` and tube radius `tube` about `axis`, centred on `at`.
    pub fn ring(&mut self, at: Vec3, axis: Vec3, radius: f32, tube: f32) -> &mut Self {
        let rotation = Quat::from_rotation_arc(Vec3::Z, axis.normalize_or(Vec3::Z));
        let mut mesh = torus_mesh(radius, tube, 8, 28);
        let around = std::f32::consts::TAU * radius;
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] * around, v.uv[1] * tube * 6.0];
        }
        self.add(&mesh, Mat4::from_rotation_translation(rotation, at))
    }

    /// A curved or flat sheet of `across` by `along` patches: `point` gives the place and the
    /// texture coordinates at `(u, v)`, both from 0 to 1. It faces the way `u` crossed with `v`
    /// points.
    pub fn sheet(
        &mut self,
        across: u32,
        along: u32,
        point: impl Fn(f32, f32) -> (Vec3, [f32; 2]),
    ) -> &mut Self {
        const E: f32 = 1e-3;
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for j in 0..=along {
            for i in 0..=across {
                let (u, v) = (i as f32 / across as f32, j as f32 / along as f32);
                let (at, uv) = point(u, v);
                let du = point((u + E).min(1.0), v).0 - point((u - E).max(0.0), v).0;
                let dv = point(u, (v + E).min(1.0)).0 - point(u, (v - E).max(0.0)).0;
                let normal = du.cross(dv).normalize_or(Vec3::Y);
                mesh.vertices
                    .push(Vertex::new(at.to_array(), normal.to_array(), uv));
            }
        }
        for j in 0..along {
            for i in 0..across {
                let a = (j * (across + 1) + i) as u16;
                let (b, c, d) = (a + 1, a + across as u16 + 1, a + across as u16 + 2);
                mesh.indices.extend([a, b, d, a, d, c]);
            }
        }
        self.add(&mesh, Mat4::IDENTITY)
    }

    /// A flat picture centred on `at`, from edge to edge `right` and `up`, showing the part
    /// `[left, top, right, bottom]` of the texture.
    pub fn card(&mut self, at: Vec3, right: Vec3, up: Vec3, part: [f32; 4]) -> &mut Self {
        let [x0, y0, x1, y1] = part;
        self.sheet(1, 1, |u, v| {
            let uv = [x0 + (x1 - x0) * u, y1 + (y0 - y1) * v];
            (at + right * (u - 0.5) + up * (v - 0.5), uv)
        })
    }

    /// A round picture centred on `at`, or a ring from `hole` (a share of the radius) outwards.
    /// `right` and `up` reach from its middle to its edge; `part` is its square of the texture.
    pub fn dial(
        &mut self,
        at: Vec3,
        right: Vec3,
        up: Vec3,
        hole: f32,
        part: [f32; 4],
    ) -> &mut Self {
        let [x0, y0, x1, y1] = part;
        let hole = hole.max(0.004);
        self.sheet(1, 40, |u, v| {
            let (r, turn) = (hole + (1.0 - hole) * u, v * std::f32::consts::TAU);
            let (x, y) = (r * turn.cos(), r * turn.sin());
            let uv = [
                x0 + (x1 - x0) * (0.5 + 0.5 * x),
                y0 + (y1 - y0) * (0.5 - 0.5 * y),
            ];
            (at + right * x + up * y, uv)
        })
    }

    /// The merged mesh.
    pub fn mesh(self) -> MeshData {
        MeshData::new(self.vertices, self.indices)
    }

    /// Adds the merged mesh to `scene` at `pose`.
    pub fn spawn(
        self,
        scene: &mut Scene,
        material: StandardMaterial,
        name: &str,
        pose: Pose3,
    ) -> NodeId {
        scene.add(
            Mesh::new(Geometry::custom(self.mesh()), material)
                .with_name(name)
                .with_position(pose.position)
                .with_rotation(pose.rotation),
        )
    }
}

/// A plain painted or metal surface for small props, without the engine's rim glow.
pub fn plain(hex: u32, roughness: f32, metallic: f32) -> StandardMaterial {
    StandardMaterial::from_hex(hex)
        .with_roughness(roughness)
        .with_metallic(metallic)
        .with_rim(0.0)
}

/// Adds a copy of the mesh `node` in the same place, under the same baked light, with another
/// `material`: the same wall freshly painted, the same floor dry. Show one or the other, never
/// both.
pub fn twin(scene: &mut Scene, node: NodeId, material: StandardMaterial) -> Option<NodeId> {
    let name = scene.graph().node(node)?.name.clone();
    let (scale, rotation, position) = scene.world_matrix(node).to_scale_rotation_translation();
    let entry = scene.meshes().iter().find(|m| m.node == node)?;
    let mut mesh = Mesh::new(entry.geometry.clone(), material)
        .with_name(name)
        .with_position(position)
        .with_rotation(rotation)
        .with_scale(scale)
        .with_cast_shadow(entry.cast_shadow)
        .with_receive_shadow(entry.receive_shadow)
        .with_pickable(entry.pickable);
    mesh.lightmap = entry.lightmap;
    Some(scene.add(mesh))
}

/// The effects that show every mesh called `name` only while `before` holds, and while `after`
/// holds a twin of it in the material `change` makes of its own.
pub fn swap(
    scene: &mut Scene,
    name: &str,
    (before, after): (Trigger, Trigger),
    change: impl Fn(StandardMaterial) -> StandardMaterial,
) -> Vec<Effect> {
    let nodes = find(scene, name);
    swap_all(scene, &nodes, (before, after), change)
}

/// [`swap`] for the meshes `nodes`.
pub fn swap_all(
    scene: &mut Scene,
    nodes: &[NodeId],
    (before, after): (Trigger, Trigger),
    change: impl Fn(StandardMaterial) -> StandardMaterial,
) -> Vec<Effect> {
    let mut effects = Vec::new();
    for &node in nodes {
        let own = scene.meshes().iter().find(|m| m.node == node);
        let Some(material) = own.map(|m| change(m.material)) else {
            continue;
        };
        if let Some(other) = twin(scene, node, material) {
            effects.push(Effect::new(before, 0.0, EffectKind::Show(node)));
            effects.push(Effect::new(after, 0.0, EffectKind::Show(other)));
        }
    }
    effects
}

/// `own` under a new coat of paint: one clean colour over the same relief.
pub fn repainted(own: StandardMaterial, hex: u32, roughness: f32) -> StandardMaterial {
    let mut new = own
        .with_color_hex(hex)
        .with_roughness(roughness)
        .with_metallic(0.0)
        .with_clearcoat(0.3, 0.3);
    new.albedo_map = None;
    new
}

/// `own` scrubbed: its own picture, `by` times as bright.
pub fn scrubbed(mut own: StandardMaterial, by: f32) -> StandardMaterial {
    own.color = own.color.map(|c| c * by);
    own
}

/// Every mesh of `scene` made of `material`, told by its picture and its colour: for zones that
/// merge their meshes by material and give them no names.
pub fn made_of(scene: &Scene, material: StandardMaterial) -> Vec<NodeId> {
    scene
        .meshes()
        .iter()
        .filter(|m| {
            m.material.albedo_map == material.albedo_map && m.material.color == material.color
        })
        .map(|m| m.node)
        .collect()
}

/// The effects that show every mesh called `name` only while `state` holds.
pub fn only(scene: &Scene, name: &str, state: Trigger) -> Vec<Effect> {
    find(scene, name)
        .into_iter()
        .map(|node| Effect::new(state, 0.0, EffectKind::Show(node)))
        .collect()
}

/// Every mesh node of `scene` called `name`: how a puzzle takes hold of something the zone
/// built (the water in a slide mouth, a lamp) without the zone handing it over.
pub fn find(scene: &Scene, name: &str) -> Vec<NodeId> {
    find_all(scene, |called| called == name)
}

/// Lets the light through what is called by a name that `wanted` accepts.
pub fn lets_light_through(scene: &mut Scene, wanted: impl Fn(&str) -> bool) {
    for node in find_all(scene, wanted) {
        if let Some(mesh) = scene.mesh_mut(node) {
            mesh.cast_shadow = false;
        }
    }
}

/// Every node whose name `wanted` accepts.
pub fn find_all(scene: &Scene, wanted: impl Fn(&str) -> bool) -> Vec<NodeId> {
    scene
        .graph()
        .iter()
        .filter(|(_, node)| wanted(&node.name))
        .map(|(id, _)| id)
        .collect()
}
