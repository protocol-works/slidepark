//! What stands still in the bathhouse: white tiles with a band of teal and gold along every edge, round arches to
//! the same room once more, six round skylights, cabins, benches, pipes and the pool of the blue one.
//!
//! Everything is in the room's own coordinates. Texture coordinates are in metres.

use std::f32::consts::{PI, TAU};

use relic::core::shape_mesh;
use relic::prelude::*;

use super::mats::Of;
use crate::interact::kit::Parts;
use crate::zones::yous::plan::{
    self, ARCH, BOWL, BRIDGE, Block, CAGE, DEEP, DOOR, GAP, HALF, IRIS, ISLAND, JET, LIGHTS,
    LINTEL, LIP, MOAT, NICHES, SHAFT, SILL, Side, WHEEL,
};
use furniture::{basins, bench, cabin, cage, frieze, jets, pipes, rails, winch_stand};

mod furniture;
pub mod way_out;

/// The band along every edge of a wall, and the thin line inside it.
const BAND: f32 = 0.40;
const LINE: f32 = 0.06;
/// Straight pieces round a large arch and round a small one.
const LARGE: u32 = 72;
const SMALL: u32 = 32;

/// Shapes, by what they are of.
#[derive(Default)]
pub struct Shapes {
    parts: Vec<(Of, Parts)>,
}

/// One face of the room: its middle, to the right, up, and half its size.
#[derive(Clone, Copy)]
struct Face {
    at: Vec3,
    right: Vec3,
    up: Vec3,
    half: Vec2,
}

impl Face {
    /// The wall whose inside looks along `to`.
    fn towards(to: Vec3) -> Self {
        let at = -to * HALF;
        let (right, up) = if to.y != 0.0 {
            (Vec3::X * to.y, Vec3::NEG_Z)
        } else if to.x != 0.0 {
            (Vec3::NEG_Z * to.x, Vec3::Y)
        } else {
            (Vec3::X * to.z, Vec3::Y)
        };
        let half = Vec2::new((right * HALF).length(), (up * HALF).length());
        Self {
            at,
            right,
            up,
            half,
        }
    }

    fn flat(&self, at: Vec3) -> Vec2 {
        Vec2::new(at.dot(self.right), at.dot(self.up))
    }
}

fn rect(half: Vec2) -> Path2D {
    Path2D::rect(Vec2::ZERO, half * 2.0)
}

impl Shapes {
    pub fn of(&mut self, of: Of) -> &mut Parts {
        let at = match self.parts.iter().position(|(it, _)| *it == of) {
            Some(at) => at,
            None => {
                self.parts.push((of, Parts::new()));
                self.parts.len() - 1
            }
        };
        &mut self.parts[at].1
    }

    /// All of them as meshes.
    pub fn meshes(self) -> impl Iterator<Item = (Of, MeshData)> {
        self.parts.into_iter().map(|(of, parts)| (of, parts.mesh()))
    }

    /// A flat piece of `face`, `out` metres before it.
    fn piece(&mut self, of: Of, face: &Face, shape: &Shape2D, round: u32, out: f32) {
        let mut mesh = shape_mesh(shape, round);
        let normal = face.right.cross(face.up);
        for vertex in &mut mesh.vertices {
            let [x, y, _] = vertex.pos;
            vertex.pos = (face.at + face.right * x + face.up * y + normal * out).to_array();
            vertex.normal = normal.to_array();
            vertex.uv = [x + face.half.x, face.half.y - y];
        }
        self.of(of).add(&mesh, Mat4::IDENTITY);
    }

    /// The band and the line along the edges of a face, and its field with `holes`. `of` is what the band is of: in the
    /// colour of whoever has it for a floor.
    fn wall(&mut self, face: &Face, of: Of, holes: &[Path2D]) {
        let half = face.half;
        let (band, line) = (half - BAND, half - BAND - LINE);
        self.piece(
            of,
            face,
            &Shape2D::new(rect(half)).with_hole(rect(band)),
            4,
            0.0,
        );
        self.piece(
            Of::Gold,
            face,
            &Shape2D::new(rect(band)).with_hole(rect(line)),
            4,
            0.0,
        );
        let mut field = Shape2D::new(rect(line));
        for hole in holes {
            field.add_hole(hole.clone());
        }
        self.piece(Of::Tile, face, &field, LARGE, 0.0);
    }

