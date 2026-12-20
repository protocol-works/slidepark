//! What was delivered and never built in: pipes and slide sections on pallets, cable drums,
//! bags of cement, bundles of bar and stacks of shuttering.

use std::f32::consts::{FRAC_PI_2, PI, TAU};

use relic::prelude::*;

use super::kit::{self, Batch, Rng, sheet, smooth};
use super::shell::towards;
use super::{Set, TUBE, WALL_Z};
use crate::interact::kit::Parts;
use crate::zone::Collider;

/// The colours of the pipework, red, blue and yellow, then the two nobody ordered.
pub const COLOURS: [u32; 5] = [0xb23026, 0x235f9e, 0xd9a520, 0x3f8a4c, 0xd9d7cf];

/// Builds all of it.
pub fn build(set: &mut Set<'_, '_>) {
    pipes(set);
    sections(set);
    drums(set);
    cement(set);
    shuttering(set);
    coil(set);
}

/// A coil of yellow land drain beside the way out, its end sprung loose.
fn coil(set: &mut Set<'_, '_>) {
    const PIPE: f32 = 0.048;
    let middle = Vec3::new(-4.25, 0.0, -10.75);
    let rounds = 7.0_f32;
    let steps = 7 * 26;
    let mut line: Vec<Vec3> = (0..=steps)
        .map(|k| {
            let t = k as f32 / steps as f32 * rounds;
            let a = t * TAU + 0.6;
            // Laid in two rows, the upper one slumped to one side.
            let (row, n) = if t < 4.0 { (0.0, t) } else { (1.0, t - 4.0) };
            let r = 0.36 + n * PIPE * 2.05 + row * 0.05 + 0.012 * (a * 1.7).sin();
            let rise = PIPE * (1.0 + 1.75 * kit::smooth(0.0, 0.5, t - 3.75));
            middle
                + Vec3::new(
                    a.cos() * r + row * 0.03,
                    rise + 0.006 * (a * 2.3).sin().abs(),
                    a.sin() * r,
                )
        })
        .collect();
    // The loose end comes down off the coil and lies on the floor.
    let (end, before) = (line[line.len() - 1], line[line.len() - 2]);
    let along = (end - before).with_y(0.0).normalize_or(Vec3::X);
    for k in 1..=10 {
        let t = k as f32 / 10.0;
        let y = PIPE + (end.y - PIPE) * (1.0 - kit::smooth(0.0, 0.7, t));
        line.push((end + along * (t * 0.75)).with_y(y) + Vec3::new(0.0, 0.0, 0.10 * t * t));
    }
    let mut drain = Batch::new();
    drain.add(&kit::wire(&line, PIPE, 9), Mat4::IDENTITY);
    set.detail(drain, set.stuff.paint(0xc79a24), "land-drain");
    // The twine that holds it, over and under.
    let mut twine = Batch::new();
    for a in [0.4_f32, 2.5, 4.6] {
        let d = Vec3::new(a.cos(), 0.0, a.sin());
        let (near, far) = (middle + d * 0.30, middle + d * 0.83);
        let over = [
            near.with_y(0.004),
            near.with_y(0.15),
            (near.lerp(far, 0.5)).with_y(0.195),
            far.with_y(0.12),
            far.with_y(0.004),
        ];
        twine.add(&kit::wire(&over, 0.0045, 5), Mat4::IDENTITY);
    }
    set.trim(twine, set.stuff.matt(0x2f6fa8), "land-drain-twine");
    set.colliders.push(Collider::cylinder(middle, 0.72, 0.2));
}

/// The boards and blocks of a pallet, 1.2 by 1.0 m, standing on `at`, and the height of its top.
pub fn pallet(wood: &mut Batch, at: Vec3, yaw: f32, seed: u32) -> f32 {
    let mut rng = Rng::new(seed);
    let turn = Quat::from_rotation_y(yaw);
    let mut board = |size: Vec3, p: Vec3| {
        let wonky = turn * Quat::from_rotation_y(rng.jitter(0.006));
        wood.block(size, 0.004, at + turn * p, wonky);
    };
    for z in [-0.45_f32, 0.0, 0.45] {
        board(Vec3::new(1.2, 0.022, 0.1), Vec3::new(0.0, 0.011, z));
        for x in [-0.53_f32, 0.0, 0.53] {
            board(Vec3::new(0.14, 0.078, 0.1), Vec3::new(x, 0.061, z));
        }
        board(Vec3::new(1.2, 0.022, 0.1), Vec3::new(0.0, 0.111, z));
    }
    for k in 0..7 {
        let x = -0.55 + k as f32 * 1.1 / 6.0;
        board(Vec3::new(0.1, 0.022, 1.0), Vec3::new(x, 0.133, 0.0));
    }
    0.144
}

