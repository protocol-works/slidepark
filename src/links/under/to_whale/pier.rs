//! The pier: timber on piles, with its lamps lit, standing in the hollow the beach falls away
//! into. The trough starts above its boards and ends under them.

use relic::prelude::*;

use super::drowned::{Look, Water};
use crate::assets::uv::rounded_box_m;
use crate::interact::kit::Parts;
use crate::links::meshkit::{Batch, hash1};
use crate::links::under::to_cistern::stretch::{empty, moved, patch};

/// The boards, counted from the trough's centre where the straight starts: their height, their
/// edges to the rider's right, and where they start and end along it.
pub(super) const DECK: f32 = -0.78;
pub(super) const SIDES: (f32, f32) = (3.5, 6.5);
pub(super) const ENDS: (f32, f32) = (-3.0, 33.4);
/// The lamps: the first one's place along the straight, the distance between them, how many.
pub(super) const LAMPS: (f32, f32, u32) = (3.6, 7.0, 5);
/// The middle of their globes: height, and place across.
pub(super) const LIGHT: (f32, f32) = (DECK + 2.72, SIDES.0 + 0.14);
/// Between two pairs of piles.
const BENT: f32 = 3.5;
/// Width of a board, with its gap.
const BOARD: f32 = 0.172;

/// What the pier is built of, by material.
struct Timber {
    wood: Batch,
    iron: Batch,
    bulbs: Batch,
    canvas: Batch,
    halo: MeshData,
}

/// A squared timber from `a` to `b`, `size` across and high.
fn beam(out: &mut Batch, a: Vec3, b: Vec3, size: Vec2, grain: f32) {
    let way = b - a;
    let long = way.length();
    let turn = Quat::from_rotation_arc(Vec3::X, way / long.max(1e-3));
    let mut mesh = rounded_box_m(Vec3::new(long, size.y, size.x), 0.012, 1);
    for v in &mut mesh.vertices {
        // The grain runs along it, and no two timbers show the same knots.
        v.uv = [
            v.pos[0] * 0.5 + grain * 7.3,
            (v.pos[1] + v.pos[2]) * 1.0 + grain * 3.1,
        ];
    }
    out.append(&mesh, Mat4::from_rotation_translation(turn, a.midpoint(b)));
}

/// The piles and all that ties them together, down to the sand at `ground`.
fn piles(out: &mut Timber, ground: &dyn Fn(f32, f32) -> f32) {
    let (near, far) = (SIDES.0 + 0.3, SIDES.1 - 0.3);
    let count = ((ENDS.1 - ENDS.0 - 0.8) / BENT) as u32;
    let head = DECK - 0.34;
    for k in 0..=count {
        let x = ENDS.0 + 0.4 + BENT * k as f32;
        let mut feet = [0.0; 2];
        for (i, z) in [near, far].into_iter().enumerate() {
            let seed = k * 2 + i as u32;
            let foot = ground(x, z) - 0.4;
            feet[i] = foot;
            let lean = (hash1(seed, 31) - 0.5) * 0.12;
            let mut pile = Parts::new();
            pile.cone(
                Vec3::new(x + lean, foot, z),
                Vec3::new(x, head, z),
                0.165,
                0.14,
                14,
            );
            let mut mesh = pile.mesh();
            for v in &mut mesh.vertices {
                v.uv = [v.pos[1] * 0.5 + hash1(seed, 32) * 5.0, v.uv[0]];
            }
            out.wood.append(&mesh, Mat4::IDENTITY);
            let mut bands = Parts::new();
            for y in [head - 0.18, head - 1.5] {
                bands.turned(
                    &[(0.0, 0.0), (0.158, 0.0), (0.158, 0.06), (0.0, 0.06)],
                    18,
                    Vec3::new(x, y, z),
                    Quat::IDENTITY,
                );
            }
            out.iron.append(&bands.mesh(), Mat4::IDENTITY);
        }
        let grain = hash1(k, 33);
        beam(
            &mut out.wood,
            Vec3::new(x, head + 0.02, near - 0.42),
            Vec3::new(x, head + 0.02, far + 0.42),
            Vec2::new(0.2, 0.2),
            grain,
        );
        // A cross of braces between the two, bolted one behind the other.
        let low = (feet[0].max(feet[1]) + 0.8).max(head - 3.4);
        for (a, b, off) in [(near, far, 0.17), (far, near, -0.17)] {
            beam(
                &mut out.wood,
                Vec3::new(x + off, head - 0.35, a),
                Vec3::new(x + off, low, b),
                Vec2::new(0.06, 0.15),
                grain + off,
            );
        }
        if k < count {
            for z in [near, far] {
                let mut tie = Parts::new();
                tie.rod(
                    Vec3::new(x, head - 1.47, z),
                    Vec3::new(x + BENT, head - 1.47, z),
                    0.02,
                    6,
                );
                out.iron.append(&tie.mesh(), Mat4::IDENTITY);
            }
        }
    }
}

