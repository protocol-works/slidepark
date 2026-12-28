//! The park as a model: its four buildings, the slides between them and the track of the tram. It is
//! built once, in the table's own frame, and hung in the scene at two sizes.

use relic::prelude::*;

use super::ground::{self, CINEMA, DEPOT, DOME, GLASS, on};
use super::roll::Block;
use super::small::{self, Small, Swatch};
use super::{booth, buildings};
use crate::interact::kit::Parts;

/// What the parts of the model are made of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Rough stone.
    Stone,
    /// Smooth cream render.
    Render,
    /// Brick.
    Brick,
    /// Slates, and the ribs of the dome.
    Slate,
    /// The plates of the dome.
    Copper,
    /// Painted ironwork.
    Iron,
    /// Timber.
    Timber,
    /// Glass.
    Glass,
    /// Deep shadow behind an opening.
    Dark,
    /// The slides, by where they set out: the observatory, the greenhouse, the cinema.
    Teal,
    /// See [`Self::Teal`].
    Coral,
    /// See [`Self::Teal`].
    Yellow,
    /// Plush.
    Plush,
    /// The screen, the clock face: what is white.
    White,
}

/// How many kinds there are.
const KINDS: usize = 14;
/// All of them, in order.
const ALL: [Kind; KINDS] = [
    Kind::Stone,
    Kind::Render,
    Kind::Brick,
    Kind::Slate,
    Kind::Copper,
    Kind::Iron,
    Kind::Timber,
    Kind::Glass,
    Kind::Dark,
    Kind::Teal,
    Kind::Coral,
    Kind::Yellow,
    Kind::Plush,
    Kind::White,
];

impl Kind {
    /// The swatch of what is only painted.
    pub fn swatch(self) -> Option<Swatch> {
        Some(match self {
            Self::Slate => Swatch::Slate,
            Self::Iron => Swatch::Iron,
            Self::Dark => Swatch::Dark,
            Self::Teal => Swatch::Teal,
            Self::Coral => Swatch::Coral,
            Self::Yellow => Swatch::Yellow,
            Self::Plush => Swatch::Plush,
            Self::White => Swatch::White,
            _ => return None,
        })
    }
}

/// Parts sorted by what they are made of.
pub struct Pile {
    parts: [Small; KINDS],
}

impl Pile {
    /// Nothing yet.
    pub fn new() -> Self {
        Self {
            parts: std::array::from_fn(|_| Small::new()),
        }
    }

    /// Where everything made of `kind` goes.
    pub fn of(&mut self, kind: Kind) -> &mut Small {
        &mut self.parts[kind as usize]
    }

    /// The meshes, by what they are made of; `None` is what is painted from the swatches.
    pub fn finish(self) -> Vec<(Option<Kind>, MeshData)> {
        self.finish_as(1.0, Kind::swatch)
    }

    /// The same with other swatches, `dense` times as fine: for what one sees from near by.
    pub fn finish_as(
        self,
        dense: f32,
        swatch: impl Fn(Kind) -> Option<Swatch>,
    ) -> Vec<(Option<Kind>, MeshData)> {
        let mut painted = Parts::new();
        let mut meshes = Vec::new();
        for (kind, parts) in ALL.into_iter().zip(self.parts) {
            let mesh = parts.mesh();
            if mesh.vertices.is_empty() {
                continue;
            }
            match swatch(kind) {
                Some(swatch) => {
                    painted.add(&small::paint_at(mesh, swatch, dense), Mat4::IDENTITY);
                }
                None => meshes.push((Some(kind), mesh)),
            }
        }
        meshes.push((None, painted.mesh()));
        meshes
    }
}

/// How wide the tubes of the slides are, from the middle.
const TUBE: f32 = 0.027;

