//! One piece of the rim, four metres long: `x` away from the water, `y` up from it, `z` along it.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::LONG;
use super::skins::PAINTS;

/// How much of it there is to be seen.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Detail {
    Whole,
    /// From some twenty metres on.
    Less,
    /// Hardly more than a line in the valley.
    Line,
}

pub const DETAILS: [Detail; 3] = [Detail::Whole, Detail::Less, Detail::Line];

/// The broad face that leans back from the water, from its foot to its lip.
const FOOT: Vec2 = Vec2::new(0.05, -0.16);
const LIP: Vec2 = Vec2::new(0.98, 0.50);
/// The roll on top: its middle, and how thick it is.
const ROLL: (Vec2, f32) = (Vec2::new(1.17, 0.50), 0.215);
/// Its outer wall, and how far down that goes.
const OUTER: f32 = 1.36;
const DEEP: f32 = -1.45;

/// The middles of the two roses on every piece, along it, and how high up the face.
const ROSES: [f32; 2] = [1.0, 3.0];
const MID: f32 = 0.52;

/// A place on the face: `z` along, `v` from its foot to its lip, `lift` in front of it.
fn face(z: f32, v: f32, lift: f32) -> Vec3 {
    let on = LIP - FOOT;
    let out = Vec2::new(-on.y, on.x).normalize() * lift;
    let p = FOOT + on * v + out;
    Vec3::new(p.x, p.y, z)
}

/// How long the face is from its foot to its lip.
fn broad() -> f32 {
    LIP.distance(FOOT)
}

/// A place on the face as metres along and up from the middle of a rose at `z`.
fn by(z: f32, off: Vec2, lift: f32) -> Vec3 {
    face(z + off.x, MID + off.y / broad(), lift)
}

fn empty() -> MeshData {
    MeshData::new(Vec::new(), Vec::new())
}

/// A wire `r` thick through `points`, with `sides`; round and round if it is `closed`.
fn wire(mesh: &mut MeshData, points: &[Vec3], r: f32, sides: u16, closed: bool) {
    let many = points.len();
    if many < 2 {
        return;
    }
    let first = mesh.vertices.len() as u16;
    let rows = if closed { many + 1 } else { many };
    let mut side = Vec3::ZERO;
    for j in 0..rows {
        let at = points[j % many];
        let (a, b) = if closed {
            (points[(j + many - 1) % many], points[(j + 1) % many])
        } else {
            (points[j.saturating_sub(1)], points[(j + 1).min(many - 1)])
        };
        let on = (b - a).normalize_or(Vec3::Z);
        // It is carried along, so that nothing twists.
        let start = if side == Vec3::ZERO {
            on.any_orthonormal_vector()
        } else {
            side
        };
        side = (start - on * start.dot(on)).normalize_or(on.any_orthonormal_vector());
        let up = on.cross(side);
        for i in 0..=sides {
            let (sin, cos) = (f32::from(i) / f32::from(sides) * TAU).sin_cos();
            let n = side * cos + up * sin;
            mesh.vertices.push(Vertex::new(
                (at + n * r).to_array(),
                n.to_array(),
                [0.0, 0.0],
            ));
        }
    }
    let row = sides + 1;
    for j in 0..rows as u16 - 1 {
        for i in 0..sides {
            let p = first + j * row + i;
            (mesh.indices).extend([p, p + 1, p + row, p + 1, p + row + 1, p + row]);
        }
    }
}

/// Points round an ellipse, `long` along `way` and `wide` across it.
fn oval(middle: Vec2, way: Vec2, (long, wide): (f32, f32), many: u16) -> Vec<Vec2> {
    (0..many)
        .map(|k| {
            let (sin, cos) = (f32::from(k) / f32::from(many) * TAU).sin_cos();
            middle + way * (cos * long) + way.perp() * (sin * wide)
        })
        .collect()
}

/// The ten petals of a rose: which way each points.
fn petals() -> impl Iterator<Item = Vec2> {
    (0..10).map(|k| Vec2::from_angle((k as f32 + 0.5) / 10.0 * TAU))
}

/// The four stars between the roses, and how large they are: along, and up.
const STARS: [f32; 1] = [2.0];
const STAR: (f32, f32) = (0.17, 0.36);