/// Two stacks of pipe, strapped, each on a pair of pallets.
fn pipes(set: &mut Set<'_, '_>) {
    let mut wood = Batch::new();
    let mut bands = Batch::new();
    let mut runs: Vec<Batch> = COLOURS.iter().map(|_| Batch::new()).collect();
    let mut rng = Rng::new(14);
    const R: f32 = 0.11;
    const LONG: f32 = 2.9;
    let tube = kit::hollow(R, 0.008, LONG, 22);
    // `(middle, heading of the pipes, rows, colours from the bottom row)`
    let stacks = [
        (
            Vec3::new(11.45, 0.0, 5.2),
            0.10_f32,
            [8_usize, 7, 6],
            [1_usize, 1, 0],
        ),
        (Vec3::new(5.6, 0.0, 10.3), -0.04, [8, 7, 4], [2, 3, 2]),
    ];
    for (n, (at, yaw, rows, colours)) in stacks.into_iter().enumerate() {
        let turn = Quat::from_rotation_y(yaw);
        let mut top = 0.0;
        for x in [-0.72_f32, 0.72] {
            let p = at + turn * Vec3::new(x, 0.0, 0.0);
            top = pallet(
                &mut wood,
                p,
                yaw + FRAC_PI_2,
                40 + n as u32 * 2 + (x > 0.0) as u32,
            );
        }
        // They are a little wider than the pallet: two battens carry the outer ones.
        for x in [-0.95_f32, 0.0, 0.95] {
            wood.block(
                Vec3::new(0.09, 0.045, 1.94),
                0.004,
                at + turn * Vec3::new(x, top + 0.0225, 0.0),
                turn,
            );
        }
        let base = top + 0.045 + R;
        for (row, &count) in rows.iter().enumerate() {
            for k in 0..count {
                let z = (k as f32 - (count - 1) as f32 * 0.5) * (2.0 * R + 0.002);
                let y = base + row as f32 * R * 1.735;
                let slip = rng.jitter(0.05);
                let spin = Quat::from_rotation_x(rng.range(0.0, TAU));
                runs[colours[row]].at(&tube, at + turn * Vec3::new(slip, y, z), turn * spin);
            }
        }
        // Wedges hold the bottom row, steel bands all of it.
        let half = rows[0] as f32 * R;
        for x in [-0.95_f32, 0.95] {
            for side in [-1.0_f32, 1.0] {
                let p = at + turn * Vec3::new(x, top + 0.075, side * (half + 0.045));
                wood.block(
                    Vec3::new(0.08, 0.07, 0.10),
                    0.006,
                    p,
                    turn * Quat::from_rotation_x(side * 0.5),
                );
            }
        }
        let last = rows.len() - 1;
        let high = base + last as f32 * R * 1.735;
        let peak = rows[last] as f32 * R;
        for x in [-0.6_f32, 0.6] {
            let mut band = Parts::new();
            let p = |y: f32, z: f32| at + turn * Vec3::new(x, y, z);
            let g = 0.004;
            band.strap(
                &[
                    p(top + 0.06, half + 0.02),
                    p(base, half + g),
                    p(base + R * 0.6, half - R * 0.10 + g),
                    p(high + R * 0.5, peak - R * 0.12 + g),
                    p(high + R * 0.92, peak - R * 0.62),
                    p(high + R + g, peak - R),
                    p(high + R + g, -peak + R),
                    p(high + R * 0.92, -peak + R * 0.62),
                    p(high + R * 0.5, -peak + R * 0.12 - g),
                    p(base + R * 0.6, -half + R * 0.10 - g),
                    p(base, -half - g),
                    p(top + 0.06, -half - 0.02),
                ],
                turn * Vec3::X,
                0.019,
                0.0012,
            );
            bands.parts(band);
            bands.block(
                Vec3::new(0.026, 0.005, 0.04),
                0.0015,
                p(high + R + 0.006, 0.1),
                turn,
            );
        }
        set.colliders.push(Collider::cuboid_yaw(
            at + Vec3::Y * ((high + R) * 0.5),
            Vec3::new(LONG, high + R, rows[0] as f32 * 2.0 * R + 0.02),
            yaw,
        ));
    }
    set.detail(wood, set.mats.sawn.with_color_hex(0xf0dcb8), "pallets");
    set.trim(bands, set.mats.galv, "bands");
    for (run, colour) in runs.into_iter().zip(COLOURS) {
        let look = set
            .mats
            .fibre
            .with_color_hex(colour)
            .with_uv_scale(0.9, 0.9);
        set.detail(run, look, "stacked-pipe");
    }
}

