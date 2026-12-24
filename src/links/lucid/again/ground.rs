//! The hillside of the first lap, as it lies under the last ride: the same four terraces one below the
//! other and the same fall towards the sun, but further apart, as everything here is larger. The river
//! has dug itself in, and mushrooms stand on it as high as houses.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::{Way, along};
use super::shells::caps::grow;
use super::shells::{Sites, flat};
use crate::links::meshkit::{fbm, hash1, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// From west to east and from north to south, and metres between two points of it near by.
const BOUNDS: (f32, f32, f32, f32) = (-340.0, 500.0, -330.0, 700.0);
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
    /// Which way the river goes through the dome, as an angle in plan.
    dome_faces: f32,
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
            dome_faces: {
                let (_, on, _) = way.water(0.5 * (way.stops.dome.0 + way.stops.dome.1));
                on.z.atan2(on.x)
            },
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
        let sides = 34.0 * smooth(170.0, 420.0, (x - 80.0).abs());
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
pub fn hill(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ground: &Ground) -> BuildResult<()> {
    // As on the first lap: grass is matt, or it turns white against the sun.
    let mut grass = ctx
        .material(scene, "ground_meadow", 6.5)?
        .with_color_hex(0xb9d6a4)
        .with_hex_tiling(true);
    grass.roughness_map = None;
    grass.roughness = 1.0;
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
        lines(west, east, (-150.0, 290.0)),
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
        Mesh::new(Geometry::custom(mesh), grass)
            .with_name("again-hill")
            .with_cast_shadow(false),
    );
    Ok(())
}

/// Mushrooms, from as high as a man to as high as the dome: the largest by the river.
pub fn mushrooms(scene: &mut Scene, ground: &Ground) {
    let mut places = Vec::new();
    for k in 0..900_u32 {
        let (x, z) = (
            -160.0 + 470.0 * hash1(k, 911),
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
    // Those in the dome, round the telescope.
    let (radius, wall, _) = super::shells::DRUM;
    let base = ground.sites.dome.at + Vec3::Y * wall;
    for (around, out, high) in [
        (0.62_f32, 0.62, 12.5),
        (1.15, 0.52, 8.5),
        (1.75, 0.66, 14.0),
        (2.50, 0.60, 10.0),
        (3.85, 0.68, 9.0),
        (5.60, 0.64, 11.0),
        (5.05, 0.78, 6.0),
    ] {
        let a = ground.dome_faces + around;
        let at = base + Vec3::new(a.cos(), 0.0, a.sin()) * (radius * out);
        places.push((
            at,
            Quat::from_rotation_z(0.05) * Quat::from_rotation_y(a),
            high,
        ));
    }
    grow(
        scene,
        (places.iter())
            .map(|(at, lean, high)| {
                Mat4::from_scale_rotation_translation(Vec3::splat(*high), *lean, *at)
            })
            .collect(),
    );
}
