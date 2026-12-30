//! The river: one surface of real water from the tube to the sea, and the bed under it. What stands on
//! both sides of it is in `rim.rs`.

use relic::core::Vertex;
use relic::prelude::*;

use super::course::{UNDER, Way};
use super::rim;
use crate::links::meshkit::smooth;
use crate::zone::{BuildCtx, BuildResult};

/// Metres between two sections of the water, and of what it runs in.
const SECTION: f32 = 2.0;
/// Metres after which the pictures on it begin again: eight tiles of the stone, and many of the enamel.
const WRAPS: f32 = 32.0;
/// How fast it flows, metres a second.
const FLOW: f32 = 3.2;
/// How far the water goes into its rim.
const TUCKED: f32 = 0.22;

/// How the water looks: clear, quick, and with all the colours of the sky in it.
fn surface(flow: f32) -> WaterSurface {
    WaterSurface::stream(Vec2::new(0.0, flow))
        .with_layer(
            0,
            WaveLayer::new(Vec2::new(-0.35, 1.0), 2.6, 0.7).with_strength(0.75),
        )
        .with_layer(
            1,
            WaveLayer::new(Vec2::new(0.7, 1.0), 1.0, 0.5).with_strength(0.50),
        )
        .with_colors_hex(0xbfe6df, 0x1d5570)
        .with_clarity(1.3)
        .with_reflectivity(0.35)
        .with_roughness(0.10)
        .with_distortion(0.6)
        .with_shore_softness(0.05)
        .with_shoreline_foam(0.42)
        // Its glitter and its rims flicker otherwise.
        .with_taa_reactivity(0.0)
}

/// How far the water at `s` is under where it would be: the sea comes into the channel while there is still a rim on
/// both sides of that, so that nowhere there is an end of the river to be seen.
pub fn dips(way: &Way, s: f32) -> f32 {
    0.3 * smooth(way.stops.sea - 46.0, way.stops.sea - 24.0, s)
}

/// The water from the mouth of the tube to the sea, piece by piece.
pub fn sections(way: &Way) -> impl Iterator<Item = WaterSection> + '_ {
    let (from, to) = (way.stops.mouth - 0.3, way.stops.sea + 0.2);
    let count = ((to - from) / SECTION).ceil() as usize;
    (0..=count).map(move |k| {
        let s = from + (to - from) * k as f32 / count as f32;
        let (middle, _, right) = way.water(s);
        WaterSection {
            // At its end it goes down into the sea, and has no edge there.
            middle: middle - Vec3::Y * dips(way, s),
            right: right * (way.half(s) + TUCKED),
            along: s,
        }
    })
}

/// Its bed from the middle outwards, and back below it to the middle: shares of half its width and metres
/// on from there, and metres over the water.
const BED: [(f32, f32, f32); 4] = [
    (0.0, 0.0, -1.10),
    (0.55, 0.0, -1.00),
    (0.90, 0.0, -0.50),
    (1.0, 0.24, 0.0),
];
const HULL: [(f32, f32, f32); 4] = [
    (1.0, 1.36, -1.42),
    (0.92, 0.55, -1.78),
    (0.5, 0.0, -1.98),
    (0.0, 0.0, -2.04),
];

/// The meshes of a strip under the river all along it, through the places that `line` tells.
fn strip(way: &Way, line: &[(f32, f32, f32)], down: bool) -> MeshData {
    let stops = &way.stops;
    // It ends where the water over it is as deep as that nobody sees it.
    let (from, to) = (stops.mouth - 0.6, stops.sea - 8.0);
    let rows = ((to - from) / SECTION).ceil() as usize;
    let place = |s: f32| -> Vec<(Vec3, f32)> {
        let (at, _, right) = way.water(s);
        let half = way.half(s);
        let size = rim::grows(way, s);
        let side = |sign: f32| {
            line.iter().map(move |&(share, on, over)| {
                let aside = half * share + on * size;
                (
                    at + right * (sign * aside) + Vec3::Y * (over * size - rim::sinks(way, s)),
                    sign * aside,
                )
            })
        };
        let mut all: Vec<_> = side(-1.0).collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        let mut other: Vec<_> = side(1.0).collect();
        other.sort_by(|a, b| a.1.total_cmp(&b.1));
        all.extend(other.into_iter().skip(1));
        all
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for k in 0..rows {
        let at = |k: usize| from + (to - from) * k as f32 / rows as f32;
        let (a, b) = (at(k), at(k + 1));
        let (near, far) = (place(a), place(b));
        // Texture coordinates have eleven bits: they begin again after so many metres that the pictures
        // repeat.
        let start = (a / WRAPS).floor() * WRAPS;
        for i in 0..near.len() - 1 {
            let corners = [(near[i], a), (near[i + 1], a), (far[i + 1], b), (far[i], b)];
            let up = (near[i + 1].0 - near[i].0)
                .cross(far[i].0 - near[i].0)
                .normalize_or(Vec3::Y);
            let up = if (up.y < 0.0) == down { up } else { -up };
            let first = mesh.vertices.len() as u16;
            for ((at, aside), s) in corners {
                mesh.vertices.push(Vertex::new(
                    at.to_array(),
                    up.to_array(),
                    [aside, s - start],
                ));
            }
            mesh.indices
                .extend([0, 1, 2, 0, 2, 3].map(|n: u16| first + n));
        }
    }
    mesh
}

/// Has the river lose its colours: it is so far `pale`.
pub fn pale(scene: &mut Scene, river: NodeId, pale: f32) {
    if let Some(river) = scene.water_mut(river) {
        let own = surface(FLOW);
        let last = own.with_colors_hex(0xe2e4dc, 0x7c8a8b);
        let mix = |a: [f32; 3], b: [f32; 3]| Vec3::from(a).lerp(Vec3::from(b), pale).to_array();
        river.surface.shallow_color = mix(own.shallow_color, last.shallow_color);
        river.surface.deep_color = mix(own.deep_color, last.deep_color);
        river.surface.reflectivity = own.reflectivity * (1.0 - 0.75 * pale);
        river.surface.shoreline_foam = own.shoreline_foam * (1.0 - pale);
    }
}

/// Lays the river, and what it runs in.
pub fn lay(scene: &mut Scene, ctx: &mut BuildCtx<'_>, way: &Way) -> BuildResult<NodeId> {
    let river = scene.add_water(
        Water::along(WaterCourse::new(sections(way)))
            .with_name("again-river")
            .with_surface(surface(FLOW)),
    );
    // Pale stone without joints: at this speed they would flicker.
    let stone = (ctx.assets)
        .material(scene, "hotel", "marble", 4.0)?
        .with_color_hex(0xcfc2a4)
        .with_roughness(0.6)
        .with_normal_scale(0.4)
        .with_double_sided(true);
    let enamel = rim::enamel(scene);
    for (line, down, look) in [(BED, false, stone), (HULL, true, enamel)] {
        scene.add(
            Mesh::new(Geometry::custom(strip(way, &line, down)), look)
                .with_name("again-bed")
                .with_cast_shadow(false),
        );
    }
    Ok(river)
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
        let sections: Vec<WaterSection> = sections(way).collect();
        println!("{} sections of water", sections.len());
        for pair in sections.windows(2) {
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
