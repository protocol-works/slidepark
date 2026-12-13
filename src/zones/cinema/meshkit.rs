//! Small mesh-building helpers for the cinema: a batcher that merges many boxes and props into
//! a few meshes with metre texture coordinates, cloth-like sheets, and a deterministic hash.

use relic::core::{Vertex, cylinder_mesh};
use relic::prelude::*;

/// Most vertices put into one mesh before the batcher starts the next one (indices are `u16`).
const SPLIT_AT: usize = 60_000;

/// A deterministic pseudo-random number in `0..1` from two integers.
pub fn hash(a: u32, b: u32) -> f32 {
    let mut x = a.wrapping_mul(0x9e37_79b9) ^ b.wrapping_mul(0x85eb_ca6b) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2c1b_3c6d);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297a_2d39);
    x ^= x >> 15;
    (x >> 8) as f32 / 16_777_216.0
}

/// A number in `-1..1` from two integers.
pub fn shash(a: u32, b: u32) -> f32 {
    hash(a, b) * 2.0 - 1.0
}

/// Texture coordinates in metres for a point `p` on a surface facing `n` (box projection).
fn project_uv(p: Vec3, n: Vec3) -> [f32; 2] {
    let a = n.abs();
    if a.y >= a.x && a.y >= a.z {
        [p.x, p.z]
    } else if a.x >= a.z {
        [-p.z * n.x.signum(), -p.y]
    } else {
        [p.x * n.z.signum(), -p.y]
    }
}

/// Collects geometry that shares one material and turns it into as few meshes as possible.
#[derive(Default)]
pub struct Kit {
    done: Vec<MeshData>,
    cur: MeshData,
}

impl Kit {
    /// An empty batch.
    pub fn new() -> Self {
        Self::default()
    }

    fn room(&mut self, vertices: usize) -> u16 {
        if self.cur.vertices.len() + vertices > SPLIT_AT {
            self.done.push(std::mem::take(&mut self.cur));
        }
        self.cur.vertices.len() as u16
    }

    /// A quad with explicit texture coordinates. The winding is fixed to face `normal`.
    pub fn quad_uv(&mut self, corners: [Vec3; 4], uvs: [[f32; 2]; 4], normal: Vec3) {
        let base = self.room(4);
        for (p, uv) in corners.iter().zip(uvs) {
            self.cur
                .vertices
                .push(Vertex::new(p.to_array(), normal.to_array(), uv));
        }
        let facing = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .dot(normal);
        let order: [u16; 6] = if facing >= 0.0 {
            [0, 1, 2, 0, 2, 3]
        } else {
            [0, 2, 1, 0, 3, 2]
        };
        self.cur.indices.extend(order.map(|i| base + i));
    }

    /// A quad facing `normal` with metre texture coordinates projected from its position.
    pub fn quad(&mut self, corners: [Vec3; 4], normal: Vec3) {
        let uvs = corners.map(|p| project_uv(p, normal));
        self.quad_uv(corners, uvs, normal);
    }

    /// A box turned by `rotation` about its centre. Texture coordinates are in metres and
    /// continue across neighbouring boxes.
    pub fn cuboid_rot(&mut self, center: Vec3, size: Vec3, rotation: Quat) {
        let h = size.abs() * 0.5;
        let faces: [(Vec3, Vec3, Vec3); 6] = [
            (Vec3::Z, Vec3::X, Vec3::Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::Y),
            (Vec3::X, Vec3::NEG_Z, Vec3::Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::Y),
            (Vec3::Y, Vec3::X, Vec3::NEG_Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::Z),
        ];
        // Projection frame: the unrotated box shifted to its place, so rotated boxes keep an
        // undistorted texture.
        let frame = rotation.inverse() * center;
        for (n, u, v) in faces {
            let c = n * h;
            let (hu, hv) = ((u * h).length(), (v * h).length());
            let local = [
                c - u * hu - v * hv,
                c + u * hu - v * hv,
                c + u * hu + v * hv,
                c - u * hu + v * hv,
            ];
            let uvs = local.map(|p| project_uv(p + frame, n));
            let world = local.map(|p| center + rotation * p);
            self.quad_uv(world, uvs, rotation * n);
        }
    }

    /// An axis-aligned box from its centre and size.
    pub fn cuboid(&mut self, center: Vec3, size: Vec3) {
        self.cuboid_rot(center, size, Quat::IDENTITY);
    }

    /// An axis-aligned box from two opposite corners.
    pub fn span(&mut self, a: Vec3, b: Vec3) {
        self.cuboid((a + b) * 0.5, (b - a).abs());
    }

