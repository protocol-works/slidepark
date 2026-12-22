//! The four buildings of the park as a model maker would build them in 1936: new, whole, and the
//! cinema without its roof, so that one can look in.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::ground::{CINEMA, DEPOT, DOME, GLASS, on};
use super::park::{Kind, Pile};

const LEVEL: Quat = Quat::IDENTITY;

/// Where the tiny reel stands on the roof of the cinema's projection box, and how big it is.
pub fn reel_at() -> Vec3 {
    on(CINEMA) + BOX + Vec3::new(0.0, BOX_HALF.y + 0.012 + REEL_R, 0.0)
}
/// See [`reel_at`].
pub const REEL_R: f32 = 0.055;
/// How it leans back, so that whoever stands at the table sees its face.
pub const REEL_LEAN: Quat = Quat::from_xyzw(-0.17365, 0.0, 0.0, 0.98481);
/// The projection box: its middle, from the foot of the cinema, and half its size.
pub const BOX: Vec3 = Vec3::new(0.122, 0.179, 0.196);
pub const BOX_HALF: Vec3 = Vec3::new(0.078, 0.027, 0.050);

/// The round stone tower and its dome.
pub fn observatory(pile: &mut Pile) {
    let foot = on(DOME);
    let r = 0.148;
    pile.of(Kind::Stone).turned(
        &[
            (r + 0.03, -0.03),
            (r + 0.03, 0.006),
            (r + 0.016, 0.006),
            (r + 0.016, 0.014),
            (r, 0.016),
            (r, 0.10),
            (r + 0.006, 0.103),
            (r + 0.010, 0.112),
            (r + 0.010, 0.120),
            (r - 0.004, 0.121),
        ],
        56,
        foot,
        LEVEL,
    );
    let mut dome = vec![(r - 0.004, 0.120), (r - 0.004, 0.130)];
    for i in 0..=12 {
        let a = i as f32 / 12.0 * FRAC_PI_2;
        dome.push(((r - 0.007) * a.cos().max(0.001), 0.130 + 0.135 * a.sin()));
    }
    pile.of(Kind::Copper).turned(&dome, 56, foot, LEVEL);
    // Ribs, and the slit with its dark inside.
    for k in 0..16 {
        let turn = Quat::from_rotation_y(k as f32 / 16.0 * TAU);
        let rib: Vec<Vec3> = (0..=9)
            .map(|i| {
                let a = i as f32 / 9.0 * 1.45;
                foot + turn * Vec3::new((r - 0.006) * a.cos(), 0.130 + 0.1355 * a.sin(), 0.0)
            })
            .collect();
        pile.of(Kind::Slate).bent(&rib, 0.0016, 4);
    }
    let facing = Quat::from_rotation_y(-0.75);
    pile.of(Kind::Dark).sheet(1, 14, |u, v| {
        let a = 0.12 + v * 1.55;
        let out = Vec3::new(0.0, 0.130 + 0.1395 * a.sin(), (r - 0.0025) * a.cos());
        (
            foot + facing * (out + Vec3::X * ((u - 0.5) * 0.034)),
            [u, v],
        )
    });
    for side in [-1.0, 1.0] {
        let edge: Vec<Vec3> = (0..=10)
            .map(|i| {
                let a = 0.10 + i as f32 / 10.0 * 1.6;
                let out = Vec3::new(side * 0.019, 0.130 + 0.140 * a.sin(), (r - 0.002) * a.cos());
                foot + facing * out
            })
            .collect();
        pile.of(Kind::Iron).bent(&edge, 0.0028, 6);
    }
    // The telescope looks out.
    let eye = foot + Vec3::Y * 0.15;
    let aim = facing * Vec3::new(0.0, 0.62, 0.78);
    let brass = pile.of(Kind::Iron);
    brass.cone(eye, eye + aim * 0.165, 0.010, 0.013, 16);
    brass.ring(eye + aim * 0.165, aim, 0.013, 0.002);
    // Windows, a door with steps, and a rail round the foot of the dome.
    for k in 0..9 {
        let turn = Quat::from_rotation_y(-0.75 + (k as f32 + 0.5) / 9.0 * TAU);
        let at = foot + turn * Vec3::new(0.0, 0.066, r + 0.0005);
        window(pile, at, turn, Vec2::new(0.022, 0.042), true);
    }
    let door = Quat::from_rotation_y(0.1);
    let at = foot + door * Vec3::new(0.0, 0.034, r + 0.001);
    pile.of(Kind::Timber)
        .block(Vec3::new(0.030, 0.050, 0.004), 0.001, at, door);
    for i in 0..3 {
        let (deep, low) = (0.020 + i as f32 * 0.010, 0.010 - i as f32 * 0.007);
        let at = foot + door * Vec3::new(0.0, low, r + 0.012);
        pile.of(Kind::Stone)
            .block(Vec3::new(0.05 + deep, 0.008, deep * 1.4), 0.001, at, door);
    }
    rail(pile, foot + Vec3::Y * 0.121, r + 0.006, 36);
}

