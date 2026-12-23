//! Visions as architecture: wrought iron, glass petals that are lit from within, and neon in the
//! leading. The shapes are those of [`crate::neon`], but there is something to them: a rose window, a
//! dome, a tunnel, a funnel, a sun.
//!
//! All of them are one thing, a [`Bloom`]: a line drawn from the middle outwards and swept round an
//! axis, tiled with pointed petals like the scales of a cone. The petals grow with the circle they
//! stand on, so that every ring is the last one again, only larger. However many there are, the iron
//! is one draw, the glass another, and the neon a third.

use std::f32::consts::{PI, TAU};

use relic::core::torus_mesh;
use relic::prelude::*;

use crate::neon::{Neon, Shape, Turns, hue};
use crate::zone::{BuildCtx, BuildResult};

/// How far the rows of petals are apart, in lengths of a petal, when their edges just meet.
const ROWS: f32 = 0.71;
/// Straight pieces in the edge of a petal, from tip to tip: for one that fills a fifth of the picture's
/// height or more, for one that fills a fifteenth, for one that fills a fiftieth, and for all that are smaller.
const EDGES: [u32; 4] = [14, 8, 4, 3];
/// The shares of the picture's height below which the others do, one after the other.
const SMALL: [f32; 3] = [0.19, 0.065, 0.02];
/// Width and depth of the iron round a petal, in widths of the petal.
const IRON: (f32, f32) = (0.05, 0.1);
/// How far the glass bulges out of its frame, in widths of the petal.
const BULGE: f32 = 0.17;

/// What they are made of.
#[derive(Clone, Copy, Debug)]
pub struct Stuff {
    /// The frames.
    pub iron: StandardMaterial,
    /// The petals. It is dark until its emissive is set.
    pub glass: StandardMaterial,
}

impl Stuff {
    /// Black iron and glass with a light in its heart.
    pub fn new(ctx: &mut BuildCtx<'_>, scene: &mut Scene) -> BuildResult<Self> {
        let iron = (ctx.assets.material(scene, "depot", "iron", 1.0)?)
            .with_color_hex(0x8d_86_80)
            .with_metallic(0.75)
            .with_rim(0.0);
        let glass = StandardMaterial::new([1.0; 3], 0.0, 0.2)
            .with_clearcoat(1.0, 0.05)
            .with_emissive_map(crate::assets::register(scene, &old_glass()))
            .with_rim(0.35)
            .with_double_sided(true);
        Ok(Self { iron, glass })
    }

    /// The same with another metal for the frames.
    #[must_use]
    pub fn with_frames(mut self, metal: StandardMaterial) -> Self {
        self.iron = metal;
        self
    }
}

/// `post` for a room full of light like this: without the ghosts of its lamps in the lens, which look
/// like stains.
#[must_use]
pub fn without_ghosts(mut post: PostProcessConfig) -> PostProcessConfig {
    post.lens_flare.intensity = 0.0;
    post
}

/// Old glass with a lamp a hand's width behind it: streaks and bubbles, darker where it is thick, and nearly out
/// along the lead.
fn old_glass() -> Texture2D {
    let (wide, high) = (128_u32, 256_u32);
    let wave = |x: f32, y: f32| {
        (x * 7.1 + 1.9 * (y * 2.3).sin()).sin() * 0.5
            + (x * 15.7 + 2.7 * (y * 3.1 + 1.0).sin()).sin() * 0.3
            + (x * 31.0 - y * 4.0 + 1.6 * (y * 6.3).sin()).sin() * 0.2
    };
    let mut texels = Vec::with_capacity((wide * high * 4) as usize);
    for y in 0..high {
        for x in 0..wide {
            let u = (x as f32 + 0.5) / wide as f32 * 2.0 - 1.0;
            let v = (y as f32 + 0.5) / high as f32 * 2.0 - 1.0;
            let half = half_width(v).max(0.02);
            let across = (u / half).clamp(-1.0, 1.0);
            let edge = ((1.0 - across.abs()) * half * 7.0).clamp(0.0, 1.0);
            let lamp = 0.42 + 0.58 * (-(u * u * 1.5 + (v + 0.15).powi(2) * 1.1)).exp();
            let streak = 0.78 + 0.30 * wave(u * 1.4, v * 1.6);
            let speck = (x * 193 + y * 389 + (x * y) % 71) % 211;
            let bubble = if speck == 0 { 1.35 } else { 1.0 };
            let light = edge.powf(0.7) * lamp * streak * bubble + 0.012;
            let texel = (light.clamp(0.0, 1.0).powf(1.0 / 2.2) * 255.0) as u8;
            texels.extend([texel, texel, texel, 255]);
        }
    }
    Texture2D::from_rgba8(wide, high, texels)
}

