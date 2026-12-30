//! Mesh building for the greenhouse: a builder that merges many small parts (beams, pipes,
//! rings, lathes, quads) into as few meshes as the 16-bit index limit allows, with texture
//! coordinates in metres, and a small deterministic random number generator.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

/// Most vertices one mesh may hold (indices are `u16`).
const MAX_VERTICES: usize = 65_000;

/// A deterministic xorshift generator: the same seed always builds the same greenhouse.
#[derive(Clone, Copy, Debug)]
pub(super) struct Rng(u32);

impl Rng {
    /// A generator started from `seed`.
    pub(super) fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453) | 1)
    }

    /// The next value in `0.0..1.0`.
    pub(super) fn f(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16_777_216.0
    }

    /// The next value in `lo..hi`.
    pub(super) fn range(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.f()
    }

    /// The next value in `-amount..amount`.
    pub(super) fn jitter(&mut self, amount: f32) -> f32 {
        self.range(-amount, amount)
    }

    /// `true` with probability `p`.
    pub(super) fn chance(&mut self, p: f32) -> bool {
        self.f() < p
    }

    /// An index in `0..n`.
    pub(super) fn index(&mut self, n: usize) -> usize {
        ((self.f() * n as f32) as usize).min(n.saturating_sub(1))
    }
}

