//! Mesh-building kit for the depot: many small shapes merged into a few large meshes so a
//! detailed prop costs one draw call per material.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use crate::zone::Collider;

/// Most vertices put into one mesh (indices are `u16`).
const MAX_VERTICES: usize = 60_000;

/// A deterministic pseudo-random number generator (no global state, no clock).
pub(super) struct Rng(u32);

impl Rng {
    pub(super) const fn new(seed: u32) -> Self {
        Self(seed.wrapping_mul(747_796_405).wrapping_add(2_891_336_453))
    }

    /// The next value in `0.0..1.0`.
    pub(super) fn f(&mut self) -> f32 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 17;
        self.0 ^= self.0 << 5;
        (self.0 >> 8) as f32 / 16_777_216.0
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
}

/// Geometry of one material, accumulated shape by shape and split into meshes that fit `u16`
/// indices. Texture coordinates are in metres unless a shape takes explicit ones.
pub(super) struct Part {
    done: Vec<MeshData>,
    cur: MeshData,
}

impl Part {
    pub(super) fn new() -> Self {
        Self {
            done: Vec::new(),
            cur: MeshData::new(Vec::new(), Vec::new()),
        }
    }

    /// Makes room for `count` more vertices and returns the index of the first.
    fn base(&mut self, count: usize) -> u16 {
        if self.cur.vertices.len() + count > MAX_VERTICES {
            let full = std::mem::replace(&mut self.cur, MeshData::new(Vec::new(), Vec::new()));
            self.done.push(full);
        }
        self.cur.vertices.len() as u16
    }

    fn vertex(&mut self, p: Vec3, n: Vec3, uv: Vec2) {
        self.cur
            .vertices
            .push(Vertex::new(p.to_array(), n.to_array(), uv.to_array()));
    }

    /// Replaces every texture coordinate by `f(position, normal)`: a projection applied to
    /// everything built so far.
    pub(super) fn remap(&mut self, f: impl Fn(Vec3, Vec3) -> Vec2) {
        for mesh in self.done.iter_mut().chain(std::iter::once(&mut self.cur)) {
            for vertex in &mut mesh.vertices {
                vertex.uv = f(Vec3::from(vertex.pos), Vec3::from(vertex.normal)).to_array();
            }
        }
    }

    /// Takes the part to pieces and sorts its triangles into two new parts. `f` gets a
    /// triangle's centroid and normal and one of its corners, and returns which part the
    /// triangle goes to (`true` for the first) and that corner's new texture coordinate.
    pub(super) fn sort(self, f: impl Fn(Vec3, Vec3, Vec3) -> (bool, Vec2)) -> (Part, Part) {
        let (mut first, mut second) = (Part::new(), Part::new());
        for mesh in self.finish() {
            for tri in mesh.indices.as_chunks::<3>().0 {
                let corners = [0, 1, 2].map(|k| mesh.vertices[tri[k] as usize]);
                let centre = corners.iter().map(|c| Vec3::from(c.pos)).sum::<Vec3>() / 3.0;
                let normal = Vec3::from(corners[0].normal);
                let to = if f(centre, normal, centre).0 {
                    &mut first
                } else {
                    &mut second
                };
                let b = to.base(3);
                for corner in corners {
                    let n = Vec3::from(corner.normal);
                    let uv = f(centre, normal, Vec3::from(corner.pos)).1;
                    to.vertex(Vec3::from(corner.pos), n, uv);
                }
                to.cur.indices.extend([b, b + 1, b + 2]);
            }
        }
        (first, second)
    }