/// The joists and the boards: one or two of those have gone, and some have sprung.
fn boards(out: &mut Timber) {
    for (i, z) in [SIDES.0 + 0.2, (SIDES.0 + SIDES.1) * 0.5, SIDES.1 - 0.2]
        .into_iter()
        .enumerate()
    {
        beam(
            &mut out.wood,
            Vec3::new(ENDS.0, DECK - 0.13, z),
            Vec3::new(ENDS.1, DECK - 0.13, z),
            Vec2::new(0.1, 0.18),
            i as f32,
        );
    }
    for k in 0..((ENDS.1 - ENDS.0) / BOARD) as u32 {
        let roll = hash1(k, 34);
        if roll < 0.025 {
            continue;
        }
        let x = ENDS.0 + BOARD * (k as f32 + 0.5);
        let out_by = 0.05 * hash1(k, 35);
        let sprung = if roll > 0.96 { 0.05 } else { 0.0 };
        beam(
            &mut out.wood,
            Vec3::new(x, DECK - 0.02, SIDES.0 - out_by),
            Vec3::new(x, DECK - 0.02 + sprung, SIDES.1 + out_by),
            Vec2::new(BOARD - 0.016, 0.038),
            roll * 11.0,
        );
    }
}

/// The railing on both sides and across the end: cast posts, a wooden rail and two of iron.
fn railing(out: &mut Timber) {
    let post = |iron: &mut Batch, at: Vec3| {
        let mut p = Parts::new();
        p.turned(
            &[
                (0.0, 0.0),
                (0.07, 0.0),
                (0.07, 0.02),
                (0.045, 0.05),
                (0.03, 0.1),
                (0.024, 0.45),
                (0.04, 0.48),
                (0.04, 0.52),
                (0.024, 0.55),
                (0.021, 0.95),
                (0.038, 0.985),
                (0.0, 1.0),
            ],
            12,
            at,
            Quat::IDENTITY,
        );
        iron.append(&p.mesh(), Mat4::IDENTITY);
    };
    let run = |out: &mut Timber, a: Vec3, b: Vec3, grain: f32| {
        let long = (b - a).length();
        let count = (long / 1.75).round().max(1.0) as u32;
        for k in 0..=count {
            post(&mut out.iron, a.lerp(b, k as f32 / count as f32));
        }
        let up = |p: Vec3, h: f32| p + Vec3::Y * h;
        beam(
            &mut out.wood,
            up(a, 1.02),
            up(b, 1.02),
            Vec2::new(0.1, 0.05),
            grain,
        );
        let mut rails = Parts::new();
        for h in [0.5, 0.77, 0.23] {
            rails.rod(up(a, h), up(b, h), 0.013, 8);
        }
        out.iron.append(&rails.mesh(), Mat4::IDENTITY);
    };
    let (near, far) = (SIDES.0 + 0.14, SIDES.1 - 0.14);
    let at = |x: f32, z: f32| Vec3::new(x, DECK, z);
    run(out, at(ENDS.0 + 0.1, near), at(ENDS.1 - 0.1, near), 0.2);
    run(out, at(ENDS.0 + 0.1, far), at(ENDS.1 - 0.1, far), 0.6);
    run(out, at(ENDS.1 - 0.1, near), at(ENDS.1 - 0.1, far), 0.9);
}

/// Adds a square that glows round `at`, looking back along the pier.
fn halo(mesh: &mut MeshData, at: Vec3, half: f32) {
    patch(mesh, (1, 1), |a, b| {
        let p = at + Vec3::new(0.0, half * (2.0 * b - 1.0), half * (2.0 * a - 1.0));
        (p, Vec3::NEG_X, [a, b])
    });
}

