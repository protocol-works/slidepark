//! The valley the river goes down to the sea: a hillside in terraces with grass and flowers, a few palms,
//! and mushrooms of every size. The largest stand at the river's edge, and it goes by under their caps. The
//! nearer the sea, the fewer there are of anything.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use super::caps::{Kind, glow, grow};
use super::course::{Way, along};
use super::palms;
use crate::links::hill::{Hour, Sprig, Sprout, sow};
use crate::links::meshkit::{fbm, hash1, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// From west to east and from north to south, and metres between two points of it near by.
const BOUNDS: (f32, f32, f32, f32) = (-420.0, 440.0, -420.0, 640.0);
const CELL: f32 = 2.5;
/// How much further apart they are far away.
const WIDER: f32 = 6.0;
/// Where the close-meshed part of it begins, and where that ends.
const CORE: [(f32, f32); 2] = [(-135.0, 95.0), (-190.0, 200.0)];

/// Where the middle of the valley is, from west to east.
const MIDST: f32 = -17.0;

/// How far the ground is under the water at the river's edge.
const UNDER: f32 = 1.25;
/// How far the hill is under the river away from it: the river runs on a dam of its own.
const DAM: f32 = 6.0;
/// How high one terrace is over the next.
const STEP: f32 = 3.2;
/// How far the channel reaches past the water.
const RIM: f32 = 1.5;

/// A place on the river: its middle on the water, and half its width.
type Bank = (Vec3, f32);

/// The ground, for whoever stands something on it.
pub struct Ground {
    /// The river about every metre, further and further down the valley.
    river: Vec<Bank>,
    /// How high the hill is by metres down the valley.
    falls: Vec<(f32, f32)>,
    /// How far down the valley the hills come to their end, and how high the sea is there.
    shore: f32,
    sea: f32,
}

impl Ground {
    pub fn new(way: &Way) -> Self {
        let river: Vec<Bank> = (0..=way.rail.length() as u32)
            .map(|k| {
                let s = k as f32;
                (way.water(s).0, way.half(s))
            })
            .collect();
        let (start, sea) = (way.water(0.0).0, way.water(way.stops.sea).0);
        let mut falls = vec![(start.z - 260.0, start.y + 46.0)];
        falls.extend(
            (river.iter())
                .step_by(12)
                .take_while(|(at, _)| at.z < sea.z - 60.0)
                .map(|(at, _)| (at.z, at.y - DAM)),
        );
        // There the land ends.
        falls.push((sea.z - 10.0, sea.y - 7.0));
        falls.push((sea.z + 500.0, sea.y - 30.0));
        Self {
            river,
            falls,
            shore: sea.z - 30.0,
            sea: sea.y,
        }
    }

    /// How far `(x, z)` is from the edge of the river, and how high that is.
    fn river(&self, x: f32, z: f32) -> (f32, f32) {
        /// Further away than this nobody asks how far.
        const REACH: f32 = 62.0;
        let first = self.river.partition_point(|(at, _)| at.z < z - REACH);
        let last = self.river.partition_point(|(at, _)| at.z < z + REACH);
        (self.river[first..last].iter())
            .map(|(at, half)| ((at.x - x).hypot(at.z - z) - half, at.y))
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .unwrap_or((REACH, 0.0))
    }

    /// How far `(x, z)` is from the river.
    pub fn off(&self, x: f32, z: f32) -> f32 {
        self.river(x, z).0
    }

    /// How much still grows at `(x, z)`: all of it up in the valley, and next to nothing by the sea.
    fn lives(&self, x: f32, z: f32) -> f32 {
        let dry = smooth(1.0, 3.0, self.height(x, z) - self.sea);
        smooth(self.shore + 10.0, self.shore - 160.0, z).max(0.12) * dry
    }

    /// Its height at `(x, z)`.
    pub fn height(&self, x: f32, z: f32) -> f32 {
        // Hills on both sides of the valley.
        let aside = (x - MIDST).abs();
        let sides = 46.0 * smooth(95.0, 330.0, aside) + 7.0 * smooth(45.0, 95.0, aside);
        let rough = 9.0 * fbm(x / 70.0, z / 70.0, 903) + 0.9 * fbm(x / 13.0, z / 13.0, 904);
        let land = smooth(self.shore + 150.0, self.shore - 50.0, z + 1.6 * rough);
        let hill = along(&self.falls, z) + (sides + rough) * land;
        let (off, level) = self.river(x, z);
        // Somebody once laid terraces here, in some places better than in others.
        let rows = hill / STEP;
        let laid = STEP * (rows.floor() + smooth(0.66, 0.98, rows - rows.floor()));
        let there = smooth(-0.22, 0.0, fbm(x / 85.0, z / 85.0, 905)) * smooth(6.0, 20.0, off);
        let high = hill + (laid - hill) * there;
        high + (level - UNDER - high) * smooth(30.0, 3.5, off)
    }
}

/// The lines of its mesh from `low` to `high`, close together in `core`.
fn lines((low, high): (f32, f32), core: (f32, f32)) -> Vec<f32> {
    let wide = CELL * WIDER;
    let mut lines = Vec::new();
    // They meet the first of the close ones.
    let mut at = core.0 - ((core.0 - low) / wide).floor() * wide;
    while at < high {
        lines.push(at);
        at += if (core.0 - 0.01..core.1).contains(&at) {
            CELL
        } else {
            wide
        };
    }
    lines
}

/// The hill in one piece.
pub fn hill(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ground: &Ground) -> BuildResult<()> {
    // As on the first lap: grass is matt, or it turns white against the sun.
    let mut grass = ctx
        .material(scene, "ground_meadow", 6.5)?
        .with_color_hex(0x9ed8a4)
        .with_hex_tiling(true);
    grass.roughness_map = None;
    grass.roughness = 1.0;
    scene.add(
        Mesh::new(Geometry::custom(shape(ground)), grass)
            .with_name("again-hill")
            .with_cast_shadow(false),
    );
    Ok(())
}

fn shape(ground: &Ground) -> MeshData {
    let (west, east, north, south) = BOUNDS;
    let (xs, zs) = (lines((west, east), CORE[0]), lines((north, south), CORE[1]));
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for z in &zs {
        for x in &xs {
            let (dx, dz) = (
                ground.height(x + 1.2, *z) - ground.height(x - 1.2, *z),
                ground.height(*x, z + 1.2) - ground.height(*x, z - 1.2),
            );
            let normal = Vec3::new(-dx, 2.4, -dz).normalize();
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
    mesh
}

/// The hill as it is drawn: straight between the points of its mesh near the ride.
fn drawn(ground: &Ground, x: f32, z: f32) -> f32 {
    let (west, north) = (CORE[0].0, CORE[1].0);
    let (i, k) = (((x - west) / CELL).floor(), ((z - north) / CELL).floor());
    let (x0, z0) = (west + i * CELL, north + k * CELL);
    let (u, v) = ((x - x0) / CELL, (z - z0) / CELL);
    let at = |i: f32, k: f32| ground.height(x0 + i * CELL, z0 + k * CELL);
    let (b, d) = (at(1.0, 0.0), at(0.0, 1.0));
    if u + v < 1.0 {
        let a = at(0.0, 0.0);
        a + (b - a) * u + (d - a) * v
    } else {
        let c = at(1.0, 1.0);
        c + (d - c) * (1.0 - u) + (b - c) * (1.0 - v)
    }
}

/// Somewhere in the close-meshed part of it, the `k`th try of `seed`.
fn somewhere(k: u32, seed: u32) -> (f32, f32) {
    let within =
        |(from, to): (f32, f32), seed: u32| from + 4.0 + (to - from - 8.0) * hash1(k, seed);
    (within(CORE[0], seed), within(CORE[1], seed + 1))
}

/// Grass and flowers: thick along the channel, and in beds on the terraces.
pub fn turf(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    ground: &Ground,
) -> BuildResult<()> {
    let mut sprigs = Vec::new();
    for k in 0..46_000_u32 {
        let (x, z) = somewhere(k, 931);
        let off = ground.off(x, z);
        let bed = fbm(x / 26.0 + 9.0, z / 26.0, 953);
        let near = smooth(20.0, 2.0, off).powi(2);
        let thick = near.max(0.30 * smooth(0.02, 0.26, bed)) * ground.lives(x, z);
        if off < RIM + 0.9 || hash1(k, 933) > thick {
            continue;
        }
        let roll = hash1(k, 935);
        let what = match fbm(x / 34.0, z / 34.0, 934) {
            kind if kind > 0.06 && roll < 0.80 => Sprout::Flowers,
            kind if kind < -0.16 && roll < 0.65 => Sprout::Umbels,
            _ if roll < 0.5 => Sprout::Grass,
            _ => Sprout::Seeding,
        };
        // Beside the channel they are no higher than its rim: one looks over them.
        let below = smooth(-175.0, -140.0, z);
        let tall = 0.7 + 0.3 * below + (0.8 * hash1(k, 937) + 1.3 * smooth(5.0, 24.0, off)) * below;
        sprigs.push(Sprig {
            at: Vec3::new(x, drawn(ground, x, z) - 0.06, z),
            yaw: TAU * hash1(k, 936),
            size: tall,
            what,
        });
    }
    sow(scene, ctx, hour, &sprigs)
}

/// One of the great ones at the river's edge.
#[derive(Clone, Copy, Debug)]
struct Giant {
    kind: Kind,
    /// Where its foot is on the ground, and how high it is.
    at: Vec3,
    high: f32,
    /// Where along the river it stands.
    by: f32,
}

/// The great ones, on both sides in turn and further and further apart: their caps reach out over the
/// water.
fn giants(way: &Way, ground: &Ground) -> Vec<Giant> {
    let (from, to) = (way.stops.bends[0] + 40.0, way.stops.bends[4] + 14.0);
    let mut all = Vec::new();
    let mut s = from;
    let mut k = 0;
    while s < to {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let kind = [Kind::Fly, Kind::Gold, Kind::Fly, Kind::Ink, Kind::Gold][k as usize % 5];
        let high = 12.5 + 9.0 * hash1(k, 981) + if kind == Kind::Ink { 7.0 } else { 0.0 };
        let (at, _, right) = way.water(s);
        let aside = way.half(s) + RIM + kind.foot() * high + 0.5 + 1.6 * hash1(k, 982);
        let foot = at + right * (side * aside);
        all.push(Giant {
            kind,
            at: foot.with_y(drawn(ground, foot.x, foot.z) - 0.4),
            high,
            by: s,
        });
        s += 13.0 + 30.0 * smooth(from, to, s) + 5.0 * hash1(k, 983);
        k += 1;
    }
    all
}

/// The number of the first of the great ones.
const GREAT: u32 = 7000;

/// The light in the gills of the great ones, which goes out one by one.
pub struct Lights {
    /// For each its mesh, which one it is there, its colour, and from where on the river it is out.
    all: Vec<(NodeId, usize, Vec3, f32)>,
}

impl Lights {
    /// For a rider at `s`.
    pub fn show(&self, scene: &mut Scene, s: f32) {
        for (node, slot, color, out) in &self.all {
            // It takes three seconds or four.
            let lit = 0.03 + 0.97 * smooth(*out, *out - 42.0, s);
            if let Some(mesh) = scene.instanced_mesh_mut(*node) {
                mesh.set_color_at(*slot, (*color * lit).to_array());
            }
        }
    }
}

/// Mushrooms, from as high as a knee to as high as a house.
///
/// Returns the light of the great ones, which have the numbers from [`GREAT`] on.
pub fn mushrooms(scene: &mut Scene, way: &Way, ground: &Ground) -> Lights {
    let mut places: [[Vec<Mat4>; 4]; 2] = Default::default();
    let mut plant = |kind: Kind, at: Vec3, high: f32, k: u32| {
        let lean = Quat::from_rotation_z(0.12 * (hash1(k, 915) - 0.5))
            * Quat::from_rotation_y(TAU * hash1(k, 916));
        let place = Mat4::from_scale_rotation_translation(Vec3::splat(high), lean, at);
        let great = usize::from((GREAT..GREAT + 100).contains(&k));
        places[great][kind as usize].push(place);
        place
    };
    let mut gills: [Vec<Mat4>; 3] = Default::default();
    let mut lights = Vec::new();
    // Whether a cap that is `wide` stays off the river there.
    let free = |x: f32, z: f32, wide: f32| ground.off(x, z) > wide + RIM + 0.4;
    let giants = giants(way, ground);
    for (n, giant) in giants.iter().enumerate() {
        let n = n as u32;
        let place = plant(giant.kind, giant.at, giant.high, GREAT + n);
        // The first three stay as they are; each of the others is out by the time one has come to it.
        let out = if n < 3 { 1.0e5 } else { giant.by - 4.0 };
        lights.push((giant.kind, gills[giant.kind as usize].len(), out));
        gills[giant.kind as usize].push(place);
        // Its young ones stand round it.
        for j in 0..7_u32 {
            let k = 8000 + n * 16 + j;
            let a = TAU * (j as f32 + 0.7 * hash1(k, 984)) / 7.0;
            let high = giant.high * (0.10 + 0.42 * hash1(k, 985).powi(2));
            let out = giant.high * (0.20 + 0.34 * hash1(k, 986));
            let (x, z) = (giant.at.x + out * a.cos(), giant.at.z + out * a.sin());
            if free(x, z, giant.kind.wide() * high) {
                plant(
                    giant.kind,
                    Vec3::new(x, drawn(ground, x, z) - 0.15, z),
                    high,
                    k,
                );
            }
        }
    }
    // Groups of them up the hill on both sides, each of one kind.
    let mut groups = 0;
    for n in 0..400_u32 {
        let (x, z) = somewhere(n, 911);
        // Nothing stands between the mouth of the tube and the first look down the valley.
        let sight = z < -95.0 && (x - 0.2 * MIDST).abs() < 34.0;
        if sight || hash1(n, 990) > ground.lives(x, z) {
            continue;
        }
        let kind = [Kind::Fly, Kind::Ink, Kind::Gold, Kind::Ink][(hash1(n, 919) * 3.99) as usize];
        let tall = 5.0 + 15.0 * hash1(n, 913).powi(2);
        let near = (giants.iter()).any(|giant| {
            Vec2::new(giant.at.x - x, giant.at.z - z).length() < 0.5 * (giant.high + tall)
        });
        if near || !free(x, z, 1.1 * kind.wide() * tall + 5.0) {
            continue;
        }
        for j in 0..5_u32 {
            let k = n * 8 + j;
            let a = TAU * hash1(k, 987);
            let (high, out) = match j {
                0 => (tall, 0.0),
                _ => (
                    tall * (0.18 + 0.45 * hash1(k, 988)),
                    tall * (0.3 + 0.3 * hash1(k, 989)),
                ),
            };
            let (x, z) = (x + out * a.cos(), z + out * a.sin());
            if free(x, z, kind.wide() * high) {
                plant(kind, Vec3::new(x, drawn(ground, x, z) - 0.2, z), high, k);
            }
        }
        groups += 1;
        if groups == 30 {
            break;
        }
    }
    // Rings of small ones near the river.
    for n in 0..90_u32 {
        let (x, z) = somewhere(n, 941);
        let round = 1.6 + 2.0 * hash1(n, 943);
        if hash1(n, 946) > ground.lives(x, z) || ground.off(x, z) > 18.0 || !free(x, z, round + 0.8)
        {
            continue;
        }
        let count = (round * 3.6) as u32;
        for j in 0..count {
            let k = 5000 + n * 40 + j;
            let a = (j as f32 + 0.6 * hash1(k, 944)) / count as f32 * TAU;
            let (px, pz) = (x + round * a.cos(), z + round * a.sin());
            let at = Vec3::new(px, drawn(ground, px, pz) - 0.05, pz);
            plant(Kind::Bonnet, at, 0.8 + 1.4 * hash1(k, 945), k);
        }
    }
    let [small, great] = places;
    grow(scene, small, false);
    grow(scene, great, true);
    let nodes = glow(scene, gills);
    let all = (lights.into_iter())
        .map(|(kind, slot, out)| (nodes[kind as usize], slot, kind.light(), out))
        .collect();
    Lights { all }
}

/// A few palms on the terraces.
pub fn trees(scene: &mut Scene, ctx: &mut BuildCtx<'_>, ground: &Ground) -> BuildResult<()> {
    let mut places = Vec::new();
    for k in 0..200_u32 {
        let (x, z) = somewhere(k, 961);
        let off = ground.off(x, z);
        if !(9.0..46.0).contains(&off) || hash1(k, 965) > ground.lives(x, z) {
            continue;
        }
        let size = 0.75 + 0.5 * hash1(k, 963);
        places.push(Mat4::from_scale_rotation_translation(
            Vec3::splat(size),
            Quat::from_rotation_y(TAU * hash1(k, 964)),
            Vec3::new(x, drawn(ground, x, z) - 0.3, z),
        ));
        if places.len() == 22 {
            break;
        }
    }
    palms::plant(scene, ctx, places)
}

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// One goes by close under them, and into none of them.
    #[test]
    fn the_way_through_is_clear() {
        let way = way();
        let ground = Ground::new(way);
        let giants = giants(way, &ground);
        let mut over = 0;
        for giant in &giants {
            let mut covered = false;
            for s in 0..way.rail.length() as u32 {
                let eye = way.rail.position(s as f32) + Vec3::Y * 0.27;
                let off = (eye - giant.at).with_y(0.0).length();
                assert!(
                    off > giant.kind.foot() * giant.high + 3.0,
                    "{giant:?} at {s}"
                );
                if off < giant.kind.wide() * giant.high {
                    let hem = giant.at.y + giant.kind.hem() * giant.high;
                    assert!(hem > eye.y + 2.6, "{giant:?} at {s}: {}", hem - eye.y);
                    covered = true;
                }
            }
            over += u32::from(covered);
        }
        println!("{} great ones, {over} of them over the river", giants.len());
        assert!(giants.len() > 6 && over > 3, "{over} of {}", giants.len());
        // Fewer and fewer.
        let apart: Vec<f32> = giants.windows(2).map(|g| g[1].by - g[0].by).collect();
        assert!(apart[apart.len() - 1] > 1.7 * apart[0], "{apart:?}");
    }

    /// The river is never under the ground, and the hill is one mesh.
    #[test]
    fn the_ground_keeps_under_the_river() {
        let way = way();
        let ground = Ground::new(way);
        let mesh = shape(&ground);
        println!("{} points of the hill", mesh.vertices.len());
        assert!(mesh.vertices.len() < 65_000, "{}", mesh.vertices.len());
        let mut s = way.stops.mouth;
        while s < way.stops.sea {
            let (at, _, right) = way.water(s);
            for aside in [-1.0, -0.5, 0.0, 0.5, 1.0] {
                let p = at + right * (aside * (way.half(s) + 1.2));
                let over = drawn(&ground, p.x, p.z) - at.y;
                assert!(over < -0.75, "{over} m at {s}, {aside}");
            }
            s += 2.0;
        }
    }
}