    /// The inside of a round hole at `at` through a wall, `deep` metres along `way`, seen from its middle.
    fn bore(&mut self, of: Of, at: Vec3, way: Vec3, radius: f32, deep: (f32, f32), round: u32) {
        let side = way.any_orthonormal_vector();
        let up = way.cross(side);
        self.of(of).sheet(round, 1, |u, v| {
            let a = -u * TAU;
            let out = side * a.cos() + up * a.sin();
            let along = deep.0 + (deep.1 - deep.0) * v;
            (at + out * radius + way * along, [u * TAU * radius, along])
        });
    }

    /// A ring of a round section.
    fn ring(&mut self, of: Of, at: Vec3, axis: Vec3, radius: f32, tube: f32) {
        let turn = Quat::from_rotation_arc(Vec3::Z, axis);
        // As round as it has to be for its size.
        let (sides, round) = if radius > 2.0 { (10, 120) } else { (8, 48) };
        let mut mesh = torus_mesh(radius, tube, sides, round);
        for v in &mut mesh.vertices {
            v.uv = [v.uv[0] * TAU * radius, v.uv[1] * TAU * tube];
        }
        self.of(of)
            .add(&mesh, Mat4::from_rotation_translation(turn, at));
    }

    /// A box with coordinates in metres.
    fn block(&mut self, of: Of, block: &Block) {
        let mesh = crate::assets::uv::box_m(block.size());
        self.of(of)
            .add(&mesh, Mat4::from_translation(block.centre()));
    }

    /// A board with soft edges, between two corners on the floor of `side`.
    fn board(&mut self, of: Of, side: Side, a: [f32; 3], b: [f32; 3]) {
        let block = Block::of(side, a, b);
        let size = block.size();
        let edge = (size.min_element() * 0.3).min(0.012);
        let mesh = crate::assets::uv::rounded_box_m(size, edge, 1);
        self.of(of)
            .add(&mesh, Mat4::from_translation(block.centre()));
    }
}

/// Everything that stands still.
pub fn build() -> Shapes {
    let mut s = Shapes::default();
    walls(&mut s);
    pool(&mut s);
    for side in Side::ALL {
        cabin(&mut s, side);
        bench(&mut s, side);
        frieze(&mut s, side);
    }
    jets(&mut s);
    cage(&mut s);
    winch_stand(&mut s);
    pipes(&mut s);
    rails(&mut s);
    basins(&mut s);
    s
}

fn walls(s: &mut Shapes) {
    let circle = |face: &Face, at: Vec3, radius: f32| Path2D::circle(face.flat(at), radius);
    s.wall(&Face::towards(Vec3::Y), Of::Skirting(Side::Pink), &[]);
    s.wall(&Face::towards(Vec3::X), Of::Skirting(Side::Green), &[]);
    // The two ends, each with the great arch in its middle.
    for way in [Vec3::Z, Vec3::NEG_Z] {
        let face = Face::towards(way);
        let mut holes = vec![circle(&face, Vec3::ZERO, ARCH)];
        if way.z < 0.0 {
            holes.push(circle(&face, lip(), LIP_WIDE));
        }
        s.wall(&face, Of::Mosaic, &holes);
        // Half of the wall between this room and the next.
        s.bore(Of::Mosaic, face.at, -way, ARCH, (0.0, GAP * 0.5), LARGE);
        s.ring(Of::Brass, face.at, way, ARCH, 0.07);
    }
    let at = lip();
    s.ring(Of::Brass, at, Vec3::Z, LIP_WIDE, 0.05);
    s.bore(Of::Mosaic, at, Vec3::Z, LIP_WIDE, (0.0, 0.95), SMALL);
    // The wall with the sky behind it.
    let face = Face::towards(Vec3::NEG_X);
    let mut holes: Vec<Path2D> = (NICHES.iter())
        .map(|at| circle(&face, *at, plan::NICHE))
        .collect();
    holes.extend(LIGHTS.iter().map(|at| circle(&face, *at, plan::LIGHT)));
    s.wall(&face, Of::Mosaic, &holes);
    for at in NICHES {
        s.bore(
            Of::Mosaic,
            at,
            Vec3::X,
            plan::NICHE,
            (0.0, GAP * 0.5),
            LARGE,
        );
        s.ring(Of::Brass, at, Vec3::X, plan::NICHE, 0.06);
    }
    for at in LIGHTS {
        let r = plan::LIGHT;
        s.bore(Of::Gold, at, Vec3::X, r, (0.0, 0.55), SMALL);
        s.ring(Of::Brass, at, Vec3::X, r, 0.055);
        // The sky.
        let face = Face {
            at: at + Vec3::X * 0.5,
            half: Vec2::splat(r),
            ..face
        };
        s.piece(
            Of::Sky,
            &face,
            &Shape2D::new(Path2D::circle(Vec2::ZERO, r)),
            SMALL,
            0.0,
        );
        // Eight panes in a brass star.
        let glass = at + Vec3::X * 0.42;
        s.ring(Of::Thin, glass, Vec3::X, r * 0.42, 0.022);
        for k in 0..8 {
            let out = Quat::from_rotation_x(k as f32 * TAU / 8.0) * Vec3::Y;
            s.of(Of::Thin)
                .rod(glass + out * r * 0.42, glass + out * r, 0.02, 6);
        }
    }
    // The mouth the green one's fall comes from.
    let spout = Vec3::X * HALF.x;
    s.of(Of::Brass).turned(
        &[
            (0.95, 0.0),
            (0.95, 0.05),
            (0.80, 0.09),
            (0.74, 0.22),
            (0.66, 0.30),
            (0.58, 0.28),
            (0.60, 0.10),
        ],
        SMALL,
        spout,
        Quat::from_rotation_z(PI * 0.5),
    );
    // One does not see where it comes from.
    s.of(Of::Dark).turned(
        &[(0.60, 0.10), (0.0, 0.06)],
        SMALL,
        spout,
        Quat::from_rotation_z(PI * 0.5),
    );
}