/// From `0.0` to `1.0`, and always the same for `n`.
pub fn chance(n: u32) -> f32 {
    let mut n = n.wrapping_mul(0x9e37_79b9);
    n = (n ^ (n >> 15)).wrapping_mul(0x2c1b_3c6d);
    n = (n ^ (n >> 12)).wrapping_mul(0x297a_2d39);
    (n ^ (n >> 15)) as f32 / u32::MAX as f32
}

/// The colour of pane number `n` of old glass that is to be `around` on the wheel: no two of them came out of the
/// same pot, and some let much less light through than others.
pub fn pane_colour(around: f32, n: u32) -> [f32; 3] {
    let [r, g, b, _] = hue(around + chance(n ^ 0x55aa) * 0.09 - 0.045);
    let clear = 0.32 + 0.68 * chance(n);
    [r, g, b].map(|c| c * clear)
}

/// Half the width of a petal at `v` along it, `-1.0` at one tip and `1.0` at the other, in halves of
/// its greatest width.
fn half_width(v: f32) -> f32 {
    1.0 - v * v
}

/// The edge of a petal one metre wide and one long, from the lower tip up one side.
fn edge(side: f32, pieces: u32) -> impl Iterator<Item = Vec2> {
    (0..=pieces).map(move |i| {
        let v = i as f32 / pieces as f32 * 2.0 - 1.0;
        Vec2::new(side * 0.5 * half_width(v), v * 0.5)
    })
}

/// The pane of a petal, bulging towards Z.
fn pane(pieces: u32) -> MeshData {
    let (across, along) = ((pieces as u16 / 2).max(2), pieces as u16);
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=along {
        let v = f32::from(j) / f32::from(along) * 2.0 - 1.0;
        let half = half_width(v);
        for i in 0..=across {
            let u = f32::from(i) / f32::from(across) * 2.0 - 1.0;
            let at = Vec3::new(u * half * 0.5, v * 0.5, BULGE * (1.0 - u * u) * half);
            // Across it the bulge falls off by `u`, along it by `v`.
            let normal = Vec3::new(u * BULGE * 4.0, v * (1.0 - u * u) * BULGE * 4.0, 1.0);
            let uv = [(u * half + 1.0) * 0.5, (v + 1.0) * 0.5];
            (mesh.vertices).push(Vertex::new(
                at.to_array(),
                normal.normalize().to_array(),
                uv,
            ));
        }
    }
    let row = across + 1;
    for j in 0..along {
        for i in 0..across {
            let a = j * row + i;
            (mesh.indices).extend([a, a + 1, a + row + 1, a, a + row + 1, a + row]);
        }
    }
    mesh
}

/// The iron round a petal: a flat bar on edge, all the way round.
fn frame(pieces: u32) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let (wide, deep) = IRON;
    let round: Vec<Vec2> = (edge(1.0, pieces).take(pieces as usize))
        .chain(
            edge(-1.0, pieces)
                .skip(1)
                .collect::<Vec<_>>()
                .into_iter()
                .rev(),
        )
        .collect();
    let count = round.len();
    let out = |i: usize| {
        let along = round[(i + 1) % count] - round[(i + count - 1) % count];
        // Tips point straight out, along the petal.
        Vec2::new(along.y, -along.x).normalize_or(Vec2::Y)
    };
    let faces = [
        (Vec2::new(0.0, 0.5), Vec2::new(-1.0, 0.5), Vec2::Y),
        (Vec2::new(-1.0, 0.5), Vec2::new(-1.0, -0.5), Vec2::NEG_X),
        (Vec2::new(-1.0, -0.5), Vec2::new(0.0, -0.5), Vec2::NEG_Y),
        (Vec2::new(0.0, -0.5), Vec2::new(0.0, 0.5), Vec2::X),
    ];
    for (a, b, normal) in faces {
        let first = mesh.vertices.len() as u16;
        let mut run = 0.0;
        for i in 0..=count {
            let (here, way) = (round[i % count], out(i % count));
            if i > 0 {
                run += here.distance(round[i - 1]);
            }
            for (k, corner) in [a, b].into_iter().enumerate() {
                let at = (here + way * corner.x * wide).extend(corner.y * deep);
                let facing = (way * normal.x).extend(normal.y);
                (mesh.vertices).push(Vertex::new(
                    at.to_array(),
                    facing.to_array(),
                    [run, k as f32 * 0.1],
                ));
            }
        }
        for i in 0..count as u16 {
            let p = first + i * 2;
            (mesh.indices).extend([p, p + 2, p + 1, p + 1, p + 2, p + 3]);
        }
    }
    mesh
}