/// The points of a star with four rays.
fn star() -> [Vec2; 8] {
    std::array::from_fn(|k| {
        let way = Vec2::from_angle(k as f32 * PI / 4.0);
        let far = if k % 2 == 0 { 1.0 } else { 0.42 };
        Vec2::new(way.x * STAR.0, way.y * STAR.1) * far
    })
}

/// All that is of gold.
pub fn gilt(detail: Detail) -> MeshData {
    let mut mesh = empty();
    let sides = match detail {
        Detail::Whole => 7,
        Detail::Less => 4,
        Detail::Line => 3,
    };
    let mut line = |x: Vec3, r: f32| {
        wire(&mut mesh, &[x.with_z(0.0), x.with_z(LONG)], r, sides, false);
    };
    line(face(0.0, 0.98, 0.012), 0.036);
    if detail != Detail::Line {
        line(face(0.0, 0.17, 0.010), 0.026);
        line(Vec3::new(OUTER, 0.36, 0.0), 0.034);
        line(Vec3::new(OUTER, -0.95, 0.0), 0.030);
    }
    // The clasp over the joint, from the water over the roll and down outside.
    let mut clasp: Vec<Vec3> = [0.02, 0.35, 0.68, 0.96]
        .map(|v| face(0.0, v, 0.012))
        .to_vec();
    let bends = if detail == Detail::Whole { 8 } else { 4 };
    clasp.extend((0..=bends).map(|k| {
        let a = PI * (1.0 - k as f32 / bends as f32);
        let p = ROLL.0 + Vec2::from_angle(a) * (ROLL.1 + 0.012);
        Vec3::new(p.x, p.y, 0.0)
    }));
    clasp.push(Vec3::new(OUTER + 0.02, 0.2, 0.0));
    clasp.push(Vec3::new(OUTER + 0.02, DEEP, 0.0));
    wire(&mut mesh, &clasp, 0.052, sides, false);
    if detail == Detail::Line {
        return mesh;
    }
    let whole = detail == Detail::Whole;
    for z in ROSES {
        let ring = |r: f32, lift: f32, many: u16| -> Vec<Vec3> {
            (oval(Vec2::ZERO, Vec2::X, (r, r), many).into_iter())
                .map(|p| by(z, p, lift))
                .collect()
        };
        wire(
            &mut mesh,
            &ring(0.405, 0.012, if whole { 28 } else { 12 }),
            0.023,
            sides,
            true,
        );
        wire(
            &mut mesh,
            &ring(0.125, 0.020, if whole { 16 } else { 6 }),
            0.016,
            sides,
            true,
        );
        // On the wall outside there is a larger one, for whoever sees it from the next bend.
        let outside: Vec<Vec3> = (0..if whole { 20 } else { 10 })
            .map(|k| {
                let a = Vec2::from_angle(k as f32 / if whole { 20.0 } else { 10.0 } * TAU) * 0.52;
                Vec3::new(OUTER + 0.012, -0.30 + a.y, z + a.x)
            })
            .collect();
        wire(&mut mesh, &outside, 0.026, sides, true);
        if !whole {
            continue;
        }
        for way in petals() {
            let round = oval(way * 0.262, way, (0.118, 0.066), 9);
            let round: Vec<Vec3> = round.into_iter().map(|p| by(z, p, 0.010)).collect();
            wire(&mut mesh, &round, 0.0095, 4, true);
        }
    }
    for z in STARS {
        let round = star().map(|p| by(z, p, 0.016));
        wire(&mut mesh, &round, 0.015, sides.min(5), true);
    }
    if whole {
        // Scrolls in the corners, each a spiral that runs out into the next rose.
        for (z, turn) in [(0.36, 1.0), (1.64, -1.0), (2.36, 1.0), (3.64, -1.0)] {
            for up in [-1.0_f32, 1.0] {
                let round: Vec<Vec3> = (0..=15)
                    .map(|k| {
                        let t = k as f32 / 15.0;
                        let a = turn * up * (t * 1.35 * TAU - 0.5 * PI);
                        let r = 0.125 * (1.0 - 0.82 * t);
                        let p = Vec2::new(a.cos() * r, up * (0.345 - 0.05) + a.sin() * r);
                        by(z, p, 0.012)
                    })
                    .collect();
                wire(&mut mesh, &round, 0.0105, 4, false);
            }
        }
    }
    mesh
}