/// The middle of the mouth of the slide one arrives by, and its radius.
fn lip() -> Vec3 {
    Side::Pink.lies(plan::inside(Side::Pink), (LIP.1 + LIP.2) * 0.5, HALF.z)
}
const LIP_WIDE: f32 = 0.76;

/// The ceiling, which is the floor of the blue one: a pool with an island in it, and in that the iris.
fn pool(s: &mut Shapes) {
    let face = Face::towards(Vec3::NEG_Y);
    let half = face.half;
    let square = |half: f32| rect(Vec2::splat(half));
    let (band, line) = (half - BAND, half - BAND - LINE);
    s.piece(
        Of::Skirting(Side::Blue),
        &face,
        &Shape2D::new(rect(half)).with_hole(rect(band)),
        4,
        0.0,
    );
    s.piece(
        Of::Gold,
        &face,
        &Shape2D::new(rect(band)).with_hole(rect(line)),
        4,
        0.0,
    );
    let rim = MOAT + 0.24;
    s.piece(
        Of::Tile,
        &face,
        &Shape2D::new(rect(line)).with_hole(square(rim)),
        4,
        0.0,
    );
    s.piece(
        Of::Mosaic,
        &face,
        &Shape2D::new(square(rim)).with_hole(square(MOAT)),
        4,
        0.0,
    );
    let coping = ISLAND - 0.24;
    s.piece(
        Of::Mosaic,
        &face,
        &Shape2D::new(square(ISLAND)).with_hole(square(coping)),
        4,
        0.0,
    );
    let hole = Path2D::circle(Vec2::ZERO, IRIS);
    s.piece(
        Of::Tile,
        &face,
        &Shape2D::new(square(coping)).with_hole(hole),
        LARGE,
        0.0,
    );
    s.ring(Of::Brass, face.at, Vec3::Y, IRIS, 0.05);
    s.bore(Of::Gold, face.at, Vec3::Y, IRIS, (0.0, 0.5), LARGE);
    s.bore(Of::Dark, face.at, Vec3::Y, IRIS, (0.5, SHAFT), LARGE);
    // The bottom and the four sides of the pool, outside and round the island.
    let deep = Face {
        at: face.at + Vec3::Y * DEEP,
        ..face
    };
    s.piece(
        Of::Mosaic,
        &deep,
        &Shape2D::new(square(MOAT)).with_hole(square(ISLAND)),
        4,
        0.0,
    );
    for k in 0..4 {
        let turn = Quat::from_rotation_y(k as f32 * PI * 0.5);
        for (half, to) in [(MOAT, 1.0), (ISLAND, -1.0)] {
            let normal = turn * Vec3::Z * -to;
            let wall = Face {
                at: face.at + turn * Vec3::Z * half + Vec3::Y * DEEP * 0.5,
                right: normal.cross(Vec3::Y),
                up: Vec3::NEG_Y,
                half: Vec2::new(half, DEEP * 0.5),
            };
            let wall = Face {
                right: wall.up.cross(normal),
                ..wall
            };
            s.piece(Of::Mosaic, &wall, &Shape2D::new(rect(wall.half)), 4, 0.0);
        }
    }
    for step in plan::steps() {
        s.block(Of::Mosaic, &step);
    }
    // The hinges of the bridge.
    for x in [-BRIDGE - 0.08, BRIDGE + 0.08] {
        let a = Side::Blue.lies(x, 0.05, ISLAND - 0.12);
        s.of(Of::Thin).rod(a, a + Vec3::Z * 0.2, 0.07, 14);
    }
}