    /// A quad whose corners run counter-clockwise seen from its front.
    pub(super) fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4]) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        let b = self.base(4);
        for (p, uv) in p.into_iter().zip(uv) {
            self.vertex(p, n, uv);
        }
        self.cur.indices.extend([b, b + 1, b + 2, b, b + 2, b + 3]);
    }

    /// A triangle, counter-clockwise seen from its front.
    pub(super) fn tri(&mut self, p: [Vec3; 3], uv: [Vec2; 3]) {
        let n = (p[1] - p[0]).cross(p[2] - p[0]).normalize_or(Vec3::Y);
        let b = self.base(3);
        for (p, uv) in p.into_iter().zip(uv) {
            self.vertex(p, n, uv);
        }
        self.cur.indices.extend([b, b + 1, b + 2]);
    }

    /// A flat card centred on `c`, spanned by the half-vectors `right` and `up`, showing the
    /// texture rectangle `uv` (`[u0, v0, u1, v1]`, `v0` at the top).
    pub(super) fn card(&mut self, c: Vec3, right: Vec3, up: Vec3, uv: [f32; 4]) {
        self.quad(
            [
                c - right - up,
                c + right - up,
                c + right + up,
                c - right + up,
            ],
            [
                Vec2::new(uv[0], uv[3]),
                Vec2::new(uv[2], uv[3]),
                Vec2::new(uv[2], uv[1]),
                Vec2::new(uv[0], uv[1]),
            ],
        );
    }

    /// A box of `size` placed by `m` (rotation and translation), with metre UVs that start at a
    /// different place on every box so neighbours do not show the same piece of texture.
    pub(super) fn bxm(&mut self, m: Mat4, size: Vec3) {
        let h = size.abs() * 0.5;
        let t = m.w_axis.truncate();
        let shift = Vec2::new(
            (t.x * 0.731 + t.z * 0.377 + t.y * 0.219).rem_euclid(4.0),
            (t.y * 0.613 + t.x * 0.287 + t.z * 0.451).rem_euclid(4.0),
        );
        let faces: [(Vec3, Vec3, Vec3); 6] = [
            (Vec3::Z, Vec3::X, Vec3::NEG_Y),
            (Vec3::NEG_Z, Vec3::NEG_X, Vec3::NEG_Y),
            (Vec3::X, Vec3::NEG_Z, Vec3::NEG_Y),
            (Vec3::NEG_X, Vec3::Z, Vec3::NEG_Y),
            (Vec3::Y, Vec3::X, Vec3::Z),
            (Vec3::NEG_Y, Vec3::X, Vec3::NEG_Z),
        ];
        for (n, u_dir, v_dir) in faces {
            let (hu, hv) = ((u_dir * h).length(), (v_dir * h).length());
            let corner = |su: f32, sv: f32| {
                m.transform_point3(n * h + u_dir * (su * hu) + v_dir * (sv * hv))
            };
            let uv = |su: f32, sv: f32| shift + Vec2::new((su + 1.0) * hu, (sv + 1.0) * hv);
            // Counter-clockwise seen from outside: u, then against v.
            self.quad(
                [
                    corner(-1.0, 1.0),
                    corner(1.0, 1.0),
                    corner(1.0, -1.0),
                    corner(-1.0, -1.0),
                ],
                [uv(-1.0, 1.0), uv(1.0, 1.0), uv(1.0, -1.0), uv(-1.0, -1.0)],
            );
        }
    }

    /// An axis-aligned box.
    pub(super) fn bx(&mut self, center: Vec3, size: Vec3) {
        self.bxm(Mat4::from_translation(center), size);
    }

    /// A rotated box.
    pub(super) fn bxr(&mut self, center: Vec3, size: Vec3, rotation: Quat) {
        self.bxm(Mat4::from_rotation_translation(rotation, center), size);
    }

    /// An axis-aligned box from two opposite corners.
    pub(super) fn span(&mut self, a: Vec3, b: Vec3) {
        self.bx((a + b) * 0.5, (b - a).abs());
    }

    /// A bar of rectangular section `w` (sideways) by `h` (towards `up`) from `a` to `b`.
    pub(super) fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32) {
        let d = b - a;
        let len = d.length();
        if len < 1e-5 {
            return;
        }
        let z = d / len;
        let helper = if z.y.abs() > 0.95 { Vec3::X } else { Vec3::Y };
        let x = helper.cross(z).normalize();
        let y = z.cross(x);
        let m = Mat4::from_cols(
            x.extend(0.0),
            y.extend(0.0),
            z.extend(0.0),
            ((a + b) * 0.5).extend(1.0),
        );
        self.bxm(m, Vec3::new(w, h, len));
    }

    /// A round bar or cone frustum from `a` (radius `ra`) to `b` (radius `rb`).
    pub(super) fn tube(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, segments: u32, caps: bool) {
        let d = b - a;
        let len = d.length();
        if len < 1e-5 {
            return;
        }
        let axis = d / len;
        let helper = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let u = helper.cross(axis).normalize();
        let v = axis.cross(u);
        let seg = segments.clamp(3, 96);
        let base = self.base((seg as usize + 1) * 2);
        for i in 0..=seg {
            let t = i as f32 / seg as f32;
            let (s, c) = (t * TAU).sin_cos();
            let radial = u * c + v * s;
            let arc = t * TAU * ra.max(rb);
            self.vertex(a + radial * ra, radial, Vec2::new(arc, 0.0));
            self.vertex(b + radial * rb, radial, Vec2::new(arc, len));
        }
        for i in 0..seg as u16 {
            let k = base + i * 2;
            self.cur
                .indices
                .extend([k, k + 2, k + 1, k + 1, k + 2, k + 3]);
        }
        if caps {
            for (center, radius, normal) in [(a, ra, -axis), (b, rb, axis)] {
                if radius < 1e-4 {
                    continue;
                }
                let base = self.base(seg as usize + 2);
                self.vertex(center, normal, Vec2::splat(radius));
                for i in 0..=seg {
                    let (s, c) = (i as f32 / seg as f32 * TAU).sin_cos();
                    let radial = u * c + v * s;
                    self.vertex(
                        center + radial * radius,
                        normal,
                        Vec2::new(c * radius + radius, s * radius + radius),
                    );
                }
                for i in 1..=seg as u16 {
                    if normal.dot(axis) > 0.0 {
                        self.cur.indices.extend([base, base + i, base + i + 1]);
                    } else {
                        self.cur.indices.extend([base, base + i + 1, base + i]);
                    }
                }
            }
        }
    }

    /// A round bar of constant radius with end caps.
    pub(super) fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, segments: u32) {
        self.tube(a, b, radius, radius, segments, true);
    }

    /// A round bar following `points`, with a ball of the same radius hiding each bend.
    pub(super) fn pipe(&mut self, points: &[Vec3], radius: f32, segments: u32) {
        for pair in points.windows(2) {
            self.tube(pair[0], pair[1], radius, radius, segments, false);
        }
        for p in &points[1..points.len().saturating_sub(1)] {
            self.ball(*p, radius, segments.max(6));
        }
    }

    /// A sphere.
    pub(super) fn ball(&mut self, center: Vec3, radius: f32, segments: u32) {
        let around = segments.clamp(4, 48);
        let up = (around / 2).max(3);
        let base = self.base(((around + 1) * (up + 1)) as usize);
        for k in 0..=up {
            let phi = k as f32 / up as f32 * std::f32::consts::PI;
            for i in 0..=around {
                let theta = i as f32 / around as f32 * TAU;
                let n = Vec3::new(phi.sin() * theta.cos(), phi.cos(), phi.sin() * theta.sin());
                self.vertex(
                    center + n * radius,
                    n,
                    Vec2::new(theta * radius, phi * radius),
                );
            }
        }
        let row = (around + 1) as u16;
        for k in 0..up as u16 {
            for i in 0..around as u16 {
                let a = base + k * row + i;
                let b = a + row;
                self.cur.indices.extend([a, a + 1, b, a + 1, b + 1, b]);
            }
        }
    }

    /// A torus of major radius `major` and tube radius `minor` around `axis` at `center`.
    pub(super) fn torus(
        &mut self,
        center: Vec3,
        axis: Vec3,
        major: f32,
        minor: f32,
        seg: (u32, u32),
    ) {
        let axis = axis.normalize_or(Vec3::Y);
        let helper = if axis.y.abs() > 0.9 { Vec3::X } else { Vec3::Y };
        let u = helper.cross(axis).normalize();
        let v = axis.cross(u);
        let (around, section) = (seg.0.clamp(3, 96), seg.1.clamp(3, 24));
        let base = self.base(((around + 1) * (section + 1)) as usize);
        for i in 0..=around {
            let (s, c) = (i as f32 / around as f32 * TAU).sin_cos();
            let radial = u * c + v * s;
            for k in 0..=section {
                let (ss, cs) = (k as f32 / section as f32 * TAU).sin_cos();
                let n = radial * cs + axis * ss;
                self.vertex(
                    center + radial * major + n * minor,
                    n,
                    Vec2::new(
                        i as f32 / around as f32 * TAU * major,
                        k as f32 / section as f32 * TAU * minor,
                    ),
                );
            }
        }
        let row = (section + 1) as u16;
        for i in 0..around as u16 {
            for k in 0..section as u16 {
                let a = base + i * row + k;
                let b = a + row;
                self.cur.indices.extend([a, b, a + 1, a + 1, b, b + 1]);
            }
        }
    }

    /// A quad given in any winding, turned to face `towards`.
    pub(super) fn quad_facing(&mut self, p: [Vec3; 4], uv: [Vec2; 4], towards: Vec3) {
        if (p[1] - p[0]).cross(p[2] - p[0]).dot(towards) >= 0.0 {
            self.quad(p, uv);
        } else {
            self.quad([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]]);
        }
    }

    /// A strip of quads lofted through cross-sections (`sections[i]` is one row of points).
    /// `flip` turns the surface over. `u` runs along the row and `v` along the loft, in metres.
    pub(super) fn loft(&mut self, sections: &[Vec<Vec3>], flip: bool) {
        let mut v = 0.0;
        for pair in sections.windows(2) {
            let (r0, r1) = (&pair[0], &pair[1]);
            let step = (r1[0] - r0[0]).length();
            let mut u = 0.0;
            for i in 0..r0.len().min(r1.len()) - 1 {
                let du = (r0[i + 1] - r0[i]).length();
                let uv = [
                    Vec2::new(u, v),
                    Vec2::new(u + du, v),
                    Vec2::new(u + du, v + step),
                    Vec2::new(u, v + step),
                ];
                let p = [r0[i], r0[i + 1], r1[i + 1], r1[i]];
                if flip {
                    self.quad([p[3], p[2], p[1], p[0]], [uv[3], uv[2], uv[1], uv[0]]);
                } else {
                    self.quad(p, uv);
                }
                u += du;
            }
            v += step;
        }
    }

    /// Appends another part's geometry into this one, splitting cleanly at [`MAX_VERTICES`].
    pub(super) fn extend(&mut self, other: Part) {
        for mesh in other.finish() {
            let count = mesh.vertices.len();
            if count == 0 {
                continue;
            }
            let base = self.base(count);
            self.cur.vertices.extend(mesh.vertices);
            self.cur
                .indices
                .extend(mesh.indices.into_iter().map(|i| base + i));
        }
    }

    /// The finished meshes.
    pub(super) fn finish(mut self) -> Vec<MeshData> {
        if !self.cur.vertices.is_empty() {
            self.done.push(self.cur);
        }
        self.done
    }
}

