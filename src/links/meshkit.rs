//! Small mesh-building helpers shared by the link files: merged boxes and beams, cards, and
//! deterministic noise. Everything here appends to plain [`MeshData`], so hundreds of parts
//! become a handful of draw calls.

use relic::core::Vertex;
use relic::prelude::*;

/// The most vertices one mesh may hold (indices are `u16`).
const MAX_VERTICES: usize = 65_000;

/// A deterministic hash of a lattice point, `0.0..1.0`.
pub(super) fn hash2(ix: i32, iz: i32, seed: u32) -> f32 {
    let mut h = (ix as u32)
        .wrapping_mul(0x9E37_79B1)
        .wrapping_add((iz as u32).wrapping_mul(0x85EB_CA77))
        .wrapping_add(seed.wrapping_mul(0xC2B2_AE3D));
    h ^= h >> 15;
    h = h.wrapping_mul(0x2C1B_3C6D);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297A_2D39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}

/// A deterministic hash of an index, `0.0..1.0`.
pub(super) fn hash1(i: u32, seed: u32) -> f32 {
    hash2(i as i32, 0x5bd1, seed)
}

/// Smooth value noise in `0.0..1.0` with features about one unit across.
pub(super) fn noise(x: f32, z: f32, seed: u32) -> f32 {
    let (fx, fz) = (x.floor(), z.floor());
    let (ix, iz) = (fx as i32, fz as i32);
    let (tx, tz) = (x - fx, z - fz);
    let (sx, sz) = (tx * tx * (3.0 - 2.0 * tx), tz * tz * (3.0 - 2.0 * tz));
    let a = hash2(ix, iz, seed);
    let b = hash2(ix + 1, iz, seed);
    let c = hash2(ix, iz + 1, seed);
    let d = hash2(ix + 1, iz + 1, seed);
    a + (b - a) * sx + (c - a) * sz + (a - b - c + d) * sx * sz
}

/// Three octaves of [`noise`], roughly `-1.0..1.0`.
pub(super) fn fbm(x: f32, z: f32, seed: u32) -> f32 {
    let n = noise(x, z, seed) * 0.57
        + noise(x * 2.1 + 7.3, z * 2.1 - 3.1, seed + 1) * 0.29
        + noise(x * 4.7 - 1.7, z * 4.7 + 9.2, seed + 2) * 0.14;
    n * 2.0 - 1.0
}

/// `0` below `a`, `1` above `b`, smooth between (works with `a > b` too).
pub(super) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Linear RGB of an sRGB hex colour, scaled by `gain`.
pub(super) fn tint(hex: u32, gain: f32) -> [f32; 3] {
    let c = |shift: u32| {
        let v = ((hex >> shift) & 0xff) as f32 / 255.0;
        v.powf(2.2) * gain
    };
    [c(16), c(8), c(0)]
}

