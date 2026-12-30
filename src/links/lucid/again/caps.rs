//! Mushrooms as high as houses, of four kinds. The light of the rose comes through their caps, and one sees
//! every gill.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::register;
use crate::links::meshkit::{hash1, noise, smooth, tint};

/// What grows here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Red, with the rags of its veil on it.
    Fly,
    /// Tall and pale, a bell whose hem turns to ink.
    Ink,
    /// A funnel of gold with folds that run down its stem.
    Gold,
    /// Small lilac bonnets that stand in rings.
    Bonnet,
}

impl Kind {
    pub const ALL: [Self; 4] = [Self::Fly, Self::Ink, Self::Gold, Self::Bonnet];

    /// How it goes round its axis: the stem from the ground, the gills out to the hem, and the cap from there
    /// to its top. Each point: how far out, how high, and where in the picture.
    const fn line(self) -> [&'static [(f32, f32, f32)]; 3] {
        match self {
            Self::Fly => [
                &[
                    (0.100, 0.00, 0.99),
                    (0.074, 0.10, 0.95),
                    (0.056, 0.35, 0.92),
                    (0.050, 0.62, 0.87),
                    (0.062, 0.84, 0.83),
                ],
                &[
                    (0.060, 0.835, 0.51),
                    (0.170, 0.800, 0.58),
                    (0.290, 0.742, 0.68),
                    (0.400, 0.665, 0.80),
                ],
                &[
                    (0.400, 0.662, 0.49),
                    (0.424, 0.672, 0.47),
                    (0.418, 0.715, 0.42),
                    (0.372, 0.800, 0.33),
                    (0.285, 0.890, 0.22),
                    (0.165, 0.962, 0.11),
                    (0.000, 1.000, 0.005),
                ],
            ],
            Self::Ink => [
                &[
                    (0.052, 0.00, 0.99),
                    (0.038, 0.08, 0.95),
                    (0.031, 0.35, 0.92),
                    (0.028, 0.60, 0.87),
                    (0.032, 0.74, 0.83),
                ],
                &[
                    (0.032, 0.735, 0.51),
                    (0.080, 0.680, 0.58),
                    (0.130, 0.610, 0.68),
                    (0.176, 0.520, 0.80),
                ],
                &[
                    (0.176, 0.518, 0.49),
                    (0.190, 0.532, 0.47),
                    (0.176, 0.610, 0.42),
                    (0.158, 0.730, 0.33),
                    (0.134, 0.860, 0.22),
                    (0.084, 0.960, 0.11),
                    (0.000, 1.000, 0.005),
                ],
            ],
            Self::Gold => [
                &[
                    (0.110, 0.00, 0.99),
                    (0.080, 0.12, 0.95),
                    (0.074, 0.28, 0.92),
                    (0.090, 0.42, 0.87),
                    (0.122, 0.52, 0.83),
                ],
                &[
                    (0.122, 0.520, 0.51),
                    (0.200, 0.690, 0.58),
                    (0.300, 0.840, 0.68),
                    (0.405, 0.925, 0.80),
                ],
                &[
                    (0.405, 0.925, 0.49),
                    (0.432, 0.950, 0.47),
                    (0.415, 0.975, 0.42),
                    (0.350, 0.965, 0.33),
                    (0.250, 0.900, 0.22),
                    (0.130, 0.800, 0.11),
                    (0.000, 0.740, 0.005),
                ],
            ],
            Self::Bonnet => [
                &[
                    (0.034, 0.00, 0.99),
                    (0.028, 0.10, 0.95),
                    (0.024, 0.35, 0.92),
                    (0.022, 0.55, 0.87),
                    (0.026, 0.74, 0.83),
                ],
                &[
                    (0.026, 0.735, 0.51),
                    (0.110, 0.700, 0.58),
                    (0.190, 0.655, 0.68),
                    (0.260, 0.600, 0.80),
                ],
                &[
                    (0.260, 0.598, 0.49),
                    (0.276, 0.606, 0.47),
                    (0.258, 0.670, 0.42),
                    (0.204, 0.780, 0.33),
                    (0.132, 0.890, 0.22),
                    (0.064, 0.970, 0.11),
                    (0.000, 1.000, 0.005),
                ],
            ],
        }
    }

