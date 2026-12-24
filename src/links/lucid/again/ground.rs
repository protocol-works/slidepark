//! The hillside of the first lap, as it lies under the last ride: the same four terraces one below the
//! other and the same fall towards the sun, but further apart, as everything here is larger. The river
//! has dug itself in, and mushrooms stand on it as high as houses.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::{Way, along};
use super::grey;
use super::shells::{Sites, flat};
use crate::links::meshkit::{fbm, hash1, smooth};

/// From west to east and from north to south, and metres between two points of it near by.
const BOUNDS: (f32, f32, f32, f32) = (-420.0, 420.0, -330.0, 700.0);
const CELL: f32 = 6.0;

/// How high the hill is by metres down the valley.
const FALLS: [(f32, f32); 9] = [
    (-330.0, 40.0),
    (-120.0, 52.0),
    (20.0, 49.0),
    (110.0, 39.0),
    (200.0, 24.0),
    (300.0, 12.0),
    (420.0, 4.0),
    (520.0, -8.0),
    (700.0, -40.0),
];

/// The ground, for whoever stands something on it.
pub struct Ground {
    /// The middle of the river about every five metres, and how much it lies on the hill there.
    river: Vec<(Vec3, f32, f32)>,
    sites: Sites,
}

impl Ground {
    pub fn new(way: &Way, sites: &Sites) -> Self {
        let many = (way.rail.length() / 5.0) as u32;
        let river = (0..=many)
            .map(|k| {
                let s = k as f32 * 5.0;
                (way.water(s).0, way.half(s), way.grounded(s))
            })
            .collect();
        Self {
            river,
            sites: *sites,
        }
    }

    /// How far `(x, z)` is from the edge of the river, how high that is and how much it lies on the hill.
    fn river(&self, x: f32, z: f32) -> (f32, f32, f32) {
        (self.river.iter())
            .map(|(at, half, lies)| ((at.x - x).hypot(at.z - z) - half, at.y, *lies))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((f32::MAX, 0.0, 0.0))
    }

    /// Its height at `(x, z)`.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        let sides = 34.0 * smooth(170.0, 420.0, (x + 90.0).abs());
        let rough = 3.4 * fbm(x / 46.0, z / 46.0, 903) + 0.8 * fbm(x / 13.0, z / 13.0, 904);
        let mut high = along(&FALLS, z) + sides + rough;
        for site in self.sites.all() {
            let off = Vec2::new(
                ((x - site.at.x).abs() - site.half.x).max(0.0),
                ((z - site.at.z).abs() - site.half.y).max(0.0),
            )
            .length();
            high += (site.at.y - high) * smooth(38.0, 5.0, off);
        }
        let (off, level, lies) = self.river(x, z);
        // Under the banks it is out of the way of the river; from them on it goes over into the hill.
        high + (level - 1.5 - high) * smooth(46.0, 9.0, off) * lies
    }
}

/// The hill in one piece.
pub fn hill(scene: &mut Scene, ground: &Ground) {
    let (west, east, north, south) = BOUNDS;
    // Close-meshed about the ride, wide at the sides.
    let lines = |low: f32, high: f32, core: (f32, f32)| -> Vec<f32> {
        let mut lines = Vec::new();
        let mut at = low;
        while at < high {
            lines.push(at);
            at += if (core.0..core.1).contains(&at) {
                CELL
            } else {
                4.0 * CELL
            };
        }
        lines.push(high);
        lines
    };
    let (xs, zs) = (
        lines(west, east, (-324.0, 130.0)),
        lines(north, south, (-162.0, 480.0)),
    );
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for z in &zs {
        for x in &xs {
            let (dx, dz) = (
                ground.height(x + 2.0, *z) - ground.height(x - 2.0, *z),
                ground.height(*x, z + 2.0) - ground.height(*x, z - 2.0),
            );
            let normal = Vec3::new(-dx, 4.0, -dz).normalize();
            mesh.vertices.push(Vertex::new(
                [*x, ground.height(*x, *z), *z],
                normal.to_array(),
                [*x, *z],
            ));
        }
    }
    let row = xs.len() as u16;
    for k in 0..zs.len() as u16 - 1 {
        for i in 0..row - 1 {
            let a = k * row + i;
            mesh.indices
                .extend([a, a + row, a + 1, a + 1, a + row, a + row + 1]);
        }
    }
    scene.add(
        Mesh::new(Geometry::custom(mesh), grey(0x7d8468))
            .with_name("again-hill")
            .with_cast_shadow(false),
    );
}

/// Mushrooms, from as high as a man to as high as the dome: the largest by the river.
pub fn mushrooms(scene: &mut Scene, ground: &Ground) {
    let mut places = Vec::new();
    for k in 0..900_u32 {
        let (x, z) = (
            -330.0 + 470.0 * hash1(k, 911),
            -90.0 + 540.0 * hash1(k, 912),
        );
        let (off, level, lies) = ground.river(x, z);
        let high = 3.0 + 17.0 * hash1(k, 913).powi(3) + 4.0 * hash1(k, 914);
        let cap = 0.42 * high;
        let clear = if lies > 0.5 { cap + 3.0 } else { cap + 6.0 };
        let built = (ground.sites.all().iter()).any(|site| {
            flat(site.at - Vec3::new(x, 0.0, z))
                .abs()
                .cmplt(site.half + cap)
                .all()
        });
        // On the arches one goes by over them, and none may stand up through the river.
        let foot = ground.height(x, z);
        if off < clear || built || (lies < 0.5 && off < 14.0 && foot + high > level - 2.0) {
            continue;
        }
        let lean = Quat::from_rotation_z(0.16 * (hash1(k, 915) - 0.5))
            * Quat::from_rotation_y(6.3 * hash1(k, 916));
        places.push((Vec3::new(x, foot - 0.3, z), lean, high));
        if places.len() == 230 {
            break;
        }
    }
    let mut stem = crate::interact::kit::Parts::new();
    stem.turned(
        &[(0.085, 0.0), (0.06, 0.25), (0.05, 0.6), (0.06, 0.82)],
        12,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    let mut cap = crate::interact::kit::Parts::new();
    cap.turned(
        &[
            (0.05, 0.80),
            (0.40, 0.70),
            (0.42, 0.74),
            (0.36, 0.86),
            (0.20, 0.97),
            (0.0, 1.0),
        ],
        20,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    for (part, hex, name) in [
        (stem, 0xcfc6b4, "again-stems"),
        (cap, 0xb06a52, "again-caps"),
    ] {
        let all = places.iter().map(|(at, lean, high)| {
            Mat4::from_scale_rotation_translation(Vec3::splat(*high), *lean, *at)
        });
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(Geometry::custom(part.mesh()), grey(hex), all)
                .with_name(name)
                .with_pickable(false),
        );
    }
}
