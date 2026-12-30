//! The set pieces at the arrival end: the coral slide tube with its run-out trough, and the
//! foreman's glass-walled office.

use std::f32::consts::PI;

use relic::prelude::*;

use super::kit::{Emit, Local, Part, Rng, Stage, place};
use super::{HALF_L, HALF_W, Mats};

/// Where the tube comes through the end wall, and its radius.
pub(super) const TUBE_X: f32 = -0.6;
const TUBE_R: f32 = 0.74;
/// The trough: `(min x, min z, max x, max z)` and the height of its rim.
pub(super) const TROUGH: [f32; 4] = [-1.6, 11.9, 0.4, 16.5];
const TROUGH_RIM: f32 = 0.92;

/// The centre line of the tube, from outside the wall down to the trough.
fn tube_path() -> Vec<Vec3> {
    let p = [
        Vec3::new(TUBE_X, 6.5, HALF_L + 1.2),
        Vec3::new(TUBE_X, 6.4, HALF_L - 2.2),
        Vec3::new(TUBE_X, 2.9, 17.6),
        Vec3::new(TUBE_X, 1.72, 15.4),
    ];
    (0..=30)
        .map(|i| {
            let t = i as f32 / 30.0;
            let s = 1.0 - t;
            p[0] * s * s * s + p[1] * 3.0 * s * s * t + p[2] * 3.0 * s * t * t + p[3] * t * t * t
        })
        .collect()
}

