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
    self, ARCH, BOWL, BRIDGE, Block, CAGE, DEEP, DOOR, GAP, HALF, IRIS, ISLAND, JET,
    LIGHTS, LIP, LINTEL, MOAT, NICHES, SHAFT, SILL, Side, WHEEL,
};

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

    /// The band and the line along the edges of a face, and its field with `holes`.
    fn wall(&mut self, face: &Face, holes: &[Path2D]) {
        let half = face.half;
        let (band, line) = (half - BAND, half - BAND - LINE);
        self.piece(Of::Mosaic, face, &Shape2D::new(rect(half)).with_hole(rect(band)), 4, 0.0);
        self.piece(Of::Gold, face, &Shape2D::new(rect(band)).with_hole(rect(line)), 4, 0.0);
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
        self.of(of).ring(at, axis, radius, tube);
    }

    /// A box with coordinates in metres.
    fn block(&mut self, of: Of, block: &Block) {
        let mesh = crate::assets::uv::box_m(block.size());
        self.of(of).add(&mesh, Mat4::from_translation(block.centre()));
    }

    /// A board with soft edges, between two corners on the floor of `side`.
    fn board(&mut self, of: Of, side: Side, a: [f32; 3], b: [f32; 3]) {
        let block = Block::of(side, a, b);
        let size = block.size();
        let edge = (size.min_element() * 0.3).min(0.012);
        let mesh = crate::assets::uv::rounded_box_m(size, edge, 1);
        self.of(of).add(&mesh, Mat4::from_translation(block.centre()));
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
    }
    jets(&mut s);
    cage(&mut s);
    pipes(&mut s);
    rails(&mut s);
    basins(&mut s);
    s
}

