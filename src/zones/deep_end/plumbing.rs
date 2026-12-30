//! The plumbing: the tap over its tiled trough, and the pipework of the valves and the sluice; and
//! the bracket the lifebuoy stands in on the same wall.

use std::f32::consts::FRAC_PI_2;

use relic::prelude::*;

use super::kit::{Frame, Panel, Sheet, arc, sweep};
use super::{Baths, HALL_X, ROOM_A, signs};
use crate::interact::kit::Parts;

/// The wall the valves are on, their places along it, and their height.
pub(super) fn valve_wall() -> Frame {
    Frame::wall_x(HALL_X, -1.0)
}
pub(super) const VALVES: [f32; 3] = [-9.45, -8.8, -8.15];
pub(super) const VALVE_V: f32 = 1.36;
/// How far the dials, and the wheels before them, stand out of the wall.
pub(super) const DIAL_N: f32 = 0.245;
pub(super) const WHEEL_N: f32 = 0.29;
/// The sluice.
pub(super) const SLUICE: (f32, f32, f32) = (-7.0, 1.12, 0.36);

/// The tap by the way in: the wall it is on, its place and the height of its mouth.
pub(super) fn tap_wall() -> Frame {
    Frame::wall_z(ROOM_A.1.1, -1.0)
}
pub(super) const TAP: (f32, f32) = (-2.7, 1.02);
/// The trough under it: half width, depth and height, and the water in it.
pub(super) const TROUGH: (f32, f32, f32) = (0.45, 0.46, 0.48);
pub(super) const TROUGH_WATER: f32 = 0.36;

/// The water standing in it.
pub(super) fn trough_box() -> (Vec3, Vec3) {
    let wall = tap_wall();
    let (half, deep, _) = TROUGH;
    let (a, b) = (
        wall.at(TAP.0 - half + 0.08, 0.12, 0.08),
        wall.at(TAP.0 + half - 0.08, TROUGH_WATER, deep - 0.08),
    );
    (a.min(b), a.max(b))
}

pub(super) fn build(baths: &mut Baths<'_, '_>) {
    trough(baths);
    valves(baths);
    bracket(baths);
}

/// Where the middle of the lifebuoy is: along the valves' wall, up it, and out from it.
pub(super) const BUOY: (f32, f32, f32) = (-1.0, 1.5, 0.085);

/// A bent steel strap under the lifebuoy, screwed to the tiles.
fn bracket(baths: &mut Baths<'_, '_>) {
    let wall = valve_wall();
    let low = BUOY.1 - 0.345;
    let at = |v: f32, n: f32| wall.at(BUOY.0, v, n);
    let mut strap = Parts::new();
    strap.strap(
        &[
            at(low + 0.13, 0.003),
            at(low + 0.012, 0.003),
            at(low, 0.015),
            at(low, 0.142),
            at(low + 0.010, 0.155),
            at(low + 0.036, 0.158),
        ],
        wall.u,
        0.11,
        0.005,
    );
    for u in [-0.033_f32, 0.033] {
        let head = wall.at(BUOY.0 + u, low + 0.095, 0.0055);
        strap.egg(Vec3::new(0.0035, 0.0075, 0.0075), head, Quat::IDENTITY);
    }
    let steel = baths.mats.steel;
    let node = baths.fitting("buoy-bracket", strap.mesh(), steel);
    baths.no_shadow(node);
    let (a, b) = (
        wall.at(BUOY.0 - 0.055, low - 0.02, 0.0),
        wall.at(BUOY.0 + 0.055, low + 0.003, 0.158),
    );
    baths.solid(a.min(b), a.max(b));
}

