//! Mesh building for the hall, in world coordinates and with UVs in metres: smooth sheets of
//! points, sweeps along a line, and pictures cut out of an atlas.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use crate::interact::kit::Parts;

/// Most vertices put into one mesh (the engine's indices are 16 bit).
const FULL: usize = 60_000;

/// A point of a sheet and its place on the texture.
pub(super) type Point = (Vec3, Vec2);

/// Collects sheets into as few meshes as the index size allows.
#[derive(Default)]
pub(super) struct Sheets {
    done: Vec<MeshData>,
    vertices: Vec<Vertex>,
    indices: Vec<u16>,
}

impl Sheets {
    /// Nothing yet.
    pub fn new() -> Self {
        Self::default()
    }

    /// Makes room for `count` more vertices and returns the index of the first.
    fn room(&mut self, count: usize) -> u16 {
        if self.vertices.len() + count > FULL && !self.vertices.is_empty() {
            self.done.push(MeshData::new(
                std::mem::take(&mut self.vertices),
                std::mem::take(&mut self.indices),
            ));
        }
        self.vertices.len() as u16
    }

    /// Adds a smooth sheet through `rows` of equally many points. Its front is the side from
    /// which the rows run up the page while the points of a row run to the right; `flip` turns
    /// it over. A quad `hole(row, column)` is left out.
    pub fn sheet(
        &mut self,
        rows: &[Vec<Point>],
        flip: bool,
        hole: impl Fn(usize, usize) -> bool,
    ) -> &mut Self {
        let across = rows.first().map_or(0, Vec::len);
        if rows.len() < 2 || across < 2 || rows.len() * across > FULL {
            return self;
        }
        let base = self.room(rows.len() * across);
        let sign = if flip { -1.0 } else { 1.0 };
        let at = |r: usize, c: usize| rows[r][c].0;
        // A sheet that closes on itself is smooth across the join.
        let last = rows.len() - 1;
        let same = |a: Vec3, b: Vec3| a.distance_squared(b) < 1e-8;
        let hoop = (0..across).all(|c| same(at(0, c), at(last, c)));
        let sides = |i: usize, end: usize, closed: bool| match i {
            0 => (if closed { end - 1 } else { 0 }, 1),
            i if i == end => (end - 1, if closed { 1 } else { end }),
            i => (i - 1, i + 1),
        };
        for (r, row) in rows.iter().enumerate() {
            let ring = same(at(r, 0), at(r, across - 1));
            let (below, above) = sides(r, last, hoop && last > 1);
            for (c, point) in row.iter().enumerate() {
                let (left, right) = sides(c, across - 1, ring && across > 2);
                let mut along = at(r, right) - at(r, left);
                if along.length_squared() < 1e-10 {
                    // A row drawn together into one point leans as its neighbour does.
                    let next = if r == last { r - 1 } else { r + 1 };
                    along = at(next, right) - at(next, left);
                }
                let up = at(above, c) - at(below, c);
                let normal = (along.cross(up) * sign).normalize_or(Vec3::Y);
                self.vertices.push(Vertex::new(
                    point.0.to_array(),
                    normal.to_array(),
                    point.1.to_array(),
                ));
            }
        }
        for r in 0..rows.len() - 1 {
            for c in 0..across - 1 {
                if hole(r, c) {
                    continue;
                }
                let a = base + (r * across + c) as u16;
                let (b, d) = (a + 1, a + across as u16);
                let e = d + 1;
                if flip {
                    self.indices.extend([a, d, b, b, d, e]);
                } else {
                    self.indices.extend([a, b, d, b, e, d]);
                }
            }
        }
        self
    }

    /// [`Self::sheet`] without holes.
    pub fn whole(&mut self, rows: &[Vec<Point>], flip: bool) -> &mut Self {
        self.sheet(rows, flip, |_, _| false)
    }

    /// A flat rectangle from `corner` along `u` and `v`, with metre UVs starting at `from`;
    /// its front is the side `u x v` points to. Divided so that no side of a quad is longer
    /// than three metres.
    pub fn flat(&mut self, corner: Vec3, u: Vec3, v: Vec3, from: Vec2) -> &mut Self {
        let (lu, lv) = (u.length(), v.length());
        let (nu, nv) = (
            ((lu / 3.0).ceil() as usize).max(1),
            ((lv / 3.0).ceil() as usize).max(1),
        );
        let rows: Vec<Vec<Point>> = (0..=nv)
            .map(|j| {
                let t = j as f32 / nv as f32;
                (0..=nu)
                    .map(|i| {
                        let s = i as f32 / nu as f32;
                        (corner + u * s + v * t, from + Vec2::new(lu * s, -lv * t))
                    })
                    .collect()
            })
            .collect();
        self.whole(&rows, false)
    }