/// Builds the slide tube, its trestles and the trough it empties into.
pub(super) fn arrival(stage: &mut Stage, mats: &Mats) {
    let mut plastic = [Part::new(), Part::new()];
    let mut hoop = Part::new();
    let mut rust = Part::new();
    let mut tank = Part::new();
    let mut water = Part::new();
    let mut dark = Part::new();
    let path = tube_path();
    let ring = |c: Vec3, tangent: Vec3, r: f32| -> Vec<Vec3> {
        let side = Vec3::X;
        let up = tangent.cross(side).normalize();
        (0..=24)
            .map(|k| {
                let a = k as f32 / 24.0 * 2.0 * PI;
                c + (side * a.cos() + up * a.sin()) * r
            })
            .collect()
    };
    let tangent = |i: usize| {
        let a = path[i.saturating_sub(1)];
        let b = path[(i + 1).min(path.len() - 1)];
        (b - a).normalize()
    };
    // Sections of alternating shade, a steel hoop at each joint.
    let section = 5;
    for start in (0..path.len() - 1).step_by(section) {
        let end = (start + section).min(path.len() - 1);
        let rings: Vec<Vec<Vec3>> = (start..=end)
            .map(|i| ring(path[i], tangent(i), TUBE_R))
            .collect();
        let part = &mut plastic[(start / section) % 2];
        part.loft(&rings, false);
        hoop.torus(path[start], tangent(start), TUBE_R + 0.02, 0.035, (28, 6));
        for k in 0..12 {
            let a = k as f32 / 12.0 * 2.0 * PI;
            let t = tangent(start);
            let up = t.cross(Vec3::X).normalize();
            let at = path[start] + (Vec3::X * a.cos() + up * a.sin()) * (TUBE_R + 0.05);
            hoop.tube(at - t * 0.04, at + t * 0.04, 0.016, 0.016, 6, true);
        }
    }
    let last = path.len() - 1;
    hoop.torus(path[last], tangent(last), TUBE_R + 0.02, 0.04, (28, 6));
    // A flange plate where the tube comes through the brickwork, and the black beyond.
    let wall = Vec3::new(TUBE_X, 6.44, HALF_L - 0.03);
    hoop.torus(wall, Vec3::Z, TUBE_R + 0.16, 0.07, (30, 6));
    hoop.tube(
        wall,
        wall - Vec3::Z * 0.03,
        TUBE_R + 0.36,
        TUBE_R + 0.36,
        30,
        true,
    );
    dark.tube(
        Vec3::new(TUBE_X, 6.46, HALF_L + 1.0),
        Vec3::new(TUBE_X, 6.46, HALF_L + 1.02),
        TUBE_R,
        TUBE_R,
        20,
        true,
    );
    // Two rusted lattice trestles carry the tube.
    for i in [11_usize, 21] {
        let t_dir = tangent(i);
        // `t_dir` runs toward -Z/-Y, so `X × t_dir` points upward (+Y) perpendicular to the tube.
        let up = Vec3::X.cross(t_dir).normalize();
        // Keep the flat horizontal cap strictly below the sloping underside of the tube.
        let min_bot = (i.saturating_sub(2)..=(i + 2).min(last))
            .map(|k| path[k].y - TUBE_R)
            .fold(f32::INFINITY, f32::min);
        let cap_y = (min_bot - 0.2).max(0.5);
        let z = path[i].z;
        let top = Vec3::new(TUBE_X, cap_y, z);
        let legs = [
            Vec3::new(TUBE_X - 0.95, 0.0, z - 0.4),
            Vec3::new(TUBE_X + 0.95, 0.0, z - 0.4),
            Vec3::new(TUBE_X - 0.95, 0.0, z + 0.4),
            Vec3::new(TUBE_X + 0.95, 0.0, z + 0.4),
        ];
        let heads: Vec<Vec3> = legs
            .iter()
            .map(|l| Vec3::new(TUBE_X + (l.x - TUBE_X) * 0.55, cap_y, l.z))
            .collect();
        for (foot, head) in legs.iter().zip(&heads) {
            rust.beam(*foot, *head, 0.07, 0.07);
            rust.bx(*foot + Vec3::Y * 0.02, Vec3::new(0.28, 0.04, 0.28));
            // Gusset bracket at each foot.
            let inward = (Vec3::new(TUBE_X, 0.0, z) - *foot).normalize_or(Vec3::X);
            rust.beam(
                *foot + inward * 0.1 + Vec3::Y * 0.04,
                foot.lerp(*head, 0.12),
                0.03,
                0.03,
            );
        }
        // Lacing on all four faces.
        let levels = (cap_y / 0.75).max(1.0) as u32;
        for (a, b) in [(0, 1), (2, 3), (0, 2), (1, 3)] {
            for k in 0..levels {
                let (t0, t1) = (k as f32 / levels as f32, (k + 1) as f32 / levels as f32);
                let (p0, p1) = (legs[a].lerp(heads[a], t0), legs[b].lerp(heads[b], t1));
                let (q0, q1) = (legs[b].lerp(heads[b], t0), legs[a].lerp(heads[a], t0));
                rust.beam(p0, p1, 0.035, 0.035);
                rust.beam(q0, q1, 0.035, 0.035);
            }
        }
        rust.bx(top + Vec3::Y * 0.02, Vec3::new(1.3, 0.08, 0.9));
        // Saddle arcs aligned perpendicular to the tube tangent so they cradle the underside
        // cleanly without piercing the translucent coral walls.
        for ds in [-0.26_f32, 0.26] {
            let c = path[i] + t_dir * ds;
            let cradle = |a: f32| c + (Vec3::X * a.cos() + up * a.sin()) * (TUBE_R + 0.055);
            for k in 0..6 {
                let a0 = PI * (1.16 + 0.113 * k as f32);
                let a1 = PI * (1.16 + 0.113 * (k + 1) as f32);
                rust.beam(cradle(a0), cradle(a1), 0.055, 0.05);
            }
            // Vertical support struts from the cradle underside down to the trestle cap.
            for a in [PI * 1.24, PI * 1.5, PI * 1.76] {
                let pt = cradle(a);
                let base = Vec3::new(
                    pt.x.clamp(TUBE_X - 0.56, TUBE_X + 0.56),
                    cap_y + 0.04,
                    pt.z.clamp(z - 0.38, z + 0.38),
                );
                rust.beam(base, pt, 0.045, 0.045);
            }
        }
        stage.solid(
            Vec3::new(TUBE_X - 1.0, 0.0, z - 0.45),
            Vec3::new(TUBE_X + 1.0, cap_y, z + 0.45),
        );
    }

    // The trough: a riveted steel tank on brick piers, with stagnant water.
    let [x0, z0, x1, z1] = TROUGH;
    let (cx, cz) = ((x0 + x1) * 0.5, (z0 + z1) * 0.5);
    let wall_t = 0.03;
    for (a, b) in [
        (
            Vec3::new(x0, 0.28, z0),
            Vec3::new(x0 + wall_t, TROUGH_RIM, z1),
        ),
        (
            Vec3::new(x1 - wall_t, 0.28, z0),
            Vec3::new(x1, TROUGH_RIM, z1),
        ),
        (
            Vec3::new(x0, 0.28, z1 - wall_t),
            Vec3::new(x1, TROUGH_RIM, z1),
        ),
        (
            Vec3::new(x0, 0.28, z0),
            Vec3::new(x1, TROUGH_RIM - 0.2, z0 + wall_t),
        ),
        (Vec3::new(x0, 0.28, z0), Vec3::new(x1, 0.31, z1)),
    ] {
        tank.span(a, b);
    }
    // Rolled rim and stiffening straps.
    for (a, b) in [
        (Vec3::new(x0, TROUGH_RIM, z0), Vec3::new(x0, TROUGH_RIM, z1)),
        (Vec3::new(x1, TROUGH_RIM, z0), Vec3::new(x1, TROUGH_RIM, z1)),
        (Vec3::new(x0, TROUGH_RIM, z1), Vec3::new(x1, TROUGH_RIM, z1)),
    ] {
        tank.rod(a, b, 0.03, 8);
    }
    for k in 0..6 {
        let z = z0 + 0.3 + k as f32 * 0.8;
        tank.bx(Vec3::new(x0 - 0.012, 0.6, z), Vec3::new(0.03, 0.62, 0.07));
        tank.bx(Vec3::new(x1 + 0.012, 0.6, z), Vec3::new(0.03, 0.62, 0.07));
    }
    for z in [z0 + 0.5, cz, z1 - 0.5] {
        tank.bx(Vec3::new(cx, 0.14, z), Vec3::new(x1 - x0 - 0.2, 0.28, 0.45));
    }
    water.quad(
        [
            Vec3::new(x0 + wall_t, 0.66, z1 - wall_t),
            Vec3::new(x1 - wall_t, 0.66, z1 - wall_t),
            Vec3::new(x1 - wall_t, 0.66, z0 + wall_t),
            Vec3::new(x0 + wall_t, 0.66, z0 + wall_t),
        ],
        [Vec2::ZERO, Vec2::X, Vec2::ONE, Vec2::Y],
    );
    // A drain cock and an overflow pipe to a gully.
    tank.pipe(
        &[
            Vec3::new(x1, 0.74, z0 + 0.6),
            Vec3::new(x1 + 0.16, 0.74, z0 + 0.6),
            Vec3::new(x1 + 0.16, 0.03, z0 + 0.6),
        ],
        0.04,
        8,
    );
    stage.solid(Vec3::new(x0, 0.0, z0), Vec3::new(x1, TROUGH_RIM, z1));

    stage.emit(
        std::mem::replace(&mut plastic[0], Part::new()),
        mats.coral,
        Emit::GHOST,
    );
    stage.emit(
        std::mem::replace(&mut plastic[1], Part::new()),
        mats.coral_pale,
        Emit::GHOST,
    );
    rust.extend(tank);
    stage.emit(hoop, mats.iron, Emit::GHOST.no_mirror());
    stage.emit(rust, mats.rust, Emit::PROP);
    stage.emit(water, mats.water, Emit::GHOST.no_mirror());
    // Leaves and scum floating on it.
    let mut scum = Part::new();
    let mut rng = Rng::new(77);
    for _ in 0..9 {
        let size = rng.range(0.45, 0.8);
        let at = Vec3::new(
            rng.range(x0 + size * 0.75, x1 - size * 0.75),
            0.664 + rng.f() * 0.003,
            rng.range(z0 + size * 0.75, z1 - size * 0.75),
        );
        let (sn, cs) = (rng.f() * 2.0 * PI).sin_cos();
        scum.card(
            at,
            Vec3::new(cs, 0.0, sn) * size * 0.7,
            Vec3::new(sn, 0.0, -cs) * size * 0.7,
            [0.0, 0.0, 1.0, 1.0],
        );
    }
    stage.emit(scum, mats.leaves, Emit::GHOST.no_mirror());
    stage.emit(dark, mats.black, Emit::GHOST.no_mirror());
}