/// The lamp standards, and the string of bulbs from one to the next. Glass floats: the string
/// hangs up, not down.
fn lamps(out: &mut Timber) {
    let at = |k: u32| Vec3::new(LAMPS.0 + LAMPS.1 * k as f32, DECK, LIGHT.1);
    for k in 0..LAMPS.2 {
        let foot = at(k);
        let globe = foot.with_y(LIGHT.0);
        let mut iron = Parts::new();
        iron.turned(
            &[
                (0.0, 0.0),
                (0.15, 0.0),
                (0.15, 0.05),
                (0.11, 0.08),
                (0.1, 0.34),
                (0.12, 0.37),
                (0.12, 0.4),
                (0.06, 0.47),
                (0.048, 0.6),
                (0.042, 1.5),
                (0.062, 1.53),
                (0.062, 1.57),
                (0.04, 1.6),
                (0.034, 2.34),
                (0.06, 2.4),
                (0.1, 2.46),
                (0.115, 2.53),
                (0.0, 2.54),
            ],
            18,
            foot,
            Quat::IDENTITY,
        )
        .rod(
            foot + Vec3::new(0.0, 2.2, -0.3),
            foot + Vec3::new(0.0, 2.2, 0.3),
            0.014,
            8,
        );
        for dz in [-1.0_f32, 1.0] {
            iron.bent(
                &[
                    foot + Vec3::new(0.0, 1.98, dz * 0.04),
                    foot + Vec3::new(0.0, 2.08, dz * 0.14),
                    foot + Vec3::new(0.0, 2.18, dz * 0.22),
                ],
                0.008,
                6,
            );
        }
        iron.turned(
            &[
                (0.075, 0.0),
                (0.07, 0.02),
                (0.03, 0.05),
                (0.012, 0.09),
                (0.02, 0.11),
                (0.0, 0.13),
            ],
            16,
            globe + Vec3::Y * 0.175,
            Quat::IDENTITY,
        );
        out.iron.append(&iron.mesh(), Mat4::IDENTITY);
        let mut glass = Parts::new();
        glass.egg(Vec3::splat(0.195), globe, Quat::IDENTITY);
        out.bulbs.append(&glass.mesh(), Mat4::IDENTITY);
        halo(&mut out.halo, globe, 1.5);

        if k + 1 == LAMPS.2 {
            continue;
        }
        let (a, b) = (foot + Vec3::Y * 2.28, at(k + 1) + Vec3::Y * 2.28);
        let hang = |t: f32| a.lerp(b, t) + Vec3::Y * (3.0 * t * (1.0 - t));
        let line: Vec<Vec3> = (0..=12).map(|i| hang(i as f32 / 12.0)).collect();
        let mut cable = Parts::new();
        cable.bent(&line, 0.006, 5);
        const COUNT: u32 = 13;
        let mut glass = Parts::new();
        for i in 1..COUNT {
            let p = hang(i as f32 / COUNT as f32);
            cable.rod(p, p + Vec3::Y * 0.05, 0.016, 8);
            glass.turned(
                &[
                    (0.014, 0.0),
                    (0.034, 0.035),
                    (0.036, 0.055),
                    (0.022, 0.08),
                    (0.0, 0.088),
                ],
                10,
                p + Vec3::Y * 0.045,
                Quat::IDENTITY,
            );
            halo(&mut out.halo, p + Vec3::Y * 0.09, 0.26);
        }
        out.iron.append(&cable.mesh(), Mat4::IDENTITY);
        out.bulbs.append(&glass.mesh(), Mat4::IDENTITY);
    }
}

