//! Small modelling kit for the observatory: mesh merging (so dense detail costs few draw
//! calls), metre-UV lathes and pipes, and a deterministic random number source.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::uv;

/// Most vertices put into one merged mesh (the engine's indices are 16 bit).
const CHUNK_VERTICES: usize = 60_000;

/// Collects transformed pieces into as few meshes as the index size allows.
#[derive(Default)]
pub struct Batch {
    done: Vec<MeshData>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Batch {
    /// An empty batch.
    pub fn new() -> Self {
        Self::default()
    }

    fn flush(&mut self) {
        if !self.indices.is_empty() {
            self.done.push(MeshData::new(
                std::mem::take(&mut self.vertices),
                std::mem::take(&mut self.indices),
            ));
        }
        self.vertices.clear();
    }

    /// Adds `mesh` placed by `world`, keeping its texture coordinates.
    pub fn add(&mut self, mesh: &MeshData, world: Mat4) -> &mut Self {
        if mesh.vertices.len() > CHUNK_VERTICES {
            return self;
        }
        if self.vertices.len() + mesh.vertices.len() > CHUNK_VERTICES {
            self.flush();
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
        let mirrored = world.determinant() < 0.0;
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = *tri;
            let tri = if mirrored { [a, c, b] } else { [a, b, c] };
            self.indices.extend(tri.map(|i| base + i));
        }
        self
    }

    /// Adds `mesh` at `position` turned by `rotation`.
    pub fn at(&mut self, mesh: &MeshData, position: Vec3, rotation: Quat) -> &mut Self {
        self.add(mesh, Mat4::from_rotation_translation(rotation, position))
    }

    /// Adds a box of `size` with metre UVs.
    pub fn cuboid(&mut self, size: Vec3, position: Vec3, rotation: Quat) -> &mut Self {
        self.at(&uv::box_m(size), position, rotation)
    }

    /// Adds a round bar of `radius` from `a` to `b`.
    pub fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32) -> &mut Self {
        let length = (b - a).length();
        if length < 1e-5 {
            return self;
        }
        let mut mesh = cylinder_mesh(radius, radius, length, sides, false);
        metre_uvs(&mut mesh, TAU * radius, length);
        self.add(&mesh, along(a, b))
    }

    /// Adds a square bar `width` by `depth` from `a` to `b`; `depth` lies along `side`.
    pub fn bar(&mut self, a: Vec3, b: Vec3, width: f32, depth: f32, side: Vec3) -> &mut Self {
        let axis = b - a;
        let length = axis.length();
        if length < 1e-5 {
            return self;
        }
        let y = axis / length;
        let z = (side - y * side.dot(y)).normalize_or(y.any_orthonormal_vector());
        let x = y.cross(z);
        let world = Mat4::from_cols(
            x.extend(0.0),
            y.extend(0.0),
            z.extend(0.0),
            ((a + b) * 0.5).extend(1.0),
        );
        self.add(&uv::box_m(Vec3::new(width, length, depth)), world)
    }

    /// The merged meshes.
    pub fn finish(mut self) -> Vec<MeshData> {
        self.flush();
        self.done
    }