/// How a finished [`Part`] is added to the scene.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Emit {
    /// Lit by the irradiance volume instead of a lightmap.
    pub(super) probe: bool,
    /// Casts runtime and baked shadows.
    pub(super) shadow: bool,
    /// Drawn in planar puddle reflections.
    pub(super) mirror: bool,
}

impl Emit {
    /// Lightmapped, shadow-casting: the shell of the building.
    pub(super) const BAKED: Self = Self {
        probe: false,
        shadow: true,
        mirror: true,
    };
    /// Probe-lit, shadow-casting: props.
    pub(super) const PROP: Self = Self {
        probe: true,
        shadow: true,
        mirror: true,
    };
    /// Probe-lit, casting no shadow: glass, cards, glow.
    pub(super) const GHOST: Self = Self {
        probe: true,
        shadow: false,
        mirror: true,
    };

    /// Omits this mesh from planar mirror passes (for low floor clutter, decals, and tiny props).
    pub(super) const fn no_mirror(mut self) -> Self {
        self.mirror = false;
        self
    }
}

/// The scene under construction with what the zone collects on the side.
pub(super) struct Stage {
    pub(super) scene: Scene,
    pub(super) colliders: Vec<Collider>,
    pub(super) probe_lit: Vec<NodeId>,
    /// What has grown in since the depot was shut.
    pub(super) overgrowth: Vec<NodeId>,
    /// Static geometry merged by `(material, Emit)` to keep draw calls low.
    batches: Vec<(StandardMaterial, Emit, Part)>,
}

