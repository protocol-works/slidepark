//! Small modelling kit for Phase Two: merged meshes, sheets over a grid, swept profiles and a
//! repeatable source of chance.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::uv;
use crate::interact::kit::Parts;

/// Most vertices put into one merged mesh (the engine's indices are 16 bit).
const CHUNK: usize = 60_000;

/// Collects placed pieces of one material into as few meshes as the index size allows.
#[derive(Default)]
pub struct Batch {
    done: Vec<MeshData>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Batch {
    /// Nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    fn flush(&mut self) {
        if !self.indices.is_empty() {
            let vertices = std::mem::take(&mut self.vertices);
            self.done
                .push(MeshData::new(vertices, std::mem::take(&mut self.indices)));
        }
        self.vertices.clear();
    }

    /// Adds `mesh` placed by `world`, keeping its texture coordinates.
    pub fn add(&mut self, mesh: &MeshData, world: Mat4) -> &mut Self {
        if mesh.vertices.len() > CHUNK {
            return self;
        }
        if self.vertices.len() + mesh.vertices.len() > CHUNK {
            self.flush();
        }
        let base = self.vertices.len() as u16;
        let turned = world.inverse().transpose();
        for v in &mesh.vertices {
            let p = world.transform_point3(Vec3::from(v.pos));
            let n = turned
                .transform_vector3(Vec3::from(v.normal))
                .normalize_or(Vec3::Y);
            self.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), v.uv));
        }
        let mirrored = world.determinant() < 0.0;
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = *tri;
            let tri = if mirrored { [a, c, b] } else { [a, b, c] };
            self.indices.extend(tri.map(|i| base + i));
        }
        self
    }

    /// Adds everything another one holds.
    pub fn add_all(&mut self, other: Self) -> &mut Self {
        for mesh in other.finish() {
            self.add(&mesh, Mat4::IDENTITY);
        }
        self
    }

    /// Adds `mesh` at `at` turned by `rotation`.
    pub fn at(&mut self, mesh: &MeshData, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(mesh, Mat4::from_rotation_translation(rotation, at))
    }

    /// Adds what `parts` holds, where it was modelled.
    pub fn parts(&mut self, parts: Parts) -> &mut Self {
        self.add(&parts.mesh(), Mat4::IDENTITY)
    }

    /// A square-edged box with metre UVs.
    pub fn cuboid(&mut self, size: Vec3, at: Vec3, rotation: Quat) -> &mut Self {
        self.at(&uv::box_m(size), at, rotation)
    }

    /// A box whose edges are rounded to `radius`, with metre UVs: the smaller, the simpler.
    pub fn block(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self {
        self.at(&eased(size, radius), at, rotation)
    }

    /// A round bar from `a` to `b` without end caps worth looking at.
    pub fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32) -> &mut Self {
        let mut one = Parts::new();
        one.rod(a, b, radius, sides);
        self.parts(one)
    }

    /// The merged meshes.
    pub fn finish(mut self) -> Vec<MeshData> {
        self.flush();
        self.done
    }

    /// Adds the merged meshes to `scene` and returns their nodes.
    pub fn spawn(
        self,
        scene: &mut Scene,
        material: StandardMaterial,
        name: &str,
        cast_shadow: bool,
    ) -> Vec<NodeId> {
        let meshes = self.finish().into_iter();
        meshes
            .map(|mesh| {
                scene.add(
                    Mesh::new(Geometry::custom(mesh), material)
                        .with_name(name)
                        .with_cast_shadow(cast_shadow),
                )
            })
            .collect()
    }
}