/// The way of each slide.
pub fn slides() -> [(Kind, Vec<Vec3>); 3] {
    let up = |at: Vec2, y: f32| on(at) + Vec3::Y * y;
    [
        (
            Kind::Teal,
            vec![
                up(DOME + Vec2::new(0.14, 0.05), 0.07),
                up(Vec2::new(-0.93, -0.66), 0.08),
                up(Vec2::new(-0.80, -0.60), 0.10),
                up(Vec2::new(-0.68, -0.68), 0.09),
                up(GLASS + Vec2::new(-0.27, 0.03), 0.075),
            ],
        ),
        (
            Kind::Coral,
            vec![
                up(GLASS + Vec2::new(0.27, 0.05), 0.06),
                up(Vec2::new(0.16, -0.66), 0.07),
                up(Vec2::new(0.20, -0.48), 0.09),
                up(Vec2::new(0.06, -0.36), 0.10),
                up(Vec2::new(-0.06, -0.26), 0.11),
                up(CINEMA + Vec2::new(0.19, -0.17), 0.12),
            ],
        ),
        (
            Kind::Yellow,
            vec![
                up(CINEMA + Vec2::new(0.21, 0.08), 0.06),
                up(Vec2::new(0.06, 0.06), 0.07),
                up(Vec2::new(0.26, 0.02), 0.09),
                up(Vec2::new(0.46, -0.10), 0.10),
                up(Vec2::new(0.66, -0.12), 0.11),
                up(DEPOT + Vec2::new(-0.15, 0.10), 0.12),
            ],
        ),
    ]
}

fn curve(points: &[Vec3], steps: usize) -> Vec<Vec3> {
    let curve = CatmullRomCurve::new(points.to_vec());
    (0..=steps)
        .map(|i| curve.point(i as f32 / steps as f32))
        .collect()
}

fn tubes(pile: &mut Pile) {
    for (kind, way) in slides() {
        pile.of(kind).through(&curve(&way, 30), TUBE, 14);
        // Flanges, and a lattice tower under each bend.
        let fine = curve(&way, 14);
        for pair in fine.windows(2).step_by(2) {
            let axis = pair[1] - pair[0];
            pile.of(Kind::Iron).ring(pair[0], axis, TUBE, 0.0032);
        }
        for at in &way[1..way.len() - 1] {
            tower(pile.of(Kind::Iron), *at - Vec3::Y * TUBE);
        }
    }
}

/// Four legs with crossed braces under `top`.
fn tower(iron: &mut Small, top: Vec3) {
    let foot = ground::height(top.x, top.z) - 0.01;
    let (wide, narrow, bar) = (0.026, 0.013, 0.0022);
    let corner = |k: usize, r: f32, y: f32| {
        let (sx, sz) = [(1.0, 1.0), (-1.0, 1.0), (-1.0, -1.0), (1.0, -1.0)][k % 4];
        Vec3::new(top.x + sx * r, y, top.z + sz * r)
    };
    let mid = (foot + top.y) * 0.5;
    let half = (wide + narrow) * 0.5;
    for k in 0..4 {
        iron.rod(corner(k, wide, foot), corner(k, narrow, top.y), bar, 5);
        iron.rod(corner(k, half, mid), corner(k + 1, half, mid), bar * 0.7, 4);
        iron.rod(
            corner(k, wide, foot),
            corner(k + 1, half, mid),
            bar * 0.6,
            4,
        );
        iron.rod(
            corner(k, half, mid),
            corner(k + 1, narrow, top.y),
            bar * 0.6,
            4,
        );
    }
}

/// The track of the tram: from inside the depot round the front of the valley and up a trestle to
/// where the window of the loft is.
#[derive(Clone, Debug)]
pub struct Track {
    points: Vec<Vec3>,
    along: Vec<f32>,
}

/// How far along the track the tram stands against the tree, and where it stops at the window.
pub const STUCK: f32 = 0.755;
/// How far along it the tram stands in its depot.
pub const SHED: f32 = 0.34;

impl Track {
    /// Lays it.
    pub fn new() -> Self {
        let g = |x: f32, z: f32, y: f32| on(Vec2::new(x, z)) + Vec3::Y * (0.004 + y);
        let way = [
            g(1.06, -0.52, 0.0),
            g(1.06, -0.20, 0.0),
            g(1.06, 0.10, 0.0),
            g(1.055, 0.30, 0.0),
            g(1.00, 0.49, 0.004),
            Vec3::new(0.86, 0.815, 0.63),
            Vec3::new(0.70, 0.846, 0.705),
            Vec3::new(0.52, 0.876, 0.728),
            Vec3::new(0.36, 0.885, 0.728),
            Vec3::new(0.18, 0.885, 0.728),
        ];
        let points = curve(&way, 160);
        let mut along = vec![0.0];
        for pair in points.windows(2) {
            let so_far = along.last().copied().unwrap_or(0.0);
            along.push(so_far + pair[0].distance(pair[1]));
        }
        Self { points, along }
    }