    /// Adds the merged meshes to `scene` with `material` and returns their nodes.
    pub fn spawn(
        self,
        scene: &mut Scene,
        material: StandardMaterial,
        name: &str,
        cast_shadow: bool,
    ) -> Vec<NodeId> {
        self.finish()
            .into_iter()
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

/// The transform that carries a mesh built along `+Y` and centred on the origin onto the
/// segment from `a` to `b`.
pub fn along(a: Vec3, b: Vec3) -> Mat4 {
    let rotation = Quat::from_rotation_arc(Vec3::Y, (b - a).normalize_or(Vec3::Y));
    Mat4::from_rotation_translation(rotation, (a + b) * 0.5)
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

/// A surface of revolution like [`lathe`], swept only from `angle` by `sweep` radians around
/// the room (the same angles as `wall_point`).
pub fn lathe_arc(profile: &[(f32, f32)], segments: u32, angle: f32, sweep: f32) -> MeshData {
    let points: Vec<Vec2> = profile.iter().map(|&(r, y)| Vec2::new(r, y)).collect();
    let length: f32 = points.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let widest = points.iter().map(|p| p.x).fold(0.0, f32::max);
    // The engine measures its sweep from +Z towards +X; the room's angles run from +X to +Z.
    let options = LatheOptions::new(segments).with_arc(std::f32::consts::FRAC_PI_2 - angle, -sweep);
    let mut mesh = lathe_mesh(&points, &options);
    metre_uvs(&mut mesh, sweep.abs() * widest, length);
    mesh
}

/// Scales `0..1` texture coordinates to metres.
pub fn metre_uvs(mesh: &mut MeshData, u_metres: f32, v_metres: f32) {
    for v in &mut mesh.vertices {
        v.uv = [v.uv[0] * u_metres, v.uv[1] * v_metres];
    }
}

/// A surface of revolution about `+Y` from `(radius, height)` pairs, with UVs in metres.
pub fn lathe(profile: &[(f32, f32)], segments: u32) -> MeshData {
    let points: Vec<Vec2> = profile.iter().map(|&(r, y)| Vec2::new(r, y)).collect();
    let length: f32 = points.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let widest = points.iter().map(|p| p.x).fold(0.0, f32::max);
    let mut mesh = lathe_mesh(&points, &LatheOptions::new(segments));
    metre_uvs(&mut mesh, TAU * widest, length);
    mesh
}

/// A hollow or solid-looking pipe through `points` (a smooth spline), with UVs in metres.
pub fn pipe(points: &[Vec3], radius: f32, sides: u32, capped: bool) -> MeshData {
    let curve = CatmullRomCurve3::new(points.to_vec());
    let length: f32 = points.windows(2).map(|w| (w[1] - w[0]).length()).sum();
    let rings = ((length / (radius * 3.0).max(0.04)).ceil() as u32).clamp(points.len() as u32, 400);
    let options = TubeOptions::new(radius)
        .with_tubular_segments(rings)
        .with_radial_segments(sides)
        .with_capped(capped);
    let mut mesh = tube_mesh(&curve, &options);
    metre_uvs(&mut mesh, length, TAU * radius);
    mesh
}

/// A flat rectangle on `y = 0` facing up whose texture covers it exactly once.
pub fn card(width: f32, depth: f32) -> MeshData {
    let (hx, hz) = (width * 0.5, depth * 0.5);
    let up = [0.0, 1.0, 0.0];
    MeshData::new(
        vec![
            Vertex::new([-hx, 0.0, -hz], up, [0.0, 0.0]),
            Vertex::new([hx, 0.0, -hz], up, [1.0, 0.0]),
            Vertex::new([hx, 0.0, hz], up, [1.0, 1.0]),
            Vertex::new([-hx, 0.0, hz], up, [0.0, 1.0]),
        ],
        vec![0, 2, 1, 0, 3, 2],
    )
}

/// Like [`card`], showing only the `[u0, v0, u1, v1]` part of the texture.
pub fn card_uv(width: f32, depth: f32, rect: [f32; 4]) -> MeshData {
    let mut mesh = card(width, depth);
    for v in &mut mesh.vertices {
        v.uv = [
            rect[0] + (rect[2] - rect[0]) * v.uv[0],
            rect[1] + (rect[3] - rect[1]) * v.uv[1],
        ];
    }
    mesh
}

/// A [`card_uv`] that does not lie flat: the side towards `phase` (an angle in the card's plane)
/// curls up by `lift` at its far corner, as paper and dead leaves do.
pub fn curled(width: f32, depth: f32, rect: [f32; 4], lift: f32, phase: f32) -> MeshData {
    const N: u16 = 4;
    let (hx, hz) = (width * 0.5, depth * 0.5);
    let (sin, cos) = phase.sin_cos();
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=N {
        for i in 0..=N {
            let (u, v) = (f32::from(i) / f32::from(N), f32::from(j) / f32::from(N));
            let (x, z) = (u * 2.0 - 1.0, v * 2.0 - 1.0);
            let d = ((x * cos + z * sin) * 0.75 + 0.1).max(0.0);
            let slope = 2.0 * lift * d * 0.75;
            let normal = Vec3::new(-slope * cos / hx, 1.0, -slope * sin / hz).normalize();
            mesh.vertices.push(Vertex::new(
                [x * hx, lift * d * d, z * hz],
                normal.to_array(),
                [
                    rect[0] + (rect[2] - rect[0]) * u,
                    rect[1] + (rect[3] - rect[1]) * v,
                ],
            ));
        }
    }
    for j in 0..N {
        for i in 0..N {
            let a = j * (N + 1) + i;
            let b = a + N + 1;
            mesh.indices.extend([a, b + 1, a + 1, a, b, b + 1]);
        }
    }
    mesh
}

/// A sheet bent to a round wall of `radius` about the room's axis: from angle `a0` to `a1` and
/// height `y0` to `y1`, facing the axis, showing the `[u0, v0, u1, v1]` part of the texture
/// upright and readable from inside.
pub fn wall_card(
    radius: f32,
    (a0, a1): (f32, f32),
    (y0, y1): (f32, f32),
    rect: [f32; 4],
) -> MeshData {
    let columns = (((a1 - a0).abs() * radius / 0.15).ceil() as u16).max(1);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..=columns {
        let t = k as f32 / columns as f32;
        let angle = a0 + (a1 - a0) * t;
        let (sin, cos) = angle.sin_cos();
        let u = rect[0] + (rect[2] - rect[0]) * t;
        for (y, v) in [(y1, rect[1]), (y0, rect[3])] {
            mesh.vertices.push(Vertex::new(
                [cos * radius, y, sin * radius],
                [-cos, 0.0, -sin],
                [u, v],
            ));
        }
    }
    for k in 0..columns {
        let a = k * 2;
        mesh.indices.extend([a, a + 1, a + 2, a + 2, a + 1, a + 3]);
    }
    fix_winding(&mut mesh);
    mesh
}

/// The rotation that stands a [`card`] upright against a wall: its face looks along `facing`
/// (horizontal) and the top of its texture points up.
pub fn upright(facing: Vec3) -> Quat {
    let z = Vec3::Y * -1.0;
    let y = facing.normalize_or(Vec3::Z);
    let x = y.cross(z);
    Quat::from_mat3(&relic::core::glam::Mat3::from_cols(x, y, z))
}

/// A small deterministic random number source (no global state, same sequence every build).
#[derive(Clone, Copy)]
pub struct Rng(u32);

impl Rng {
    /// A source seeded with `seed`.
    pub const fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453))
    }