/// Posts and a ring to hold on to.
fn rail(pile: &mut Pile, at: Vec3, r: f32, posts: usize) {
    let iron = pile.of(Kind::Iron);
    for k in 0..posts {
        let a = k as f32 / posts as f32 * TAU;
        let foot = at + Vec3::new(a.cos(), 0.0, a.sin()) * r;
        iron.rod(foot, foot + Vec3::Y * 0.016, 0.0007, 4);
    }
    for y in [0.009, 0.016] {
        iron.ring(at + Vec3::Y * y, Vec3::Y, r, 0.0009);
    }
}

/// A window `size` big with its frame, facing `turn`'s `+Z`; `round` has an arch over it.
fn window(pile: &mut Pile, at: Vec3, turn: Quat, size: Vec2, round: bool) {
    pile.of(Kind::Dark)
        .block(size.extend(0.002), 0.0005, at, turn);
    let bar = 0.0022;
    let trim = pile.of(Kind::White);
    for k in [-0.5, 0.5] {
        trim.cuboid(
            Vec3::new(bar, size.y + bar, 0.005),
            at + turn * Vec3::new(k * size.x, 0.0, 0.0),
            turn,
        );
        trim.cuboid(
            Vec3::new(size.x + 3.0 * bar, bar, 0.007),
            at + turn * Vec3::new(0.0, k * size.y, 0.0),
            turn,
        );
    }
    trim.cuboid(Vec3::new(bar * 0.6, size.y, 0.0035), at, turn);
    for y in [-0.17, 0.17] {
        let at = at + turn * Vec3::new(0.0, y * size.y, 0.0);
        trim.cuboid(Vec3::new(size.x, bar * 0.6, 0.0035), at, turn);
    }
    if round {
        let arch: Vec<Vec3> = (0..=8)
            .map(|i| {
                let a = i as f32 / 8.0 * PI;
                let flat = Vec3::new(a.cos(), 0.55 * a.sin(), 0.0) * (size.x * 0.5);
                at + turn * (flat + Vec3::new(0.0, size.y * 0.5, 0.001))
            })
            .collect();
        trim.bent(&arch, 0.0015, 4);
    }
}