/// Lengths of slide that were never hung: half tubes nested in each other on timbers, and one
/// whole length standing on its flange.
fn sections(set: &mut Set<'_, '_>) {
    let wall = 0.014;
    let long = 2.4;
    let mut wood = Batch::new();
    let mut steel = Batch::new();
    let [red, _, _, green, _] =
        COLOURS.map(|hex| set.mats.fibre.with_color_hex(hex).with_uv_scale(0.9, 0.9));
    let yellow = set.mats.fibre.with_color_hex(super::slides::YELLOW);

    // Half pipes lying open side up, one in another, against the right wall.
    let at = Vec3::new(13.1, 0.0, 9.4);
    let yaw = 0.06_f32;
    let turn = Quat::from_rotation_y(yaw + FRAC_PI_2);
    for x in [-0.8_f32, 0.8] {
        wood.block(
            Vec3::new(0.14, 0.14, 1.5),
            0.006,
            at + turn * Vec3::new(x, 0.07, 0.0),
            turn,
        );
        for side in [-1.0_f32, 1.0] {
            let p = at + turn * Vec3::new(x, 0.20, side * 0.44);
            wood.block(
                Vec3::new(0.12, 0.16, 0.16),
                0.006,
                p,
                turn * Quat::from_rotation_x(side * 0.55),
            );
        }
    }
    let half_pipe = |r: f32| {
        // Out along the flange, down round the belly and up again, with a rolled edge.
        let point = |u: f32, v: f32| {
            let a = PI + PI * u;
            let lip = smooth(0.0, 0.035, u.min(1.0 - u));
            let grow = r + (1.0 - lip) * 0.07;
            (
                Vec3::new((v - 0.5) * long, a.sin() * r, a.cos() * grow),
                [v * long, a * r],
            )
        };
        sheet(48, 3, point)
    };
    for (k, look) in [red, green, red].into_iter().enumerate() {
        let lift = 0.15 + TUBE + wall + k as f32 * 0.085;
        let slip = [0.0_f32, 0.06, -0.05][k];
        let mut shell = Batch::new();
        for (r, way) in [(TUBE + wall, -1.0_f32), (TUBE, 1.0)] {
            let mut mesh = half_pipe(r);
            for v in &mut mesh.vertices {
                let inward = -Vec3::new(0.0, v.pos[1], v.pos[2]);
                if Vec3::from(v.normal).dot(inward) * way < 0.0 {
                    v.normal = v.normal.map(|n| -n);
                }
            }
            kit::fix_winding(&mut mesh);
            shell.at(&mesh, at + Vec3::Y * lift + turn * Vec3::X * slip, turn);
        }
        // The flanges at both ends, half rings with their bolt holes plugged by tape.
        for end in [-1.0_f32, 1.0] {
            let mut rim = Parts::new();
            let arc: Vec<Vec3> = (0..=24)
                .map(|j| {
                    let a = PI + PI * j as f32 / 24.0;
                    let p = Vec3::new(
                        end * (long * 0.5 - 0.012) + slip,
                        a.sin() * (TUBE + 0.045),
                        a.cos() * (TUBE + 0.045),
                    );
                    at + Vec3::Y * lift + turn * p
                })
                .collect();
            rim.strap(&arc, turn * Vec3::X, 0.022, 0.075);
            shell.parts(rim);
        }
        set.detail(shell, look, "slide-half");
    }
    set.colliders.push(Collider::cuboid_yaw(
        at + Vec3::Y * 0.64,
        Vec3::new(1.94, 1.28, long + 0.1),
        yaw,
    ));

    // A whole length on end, in the corner.
    let at = Vec3::new(13.5, 0.0, -10.2);
    let high = 1.9;
    let mut shell = Batch::new();
    let r = TUBE + wall;
    shell.at(
        &kit::lathe(
            &[
                (r + 0.085, 0.0),
                (r + 0.085, 0.022),
                (r + 0.012, 0.028),
                (r, 0.05),
                (r, high - 0.05),
                (r + 0.012, high - 0.028),
                (r + 0.085, high - 0.022),
                (r + 0.085, high),
                (TUBE, high),
                (TUBE, 0.0),
            ],
            56,
        ),
        at,
        Quat::IDENTITY,
    );
    set.detail(shell, yellow, "slide-length");
    for k in 0..24 {
        let a = (k as f32 + 0.5) / 24.0 * TAU;
        let p = at
            + Vec3::new(
                a.cos() * (TUBE + 0.06),
                high + 0.0005,
                a.sin() * (TUBE + 0.06),
            );
        steel.rod(p - Vec3::Y * 0.001, p + Vec3::Y * 0.0012, 0.011, 10);
    }
    set.trim(steel, set.stuff.matt(0x111212), "slide-holes");
    set.colliders.push(Collider::cylinder(at, TUBE + 0.1, high));
    set.detail(wood, set.mats.timber, "slide-timbers");
}

