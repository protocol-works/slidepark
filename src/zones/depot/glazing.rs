//! Window frames and panes in the side walls, the round window over the doors, and the big
//! timber door leaves.

use std::f32::consts::PI;

use relic::prelude::*;

use super::kit::{Emit, Part, Rng, Stage};
use super::shell::{OCULUS, Openings, WINDOW_HALF, WINDOW_SILL, WINDOW_SPRING};
use super::{DOOR_HALF, DOOR_SPRING, HALF_L, HALF_W, Mats, TRACKS, WALL_T};
use crate::zone::Collider;

/// The cells of the pane sheet (four by four, row by row) that show each kind of pane: wired
/// glass, filthy, clear, cracked, painted over, cobwebbed, limewashed, mossy, sooted.
const PANES: [&[u32]; 9] = [
    &[0, 1, 2, 3],
    &[4, 5],
    &[6, 7],
    &[8, 9],
    &[10, 11],
    &[12],
    &[13],
    &[14],
    &[15],
];
/// How common each kind is.
const PANE_WEIGHTS: [f32; 9] = [0.4, 0.14, 0.08, 0.12, 0.07, 0.06, 0.04, 0.05, 0.04];

/// Builds the iron frames and the panes of every side window and of the round window. Returns the panes, with
/// what is nailed over some of them, and the frames.
pub(super) fn windows(stage: &mut Stage, mats: &Mats, openings: &Openings) -> [Vec<NodeId>; 2] {
    let mut frame = Part::new();
    let mut glass = Part::new();
    let mut grime = Part::new();
    let mut boards = Part::new();
    let mut tin = Part::new();
    // What still fills a light on the sunward wall stops the sun, so the beams in the dusty
    // air come only through the lights that are open: single-sided, facing out, never seen.
    let mut shade = Part::new();
    let mut rng = Rng::new(31);
    let arch = |dz: f32| WINDOW_SPRING + (WINDOW_HALF * WINDOW_HALF - dz * dz).max(0.0).sqrt();

    for (z, side) in &openings.windows {
        let x = side * (HALF_W + WALL_T * 0.45);
        let inward = Vec3::new(-side, 0.0, 0.0);
        let at = |dz: f32, y: f32| Vec3::new(x, y, z + dz);
        // How much of this window survives.
        let health = if *side > 0.0 {
            rng.range(0.45, 0.95)
        } else {
            rng.range(0.8, 0.99)
        };
        // No two windows alike: some glow, some are mostly dull, and here and there the
        // lower lights were boarded or sheeted over when the glass went.
        let glow = if *side > 0.0 {
            rng.range(0.45, 0.95)
        } else {
            rng.range(0.05, 0.3)
        };
        let boarded_rows = if rng.chance(0.3) {
            1 + (rng.f() * 2.0) as u32
        } else {
            0
        };
        // The kinds of pane on the sheet (see `PANES`), with one kind commoner in each window.
        let mut weights = PANE_WEIGHTS;
        weights[(rng.f() * weights.len() as f32) as usize % weights.len()] *= 3.5;
        let total: f32 = weights.iter().sum();
        const COLS: u32 = 6;
        let col_w = WINDOW_HALF * 2.0 / COLS as f32;
        let row_h = 0.52;
        for c in 1..COLS {
            let dz = -WINDOW_HALF + c as f32 * col_w;
            frame.beam(at(dz, WINDOW_SILL), at(dz, arch(dz)), 0.05, 0.035);
        }
        let mut y = WINDOW_SILL;
        while y < WINDOW_SPRING + WINDOW_HALF - 0.1 {
            let half = if y <= WINDOW_SPRING {
                WINDOW_HALF
            } else {
                (WINDOW_HALF * WINDOW_HALF - (y - WINDOW_SPRING).powi(2))
                    .max(0.0)
                    .sqrt()
            };
            frame.beam(at(-half, y), at(half, y), 0.035, 0.05);
            y += row_h;
        }
        // Outer frame: jambs and the arch in short pieces.
        for dz in [-WINDOW_HALF + 0.03, WINDOW_HALF - 0.03] {
            frame.beam(at(dz, WINDOW_SILL), at(dz, WINDOW_SPRING), 0.07, 0.06);
        }
        for i in 0..14 {
            let (a0, a1) = (PI * i as f32 / 14.0, PI * (i + 1) as f32 / 14.0);
            let r = WINDOW_HALF - 0.03;
            frame.beam(
                at(r * a0.cos(), WINDOW_SPRING + r * a0.sin()),
                at(r * a1.cos(), WINDOW_SPRING + r * a1.sin()),
                0.07,
                0.06,
            );
        }
        // Panes.
        for c in 0..COLS {
            let (d0, d1) = (
                -WINDOW_HALF + c as f32 * col_w + 0.02,
                -WINDOW_HALF + (c + 1) as f32 * col_w - 0.02,
            );
            let mut y0 = WINDOW_SILL + 0.02;
            while y0 < arch(d0).max(arch(d1)) - 0.05 {
                let y1 = y0 + row_h - 0.04;
                let (ta, tb) = (y1.min(arch(d0) - 0.03), y1.min(arch(d1) - 0.03));
                let next = y0 + row_h;
                let roll = rng.f();
                let row = ((y0 - WINDOW_SILL) / row_h) as u32;
                let patched = row < boarded_rows && rng.chance(0.8) || rng.chance(0.035);
                if patched && tb.min(ta) > y0 + 0.2 {
                    let part = if rng.chance(0.6) {
                        &mut boards
                    } else {
                        &mut tin
                    };
                    let (e0, e1) = (d0 - 0.03, d1 + 0.03);
                    let out = inward * 0.03;
                    part.quad_facing(
                        [
                            at(e0, y0 - 0.02) + out,
                            at(e1, y0 - 0.02) + out,
                            at(e1, tb + 0.02) + out,
                            at(e0, ta + 0.02) + out,
                        ],
                        [
                            Vec2::new(e0 + z, y0),
                            Vec2::new(e1 + z, y0),
                            Vec2::new(e1 + z, tb),
                            Vec2::new(e0 + z, ta),
                        ],
                        inward,
                    );
                    if *side > 0.0 {
                        shade.quad_facing(
                            [at(e0, y0), at(e1, y0), at(e1, tb), at(e0, ta)],
                            [Vec2::ZERO; 4],
                            -inward,
                        );
                    }
                } else if ta > y0 + 0.02 || tb > y0 + 0.02 {
                    // Each light is one pane off the sheet, sometimes turned round.
                    let mut pick = rng.f() * total;
                    let mut kind = 0;
                    for (k, w) in weights.iter().enumerate() {
                        kind = k;
                        if pick < *w {
                            break;
                        }
                        pick -= w;
                    }
                    // Moss and soot keep to the bottom rows, where the wet and the smoke were.
                    if matches!(kind, 7 | 8) && row > 3 {
                        kind = 0;
                    }
                    let cells = PANES[kind];
                    let cell = cells[(rng.f() * cells.len() as f32) as usize % cells.len()];
                    let flip = rng.chance(0.5);
                    let uv = |dz: f32, y: f32| {
                        let u = ((dz - d0) / (d1 - d0)).clamp(0.012, 0.988);
                        let v = (1.0 - (y - y0) / (row_h - 0.04)).clamp(0.012, 0.988);
                        let u = if flip { 1.0 - u } else { u };
                        Vec2::new(
                            ((cell % 4) as f32 + u) * 0.25,
                            ((cell / 4) as f32 + v) * 0.25,
                        )
                    };
                    if roll < health {
                        let quad = [
                            at(d0, y0),
                            at(d1, y0),
                            at(d1, tb.max(y0)),
                            at(d0, ta.max(y0)),
                        ];
                        let uvs = [uv(d0, y0), uv(d1, y0), uv(d1, tb), uv(d0, ta)];
                        // The sunward wall glows warm; the far wall shows only dull sky.
                        let part = if rng.chance(glow) {
                            &mut glass
                        } else {
                            &mut grime
                        };
                        part.quad_facing(quad, uvs, inward);
                        // Clear glass lets the sun through; everything else stops it.
                        if *side > 0.0 && kind != 2 {
                            let out = -inward * 0.02;
                            shade.quad_facing(quad.map(|q| q + out), [Vec2::ZERO; 4], -inward);
                        }
                    } else if roll < health + 0.12 {
                        // A broken pane: jagged teeth left standing in the putty.
                        let h = (ta.min(tb) - y0).max(0.06);
                        let teeth = 2 + (rng.f() * 2.0) as u32;
                        let w = (d1 - d0) / teeth as f32;
                        let from_top = rng.chance(0.3);
                        for t in 0..teeth {
                            if rng.chance(0.4) {
                                continue;
                            }
                            let (a, b) = (d0 + w * t as f32, d0 + w * (t as f32 + 1.0));
                            let reach = h
                                * rng.range(0.1, 0.55)
                                * if t == 0 || t + 1 == teeth { 1.5 } else { 0.6 };
                            let (base, tip_y) = if from_top {
                                (y0 + h, y0 + h - reach)
                            } else {
                                (y0, y0 + reach)
                            };
                            let tip = at(rng.range(a, b), tip_y);
                            let tri = [at(a, base), at(b, base), tip];
                            let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
                            let uvs = [uv(a, base), uv(b, base), uv((a + b) * 0.5, tip_y)];
                            if n.dot(inward) >= 0.0 {
                                grime.tri(tri, uvs);
                            } else {
                                grime.tri([tri[0], tri[2], tri[1]], [uvs[0], uvs[2], uvs[1]]);
                            }
                        }
                    }
                }
                y0 = next;
            }
        }
    }

    // The round window: a ring, eight spokes and a hub; a few wedges of glass remain.
    let centre = Vec3::new(0.0, OCULUS.0, -HALF_L - WALL_T * 0.5);
    let r = OCULUS.1 - 0.03;
    frame.torus(centre, Vec3::Z, r, 0.04, (36, 6));
    frame.torus(centre, Vec3::Z, r * 0.42, 0.03, (24, 6));
    for k in 0..8 {
        let a = k as f32 * PI / 4.0;
        let dir = Vec3::new(a.cos(), a.sin(), 0.0);
        frame.beam(centre + dir * (r * 0.42), centre + dir * r, 0.04, 0.04);
        if matches!(k, 1 | 6) {
            let b = a + PI / 4.0;
            let dir2 = Vec3::new(b.cos(), b.sin(), 0.0);
            grime.quad_facing(
                [
                    centre + dir * (r * 0.45),
                    centre + dir * (r * 0.97),
                    centre + dir2 * (r * 0.97),
                    centre + dir2 * (r * 0.45),
                ],
                [
                    Vec2::new(0.01, 0.01),
                    Vec2::new(0.24, 0.01),
                    Vec2::new(0.24, 0.24),
                    Vec2::new(0.01, 0.24),
                ],
                Vec3::Z,
            );
        }
    }

    let frames = stage.emit(frame, mats.iron, Emit::PROP);
    let mut panes = stage.emit(glass, mats.pane, Emit::GHOST);
    panes.extend(stage.emit(grime, mats.pane_dim, Emit::GHOST));
    panes.extend(stage.emit(shade, mats.black, Emit::PROP));
    panes.extend(stage.emit(boards, mats.wood_dark, Emit::GHOST));
    panes.extend(stage.emit(tin, mats.tin, Emit::GHOST));
    [panes, frames]
}

