//! The river: one surface of real water from the tube to the rose, and what it runs in: a bed between
//! banks on the hill, a gutter on arches or in the air.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::{UNDER, Way};
use crate::links::meshkit::{Batch, add_batch};
use crate::zone::{BuildCtx, BuildResult};

/// Metres between two sections of the water, and of what it runs in.
const SECTION: f32 = 2.0;
/// How far the water goes under its banks.
const TUCKED: f32 = 0.35;
/// Metres between two piers of the arches.
const PIERS: f32 = 13.0;

/// How the water looks. It has no colour of its own to speak of: what is gold in it is the sky.
fn surface(flow: f32) -> WaterSurface {
    WaterSurface::stream(Vec2::new(0.0, flow))
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(-0.25, 1.0), 3.4, 0.5).with_strength(0.42),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(0.6, 1.0), 1.3, 0.35).with_strength(0.30),
        )
        .with_colors_hex(0xd8b48a, 0x3a1c2a)
        .with_clarity(1.6)
        .with_reflectivity(0.16)
        .with_roughness(0.12)
        .with_distortion(0.5)
        .with_shore_softness(0.12)
}

/// The course of the water from the mouth of the tube to the rose.
fn course(way: &Way) -> WaterCourse {
    let (from, to) = (way.stops.mouth - 0.3, way.stops.rose + 0.2);
    let count = ((to - from) / SECTION).ceil() as usize;
    WaterCourse::new((0..=count).map(|k| {
        let s = from + (to - from) * k as f32 / count as f32;
        let (middle, _, right) = way.water(s);
        WaterSection {
            middle,
            right: right * (way.half(s) + TUCKED),
            along: s,
        }
    }))
}

/// What the river runs in, right across from the outside of one bank to that of the other: metres from
/// the edge of the water (`true`) or shares of half its width, and metres over the water. First on the
/// hill, then in the air.
const ACROSS: [(bool, f32, f32, f32, f32); 6] = [
    (false, 0.0, -1.10, 0.0, -0.55),
    (false, 0.72, -0.80, 0.72, -0.55),
    (true, 0.0, 0.0, 0.0, 0.02),
    (true, 1.0, 0.42, 0.10, 0.16),
    (true, 3.6, 0.38, 0.30, 0.16),
    (true, 9.5, -2.20, 0.34, -0.95),
];

fn bed(way: &Way) -> Vec<MeshData> {
    let stops = &way.stops;
    let row = |s: f32| -> Vec<(Vec3, f32)> {
        let (at, _, right) = way.water(s);
        let (half, hill) = (way.half(s), way.grounded(s));
        let side = |sign: f32| {
            ACROSS
                .iter()
                .map(move |&(edge, on, over, on_air, over_air)| {
                    let aside = if edge {
                        half + on * hill + on_air * (1.0 - hill)
                    } else {
                        half * on
                    };
                    let over = over * hill + over_air * (1.0 - hill);
                    (at + right * (sign * aside) + Vec3::Y * over, sign * aside)
                })
        };
        let left: Vec<_> = side(-1.0).skip(1).collect();
        left.into_iter().rev().chain(side(1.0)).collect()
    };
    let mut meshes = Vec::new();
    let from = stops.mouth - 0.6;
    let rows = ((stops.rose - from) / SECTION).ceil() as usize;
    let wide = 2 * ACROSS.len() - 1;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..rows {
        let (a, b) = (
            from + (stops.rose - from) * k as f32 / rows as f32,
            from + (stops.rose - from) * (k + 1) as f32 / rows as f32,
        );
        let (near, far) = (row(a), row(b));
        if mesh.vertices.len() + 4 * wide > 60_000 {
            meshes.push(std::mem::replace(
                &mut mesh,
                MeshData::new(Vec::new(), Vec::new()),
            ));
        }
        for i in 0..wide {
            // The last strip is its underside.
            let j = (i + 1) % wide;
            let corners = [(near[i], a), (near[j], a), (far[j], b), (far[i], b)];
            let normal = (near[j].0 - near[i].0)
                .cross(far[i].0 - near[i].0)
                .normalize_or(Vec3::Y);
            let first = mesh.vertices.len() as u16;
            for ((at, aside), s) in corners {
                mesh.vertices
                    .push(Vertex::new(at.to_array(), normal.to_array(), [aside, s]));
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|n: u16| first + n));
        }
    }
    meshes.push(mesh);
    meshes
}

/// Arches under it where it stands on neither the hill nor nothing at all.
fn arches(way: &Way, ground: impl Fn(f32, f32) -> f32) -> Batch {
    let mut piers = Batch::new();
    let stops = &way.stops;
    let mut s = stops.mouth + 6.0;
    while s < stops.nave.0 - 34.0 {
        let inside = (stops.dome.0 - 3.0..stops.dome.1 + 3.0).contains(&s);
        if !inside {
            let (at, _, right) = way.water(s);
            let half = way.half(s);
            for side in [-1.0, 1.0] {
                let top = at + right * (side * half * 0.8) - Vec3::Y * 0.8;
                let foot = at + right * (side * (half * 0.8 + 1.6));
                let foot = foot.with_y(ground(foot.x, foot.z) - 0.5);
                piers.beam(foot, top, 0.7, 0.7);
            }
        }
        s += PIERS;
    }
    piers
}

/// Lays the river, and what it runs in.
pub fn lay(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    way: &Way,
    ground: impl Fn(f32, f32) -> f32,
) -> BuildResult<()> {
    scene.add_water(
        Water::along(course(way))
            .with_name("again-river")
            .with_surface(surface(2.2)),
    );
    let moss = ctx
        .material(scene, "rock_moss", 3.2)?
        .with_double_sided(true);
    let stone = ctx.material(scene, "stone_wall", 5.0)?;
    for mesh in bed(way) {
        scene.add(Mesh::new(Geometry::custom(mesh), moss).with_name("again-bed"));
    }
    add_batch(scene, arches(way, ground), stone, "again-arches", true);
    Ok(())
}

const _: () = assert!(UNDER < 0.85, "the water is over the floor of the tube");

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// The water reaches under both banks all the way, faces up, and never folds over itself in a bend.
    #[test]
    fn the_water_stays_between_its_banks() {
        let way = way();
        let course = course(way);
        println!("{} sections of water", course.sections().len());
        for pair in course.sections().windows(2) {
            let (a, b) = (pair[0], pair[1]);
            let out = a.right.length() - way.half(a.along);
            assert!((out - TUCKED).abs() < 0.01, "{out} m at {}", a.along);
            let on = b.middle - a.middle;
            for side in [-1.0, 1.0] {
                let edge = (b.middle + b.right * side) - (a.middle + a.right * side);
                assert!(edge.dot(on) > 0.0, "the bank folds at {}", a.along);
            }
            assert!(a.right.cross(on).y > 0.0, "upside down at {}", a.along);
        }
    }
}