/// Cable drums: one standing on its rim, one lying down as somebody's table.
fn drums(set: &mut Set<'_, '_>) {
    let (mut wood, mut cable, mut steel) = (Batch::new(), Batch::new(), Batch::new());
    let disc = |r: f32, t: f32| {
        kit::lathe(
            &[
                (0.0, -t),
                (r - 0.006, -t),
                (r, -t + 0.006),
                (r, t - 0.006),
                (r - 0.006, t),
                (0.0, t),
            ],
            56,
        )
    };
    for (at, turn, r, wide, full) in [
        (
            Vec3::new(8.4, 0.62, 10.6),
            Quat::from_rotation_y(0.5) * Quat::from_rotation_x(FRAC_PI_2),
            0.62_f32,
            0.62_f32,
            0.46_f32,
        ),
        (
            Vec3::new(-8.3, 0.27, 4.9),
            Quat::from_rotation_y(0.9),
            0.48,
            0.46,
            0.22,
        ),
    ] {
        for end in [-1.0_f32, 1.0] {
            let mut flange = disc(r, 0.019);
            // Boards across it, not rings round it.
            for v in &mut flange.vertices {
                v.uv = [v.pos[0] + end, v.pos[2] + r];
            }
            wood.at(
                &flange,
                at + turn * Vec3::Y * (end * (wide * 0.5 - 0.02)),
                turn,
            );
            let mut second = disc(r * 0.97, 0.010);
            for v in &mut second.vertices {
                v.uv = [v.pos[2] + r, v.pos[0] + end];
            }
            wood.at(
                &second,
                at + turn * Vec3::Y * (end * (wide * 0.5 - 0.048)),
                turn,
            );
            let plate = at + turn * Vec3::Y * (end * (wide * 0.5));
            let hub = turn * Vec3::Y * end;
            steel.rod(plate, plate + hub * 0.006, 0.075, 20);
            steel.rod(plate + hub * 0.004, plate + hub * 0.010, 0.034, 16);
            for k in 0..6 {
                let a = k as f32 / 6.0 * TAU;
                let p = plate + turn * (Vec3::new(a.cos(), 0.0, a.sin()) * r * 0.46);
                steel.rod(p, p + hub * 0.012, 0.014, 6);
            }
        }
        wood.at(
            &kit::lathe(
                &[(full * 0.55, -wide * 0.46), (full * 0.55, wide * 0.46)],
                30,
            ),
            at,
            turn,
        );
        // The cable, turn by turn.
        let (gauge, turns) = (0.019_f32, ((wide - 0.14) / 0.038) as usize);
        for k in 0..turns {
            let y = -(wide - 0.14) * 0.5 + (k as f32 + 0.5) * 0.038;
            // Only its outer half is to be seen.
            let lay: [(f32, f32); 5] = std::array::from_fn(|n| {
                let (s, c) = ((n as f32 / 4.0 - 0.5) * PI).sin_cos();
                (full - gauge + gauge * c, gauge * s)
            });
            cable.at(&kit::lathe(&lay, 28), at + turn * Vec3::Y * y, turn);
        }
        let mut tail = Parts::new();
        let side = turn * Vec3::X;
        if r > 0.5 {
            let p = at + side * -(full - gauge);
            tail.bent(
                &[
                    p + Vec3::Y * 0.12,
                    p - Vec3::Y * 0.10,
                    Vec3::new(p.x, 0.12, p.z) + side * 0.03,
                    Vec3::new(p.x, gauge, p.z) - side * 0.12,
                    Vec3::new(p.x, gauge, p.z) - side * 0.42 + Vec3::Z * 0.1,
                    Vec3::new(p.x, gauge, p.z) - side * 0.60 + Vec3::Z * 0.34,
                ],
                gauge,
                12,
            );
            set.colliders
                .push(Collider::cuboid_yaw(at, Vec3::new(1.2, 1.24, wide), 0.5));
            for s in [-1.0_f32, 1.0] {
                let p = Vec3::new(at.x, 0.045, at.z) + side * (s * 0.36);
                wood.block(
                    Vec3::new(0.16, 0.09, 0.5),
                    0.006,
                    p,
                    Quat::from_rotation_y(0.5) * Quat::from_rotation_z(s * 0.3),
                );
            }
        } else {
            set.colliders
                .push(Collider::cylinder(at.with_y(0.0), r, wide + 0.04));
        }
        cable.parts(tail);
    }
    set.detail(wood, set.mats.sawn.with_color_hex(0xf0dcb8), "drums");
    set.trim(cable, set.stuff.matt(0x1b1c1e), "drum-cable");
    set.trim(steel, set.mats.galv, "drum-plates");
}