/// A box with its edges taken off to `radius`: one bevel that is shaded round for the thin ones,
/// more for the fat. Metre UVs, as [`uv::box_m`].
pub fn eased(size: Vec3, radius: f32) -> MeshData {
    if radius >= 0.009 {
        return uv::rounded_box_m(size, radius, if radius < 0.03 { 1 } else { 2 });
    }
    let half = size.abs() * 0.5;
    let flat = (half - radius).max(Vec3::ZERO);
    // Every corner three times, once for each face it belongs to.
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for axis in 0..3 {
        for bits in 0..8 {
            let sign = Vec3::new(
                (bits & 1) as f32,
                (bits >> 1 & 1) as f32,
                (bits >> 2 & 1) as f32,
            ) * 2.0
                - 1.0;
            let mut p = flat * sign;
            p[axis] = half[axis] * sign[axis];
            let mut normal = Vec3::ZERO;
            normal[axis] = sign[axis];
            let q = p + half;
            let uv = [[q.z, size.y - q.y], [q.x, q.z], [q.x, size.y - q.y]][axis];
            mesh.vertices
                .push(Vertex::new(p.to_array(), normal.to_array(), uv));
        }
    }
    let at = |axis: usize, bits: usize| (axis * 8 + bits) as u16;
    for axis in 0..3 {
        let (a, b) = (1 << ((axis + 1) % 3), 1 << ((axis + 2) % 3));
        for side in [0, 1 << axis] {
            let [p, q, r, s] = [side, side | a, side | b, side | a | b].map(|bits| at(axis, bits));
            mesh.indices.extend([p, q, r, r, q, s]);
        }
        // The four edges that run along this axis lie between the faces of the other two.
        for corner in [0, a, b, a | b] {
            let (one, two) = ((axis + 1) % 3, (axis + 2) % 3);
            let [p, q] = [corner, corner | 1 << axis].map(|bits| at(one, bits));
            let [r, s] = [corner, corner | 1 << axis].map(|bits| at(two, bits));
            mesh.indices.extend([p, q, r, r, q, s]);
        }
    }
    for bits in 0..8 {
        mesh.indices.extend([0, 1, 2].map(|axis| at(axis, bits)));
    }
    fix_winding(&mut mesh);
    mesh
}

/// A thin round bar or wire that goes straight from each of `points` to the next.
pub fn wire(points: &[Vec3], radius: f32, sides: u32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let last = points.len().saturating_sub(1);
    let (mut side, mut gone) = (Vec3::ZERO, 0.0);
    for (i, p) in points.iter().enumerate() {
        let before = points[i.saturating_sub(1)];
        let way = (points[(i + 1).min(last)] - before).normalize_or(Vec3::Y);
        side = (side - way * side.dot(way)).normalize_or(way.any_orthonormal_vector());
        let up = way.cross(side);
        gone += (*p - before).length();
        for k in 0..=sides {
            let a = k as f32 / sides as f32 * TAU;
            let n = side * a.cos() + up * a.sin();
            mesh.vertices.push(Vertex::new(
                (*p + n * radius).to_array(),
                n.to_array(),
                [gone, a * radius],
            ));
        }
    }
    let across = sides + 1;
    for i in 0..last as u32 {
        for k in 0..sides {
            let j = i * across + k;
            mesh.indices.extend(
                [j, j + 1, j + across, j + across, j + 1, j + across + 1].map(|v| v as u16),
            );
        }
    }
    fix_winding(&mut mesh);
    mesh
}

/// [`eased`] boxes for things modelled as [`Parts`].
pub trait Eased {
    /// A box with its edges taken off.
    fn eased(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self;
}

impl Eased for Parts {
    fn eased(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(
            &eased(size, radius),
            Mat4::from_rotation_translation(rotation, at),
        )
    }
}

/// Turns every triangle to face the way its vertex normals point.
pub fn fix_winding(mesh: &mut MeshData) {
    let vertices = &mesh.vertices;
    for tri in mesh.indices.as_chunks_mut::<3>().0 {
        let p = |i: u16| Vec3::from(vertices[i as usize].pos);
        let n = |i: u16| Vec3::from(vertices[i as usize].normal);
        let face = (p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0]));
        if face.dot(n(tri[0]) + n(tri[1]) + n(tri[2])) < 0.0 {
            tri.swap(1, 2);
        }
    }
}

/// A sheet of `across` by `along` cells: `point(u, v)` with `u` and `v` in `0..=1` gives each
/// corner and its texture coordinate. Normals are worked out from the surface, on the side of
/// `d/du x d/dv`.
pub fn sheet(across: u32, along: u32, point: impl Fn(f32, f32) -> (Vec3, [f32; 2])) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let (du, dv) = (0.35 / across as f32, 0.35 / along as f32);
    for j in 0..=along {
        let v = j as f32 / along as f32;
        for i in 0..=across {
            let u = i as f32 / across as f32;
            let (p, uv) = point(u, v);
            let (u0, u1) = ((u - du).max(0.0), (u + du).min(1.0));
            let (v0, v1) = ((v - dv).max(0.0), (v + dv).min(1.0));
            let a = point(u1, v).0 - point(u0, v).0;
            let b = point(u, v1).0 - point(u, v0).0;
            let normal = a.cross(b).normalize_or(Vec3::Y);
            mesh.vertices
                .push(Vertex::new(p.to_array(), normal.to_array(), uv));
        }
    }
    let stride = across + 1;
    for j in 0..along {
        for i in 0..across {
            let a = j * stride + i;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, b, c, b, d, c].map(|k| k as u16));
        }
    }
    fix_winding(&mut mesh);
    mesh
}