    /// The light in its gills when they are lit.
    pub fn light(self) -> Vec3 {
        Vec3::from(tint(self.glows(), 1.5))
    }

    /// How far its foot, its cap and the height of its hem are, as shares of how high it is.
    pub const fn foot(self) -> f32 {
        self.line()[0][0].0
    }

    pub const fn wide(self) -> f32 {
        match self {
            Self::Fly => 0.424,
            Self::Ink => 0.190,
            Self::Gold => 0.432,
            Self::Bonnet => 0.276,
        }
    }

    #[cfg(test)]
    pub const fn hem(self) -> f32 {
        match self {
            Self::Fly => 0.65,
            Self::Ink => 0.51,
            // It opens upwards.
            Self::Gold => 0.52,
            Self::Bonnet => 0.59,
        }
    }

    /// How much its hem hangs up and down, and how often round it.
    const fn sags(self) -> (f32, f32) {
        match self {
            Self::Fly => (0.018, 3.0),
            Self::Ink => (0.010, 7.0),
            Self::Gold => (0.052, 5.0),
            Self::Bonnet => (0.012, 4.0),
        }
    }

    /// Its colours: the cap at its middle and further out, its hem; the gills deep down and at their edges;
    /// the stem above and below.
    const fn colors(self) -> [[f32; 3]; 7] {
        match self {
            Self::Fly => [
                [0.52, 0.09, 0.09],
                [0.80, 0.30, 0.17],
                [0.88, 0.62, 0.44],
                [0.34, 0.13, 0.08],
                [0.96, 0.78, 0.58],
                [0.88, 0.78, 0.64],
                [0.60, 0.47, 0.36],
            ],
            Self::Ink => [
                [0.93, 0.89, 0.84],
                [0.82, 0.76, 0.78],
                [0.17, 0.12, 0.24],
                [0.12, 0.08, 0.18],
                [0.66, 0.54, 0.66],
                [0.92, 0.88, 0.84],
                [0.74, 0.68, 0.66],
            ],
            Self::Gold => [
                [0.80, 0.42, 0.08],
                [0.97, 0.66, 0.16],
                [1.00, 0.82, 0.42],
                [0.62, 0.28, 0.06],
                [1.00, 0.74, 0.30],
                [0.98, 0.72, 0.30],
                [0.86, 0.62, 0.34],
            ],
            Self::Bonnet => [
                [0.44, 0.26, 0.50],
                [0.72, 0.52, 0.76],
                [0.92, 0.80, 0.90],
                [0.32, 0.18, 0.38],
                [0.90, 0.76, 0.88],
                [0.84, 0.76, 0.84],
                [0.52, 0.40, 0.50],
            ],
        }
    }

    /// The colour of the light that comes through it.
    const fn glows(self) -> u32 {
        match self {
            Self::Fly => 0xff8a56,
            Self::Ink => 0xf2d2dc,
            Self::Gold => 0xffb43c,
            Self::Bonnet => 0xd89af0,
        }
    }
}