    /// Appends `mesh` moved by `matrix`. With `reproject`, texture coordinates are replaced by
    /// a metre box projection.
    pub fn append(&mut self, mesh: &MeshData, matrix: Mat4, reproject: bool) {
        let base = self.room(mesh.vertices.len());
        let normal_matrix = matrix.inverse().transpose();
        for v in &mesh.vertices {
            let p = matrix.transform_point3(Vec3::from(v.pos));
            let n = normal_matrix
                .transform_vector3(Vec3::from(v.normal))
                .normalize_or(Vec3::Y);
            let uv = if reproject { project_uv(p, n) } else { v.uv };
            self.cur
                .vertices
                .push(Vertex::new(p.to_array(), n.to_array(), uv));
        }
        let flip = matrix.determinant() < 0.0;
        for tri in mesh.indices.as_chunks::<3>().0 {
            let t = if flip { [tri[0], tri[2], tri[1]] } else { *tri };
            self.cur.indices.extend(t.map(|i| base + i));
        }
    }

    /// A rod of `radius` from `a` to `b` (pipes, rails, cables, lattice members).
    pub fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, segments: u32) {
        let axis = b - a;
        let length = axis.length();
        if length < 1e-4 {
            return;
        }
        let mesh = cylinder_mesh(radius, radius, length, segments, false);
        let matrix = Mat4::from_rotation_translation(
            Quat::from_rotation_arc(Vec3::Y, axis / length),
            (a + b) * 0.5,
        );
        self.append(&mesh, matrix, true);
    }

    /// An upright cylinder or cone frustum with its base centre at `base`.
    pub fn drum(&mut self, base: Vec3, radius_bottom: f32, radius_top: f32, height: f32, seg: u32) {
        let mesh = cylinder_mesh(radius_top, radius_bottom, height, seg, false);
        self.append(
            &mesh,
            Mat4::from_translation(base + Vec3::Y * (height * 0.5)),
            true,
        );
    }

    /// The finished meshes.
    pub fn into_meshes(mut self) -> Vec<MeshData> {
        if !self.cur.vertices.is_empty() {
            self.done.push(self.cur);
        }
        self.done
    }

    /// Adds the batch to `scene` with `material` and returns the nodes.
    pub fn add(self, scene: &mut Scene, material: StandardMaterial, name: &str) -> Vec<NodeId> {
        self.into_meshes()
            .into_iter()
            .map(|mesh| scene.add(Mesh::new(Geometry::custom(mesh), material).with_name(name)))
            .collect()
    }
}

/// A grid surface from a function of `(u, v)` in `0..=1` that returns a position and a texture
/// coordinate. Normals are computed from the grid, so folds and bulges shade smoothly. The
/// surface faces the side from which `u` runs right and `v` runs up.
pub fn sheet(nu: u32, nv: u32, f: impl Fn(f32, f32) -> (Vec3, [f32; 2])) -> MeshData {
    let (nu, nv) = (nu.clamp(1, 200), nv.clamp(1, 200));
    let at = |i: u32, j: u32| f(i as f32 / nu as f32, j as f32 / nv as f32);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=nv {
        for i in 0..=nu {
            let (p, uv) = at(i, j);
            let du = at((i + 1).min(nu), j).0 - at(i.saturating_sub(1), j).0;
            let dv = at(i, (j + 1).min(nv)).0 - at(i, j.saturating_sub(1)).0;
            let n = du.cross(dv).normalize_or(Vec3::Z);
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), uv));
        }
    }
    let stride = (nu + 1) as u16;
    for j in 0..nv as u16 {
        for i in 0..nu as u16 {
            let (a, b) = (j * stride + i, j * stride + i + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, b, d, a, d, c]);
        }
    }
    mesh
}