    /// Adds a ready-made mesh placed by `world`.
    pub fn mesh(&mut self, mesh: &MeshData, world: Mat4) -> &mut Self {
        let base = self.room(mesh.vertices.len());
        let normal_matrix = world.inverse().transpose();
        for v in &mesh.vertices {
            let n = normal_matrix.transform_vector3(Vec3::from(v.normal));
            self.vertices.push(Vertex::new(
                world.transform_point3(Vec3::from(v.pos)).to_array(),
                n.normalize_or(Vec3::Y).to_array(),
                v.uv,
            ));
        }
        self.indices.extend(mesh.indices.iter().map(|i| base + i));
        self
    }

    /// The finished meshes.
    pub fn finish(mut self) -> Vec<MeshData> {
        if !self.indices.is_empty() {
            self.done.push(MeshData::new(self.vertices, self.indices));
        }
        self.done
    }

    /// Adds the finished meshes to `scene` under `name`.
    pub fn spawn(self, scene: &mut Scene, material: StandardMaterial, name: &str) -> Vec<NodeId> {
        self.place(scene, material, name, true)
    }

    /// [`Self::spawn`] for what is painted on a surface or thinner than a shadow can show.
    pub fn lay(self, scene: &mut Scene, material: StandardMaterial, name: &str) -> Vec<NodeId> {
        self.place(scene, material, name, false)
    }

    fn place(
        self,
        scene: &mut Scene,
        material: StandardMaterial,
        name: &str,
        cast: bool,
    ) -> Vec<NodeId> {
        self.finish()
            .into_iter()
            .map(|mesh| {
                scene.add(
                    Mesh::new(Geometry::custom(mesh), material)
                        .with_name(name)
                        .with_cast_shadow(cast),
                )
            })
            .collect()
    }
}

/// Sides of a section of a line: across and up, square to the way the line goes there.
#[derive(Clone, Copy, Debug)]
pub(super) struct Frame {
    /// The point on the line.
    pub at: Vec3,
    /// Unit direction along the line.
    pub along: Vec3,
    /// Unit direction to the right of it.
    pub right: Vec3,
    /// Unit direction up from it.
    pub up: Vec3,
    /// Distance from the start of the line.
    pub run: f32,
}

/// A frame at every point of `line`, none turned about the line against its neighbour.
pub(super) fn frames(line: &[Vec3], up: Vec3) -> Vec<Frame> {
    let last = line.len().saturating_sub(1);
    let (mut up, mut run) = (up, 0.0);
    (0..line.len())
        .map(|i| {
            let along = (line[(i + 1).min(last)] - line[i.saturating_sub(1)]).normalize_or(Vec3::Z);
            up = (up - along * up.dot(along)).normalize_or(along.any_orthonormal_vector());
            if i > 0 {
                run += (line[i] - line[i - 1]).length();
            }
            Frame {
                at: line[i],
                along,
                right: along.cross(up),
                up,
                run,
            }
        })
        .collect()
}

/// The skin of a round tube of `radius` along `frames`, as a sheet whose front is its inside.
/// `u` runs along it in metres times `scale.x`; `v` runs once round times `scale.y`, with a half
/// at the bottom.
pub(super) fn tube(frames: &[Frame], radius: f32, sides: usize, scale: Vec2) -> Vec<Vec<Point>> {
    (0..=sides)
        .map(|k| {
            let turn = k as f32 / sides as f32;
            // From the top, clockwise for somebody looking along the line.
            let angle = turn * TAU;
            frames
                .iter()
                .map(|f| {
                    let out = f.up * angle.cos() + f.right * angle.sin();
                    (
                        f.at + out * radius,
                        Vec2::new(f.run * scale.x, turn * scale.y),
                    )
                })
                .collect()
        })
        .collect()
}

/// A rectangle of an atlas `side` texels across.
#[derive(Clone, Copy, Debug)]
pub(super) struct Cut {
    /// Left edge, top edge, width and height in texels.
    pub texels: [f32; 4],
    /// Texels along the whole atlas.
    pub side: Vec2,
}