    /// Its length.
    pub fn length(&self) -> f32 {
        self.along.last().copied().unwrap_or(0.0)
    }

    /// Where the tram stops for the window: broadside to it, with its open bay in the middle.
    pub fn stop(&self) -> f32 {
        self.length() - 0.17
    }

    /// The point `s` along it, and the way it goes there.
    pub fn at(&self, s: f32) -> (Vec3, Vec3) {
        let s = s.clamp(0.0, self.length());
        let i = (self.along.partition_point(|a| *a <= s)).clamp(1, self.points.len() - 1);
        let (a, b) = (self.along[i - 1], self.along[i]);
        let (p, q) = (self.points[i - 1], self.points[i]);
        let k = (s - a) / (b - a).max(1e-6);
        (p.lerp(q, k), (q - p).normalize_or(Vec3::NEG_X))
    }

    /// How a car `long` stands on it with its middle at `s`.
    pub fn car(&self, s: f32, long: f32) -> (Vec3, Quat) {
        let (front, _) = self.at(s + long * 0.32);
        let (rear, _) = self.at(s - long * 0.32);
        let way = (front - rear).normalize_or(Vec3::NEG_X);
        let side = way.cross(Vec3::Y).normalize_or(Vec3::Z);
        let up = side.cross(way);
        let turn = Quat::from_mat3(&relic::glam::Mat3::from_cols(side, up, -way));
        ((front + rear) * 0.5, turn)
    }

    /// Lays its sleepers and rails, on a trestle where it is off the ground.
    pub fn build(&self, pile: &mut Pile) {
        const GAUGE: f32 = 0.021;
        let steps = 58;
        for i in 0..=steps {
            let (p, way) = self.at(self.length() * i as f32 / steps as f32);
            let side = way.cross(Vec3::Y).normalize_or(Vec3::X);
            pile.of(Kind::Timber).block(
                Vec3::new(0.062, 0.0045, 0.0085),
                0.001,
                p - Vec3::Y * 0.0025,
                Quat::from_rotation_arc(Vec3::X, side),
            );
            // The trestle: a bent of three posts under every fourth sleeper.
            let clear = p.y - ground::height(p.x, p.z);
            if clear > 0.018 && i % 3 == 0 {
                let foot = |k: f32, r: f32| {
                    let q = p + side * (k * r);
                    q.with_y(ground::height(q.x, q.z) - 0.004)
                };
                let timber = pile.of(Kind::Timber);
                for k in [-1.0, 1.0] {
                    let head = p + side * (k * 0.02) - Vec3::Y * 0.005;
                    timber.rod(foot(k, 0.034), head, 0.0034, 6);
                    timber.rod(foot(k, 0.034), p - side * (k * 0.02), 0.0018, 5);
                }
                let beam = p - Vec3::Y * 0.008;
                timber.rod(beam - side * 0.031, beam + side * 0.031, 0.0036, 6);
            }
        }
        for k in [-1.0, 1.0] {
            let rail: Vec<Vec3> = (0..=40)
                .map(|i| {
                    let (p, way) = self.at(self.length() * i as f32 / 40.0);
                    p + way.cross(Vec3::Y).normalize_or(Vec3::X) * (k * GAUGE) + Vec3::Y * 0.002
                })
                .collect();
            pile.of(Kind::Iron).bent(&rail, 0.0016, 5);
        }
        // The buffer at the end of it.
        let (end, way) = self.at(self.length());
        let across = way.cross(Vec3::Y).normalize_or(Vec3::Z);
        pile.of(Kind::Timber).block(
            Vec3::new(0.06, 0.016, 0.01),
            0.002,
            end + Vec3::Y * 0.018,
            Quat::from_rotation_arc(Vec3::X, across),
        );
    }
}