/// The iron and the glass of petals at `places`, for a room that moves them itself.
pub fn petals(stuff: &Stuff, places: &[Mat4]) -> (InstancedMesh, InstancedMesh) {
    let iron = tiers(frame, stuff.iron, places.iter().copied())
        .with_name("vision-iron")
        .with_pickable(false);
    let glass = tiers(pane, stuff.glass, places.iter().copied())
        .with_name("vision-glass")
        .with_pickable(false)
        .with_cast_shadow(false);
    (iron, glass)
}

/// The frame or the pane of one petal, with `pieces` in its edge from tip to tip: for something made of many
/// that is drawn as one.
pub fn petal(iron: bool, pieces: u32) -> MeshData {
    if iron { frame(pieces) } else { pane(pieces) }
}

/// Instances of what `mesh` makes, coarser the smaller they are in the picture.
fn tiers(
    mesh: fn(u32) -> MeshData,
    stuff: StandardMaterial,
    places: impl Iterator<Item = Mat4>,
) -> InstancedMesh {
    let [fine, rest @ ..] = EDGES;
    let fine = Geometry::custom(mesh(fine));
    // The engine goes by the ball round a petal, which is wider than the petal is long: frame and pane have one
    // of their own each, and change at the same moment.
    let ball = (fine.local_aabb()).map_or(1.0, |a| (a.max - a.min).length());
    let all = InstancedMesh::from_matrices(fine, stuff, places);
    (SMALL.into_iter().zip(rest)).fold(all, |all, (share, pieces)| {
        all.with_screen_height_lod(share * ball, Geometry::custom(mesh(pieces)))
    })
}

/// One petal: where it stands, and its colour round the wheel.
#[derive(Clone, Copy, Debug)]
struct Petal {
    at: Mat4,
    hue: f32,
}

/// Petals all over something round.
#[derive(Clone, Debug, Default)]
pub struct Bloom {
    petals: Vec<Petal>,
    /// The hoops that hold it at either end: how large, and where along the axis.
    hoops: Vec<(f32, f32)>,
}

impl Bloom {
    /// Petals all over what `line` leaves when it goes round the axis Z: each of its points is how far
    /// from the axis and how far along it. There are `folds` of them in a ring, `slim` times as long as
    /// they are wide. Every ring stands half a petal further round than the last, and `lean` petals on
    /// top of that, which winds the rings to spirals. `hues` are the colours of the first ring and the last.
    ///
    /// The petals face Z where the line runs outwards, and the axis where it runs along Z.
    pub fn over(line: &[Vec2], folds: u32, slim: f32, lean: f32, hues: (f32, f32)) -> Self {
        let mut bloom = Self::default();
        let total: f32 = line.windows(2).map(|p| p[0].distance(p[1])).sum();
        // Where `far` along the line is, and which way it runs there.
        let on = |far: f32| {
            let mut left = far.clamp(0.0, total);
            for pair in line.windows(2) {
                let long = pair[0].distance(pair[1]);
                if left <= long {
                    let way = (pair[1] - pair[0]).normalize_or(Vec2::X);
                    return (pair[0] + way * left, way);
                }
                left -= long;
            }
            (line.last().copied().unwrap_or_default(), Vec2::X)
        };
        let mut start = 0.0;
        let mut ring = 0.0;
        while start < total && bloom.petals.len() < 6000 {
            // As wide as there is room for in the middle of it, which is found in two steps.
            let mut wide = 0.0;
            for _ in 0..2 {
                wide = on(start + wide * slim * 0.5).0.x * TAU / folds as f32;
            }
            let long = (wide * slim).max(0.02);
            if start + long * 0.8 > total {
                break;
            }
            let (at, way) = on(start + long * 0.5);
            let k = start / total;
            for fold in 0..folds {
                let turn = (fold as f32 + ring * (0.5 + lean)) / folds as f32 * TAU;
                let (sin, cos) = turn.sin_cos();
                let out = Vec3::new(cos, sin, 0.0);
                let across = Vec3::new(sin, -cos, 0.0);
                let up = out * way.x + Vec3::Z * way.y;
                let place = out * at.x + Vec3::Z * at.y;
                bloom.petals.push(Petal {
                    at: Mat4::from_cols(
                        (across * wide).extend(0.0),
                        (up * long).extend(0.0),
                        (across.cross(up) * wide).extend(0.0),
                        place.extend(1.0),
                    ),
                    hue: hues.0
                        + (hues.1 - hues.0) * k
                        + 0.05 * (fold as f32 / folds as f32 * TAU * 2.0).sin(),
                });
            }
            start += long * ROWS;
            ring += 1.0;
        }
        for end in [line.first(), line.last()].into_iter().flatten() {
            bloom.hoops.push((end.x, end.y));
        }
        bloom
    }