/// The tiled trough under the tap, and the pipe the tap is on.
fn trough(baths: &mut Baths<'_, '_>) {
    let wall = tap_wall();
    let (half, deep, high) = TROUGH;
    let u = TAP.0;
    let mut tiles = Sheet::new();
    let front = wall.out(deep);
    Panel {
        frame: front,
        u: (u - half, u + half),
        v: (0.0, high - 0.05),
        holes: &[],
        vault: None,
    }
    .add_to(&mut tiles);
    for (s, n) in [(-1.0_f32, -wall.u), (1.0, wall.u)] {
        let o = wall.at(u + s * half, 0.0, 0.0);
        let v = wall.v;
        let frame = Frame {
            o: o - v.cross(n) * o.dot(v.cross(n)),
            u: v.cross(n),
            v,
            n,
        };
        let (a, b) = (o.dot(frame.u), wall.at(u, 0.0, deep).dot(frame.u));
        Panel {
            frame,
            u: (a.min(b), a.max(b)),
            v: (0.0, high - 0.05),
            holes: &[],
            vault: None,
        }
        .add_to(&mut tiles);
    }
    baths.tiled("trough", tiles, baths.mats.dado);
    // Its inside, and the rounded tiles of the rim.
    let mut inner = Sheet::new();
    let t = 0.075;
    let (a, b) = (u - half + t, u + half - t);
    let v = (0.12, high - 0.05);
    let side = |inner: &mut Sheet, o: Vec3, n: Vec3, p: Vec3, q: Vec3| {
        let along = Vec3::Y.cross(n);
        let frame = Frame {
            o: o - along * o.dot(along),
            u: along,
            v: Vec3::Y,
            n,
        };
        let (s, e) = (p.dot(along), q.dot(along));
        Panel {
            frame,
            u: (s.min(e), s.max(e)),
            v,
            holes: &[],
            vault: None,
        }
        .add_to(inner);
    };
    let c = [
        wall.at(a, 0.0, t),
        wall.at(b, 0.0, t),
        wall.at(b, 0.0, deep - t),
        wall.at(a, 0.0, deep - t),
    ];
    side(&mut inner, c[0], wall.n, c[0], c[1]);
    side(&mut inner, c[2], -wall.n, c[2], c[3]);
    side(&mut inner, c[0], wall.u, c[0], c[3]);
    side(&mut inner, c[1], -wall.u, c[1], c[2]);
    let bottom = c.map(|p| p + Vec3::Y * 0.121);
    inner.quad(bottom, Vec3::Y, bottom.map(|p| Vec2::new(p.x, p.z)));
    baths.tiled("trough-inside", inner, baths.mats.pool);
    let mut rim = Sheet::new();
    let path = [
        wall.at(b, high, deep - t),
        wall.at(a, high, deep - t),
        wall.at(a, high, t),
        wall.at(b, high, t),
    ];
    let pi = std::f32::consts::PI;
    let mut section = vec![(0.0, -0.055), (-0.003, -0.05)];
    section.extend(arc((0.021, -0.024), 0.024, pi, FRAC_PI_2, 6));
    section.extend(arc((t - 0.021, -0.024), 0.024, FRAC_PI_2, 0.0, 6));
    section.extend([(t + 0.003, -0.05), (t, -0.055)]);
    sweep(&mut rim, &path, true, Vec3::Y, &section);
    baths.tiled("trough-rim", rim, baths.mats.trim);
    baths.scene.add_water(
        Water::new(b - a, deep - 2.0 * t)
            .with_name("trough-water")
            .with_position(wall.at(u, TROUGH_WATER, deep * 0.5))
            .with_surface(super::water::still().with_caustics(0.0).with_clarity(1.5)),
    );
    let (p, q) = (wall.at(u - half, 0.0, 0.0), wall.at(u + half, high, deep));
    baths.solid(p.min(q), p.max(q));

    // The pipe comes out of the floor beside it and up the wall.
    let mut pipe = Parts::new();
    let n = 0.045;
    let x = u + half + 0.12;
    let y = TAP.1 + 0.055;
    pipe.bent(
        &[
            wall.at(x, 0.0, n),
            wall.at(x, 0.5, n),
            wall.at(x, y - 0.09, n),
            wall.at(x - 0.02, y - 0.02, n),
            wall.at(x - 0.09, y, n),
            wall.at(u + 0.2, y, n),
            wall.at(u, y, n),
        ],
        0.0135,
        14,
    );
    let mut clips = Parts::new();
    for at in [wall.at(x, 0.3, n), wall.at(x, 0.8, n)] {
        clips.block(
            Vec3::new(0.055, 0.02, 0.05),
            0.004,
            at - wall.n * 0.02,
            wall.rotation(),
        );
    }
    clips.block(
        Vec3::new(0.02, 0.055, 0.05),
        0.004,
        wall.at(u + 0.3, y, n - 0.02),
        wall.rotation(),
    );
    // Floor escutcheon collar where the supply pipe rises out of the deck tiles.
    clips.turned(
        &[
            (0.036, 0.0),
            (0.036, 0.005),
            (0.022, 0.012),
            (0.017, 0.022),
            (0.0, 0.022),
        ],
        20,
        wall.at(x, 0.0, n),
        Quat::IDENTITY,
    );
    let (white, steel) = (baths.mats.white, baths.mats.steel);
    baths.fitting("tap-pipe", pipe.mesh(), white);
    baths.fitting("tap-clips", clips.mesh(), steel);
}

