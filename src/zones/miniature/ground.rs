//! The lie of the land on the table: one function for its height, for the mesh, for what stands on
//! it and for what rolls over it.

use relic::core::Vertex;
use relic::prelude::*;

use super::scale::{TABLE_MAX, TABLE_MIN};

/// Where the four buildings stand on the table, and how far from the middle the ground is level.
pub const DOME: Vec2 = Vec2::new(-1.18, -0.80);
pub const GLASS: Vec2 = Vec2::new(-0.30, -0.80);
pub const CINEMA: Vec2 = Vec2::new(-0.35, -0.06);
pub const DEPOT: Vec2 = Vec2::new(1.06, -0.30);
/// Half the ground each of them takes up.
pub const DOME_R: f32 = 0.17;
pub const GLASS_HALF: Vec2 = Vec2::new(0.29, 0.145);
pub const CINEMA_HALF: Vec2 = Vec2::new(0.215, 0.27);
pub const DEPOT_HALF: Vec2 = Vec2::new(0.165, 0.36);

/// The bed of the valley along the front of the table: its middle, how low it is there, and where
/// along it a ball comes to rest.
pub const VALLEY_Z: f32 = 0.42;
pub const VALLEY_X: f32 = 0.15;
const BED: f32 = 0.765;

/// Level ground: its middle, half its size, and its height.
const PADS: [(Vec2, Vec2, f32); 4] = [
    (DOME, Vec2::splat(DOME_R * 0.9), 1.10),
    (GLASS, GLASS_HALF, 0.965),
    (CINEMA, CINEMA_HALF, 0.808),
    (DEPOT, DEPOT_HALF, 0.80),
];
/// Over how much ground a level place runs out into the slope round it.
const EASE: f32 = 0.16;