impl Cut {
    /// A rectangle of a square 2048 atlas.
    pub const fn new(x: f32, y: f32, width: f32, height: f32) -> Self {
        Self {
            texels: [x, y, width, height],
            side: Vec2::splat(2048.0),
        }
    }

    /// The UV of the point `s` across and `t` down, both `0..1`.
    pub fn uv(&self, s: f32, t: f32) -> Vec2 {
        let [x, y, w, h] = self.texels;
        Vec2::new(x + w * s, y + h * t) / self.side
    }
}

impl Sheets {
    /// A picture `size` metres wide and high, centred on `at` and facing `out`.
    pub fn picture(&mut self, cut: Cut, at: Vec3, out: Vec3, size: Vec2) -> &mut Self {
        let up = if out.y.abs() > 0.9 {
            Vec3::NEG_Z
        } else {
            Vec3::Y
        };
        self.picture_up(cut, at, (out, up), size)
    }

    /// [`Self::picture`] with the direction its top edge lies in.
    pub fn picture_up(
        &mut self,
        cut: Cut,
        at: Vec3,
        (out, up): (Vec3, Vec3),
        size: Vec2,
    ) -> &mut Self {
        let right = up.cross(out).normalize_or(Vec3::X);
        let up = out.cross(right).normalize_or(Vec3::Y);
        let row = |t: f32| -> Vec<Point> {
            [0.0, 1.0]
                .map(|s| {
                    let p = at + right * ((s - 0.5) * size.x) + up * ((0.5 - t) * size.y);
                    (p, cut.uv(s, t))
                })
                .to_vec()
        };
        self.whole(&[row(1.0), row(0.0)], false)
    }

    /// A round picture of `radius`, centred on `at` and facing `out`, cut from the largest
    /// circle in `cut` (less its edge).
    pub fn disc(&mut self, cut: Cut, at: Vec3, out: Vec3, radius: f32) -> &mut Self {
        let right = Vec3::Y.cross(out).normalize_or(Vec3::X);
        let up = out.cross(right);
        let rim = |k: usize| {
            let a = k as f32 / 40.0 * TAU;
            (
                at + (right * a.cos() + up * a.sin()) * radius,
                cut.uv(0.5 + 0.478 * a.cos(), 0.5 - 0.478 * a.sin()),
            )
        };
        let outer: Vec<Point> = (0..=40).map(rim).collect();
        let inner = vec![(at, cut.uv(0.5, 0.5)); outer.len()];
        let base = self.room(outer.len() * 2);
        for (p, uv) in outer.iter().chain(&inner) {
            self.vertices
                .push(Vertex::new(p.to_array(), out.to_array(), uv.to_array()));
        }
        let n = outer.len() as u16;
        for k in 0..n - 1 {
            self.indices.extend([base + n + k, base + k, base + k + 1]);
        }
        self
    }
}

/// A repeatable number in `0..1` for the cell `(i, j)`; `salt` tells the uses apart.
pub(super) fn hash(i: i32, j: i32, salt: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9e37_79b1)
        ^ (j as u32).wrapping_mul(0x85eb_ca77)
        ^ salt.wrapping_mul(0xc2b2_ae3d);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    ((h ^ (h >> 15)) >> 8) as f32 / 16_777_216.0
}

/// Smoothstep from `a` to `b`.
pub(super) fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// A quarter turn that lays a mesh made along `+Y` along `+Z`.
pub(super) fn lying() -> Quat {
    Quat::from_rotation_x(FRAC_PI_2)
}

/// The turn that takes `+X` to `along` and `+Z` as near to `face` as it goes.
pub(super) fn facing(along: Vec3, face: Vec3) -> Quat {
    let lay = Quat::from_rotation_arc(Vec3::X, along);
    let want = (face - along * face.dot(along)).normalize_or(lay * Vec3::Z);
    let has = lay * Vec3::Z;
    let angle = along.dot(has.cross(want)).atan2(has.dot(want));
    Quat::from_axis_angle(along, angle) * lay
}

/// A block with a single facet to its rounded edges: for what is small or far off, and there by
/// the dozen.
pub(super) fn brick(parts: &mut Parts, size: Vec3, radius: f32, at: Vec3, turn: Quat) {
    let mesh = crate::assets::uv::rounded_box_m(size, radius, 1);
    parts.add(&mesh, Mat4::from_rotation_translation(turn, at));
}