/// Builds the four door leaves, each a row of planks with an arched top, ledged and braced on
/// the inside. `swing` is the angle each leaf stands open, inward from closed. Returns their meshes, and what
/// stops whoever walks into them.
pub(super) fn doors(stage: &mut Stage, mats: &Mats) -> (Vec<NodeId>, Vec<Collider>) {
    let mut solids = Vec::new();
    let mut timber = Part::new();
    let mut iron = Part::new();
    // (track, hinge side, swing in radians)
    let leaves = [
        (0, -1.0_f32, 0.42_f32),
        (0, 1.0, 1.52),
        (1, -1.0, 1.66),
        (1, 1.0, 1.4),
    ];
    for (track, side, swing) in leaves {
        let hinge = Vec3::new(TRACKS[track] + side * DOOR_HALF, 0.0, -HALF_L + 0.04);
        // Closed, the leaf runs from the hinge towards the middle of the doorway; opening
        // swings it into the shed.
        let yaw = if side < 0.0 { -swing } else { PI + swing };
        let rot = Quat::from_rotation_y(yaw);
        let m = Mat4::from_rotation_translation(rot, hinge);
        const PLANKS: u32 = 10;
        let w = DOOR_HALF / PLANKS as f32;
        let arch_y = |u: f32| {
            let d = (DOOR_HALF - u).max(0.0);
            DOOR_SPRING + (DOOR_HALF * DOOR_HALF - d * d).max(0.0).sqrt() - 0.04
        };
        let half_t = 0.03;
        for k in 0..PLANKS {
            let u0 = k as f32 * w + 0.006;
            let u1 = (k as f32 + 1.0) * w - 0.006;
            let y_bot = 0.03;
            let y0 = arch_y(u0);
            let y1 = arch_y(u1);
            let p = |u: f32, y: f32, z: f32| m.transform_point3(Vec3::new(u, y, z));
            let uv = |u: f32, y: f32| Vec2::new(u + k as f32 * 0.37, y);
            // Front and back faces with smooth curved-arch tops.
            timber.quad_facing(
                [
                    p(u0, y_bot, half_t),
                    p(u1, y_bot, half_t),
                    p(u1, y1, half_t),
                    p(u0, y0, half_t),
                ],
                [uv(u0, y_bot), uv(u1, y_bot), uv(u1, y1), uv(u0, y0)],
                m.transform_vector3(Vec3::Z),
            );
            timber.quad_facing(
                [
                    p(u1, y_bot, -half_t),
                    p(u0, y_bot, -half_t),
                    p(u0, y0, -half_t),
                    p(u1, y1, -half_t),
                ],
                [uv(u1, y_bot), uv(u0, y_bot), uv(u0, y0), uv(u1, y1)],
                m.transform_vector3(Vec3::NEG_Z),
            );
            // Plank edges (left, right, top, bottom) so gaps between planks read solidly.
            timber.quad_facing(
                [
                    p(u0, y_bot, -half_t),
                    p(u0, y_bot, half_t),
                    p(u0, y0, half_t),
                    p(u0, y0, -half_t),
                ],
                [uv(0.0, y_bot), uv(0.06, y_bot), uv(0.06, y0), uv(0.0, y0)],
                m.transform_vector3(Vec3::NEG_X),
            );
            timber.quad_facing(
                [
                    p(u1, y_bot, half_t),
                    p(u1, y_bot, -half_t),
                    p(u1, y1, -half_t),
                    p(u1, y1, half_t),
                ],
                [uv(0.0, y_bot), uv(0.06, y_bot), uv(0.06, y1), uv(0.0, y1)],
                m.transform_vector3(Vec3::X),
            );
            timber.quad_facing(
                [
                    p(u0, y0, half_t),
                    p(u1, y1, half_t),
                    p(u1, y1, -half_t),
                    p(u0, y0, -half_t),
                ],
                [uv(u0, 0.0), uv(u1, 0.0), uv(u1, 0.06), uv(u0, 0.06)],
                m.transform_vector3(Vec3::Y),
            );
        }
        // Curved timber arch rail capping the top of the leaf smoothly.
        const ARCH_SEGS: u32 = 12;
        for s in 0..ARCH_SEGS {
            let u0 = DOOR_HALF * s as f32 / ARCH_SEGS as f32;
            let u1 = DOOR_HALF * (s + 1) as f32 / ARCH_SEGS as f32;
            timber.beam(
                m.transform_point3(Vec3::new(u0, arch_y(u0) - 0.03, 0.0)),
                m.transform_point3(Vec3::new(u1, arch_y(u1) - 0.03, 0.0)),
                0.085,
                0.09,
            );
        }
        // Ledges and braces on the inside face.
        let inside = if side < 0.0 { 0.05 } else { -0.05 };
        let heights = [0.45_f32, 2.2, 3.95];
        for y in heights {
            timber.bxm(
                m * Mat4::from_translation(Vec3::new(DOOR_HALF * 0.5, y, inside)),
                Vec3::new(DOOR_HALF - 0.06, 0.2, 0.05),
            );
            // Strap hinge on the outside of each ledge.
            iron.bxm(
                m * Mat4::from_translation(Vec3::new(0.6, y, -inside * 0.8)),
                Vec3::new(1.2, 0.07, 0.014),
            );
            iron.tube(
                m.transform_point3(Vec3::new(0.0, y - 0.12, 0.0)),
                m.transform_point3(Vec3::new(0.0, y + 0.12, 0.0)),
                0.035,
                0.035,
                8,
                true,
            );
        }
        for pair in heights.windows(2) {
            timber.beam(
                m.transform_point3(Vec3::new(0.08, pair[0] + 0.1, inside)),
                m.transform_point3(Vec3::new(DOOR_HALF - 0.08, pair[1] - 0.1, inside)),
                0.05,
                0.16,
            );
        }
        // A drop bolt at the meeting edge.
        iron.rod(
            m.transform_point3(Vec3::new(DOOR_HALF - 0.12, 0.05, inside * 1.6)),
            m.transform_point3(Vec3::new(DOOR_HALF - 0.12, 1.3, inside * 1.6)),
            0.014,
            6,
        );
        let centre = m.transform_point3(Vec3::new(DOOR_HALF * 0.5, 2.9, 0.0));
        solids.push(Collider::Box {
            center: centre,
            half_extents: Vec3::new(DOOR_HALF * 0.5, 2.9, 0.07),
            rotation: rot,
        });
    }
    let mut leaves = stage.emit(timber, mats.door, Emit::PROP);
    leaves.extend(stage.emit(iron, mats.iron, Emit::GHOST));
    (leaves, solids)
}
