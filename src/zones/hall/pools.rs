//! Water that stands: the puddles, the basin with its light on the ceiling, and, at the second
//! visit, the film of it all over the floor.

use relic::prelude::*;

use super::ceiling::height;
use super::geo::{Point, Sheets};
use super::shell::{BASIN, COLUMN, COLUMNS, WATER};
use super::wet::{CAUSTIC, PUDDLE, pool, shader};
use super::{BACK, HALF_X, NEAR, panes};
use crate::interact::kit::{self, plain};

/// How many puddles there always are.
pub(super) const PUDDLES: usize = 5;
/// How high the water stands on the floor at the second visit.
pub(super) const FLOOD: f32 = 0.024;

/// Puddles that are always there, the basin's water, and its light on the ceiling. Returns the
/// nodes of the puddles, which dry up when the hall is new, of the light, and of the water.
pub(super) fn build(scene: &mut Scene) -> ([NodeId; PUDDLES], Vec<NodeId>, NodeId) {
    const PLACES: [(f32, f32, f32, f32); PUDDLES] = [
        (-7.3, 1.5, 3.4, 2.2),
        // Where the water of whoever arrives runs to.
        (0.9, -0.55, 6.6, 2.7),
        (-12.1, -0.5, 2.2, 1.7),
        (-1.7, 5.5, 2.3, 1.2),
        (-2.7, 1.35, 3.6, 2.1),
    ];
    let puddles = std::array::from_fn(|k| {
        let (x, z, w, d) = PLACES[k];
        let mesh = pool(Vec3::new(x, 0.0065, z), Vec2::new(w, d));
        let wet = shader(PUDDLE)
            .with_uniform(0, [0.8, 1.3 + k as f32 * 2.9, 0.12, 1.0])
            .transparent();
        scene.add(
            Mesh::from_shader(Geometry::custom(mesh), wet)
                .with_name("hall-puddle")
                .with_cast_shadow(false),
        )
    });

    let (lo, hi) = BASIN;
    let size = hi - lo;
    let middle = (lo + hi) * 0.5;
    let still = WaterSurface::lake()
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(1.0, 0.3), 1.6, 0.04).with_strength(0.2),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(-0.4, 1.0), 0.6, 0.03).with_strength(0.14),
        )
        .with_distortion(0.3)
        .with_colors_hex(0x9cc4c0, 0x27423f)
        .with_clarity(0.85)
        .with_shore_softness(0.02)
        .with_reflectivity(0.5)
        .with_roughness(0.03)
        .with_planar_reflection(true)
        .with_resolution_scale(0.5)
        .with_max_draw_distance(30.0)
        .with_cache_motion_threshold(0.015, 0.008)
        .with_redraw_interval(2)
        // The surface takes every sun for one that reaches it, and none does.
        .with_caustics(0.03)
        .with_shoreline_foam(0.0)
        .with_ripples_sim(true)
        .with_ripple_damping(0.972);
    let basin = scene.add_water(
        Water::new(size.x, size.y)
            .with_name("hall-water")
            .with_position(Vec3::new(middle.x, WATER, middle.y))
            .with_surface(still),
    );

    let mut above = Sheets::new();
    let rows: Vec<Vec<Point>> = (0..=14)
        .map(|r| {
            (0..=20)
                .map(|c| {
                    let uv = Vec2::new(c as f32 / 20.0, r as f32 / 14.0);
                    let p = lo - 0.5 + (size + 0.8) * uv;
                    let p = Vec2::new(p.x.min(13.95), p.y);
                    (Vec3::new(p.x, height(p) - 0.03, p.y), uv)
                })
                .collect()
        })
        .collect();
    above.whole(&rows, false);
    let light = shader(CAUSTIC)
        .with_uniform(0, [0.75, 0.95, 0.9, 0.05])
        .with_uniform(1, [1.0, 1.0, 0.0, 0.0])
        .additive();
    let mut lights = Vec::new();
    for mesh in above.finish() {
        lights.push(
            scene.add(
                Mesh::from_shader(Geometry::custom(mesh), light.clone())
                    .with_name("hall-caustic")
                    .with_cast_shadow(false),
            ),
        );
    }
    (puddles, lights, basin)
}

/// The water all over the floor, in which the whole room stands on its head. It takes the place of
/// the basin's, so that there is only ever one mirror.
pub(super) fn flood(scene: &mut Scene) -> NodeId {
    let layer = |way: Vec2, long: f32, pace: f32, strength: f32| {
        WaveLayer::new(way, long, pace).with_strength(strength)
    };
    let film = WaterSurface::lake()
        .with_layer(0, layer(Vec2::new(0.8, 0.5), 2.3, 0.05, 0.1))
        .with_layer(1, layer(Vec2::new(-0.5, 1.0), 0.8, 0.035, 0.06))
        .with_distortion(0.22)
        .with_colors_hex(0x9fb2ac, 0x33443f)
        .with_clarity(0.9)
        .with_shore_softness(0.012)
        .with_reflectivity(0.7)
        .with_roughness(0.02)
        .with_planar_reflection(true)
        .with_resolution_scale(0.5)
        .with_max_draw_distance(30.0)
        .with_cache_motion_threshold(0.015, 0.008)
        .with_redraw_interval(2)
        .with_caustics(0.05)
        .with_shoreline_foam(0.0)
        .with_ripples_sim(true)
        .with_ripple_damping(0.965);
    let node = scene.add_water(
        Water::new(2.0 * HALF_X, NEAR - BACK)
            .with_name("hall-flood")
            .with_position(Vec3::new(0.0, FLOOD, (NEAR + BACK) * 0.5))
            .with_surface(film),
    );
    scene.set_visible(node, false);
    node
}