    /// The same with gaps: of every `of` rings only the first `keep`, and between them whatever is behind it.
    #[must_use]
    pub fn laced(mut self, folds: u32, (keep, of): (u32, u32)) -> Self {
        let mut nth = 0;
        self.petals.retain(|_| {
            nth += 1;
            (nth - 1) / folds.max(1) % of.max(1) < keep
        });
        self
    }

    /// A rose window in the plane of X and Y, that faces Z.
    pub fn rose(radius: f32, folds: u32, hues: (f32, f32)) -> Self {
        let line = [Vec2::new(radius * 0.07, 0.0), Vec2::new(radius, 0.0)];
        Self::over(&line, folds, 1.9, 0.0, hues)
    }

    /// A dome to stand under, its rim in the plane of X and Y and its crown up along Z.
    pub fn dome(radius: f32, folds: u32, hues: (f32, f32)) -> Self {
        let line: Vec<Vec2> = (0..=24)
            .map(|i| Vec2::from_angle(i as f32 / 24.0 * 0.96 * PI * 0.5) * radius)
            .collect();
        Self::over(&line, folds, 1.7, 0.0, hues)
    }

    /// A tunnel along Z to go through, wound by `lean`.
    pub fn tunnel(radius: f32, length: f32, folds: u32, lean: f32, hues: (f32, f32)) -> Self {
        let line = [
            Vec2::new(radius, -length * 0.5),
            Vec2::new(radius, length * 0.5),
        ];
        Self::over(&line, folds, 1.7, lean, hues)
    }

    /// A funnel that opens towards Z: its mouth is `radius` wide, and it closes `depth` metres behind.
    pub fn funnel(radius: f32, depth: f32, folds: u32, lean: f32, hues: (f32, f32)) -> Self {
        let line: Vec<Vec2> = (0..=30)
            .map(|i| {
                let k = i as f32 / 30.0;
                Vec2::new(radius * (0.05 + 0.95 * k * k), -depth * (1.0 - k).powf(1.4))
            })
            .collect();
        Self::over(&line, folds, 1.8, lean, hues)
    }