/// A pallet of cement in paper bags, hardened where they lie, one burst.
fn cement(set: &mut Set<'_, '_>) {
    let mut wood = Batch::new();
    let mut paper = Batch::new();
    let at = Vec3::new(3.0, 0.0, 10.9);
    let yaw = 0.03;
    let top = pallet(&mut wood, at, yaw, 71);
    let mut rng = Rng::new(33);
    let bag = |seed: f32| {
        // A pillow: flat where it lies, sagging at the corners, pinched at its sewn ends.
        let point = |u: f32, v: f32| {
            let a = u * TAU;
            let x = v * 2.0 - 1.0;
            let pinch = (1.0 - x.abs().powi(7)).max(0.0).powf(0.35);
            let (c, s) = (a.cos(), a.sin());
            let square = |q: f32| q.signum() * q.abs().powf(0.42);
            let y = square(s) * 0.062 * (0.18 + 0.82 * pinch);
            let z = square(c) * 0.20 * (0.93 + 0.07 * pinch);
            let wave = 0.004 * ((x * 9.0 + seed).sin() + (z * 31.0 + seed * 2.0).sin());
            (Vec3::new(x * 0.31, y + wave, z), [x * 0.31, a * 0.11])
        };
        let mut mesh = sheet(18, 7, point);
        for v in &mut mesh.vertices {
            let p = Vec3::from(v.pos);
            if Vec3::from(v.normal).dot(Vec3::new(0.0, p.y * 4.0, p.z)) < 0.0 {
                v.normal = v.normal.map(|n| -n);
            }
        }
        kit::fix_winding(&mut mesh);
        mesh
    };
    let turn = Quat::from_rotation_y(yaw);
    for layer in 0..5 {
        for k in 0..5 {
            if layer == 4 && k > 2 {
                continue;
            }
            let crossed = layer % 2 == 1;
            let (p, lie) = if k < 3 {
                (
                    Vec3::new(-0.29 + rng.jitter(0.01), 0.0, (k as f32 - 1.0) * 0.335),
                    0.0,
                )
            } else {
                (
                    Vec3::new(0.24 + rng.jitter(0.01), 0.0, (k as f32 - 3.5) * 0.56),
                    FRAC_PI_2,
                )
            };
            let p = if crossed {
                Vec3::new(-p.x, 0.0, p.z)
            } else {
                p
            };
            let y = top + 0.060 + layer as f32 * 0.113;
            let q = turn * Quat::from_rotation_y(lie + rng.jitter(0.05));
            paper.at(&bag(rng.range(0.0, 9.0)), at + turn * p + Vec3::Y * y, q);
        }
    }
    let loose = Vec3::new(4.15, 0.066, 11.0);
    paper.at(&bag(4.0), loose, Quat::from_rotation_y(1.1));
    // What ran out of it and set.
    let heap = |u: f32, v: f32| {
        let a = u * TAU;
        let r = v * (0.30 + 0.07 * (a * 3.0 + 1.0).sin() + 0.04 * (a * 7.0).sin());
        let y = 0.075 * (1.0 - v).powf(1.2) + 0.002;
        (
            Vec3::new(
                loose.x + 0.30 + r * a.cos(),
                y,
                loose.z - 0.16 + r * a.sin(),
            ),
            [r * a.cos(), r * a.sin()],
        )
    };
    let mut spill = Batch::new();
    spill.add(&towards(sheet(36, 8, heap), Vec3::Y), Mat4::IDENTITY);
    set.trim(spill, set.mats.formed, "cement-spill");
    set.detail(wood, set.mats.sawn.with_color_hex(0xf0dcb8), "pallets");
    let kraft = set
        .mats
        .card
        .with_color_hex(0xe9e4da)
        .with_uv_scale(0.6, 0.6)
        .with_normal_scale(0.10)
        .with_roughness(0.85);
    set.detail(paper, kraft, "cement-bags");
    set.colliders.push(Collider::cuboid_yaw(
        at + Vec3::Y * 0.36,
        Vec3::new(1.2, 0.72, 1.0),
        yaw,
    ));
    set.colliders
        .push(Collider::cuboid_yaw(loose, Vec3::new(0.6, 0.12, 0.38), 1.1));
}