impl Stage {
    pub(super) fn new(scene: Scene) -> Self {
        Self {
            scene,
            colliders: Vec::new(),
            probe_lit: Vec::new(),
            overgrowth: Vec::new(),
            batches: Vec::new(),
        }
    }

    /// Queues `part` to be merged with other static geometry sharing `material` and `how`.
    #[expect(dead_code, reason = "available for untracked static prop batches")]
    pub(super) fn emit_batched(&mut self, part: Part, material: StandardMaterial, how: Emit) {
        if let Some((_, _, existing)) = self
            .batches
            .iter_mut()
            .find(|(m, h, _)| *m == material && *h == how)
        {
            existing.extend(part);
        } else {
            self.batches.push((material, how, part));
        }
    }

    /// Adds `part` immediately as its own mesh(es) and returns the created node IDs.
    pub(super) fn emit(
        &mut self,
        part: Part,
        material: StandardMaterial,
        how: Emit,
    ) -> Vec<NodeId> {
        let mut nodes = Vec::new();
        for mesh in part.finish() {
            let node = self.scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_cast_shadow(how.shadow)
                    .with_reflect_in_mirrors(how.mirror)
                    .with_pickable(false),
            );
            if how.probe {
                self.probe_lit.push(node);
            }
            nodes.push(node);
        }
        nodes
    }

    /// Flushes all merged static batches into the scene.
    pub(super) fn finish(&mut self) {
        let batches = std::mem::take(&mut self.batches);
        for (material, how, part) in batches {
            let _ = self.emit(part, material, how);
        }
    }

    /// A solid axis-aligned box between two corners.
    pub(super) fn solid(&mut self, a: Vec3, b: Vec3) {
        self.colliders.push(Collider::aabb(a, b));
    }
}