/// The palm house: a low brick wall, iron ribs, glass between them, and a taller middle.
pub fn greenhouse(pile: &mut Pile) {
    let foot = on(GLASS);
    let (long, deep) = (0.27, 0.115);
    let wall = 0.032;
    for side in [-1.0, 1.0] {
        let brick = pile.of(Kind::Brick);
        brick.cuboid(
            Vec3::new(long * 2.0, wall + 0.03, 0.010),
            foot + Vec3::new(0.0, (wall - 0.03) * 0.5, side * deep),
            LEVEL,
        );
        brick.cuboid(
            Vec3::new(0.010, wall + 0.03, deep * 2.0),
            foot + Vec3::new(side * long, (wall - 0.03) * 0.5, 0.0),
            LEVEL,
        );
        pile.of(Kind::Stone).cuboid(
            Vec3::new(long * 2.0 + 0.016, 0.004, 0.016),
            foot + Vec3::new(0.0, wall, side * deep),
            LEVEL,
        );
    }
    let vault = |x: f32, high: f32, deep: f32, a: f32| {
        // Upright sides that lean over into a round roof.
        let (c, s) = (a.cos(), a.sin());
        foot + Vec3::new(
            x,
            wall + high * s.max(0.0).powf(0.72),
            deep * c.signum() * c.abs().powf(0.62),
        )
    };
    let shell = |pile: &mut Pile, x0: f32, x1: f32, high: f32, deep: f32, bays: usize| {
        for i in 0..=bays {
            let x = x0 + (x1 - x0) * i as f32 / bays as f32;
            let rib: Vec<Vec3> = (0..=14)
                .map(|k| vault(x, high, deep, k as f32 / 14.0 * PI))
                .collect();
            let thick = if i == 0 || i == bays { 0.0028 } else { 0.0017 };
            pile.of(Kind::White).bent(&rib, thick, 5);
        }
        for k in 1..8 {
            let a = k as f32 / 8.0 * PI;
            let (p, q) = (vault(x0, high, deep, a), vault(x1, high, deep, a));
            pile.of(Kind::White)
                .rod(p, q, if k == 4 { 0.0026 } else { 0.0011 }, 5);
        }
        pile.of(Kind::Glass).sheet(1, 22, |u, v| {
            (
                vault(x0 + (x1 - x0) * u, high, deep * 0.99, v * PI),
                [u * 8.0, v * 6.0],
            )
        });
        for (x, way) in [(x0, 1.0), (x1, -1.0)] {
            // The glazed gables.
            pile.of(Kind::Glass).sheet(1, 14, |u, v| {
                let p = vault(x, high, deep * 0.98, v * PI);
                let low = p.with_y(foot.y + wall);
                let at = if way > 0.0 {
                    low.lerp(p, u)
                } else {
                    p.lerp(low, u)
                };
                (at, [v * 4.0, u * 3.0])
            });
            for k in 1..6 {
                let p = vault(x, high, deep, k as f32 / 6.0 * PI);
                pile.of(Kind::White)
                    .rod(p.with_y(foot.y + wall), p, 0.0013, 4);
            }
        }
    };
    shell(pile, -long, -0.075, 0.098, deep, 7);
    shell(pile, 0.075, long, 0.098, deep, 7);
    shell(pile, -0.075, 0.075, 0.150, deep + 0.012, 6);
    // Finials, a door, and what grows in there.
    for x in [-long, -0.075, 0.075, long] {
        let high = if x.abs() < 0.1 { 0.150 } else { 0.098 };
        let top = foot + Vec3::new(x, wall + high, 0.0);
        pile.of(Kind::White)
            .cone(top, top + Vec3::Y * 0.016, 0.002, 0.0004, 6);
    }
    let door = foot + Vec3::new(0.0, 0.030, deep + 0.013);
    window(pile, door, LEVEL, Vec2::new(0.040, 0.058), true);
    pile.of(Kind::Stone).block(
        Vec3::new(0.09, 0.012, 0.03),
        0.002,
        foot + Vec3::new(0.0, 0.0, deep + 0.026),
        LEVEL,
    );
}