/// A flat outline in the X-Y plane (`(x, y)`, anticlockwise) pulled along Z by `length` and
/// centred on it, with metre UVs: `u` along Z, `v` round the outline. `creased` outlines keep a
/// hard edge at every corner.
pub fn extrude(outline: &[(f32, f32)], length: f32, creased: bool) -> MeshData {
    let n = outline.len();
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let at = |i: usize| Vec2::new(outline[i % n].0, outline[i % n].1);
    let out = |a: Vec2, b: Vec2| Vec2::new(b.y - a.y, a.x - b.x).normalize_or(Vec2::Y);
    let half = length * 0.5;
    let mut round = 0.0;
    for i in 0..n {
        let (a, b) = (at(i), at(i + 1));
        let flat = out(a, b);
        let (na, nb) = if creased {
            (flat, flat)
        } else {
            let before = out(at(i + n - 1), a);
            let after = out(b, at(i + 2));
            (
                (flat + before).normalize_or(flat),
                (flat + after).normalize_or(flat),
            )
        };
        let next = round + (b - a).length();
        let base = mesh.vertices.len() as u16;
        for (p, normal, v) in [(a, na, round), (b, nb, next)] {
            for z in [-half, half] {
                let normal = [normal.x, normal.y, 0.0];
                mesh.vertices
                    .push(Vertex::new([p.x, p.y, z], normal, [z + half, v]));
            }
        }
        mesh.indices.extend([0, 1, 2, 2, 1, 3].map(|k| base + k));
        round = next;
    }
    // Ends, as a fan about the middle: good for outlines that are near enough convex.
    let middle = (0..n).map(at).sum::<Vec2>() / n as f32;
    for z in [-half, half] {
        let normal = [0.0, 0.0, z.signum()];
        let base = mesh.vertices.len() as u16;
        mesh.vertices.push(Vertex::new(
            [middle.x, middle.y, z],
            normal,
            middle.to_array(),
        ));
        for i in 0..n {
            let p = at(i);
            mesh.vertices
                .push(Vertex::new([p.x, p.y, z], normal, p.to_array()));
        }
        for i in 0..n as u16 {
            mesh.indices
                .extend([base, base + 1 + i, base + 1 + (i + 1) % n as u16]);
        }
    }
    fix_winding(&mut mesh);
    mesh
}

/// A hollow round tube of outer radius `radius` along the X axis, `length` long, whose wall is
/// `wall` thick, seen from outside, inside and at its ends. Metre UVs, `u` along it.
pub fn hollow(radius: f32, wall: f32, length: f32, sides: u32) -> MeshData {
    let half = length * 0.5;
    let inner = radius - wall;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut band = |(xa, ra): (f32, f32), (xb, rb): (f32, f32), facing: (f32, f32)| {
        let base = mesh.vertices.len() as u16;
        for k in 0..=sides {
            let a = k as f32 / sides as f32 * TAU;
            let (s, c) = a.sin_cos();
            for (x, r) in [(xa, ra), (xb, rb)] {
                let normal = [facing.0, c * facing.1, s * facing.1];
                let uv = [x + (r - radius), a * radius];
                mesh.vertices
                    .push(Vertex::new([x, c * r, s * r], normal, uv));
            }
        }
        for k in 0..sides as u16 {
            let i = base + k * 2;
            mesh.indices.extend([i, i + 1, i + 2, i + 2, i + 1, i + 3]);
        }
    };
    band((-half, radius), (half, radius), (0.0, 1.0));
    band((-half, inner), (half, inner), (0.0, -1.0));
    band((-half, inner), (-half, radius), (-1.0, 0.0));
    band((half, inner), (half, radius), (1.0, 0.0));
    fix_winding(&mut mesh);
    mesh
}