/// Collects geometry into meshes, starting a new one whenever the current would overflow.
#[derive(Default)]
pub(super) struct Batch {
    done: Vec<MeshData>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Batch {
    pub(super) fn new() -> Self {
        Self::default()
    }

    fn reserve(&mut self, vertices: usize) {
        if self.vertices.len() + vertices > MAX_VERTICES {
            self.flush();
        }
    }

    fn flush(&mut self) {
        if !self.indices.is_empty() {
            let mut mesh = MeshData::new(
                std::mem::take(&mut self.vertices),
                std::mem::take(&mut self.indices),
            );
            weld(&mut mesh);
            self.done.push(mesh);
        }
        self.vertices.clear();
        self.indices.clear();
    }

    /// The meshes collected so far.
    pub(super) fn finish(mut self) -> Vec<MeshData> {
        self.flush();
        self.done
    }

    /// Whether nothing has been added.
    pub(super) fn is_empty(&self) -> bool {
        self.done.is_empty() && self.indices.is_empty()
    }

    /// A quad `p0 p1 p2 p3` (in order around its edge) facing `normal`, wound to match it.
    pub(super) fn quad(&mut self, p: [Vec3; 4], uv: [[f32; 2]; 4], normal: Vec3) {
        self.quad_n(p, uv, [normal; 4], normal);
    }

    /// A quad with its own vertex normals; `facing` decides the winding.
    pub(super) fn quad_n(&mut self, p: [Vec3; 4], uv: [[f32; 2]; 4], n: [Vec3; 4], facing: Vec3) {
        self.reserve(4);
        let base = self.vertices.len() as u16;
        for i in 0..4 {
            self.vertices
                .push(Vertex::new(p[i].to_array(), n[i].to_array(), uv[i]));
        }
        let order: [u16; 6] = if (p[1] - p[0]).cross(p[2] - p[0]).dot(facing) >= 0.0 {
            [0, 1, 2, 0, 2, 3]
        } else {
            [0, 2, 1, 0, 3, 2]
        };
        self.indices.extend(order.map(|i| base + i));
    }

    /// An oriented box: `center`, half extents along the `rotation`'s axes, UVs in metres.
    pub(super) fn cuboid(&mut self, center: Vec3, half: Vec3, rotation: Quat) {
        let axes = [rotation * Vec3::X, rotation * Vec3::Y, rotation * Vec3::Z];
        let h = [half.x, half.y, half.z];
        // (normal axis, u axis, v axis)
        for (n, u, v) in [(0, 2, 1), (1, 0, 2), (2, 0, 1)] {
            for sign in [-1.0_f32, 1.0] {
                let c = center + axes[n] * (h[n] * sign);
                let (du, dv) = (axes[u] * h[u], axes[v] * h[v]);
                self.quad(
                    [c - du - dv, c + du - dv, c + du + dv, c - du + dv],
                    [
                        [0.0, 2.0 * h[v]],
                        [2.0 * h[u], 2.0 * h[v]],
                        [2.0 * h[u], 0.0],
                        [0.0, 0.0],
                    ],
                    axes[n] * sign,
                );
            }
        }
    }

    /// A square beam from `a` to `b`, `width` by `depth` thick.
    pub(super) fn beam(&mut self, a: Vec3, b: Vec3, width: f32, depth: f32) {
        let along = b - a;
        let length = along.length();
        if length < 1e-4 {
            return;
        }
        let rotation = Quat::from_rotation_arc(Vec3::Y, along / length);
        self.cuboid(
            (a + b) * 0.5,
            Vec3::new(width * 0.5, length * 0.5, depth * 0.5),
            rotation,
        );
    }

    /// A round bar from `a` to `b` with `sides` faces; `u` runs around, `v` along, in metres.
    pub(super) fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32) {
        self.cone(a, b, radius, radius, sides);
    }

    /// A tapered round bar: `radius_a` at `a`, `radius_b` at `b`.
    pub(super) fn cone(&mut self, a: Vec3, b: Vec3, radius_a: f32, radius_b: f32, sides: u32) {
        let along = b - a;
        let length = along.length();
        if length < 1e-4 {
            return;
        }
        let rotation = Quat::from_rotation_arc(Vec3::Y, along / length);
        let sides = sides.clamp(3, 48);
        self.reserve(((sides + 1) * 2) as usize);
        let base = self.vertices.len() as u16;
        for i in 0..=sides {
            let t = i as f32 / sides as f32 * std::f32::consts::TAU;
            let out = rotation * Vec3::new(t.cos(), 0.0, t.sin());
            let u = t * radius_a.max(radius_b);
            self.vertices.push(Vertex::new(
                (a + out * radius_a).to_array(),
                out.to_array(),
                [u, length],
            ));
            self.vertices.push(Vertex::new(
                (b + out * radius_b).to_array(),
                out.to_array(),
                [u, 0.0],
            ));
        }
        for i in 0..sides as u16 {
            let (p, q, r, s) = (
                base + i * 2,
                base + i * 2 + 1,
                base + i * 2 + 2,
                base + i * 2 + 3,
            );
            self.indices.extend([p, q, r, r, q, s]);
        }
    }

    /// Appends `mesh` transformed by `matrix`.
    pub(super) fn append(&mut self, mesh: &MeshData, matrix: Mat4) {
        self.reserve(mesh.vertices.len());
        let base = self.vertices.len() as u16;
        for v in &mesh.vertices {
            let p = matrix.transform_point3(Vec3::from(v.pos));
            let n = matrix
                .transform_vector3(Vec3::from(v.normal))
                .normalize_or(Vec3::Y);
            self.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), v.uv));
        }
        self.indices.extend(mesh.indices.iter().map(|i| base + i));
    }
}

/// Keeps of every set of equal vertices only the first. Quads laid side by side have two or four of
/// each; what is drawn stays the same to the last bit. The memory of the others is given back.
fn weld(mesh: &mut MeshData) {
    let bits = |v: &Vertex| {
        (
            v.pos.map(f32::to_bits),
            v.normal.map(f32::to_bits),
            v.uv.map(f32::to_bits),
        )
    };
    let mut first = std::collections::HashMap::with_capacity(mesh.vertices.len());
    let mut kept = Vec::with_capacity(mesh.vertices.len());
    let place: Vec<u16> = (mesh.vertices.iter())
        .map(|vertex| {
            *first.entry(bits(vertex)).or_insert_with(|| {
                kept.push(*vertex);
                (kept.len() - 1) as u16
            })
        })
        .collect();
    for index in &mut mesh.indices {
        *index = place[usize::from(*index)];
    }
    kept.shrink_to_fit();
    mesh.vertices = kept;
    mesh.indices.shrink_to_fit();
}