/// The Art Deco cinema, open to the sky: the front with its fin, the walls, and the house inside.
pub fn cinema(pile: &mut Pile) {
    let foot = on(CINEMA);
    let (hx, hz, wall) = (0.205, 0.255, 0.016);
    let high = 0.150;
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z);
    {
        let render = pile.of(Kind::Render);
        for side in [-1.0, 1.0] {
            render.cuboid(
                Vec3::new(wall, high + 0.03, hz * 2.0),
                at(side * hx, (high - 0.03) * 0.5, 0.0),
                LEVEL,
            );
            // Buttresses down the sides.
            for k in 0..6 {
                let z = -hz + 0.045 + k as f32 * 0.082;
                render.block(
                    Vec3::new(0.012, high + 0.012, 0.016),
                    0.002,
                    at(side * (hx + 0.012), high * 0.5 - 0.004, z),
                    LEVEL,
                );
            }
        }
        render.cuboid(
            Vec3::new(hx * 2.0, high + 0.05, wall),
            at(0.0, (high + 0.05) * 0.5 - 0.015, -hz),
            LEVEL,
        );
        // The front climbs to the fin in steps.
        for (x, wide, tall) in [
            (0.155, 0.10, 0.150),
            (-0.155, 0.10, 0.150),
            (0.078, 0.066, 0.170),
            (-0.078, 0.066, 0.170),
            (0.030, 0.034, 0.192),
            (-0.030, 0.034, 0.192),
        ] {
            render.block(
                Vec3::new(wide, tall + 0.03, 0.022 + (tall - 0.15) * 0.4),
                0.003,
                at(x, (tall - 0.03) * 0.5, hz),
                LEVEL,
            );
        }
        for k in -2_i32..=2 {
            let tall = 0.245 - (k.abs() as f32) * 0.014;
            render.block(
                Vec3::new(0.0048, tall, 0.045),
                0.0015,
                at(k as f32 * 0.0088, tall * 0.5, hz + 0.012),
                LEVEL,
            );
        }
    }
    // The canopy with its round nose, the letters over it, and the doors.
    pile.of(Kind::White).block(
        Vec3::new(0.26, 0.016, 0.050),
        0.006,
        at(0.0, 0.056, hz + 0.032),
        LEVEL,
    );
    for (i, wide) in [0.020, 0.016, 0.022, 0.012, 0.022].into_iter().enumerate() {
        let x = [-0.085, -0.050, 0.052, 0.078, 0.104][i];
        pile.of(Kind::Plush).block(
            Vec3::new(wide, 0.022, 0.004),
            0.001,
            at(x, 0.077, hz + 0.034),
            LEVEL,
        );
    }
    for x in [-0.075, -0.045, 0.045, 0.075] {
        window(
            pile,
            at(x, 0.024, hz + 0.013),
            LEVEL,
            Vec2::new(0.024, 0.044),
            false,
        );
    }
    for x in [-0.155, 0.155] {
        for y in [0.085, 0.112] {
            window(
                pile,
                at(x, y, hz + 0.012),
                LEVEL,
                Vec2::new(0.05, 0.015),
                false,
            );
        }
    }
    // Copings, so that the open top reads as walls and not as a box.
    let coping = pile.of(Kind::White);
    for side in [-1.0, 1.0] {
        coping.block(
            Vec3::new(0.024, 0.005, hz * 2.0),
            0.001,
            at(side * hx, high, 0.0),
            LEVEL,
        );
    }
    coping.block(
        Vec3::new(hx * 2.0, 0.005, 0.024),
        0.001,
        at(0.0, high + 0.02, -hz),
        LEVEL,
    );
    house(pile);
    projection(pile);
}

/// The projection box over the back rows, with the reel as its sign, and a lamp that lights it.
fn projection(pile: &mut Pile) {
    let foot = on(CINEMA);
    let at = |x: f32, y: f32, z: f32| foot + BOX + Vec3::new(x, y, z);
    let half = BOX_HALF;
    (pile.of(Kind::Render)).block(half * 2.0, 0.003, at(0.0, 0.0, 0.0), LEVEL);
    pile.of(Kind::White).block(
        Vec3::new(half.x * 2.0 + 0.014, 0.006, half.z * 2.0 + 0.014),
        0.002,
        at(0.0, half.y + 0.003, 0.0),
        LEVEL,
    );
    // Tarred, so that what stands on it stands out.
    pile.of(Kind::Dark).cuboid(
        Vec3::new(half.x * 2.0, 0.002, half.z * 2.0),
        at(0.0, half.y + 0.0065, 0.0),
        LEVEL,
    );
    // Its ports, that look down at the screen, and a window to the street.
    for x in [-0.030, 0.0, 0.030] {
        pile.of(Kind::Dark).cuboid(
            Vec3::new(0.013, 0.013, 0.002),
            at(x, 0.002, -half.z - 0.0005),
            LEVEL,
        );
    }
    for x in [-0.034, 0.034] {
        window(
            pile,
            at(x, 0.0, half.z + 0.001),
            LEVEL,
            Vec2::new(0.036, 0.026),
            false,
        );
    }
    let iron = pile.of(Kind::Iron);
    // Two posts carry what the walls do not.
    for z in [-0.040, 0.030] {
        let foot = at(-half.x + 0.006, 0.0, z);
        iron.rod(foot.with_y(foot.y - 0.17), foot, 0.0026, 6);
    }
    // The stand of the reel: a fork that holds it by its rim.
    let reel = reel_at();
    let turn = REEL_LEAN;
    for side in [-1.0, 1.0] {
        let hold = reel + turn * Vec3::new(side * 0.018, -REEL_R * 0.93, 0.0);
        iron.rod(at(side * 0.026, half.y, 0.0), hold, 0.0022, 6);
    }
    // The lamp on its bent arm.
    let bulb = lamp_at();
    iron.bent(
        &[
            at(0.052, half.y, 0.030),
            at(0.066, half.y + 0.060, 0.046),
            at(0.054, half.y + 0.130, 0.064),
            bulb + Vec3::new(0.004, 0.008, 0.0),
        ],
        0.0016,
        5,
    );
    let shade = [
        (0.014, -0.002),
        (0.0135, 0.0),
        (0.006, 0.009),
        (0.001, 0.010),
    ];
    iron.turned(&shade, 16, bulb, Quat::from_rotation_x(-0.5));
}