/// The office footprint: `(min x, min z)`; it fills the corner out to the walls, clear of bay 6's window.
pub(super) const OFFICE: (f32, f32) = (3.9, 13.85);
/// The office doorway in its front wall, as an x range.
pub(super) const OFFICE_DOOR: (f32, f32) = (4.25, 5.2);
/// Where the desk lamp glows.
pub(super) const DESK_LAMP: Vec3 = Vec3::new(6.35, 1.3, 15.0);

/// Builds the foreman's office: timber and glass partitions in the corner of the shed.
pub(super) fn office(stage: &mut Stage, mats: &Mats) {
    let mut wood = Part::new();
    let mut glass = Part::new();
    let mut boards = Part::new();
    let mut iron = Part::new();
    let mut paper = Part::new();
    let mut lamp = Part::new();
    let mut brass = Part::new();
    let mut plaster = Part::new();
    let mut rng = Rng::new(404);
    let (ox, oz) = OFFICE;
    let (ex, ez) = (HALF_W, HALF_L);
    const DWARF: f32 = 1.05;
    const HEAD: f32 = 2.35;
    const TOP: f32 = 2.6;

    // A partition from `a` to `b` with a doorway between `door.0` and `door.1` along it.
    let mut partition =
        |wood: &mut Part, glass: &mut Part, a: Vec3, b: Vec3, door: Option<(f32, f32)>| {
            let len = (b - a).length();
            let dir = (b - a) / len;
            let at = |s: f32, y: f32| a + dir * s + Vec3::Y * y;
            // The wall is panelled in runs of equal bays: the whole length, or the two runs either
            // side of the doorway, so the jambs are posts and nothing crosses the opening.
            let runs: Vec<(f32, f32)> = match door {
                Some((d0, d1)) => vec![(0.0, d0), (d1, len)],
                None => vec![(0.0, len)],
            };
            for &(r0, r1) in &runs {
                if r1 - r0 < 0.05 {
                    continue;
                }
                let bays = ((r1 - r0) / 0.62).round().max(1.0) as u32;
                let step = (r1 - r0) / bays as f32;
                for k in 0..bays {
                    let (s0, s1) = (r0 + k as f32 * step, r0 + (k + 1) as f32 * step);
                    // Dwarf wall: a framed panel.
                    wood.beam(
                        at(s0 + 0.03, DWARF * 0.5),
                        at(s1 - 0.03, DWARF * 0.5),
                        0.03,
                        DWARF - 0.1,
                    );
                    wood.beam(at(s0, 0.05), at(s1, 0.05), 0.07, 0.1);
                    let s = Vec2::new(rng.f(), rng.f());
                    if !rng.chance(0.12) {
                        let quad = [
                            at(s0 + 0.03, DWARF),
                            at(s1 - 0.03, DWARF),
                            at(s1 - 0.03, HEAD),
                            at(s0 + 0.03, HEAD),
                        ];
                        glass.quad(
                            quad,
                            [
                                s,
                                s + Vec2::new(0.4, 0.0),
                                s + Vec2::new(0.4, 0.6),
                                s + Vec2::new(0.0, 0.6),
                            ],
                        );
                    }
                    // Glazing bar across the middle of the light.
                    wood.beam(at(s0, 1.7), at(s1, 1.7), 0.035, 0.035);
                }
                for k in 0..=bays {
                    let s = r0 + k as f32 * step;
                    wood.beam(at(s, 0.0), at(s, TOP), 0.07, 0.07);
                }
                // The sill stops at the jambs.
                wood.beam(at(r0, DWARF), at(r1, DWARF), 0.09, 0.06);
            }
            wood.beam(at(0.0, HEAD), at(len, HEAD), 0.08, 0.07);
            wood.beam(at(0.0, TOP - 0.06), at(len, TOP - 0.06), 0.09, 0.12);
            // Boarding between head and top plate.
            wood.beam(
                at(0.0, (HEAD + TOP) * 0.5 - 0.02),
                at(len, (HEAD + TOP) * 0.5 - 0.02),
                0.025,
                TOP - HEAD - 0.1,
            );
        };
    let front_a = Vec3::new(ox, 0.0, oz);
    let front_b = Vec3::new(ex, 0.0, oz);
    partition(
        &mut wood,
        &mut glass,
        front_a,
        front_b,
        Some((OFFICE_DOOR.0 - ox, OFFICE_DOOR.1 - ox)),
    );
    partition(&mut wood, &mut glass, Vec3::new(ox, 0.0, ez), front_a, None);
    // The door, standing ajar, with a half-glazed top.
    let hinge = Vec3::new(OFFICE_DOOR.1, 0.0, oz);
    let door = place(hinge, PI - 1.05);
    {
        let mut d = Local {
            part: &mut wood,
            m: door,
        };
        d.bx(Vec3::new(0.46, 0.55, 0.0), Vec3::new(0.9, 1.06, 0.04));
        for x in [0.04_f32, 0.88] {
            d.bx(Vec3::new(x, 1.68, 0.0), Vec3::new(0.08, 1.24, 0.045));
        }
        d.bx(Vec3::new(0.46, 2.26, 0.0), Vec3::new(0.92, 0.1, 0.045));
    }
    {
        let mut d = Local {
            part: &mut glass,
            m: door,
        };
        d.quad(
            [
                Vec3::new(0.08, 1.08, 0.0),
                Vec3::new(0.84, 1.08, 0.0),
                Vec3::new(0.84, 2.2, 0.0),
                Vec3::new(0.08, 2.2, 0.0),
            ],
            [
                Vec2::ZERO,
                Vec2::new(0.5, 0.0),
                Vec2::new(0.5, 0.7),
                Vec2::new(0.0, 0.7),
            ],
        );
    }
    brass.ball(door.transform_point3(Vec3::new(0.8, 1.02, 0.05)), 0.03, 8);
    brass.bxm(
        door * Mat4::from_translation(Vec3::new(0.8, 1.02, 0.024)),
        Vec3::new(0.05, 0.14, 0.008),
    );
    // Ceiling of boards on joists, with a few forgotten crates on top.
    boards.bx(
        Vec3::new((ox + ex) * 0.5, TOP + 0.02, (oz + ez) * 0.5),
        Vec3::new(ex - ox + 0.1, 0.04, ez - oz + 0.1),
    );
    for k in 0..6 {
        let z = oz + 0.3 + k as f32 * 1.25;
        wood.bx(
            Vec3::new((ox + ex) * 0.5, TOP - 0.06, z),
            Vec3::new(ex - ox, 0.12, 0.06),
        );
    }
    for (x, z, s) in [
        (4.8, 14.6, 0.55),
        (5.7, 15.1, 0.4),
        (6.3, 17.4, 0.6),
        (4.6, 18.6, 0.45),
    ] {
        wood.bxr(
            Vec3::new(x, TOP + 0.04 + s * 0.5, z),
            Vec3::splat(s),
            Quat::from_rotation_y(rng.f()),
        );
    }
    // Plastered back walls up to the ceiling, over the brick.
    plaster.bx(
        Vec3::new(ex - 0.02, TOP * 0.5, (oz + ez) * 0.5),
        Vec3::new(0.04, TOP, ez - oz - 0.08),
    );
    plaster.bx(
        Vec3::new((ox + ex) * 0.5, TOP * 0.5, ez - 0.02),
        Vec3::new(ex - ox - 0.1, TOP, 0.04),
    );

    // Desk under the side wall, with a lamp, ledgers and a telephone.
    let desk = place(Vec3::new(6.35, 0.0, 15.3), 0.0);
    {
        let mut d = Local {
            part: &mut wood,
            m: desk,
        };
        d.bx(Vec3::new(0.0, 0.76, 0.0), Vec3::new(0.85, 0.05, 1.7));
        for z in [-0.6_f32, 0.6] {
            d.bx(Vec3::new(0.0, 0.37, z), Vec3::new(0.78, 0.74, 0.42));
            for k in 0..3 {
                d.bx(
                    Vec3::new(-0.4, 0.16 + k as f32 * 0.22, z),
                    Vec3::new(0.02, 0.18, 0.36),
                );
            }
        }
        // Chair, pushed back and turned.
        let chair = Mat4::from_rotation_translation(
            Quat::from_rotation_y(0.5),
            Vec3::new(-0.95, 0.0, 0.25),
        );
        d.m = desk * chair;
        d.bx(Vec3::new(0.0, 0.46, 0.0), Vec3::new(0.42, 0.04, 0.42));
        for (x, z) in [(-0.18, -0.18), (0.18, -0.18), (-0.18, 0.18), (0.18, 0.18)] {
            d.bx(Vec3::new(x, 0.23, z), Vec3::new(0.04, 0.46, 0.04));
        }
        for x in [-0.18_f32, 0.18] {
            d.bx(Vec3::new(x, 0.75, -0.19), Vec3::new(0.04, 0.6, 0.035));
        }
        d.bx(Vec3::new(0.0, 0.95, -0.19), Vec3::new(0.4, 0.12, 0.03));
    }
    {
        let mut d = Local {
            part: &mut paper,
            m: desk,
        };
        for k in 0..4 {
            d.bxr(
                Vec3::new(-0.1, 0.8 + k as f32 * 0.035, 0.45),
                Vec3::new(0.3, 0.03, 0.22),
                Quat::from_rotation_y(0.2 * k as f32),
            );
        }
        d.bxr(
            Vec3::new(-0.05, 0.79, -0.1),
            Vec3::new(0.42, 0.012, 0.3),
            Quat::from_rotation_y(-0.2),
        );
    }
    // Banker's lamp: brass stem, enamel shade, a bulb that still burns (base flush on desk y=0.785).
    brass.tube(
        DESK_LAMP - Vec3::Y * 0.515,
        DESK_LAMP - Vec3::Y * 0.49,
        0.09,
        0.08,
        12,
        true,
    );
    brass.rod(
        DESK_LAMP - Vec3::Y * 0.49,
        DESK_LAMP - Vec3::Y * 0.08,
        0.012,
        6,
    );
    let mut shade = Part::new();
    shade.tube(
        DESK_LAMP - Vec3::Y * 0.08,
        DESK_LAMP + Vec3::Y * 0.02,
        0.17,
        0.06,
        14,
        true,
    );
    lamp.ball(DESK_LAMP - Vec3::Y * 0.1, 0.035, 8);
    // Telephone.
    iron.bx(Vec3::new(6.5, 0.83, 15.9), Vec3::new(0.16, 0.1, 0.2));
    iron.rod(
        Vec3::new(6.5, 0.9, 15.82),
        Vec3::new(6.5, 0.9, 15.98),
        0.025,
        6,
    );
    // Filing cabinet, a cast-iron stove with its flue, shelves of ledgers.
    for k in 0..4 {
        iron.bx(
            Vec3::new(6.68, 0.2 + k as f32 * 0.36, 18.9),
            Vec3::new(0.56, 0.34, 0.46),
        );
        brass.bx(
            Vec3::new(6.39, 0.22 + k as f32 * 0.36, 18.9),
            Vec3::new(0.02, 0.03, 0.14),
        );
    }
    let stove = Vec3::new(4.5, 0.0, 19.3);
    iron.tube(
        stove + Vec3::Y * 0.12,
        stove + Vec3::Y * 0.82,
        0.24,
        0.2,
        14,
        true,
    );
    iron.tube(stove, stove + Vec3::Y * 0.12, 0.2, 0.26, 14, true);
    iron.pipe(
        &[
            stove + Vec3::Y * 0.82,
            stove + Vec3::Y * 2.2,
            stove + Vec3::new(0.0, 2.5, 0.3),
            stove + Vec3::new(0.0, 9.25, 0.3),
        ],
        0.07,
        10,
    );
    // Cast-iron ceiling thimble where the flue passes through the office roof.
    iron.tube(
        stove + Vec3::new(0.0, TOP - 0.04, 0.3),
        stove + Vec3::new(0.0, TOP + 0.08, 0.3),
        0.115,
        0.115,
        14,
        true,
    );
    for k in 0..3 {
        let y = 1.3 + k as f32 * 0.38;
        wood.bx(Vec3::new(5.75, y, ez - 0.16), Vec3::new(1.5, 0.03, 0.26));
        let mut x = 5.05;
        while x < 6.4 {
            let w = rng.range(0.04, 0.09);
            let h = rng.range(0.22, 0.32);
            if !rng.chance(0.15) {
                paper.bxr(
                    Vec3::new(x, y + 0.015 + h * 0.5, ez - 0.17),
                    Vec3::new(w, h, 0.2),
                    Quat::from_rotation_z(rng.jitter(0.06)),
                );
            }
            x += w + 0.008;
        }
    }
    // Notice board on the side wall, and a round clock stopped at ten past four.
    let mut board = Part::new();
    board.card(
        Vec3::new(ex - 0.05, 1.65, 17.2),
        Vec3::new(0.0, 0.0, 0.75),
        Vec3::new(0.0, 0.5, 0.0),
        [0.0, 0.0, 1.0, 1.0],
    );
    wood.bx(
        Vec3::new(ex - 0.045, 1.65, 17.2),
        Vec3::new(0.02, 1.08, 1.58),
    );
    let clock = Vec3::new(5.6, 2.25, ez - 0.05);
    iron.tube(clock, clock - Vec3::Z * 0.06, 0.19, 0.19, 20, true);
    paper.tube(
        clock - Vec3::Z * 0.06,
        clock - Vec3::Z * 0.065,
        0.165,
        0.165,
        20,
        true,
    );
    iron.beam(
        clock - Vec3::Z * 0.07,
        clock + Vec3::new(0.07, 0.06, -0.07),
        0.012,
        0.012,
    );
    iron.beam(
        clock - Vec3::Z * 0.07,
        clock + Vec3::new(0.11, -0.09, -0.07),
        0.009,
        0.009,
    );
    // A coat on a hook and a key rack by the door.
    iron.bx(Vec3::new(ox + 0.06, 1.75, 16.4), Vec3::new(0.03, 0.04, 0.9));
    let mut cloth = Part::new();
    cloth.bxr(
        Vec3::new(ox + 0.14, 1.25, 16.2),
        Vec3::new(0.12, 0.95, 0.42),
        Quat::from_rotation_x(0.04),
    );
    cloth.bxr(
        Vec3::new(ox + 0.12, 1.3, 16.75),
        Vec3::new(0.08, 0.8, 0.3),
        Quat::from_rotation_x(-0.05),
    );

    // Colliders: the partitions with the doorway, and the furniture.
    stage.solid(Vec3::new(ox - 0.05, 0.0, oz), Vec3::new(ox + 0.05, TOP, ez));
    stage.solid(
        Vec3::new(ox, 0.0, oz - 0.05),
        Vec3::new(OFFICE_DOOR.0, TOP, oz + 0.05),
    );
    stage.solid(
        Vec3::new(OFFICE_DOOR.1, 0.0, oz - 0.05),
        Vec3::new(ex, TOP, oz + 0.05),
    );
    stage.solid(
        Vec3::new(ox, HEAD, oz - 0.05),
        Vec3::new(ex, TOP + 0.7, oz + 0.05),
    );
    stage.solid(Vec3::new(5.92, 0.0, 14.45), Vec3::new(6.8, 0.8, 16.15));
    stage.solid(Vec3::new(6.38, 0.0, 18.65), Vec3::new(7.0, 1.5, 19.15));
    stage.solid(Vec3::new(4.2, 0.0, 19.0), Vec3::new(4.8, 2.6, 19.6));
    stage.colliders.push(crate::zone::Collider::Box {
        center: door.transform_point3(Vec3::new(0.46, 1.1, 0.0)),
        half_extents: Vec3::new(0.46, 1.1, 0.04),
        rotation: Quat::from_rotation_y(PI - 1.05),
    });

    stage.emit(wood, mats.joinery, Emit::PROP);
    stage.emit(glass, mats.pane_dirty, Emit::GHOST);
    stage.emit(boards, mats.boards, Emit::PROP);
    stage.emit(iron, mats.iron, Emit::PROP);
    stage.emit(paper, mats.paper, Emit::GHOST);
    stage.emit(shade, mats.enamel, Emit::PROP);
    stage.emit(lamp, mats.bulb, Emit::GHOST);
    stage.emit(brass, mats.brass, Emit::GHOST);
    stage.emit(plaster, mats.plaster, Emit::BAKED);
    stage.emit(board, mats.notices, Emit::GHOST);
    stage.emit(cloth, mats.cloth, Emit::GHOST);
}