/// Smooth value noise in two dimensions, `0.0..1.0`, for clustering dirt, holes and plants.
pub(super) fn noise2(x: f32, y: f32) -> f32 {
    let hash = |ix: i32, iy: i32| -> f32 {
        let mut h = (ix as u32)
            .wrapping_mul(374_761_393)
            .wrapping_add((iy as u32).wrapping_mul(668_265_263));
        h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
        ((h ^ (h >> 16)) & 0xffff) as f32 / 65_535.0
    };
    let (x0, y0) = (x.floor(), y.floor());
    let (fx, fy) = (x - x0, y - y0);
    let (sx, sy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let (ix, iy) = (x0 as i32, y0 as i32);
    let a = hash(ix, iy) + (hash(ix + 1, iy) - hash(ix, iy)) * sx;
    let b = hash(ix, iy + 1) + (hash(ix + 1, iy + 1) - hash(ix, iy + 1)) * sx;
    a + (b - a) * sy
}

/// Accumulates geometry into meshes of at most [`MAX_VERTICES`] vertices.
#[derive(Debug, Default)]
pub(super) struct Builder {
    done: Vec<MeshData>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Builder {
    /// An empty builder.
    pub(super) fn new() -> Self {
        Self::default()
    }

    /// Starts a new mesh if `extra` more vertices would not fit, and returns the base index.
    fn reserve(&mut self, extra: usize) -> u16 {
        if self.vertices.len() + extra > MAX_VERTICES {
            self.flush();
        }
        self.vertices.len() as u16
    }

    fn flush(&mut self) {
        if !self.vertices.is_empty() {
            self.done.push(MeshData::new(
                std::mem::take(&mut self.vertices),
                std::mem::take(&mut self.indices),
            ));
        }
    }

    /// The finished meshes.
    pub(super) fn finish(mut self) -> Vec<MeshData> {
        self.flush();
        self.done
    }

    /// A quad `p0 p1 p2 p3` (in order around its edge) facing `normal`.
    pub(super) fn quad(&mut self, corners: [Vec3; 4], uvs: [Vec2; 4], normal: Vec3) {
        let base = self.reserve(4);
        for (p, uv) in corners.iter().zip(uvs) {
            self.vertices
                .push(Vertex::new(p.to_array(), normal.to_array(), uv.to_array()));
        }
        let facing = (corners[1] - corners[0])
            .cross(corners[2] - corners[0])
            .dot(normal);
        let order: [u16; 6] = if facing >= 0.0 {
            [0, 1, 2, 0, 2, 3]
        } else {
            [0, 2, 1, 0, 3, 2]
        };
        self.indices.extend(order.map(|i| base + i));
    }

    /// A quad with its normal taken from its corners and UVs filling the rectangle
    /// `uv_min..uv_max` (corner 0 at `uv_min`, corner 2 at `uv_max`).
    pub(super) fn card(&mut self, corners: [Vec3; 4], uv_min: Vec2, uv_max: Vec2) {
        let normal = (corners[1] - corners[0])
            .cross(corners[3] - corners[0])
            .normalize_or(Vec3::Y);
        self.quad(
            corners,
            [
                uv_min,
                Vec2::new(uv_max.x, uv_min.y),
                uv_max,
                Vec2::new(uv_min.x, uv_max.y),
            ],
            normal,
        );
    }

    /// A box with half extents `half` along the axes of `rotation`, centred on `center`.
    /// UVs are in metres, shifted by `uv_shift` so neighbouring parts do not repeat.
    pub(super) fn obox(&mut self, center: Vec3, half: Vec3, rotation: Quat, uv_shift: Vec2) {
        self.box_faces(center, half, rotation, uv_shift, true);
    }

    /// [`Self::obox`], or without `ends` only the four faces along its own `Z`.
    fn box_faces(
        &mut self,
        center: Vec3,
        half: Vec3,
        rotation: Quat,
        uv_shift: Vec2,
        ends: bool,
    ) {
        let faces: [(Vec3, Vec3, Vec3); 6] = [
            (Vec3::Z, Vec3::X, Vec3::NEG_Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y),
            (Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
            (Vec3::Y, Vec3::X, Vec3::Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
        ];
        for (n, u_dir, v_dir) in faces.into_iter().skip(if ends { 0 } else { 2 }) {
            let (hu, hv) = ((u_dir * half).length(), (v_dir * half).length());
            let face_center = n * half;
            let corner = |su: f32, sv: f32| {
                center + rotation * (face_center + u_dir * (su * hu) + v_dir * (sv * hv))
            };
            let uv = |su: f32, sv: f32| Vec2::new((su + 1.0) * hu, (sv + 1.0) * hv) + uv_shift;
            self.quad(
                [
                    corner(-1.0, -1.0),
                    corner(1.0, -1.0),
                    corner(1.0, 1.0),
                    corner(-1.0, 1.0),
                ],
                [uv(-1.0, -1.0), uv(1.0, -1.0), uv(1.0, 1.0), uv(-1.0, 1.0)],
                rotation * n,
            );
        }
    }

    /// An axis-aligned box from its centre and full size.
    pub(super) fn cube(&mut self, center: Vec3, size: Vec3) {
        let shift = Vec2::new(center.x + center.z * 0.37, center.y + center.z * 0.61);
        self.obox(center, size * 0.5, Quat::IDENTITY, shift);
    }

    /// A rectangular bar from `a` to `b`: `width` across (horizontal where possible) and
    /// `depth` in the remaining direction. `up` picks the direction `depth` is measured along.
    pub(super) fn beam(&mut self, a: Vec3, b: Vec3, width: f32, depth: f32, up: Vec3) {
        self.bar(a, b, (width, depth), up, true);
    }

    /// A [`Self::beam`] whose ends nobody sees, because they are inside something else or meet
    /// the next one: they are left out, a third of its triangles.
    pub(super) fn link(&mut self, a: Vec3, b: Vec3, width: f32, depth: f32, up: Vec3) {
        self.bar(a, b, (width, depth), up, false);
    }

    fn bar(&mut self, a: Vec3, b: Vec3, (width, depth): (f32, f32), up: Vec3, ends: bool) {
        let along = b - a;
        let length = along.length();
        if length < 1e-4 {
            return;
        }
        let z = along / length;
        let mut x = up.cross(z);
        if x.length_squared() < 1e-6 {
            x = Vec3::X.cross(z);
        }
        let x = x.normalize();
        let y = z.cross(x);
        let rotation = Quat::from_mat4(&Mat4::from_cols_array(&[
            x.x, x.y, x.z, 0.0, y.x, y.y, y.z, 0.0, z.x, z.y, z.z, 0.0, 0.0, 0.0, 0.0, 1.0,
        ]));
        let shift = Vec2::new(a.x * 0.7 + a.z * 0.3, a.y * 0.9 + a.z * 0.2);
        self.box_faces(
            (a + b) * 0.5,
            Vec3::new(width * 0.5, depth * 0.5, length * 0.5),
            rotation,
            shift,
            ends,
        );
    }

    /// A round pipe through `path` with `sides` faces. `u` runs around it and `v` along it, in
    /// metres. Open at both ends unless `caps`.
    pub(super) fn pipe(&mut self, path: &[Vec3], radius: f32, sides: u32, caps: bool) {
        let radii = vec![radius; path.len()];
        self.pipe_varying(path, &radii, sides, caps, false);
    }

    /// A pipe whose radius changes along the path. With `inward` the surface faces the axis.
    pub(super) fn pipe_varying(
        &mut self,
        path: &[Vec3],
        radii: &[f32],
        sides: u32,
        caps: bool,
        inward: bool,
    ) {
        if path.len() < 2 || radii.len() != path.len() {
            return;
        }
        let sides = sides.clamp(3, 64) as usize;
        let rings = path.len();
        let base = self.reserve(rings * (sides + 1) + if caps { 2 * (sides + 1) } else { 0 });
        // A frame carried along the path without twisting.
        let mut normal = {
            let t = (path[1] - path[0]).normalize_or(Vec3::Y);
            let pick = if t.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
            t.cross(pick).normalize()
        };
        let mut along = 0.0;
        let sign = if inward { -1.0 } else { 1.0 };
        for i in 0..rings {
            let prev = path[i.saturating_sub(1)];
            let next = path[(i + 1).min(rings - 1)];
            let tangent = (next - prev).normalize_or(Vec3::Y);
            normal = (normal - tangent * normal.dot(tangent)).normalize_or(Vec3::X);
            let binormal = tangent.cross(normal);
            if i > 0 {
                along += (path[i] - path[i - 1]).length();
            }
            for k in 0..=sides {
                let a = k as f32 / sides as f32 * TAU;
                let out = normal * a.cos() + binormal * a.sin();
                let p = path[i] + out * radii[i];
                self.vertices.push(Vertex::new(
                    p.to_array(),
                    (out * sign).to_array(),
                    [a * radii[i].max(0.02), along],
                ));
            }
        }
        let stride = (sides + 1) as u16;
        for i in 0..(rings - 1) as u16 {
            for k in 0..sides as u16 {
                let (a, b) = (base + i * stride + k, base + i * stride + k + 1);
                let (c, d) = (a + stride, b + stride);
                if inward {
                    self.indices.extend([a, c, b, b, c, d]);
                } else {
                    self.indices.extend([a, b, c, b, d, c]);
                }
            }
        }
        if caps {
            for (ring, flip) in [(0, true), (rings - 1, false)] {
                let center = path[ring];
                let toward = if flip {
                    (path[0] - path[1]).normalize_or(Vec3::Y)
                } else {
                    (path[rings - 1] - path[rings - 2]).normalize_or(Vec3::Y)
                };
                let first = self.vertices.len() as u16;
                self.vertices.push(Vertex::new(
                    center.to_array(),
                    toward.to_array(),
                    [0.0, 0.0],
                ));
                for k in 0..sides {
                    let rim = self.vertices[base as usize + ring * (sides + 1) + k].pos;
                    self.vertices
                        .push(Vertex::new(rim, toward.to_array(), [rim[0], rim[2]]));
                }
                for k in 0..sides as u16 {
                    let (a, b) = (first + 1 + k, first + 1 + (k + 1) % sides as u16);
                    if flip {
                        self.indices.extend([first, b, a]);
                    } else {
                        self.indices.extend([first, a, b]);
                    }
                }
            }
        }
    }

    /// A straight round bar from `a` to `b`.
    pub(super) fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, sides: u32) {
        self.pipe(&[a, b], radius, sides, true);
    }

    /// A torus of `radius` around `axis` at `center`, its tube `tube` thick.
    pub(super) fn ring(&mut self, center: Vec3, axis: Vec3, radius: f32, tube: f32, segments: u32) {
        self.torus(center, axis, (radius, tube), segments, 6);
    }

    /// A [`Self::ring`] of thin wire far over the heads, where four sides look as round as six.
    pub(super) fn wire(&mut self, center: Vec3, axis: Vec3, radius: f32, tube: f32, segments: u32) {
        self.torus(center, axis, (radius, tube), segments, 4);
    }

    fn torus(
        &mut self,
        center: Vec3,
        axis: Vec3,
        (radius, tube): (f32, f32),
        segments: u32,
        sides: u32,
    ) {
        let axis = axis.normalize_or(Vec3::Y);
        let pick = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = axis.cross(pick).normalize();
        let v = axis.cross(u);
        let path: Vec<Vec3> = (0..=segments)
            .map(|i| {
                let a = i as f32 / segments as f32 * TAU;
                center + (u * a.cos() + v * a.sin()) * radius
            })
            .collect();
        self.pipe(&path, tube, sides, false);
    }

    /// A surface of revolution about the vertical through `base`: `profile` lists
    /// `(radius, height)` pairs from bottom to top.
    pub(super) fn lathe(&mut self, base: Vec3, profile: &[(f32, f32)], sides: u32) {
        let path: Vec<Vec3> = profile.iter().map(|(_, y)| base + Vec3::Y * *y).collect();
        let radii: Vec<f32> = profile.iter().map(|(r, _)| *r).collect();
        self.lathe_path(&path, &radii, sides);
    }

    /// A surface of revolution about `axis` through `base`: `profile` lists
    /// `(radius, distance along the axis)` pairs.
    pub(super) fn lathe_along(
        &mut self,
        base: Vec3,
        axis: Vec3,
        profile: &[(f32, f32)],
        sides: u32,
    ) {
        let axis = axis.normalize_or(Vec3::Y);
        let path: Vec<Vec3> = profile.iter().map(|(_, d)| base + axis * *d).collect();
        let radii: Vec<f32> = profile.iter().map(|(r, _)| *r).collect();
        self.lathe_path(&path, &radii, sides);
    }

    /// A lathe along a straight axis, with normals that follow the slope of the profile
    /// (unlike [`Self::pipe_varying`], whose normals point straight out).
    fn lathe_path(&mut self, path: &[Vec3], radii: &[f32], sides: u32) {
        if path.len() < 2 {
            return;
        }
        let sides = sides.clamp(3, 64) as usize;
        let axis = (path[path.len() - 1] - path[0]).normalize_or(Vec3::Y);
        let pick = if axis.y.abs() < 0.9 { Vec3::Y } else { Vec3::X };
        let u = axis.cross(pick).normalize();
        let v = axis.cross(u);
        // Each band gets its own vertices so mouldings keep their hard edges.
        for i in 0..path.len() - 1 {
            let base = self.reserve(2 * (sides + 1));
            let rise = (path[i + 1] - path[i]).dot(axis);
            let slope = radii[i + 1] - radii[i];
            for (p, r, vv) in [(path[i], radii[i], 0.0), (path[i + 1], radii[i + 1], 1.0)] {
                for k in 0..=sides {
                    let a = k as f32 / sides as f32 * TAU;
                    let out = u * a.cos() + v * a.sin();
                    let n = (out * rise - axis * slope).normalize_or(out);
                    let len = (rise * rise + slope * slope).sqrt();
                    self.vertices.push(Vertex::new(
                        (p + out * r).to_array(),
                        n.to_array(),
                        [a * r.max(0.05), p.dot(axis) + (vv - 1.0) * (len - rise)],
                    ));
                }
            }
            let stride = (sides + 1) as u16;
            for k in 0..sides as u16 {
                let (a, b) = (base + k, base + k + 1);
                let (c, d) = (a + stride, b + stride);
                self.indices.extend([a, b, c, b, d, c]);
            }
        }
    }

    /// A flat disc facing `normal`.
    pub(super) fn disc(&mut self, center: Vec3, normal: Vec3, radius: f32, sides: u32) {
        let normal = normal.normalize_or(Vec3::Y);
        let pick = if normal.y.abs() < 0.9 {
            Vec3::Y
        } else {
            Vec3::X
        };
        let u = normal.cross(pick).normalize();
        let v = normal.cross(u);
        let sides = sides.clamp(3, 64) as u16;
        let base = self.reserve(sides as usize + 1);
        self.vertices.push(Vertex::new(
            center.to_array(),
            normal.to_array(),
            [0.0, 0.0],
        ));
        for k in 0..sides {
            let a = f32::from(k) / f32::from(sides) * TAU;
            let offset = u * (a.cos() * radius) + v * (a.sin() * radius);
            self.vertices.push(Vertex::new(
                (center + offset).to_array(),
                normal.to_array(),
                [a.cos() * radius, a.sin() * radius],
            ));
        }
        for k in 0..sides {
            let (a, b) = (base + 1 + k, base + 1 + (k + 1) % sides);
            self.indices.extend([base, a, b]);
        }
    }
}

/// Points on the circular arc of `radius` about `center` in the plane spanned by `u` and `v`,
/// from angle `from` to `to` (radians, measured from `u` towards `v`).
pub(super) fn arc(
    center: Vec3,
    u: Vec3,
    v: Vec3,
    radius: f32,
    from: f32,
    to: f32,
    segments: u32,
) -> Vec<Vec3> {
    (0..=segments)
        .map(|i| {
            let a = from + (to - from) * (i as f32 / segments as f32);
            center + (u * a.cos() + v * a.sin()) * radius
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn outward(mesh: &MeshData) -> bool {
        mesh.indices.as_chunks::<3>().0.iter().all(|t| {
            let p = |i: u16| Vec3::from(mesh.vertices[i as usize].pos);
            let n = Vec3::from(mesh.vertices[t[0] as usize].normal);
            (p(t[1]) - p(t[0])).cross(p(t[2]) - p(t[0])).dot(n) > 0.0
        })
    }

    #[test]
    fn parts_wind_towards_their_normals() {
        let mut b = Builder::new();
        b.cube(Vec3::new(1.0, 2.0, 3.0), Vec3::new(0.4, 0.2, 0.6));
        b.beam(Vec3::ZERO, Vec3::new(1.0, 2.0, 0.5), 0.1, 0.2, Vec3::Y);
        b.pipe(
            &[Vec3::ZERO, Vec3::Y, Vec3::new(0.5, 2.0, 0.0)],
            0.1,
            8,
            true,
        );
        b.lathe(Vec3::ZERO, &[(0.3, 0.0), (0.2, 0.5), (0.25, 0.6)], 10);
        b.disc(Vec3::Y, Vec3::Y, 0.5, 12);
        b.ring(Vec3::ZERO, Vec3::Z, 1.0, 0.05, 16);
        let meshes = b.finish();
        assert_eq!(meshes.len(), 1);
        assert!(outward(&meshes[0]));
    }

    #[test]
    fn a_full_mesh_starts_another() {
        let mut b = Builder::new();
        for i in 0..3000 {
            b.cube(Vec3::splat(i as f32), Vec3::ONE);
        }
        let meshes = b.finish();
        assert!(meshes.len() == 2 && meshes.iter().all(|m| m.vertices.len() <= MAX_VERTICES));
    }

    #[test]
    fn rng_and_noise_stay_in_range() {
        let mut rng = Rng::new(7);
        assert!((0..1000).all(|_| (0.0..1.0).contains(&rng.f())));
        assert!((0..100).all(|i| (0.0..=1.0).contains(&noise2(i as f32 * 0.37, 1.3))));
    }
}