/// The bulb of the lamp over the tiny reel.
pub fn lamp_at() -> Vec3 {
    on(CINEMA) + BOX + Vec3::new(0.022, BOX_HALF.y + 0.126, 0.068)
}

/// The inside of the cinema: stage, screen, drapes, rows of seats, and the stand of the reel.
fn house(pile: &mut Pile) {
    let foot = on(CINEMA);
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z);
    // The floor rises towards the front of the building.
    let rake = |z: f32| 0.004 + (z + 0.12).max(0.0) * 0.075;
    pile.of(Kind::Timber).sheet(1, 6, |u, v| {
        let (x, z) = ((u - 0.5) * 0.39, 0.245 - v * 0.49);
        (at(x, rake(z), z), [x, z])
    });
    pile.of(Kind::Timber).block(
        Vec3::new(0.36, 0.022, 0.07),
        0.002,
        at(0.0, 0.011, -0.205),
        LEVEL,
    );
    pile.of(Kind::White).block(
        Vec3::new(0.21, 0.092, 0.003),
        0.001,
        at(0.0, 0.078, -0.232),
        LEVEL,
    );
    let plush = pile.of(Kind::Plush);
    for side in [-1.0, 1.0] {
        plush.sheet(20, 1, |u, v| {
            let x = side * (0.108 + 0.078 * u);
            let z = -0.224 + 0.0045 * (u * 44.0).sin();
            let v = if side > 0.0 { v } else { 1.0 - v };
            (at(x, 0.024 + 0.115 * v, z), [u, v])
        });
    }
    plush.block(
        Vec3::new(0.37, 0.018, 0.006),
        0.002,
        at(0.0, 0.133, -0.218),
        LEVEL,
    );
    for row in 0..8 {
        let z = -0.115 + row as f32 * 0.040;
        for side in [-1.0, 1.0] {
            for seat in 0..6 {
                let x = side * (0.034 + seat as f32 * 0.0245);
                let y = rake(z);
                plush.block(
                    Vec3::new(0.020, 0.022, 0.006),
                    0.002,
                    at(x, y + 0.016, z + 0.009),
                    Quat::from_rotation_x(0.18),
                );
                plush.block(
                    Vec3::new(0.020, 0.006, 0.018),
                    0.002,
                    at(x, y + 0.011, z - 0.002),
                    LEVEL,
                );
            }
        }
    }
    for k in 0..3 {
        // Wall lights.
        for side in [-1.0, 1.0] {
            let z = -0.09 + k as f32 * 0.12;
            pile.of(Kind::White).block(
                Vec3::new(0.004, 0.024, 0.010),
                0.0015,
                at(side * 0.195, 0.095, z),
                LEVEL,
            );
        }
    }
}