/// A profile of `(radius, height)` turned about the Y axis, in metre UVs (`u` round it, `v` along
/// the profile). It is seen from its right-hand side going along it: up the outside, down the
/// inside. Corners sharper than a third of a right angle stay sharp.
pub fn lathe(profile: &[(f32, f32)], sides: u32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let at = |i: usize| Vec2::new(profile[i].0, profile[i].1);
    let n = profile.len();
    let face = |i: usize| {
        let d = at(i + 1) - at(i);
        Vec2::new(d.y, -d.x).normalize_or(Vec2::X)
    };
    let widest = profile.iter().fold(0.0_f32, |m, p| m.max(p.0));
    let mut gone = 0.0;
    for i in 0..n.saturating_sub(1) {
        let own = face(i);
        let blend = |other: Vec2| {
            if own.dot(other) > 0.86 {
                (own + other).normalize_or(own)
            } else {
                own
            }
        };
        let na = if i > 0 { blend(face(i - 1)) } else { own };
        let nb = if i + 2 < n { blend(face(i + 1)) } else { own };
        let next = gone + (at(i + 1) - at(i)).length();
        let base = mesh.vertices.len() as u16;
        for k in 0..=sides {
            let a = k as f32 / sides as f32 * TAU;
            let (s, c) = a.sin_cos();
            for (p, m, v) in [(at(i), na, gone), (at(i + 1), nb, next)] {
                let normal = [m.x * c, m.y, m.x * s];
                mesh.vertices.push(Vertex::new(
                    [p.x * c, p.y, p.x * s],
                    normal,
                    [a * widest, v],
                ));
            }
        }
        for k in 0..sides as u16 {
            let j = base + k * 2;
            mesh.indices.extend([j, j + 1, j + 2, j + 2, j + 1, j + 3]);
        }
        gone = next;
    }
    fix_winding(&mut mesh);
    mesh
}

/// Leaves `nodes` out of the shadow maps: for what is too small, or too far from any lamp.
pub fn shadowless(scene: &mut Scene, nodes: &[NodeId]) {
    for node in nodes {
        if let Some(mesh) = scene.mesh_mut(*node) {
            mesh.cast_shadow = false;
        }
    }
}

/// Adds `mesh` to `scene` as a child of `parent`, so that it moves with it.
pub fn child(scene: &mut Scene, parent: NodeId, mesh: Mesh) -> NodeId {
    let node = scene.add(mesh);
    scene.graph_mut().set_parent(node, Some(parent));
    node
}

/// Changes the look of everything in `scene` that is made of `look`, once the bake has read it.
pub fn retouch(
    scene: &mut Scene,
    look: &StandardMaterial,
    change: impl Fn(&mut StandardMaterial),
) -> Vec<NodeId> {
    let made_of = |m: &&MeshEntry| m.material == *look;
    let nodes: Vec<NodeId> = (scene.meshes().iter().filter(made_of))
        .map(|m| m.node)
        .collect();
    for node in &nodes {
        if let Some(look) = scene.material_mut(*node) {
            change(look);
        }
    }
    nodes
}

/// A deterministic source of chance: the same numbers every build.
#[derive(Clone, Copy)]
pub struct Rng(u32);

impl Rng {
    /// A source seeded with `seed`.
    pub const fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453))
    }

    /// The next value in `0.0..1.0`.
    pub fn unit(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(747_796_405).wrapping_add(2_891_336_453);
        let word = ((self.0 >> ((self.0 >> 28) + 4)) ^ self.0).wrapping_mul(277_803_737);
        ((word >> 22) ^ word) as f32 / u32::MAX as f32
    }

    /// The next value in `lo..hi`.
    pub fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.unit()
    }

    /// The next value in `-amount..amount`.
    pub fn jitter(&mut self, amount: f32) -> f32 {
        self.range(-amount, amount)
    }
}

/// `0.0` below `a`, `1.0` above `b` and a smooth rise between them.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Undoes [`smooth`] from `0.0` to `1.0`: what the game has moved with a soft start and end tells
/// the time again.
pub fn unsmooth(k: f32) -> f32 {
    0.5 - ((1.0 - 2.0 * k.clamp(0.0, 1.0)).asin() / 3.0).sin()
}