/// Its picture: above, the skin of the cap from its edge to its middle; under that the gills from the
/// stem to the edge; and the stem at the bottom.
fn skin(kind: Kind) -> Texture2D {
    const SIZE: u32 = 512;
    let mut texels = Vec::with_capacity((SIZE * SIZE * 4) as usize);
    let [middle, outer, hem, deep, edge, upper, lower] = kind.colors().map(Vec3::from);
    let salt = 971 + 40 * kind as u32;
    for y in 0..SIZE {
        let v = y as f32 / SIZE as f32;
        for x in 0..SIZE {
            let u = x as f32 / SIZE as f32;
            let grain =
                noise(u * 150.0, v * 90.0, salt) * 0.5 + noise(u * 61.0, v * 33.0, salt + 1) * 0.5;
            let color = if v < 0.5 {
                let up = 1.0 - v * 2.0;
                // No two sides of one are alike: it is bleached here and there.
                let patch = noise(u * 5.0, up * 2.4, salt + 2);
                let t = (smooth(0.9, 0.1, up) + 0.7 * (patch - 0.5)).clamp(0.0, 1.0);
                let streaks = 0.84 + 0.28 * noise(u * 170.0, up * 5.0, salt + 3);
                let rim = smooth(0.24, 0.0, up + 0.12 * (patch - 0.5));
                let base = (middle.lerp(outer, t) * streaks).lerp(hem, rim * 0.85);
                if kind == Kind::Fly {
                    let around = (9.0 + 22.0 * (1.0 - up)).floor();
                    let cell = (u * around, up * 7.0);
                    let id = (cell.0.floor() * 57.0 + cell.1.floor() * 131.0) as u32;
                    let off = Vec2::new(
                        cell.0.fract() - 0.3 - 0.4 * hash1(id, 974),
                        cell.1.fract() - 0.3 - 0.4 * hash1(id, 975),
                    )
                    .length();
                    // Rags of every size, and many of them washed off.
                    let size = 0.14 + 0.16 * hash1(id, 977);
                    let rag = smooth(size, size - 0.08, off + 0.22 * (grain - 0.5))
                        * f32::from(u8::from(hash1(id, 976) < 0.34));
                    base.lerp(Vec3::new(0.92, 0.84, 0.70), rag)
                } else {
                    // Fine lines from the top to the hem.
                    let line = ((u * 72.0).fract() - 0.5).abs() * 2.0;
                    base * (0.88 + 0.16 * smooth(0.1, 0.6, line) * smooth(1.0, 0.4, up))
                }
            } else if v < 0.82 {
                // Gills: every other one goes only half way in.
                let out = (v - 0.5) / 0.32;
                let blade = |at: f32| ((at).fract() - 0.5).abs() * 2.0;
                let many = if kind == Kind::Gold { 40.0 } else { 64.0 };
                let long = smooth(0.18, 0.62, blade(u * many));
                let short = smooth(0.18, 0.62, blade(u * many + 0.5));
                let depth = long * (1.0 - (1.0 - short) * smooth(0.35, 0.5, out));
                // They run down onto the stem, and take its colour there.
                let runs = if kind == Kind::Gold { 0.52 } else { 0.20 };
                let down = smooth(runs, 0.0, out);
                deep.lerp(edge, 0.16 + 0.84 * depth)
                    .lerp(upper, down * (0.50 + 0.50 * depth.max(down)))
                    * (0.88 + 0.22 * grain)
            } else {
                let up = (v - 0.82) / 0.18;
                let fibres = noise(u * 90.0, up * 4.0, salt + 6);
                let fine_rib = ((u * 40.0).fract() - 0.5).abs() * 2.0;
                // Carry faint decurrent gill ridges down the upper stem of golden chanterelles.
                let ridge = if kind == Kind::Gold {
                    0.93 + 0.10 * smooth(0.2, 0.7, fine_rib) * smooth(0.45, 0.0, up)
                } else {
                    1.0
                };
                upper.lerp(lower, (up * 0.62 + 0.48 * fibres).min(1.0))
                    * (0.88 + 0.22 * grain)
                    * ridge
            };
            for c in color.to_array() {
                texels.push((c.clamp(0.0, 1.0) * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(SIZE, SIZE, texels)
}

/// One of `kind`, a metre high, with `round` sides.
fn mushroom(kind: Kind, round: u16) -> MeshData {
    shape(kind, round, 0..3)
}

/// Those `parts` of it: 0 is the stem, 1 the gills, and 2 the cap.
fn shape(kind: Kind, round: u16, parts: std::ops::Range<usize>) -> MeshData {
    let (deep, often) = kind.sags();
    // Where the gills begin. Were they to hang unevenly there, light would come in between them and the stem.
    let root = kind.line()[1][0].0;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (part, line) in kind.line().into_iter().enumerate() {
        if !parts.contains(&part) {
            continue;
        }
        let first = mesh.vertices.len() as u16;
        for (j, (r, y, v)) in line.iter().enumerate() {
            let a = line[j.saturating_sub(1)];
            let b = line[(j + 1).min(line.len() - 1)];
            let on = Vec2::new(b.0 - a.0, b.1 - a.1).normalize_or(Vec2::Y);
            for i in 0..=round {
                let t = f32::from(i) / f32::from(round);
                let (sin, cos) = (t * TAU).sin_cos();
                // The hem hangs a little unevenly.
                let sags = if part == 0 {
                    0.0
                } else {
                    deep * ((r - root) / (0.42 - root)).max(0.0).powi(2)
                        * ((t * TAU * often).sin() + 0.4 * (t * TAU * 2.0 + 1.0).sin())
                };
                let out = Vec3::new(cos, 0.0, sin);
                let normal = (out * on.y - Vec3::Y * on.x).normalize_or(Vec3::Y);
                let at = out * *r + Vec3::Y * (y + sags);
                (mesh.vertices).push(Vertex::new(at.to_array(), normal.to_array(), [t, *v]));
            }
        }
        let row = round + 1;
        for j in 0..line.len() as u16 - 1 {
            for i in 0..round {
                let p = first + j * row + i;
                (mesh.indices).extend([p, p + row, p + 1, p + 1, p + row, p + row + 1]);
            }
        }
    }
    mesh
}

/// All of them, each at its place and as large as that says, in the order of [`Kind::ALL`]. Those that are
/// `great` are rounder, and less of the evening comes through them: they have a light of their own.
pub fn grow(scene: &mut Scene, places: [Vec<Mat4>; 4], great: bool) {
    let (round, through) = if great {
        ([56, 32, 14], 0.30)
    } else {
        ([20, 14, 8], 0.62)
    };
    for (kind, places) in Kind::ALL.into_iter().zip(places) {
        if places.is_empty() {
            continue;
        }
        let [near, mid, far] = round.map(|round| Geometry::custom(mushroom(kind, round)));
        let picture = register(scene, &skin(kind));
        let stuff = StandardMaterial::new([1.0; 3], 0.0, 0.62)
            .with_albedo_map(picture)
            .with_double_sided(true)
            .with_translucency(through, kind.glows());
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(near, stuff, places)
                .with_screen_height_lod(0.50, mid)
                .with_screen_height_lod(0.14, far)
                .with_name("again-caps")
                .with_pickable(false),
        );
    }
}

/// The gills of the great ones once more, a hair under their own, with light in them: one mesh for each of
/// the first three kinds, at `places`. How much light there is each one's colour tells.
pub fn glow(scene: &mut Scene, places: [Vec<Mat4>; 3]) -> [NodeId; 3] {
    let mut kinds = Kind::ALL.into_iter();
    places.map(|places| {
        let kind = kinds.next().unwrap_or(Kind::Fly);
        let picture = register(scene, &skin(kind));
        let mut mesh = shape(kind, 56, 1..2);
        for v in &mut mesh.vertices {
            let at = Vec3::from(v.pos) + Vec3::from(v.normal) * 0.0015;
            v.pos = at.to_array();
        }
        let look = StandardMaterial::new([1.0; 3], 0.0, 0.7)
            .with_albedo_map(picture)
            .with_emissive_map(picture)
            .with_emissive(1.0)
            .with_double_sided(true);
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(Geometry::custom(mesh), look, places)
                .with_name("again-gills")
                .with_cast_shadow(false)
                .with_pickable(false),
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Their normals look out of them: the gills' down, and the caps' up, but for the hem.
    #[test]
    fn mushrooms_are_right_side_out() {
        for kind in Kind::ALL {
            for v in &mushroom(kind, 16).vertices {
                let p = Vec3::from(v.pos);
                if v.uv[1] < 0.35 {
                    assert!(v.normal[1] > 0.0, "{kind:?} {p}");
                }
                if (0.55..0.75).contains(&v.uv[1]) {
                    assert!(v.normal[1] < 0.0, "{kind:?} {p}");
                }
            }
        }
    }
}