/// The long brick shed of the trams, with a light over its roof.
pub fn depot(pile: &mut Pile) {
    let foot = on(DEPOT);
    let (hx, hz) = (0.15, 0.345);
    let high = 0.095;
    let ridge = 0.155;
    let at = |x: f32, y: f32, z: f32| foot + Vec3::new(x, y, z);
    for side in [-1.0, 1.0] {
        pile.of(Kind::Brick).cuboid(
            Vec3::new(0.012, high + 0.03, hz * 2.0),
            at(side * hx, (high - 0.03) * 0.5, 0.0),
            LEVEL,
        );
        for k in 0..7 {
            let z = -hz + 0.048 + k as f32 * 0.099;
            let turn = Quat::from_rotation_y(side * FRAC_PI_2);
            window(
                pile,
                at(side * (hx + 0.0068), 0.052, z),
                turn,
                Vec2::new(0.044, 0.044),
                true,
            );
            pile.of(Kind::Brick).block(
                Vec3::new(0.012, high, 0.014),
                0.001,
                at(side * (hx + 0.008), high * 0.5, z - 0.0495),
                LEVEL,
            );
        }
        // The roof: slates, with a strip of glass along the top.
        let slope = |u: f32| {
            let x = side * (hx + 0.012) * (1.0 - u);
            Vec2::new(x, high + (ridge - high) * u)
        };
        for (kind, from, to, lift) in [
            (Kind::Slate, 0.0, 0.62, 0.0),
            (Kind::Glass, 0.62, 0.92, 0.0),
            (Kind::Slate, 0.92, 1.0, 0.004),
        ] {
            pile.of(kind).sheet(1, 1, |u, v| {
                let u = if side > 0.0 { u } else { 1.0 - u };
                let p = slope(from + (to - from) * u);
                let z = (v - 0.5) * 2.0 * (hz + 0.010);
                let z = -z;
                (at(p.x, p.y + lift, z), [z, u * 0.12])
            });
        }
        for k in 0..=14 {
            let z = -hz + k as f32 / 14.0 * hz * 2.0;
            let (p, q) = (slope(0.62), slope(0.94));
            pile.of(Kind::White)
                .rod(at(p.x, p.y + 0.001, z), at(q.x, q.y + 0.001, z), 0.0014, 4);
        }
        // The gutter.
        let p = slope(0.0);
        pile.of(Kind::Iron)
            .rod(at(p.x, p.y, -hz - 0.01), at(p.x, p.y, hz + 0.01), 0.003, 6);
    }
    // The two gables: the back one shut, the front one with a gate for the tram.
    for (z, open) in [(-hz, false), (hz, true)] {
        let gable = |x: f32| high + (ridge - high) * (1.0 - (x / hx).abs());
        let gate = 0.047;
        let mut spans = vec![(-hx, -gate, 0.0), (gate, hx, 0.0)];
        spans.push((-gate, gate, if open { 0.082 } else { 0.0 }));
        for (x0, x1, low) in spans {
            pile.of(Kind::Brick).sheet(8, 1, |u, v| {
                let x = x0 + (x1 - x0) * u;
                (
                    at(
                        x,
                        low - 0.02 * f32::from(u8::from(low == 0.0)) + (gable(x) - low) * v,
                        z + 0.004,
                    ),
                    [x, v * 0.1],
                )
            });
            pile.of(Kind::Brick).sheet(8, 1, |u, v| {
                let x = x1 + (x0 - x1) * u;
                (at(x, low + (gable(x) - low) * v, z - 0.004), [x, v * 0.1])
            });
        }
        if open {
            let trim = pile.of(Kind::Stone);
            for k in [-1.0, 1.0] {
                trim.cuboid(
                    Vec3::new(0.008, 0.086, 0.014),
                    at(k * gate, 0.043, z),
                    LEVEL,
                );
            }
            trim.cuboid(Vec3::new(0.106, 0.010, 0.014), at(0.0, 0.086, z), LEVEL);
        }
        let clock = at(0.0, 0.118, z + if open { 0.006 } else { -0.006 });
        let out = if open { Vec3::Z } else { Vec3::NEG_Z };
        pile.of(Kind::White)
            .rod(clock, clock + out * 0.003, 0.016, 20);
        pile.of(Kind::Iron)
            .ring(clock + out * 0.002, Vec3::Z, 0.016, 0.0016);
    }
    // Dark inside, and a floor.
    pile.of(Kind::Dark).cuboid(
        Vec3::new(hx * 1.9, 0.002, hz * 1.95),
        at(0.0, 0.0005, 0.0),
        LEVEL,
    );
}