/// The fence along the left end of the valley, that a ball leans on.
pub const FENCE: [Vec2; 5] = [
    Vec2::new(-1.62, 0.02),
    Vec2::new(-1.60, 0.22),
    Vec2::new(-1.56, 0.42),
    Vec2::new(-1.48, 0.58),
    Vec2::new(-1.30, 0.68),
];

fn fence(pile: &mut Pile) {
    for pair in FENCE.windows(2) {
        for i in 0..5 {
            let at = on(pair[0].lerp(pair[1], i as f32 / 5.0));
            pile.of(Kind::Timber).block(
                Vec3::new(0.007, 0.055, 0.007),
                0.001,
                at + Vec3::Y * 0.024,
                Quat::from_rotation_y(i as f32),
            );
        }
        for y in [0.024, 0.043] {
            let (a, b) = (on(pair[0]), on(pair[1]));
            (pile.of(Kind::Timber)).rod(a + Vec3::Y * y, b + Vec3::Y * y, 0.0022, 5);
        }
    }
}

/// Everything that stands on the table for good.
/// `large` is the set outside, with what holds it up.
pub fn build(track: &Track, large: bool) -> Vec<(Option<Kind>, MeshData)> {
    let mut pile = Pile::new();
    buildings::observatory(&mut pile);
    buildings::greenhouse(&mut pile);
    buildings::cinema(&mut pile);
    buildings::depot(&mut pile);
    tubes(&mut pile);
    track.build(&mut pile);
    fence(&mut pile);
    super::crew::build(&mut pile);
    if large {
        super::tram::braces(&mut pile);
    }
    pile.finish()
}

/// What of it a ball runs up against.
pub fn blocks(track: &Track) -> Vec<Block> {
    let upright = |at: Vec2, half: Vec2, high: f32| {
        let foot = on(at);
        Block::Box {
            at: foot + Vec3::Y * (high * 0.5 - 0.03),
            half: Vec3::new(half.x, high * 0.5 + 0.03, half.y),
        }
    };
    let mut blocks = vec![
        Block::Bar {
            a: on(DOME) + Vec3::Y * 0.0,
            b: on(DOME) + Vec3::Y * 0.13,
            radius: 0.15,
        },
        upright(GLASS, Vec2::new(0.275, 0.09), 0.16),
        upright(DEPOT, Vec2::new(0.155, 0.35), 0.17),
        Block::Bar {
            a: on(GLASS) + Vec3::new(-0.2, 0.10, 0.0),
            b: on(GLASS) + Vec3::new(0.2, 0.10, 0.0),
            radius: 0.12,
        },
    ];
    // The cinema has no roof: four walls, and room for a ball between them.
    let (hx, hz, wall) = (0.205, 0.255, 0.012);
    for k in [-1.0, 1.0] {
        blocks.push(upright(
            CINEMA + Vec2::new(k * hx, 0.0),
            Vec2::new(wall, hz),
            0.155,
        ));
        blocks.push(upright(
            CINEMA + Vec2::new(0.0, k * hz),
            Vec2::new(hx, wall),
            0.17,
        ));
    }
    let sign = booth::BOX;
    blocks.push(Block::Box {
        at: on(CINEMA) + Vec3::new(sign.x, 0.16, sign.z),
        half: Vec3::new(booth::BOX_HALF.x, 0.16, booth::BOX_HALF.z),
    });
    blocks.push(super::crew::block());
    blocks.extend(ground::lips().map(|(a, b, radius)| Block::Bar { a, b, radius }));
    for (_, way) in slides() {
        for pair in curve(&way, 6).windows(2) {
            blocks.push(Block::Bar {
                a: pair[0],
                b: pair[1],
                radius: TUBE,
            });
        }
    }
    for pair in FENCE.windows(2) {
        blocks.push(Block::Bar {
            a: on(pair[0]) + Vec3::Y * 0.03,
            b: on(pair[1]) + Vec3::Y * 0.03,
            radius: 0.008,
        });
    }
    // The trestle.
    for i in 0..8 {
        let (p, _) = track.at(track.stop() + 0.17 - i as f32 * 0.08);
        blocks.push(Block::Bar {
            a: p,
            b: p.with_y(ground::height(p.x, p.z)),
            radius: 0.03,
        });
    }
    blocks
}