/// A length of round tube wall along a polyline of centres, open at both ends and facing both
/// ways when its material is double sided. `v` runs along the tube in metres.
pub fn tube(points: &[Vec3], radius: f32, segments: u32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    if points.len() < 2 {
        return mesh;
    }
    let mut along = 0.0;
    for (k, p) in points.iter().enumerate() {
        let prev = points[k.saturating_sub(1)];
        let next = points[(k + 1).min(points.len() - 1)];
        let tangent = (next - prev).normalize_or(Vec3::Z);
        let right = tangent.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(tangent);
        if k > 0 {
            along += (*p - prev).length();
        }
        for s in 0..=segments {
            let a = s as f32 / segments as f32 * std::f32::consts::TAU;
            let out = right * a.cos() + up * a.sin();
            mesh.vertices.push(Vertex::new(
                (*p + out * radius).to_array(),
                out.to_array(),
                [a * radius, along],
            ));
        }
    }
    let stride = (segments + 1) as u16;
    for k in 0..(points.len() - 1) as u16 {
        for s in 0..segments as u16 {
            let (a, b) = (k * stride + s, k * stride + s + 1);
            let (c, d) = (a + stride, b + stride);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// Like [`tube`], but with `u` running along the tube in metres and `v` once around it, the
/// layout the ride's tube wall textures are drawn for.
pub fn pipe(points: &[Vec3], radius: f32, segments: u32) -> MeshData {
    let mut mesh = tube(points, radius, segments);
    for vertex in &mut mesh.vertices {
        let [around, along] = vertex.uv;
        vertex.uv = [along, around / (radius * std::f32::consts::TAU)];
    }
    mesh
}

/// A ring of `count` bolt heads round a flange pair at `at`, whose axis is `facing * Z`.
pub fn bolts(kit: &mut Kit, at: Vec3, facing: Quat, radius: f32, count: u32) {
    for k in 0..count {
        let a = (k as f32 + 0.3) / count as f32 * std::f32::consts::TAU;
        let p = at + facing * Vec3::new(a.cos() * radius, a.sin() * radius, 0.0);
        let axis = facing * Vec3::Z;
        kit.rod(p - axis * 0.085, p + axis * 0.085, 0.017, 6);
    }
}

/// An sRGB colour as linear RGB scaled by `gain`.
pub fn tint(hex: u32, gain: f32) -> [f32; 3] {
    let c = |shift: u32| (((hex >> shift) & 0xff) as f32 / 255.0).powf(2.2) * gain;
    [c(16), c(8), c(0)]
}

/// The weathered fibreglass and chipped paint the ride's tubes are made of, shared with the
/// slides outside so the ends in this room match them.
pub struct TubeSkin {
    walls: [(TextureId, TextureId); 2],
    bump: TextureId,
    paint: (TextureId, TextureId),
}

impl TubeSkin {
    /// Loads the ride's tube textures for plastic of `colour` (`"teal"` or `"coral"`).
    pub fn load(
        scene: &mut Scene,
        ctx: &mut crate::zone::BuildCtx<'_>,
        colour: &str,
    ) -> crate::zone::BuildResult<Self> {
        use crate::assets::{TexKind, register};
        let mut load = |file: &str, kind| -> crate::zone::BuildResult<TextureId> {
            let texture = ctx.assets.texture(&format!("links/{file}"), kind)?;
            Ok(register(scene, &texture))
        };
        let walls = [
            (
                load(
                    &format!("tube_wall_{colour}_derelict_albedo.jpg"),
                    TexKind::Color,
                )?,
                load("tube_wall_derelict_roughness.jpg", TexKind::Data)?,
            ),
            (
                load(
                    &format!("tube_wall_{colour}_worn_albedo.jpg"),
                    TexKind::Color,
                )?,
                load("tube_wall_worn_roughness.jpg", TexKind::Data)?,
            ),
        ];
        let paint = (
            load("tube_paint_albedo.jpg", TexKind::Color)?,
            load("tube_paint_roughness.jpg", TexKind::Data)?,
        );
        let bump = ctx
            .assets
            .normal_from_height("links/plastic_grime_height.jpg", 1.2)?;
        let bump = register(scene, &bump);
        Ok(Self { walls, bump, paint })
    }

    /// The wall of section `index`, `length` metres long, its grimy colour tinted by `hex`
    /// and dimmed by `shade`.
    pub fn wall(&self, hex: u32, index: u32, length: f32, shade: f32) -> StandardMaterial {
        let map = self.walls[usize::from(index % 3 == 1)];
        let fade = shade * (0.62 + 0.2 * hash(index, 250));
        StandardMaterial::new(tint(hex, fade), 0.0, 0.9)
            .with_rim(0.0)
            .with_albedo_map(map.0)
            .with_roughness_map(map.1)
            .with_normal_map(self.bump)
            .with_normal_scale(0.4)
            .with_uv_scale(
                1.0 / (2.0 * length),
                if index.is_multiple_of(2) { 1.0 } else { -1.0 },
            )
            .with_uv_offset(0.5 * (index % 2) as f32, hash(index, 251))
            .with_double_sided(true)
    }

    /// Steel painted to match the plastic once and chipped back to rust: the flanges.
    pub fn painted(&self, hex: u32) -> StandardMaterial {
        StandardMaterial::new(tint(hex, 0.5), 0.0, 1.0)
            .with_rim(0.0)
            .with_albedo_map(self.paint.0)
            .with_roughness_map(self.paint.1)
            .with_uv_scale(1.7, 1.7)
    }
}