    /// The next value in `0.0..1.0`.
    pub fn unit(&mut self) -> f32 {
        // PCG-style step.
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn batch_merges_and_splits_at_the_index_limit() {
        let mut batch = Batch::new();
        let piece = uv::box_m(Vec3::ONE);
        for i in 0..3000 {
            batch.at(&piece, Vec3::X * i as f32, Quat::IDENTITY);
        }
        let meshes = batch.finish();
        assert_eq!(meshes.len(), 2);
        let total: usize = meshes.iter().map(|m| m.vertices.len()).sum();
        assert_eq!(total, 3000 * 24);
    }

    #[test]
    fn a_mirrored_piece_keeps_facing_out() {
        let mut batch = Batch::new();
        batch.add(
            &uv::box_m(Vec3::ONE),
            Mat4::from_scale(Vec3::new(-1.0, 1.0, 1.0)),
        );
        let mesh = &batch.finish()[0];
        for tri in mesh.indices.as_chunks::<3>().0 {
            let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
            let n = Vec3::from(mesh.vertices[tri[0] as usize].normal);
            assert!((p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0])).dot(n) > 0.0);
        }
    }

    #[test]
    fn rng_is_repeatable_and_in_range() {
        let (mut a, mut b) = (Rng::new(7), Rng::new(7));
        for _ in 0..100 {
            let v = a.unit();
            assert!((0.0..=1.0).contains(&v));
            assert_eq!(v.to_bits(), b.unit().to_bits());
        }
    }
}
