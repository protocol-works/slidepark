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
pub const VALLEY_X: f32 = -0.35;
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

/// The sides of the table down to `foot`, as a strip of metre UVs: what the ground was cut from.
pub fn edge(foot: f32) -> MeshData {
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
            let top = on(side[0].lerp(side[1], k));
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
        for (mesh, up) in [(mesh(), true), (edge(0.6), false)] {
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