/// A bench with its back to the rider, the telescope, which looks up, and a ring on the rail.
fn furniture(out: &mut Timber) {
    for x in [8.6_f32, 22.4] {
        let z = SIDES.0 + 1.1;
        for side in [-0.75_f32, 0.0, 0.75] {
            let p = |y: f32, dz: f32| Vec3::new(x + side, DECK + y, z + dz);
            let mut leg = Parts::new();
            leg.bent(&[p(0.0, 0.42), p(0.22, 0.36), p(0.43, 0.4)], 0.02, 8)
                .bent(
                    &[p(0.0, -0.12), p(0.3, 0.0), p(0.45, -0.03), p(0.86, -0.16)],
                    0.02,
                    8,
                )
                .rod(p(0.43, -0.04), p(0.43, 0.42), 0.018, 8);
            out.iron.append(&leg.mesh(), Mat4::IDENTITY);
        }
        for (i, (y, dz)) in [
            (0.46, 0.04),
            (0.46, 0.15),
            (0.46, 0.26),
            (0.46, 0.37),
            (0.6, -0.05),
            (0.72, -0.09),
            (0.84, -0.13),
        ]
        .into_iter()
        .enumerate()
        {
            beam(
                &mut out.wood,
                Vec3::new(x - 0.9, DECK + y, z + dz),
                Vec3::new(x + 0.9, DECK + y, z + dz),
                if i < 4 {
                    Vec2::new(0.085, 0.03)
                } else {
                    Vec2::new(0.03, 0.085)
                },
                i as f32 * 0.7 + x,
            );
        }
    }

    let foot = Vec3::new(15.4, DECK, SIDES.1 - 0.55);
    let eye = foot + Vec3::Y * 1.42;
    let way = Vec3::new(0.35, 0.8, 0.45).normalize();
    let turn = Quat::from_rotation_arc(Vec3::Y, way);
    let mut scope = Parts::new();
    scope
        .turned(
            &[
                (0.0, 0.0),
                (0.2, 0.0),
                (0.2, 0.03),
                (0.07, 0.09),
                (0.05, 0.2),
                (0.045, 1.05),
                (0.075, 1.12),
                (0.075, 1.2),
                (0.03, 1.28),
                (0.0, 1.29),
            ],
            18,
            foot,
            Quat::IDENTITY,
        )
        .turned(
            &[
                (0.0, -0.42),
                (0.035, -0.42),
                (0.045, -0.36),
                (0.045, -0.3),
                (0.1, -0.22),
                (0.125, -0.05),
                (0.13, 0.2),
                (0.11, 0.34),
                (0.11, 0.42),
                (0.09, 0.42),
                (0.085, 0.36),
                (0.0, 0.35),
            ],
            22,
            eye,
            turn,
        )
        .block(
            Vec3::new(0.13, 0.2, 0.1),
            0.02,
            foot + Vec3::Y * 0.98 - Vec3::Z * 0.09,
            Quat::IDENTITY,
        );
    out.iron.append(&scope.mesh(), Mat4::IDENTITY);

    for x in [12.2_f32, 26.4] {
        let rim: Vec<(f32, f32)> = (0..=14)
            .map(|i| {
                let a = i as f32 / 14.0 * std::f32::consts::TAU;
                (0.29 + 0.075 * a.cos(), 0.075 * a.sin())
            })
            .collect();
        let mut ring = Parts::new();
        ring.turned(
            &rim,
            28,
            Vec3::new(x, DECK + 0.66, SIDES.0 + 0.02),
            Quat::from_rotation_x(std::f32::consts::FRAC_PI_2),
        );
        out.canvas.append(&ring.mesh(), Mat4::IDENTITY);
        // Iron J-hook mounting bracket holding the life ring to the railing.
        let mut hook = Parts::new();
        hook.bent(
            &[
                Vec3::new(x, DECK + 1.00, SIDES.0 + 0.14),
                Vec3::new(x, DECK + 0.96, SIDES.0 + 0.05),
                Vec3::new(x, DECK + 0.91, SIDES.0 + 0.01),
                Vec3::new(x, DECK + 0.95, SIDES.0 - 0.04),
            ],
            0.010,
            6,
        );
        out.iron.append(&hook.mesh(), Mat4::IDENTITY);
    }
    // Cast-iron mooring bollards along the near pier edge.
    for x in [1.4_f32, 11.9, 22.4, 31.6] {
        let mut bollard = Parts::new();
        bollard.turned(
            &[
                (0.0, 0.0),
                (0.145, 0.0),
                (0.145, 0.028),
                (0.095, 0.045),
                (0.088, 0.24),
                (0.118, 0.27),
                (0.122, 0.31),
                (0.100, 0.335),
                (0.0, 0.345),
            ],
            16,
            Vec3::new(x, DECK, SIDES.0 + 0.38),
            Quat::IDENTITY,
        );
        out.iron.append(&bollard.mesh(), Mat4::IDENTITY);
    }
}

/// Builds the pier. `ground` is the height of the sand at a place along and across, counted as
/// everything here is; `maps` are timber, paint and canvas.
pub(super) fn build(
    scene: &mut Scene,
    water: &Water,
    maps: [TextureId; 3],
    ground: &dyn Fn(f32, f32) -> f32,
) {
    let mut out = Timber {
        wood: Batch::new(),
        iron: Batch::new(),
        bulbs: Batch::new(),
        canvas: Batch::new(),
        halo: empty(),
    };
    piles(&mut out, ground);
    boards(&mut out);
    railing(&mut out);
    lamps(&mut out);
    furniture(&mut out);

    let place = water.stretch.place(water.stretch.origin.y);
    let look = |tint, repeat, weed, shine, glow| Look {
        tint,
        repeat,
        weed,
        shine,
        glow,
    };
    let [timber, paint, canvas] = maps;
    for (batch, shader, name) in [
        (
            out.wood,
            water.drowned(timber, look(0xe0cfb4, 1.0, 1.0, 0.03, 0.0)),
            "outside-pier-timber",
        ),
        (
            out.iron,
            water.drowned(paint, look(0x7f9f97, 0.9, 0.5, 0.25, 0.0)),
            "outside-pier-iron",
        ),
        (
            out.bulbs,
            water.drowned(paint, look(0xfff2d8, 0.4, 0.0, 0.1, 5.0)),
            "outside-pier-lamps",
        ),
        (
            out.canvas,
            water.drowned(canvas, look(0xffffff, 2.2, 0.15, 0.1, 0.0)),
            "outside-pier-rings",
        ),
    ] {
        for mesh in batch.finish() {
            scene.add(
                Mesh::from_shader(Geometry::custom(moved(&mesh, place)), shader.clone())
                    .with_name(name)
                    .with_cast_shadow(false),
            );
        }
    }
    scene.add(
        Mesh::from_shader(Geometry::custom(moved(&out.halo, place)), water.halo(1.0))
            .with_name("glow-of-the-lamps")
            .with_cast_shadow(false),
    );
}
