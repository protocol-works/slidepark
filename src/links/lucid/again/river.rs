//! The river: real water in lengths of a few metres, each a flat piece that is tilted and turned the way
//! the river goes there, and what it runs in: a bed between banks on the hill, a gutter on arches or in
//! the air.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::{UNDER, Way};
use super::grey;
use crate::links::meshkit::{Batch, add_batch};

/// Metres of river in a piece of water where it bends, and where it does not.
const PIECE: (f32, f32) = (5.0, 11.0);
/// Metres between two sections of what it runs in.
const SECTION: f32 = 2.0;
/// How far the water goes under its banks.
const TUCKED: f32 = 0.35;
/// Metres between two piers of the arches.
const PIERS: f32 = 13.0;

/// How the water looks. It has no colour of its own to speak of: what is gold in it is the sky.
fn surface(flow: f32) -> WaterSurface {
    WaterSurface::stream(Vec2::new(0.0, -flow))
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(0.25, -1.0), 3.4, 0.5).with_strength(0.42),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.6, -1.0), 1.3, 0.35).with_strength(0.30),
        )
        .with_colors_hex(0x9fc0b0, 0x0c2a30)
        .with_clarity(1.6)
        .with_reflectivity(0.05)
        .with_roughness(0.16)
        .with_distortion(0.5)
        .with_shore_softness(0.12)
}

/// Pieces of water from the mouth of the tube to the rose, and the still one in its heart.
fn waters(scene: &mut Scene, way: &Way) -> Vec<NodeId> {
    let stops = &way.stops;
    let mut nodes = Vec::new();
    let mut from = stops.mouth - 0.3;
    while from < stops.rose {
        let bends = way.rail.turn(from + 4.0).abs() > 0.004;
        let to = (from + if bends { PIECE.0 } else { PIECE.1 }).min(stops.rose + 0.2);
        let (a, b) = (way.water(from).0, way.water(to).0);
        let on = (b - a).normalize_or(Vec3::Z);
        let right = on.cross(Vec3::Y).normalize_or(Vec3::X);
        let up = right.cross(on);
        let wide = 2.0 * (way.half(from).max(way.half(to)) + TUCKED);
        let turned = Quat::from_mat3(&relic::glam::Mat3::from_cols(right, up, -on));
        let water = Water::new(wide, a.distance(b) + if bends { 0.7 } else { 0.05 })
            .with_name("again-river")
            .with_transform(Transform::from_translation((a + b) * 0.5).with_rotation(turned))
            .with_surface(surface(2.2));
        nodes.push(scene.add_water(water));
        from = to;
    }
    nodes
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

/// The pool in the heart of the rose, from there to the mouth of the last tube: it alone mirrors what
/// stands round it.
fn still(scene: &mut Scene, way: &Way) -> NodeId {
    let stops = &way.stops;
    let middle = 0.5 * (stops.rose + stops.tail);
    let (at, _, _) = way.water(middle);
    let surface = WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(1.0, 0.3), 3.2, 0.05).with_strength(0.10),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.4, 1.0), 1.1, 0.03).with_strength(0.06),
        )
        .with_colors_hex(0xd8e4e0, 0x9fb4b8)
        .with_reflectivity(0.12)
        .with_roughness(0.05)
        .with_distortion(0.3)
        .with_planar_reflection(true)
        .with_resolution_scale(0.5);
    let node = scene.add_water(
        Water::new(110.0, 118.0)
            .with_name("again-still")
            .with_position(at + Vec3::Z * (59.0 - 0.5 * (stops.tail - stops.rose)))
            .with_surface(surface),
    );
    scene.set_visible(node, false);
    node
}

/// The river.
pub struct River {
    still: NodeId,
}

impl River {
    pub fn new(scene: &mut Scene, way: &Way, ground: impl Fn(f32, f32) -> f32) -> Self {
        waters(scene, way);
        for mesh in bed(way) {
            scene.add(
                Mesh::new(
                    Geometry::custom(mesh),
                    grey(0xa89c88).with_double_sided(true),
                )
                .with_name("again-bed"),
            );
        }
        add_batch(
            scene,
            arches(way, ground),
            grey(0x98928a),
            "again-arches",
            true,
        );
        Self {
            still: still(scene, way),
        }
    }

    /// The still water is there once one can see it.
    pub fn show(&self, scene: &mut Scene, way: &Way, s: f32) {
        scene.set_visible(self.still, s > way.stops.rose - 90.0);
    }
}

const _: () = assert!(UNDER < 0.85, "the water is over the floor of the tube");

#[cfg(test)]
mod tests {
    use super::super::course::way;
    use super::*;

    /// No piece of water stands out over the bank of a bend, and no gap is left between two.
    #[test]
    fn the_water_stays_between_its_banks() {
        let way = way();
        let mut scene = crate::zone::blank_scene(0);
        let nodes = waters(&mut scene, way);
        println!("{} pieces of water", nodes.len());
        for entry in scene.waters() {
            let world = scene.world_matrix(entry.node);
            for (x, z) in [(-0.5, -0.5), (0.5, -0.5), (-0.5, 0.5), (0.5, 0.5)] {
                let corner =
                    world.transform_point3(Vec3::new(x * entry.size.x, 0.0, z * entry.size.y));
                let near = (0..=(way.rail.length() * 2.0) as u32)
                    .map(|k| k as f32 * 0.5)
                    .min_by(|a, b| {
                        let far = |s: f32| way.water(s).0.distance_squared(corner);
                        far(*a).total_cmp(&far(*b))
                    })
                    .unwrap_or(0.0);
                let (at, _, right) = way.water(near);
                let out = (corner - at).dot(right).abs() - way.half(near);
                assert!(out < 0.95, "{out} m over the edge at {near}");
                assert!(out > -0.4, "{out} m short of it at {near}");
            }
        }
    }
}
