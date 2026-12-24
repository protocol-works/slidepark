//! The four buildings of the first lap at three times their size, as the river finds them: the
//! observatory, whose dome opens for it; the greenhouse, whose nave it runs down under palms of glass; the
//! cinema, where it crosses between projector and screen; and the depot, into which the tram goes home.
//!
//! They are those of `links/hill/`, whole: `shells/borrowed.rs` puts them up here and cuts the way through.
//! What the river needs of them inside is in `shells/dome.rs`, `house.rs` and `cinema.rs`;
//! `shells/caps.rs` has the mushrooms.

mod borrowed;
pub mod caps;
pub mod cinema;
mod dome;
mod house;

use std::f32::consts::PI;

use relic::prelude::*;

use super::course::Way;
use crate::links::hill::{Building, Hour};
use crate::links::meshkit::Batch;
use crate::zone::{BuildCtx, BuildResult};
use borrowed::{Hole, raise};
use cinema::Cinema;
use dome::Dome;
use house::House;

/// How many times as large as on the first lap.
pub const TIMES: f32 = 3.0;

/// Where a building stands: the middle of its floor, and half of what it covers.
#[derive(Clone, Copy, Debug)]
pub struct Site {
    pub at: Vec3,
    pub half: Vec2,
}

/// All of them.
#[derive(Clone, Copy, Debug)]
pub struct Sites {
    pub dome: Site,
    pub house: Site,
    pub cinema: Site,
    pub depot: Site,
}

/// Where the tram leaves the river for the depot: metres after the river has got as wide as it gets; how
/// far its rails lie from the middle of the river; and by what radius they turn away.
pub const TURNS: (f32, f32, f32) = (72.0, 11.5, 24.0);

/// Radius of the observatory's drum, how high it is, and the radius of the dome.
pub const DRUM: (f32, f32, f32) = (6.5 * TIMES, 9.52 * TIMES, 6.3 * TIMES);

/// The end of that bend, where the rails go straight on to the west, and the points along it, the rails as
/// high as the river's banks.
pub fn turn_off(way: &Way) -> (Vec3, Vec<Vec3>) {
    let (turns, aside, radius) = TURNS;
    let (at, on, right) = way.water(way.stops.wide + turns);
    let at = at + right * aside + Vec3::Y * 0.45;
    let middle = at + right * radius;
    let from = on.z.atan2(on.x);
    let points: Vec<Vec3> = (1..=12)
        .map(|k| {
            let a = from + (PI - from) * k as f32 / 12.0;
            middle - Vec3::new(-a.sin(), 0.0, a.cos()) * radius
        })
        .collect();
    (points[points.len() - 1], points)
}

/// `v` seen from above.
pub fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

impl Sites {
    pub fn new(way: &Way) -> Self {
        let stops = &way.stops;
        let mid = |(a, b): (f32, f32)| way.water(0.5 * (a + b)).0;
        let (end, _) = turn_off(way);
        let (house, cinema) = (mid(stops.nave), mid(stops.hall));
        Self {
            dome: Site {
                // The river runs over its floor.
                at: mid(stops.dome).with_y(way.water(stops.dome.1).0.y - 1.15 - DRUM.1),
                half: Vec2::splat(20.0),
            },
            house: Site {
                at: house - Vec3::Y * 1.95,
                half: Vec2::new(46.0, 25.0),
            },
            cinema: Site {
                at: cinema - Vec3::Y * 4.1 + Vec3::Z * 6.0,
                half: Vec2::new(23.0, 34.0),
            },
            depot: Site {
                at: end + Vec3::new(-12.0 - 60.0, -0.85, 0.0),
                half: Vec2::new(62.0, 22.0),
            },
        }
    }

    pub fn all(&self) -> [Site; 4] {
        [self.dome, self.house, self.cinema, self.depot]
    }
}

/// A box between two corners.
fn bx(batch: &mut Batch, at: Vec3, min: [f32; 3], max: [f32; 3]) {
    let (min, max) = (Vec3::from(min), Vec3::from(max));
    batch.cuboid(at + (min + max) * 0.5, (max - min) * 0.5, Quat::IDENTITY);
}

/// The buildings, and what moves in them.
pub struct Shells {
    dome: Dome,
    house: House,
    cinema: Cinema,
}

