//! The house the beam goes through: a gilded horn, a hall of velvet, the wall with the lens and the
//! barrel behind it, all one sheet with the tubes at its ends.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::line::Line;
use super::super::sheet::{Side, Slice, sheet, stations};
use super::{HALF, LAPPED, LENS, LENS_HIGH, PIT, Show, TOP};
use crate::interact::kit::Parts;
use crate::links::meshkit::smooth;

/// Radius of what lines the tubes, and of the corners of the house.
const TUBE: f32 = 0.79;
const ROUND: f32 = (TOP - PIT) * 0.5;
/// Where the horn has opened, how far before the lens the back wall starts, and over how many metres
/// the barrel narrows.
const OPEN: f32 = 9.5;
const WALL: f32 = 1.6;
const BARREL: f32 = 7.5;

/// A cross-section: half the way round it, how much of a hall it is, `0.0..=1.0` from a circle to
/// flat floor and ceiling with round walls, and the height of its floor.
#[derive(Clone, Copy, Debug)]
struct Shape {
    wide: f32,
    hall: f32,
    low: f32,
}

fn shape(x: f32, glass: f32) -> Shape {
    let house = 2.0 * (HALF - ROUND) + PI * ROUND;
    let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
    // Out of the tube it opens slowly at first, like the bell of a horn.
    let bell = smooth(LAPPED - 0.5, OPEN, x);
    let open = bell * bell * (1.6 - 0.6 * bell);
    let back = smooth(glass - WALL, glass - 0.2, x);
    let barrel = smooth(glass + 0.4, glass + BARREL, x);
    let radius = mix(LENS + 0.12, TUBE, barrel);
    let middle = mix(LENS_HIGH, 0.0, barrel);
    Shape {
        wide: mix(mix(PI * TUBE, house, open), PI * radius, back),
        hall: open * (1.0 - back),
        low: mix(mix(-TUBE, PIT, open), middle - radius, back),
    }
}

/// How fast the way round turns up at `f` of it, as a share of half a turn.
fn turning(f: f32, hall: f32) -> f32 {
    let flat = HALF - ROUND;
    let house = 2.0 * flat + PI * ROUND;
    let (a, b) = (flat / house, 1.0 - flat / house);
    let soft = 0.012;
    let walls = (smooth(a - soft, a + soft, f) - smooth(b - soft, b + soft, f)) / (b - a);
    1.0 + (walls - 1.0) * hall
}

pub(super) fn build(
    scene: &mut Scene,
    line: &Line,
    show: Show,
    shared: &dyn Fn(&str) -> ShaderMaterial,
    nodes: &mut Vec<NodeId>,
) {
    let (long, glass) = (line.length(), show.glass());
    let wall = shared(include_str!("hall.wgsl"));
    let at = stations(LAPPED - 5.0, long - LAPPED + 5.0, |x| {
        if (glass - WALL - 0.2..glass + 0.4).contains(&x) {
            0.08
        } else if x < OPEN {
            0.16
        } else if x > glass {
            0.25
        } else {
            0.5
        }
    });
    for mesh in sheet(
        &at,
        |x| {
            let shape = shape(x, glass);
            let turn = |u: f32| PI / shape.wide * turning(u / shape.wide, shape.hall);
            let side = || Side {
                wide: shape.wide,
                turn: &turn,
            };
            Slice::new(&side(), &side(), 48, shape.low + TUBE + 0.06)
        },
        |_, _| 0.0,
    ) {
        nodes.push(line.put(scene, mesh, wall.clone(), "light-hall"));
    }

    let mut glassware = Parts::new();
    glassware.dial(
        Vec3::new(glass, LENS_HIGH, 0.0),
        Vec3::Z * (LENS + 0.05),
        Vec3::Y * (LENS + 0.05),
        0.0,
        [0.0, 0.0, 1.0, 1.0],
    );
    let lens = shared(include_str!("lens.wgsl"))
        .transparent()
        .with_double_sided(true);
    nodes.push(line.put(scene, glassware.mesh(), lens, "light-lens"));

    // What the trolley runs on in here: the brightest of the beam.
    let mut way = Parts::new();
    let (a, b) = (LAPPED + 0.5, glass + BARREL);
    way.sheet(1, 60, |u, v| {
        let x = a + (b - a) * v;
        let low = super::super::line::GROUND - 0.03;
        (Vec3::new(x, low, (u - 0.5) * 1.5), [x, u * 2.0 - 1.0])
    });
    let rays = shared(include_str!("way.wgsl"))
        .additive()
        .with_double_sided(true);
    nodes.push(line.put(scene, way.mesh(), rays, "light-way"));
}

/// How much higher than the middle the floor is at `z`.
pub(super) fn rise(z: f32) -> f32 {
    let over = (z.abs() - (HALF - ROUND)).max(0.0);
    ROUND - (ROUND * ROUND - over * over).max(0.0).sqrt()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_house_is_a_tube_at_both_ends() {
        for show in [Show::Pier, Show::Miniature] {
            let glass = show.glass();
            for x in [LAPPED - 1.0, glass + BARREL + 0.5] {
                let shape = shape(x, glass);
                assert!((shape.wide - PI * TUBE).abs() < 0.01, "{shape:?}");
                assert!((shape.low + TUBE).abs() < 0.01 && shape.hall < 0.01);
            }
            let hall = shape(glass * 0.5, glass);
            assert!((hall.low - PIT).abs() < 0.01 && hall.hall > 0.99);
        }
    }

    #[test]
    fn every_way_round_closes() {
        for hall in [0.0, 0.3, 1.0] {
            let sum: f32 = (0..1000)
                .map(|i| turning((i as f32 + 0.5) / 1000.0, hall) / 1000.0)
                .sum();
            assert!((sum - 1.0).abs() < 0.01, "{hall}: {sum}");
        }
    }
}