/// Sheets of shuttering ply, a bundle of bar and a roll of mesh under the deck and by the wall.
fn shuttering(set: &mut Set<'_, '_>) {
    let mut rng = Rng::new(91);
    let (mut ply, mut bearers, mut bars, mut ties) =
        (Batch::new(), Batch::new(), Batch::new(), Batch::new());
    let at = Vec3::new(-13.2, 0.0, -9.6);
    for x in [-0.9_f32, 0.0, 0.9] {
        bearers.block(
            Vec3::new(0.09, 0.09, 1.2),
            0.004,
            at + Vec3::new(x, 0.045, 0.0),
            Quat::IDENTITY,
        );
    }
    for k in 0..17 {
        let p = at
            + Vec3::new(
                rng.jitter(0.015),
                0.10 + k as f32 * 0.0185,
                rng.jitter(0.015),
            );
        ply.cuboid(
            Vec3::new(2.44, 0.018, 1.22),
            p,
            Quat::from_rotation_y(rng.jitter(0.006)),
        );
    }
    let high = 0.09 + 17.0 * 0.0185;
    set.colliders.push(Collider::cuboid(
        at + Vec3::Y * high * 0.5,
        Vec3::new(2.44, high, 1.22),
    ));
    // Two sheets leaning on the wall behind.
    for k in 0..2 {
        let lean = Quat::from_rotation_x(-0.16 - 0.03 * k as f32);
        let p = Vec3::new(
            -10.9 + 0.3 * k as f32,
            0.60,
            -WALL_Z + 0.135 + 0.04 * k as f32,
        );
        ply.cuboid(Vec3::new(1.5, 1.22, 0.018), p, lean);
    }
    set.colliders.push(Collider::cuboid(
        Vec3::new(-10.75, 0.6, -WALL_Z + 0.12),
        Vec3::new(1.85, 1.22, 0.36),
    ));

    // Bar in a bundle, on timbers, along the front wall.
    let at = Vec3::new(10.2, 0.0, 11.35);
    for x in [-1.9_f32, 0.0, 1.9] {
        bearers.block(
            Vec3::new(0.09, 0.09, 0.5),
            0.004,
            at + Vec3::new(x, 0.045, 0.0),
            Quat::IDENTITY,
        );
    }
    for k in 0..30 {
        let (row, col) = (k / 8, k % 8);
        let p = at
            + Vec3::new(
                rng.jitter(0.16),
                0.10 + row as f32 * 0.017,
                -0.075 + col as f32 * 0.0205 + (row % 2) as f32 * 0.01,
            );
        let bow = rng.jitter(0.008);
        let mut bar = Parts::new();
        bar.rod(p + Vec3::X * 2.6999, p + Vec3::X * 2.7, 0.008, 6);
        bar.rod(p - Vec3::X * 2.7, p - Vec3::X * 2.6999, 0.008, 6);
        bars.parts(bar);
        let run = [
            p - Vec3::X * 2.7,
            p + Vec3::new(-0.9, -0.004, bow),
            p + Vec3::new(0.9, -0.004, bow),
            p + Vec3::X * 2.7,
        ];
        bars.add(&kit::wire(&run, 0.008, 6), Mat4::IDENTITY);
    }
    for x in [-1.4_f32, 0.3, 1.8] {
        let mut tie = Parts::new();
        tie.ring(at + Vec3::new(x, 0.122, 0.0), Vec3::X, 0.092, 0.0022);
        ties.parts(tie);
    }
    set.colliders.push(Collider::cuboid(
        at + Vec3::Y * 0.08,
        Vec3::new(5.4, 0.16, 0.3),
    ));
    set.detail(ply, set.mats.ply, "shuttering");
    set.detail(bearers, set.mats.timber, "bearers");
    set.detail(bars, set.mats.rust, "bar-bundle");
    set.trim(ties, set.mats.galv, "bar-ties");
}