/// The pipework on the wall by the deep end: a header, three valves on risers and the sluice.
fn valves(baths: &mut Baths<'_, '_>) {
    let wall = valve_wall();
    let turn = wall.rotation();
    let upright = turn;
    let outward = turn * Quat::from_rotation_x(FRAC_PI_2);
    let sideways = turn * Quat::from_rotation_z(-FRAC_PI_2);
    let mut pipe = Parts::new();
    let mut bolts = Parts::new();
    let (low, n) = (0.52, 0.13);
    let (from, to) = (-10.3, -6.45);
    pipe.bent(
        &[
            wall.at(from, low, -0.02),
            wall.at(from, low, 0.06),
            wall.at(from + 0.02, low, 0.11),
            wall.at(from + 0.08, low, n),
            wall.at(from + 0.8, low, n),
            wall.at(-8.0, low, n),
            wall.at(to - 0.8, low, n),
            wall.at(to - 0.08, low, n),
            wall.at(to - 0.02, low - 0.05, n),
            wall.at(to, low - 0.12, n),
            wall.at(to, -0.01, n),
        ],
        0.057,
        20,
    );
    let flange = [
        (0.095, -0.013),
        (0.098, -0.010),
        (0.098, 0.010),
        (0.095, 0.013),
        (0.056, 0.013),
    ];
    let mut joint = |pipe: &mut Parts, at: Vec3, rotation: Quat, radius: f32| {
        let k = radius / 0.057;
        let profile: Vec<(f32, f32)> = [(0.056, -0.013)]
            .iter()
            .chain(&flange)
            .map(|(r, y)| (r * k, *y))
            .collect();
        pipe.turned(&profile, 28, at, rotation);
        for j in 0..6 {
            let a = j as f32 / 6.0 * std::f32::consts::TAU + 0.3;
            let out = rotation * (Vec3::new(a.cos(), 0.0, a.sin()) * 0.077 * k);
            for s in [-1.0_f32, 1.0] {
                bolts.turned(
                    &[(0.009, 0.0), (0.009, 0.007), (0.0, 0.009)],
                    6,
                    at + out + rotation * Vec3::Y * (s * 0.012),
                    rotation
                        * Quat::from_rotation_x(if s > 0.0 { 0.0 } else { std::f32::consts::PI }),
                );
            }
        }
    };
    for u in [-9.95, -8.475, -7.45, -6.66] {
        joint(&mut pipe, wall.at(u, low, n), sideways, 0.057);
    }
    let mut body = Parts::new();
    let mut plates = Parts::new();
    for (k, u) in VALVES.into_iter().enumerate() {
        // A riser through the valve and up, then back into the wall.
        pipe.bent(
            &[
                wall.at(u, low, n),
                wall.at(u, 0.9, n),
                wall.at(u, 1.6, n),
                wall.at(u, 1.80, n),
                wall.at(u, 1.885, n - 0.02),
                wall.at(u, 1.915, n - 0.08),
                wall.at(u, 1.915, -0.02),
            ],
            0.03,
            16,
        );
        joint(&mut pipe, wall.at(u, VALVE_V - 0.17, n), upright, 0.036);
        joint(&mut pipe, wall.at(u, VALVE_V + 0.17, n), upright, 0.036);
        body.turned(
            &[
                (0.034, -0.15),
                (0.044, -0.12),
                (0.062, -0.07),
                (0.07, 0.0),
                (0.062, 0.07),
                (0.044, 0.12),
                (0.034, 0.15),
            ],
            28,
            wall.at(u, VALVE_V, n),
            upright,
        );
        body.turned(
            &[
                (0.05, 0.0),
                (0.05, 0.075),
                (0.036, 0.085),
                (0.03, 0.115),
                (0.0, 0.115),
            ],
            28,
            wall.at(u, VALVE_V, n),
            outward,
        );
        plates.add(
            &signs::plate(Vec2::splat(0.36), signs::DIAL, true),
            signs::on(&wall, u, VALVE_V, DIAL_N),
        );
        plates.add(
            &signs::plate(Vec2::splat(0.12), signs::number(k), true),
            signs::on(&wall, u, VALVE_V + 0.30, n + 0.04),
        );
        body.block(
            Vec3::new(0.03, 0.06, 0.04),
            0.004,
            wall.at(u, VALVE_V + 0.27, n + 0.025),
            turn,
        );
    }
    // The sluice: a big wheel on a spindle out of the header's end.
    let (u, v, _) = SLUICE;
    pipe.bent(
        &[wall.at(u, low, n), wall.at(u, 0.8, n), wall.at(u, v, n)],
        0.045,
        18,
    );
    joint(&mut pipe, wall.at(u, v - 0.27, n), upright, 0.052);
    body.turned(
        &[
            (0.05, -0.19),
            (0.085, -0.13),
            (0.1, -0.02),
            (0.1, 0.05),
            (0.07, 0.12),
            (0.0, 0.13),
        ],
        32,
        wall.at(u, v, n),
        upright,
    );
    body.turned(
        &[
            (0.07, 0.0),
            (0.07, 0.105),
            (0.05, 0.115),
            (0.03, 0.135),
            (0.024, 0.2),
            (0.0, 0.2),
        ],
        28,
        wall.at(u, v, n),
        outward,
    );
    // The square end of its spindle, bare as long as the wheel is not on it.
    body.block(
        Vec3::new(0.023, 0.023, 0.075),
        0.003,
        wall.at(u, v, n + 0.225),
        turn,
    );
    plates.add(
        &signs::plate(Vec2::new(0.42, 0.126), signs::SLUICE, false),
        signs::on(&wall, u, 1.62, 0.002),
    );
    for u in [-9.12, -7.7] {
        bolts.block(
            Vec3::new(0.05, 0.02, 0.13),
            0.004,
            wall.at(u, low - 0.06, 0.065),
            turn,
        );
    }
    // Wall and floor escutcheon collars where the header and valve risers enter the tiles.
    let wall_collar = [
        (0.092, 0.0),
        (0.092, 0.008),
        (0.072, 0.016),
        (0.060, 0.024),
        (0.0, 0.024),
    ];
    bolts.turned(&wall_collar, 16, wall.at(from, low, 0.0), outward);
    bolts.turned(&wall_collar, 16, wall.at(to, 0.0, n), upright);
    let riser_collar = [
        (0.054, 0.0),
        (0.054, 0.006),
        (0.040, 0.013),
        (0.032, 0.020),
        (0.0, 0.020),
    ];
    for u in VALVES {
        bolts.turned(&riser_collar, 14, wall.at(u, 1.915, 0.0), outward);
    }
    let (green, steel, enamel, brass) = (
        baths.mats.green,
        baths.mats.steel,
        baths.mats.signs,
        baths.mats.brass,
    );
    baths.fitting("pipes", pipe.mesh(), green);
    baths.fitting("valve-bodies", body.mesh(), brass);
    baths.fitting("pipe-bolts", bolts.mesh(), steel);
    baths.fitting("dials", plates.mesh(), enamel);
    let (a, b) = (wall.at(from, 0.0, 0.0), wall.at(to + 0.05, 1.6, 0.2));
    baths.solid(a.min(b), a.max(b));
}