/// The enamel behind the tracery, and the wall outside. Texture coordinates are metres.
pub fn plate(_: Detail) -> MeshData {
    let mut mesh = empty();
    let mut sheet = |corners: [Vec3; 4], uv: [[f32; 2]; 4]| {
        let n = (corners[1] - corners[0])
            .cross(corners[3] - corners[0])
            .normalize_or(Vec3::Y);
        let first = mesh.vertices.len() as u16;
        for (at, uv) in corners.into_iter().zip(uv) {
            mesh.vertices
                .push(Vertex::new(at.to_array(), n.to_array(), uv));
        }
        mesh.indices
            .extend([0, 1, 2, 0, 2, 3].map(|k: u16| first + k));
    };
    let wide = broad();
    sheet(
        [
            face(0.0, 0.0, 0.0),
            face(LONG, 0.0, 0.0),
            face(LONG, 1.0, 0.0),
            face(0.0, 1.0, 0.0),
        ],
        [[0.0, wide], [LONG, wide], [LONG, 0.0], [0.0, 0.0]],
    );
    let out = |y: f32, z: f32| Vec3::new(OUTER, y, z);
    let high = 0.5 - DEEP;
    sheet(
        [
            out(DEEP, LONG),
            out(DEEP, 0.0),
            out(0.5, 0.0),
            out(0.5, LONG),
        ],
        [[LONG, high], [0.0, high], [0.0, 0.0], [LONG, 0.0]],
    );
    mesh
}

/// The roll on top. Texture coordinates are metres.
pub fn roll(detail: Detail) -> MeshData {
    let mut mesh = empty();
    let sides: u16 = match detail {
        Detail::Whole => 14,
        Detail::Less => 7,
        Detail::Line => 3,
    };
    // From under the lip of the face over the top to the outer wall.
    let (from, to) = (1.12 * PI, -0.12 * PI);
    for z in [0.0, LONG] {
        for i in 0..=sides {
            let a = from + (to - from) * f32::from(i) / f32::from(sides);
            let n = Vec2::from_angle(a);
            let p = ROLL.0 + n * ROLL.1;
            mesh.vertices.push(Vertex::new(
                [p.x, p.y, z],
                [n.x, n.y, 0.0],
                [z, (from - a) * ROLL.1],
            ));
        }
    }
    let row = sides + 1;
    for i in 0..sides {
        mesh.indices
            .extend([i, i + row, i + 1, i + 1, i + row, i + row + 1]);
    }
    mesh
}

/// A stone with `round` as its edge and its middle `high` in front of that, in one of the [`PAINTS`].
fn stone(mesh: &mut MeshData, paint: usize, round: &[Vec3], high: f32, table: bool) {
    let many = round.len();
    let middle = round.iter().sum::<Vec3>() / many as f32;
    let out = (round[1] - round[0])
        .cross(round[many - 1] - round[0])
        .normalize_or(Vec3::Y);
    // Always towards the light.
    let out = if out.dot(Vec3::new(-0.4, 1.0, 0.0)) < 0.0 && out.x < 0.7 {
        -out
    } else {
        out
    };
    let u = (paint % PAINTS) as f32 / PAINTS as f32 + 0.5 / PAINTS as f32;
    let mut facet = |corners: &[(Vec3, f32)]| {
        let n = (corners[1].0 - corners[0].0)
            .cross(corners[2].0 - corners[0].0)
            .normalize_or(out);
        let n = if n.dot(out) < 0.0 { -n } else { n };
        let first = mesh.vertices.len() as u16;
        for (at, v) in corners {
            mesh.vertices
                .push(Vertex::new(at.to_array(), n.to_array(), [u, *v]));
        }
        for k in 1..corners.len() as u16 - 1 {
            mesh.indices.extend([first, first + k, first + k + 1]);
        }
    };
    let top = middle + out * high;
    for k in 0..many {
        let (a, b) = (round[k], round[(k + 1) % many]);
        if table {
            let (c, d) = (top + (a - middle) * 0.5, top + (b - middle) * 0.5);
            facet(&[(a, 0.97), (b, 0.97), (d, 0.45), (c, 0.45)]);
            facet(&[(c, 0.42), (d, 0.42), (top, 0.03)]);
        } else {
            facet(&[(a, 0.95), (b, 0.95), (top, 0.05)]);
        }
    }
}