/// What the hall is full of at the third visit, as the Cistern has it: one real surface under the
/// ceiling, still and dark, with a rim wherever it meets something that stands in it.
#[derive(Clone, Debug)]
pub(super) struct Brim {
    surface: NodeId,
    rim: NodeId,
    /// The basin's, which has no surface while it lies under this one.
    basin: NodeId,
    /// What only this mirror can see: it looks down on it.
    below: Vec<NodeId>,
    /// Whether the mirrors show those.
    mirrored: bool,
}

/// The ground and what is behind the mouths. No other mirror shows them, see `thrift`.
const BELOW: [&str; 6] = [
    "hall-floor",
    "hall-grating",
    "hall-gully",
    "hall-line",
    "hall-coping",
    "bore-bend",
];

impl Brim {
    /// Adds it, out of sight; `basin` is the basin's water.
    pub fn build(scene: &mut Scene, basin: NodeId, level: f32) -> Self {
        let layer = |way: Vec2, long: f32, pace: f32, strength: f32| {
            WaveLayer::new(way, long, pace).with_strength(strength)
        };
        let look = WaterSurface::lake()
            .with_layer(0, layer(Vec2::new(0.8, 0.6), 2.1, 0.05, 0.6))
            .with_layer(1, layer(Vec2::new(-0.5, 0.9), 0.8, 0.045, 0.4))
            .with_distortion(0.16)
            .with_colors_hex(0x35766a, 0x123c36)
            .with_clarity(0.55)
            .with_shore_softness(0.04)
            .with_reflectivity(0.35)
            .with_roughness(0.02)
            .with_planar_reflection(true)
            .with_resolution_scale(0.6)
            .with_max_draw_distance(30.0)
            .with_cache_motion_threshold(0.015, 0.008)
            .with_redraw_interval(2)
            .with_caustics(0.0)
            .with_shoreline_foam(0.0)
            .with_ripples_sim(true)
            .with_ripple_damping(0.972);
        let at = Vec3::new(0.0, level, (NEAR + BACK) * 0.5);
        let over = Quat::from_rotation_x(std::f32::consts::PI);
        let surface = scene.add_water(
            Water::new(2.0 * HALF_X, NEAR - BACK)
                .with_name("hall-brim")
                .with_transform(Transform::from_translation(at).with_rotation(over))
                .with_surface(look),
        );
        let mut edge = Sheets::new();
        meniscus(&mut edge, level);
        let wet = plain(0x1d3d37, 0.06, 0.0).with_clearcoat(1.0, 0.03);
        let mesh = edge.finish().into_iter().next();
        let mesh = mesh.unwrap_or(MeshData::new(Vec::new(), Vec::new()));
        let rim = scene.add(
            Mesh::new(Geometry::custom(mesh), wet.with_double_sided(true))
                .with_name("hall-brim-edge")
                .with_cast_shadow(false),
        );
        let mut brim = Self {
            surface,
            rim,
            basin,
            below: kit::find_all(scene, |name| BELOW.contains(&name)),
            mirrored: true,
        };
        brim.show(scene, false);
        brim
    }

    /// There is only ever one mirror: this surface, or the basin's.
    pub fn show(&mut self, scene: &mut Scene, full: bool) {
        scene.set_visible(self.surface, full);
        scene.set_visible(self.rim, full);
        scene.set_visible(self.basin, !full);
        if self.mirrored != full {
            self.mirrored = full;
            for &node in &self.below {
                if let Some(mesh) = scene.mesh_mut(node) {
                    mesh.reflect_in_mirrors = full;
                }
            }
        }
    }
}

/// Where the surface at `level` climbs what it touches: a hollow fillet round the walls and the
/// columns, seen from below.
fn meniscus(to: &mut Sheets, level: f32) {
    const REACH: f32 = 0.034;
    let mut strip = |a: Vec3, b: Vec3, out: Vec3| {
        let rows: Vec<Vec<Point>> = (0..=4)
            .map(|k| {
                let t = k as f32 / 4.0;
                // Steep at the wall, level where it joins the rest.
                let off = out * (REACH * t * t + 0.002) + Vec3::NEG_Y * (REACH * (1.0 - t).powi(2));
                vec![(a + off, Vec2::new(0.0, t)), (b + off, Vec2::new(1.0, t))]
            })
            .collect();
        to.whole(&rows, false);
    };
    let y = level - 0.001;
    let at = |x: f32, z: f32| Vec3::new(x, y, z);
    let (w, n, s) = (HALF_X - 0.004, BACK + 0.004, NEAR - 0.004);
    strip(at(-w, n), at(w, n), Vec3::Z);
    strip(at(-w, s), at(w, s), Vec3::NEG_Z);
    strip(at(w, n), at(w, s), Vec3::NEG_X);
    let mut from = BACK;
    for k in 0..panes::COUNT {
        let (a, b) = panes::span(k);
        strip(at(-w, from), at(-w, a), Vec3::X);
        from = b;
    }
    strip(at(-w, from), at(-w, NEAR), Vec3::X);
    let half = COLUMN * 0.5 + 0.002;
    for c in COLUMNS {
        for (out, along) in [
            (Vec3::X, Vec3::Z),
            (Vec3::NEG_X, Vec3::Z),
            (Vec3::Z, Vec3::X),
            (Vec3::NEG_Z, Vec3::X),
        ] {
            let middle = at(c.x, c.y) + out * half;
            strip(middle - along * half, middle + along * half, out);
        }
    }
}