    /// Every petal: where it stands, as wide and as long as it is, and its colour round the wheel.
    pub fn places(&self) -> impl Iterator<Item = (Mat4, f32)> + '_ {
        self.petals.iter().map(|petal| (petal.at, petal.hue))
    }

    /// Petals in it.
    pub fn petals(&self) -> usize {
        self.petals.len()
    }

    /// The neon in the leading of every `every`-th petal.
    fn leading(&self, every: usize) -> Shape {
        let mut shape = Shape::default();
        for petal in self.petals.iter().step_by(every.max(1)) {
            let on = |p: Vec2| {
                petal
                    .at
                    .transform_point3((p * 0.93).extend(IRON.1 * 0.5 + 0.03))
            };
            for side in [-1.0, 1.0] {
                // As fine as the petal is large.
                let pieces = if petal.at.y_axis.length() > 0.5 {
                    12
                } else {
                    6
                };
                let points: Vec<Vec3> = edge(side, pieces).map(on).collect();
                shape.tube(&points, petal.hue, petal.hue + 0.06);
            }
        }
        shape
    }

    /// Builds it at `place` in iron and glass, with neon `thick` metres through round every `every`-th
    /// petal, and hangs it in `neon`, which turns and lights it. `glow` is how bright its glass is.
    /// Returns the shape and what it is that [`Neon::shine`] goes by.
    #[allow(clippy::too_many_arguments)]
    pub fn raise(
        &self,
        scene: &mut Scene,
        neon: &mut Neon,
        stuff: &Stuff,
        (thick, every, glow): (f32, usize, f32),
        place: Transform,
        turns: Turns,
    ) -> (NodeId, Shape) {
        let leading = self.leading(every);
        let node = neon.hang(scene, &leading, thick, place, turns);
        let places = || self.petals.iter().map(|petal| petal.at);
        let iron = scene.add_instanced_mesh(
            // Lit from within: no sun throws its shadow, which would be drawn anew in every frame as it turns.
            tiers(frame, stuff.iron, places())
                .with_name("vision-iron")
                .with_pickable(false)
                .with_cast_shadow(false),
        );
        neon.dress(scene, iron, 0.0);
        let mut glass = tiers(pane, stuff.glass, places())
            .with_name("vision-glass")
            .with_pickable(false)
            .with_cast_shadow(false);
        for (i, petal) in self.petals.iter().enumerate() {
            glass.set_color_at(i, pane_colour(petal.hue, i as u32));
        }
        let glass = scene.add_instanced_mesh(glass);
        neon.dress(scene, glass, glow);
        for &(radius, along) in self.hoops.iter().filter(|(radius, _)| *radius > 0.2) {
            let hoop = Geometry::custom(torus_mesh(radius, 0.02 + radius * 0.012, 8, 96));
            let hoop = scene.add(
                Mesh::new(hoop, stuff.iron)
                    .with_name("vision-hoop")
                    .with_cast_shadow(false)
                    .with_position(Vec3::Z * along),
            );
            neon.dress(scene, hoop, 0.0);
        }
        (node, leading)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rings of the same number of petals, each on a wider circle than the last.
    #[test]
    fn every_ring_is_the_last_one_again_only_larger() {
        let rose = Bloom::rose(6.0, 24, (0.0, 0.5));
        assert_eq!(rose.petals() % 24, 0);
        assert!(rose.petals() / 24 >= 6, "{} petals", rose.petals());
        let wide: Vec<f32> = (rose.petals.iter().step_by(24))
            .map(|petal| petal.at.x_axis.length())
            .collect();
        for pair in wide.windows(2) {
            let grows = pair[1] / pair[0];
            assert!((1.2..1.6).contains(&grows), "{grows}");
        }
        for petal in &rose.petals {
            let far = petal.at.w_axis.truncate().length();
            assert!(far < 6.0 && petal.at.determinant() > 0.0);
        }
    }

    /// Towards whoever stands before the rose, in the tunnel or under the dome.
    #[test]
    fn the_petals_face_those_who_look_at_them() {
        let facing = |bloom: &Bloom, eye: Vec3| {
            bloom.petals.iter().all(|petal| {
                let to = eye - petal.at.w_axis.truncate();
                petal.at.z_axis.truncate().dot(to) > 0.0
            })
        };
        let hues = (0.0, 1.0);
        assert!(facing(&Bloom::rose(5.0, 20, hues), Vec3::Z * 3.0));
        assert!(facing(&Bloom::tunnel(3.0, 20.0, 16, 0.1, hues), Vec3::ZERO));
        assert!(facing(&Bloom::dome(8.0, 24, hues), Vec3::ZERO));
        assert!(facing(&Bloom::funnel(6.0, 12.0, 24, 0.2, hues), Vec3::Z));
    }

    #[test]
    fn the_glass_fits_its_frame() {
        for mesh in EDGES.into_iter().flat_map(|n| [pane(n), frame(n)]) {
            for vertex in &mesh.vertices {
                let normal = Vec3::from(vertex.normal).length();
                assert!((normal - 1.0).abs() < 1e-3);
                assert!(vertex.pos[0].abs() <= 0.501 && vertex.pos[1].abs() <= 0.501);
            }
            let faces = mesh.indices.chunks(3).filter(|t| {
                let p = |i: usize| Vec3::from(mesh.vertices[t[i] as usize].pos);
                let n = Vec3::from(mesh.vertices[t[0] as usize].normal);
                let face = (p(1) - p(0)).cross(p(2) - p(0));
                face.length() > 1e-7 && face.dot(n) < 0.0
            });
            assert_eq!(faces.count(), 0, "faces the wrong way");
        }
    }
}