/// Rotation about Y then translation: the placement of a prop standing on the floor.
pub(super) fn place(at: Vec3, yaw: f32) -> Mat4 {
    Mat4::from_rotation_translation(Quat::from_rotation_y(yaw), at)
}

/// A [`Part`] wrapper that adds shapes in a local frame (a prop built around its own origin).
pub(super) struct Local<'a> {
    pub(super) part: &'a mut Part,
    pub(super) m: Mat4,
}

impl Local<'_> {
    fn p(&self, p: Vec3) -> Vec3 {
        self.m.transform_point3(p)
    }

    pub(super) fn bx(&mut self, center: Vec3, size: Vec3) {
        self.part.bxm(self.m * Mat4::from_translation(center), size);
    }

    pub(super) fn bxr(&mut self, center: Vec3, size: Vec3, rotation: Quat) {
        self.part.bxm(
            self.m * Mat4::from_rotation_translation(rotation, center),
            size,
        );
    }

    pub(super) fn beam(&mut self, a: Vec3, b: Vec3, w: f32, h: f32) {
        self.part.beam(self.p(a), self.p(b), w, h);
    }

    pub(super) fn rod(&mut self, a: Vec3, b: Vec3, radius: f32, segments: u32) {
        self.part.rod(self.p(a), self.p(b), radius, segments);
    }

    pub(super) fn tube(&mut self, a: Vec3, b: Vec3, ra: f32, rb: f32, segments: u32, caps: bool) {
        self.part.tube(self.p(a), self.p(b), ra, rb, segments, caps);
    }

    pub(super) fn ball(&mut self, center: Vec3, radius: f32, segments: u32) {
        self.part.ball(self.p(center), radius, segments);
    }

    pub(super) fn torus(
        &mut self,
        center: Vec3,
        axis: Vec3,
        major: f32,
        minor: f32,
        seg: (u32, u32),
    ) {
        self.part.torus(
            self.p(center),
            self.m.transform_vector3(axis),
            major,
            minor,
            seg,
        );
    }

    pub(super) fn pipe(&mut self, points: &[Vec3], radius: f32, segments: u32) {
        let world: Vec<Vec3> = points.iter().map(|p| self.p(*p)).collect();
        self.part.pipe(&world, radius, segments);
    }

    pub(super) fn card(&mut self, c: Vec3, right: Vec3, up: Vec3, uv: [f32; 4]) {
        self.part.card(
            self.p(c),
            self.m.transform_vector3(right),
            self.m.transform_vector3(up),
            uv,
        );
    }

    pub(super) fn quad(&mut self, p: [Vec3; 4], uv: [Vec2; 4]) {
        self.part.quad(p.map(|p| self.p(p)), uv);
    }
}