fn walls(s: &mut Shapes) {
    let circle = |face: &Face, at: Vec3, radius: f32| Path2D::circle(face.flat(at), radius);
    s.wall(&Face::towards(Vec3::Y), &[]);
    s.wall(&Face::towards(Vec3::X), &[]);
    // The two ends, each with the great arch in its middle.
    for way in [Vec3::Z, Vec3::NEG_Z] {
        let face = Face::towards(way);
        let mut holes = vec![circle(&face, Vec3::ZERO, ARCH)];
        if way.z < 0.0 {
            holes.push(circle(&face, lip(), LIP_WIDE));
        }
        s.wall(&face, &holes);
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
    s.wall(&face, &holes);
    for at in NICHES {
        s.bore(Of::Mosaic, at, Vec3::X, plan::NICHE, (0.0, GAP * 0.5), LARGE);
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
        s.piece(Of::Sky, &face, &Shape2D::new(Path2D::circle(Vec2::ZERO, r)), SMALL, 0.0);
        // Eight panes in a brass star.
        let glass = at + Vec3::X * 0.42;
        s.ring(Of::Brass, glass, Vec3::X, r * 0.42, 0.022);
        for k in 0..8 {
            let out = Quat::from_rotation_x(k as f32 * TAU / 8.0) * Vec3::Y;
            s.of(Of::Brass).rod(glass + out * r * 0.42, glass + out * r, 0.02, 6);
        }
    }
    // The mouth the green one's fall comes from.
    let spout = Vec3::X * HALF.x;
    s.of(Of::Brass).turned(
        &[(0.95, 0.0), (0.95, 0.05), (0.80, 0.09), (0.74, 0.22), (0.66, 0.30), (0.58, 0.28), (0.60, 0.10), (0.0, 0.06)],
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
    s.piece(Of::Mosaic, &face, &Shape2D::new(rect(half)).with_hole(rect(band)), 4, 0.0);
    s.piece(Of::Gold, &face, &Shape2D::new(rect(band)).with_hole(rect(line)), 4, 0.0);
    let rim = MOAT + 0.24;
    s.piece(Of::Tile, &face, &Shape2D::new(rect(line)).with_hole(square(rim)), 4, 0.0);
    s.piece(Of::Mosaic, &face, &Shape2D::new(square(rim)).with_hole(square(MOAT)), 4, 0.0);
    let coping = ISLAND - 0.24;
    s.piece(Of::Mosaic, &face, &Shape2D::new(square(ISLAND)).with_hole(square(coping)), 4, 0.0);
    let hole = Path2D::circle(Vec2::ZERO, IRIS);
    s.piece(Of::Tile, &face, &Shape2D::new(square(coping)).with_hole(hole), LARGE, 0.0);
    s.ring(Of::Brass, face.at, Vec3::Y, IRIS, 0.05);
    s.bore(Of::Gold, face.at, Vec3::Y, IRIS, (0.0, SHAFT), LARGE);
    // The bottom and the four sides of the pool, outside and round the island.
    let deep = Face {
        at: face.at + Vec3::Y * DEEP,
        ..face
    };
    s.piece(Of::Mosaic, &deep, &Shape2D::new(square(MOAT)).with_hole(square(ISLAND)), 4, 0.0);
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
        s.of(Of::Brass).rod(a, a + Vec3::Z * 0.2, 0.07, 14);
    }
}

/// A bathing cabin of painted boards, white and in the colour of whoever it belongs to, with an awning.
fn cabin(s: &mut Shapes, side: Side) {
    let (a, b) = plan::cabin(side);
    let own = Of::Painted(side);
    let deep = HALF.z - SILL;
    const BOARDS: usize = 10;
    let wide = deep / BOARDS as f32;
    for (x, to) in [(a - 0.1, a), (b, b + 0.1)] {
        for k in 0..BOARDS {
            let z = SILL + k as f32 * wide;
            let of = if k % 2 == 0 { own } else { Of::White };
            s.board(of, side, [x + 0.02, 0.10, z + 0.003], [to - 0.02, LINTEL, z + wide - 0.003]);
        }
        // What holds them: a sill, and a post in front.
        s.board(Of::White, side, [x, 0.0, SILL], [to, 0.10, HALF.z]);
        s.board(Of::White, side, [x - 0.015, 0.0, SILL - 0.03], [to + 0.015, LINTEL + 0.02, SILL + 0.09]);
    }
    let across = (b - a + 0.2) / 16.0;
    for k in 0..16 {
        let x = a - 0.1 + k as f32 * across;
        let of = if k % 2 == 0 { own } else { Of::White };
        s.board(of, side, [x + 0.003, LINTEL + 0.02, SILL - 0.10], [x + across - 0.003, LINTEL + 0.10, HALF.z]);
        // The awning hangs from its front edge, in scallops.
        let (from, to) = (x, x + across);
        let front = SILL - 0.11;
        for back in [false, true] {
            s.of(of).sheet(8, 3, |u, v| {
                let u = if back { 1.0 - u } else { u };
                let x = from + (to - from) * u;
                let drop = 0.16 + 0.085 * (u * PI).sin().max(0.0).sqrt();
                let z = front - 0.03 * v + if back { 0.004 } else { 0.0 };
                (side.lies(x, LINTEL + 0.09 - drop * v, z), [x, drop * v])
            });
        }
    }
    // A shelf to sit on, and the hook for the robe.
    for k in 0..3 {
        let z = HALF.z - 0.42 + k as f32 * 0.13;
        s.board(Of::Wood, side, [b - 1.15, 0.42, z], [b - 0.005, 0.455, z + 0.115]);
    }
    s.board(Of::White, side, [b - 1.12, 0.0, HALF.z - 0.34], [b - 1.07, 0.42, HALF.z - 0.06]);
    s.board(Of::White, side, [a + 0.05, 1.70, HALF.z - 0.03], [b - 0.05, 1.82, HALF.z - 0.002]);
    for x in [plan::hook(side), b - 0.45] {
        let root = side.lies(x, 1.76, HALF.z - 0.03);
        let tip = side.lies(x, 1.80, HALF.z - 0.16);
        s.of(Of::Brass).bent(&[root, side.lies(x, 1.73, HALF.z - 0.11), tip], 0.012, 8);
        s.of(Of::Brass).bead(0.02, tip, Quat::IDENTITY);
    }
}

/// A plain wooden bench: the one level thing in every picture.
fn bench(s: &mut Shapes, side: Side) {
    let (from, to) = plan::bench(side);
    let [x0, z0] = from;
    let [x1, z1] = to;
    let deep = (z1 - z0) / 4.0;
    for k in 0..4 {
        let z = z0 + k as f32 * deep;
        s.board(Of::Wood, side, [x0, 0.40, z + 0.008], [x1, 0.44, z + deep - 0.008]);
    }
    for x in [x0 + 0.18, x1 - 0.24] {
        for z in [z0 + 0.03, z1 - 0.09] {
            s.board(Of::Wood, side, [x, 0.0, z], [x + 0.06, 0.36, z + 0.06]);
        }
        s.board(Of::Wood, side, [x, 0.35, z0 + 0.02], [x + 0.06, 0.40, z1 - 0.02]);
        s.board(Of::Wood, side, [x + 0.015, 0.12, z0 + 0.05], [x + 0.045, 0.16, z1 - 0.05]);
    }
}

/// Round where the water leaves a floor.
fn jets(s: &mut Shapes) {
    for side in [Side::Pink, Side::Green] {
        let turn = side.turn().inverse();
        let at = side.lies(0.0, 0.0, 0.0);
        let r = JET + 0.12;
        s.of(Of::Brass).turned(
            &[(r + 0.10, 0.0), (r + 0.08, 0.035), (r, 0.045), (r - 0.05, 0.02), (r - 0.05, 0.004)],
            48,
            at,
            turn,
        );
        s.of(Of::Dark).turned(&[(r, 0.004), (0.0, 0.004)], 48, at, turn);
        // A grate one can stand on.
        for k in -4_i32..=4 {
            let x = k as f32 * 0.2;
            let z = ((r - 0.03).powi(2) - x * x).max(0.0).sqrt();
            s.of(Of::Brass).cuboid(
                Vec3::new(0.035, 0.02, z * 2.0),
                at + turn * Vec3::new(x, 0.02, 0.0),
                turn,
            );
        }
    }
}

/// The cage on the green floor, of painted iron.
fn cage(s: &mut Shapes) {
    let (a, b, high, back, front) = CAGE;
    let (left, right, lintel) = DOOR;
    let green = |x: f32, y: f32, z: f32| Side::Green.lies(x, y, z);
    let iron = s.of(Of::Iron);
    let mut bar = |x: f32, z: f32, from: f32, to: f32| {
        iron.rod(green(x, from, z), green(x, to, z), 0.016, 8);
        iron.egg(Vec3::splat(0.028), green(x, 1.0, z), Quat::IDENTITY);
    };
    let step = |from: f32, to: f32| {
        let count = ((to - from) / 0.17).round().max(1.0);
        (0..=count as u32).map(move |k| from + (to - from) * k as f32 / count)
    };
    for x in step(a, b) {
        if x > left && x < right {
            bar(x, front, lintel, high);
        } else {
            bar(x, front, 0.0, high);
        }
    }
    for x in [a, b] {
        for z in step(back + 0.12, front) {
            bar(x, z, 0.0, high);
        }
    }
    // The rails, below, in the middle and above, and the lid.
    for y in [0.09, high - 0.35, high] {
        for x in [a, b] {
            iron.rod(green(x, y, back), green(x, y, front), 0.026, 8);
        }
        if y > lintel {
            iron.rod(green(a, y, front), green(b, y, front), 0.026, 8);
        } else {
            iron.rod(green(a, y, front), green(left, y, front), 0.026, 8);
            iron.rod(green(right, y, front), green(b, y, front), 0.026, 8);
        }
    }
    for x in step(a, b) {
        iron.rod(green(x, high, front), green(x, high, back), 0.012, 6);
    }
    for x in [left, right] {
        iron.rod(green(x, 0.0, front), green(x, high, front), 0.045, 10);
    }
    iron.rod(green(left, lintel, front), green(right, lintel, front), 0.045, 10);
    // What the bowl hangs from.
    iron.rod(green(BOWL[0], high, front), green(BOWL[0], high, back), 0.03, 8);
}

/// What leads from one thing to another: brass pipes along the floors, with a band of enamel in the colour of whoever
/// works it at every length.
fn pipes(s: &mut Shapes) {
    let door = (DOOR.0 + DOOR.1) * 0.5;
    let edge = 0.10;
    let pink = [
        Side::Pink.lies(WHEEL[0], 0.03, WHEEL[2] - 0.35),
        Side::Pink.lies(edge - HALF.x, 0.03, WHEEL[2] - 0.35),
        Side::Green.lies(door, 0.03, WHEEL[2] - 0.35),
        Side::Green.lies(door, 0.03, CAGE.4 + 0.75),
    ];
    let [x, _, z] = BOWL;
    let green = [
        Side::Green.lies(x, 0.03, z),
        Side::Green.lies(HALF.y - edge, 0.03, z),
        Side::Blue.lies(HALF.x - 0.7, 0.03, z),
        Side::Blue.lies(HALF.x - 0.7, 0.03, MOAT + 0.6),
        Side::Blue.lies(BRIDGE + 0.3, 0.03, MOAT + 0.6),
    ];
    for (points, side) in [(&pink[..], Side::Pink), (&green[..], Side::Green)] {
        for pair in points.windows(2) {
            let (from, to) = (pair[0], pair[1]);
            let long = from.distance(to);
            s.of(Of::Brass).rod(from, to, 0.042, 12);
            s.of(Of::Brass).bead(0.062, to, Quat::IDENTITY);
            let way = (to - from) / long.max(1e-3);
            let count = (long / 1.3).max(1.0) as u32;
            for k in 0..count {
                let at = from + way * (long * (k as f32 + 0.5) / count as f32);
                s.of(Of::Painted(side)).rod(at - way * 0.14, at + way * 0.14, 0.052, 14);
                for end in [-0.15, 0.15] {
                    s.of(Of::Brass).rod(at + way * (end - 0.014), at + way * (end + 0.014), 0.058, 14);
                }
            }
        }
    }
}

/// The railing round the island: posts with a bead on each, a rail on top and two thinner ones.
fn rails(s: &mut Shapes) {
    let brass = s.of(Of::Brass);
    let at = |x: f32, y: f32, z: f32| Side::Blue.lies(x, y, z);
    let (i, gap) = (ISLAND - 0.04, BRIDGE + 0.10);
    for pair in [
        [(-gap, i), (-i, i)],
        [(-i, i), (-i, -i)],
        [(-i, -i), (i, -i)],
        [(i, -i), (i, i)],
        [(i, i), (gap, i)],
    ] {
        let [(ax, az), (bx, bz)] = pair;
        for (y, wide) in [(plan::RAIL, 0.034), (0.70, 0.015), (0.38, 0.015)] {
            brass.rod(at(ax, y, az), at(bx, y, bz), wide, 10);
        }
        let long = (bx - ax).hypot(bz - az);
        let count = (long / 0.95).round().max(1.0) as u32;
        for k in 0..=count {
            let k = k as f32 / count as f32;
            let (x, z) = (ax + (bx - ax) * k, az + (bz - az) * k);
            brass.rod(at(x, 0.0, z), at(x, plan::RAIL, z), 0.026, 10);
            brass.bead(0.05, at(x, plan::RAIL + 0.03, z), Quat::IDENTITY);
        }
    }
}

/// A tiled post with a small white basin on it, under each tap.
fn basins(s: &mut Shapes) {
    for side in Side::ALL {
        let [x, y, z] = plan::tap(side);
        s.board(Of::Tile, side, [x - 0.13, 0.0, z - 0.05], [x + 0.13, y + 0.14, z + 0.10]);
        let turn = side.turn().inverse();
        let bowl = [
            (0.05, 0.0), (0.07, 0.42), (0.13, 0.52), (0.25, 0.60), (0.30, 0.74), (0.31, 0.76), (0.285, 0.765),
            (0.23, 0.64), (0.10, 0.60), (0.0, 0.595),
        ];
        s.of(Of::White).turned(&bowl, 32, side.lies(x, 0.0, z - 0.24), turn);
        s.of(Of::Brass).ring(side.lies(x, 0.765, z - 0.24), side.down(), 0.298, 0.012);
    }
}

/// The way out: a tiled pipe with the mouth of the slide at its end, of `solids`.
pub fn gutter(s: &mut Shapes, solids: &[Block]) {
    for block in solids {
        s.block(Of::Tile, block);
    }
}
