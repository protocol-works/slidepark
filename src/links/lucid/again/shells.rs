//! The four buildings of the first lap at three times their size, as the river finds them: the
//! observatory, whose dome it goes through from the slit to a hole in the other side; the greenhouse,
//! whose nave it runs down; the cinema, where it crosses between projector and screen; and the depot, into
//! which the tram goes home. Shells for now: their own measures and outlines (`links/hill/`), no more.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::course::Way;
use super::grey;
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, add_batch, hash1};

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

/// `v` seen from above.
pub fn flat(v: Vec3) -> Vec2 {
    Vec2::new(v.x, v.z)
}

impl Sites {
    pub fn new(way: &Way) -> Self {
        let stops = &way.stops;
        let mid = |(a, b): (f32, f32)| way.rail.position(0.5 * (a + b));
        let (turns, aside, radius) = TURNS;
        let bend = way.water(stops.wide + turns).0;
        Self {
            dome: Site {
                // The river runs over its floor.
                at: mid(stops.dome).with_y(way.water(stops.dome.1).0.y - 1.15 - DRUM.1),
                half: Vec2::splat(20.0),
            },
            house: Site {
                at: mid(stops.nave).with_y(42.4),
                half: Vec2::new(46.0, 25.0),
            },
            cinema: Site {
                at: mid(stops.hall).with_y(24.6) + Vec3::Z * 6.0,
                half: Vec2::new(23.0, 34.0),
            },
            depot: Site {
                at: Vec3::new(
                    bend.x - aside - radius - 12.0 - 60.0,
                    bend.y - 0.4,
                    bend.z + radius,
                ),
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

/// Radius of the observatory's drum, how high it is, and the radius of the dome.
const DRUM: (f32, f32, f32) = (6.5 * TIMES, 9.52 * TIMES, 6.3 * TIMES);
/// Half the width of the slit, and how high it goes, in radians: where the river comes in and where it
/// goes out.
const SLIT: (f32, f32, f32) = (3.6, 1.30, 0.66);

fn observatory(scene: &mut Scene, way: &Way, site: &Site) {
    let o = site.at;
    let (radius, wall, round) = DRUM;
    let (_, on, right) = way.water(0.5 * (way.stops.dome.0 + way.stops.dome.1));
    let base = o + Vec3::Y * wall;
    let mut drum = Parts::new();
    drum.turned(
        &[
            (radius + 1.6, -4.0),
            (radius + 1.6, 3.3),
            (radius, 3.4),
            (radius, wall - 2.6),
            (radius + 1.4, wall - 1.2),
            (radius + 1.4, wall),
            (0.0, wall),
        ],
        64,
        o,
        Quat::IDENTITY,
    );
    scene.add(Mesh::new(Geometry::custom(drum.mesh()), grey(0xa89f90)).with_name("again-drum"));
    let mut dark = Batch::new();
    let mut iron = Batch::new();
    for bay in 0..8 {
        let a = (bay as f32 + 0.5) / 8.0 * TAU;
        let n = Vec3::new(a.cos(), 0.0, a.sin());
        let turn = Quat::from_rotation_arc(Vec3::Z, n);
        for (low, high) in [(1.75, 4.1), (5.6, 8.0)] {
            dark.cuboid(
                o + n * (radius - 0.1) + Vec3::Y * (low + high) * 0.5 * TIMES,
                Vec3::new(1.9, (high - low) * 0.5 * TIMES, 0.25),
                turn,
            );
        }
    }
    // The dome, with the slit left out.
    let mut dome = Batch::new();
    let point = |k: u32, j: u32| {
        let (a, e) = (k as f32 / 72.0 * TAU, j as f32 / 18.0 * FRAC_PI_2);
        Vec3::new(a.cos() * e.cos(), e.sin(), a.sin() * e.cos())
    };
    for j in 0..18 {
        for k in 0..72 {
            let corners = [
                point(k, j),
                point(k + 1, j),
                point(k + 1, j + 1),
                point(k, j + 1),
            ];
            let mid = corners.into_iter().sum::<Vec3>().normalize();
            let top = if mid.dot(on) < 0.0 { SLIT.1 } else { SLIT.2 };
            if mid.dot(right).abs() * round < SLIT.0 && mid.y.asin() < top {
                continue;
            }
            dome.quad_n(
                corners.map(|n| base + n * round),
                [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                corners,
                mid,
            );
        }
    }
    for mesh in dome.finish() {
        scene.add(
            Mesh::new(
                Geometry::custom(mesh),
                grey(0x6f9a88).with_double_sided(true),
            )
            .with_name("again-dome"),
        );
    }
    for (way, top) in [(-on, SLIT.1), (on, SLIT.2)] {
        for side in [-1.0, 1.0] {
            let p = |k: u32| {
                let e = top * k as f32 / 10.0;
                base + (way * e.cos() + Vec3::Y * e.sin()) * (round + 0.2)
                    + right * (side * (SLIT.0 + 0.3))
            };
            for k in 0..10 {
                iron.beam(p(k), p(k + 1), 0.6, 0.9);
            }
        }
    }
    for k in 0..14 {
        let a = (k as f32 + 0.5) / 14.0 * TAU;
        let n = Vec3::new(a.cos(), 0.0, a.sin());
        if n.dot(right).abs() * round < SLIT.0 + 1.0 {
            continue;
        }
        let p = |j: u32| {
            let e = 1.4 * j as f32 / 9.0;
            base + (n * e.cos() + Vec3::Y * e.sin()) * (round + 0.1)
        };
        for j in 0..9 {
            iron.beam(p(j), p(j + 1), 0.24, 0.3);
        }
    }
    // The telescope beside the river, looking out over the rider the way they came.
    let foot = base + right * 8.6 + on * 2.0;
    let pivot = foot + Vec3::Y * 7.0;
    let looks = (-on * 0.70 + Vec3::Y * 0.72 - right * 0.22).normalize();
    iron.cone(foot, pivot, 1.9, 1.1, 16);
    iron.cone(pivot - looks * 6.0, pivot + looks * 2.0, 0.9, 1.15, 20);
    iron.cone(pivot + looks * 2.0, pivot + looks * 9.0, 1.15, 1.4, 20);
    add_batch(scene, iron, grey(0x5c615f), "again-dome-iron", true);
    add_batch(scene, dark, grey(0x2c2a2a), "again-dark", false);
    // Mushrooms as high as that, on the other side.
    for (k, (aside, ahead, high)) in [
        (-10.5, -5.0, 13.5),
        (-8.0, 1.5, 10.5),
        (-12.0, 5.5, 11.5),
        (-7.2, 8.5, 7.0),
        (11.5, -8.0, 9.0),
        (9.5, 9.5, 11.0),
    ]
    .into_iter()
    .enumerate()
    {
        let at = base + right * aside + on * ahead;
        let mut all = Parts::new();
        all.turned(
            &[
                (0.085 * high, 0.0),
                (0.05 * high, 0.6 * high),
                (0.06 * high, 0.8 * high),
                (0.36 * high, 0.72 * high),
                (0.34 * high, 0.84 * high),
                (0.18 * high, 0.97 * high),
                (0.0, high),
            ],
            20,
            at,
            Quat::from_rotation_z(0.10 * (hash1(k as u32, 77) - 0.5)),
        );
        scene.add(
            Mesh::new(Geometry::custom(all.mesh()), grey(0xc07a58)).with_name("again-dome-caps"),
        );
    }
    // The first slide of the game, out of the slit and once round and down.
    let start = (-on).z.atan2((-on).x) + 0.42;
    let helix: Vec<Vec3> = (0..=40)
        .map(|k| {
            let t = k as f32 / 40.0;
            let a = start + t * TAU * 1.2;
            let far = round - 2.0 + 9.0 * (t * 9.0).min(1.0);
            Vec3::new(
                o.x + a.cos() * far,
                base.y + 3.0 - 25.0 * t,
                o.z + a.sin() * far,
            )
        })
        .collect();
    let mut slide = Parts::new();
    slide.bent(&helix, 1.7, 16);
    scene.add(Mesh::new(Geometry::custom(slide.mesh()), grey(0x45ae9c)).with_name("again-slide"));
}

/// The greenhouse: half its length, half its width, half its nave; the heights of the aisles' eaves and
/// tops, of the springing and how much the vault rises.
const HOUSE: [f32; 7] = [45.0, 24.0, 15.0, 10.5, 14.7, 16.8, 14.1];

fn greenhouse(scene: &mut Scene, site: &Site) {
    let g = site.at;
    let [half_x, half_z, nave, eaves, top, spring, rise] = HOUSE;
    let arc = |x: f32, t: f32| g + Vec3::new(x, spring + t.sin() * rise, -t.cos() * nave);
    let mut iron = Batch::new();
    for k in 0..=12 {
        let x = -half_x + 7.5 * k as f32;
        for j in 0..18 {
            let t = |j: u32| j as f32 / 18.0 * PI;
            iron.beam(arc(x, t(j)), arc(x, t(j + 1)), 0.4, 0.6);
        }
        for side in [-1.0, 1.0] {
            let at = |y: f32, z: f32| g + Vec3::new(x, y, side * z);
            iron.beam(at(0.0, nave), at(spring, nave), 0.55, 0.55);
            iron.beam(at(3.0, half_z), at(eaves, half_z), 0.4, 0.4);
            iron.beam(at(eaves, half_z), at(top, nave), 0.4, 0.5);
        }
    }
    for j in 0..=9 {
        let t = j as f32 / 9.0 * PI;
        iron.beam(arc(-half_x, t), arc(half_x, t), 0.22, 0.3);
    }
    for side in [-1.0, 1.0] {
        for (y, z) in [(eaves, half_z), (top, nave), (6.5, half_z)] {
            iron.beam(
                g + Vec3::new(-half_x, y, side * z),
                g + Vec3::new(half_x, y, side * z),
                0.3,
                0.4,
            );
        }
        // A gable: bars over the way through, and the rose.
        let x = side * half_x;
        for k in -7..=7_i32 {
            let z = k as f32 * 2.0;
            let high = spring + rise * (1.0 - (z / nave).powi(2)).max(0.0).sqrt();
            let low = if z.abs() < 7.0 { 13.0 } else { 0.0 };
            iron.beam(
                g + Vec3::new(x, low, z),
                g + Vec3::new(x, high, z),
                0.24,
                0.3,
            );
        }
        iron.beam(
            g + Vec3::new(x, 13.0, -nave),
            g + Vec3::new(x, 13.0, nave),
            0.4,
            0.6,
        );
        let hub = g + Vec3::new(x + side * 0.4, 22.0, 0.0);
        for k in 0..24 {
            let p = |k: u32| {
                let a = k as f32 / 24.0 * TAU;
                hub + Vec3::new(0.0, a.sin(), a.cos()) * 3.9
            };
            iron.beam(p(k), p(k + 1), 0.45, 0.5);
            if k % 3 == 0 {
                iron.beam(hub, p(k), 0.2, 0.25);
            }
        }
    }
    // The lantern on the ridge.
    for (z, y) in [(-3.6, 33.3), (3.6, 33.3), (0.0, 35.4)] {
        iron.beam(
            g + Vec3::new(-26.0, y, z),
            g + Vec3::new(26.0, y, z),
            0.35,
            0.4,
        );
    }
    add_batch(scene, iron, grey(0x9cb09a), "again-house-iron", true);
    let mut brick = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let z = side * half_z;
        bx(
            &mut brick,
            g,
            [-half_x, -3.0, z - 0.5],
            [half_x, 3.0, z + 0.5],
        );
        for end in [-1.0_f32, 1.0] {
            let (x, a, b) = (end * half_x, side * 14.0, side * half_z);
            bx(
                &mut brick,
                g,
                [x - 0.5, -3.0, a.min(b)],
                [x + 0.5, 3.0, a.max(b)],
            );
        }
    }
    add_batch(scene, brick, grey(0x9a5f4c), "again-house-wall", true);
    let mut glass = Batch::new();
    let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for j in 0..18 {
        let t = |j: u32| j as f32 / 18.0 * PI;
        let (a, b) = (t(j), t(j + 1));
        let normal = Vec3::new(0.0, (0.5 * (a + b)).sin(), -(0.5 * (a + b)).cos());
        glass.quad(
            [
                arc(-half_x, a),
                arc(half_x, a),
                arc(half_x, b),
                arc(-half_x, b),
            ],
            uv,
            normal,
        );
    }
    for side in [-1.0_f32, 1.0] {
        let p = |x: f32, y: f32, z: f32| g + Vec3::new(x, y, side * z);
        glass.quad(
            [
                p(-half_x, eaves, half_z),
                p(half_x, eaves, half_z),
                p(half_x, top, nave),
                p(-half_x, top, nave),
            ],
            uv,
            Vec3::new(0.0, 0.9, side * 0.4),
        );
        glass.quad(
            [
                p(-half_x, 3.0, half_z),
                p(half_x, 3.0, half_z),
                p(half_x, eaves, half_z),
                p(-half_x, eaves, half_z),
            ],
            uv,
            Vec3::Z * side,
        );
    }
    for mesh in glass.finish() {
        scene.add(
            Mesh::new(
                Geometry::custom(mesh),
                grey(0xb8d0c0)
                    .with_roughness(0.15)
                    .with_double_sided(true)
                    .transparent(0.16),
            )
            .with_name("again-house-glass")
            .with_cast_shadow(false),
        );
    }
    // Palms, of glass one day.
    let mut palms = Parts::new();
    for k in 0..10_u32 {
        let side = if k % 2 == 0 { 1.0 } else { -1.0 };
        let foot = g + Vec3::new(
            38.0 - 8.4 * k as f32,
            0.0,
            side * (10.4 + 1.6 * hash1(k, 81)),
        );
        let high = 14.5 + 6.0 * hash1(k, 82);
        let lean = Vec3::new(hash1(k, 83) - 0.5, 0.0, -side * 0.9) * 2.6;
        let crown = foot + Vec3::Y * high + lean;
        palms.bent(
            &[foot, foot + Vec3::Y * high * 0.5 + lean * 0.2, crown],
            0.42,
            10,
        );
        for leaf in 0..11 {
            let a = (leaf as f32 + hash1(k * 31 + leaf, 84)) / 11.0 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let long = 5.6 + 1.6 * hash1(k * 31 + leaf, 85);
            let points: Vec<Vec3> = (0..=6)
                .map(|j| {
                    let t = j as f32 / 6.0;
                    crown + out * (long * t) + Vec3::Y * (2.6 * t - 5.4 * t * t)
                })
                .collect();
            palms.strap(&points, out.cross(Vec3::Y), 1.15, 0.05);
        }
    }
    scene.add(
        Mesh::new(
            Geometry::custom(palms.mesh()),
            grey(0x86c8a4).with_roughness(0.2).with_double_sided(true),
        )
        .with_name("again-palms"),
    );
}

/// The screen: half its width, its lower edge and its upper one over the ground, and where it hangs.
const SCREEN: (f32, f32, f32, f32) = (17.0, 4.3, 20.5, -19.6);
/// The projector runs along the far bank beside the rider, as for a shot of somebody who walks: so their
/// shadow goes with them, all across the screen. Its lens: metres behind the rider, over the water and
/// aside. It is so low and so near that the shadow is as high as a house.
const LENS: (f32, f32, f32) = (1.2, 0.4, 2.55);

/// Returns the light of the projector, and that itself.
fn cinema(scene: &mut Scene, site: &Site) -> (usize, NodeId) {
    let c = site.at;
    let mut walls = Batch::new();
    let mut teal = Batch::new();
    let mut dark = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let (a, b) = (side * 21.0, side * 19.8);
        let (x0, x1) = (a.min(b), a.max(b));
        // Round the hole the river comes through.
        bx(&mut walls, c, [x0, -3.0, -33.0], [x1, 28.8, -12.6]);
        bx(&mut walls, c, [x0, -3.0, 0.6], [x1, 28.8, 21.0]);
        bx(&mut walls, c, [x0, 16.0, -12.6], [x1, 28.8, 0.6]);
        for z in [-28.8_f32, -18.6, 3.6, 18.6] {
            let out = side * 21.9;
            bx(
                &mut walls,
                c,
                [out.min(a), -3.0, z - 0.9],
                [out.max(a), 28.0, z + 0.9],
            );
        }
    }
    bx(&mut walls, c, [-21.0, -3.0, -33.0], [21.0, 33.0, -20.6]);
    // The roof, with the hole that fell in it.
    for (min, max) in [
        ([-21.0, 27.0, -20.6], [-13.0, 27.8, 21.0]),
        ([-3.0, 27.0, -20.6], [21.0, 27.8, 21.0]),
        ([-13.0, 27.0, -20.6], [-3.0, 27.8, -6.0]),
        ([-13.0, 27.0, 4.0], [-3.0, 27.8, 21.0]),
    ] {
        bx(&mut dark, c, min, max);
    }
    // The foyer, the tower in its three stages, the fins and the blade with the name.
    bx(&mut walls, c, [-21.9, -3.0, 21.0], [21.9, 31.2, 33.0]);
    for (half, low, high) in [(9.0, 0.0, 36.6), (6.0, 36.6, 40.2), (3.0, 40.2, 43.2)] {
        bx(&mut walls, c, [-half, low, 25.0], [half, high, 34.0]);
    }
    for x in [-7.2_f32, -3.6, 0.0, 3.6, 7.2] {
        let high = 44.4 - x.abs() * 0.9;
        bx(&mut teal, c, [x - 0.35, 12.6, 34.0], [x + 0.35, high, 35.4]);
    }
    for y in [16.8_f32, 18.6, 20.4] {
        for side in [-1.0_f32, 1.0] {
            let (a, b) = (side * 9.0, side * 22.2);
            bx(&mut teal, c, [a.min(b), y, 32.8], [a.max(b), y + 0.5, 33.3]);
        }
    }
    bx(&mut dark, c, [-13.8, 9.4, 33.0], [13.8, 12.3, 42.6]);
    bx(&mut teal, c, [-1.0, 13.0, 35.4], [1.0, 34.0, 41.0]);
    let (half, low, high, z) = SCREEN;
    for (min, max) in [
        (
            [-half - 1.4, low - 1.4, z - 0.6],
            [-half, high + 1.4, z + 0.8],
        ),
        (
            [half, low - 1.4, z - 0.6],
            [half + 1.4, high + 1.4, z + 0.8],
        ),
        ([-half, high, z - 0.6], [half, high + 1.4, z + 0.8]),
        ([-half, low - 1.4, z - 0.6], [half, low, z + 0.8]),
    ] {
        bx(&mut teal, c, min, max);
    }
    // Rows of seats behind the river, and the projector among them.
    for row in 0..3 {
        let (y, z) = (0.9 * row as f32, 9.0 + 3.4 * row as f32);
        for k in -8..=8_i32 {
            if k.abs() > 1 {
                let x = k as f32 * 2.1;
                bx(
                    &mut dark,
                    c,
                    [x - 0.9, y, z - 0.4],
                    [x + 0.9, y + 3.0, z + 0.5],
                );
            }
        }
    }
    add_batch(scene, walls, grey(0xd8c0ae), "again-cinema", true);
    add_batch(scene, teal, grey(0x7fb3a6), "again-cinema-trim", true);
    add_batch(scene, dark, grey(0x4a4240), "again-cinema-dark", true);
    let mut screen = Batch::new();
    screen.quad(
        [
            c + Vec3::new(-half, low, z),
            c + Vec3::new(half, low, z),
            c + Vec3::new(half, high, z),
            c + Vec3::new(-half, high, z),
        ],
        [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
        Vec3::Z,
    );
    add_batch(scene, screen, grey(0xf4efe4), "again-screen", false);
    let mut light = SpotLight::new(c, Vec3::NEG_Z, 0xffe2b4, 0.0, 60.0, 0.95);
    light.cast_shadow = true;
    let mut case = Parts::new();
    case.cuboid(
        Vec3::new(0.56, 0.7, 1.2),
        Vec3::new(0.0, 0.05, 0.75),
        Quat::IDENTITY,
    );
    let case = Mesh::new(Geometry::custom(case.mesh()), grey(0x4a4240))
        .with_name("again-projector")
        .with_cast_shadow(false);
    (scene.add_spot_light(light), scene.add(case))
}

fn depot(scene: &mut Scene, site: &Site) {
    let d = site.at;
    let mut brick = Batch::new();
    let mut dark = Batch::new();
    let mut roof = Batch::new();
    for side in [-1.0_f32, 1.0] {
        let (a, b) = (side * 21.0, side * 19.4);
        let (z0, z1) = (a.min(b), a.max(b));
        bx(&mut brick, d, [-27.0, -4.0, z0], [60.0, 24.0, z1]);
        bx(&mut brick, d, [-60.0, -4.0, z0], [-27.0, 18.6, z1]);
        for k in 0..5 {
            let x = -18.0 + 17.4 * k as f32;
            let face = side * 21.0;
            bx(
                &mut dark,
                d,
                [x - 3.6, 6.0, face - 0.2],
                [x + 3.6, 17.5, face + 0.2],
            );
            bx(
                &mut brick,
                d,
                [x + 7.0, -4.0, face - 0.9],
                [x + 9.4, 22.0, face + 0.9],
            );
        }
    }
    bx(&mut brick, d, [-60.0, -4.0, -21.0], [-58.6, 18.6, 21.0]);
    // The gable over the three doorways the trams go by.
    let x = 60.0;
    for (a, b) in [(-21.0, -17.6), (-8.0, -4.8), (4.8, 8.0), (17.6, 21.0)] {
        bx(&mut brick, d, [x - 1.6, -4.0, a], [x, 15.0, b]);
    }
    for step in 0..8 {
        // Up to the ridge in steps.
        let low = if step == 0 {
            15.0
        } else {
            24.0 + 1.35 * (step - 1) as f32
        };
        let half = if step == 0 {
            21.0
        } else {
            21.0 - 2.5 * step as f32
        };
        let high = 24.0 + 1.35 * step as f32;
        bx(&mut brick, d, [x - 1.6, low, -half], [x, high, half]);
    }
    bx(&mut dark, d, [x, 17.0, -9.0], [x + 0.3, 20.5, 9.0]);
    let uv = [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]];
    for (x0, x1, eaves, ridge) in [(-27.0, 60.0, 24.0, 33.6), (-60.0, -27.0, 18.6, 28.8)] {
        for side in [-1.0_f32, 1.0] {
            roof.quad(
                [
                    d + Vec3::new(x0, eaves, side * 22.0),
                    d + Vec3::new(x1, eaves, side * 22.0),
                    d + Vec3::new(x1, ridge, 0.0),
                    d + Vec3::new(x0, ridge, 0.0),
                ],
                uv,
                Vec3::new(0.0, 0.9, side * 0.4),
            );
        }
    }
    add_batch(scene, brick, grey(0x9c5a46), "again-depot", true);
    add_batch(scene, dark, grey(0x33302e), "again-depot-dark", false);
    for mesh in roof.finish() {
        scene.add(
            Mesh::new(
                Geometry::custom(mesh),
                grey(0x8a6a58).with_double_sided(true),
            )
            .with_name("again-depot-roof"),
        );
    }
}

/// The buildings, and the light of the projector.
pub struct Shells {
    lens: (usize, NodeId),
}

impl Shells {
    pub fn new(scene: &mut Scene, way: &Way, sites: &Sites) -> Self {
        observatory(scene, way, &sites.dome);
        greenhouse(scene, &sites.house);
        let lens = cinema(scene, &sites.cinema);
        depot(scene, &sites.depot);
        Self { lens }
    }

    /// The projector runs while the rider is on the way to it and in the hall.
    pub fn show(&self, scene: &mut Scene, way: &Way, s: f32) {
        let hall = way.stops.hall;
        let lit = crate::links::meshkit::smooth(hall.0 - 45.0, hall.0 - 8.0, s)
            * crate::links::meshkit::smooth(hall.1 + 40.0, hall.1 + 6.0, s);
        let (behind, over, aside) = LENS;
        let (at, on) = way.afloat(s, -behind, aside);
        let at = at + Vec3::Y * over;
        if let Some(light) = scene.spot_lights_mut().get_mut(self.lens.0) {
            light.position = at;
            light.direction =
                (on.cross(Vec3::NEG_Y) + on * 0.2 + Vec3::Y * 0.42).normalize_or(Vec3::Y);
            light.intensity = 260.0 * lit;
        }
        if let Some(transform) = scene.transform_mut(self.lens.1) {
            transform.visible = lit > 0.0;
            transform.position = at;
        }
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
        let mut scene = crate::zone::blank_scene(0);
        let _ = Shells::new(&mut scene, way, &sites);
        let near: Vec<(Vec3, Vec3, f32)> = (0..(way.stops.rose / 1.5) as u32)
            .map(|k| k as f32 * 1.5)
            .filter(|s| *s > way.stops.mouth)
            .map(|s| {
                let (at, _, right) = way.water(s);
                (at, right, way.half(s))
            })
            .collect();
        let mut bad = std::collections::BTreeMap::new();
        for entry in scene.meshes() {
            let Geometry::Custom(mesh) = &entry.geometry else {
                continue;
            };
            let name = &scene.graph().node(entry.node).expect("a node").name;
            // The corners of what is built and the middles of its faces.
            let points = mesh.indices.as_chunks::<3>().0.iter().flat_map(|tri| {
                let [a, b, c] = tri.map(|i| Vec3::from(mesh.vertices[usize::from(i)].pos));
                [a, b, c, (a + b + c) / 3.0]
            });
            for p in points {
                for (at, right, half) in &near {
                    let off = p - *at;
                    if off.length_squared() > 60.0 {
                        continue;
                    }
                    let aside = off.dot(*right).abs();
                    let ahead = off.dot(right.cross(Vec3::Y)).abs();
                    let clear = ahead > 0.8 || aside > half + 0.1 || !(-0.3..3.6).contains(&off.y);
                    if !clear {
                        let was: &mut (u32, String) = bad.entry(name.clone()).or_default();
                        was.0 += 1;
                        was.1 = format!("{p}: {aside} m aside, {} m up", off.y);
                    }
                }
            }
        }
        assert!(bad.is_empty(), "in the way: {bad:#?}");
    }
}