/// A flat ring around a tube's axis at `center`: radii `radii.0..radii.1`, `half` thick either way
/// along `tangent`, over the arc `half_arc` from the bottom.
#[allow(
    clippy::too_many_arguments,
    reason = "a ring in a frame has this many dimensions"
)]
pub(super) fn hoop(
    batch: &mut Batch,
    center: Vec3,
    tangent: Vec3,
    right: Vec3,
    up: Vec3,
    radii: (f32, f32),
    half: f32,
    half_arc: f32,
    segments: u32,
) {
    let (inner, outer) = radii;
    let out = |phi: f32| -up * phi.cos() + right * phi.sin();
    for k in 0..segments {
        let phi = |j: u32| -half_arc + 2.0 * half_arc * j as f32 / segments as f32;
        let (o0, o1) = (out(phi(k)), out(phi(k + 1)));
        let p = |o: Vec3, r: f32, side: f32| center + o * r + tangent * (side * half);
        let (u0, u1) = (phi(k) * outer, phi(k + 1) * outer);
        // Outer and inner faces.
        batch.quad_n(
            [
                p(o0, outer, -1.0),
                p(o1, outer, -1.0),
                p(o1, outer, 1.0),
                p(o0, outer, 1.0),
            ],
            [[u0, 0.0], [u1, 0.0], [u1, 2.0 * half], [u0, 2.0 * half]],
            [o0, o1, o1, o0],
            o0 + o1,
        );
        batch.quad_n(
            [
                p(o0, inner, -1.0),
                p(o1, inner, -1.0),
                p(o1, inner, 1.0),
                p(o0, inner, 1.0),
            ],
            [[u0, 0.0], [u1, 0.0], [u1, 2.0 * half], [u0, 2.0 * half]],
            [-o0, -o1, -o1, -o0],
            -(o0 + o1),
        );
        // The two flat faces.
        for side in [-1.0_f32, 1.0] {
            batch.quad(
                [
                    p(o0, inner, side),
                    p(o1, inner, side),
                    p(o1, outer, side),
                    p(o0, outer, side),
                ],
                [
                    [u0, 0.0],
                    [u1, 0.0],
                    [u1, outer - inner],
                    [u0, outer - inner],
                ],
                tangent * side,
            );
        }
    }
}

/// Adds every mesh of `batch` to `scene` with `material`, returning the nodes.
pub(super) fn add_batch(
    scene: &mut Scene,
    batch: Batch,
    material: StandardMaterial,
    name: &str,
    cast_shadow: bool,
) -> Vec<NodeId> {
    batch
        .finish()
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

/// Adds `mesh` once at each of `places`, held in memory only once. For what there are hundreds of.
pub(super) fn add_copies(
    scene: &mut Scene,
    mesh: MeshData,
    places: Vec<Mat4>,
    material: StandardMaterial,
    name: &str,
) -> NodeId {
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(mesh), material, places)
            .with_name(name)
            .with_pickable(false)
            .with_cast_shadow(false),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn noise_is_deterministic_and_bounded() {
        for i in 0..200 {
            let (x, z) = (i as f32 * 0.37 - 20.0, i as f32 * 0.91 - 50.0);
            let n = noise(x, z, 3);
            assert!((0.0..=1.0).contains(&n));
            assert_eq!(n, noise(x, z, 3));
            assert!(fbm(x, z, 3).abs() <= 1.0);
        }
    }

    #[test]
    fn a_batch_splits_before_the_index_limit_and_winds_outward() {
        let mut batch = Batch::new();
        for i in 0..3000 {
            batch.cuboid(Vec3::X * i as f32, Vec3::splat(0.4), Quat::IDENTITY);
        }
        let meshes = batch.finish();
        assert!(meshes.len() >= 2);
        for mesh in &meshes {
            assert!(mesh.vertices.len() <= MAX_VERTICES);
        }
        let mesh = &meshes[0];
        for tri in mesh.indices[..36].as_chunks::<3>().0 {
            let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
            let n = Vec3::from(mesh.vertices[tri[0] as usize].normal);
            assert!((p(tri[1]) - p(tri[0])).cross(p(tri[2]) - p(tri[0])).dot(n) > 0.0);
        }
    }
}