impl Shells {
    pub fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        (way, hour): (&Way, &Hour),
        sites: &Sites,
    ) -> BuildResult<Self> {
        let dome = Dome::new(scene, ctx, (way, hour), &sites.dome)?;
        let house = House::new(scene, ctx, (way, hour), &sites.house)?;
        let cinema = Cinema::new(scene, ctx, (way, hour), &sites.cinema)?;
        let depot = &sites.depot;
        let place =
            Mat4::from_scale_rotation_translation(Vec3::splat(TIMES), Quat::IDENTITY, depot.at);
        // The middle one of its three doors stands open for the tram.
        let gate = Hole::gate(depot.at, Vec3::X, (20.0, 120.0), 2.9, (0.16, 5.6));
        // Nothing of its yard stands on the rails or in the river.
        let (bank, _, right) = way.water(way.stops.wide + 60.0);
        let shore = Hole::between(vec![(bank + right * (TURNS.1 - 2.0), right)]);
        raise(scene, ctx, hour, Building::Depot, place, &[gate, shore])?;
        Ok(Self {
            dome,
            house,
            cinema,
        })
    }

    /// Moves what moves in them for a rider at `s`.
    pub fn show(&self, scene: &mut Scene, way: &Way, s: f32, rose: Vec3) {
        self.dome.show(scene, way, s);
        self.house.show(scene, way, s, rose);
        self.cinema.show(scene, way, s);
    }
}

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// The river and whoever is on it goes through every building without touching it.
    #[test]
    fn the_way_through_is_clear() {
        let way = way();
        let sites = Sites::new(way);
        let mut assets = crate::assets::Assets::new().with_max_texels(Some(8));
        let mut ctx = BuildCtx {
            assets: &mut assets,
            dir: "links",
        };
        let mut scene = crate::zone::blank_scene(0);
        let hour = super::super::sky::evening();
        let shells = Shells::new(&mut scene, &mut ctx, (way, &hour), &sites).expect("they stand");
        let near: Vec<(Vec3, Vec3, f32, f32)> = (0..(way.stops.rose / 1.5) as u32)
            .map(|k| k as f32 * 1.5)
            .filter(|s| *s > way.stops.mouth)
            .map(|s| {
                let (at, _, right) = way.water(s);
                (at, right, way.half(s), s)
            })
            .collect();
        let mut bad = std::collections::BTreeMap::new();
        // As it is before the dome has opened, and as the rider finds it.
        for s in [
            way.stops.dome.0 - 5.0,
            0.5 * (way.stops.dome.0 + way.stops.dome.1),
        ] {
            shells.show(&mut scene, way, s, Vec3::Z * 500.0);
            for entry in scene.meshes() {
                let mesh = entry.geometry.to_mesh_data();
                let world = scene.world_matrix(entry.node);
                let name = scene
                    .graph()
                    .node(entry.node)
                    .expect("a node")
                    .name
                    .to_string();
                if name == "again-projector" {
                    continue;
                }
                // All over its faces, a point every metre and a half.
                let points = mesh.indices.as_chunks::<3>().0.iter().flat_map(|tri| {
                    let [a, b, c] = tri.map(|i| {
                        world.transform_point3(Vec3::from(mesh.vertices[usize::from(i)].pos))
                    });
                    let longest = a.distance(b).max(b.distance(c)).max(c.distance(a));
                    let many = ((longest / 1.5).ceil() as u32).clamp(1, 60);
                    (0..=many).flat_map(move |i| {
                        (0..=many - i).map(move |j| {
                            a + (b - a) * (i as f32 / many as f32)
                                + (c - a) * (j as f32 / many as f32)
                        })
                    })
                });
                for p in points {
                    for (at, right, half, _) in &near {
                        let off = p - *at;
                        if off.length_squared() > 60.0 {
                            continue;
                        }
                        let aside = off.dot(*right).abs();
                        let ahead = off.dot(right.cross(Vec3::Y)).abs();
                        let clear = ahead > 0.8
                            || aside > (half + 0.1).max(1.2)
                            || !(-0.3..3.0).contains(&off.y);
                        if !clear {
                            let was: &mut (u32, String) = bad.entry(name.clone()).or_default();
                            was.0 += 1;
                            was.1 = format!("{p}: {aside} m aside, {} m up", off.y);
                        }
                    }
                }
            }
        }
        assert!(bad.is_empty(), "in the way: {bad:#?}");
    }
}