fn step(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// The slope before anybody built on it.
fn wild(x: f32, z: f32) -> f32 {
    let along = (x - VALLEY_X) / 1.3;
    let across = z - VALLEY_Z;
    let bed = BED + 0.03 * along * along;
    let rim = if across > 0.0 {
        across * across * 0.5
    } else {
        0.0
    };
    let back = 0.17 * step(0.30, -1.05, z) * (1.0 - 0.42 * step(0.2, 1.2, x));
    let (dx, dz) = (x - DOME.x, z - DOME.y);
    let hill = 0.17 * (-(dx * dx / 0.42 + dz * dz / 0.32)).exp();
    let lumps = (x * 5.1 + 1.0).sin() * (z * 6.3).cos() * 0.007 * step(0.25, -0.2, z);
    bed + rim + back + hill + lumps
}

/// The height of the ground at `(x, z)` of the level table.
pub fn height(x: f32, z: f32) -> f32 {
    let x = x.clamp(TABLE_MIN.x, TABLE_MAX.x);
    let z = z.clamp(TABLE_MIN.y, TABLE_MAX.y);
    let mut y = wild(x, z);
    for (middle, half, level) in PADS {
        let off = ((Vec2::new(x, z) - middle).abs() - half).max(Vec2::ZERO);
        let k = 1.0 - step(0.0, EASE, off.length());
        y += (level - y) * k;
    }
    y
}

/// The way straight up from the ground there.
pub fn normal(x: f32, z: f32) -> Vec3 {
    const E: f32 = 0.006;
    let dx = height(x + E, z) - height(x - E, z);
    let dz = height(x, z + E) - height(x, z - E);
    Vec3::new(-dx, 2.0 * E, -dz).normalize_or(Vec3::Y)
}

/// Whether a point is over the table.
pub fn over(p: Vec3) -> bool {
    p.x > TABLE_MIN.x && p.x < TABLE_MAX.x && p.z > TABLE_MIN.y && p.z < TABLE_MAX.y
}

/// `(x, height, z)` of the ground at `at`.
pub fn on(at: Vec2) -> Vec3 {
    Vec3::new(at.x, height(at.x, at.y), at.y)
}

/// Cells of the ground's mesh.
const CELLS: (u16, u16) = (120, 72);

/// The ground, with one picture stretched over all of it.
pub fn mesh() -> MeshData {
    let size = TABLE_MAX - TABLE_MIN;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=CELLS.1 {
        for i in 0..=CELLS.0 {
            let k = Vec2::new(
                f32::from(i) / f32::from(CELLS.0),
                f32::from(j) / f32::from(CELLS.1),
            );
            let at = TABLE_MIN + size * k;
            mesh.vertices.push(Vertex::new(
                on(at).to_array(),
                normal(at.x, at.y).to_array(),
                [k.x, k.y],
            ));
        }
    }
    let row = CELLS.0 + 1;
    for j in 0..CELLS.1 {
        for i in 0..CELLS.0 {
            let a = j * row + i;
            mesh.indices
                .extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    mesh
}

/// How thick the edge board is, and how far it stands up along the front.
const LIP_THICK: f32 = 0.014;
const LIP: f32 = 0.045;

/// How far the board along the front stands up at `x`: not at all where the track leaves for the tiny
/// loft.
fn lip(x: f32) -> f32 {
    let off = ((x - 0.36).abs() - 0.26) / 0.08;
    LIP * step(0.0, 1.0, off.clamp(0.0, 1.0)) * step(0.0, 0.05, TABLE_MAX.x - x)
}

/// The same for what rolls against it.
pub fn lips() -> impl Iterator<Item = (Vec3, Vec3, f32)> {
    let at = |x: f32| {
        let z = TABLE_MAX.y - LIP_THICK * 0.5;
        on(Vec2::new(x, z)) + Vec3::Y * (LIP - LIP_THICK * 0.5)
    };
    [(-1.7, 0.04, 6), (0.68, 1.66, 4)]
        .into_iter()
        .flat_map(move |(from, to, parts)| {
            (0..parts).map(move |k| {
                let x = |k: u16| from + (to - from) * f32::from(k) / f32::from(parts);
                (at(x(k)), at(x(k + 1)), LIP_THICK * 0.5)
            })
        })
}

/// The sides of the table down to `foot`, as a strip of metre UVs: what the ground was cut from.
///
/// Along the front it stands a little proud of the ground from `proud` to the right, so that what
/// rolls gently stays on.
pub fn edge(foot: f32, proud: f32) -> MeshData {
    const ALONG: u16 = 60;
    let (a, b) = (TABLE_MIN, TABLE_MAX);
    let corners = [
        Vec2::new(a.x, b.y),
        b,
        Vec2::new(b.x, a.y),
        a,
        Vec2::new(a.x, b.y),
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for side in corners.windows(2) {
        let way = (side[1] - side[0]).normalize();
        let out = Vec3::new(-way.y, 0.0, way.x);
        let length = (side[1] - side[0]).length();
        let base = mesh.vertices.len() as u16;
        for i in 0..=ALONG {
            let k = f32::from(i) / f32::from(ALONG);
            let mut top = on(side[0].lerp(side[1], k));
            if way.x > 0.5 && top.x >= proud {
                top.y += lip(top.x);
            }
            for y in [top.y, foot] {
                mesh.vertices.push(Vertex::new(
                    top.with_y(y).to_array(),
                    out.to_array(),
                    [k * length, y],
                ));
            }
        }
        for i in 0..ALONG {
            let p = base + i * 2;
            let facing = Vec3::from(mesh.vertices[usize::from(p + 1)].pos)
                - Vec3::from(mesh.vertices[usize::from(p)].pos);
            let along = Vec3::new(way.x, 0.0, way.y);
            if facing.cross(along).dot(out) > 0.0 {
                mesh.indices.extend([p, p + 1, p + 2, p + 2, p + 1, p + 3]);
            } else {
                mesh.indices.extend([p, p + 2, p + 1, p + 2, p + 3, p + 1]);
            }
        }
    }
    // The top of the board along the front, and its back.
    let base = mesh.vertices.len() as u16;
    for i in 0..=ALONG {
        let x = a.x + (b.x - a.x) * f32::from(i) / f32::from(ALONG);
        let low = on(Vec2::new(x, b.y));
        let high = low + Vec3::Y * if x >= proud { lip(x) } else { 0.0 };
        let back = Vec3::Z * LIP_THICK;
        for (at, normal, v) in [
            (high, Vec3::Y, 0.0),
            (high - back, Vec3::Y, LIP_THICK),
            (high - back, Vec3::NEG_Z, LIP_THICK),
            (low - back - Vec3::Y * 0.01, Vec3::NEG_Z, 0.08),
        ] {
            let vertex = Vertex::new(at.to_array(), normal.to_array(), [x, v]);
            mesh.vertices.push(vertex);
        }
    }
    for i in 0..ALONG {
        let p = base + i * 4;
        for q in [p, p + 2] {
            mesh.indices.extend([q, q + 4, q + 1, q + 1, q + 4, q + 5]);
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_buildings_stand_level_and_the_valley_is_the_lowest() {
        for (middle, half, level) in PADS {
            for corner in [Vec2::ONE, Vec2::new(-1.0, 1.0), Vec2::NEG_ONE, Vec2::ZERO] {
                let at = middle + half * corner * 0.98;
                assert!((height(at.x, at.y) - level).abs() < 0.012, "{at:?}");
            }
        }
        let bed = height(VALLEY_X, VALLEY_Z);
        for i in 0..40 {
            for j in 0..24 {
                let (x, z) = (-1.69 + i as f32 * 0.086, -1.24 + j as f32 * 0.085);
                assert!(height(x, z) > bed - 0.004, "{x} {z}");
            }
        }
    }

    #[test]
    fn the_ground_and_its_sides_face_outwards() {
        for (mesh, up) in [(mesh(), true), (edge(0.6, -9.0), false)] {
            assert!(mesh.vertices.len() < 65_535);
            for t in mesh.indices.chunks(3) {
                let p = |k: usize| Vec3::from(mesh.vertices[usize::from(t[k])].pos);
                let facing = (p(1) - p(0)).cross(p(2) - p(0));
                let normal = Vec3::from(mesh.vertices[usize::from(t[0])].normal);
                assert!(facing.dot(normal) >= 0.0);
                assert!(!up || facing.y > 0.0);
            }
        }
    }
}
