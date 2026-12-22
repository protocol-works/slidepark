//! The house the beam goes through: a gilded horn, a hall of velvet, the wall with the lens and the
//! barrel behind it, all one sheet with the tubes at its ends. And who sits in it.

use std::f32::consts::PI;

use relic::prelude::*;

use super::super::line::Line;
use super::super::sheet::{Side, Slice, sheet, stations};
use super::cuts::Cut;
use super::{HALF, LAPPED, LENS, LENS_HIGH, PIT, Show, TOP};
use crate::interact::kit::Parts;
use crate::interact::things::Stuff;
use crate::links::meshkit::{hash1, smooth};
use crate::zone::{BuildCtx, yaw_towards};
use crate::zones::guests::{Bearing, Crowd, Dress, Hat, Manner};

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

/// How far apart rows and seats are, how far the first seat is from the middle, and how many there
/// are in a row on each side.
const ROW: f32 = 1.25;
const SEAT: f32 = 0.72;
const AISLE: f32 = 1.42;
const SEATS: u32 = 6;

/// Those who came, in their seats.
pub(super) struct Audience {
    crowd: Crowd,
    cast: Vec<Manner>,
    /// Where each of them is along the straight, and which way they watched the film.
    seats: Vec<f32>,
    then: f32,
}

impl Audience {
    /// Seats them wherever none of the `cuts` stands.
    pub(super) fn new(
        scene: &mut Scene,
        ctx: &mut BuildCtx<'_>,
        line: &Line,
        show: Show,
        cuts: &[Cut],
    ) -> Self {
        let stuff = Stuff::new(ctx, scene);
        let last = show.jam().map_or(show.glass() - 4.5, |at| at - 1.6);
        let (mut cast, mut seats) = (Vec::new(), Vec::new());
        let mut chairs = Parts::new();
        let rows = ((last - 11.0) / ROW) as u32;
        for row in 0..rows {
            let x = 11.0 + row as f32 * ROW;
            if cuts.iter().any(|cut| cut.stands_at(x)) {
                continue;
            }
            for k in 0..SEATS * 2 {
                let side = if k % 2 == 0 { -1.0 } else { 1.0 };
                let z =
                    side * (AISLE + (k / 2) as f32 * SEAT + if row % 2 == 0 { 0.0 } else { 0.3 });
                if z.abs() > HALF - 1.4 {
                    continue;
                }
                let seat = row * 16 + k;
                // Up the walls the floor rises.
                let low = PIT + rise(z);
                chair(&mut chairs, Vec3::new(x, low, z));
                if hash1(seat, 21) > 0.66 {
                    continue;
                }
                let feet = line.place().transform_point3(Vec3::new(x, low, z));
                // They watch the film, which is where the ride comes from.
                let yaw = yaw_towards(feet, feet - line.along.with_y(0.0));
                let hat = match (hash1(seat, 22) * 8.0) as u32 {
                    0..=2 => Hat::Trilby,
                    3 | 4 => Hat::Bowler,
                    5 | 6 => Hat::Cloche,
                    _ => Hat::Top,
                };
                let coat =
                    [0x62626c, 0x7c6858, 0x4e6468, 0x8a8274][(hash1(seat, 23) * 3.99) as usize];
                let dress = Dress {
                    hat,
                    coat,
                    felt: [0x4a4540, 0x85786a, 0xa89a84][(hash1(seat, 24) * 2.99) as usize],
                };
                cast.push((dress, Manner::new(feet, yaw, Bearing::Seated)));
                seats.push(x);
            }
        }
        line.stand(scene, chairs.mesh(), stuff.matt(0x8a2a2c), "light-seats");
        let crowd = Crowd::rising(scene, &stuff, &cast, true);
        // The lens is behind them: it draws the edge of every brim.
        scene.directional_light.direction = (line.along + Vec3::Y * 0.10).normalize();
        scene.directional_light.color = [1.0, 0.86, 0.64];
        Self {
            crowd,
            cast: cast.into_iter().map(|(_, manner)| manner).collect(),
            seats,
            then: 0.0,
        }
    }

    /// In 1936 the only colour in the house is what goes by on the trolley: they turn after it, and
    /// here and there a hat is lifted.
    pub(super) fn step(&mut self, scene: &mut Scene, line: &Line, x: f32, time: f32) {
        let dt = (time - self.then).clamp(0.0, 0.1);
        self.then = time;
        // Nobody sits in the light at the ends, where the change of scene is.
        let ends = ((x + 8.0).min(line.length() - x) / 4.0).clamp(0.0, 1.0);
        scene.ambient_light.intensity = 0.55 * ends;
        scene.directional_light.intensity = 3.4 * ends;
        scene.fog = (ends > 0.0).then(|| Fog::new(0x33291e, 4.0, 80.0));
        let then = scene.film.is_some();
        let rider = line.place().transform_point3(Vec3::new(x + 0.6, 0.0, 0.0));
        for (i, (manner, at)) in self.cast.iter_mut().zip(&self.seats).enumerate() {
            let ahead = at - x;
            manner.watch((then && (-3.0..15.0).contains(&ahead)).then_some(rider));
            if then && hash1(i as u32, 31) < 0.16 && (4.5..6.0).contains(&ahead) {
                manner.tip();
            }
            manner.step(dt);
        }
        let cast = &self.cast;
        self.crowd.draw(scene, |who| cast.get(who).copied());
    }
}

/// How much higher than the middle the floor is at `z`.
fn rise(z: f32) -> f32 {
    let over = (z.abs() - (HALF - ROUND)).max(0.0);
    ROUND - (ROUND * ROUND - over * over).max(0.0).sqrt()
}

/// A seat, its back to the lens.
fn chair(parts: &mut Parts, at: Vec3) {
    let turn = Quat::IDENTITY;
    parts.cuboid(
        Vec3::new(0.46, 0.10, 0.52),
        at + Vec3::new(0.02, 0.38, 0.0),
        turn,
    );
    parts.block(
        Vec3::new(0.08, 0.50, 0.54),
        0.03,
        at + Vec3::new(0.27, 0.60, 0.0),
        Quat::from_rotation_z(-0.12),
    );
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