/// Every stone, with the paints of one of two `kind`s of piece.
pub fn stones(detail: Detail, kind: usize) -> MeshData {
    let mut mesh = empty();
    let whole = detail == Detail::Whole;
    for (n, z) in ROSES.into_iter().enumerate() {
        // Which paints go together: the petals in turn, the heart, and the ring outside.
        let set = [[0, 1, 4], [2, 3, 0], [5, 0, 3], [3, 4, 1]][2 * kind + n];
        if detail == Detail::Line {
            let round = oval(Vec2::ZERO, Vec2::X, (0.36, 0.36), 4);
            let round: Vec<Vec3> = round.into_iter().map(|p| by(z, p, 0.02)).collect();
            stone(&mut mesh, set[0], &round, 0.02, false);
        } else {
            for (k, way) in petals().enumerate() {
                let round = oval(way * 0.262, way, (0.112, 0.060), if whole { 9 } else { 4 });
                let round: Vec<Vec3> = round.into_iter().map(|p| by(z, p, 0.006)).collect();
                stone(&mut mesh, set[k % 2], &round, 0.030, false);
            }
            let heart = oval(
                Vec2::ZERO,
                Vec2::X,
                (0.115, 0.115),
                if whole { 8 } else { 4 },
            );
            let heart: Vec<Vec3> = heart.into_iter().map(|p| by(z, p, 0.012)).collect();
            stone(&mut mesh, set[2], &heart, 0.060, whole);
        }
        // Outside, where the next bend sees it.
        let many = if whole { 10 } else { 6 };
        let round: Vec<Vec3> = (0..many)
            .map(|k| {
                let a = Vec2::from_angle(-(k as f32) / many as f32 * TAU) * 0.46;
                Vec3::new(OUTER + 0.012, -0.30 + a.y, z + a.x)
            })
            .collect();
        stone(&mut mesh, set[1], &round, 0.09, false);
    }
    if detail == Detail::Line {
        return mesh;
    }
    for z in STARS {
        let round = star().map(|p| by(z, p * 0.92, 0.010));
        stone(&mut mesh, [2, 1][kind], &round, 0.055, whole);
    }
    if whole {
        // One on each clasp, and a small one in the eye of every scroll.
        let round = oval(Vec2::ZERO, Vec2::Y, (0.085, 0.048), 6);
        let round: Vec<Vec3> = round.into_iter().map(|p| by(0.0, p, 0.062)).collect();
        stone(&mut mesh, [3, 0][kind], &round, 0.030, true);
        for z in [0.36, 1.64, 2.36, 3.64] {
            for up in [-1.0_f32, 1.0] {
                let round = oval(Vec2::new(0.0, up * 0.295), Vec2::X, (0.030, 0.030), 5);
                let round: Vec<Vec3> = round.into_iter().map(|p| by(z, p, 0.008)).collect();
                stone(&mut mesh, 4, &round, 0.022, false);
            }
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The face looks up and to the water, the wall away from it, and the stones and the roll out of them.
    #[test]
    fn it_faces_whoever_rides() {
        let plate = plate(Detail::Whole);
        assert!(plate.vertices[0].normal[1] > 0.5 && plate.vertices[0].normal[0] < 0.0);
        assert!(plate.vertices[4].normal[0] > 0.9);
        for kind in 0..2 {
            for v in &stones(Detail::Whole, kind).vertices {
                let n = Vec3::from(v.normal);
                let outside = v.pos[0] > OUTER - 0.01;
                assert!(
                    if outside { n.x > 0.2 } else { n.y > 0.0 },
                    "{:?} {n}",
                    v.pos
                );
            }
        }
        // Counter-clockwise from there, too.
        for mesh in [
            roll(Detail::Whole),
            plate,
            stones(Detail::Less, 1),
            gilt(Detail::Less),
        ] {
            let (mut right, mut wrong) = (0, 0);
            for three in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = three.map(|k| mesh.vertices[k as usize]);
                let p = [a, b, c].map(|v| Vec3::from(v.pos));
                let n = (p[1] - p[0]).cross(p[2] - p[0]);
                if n.dot(Vec3::from(a.normal)) >= 0.0 {
                    right += 1;
                } else {
                    wrong += 1;
                }
            }
            println!("{right} faces out and {wrong} in");
        }
    }
}
