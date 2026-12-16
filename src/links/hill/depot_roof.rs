//! The depot's roofs: rusted sheet on iron trusses, with glazed lights, sheets missing, two
//! raised lanterns along the car shed's ridge, ventilators, and the hole in the workshop's
//! north pitch where the slide comes in.

use relic::prelude::*;

use super::DEPOT;
use super::buildings::Shared;
use super::collar::{self, Crossing};
use super::depot::{ANNEX, HALF_Z, MAIN, Parts, Shed, THICK};

/// How far the sheets overhang the walls.
const OVERHANG: f32 = 0.55;

/// What takes the place of the sheets in part of a pitch.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Cut {
    /// Patent glazing.
    Light,
    /// Nothing: the sheets are gone, or were cut away.
    Hole,
}

/// A rectangle of a pitch: from `x0` to `x1` along the building, `s0` to `s1` of the way up.
#[derive(Clone, Copy, Debug)]
struct Patch {
    x0: f32,
    x1: f32,
    s0: f32,
    s1: f32,
    cut: Cut,
}

/// Height of a shed's roof over a point `z` from its centre line.
fn roof_height(shed: Shed, z: f32) -> f32 {
    shed.ridge + 0.12 - (shed.ridge - shed.eaves + 0.24) * z.abs() / (HALF_Z + OVERHANG)
}

/// One pitch of a roof, on `side`, from `x0` to `x1`, with `patches` taken out of it.
fn pitch(p: &mut Parts, shed: Shed, side: f32, (x0, x1): (f32, f32), patches: &[Patch]) {
    let eave = DEPOT + Vec3::new(0.0, shed.eaves - 0.12, side * (HALF_Z + OVERHANG));
    let ridge = DEPOT + Vec3::Y * (shed.ridge + 0.12);
    let length = (ridge - eave).length();
    let up = (ridge - eave) / length;
    let mut normal = Vec3::X.cross(up).normalize();
    if normal.y < 0.0 {
        normal = -normal;
    }
    let at = |x: f32, s: f32| eave + Vec3::X * x + up * (s * length);
    let mut xs = vec![x0, x1];
    let mut ss = vec![0.0, 1.0];
    for patch in patches {
        xs.extend([patch.x0, patch.x1]);
        ss.extend([patch.s0, patch.s1]);
    }
    xs.sort_by(f32::total_cmp);
    ss.sort_by(f32::total_cmp);
    for x in xs.windows(2) {
        for s in ss.windows(2) {
            if x[1] - x[0] < 1e-3 || s[1] - s[0] < 1e-4 {
                continue;
            }
            let (xm, sm) = ((x[0] + x[1]) * 0.5, (s[0] + s[1]) * 0.5);
            let cut = patches
                .iter()
                .find(|c| xm > c.x0 && xm < c.x1 && sm > c.s0 && sm < c.s1)
                .map(|c| c.cut);
            let corners = [
                at(x[0], s[0]),
                at(x[1], s[0]),
                at(x[1], s[1]),
                at(x[0], s[1]),
            ];
            let uv = [
                [x[0], s[0] * length],
                [x[1], s[0] * length],
                [x[1], s[1] * length],
                [x[0], s[1] * length],
            ];
            match cut {
                None => {
                    p.roof.quad(corners, uv, normal);
                    p.under
                        .quad(corners.map(|c| c - normal * 0.09), uv, -normal);
                }
                Some(Cut::Light) => {
                    p.glass.quad(
                        corners,
                        uv.map(|[u, v]| [u * 1.3 + side * 2.0, v * 1.3]),
                        normal,
                    );
                }
                Some(Cut::Hole) => {}
            }
        }
    }
    for patch in patches.iter().filter(|c| c.cut == Cut::Light) {
        let mut bar = patch.x0;
        while bar <= patch.x1 + 0.01 {
            p.iron
                .beam(at(bar, patch.s0), at(bar, patch.s1), 0.06, 0.08);
            bar += (patch.x1 - patch.x0) / 6.0;
        }
        for s in [patch.s0, patch.s1] {
            p.iron.beam(at(patch.x0, s), at(patch.x1, s), 0.1, 0.1);
        }
    }
    // Purlins under the sheets, split around any roof hole (such as the slide breach) so no
    // iron bar ever cuts across the open slide bore.
    for s in [0.2, 0.5, 0.8] {
        let mut gaps: Vec<(f32, f32)> = patches
            .iter()
            .filter(|c| c.cut == Cut::Hole && s >= c.s0 - 0.04 && s <= c.s1 + 0.04)
            .map(|c| (c.x0, c.x1))
            .collect();
        gaps.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut cursor = x0 + 0.2;
        let end = x1 - 0.2;
        for (g0, g1) in gaps {
            if g0 > cursor + 0.05 {
                p.iron.beam(
                    at(cursor, s) - normal * 0.16,
                    at(g0.min(end), s) - normal * 0.16,
                    0.08,
                    0.12,
                );
            }
            cursor = cursor.max(g1);
        }
        if end > cursor + 0.05 {
            p.iron.beam(
                at(cursor, s) - normal * 0.16,
                at(end, s) - normal * 0.16,
                0.08,
                0.12,
            );
        }
    }
}

/// The iron trusses of a shed, one over every pier: tie, rafters, king post and struts, with a
/// lamp shade hanging from each. `breach` optionally names `(side, x0, x1)` where the slide tube
/// cuts through a pitch so that rafter and strut are omitted rather than crossing the bore.
fn trusses(p: &mut Parts, shed: Shed, bays: u32, breach: Option<(f32, f32, f32)>) {
    let bay = (shed.x1 - shed.x0) / bays as f32;
    for i in 1..bays {
        let x = shed.x0 + bay * i as f32;
        let q = |z: f32, y: f32| DEPOT + Vec3::new(x, y, z);
        let span = HALF_Z - THICK;
        let (eaves, ridge) = (shed.eaves, shed.ridge);
        p.iron
            .beam(q(-span, eaves - 0.3), q(span, eaves - 0.3), 0.1, 0.16);
        p.iron
            .beam(q(0.0, eaves - 0.3), q(0.0, ridge - 0.15), 0.08, 0.08);
        for side in [-1.0_f32, 1.0] {
            let cut = breach.is_some_and(|(bs, bx0, bx1)| bs == side && x >= bx0 && x <= bx1);
            if cut {
                continue;
            }
            p.iron.beam(
                q(side * span, eaves - 0.25),
                q(0.0, ridge - 0.2),
                0.09,
                0.14,
            );
            p.iron.beam(
                q(0.0, eaves - 0.3),
                q(side * span * 0.5, (eaves + ridge) * 0.5 - 0.3),
                0.06,
                0.06,
            );
        }
        for z in [-3.2_f32, 3.2] {
            p.iron.rod(q(z, eaves - 0.3), q(z, eaves - 1.6), 0.012, 6);
            p.iron
                .cone(q(z, eaves - 1.6), q(z, eaves - 1.8), 0.05, 0.26, 12);
        }
    }
}

/// A raised lantern astride the ridge of the car shed from `x0` to `x1`: glazed sides under a
/// small roof of its own.
fn lantern(p: &mut Parts, x0: f32, x1: f32) {
    let half = 1.3;
    let foot = roof_height(MAIN, half);
    let (eaves, ridge) = (foot + 1.05, foot + 1.6);
    let at = |x: f32, y: f32, z: f32| DEPOT + Vec3::new(x, y, z);
    for side in [-1.0_f32, 1.0] {
        let z = side * half;
        p.glass.quad(
            [
                at(x0, foot, z),
                at(x1, foot, z),
                at(x1, eaves, z),
                at(x0, eaves, z),
            ],
            [
                [x0, 4.0 + side],
                [x1, 4.0 + side],
                [x1, 3.0 + side],
                [x0, 3.0 + side],
            ],
            Vec3::Z * side,
        );
        let mut x = x0;
        while x <= x1 + 0.01 {
            p.iron
                .beam(at(x, foot - 0.1, z), at(x, eaves, z), 0.07, 0.07);
            x += (x1 - x0) / 8.0;
        }
        for y in [foot + 0.04, eaves] {
            p.iron.beam(at(x0, y, z), at(x1, y, z), 0.09, 0.09);
        }
        // Its roof, overhanging all round.
        let (lo, hi) = (side * (half + 0.4), 0.0);
        let normal = Vec3::new(0.0, half + 0.4, side * (ridge - eaves + 0.15)).normalize();
        let corners = [
            at(x0 - 0.3, eaves - 0.15, lo),
            at(x1 + 0.3, eaves - 0.15, lo),
            at(x1 + 0.3, ridge, hi),
            at(x0 - 0.3, ridge, hi),
        ];
        let uv = [[x0, 0.0], [x1, 0.0], [x1, 1.9], [x0, 1.9]];
        p.roof.quad(corners, uv, normal);
        p.under
            .quad(corners.map(|c| c - normal * 0.06), uv, -normal);
    }
    // The ends: sheeted.
    for (x, n) in [(x0, -1.0_f32), (x1, 1.0)] {
        p.roof.quad(
            [
                at(x, foot - 0.5, -half),
                at(x, foot - 0.5, half),
                at(x, eaves, half),
                at(x, eaves, -half),
            ],
            [[0.0, 1.5], [2.0 * half, 1.5], [2.0 * half, 0.0], [0.0, 0.0]],
            Vec3::X * n,
        );
        p.roof.quad(
            [
                at(x, eaves, -half),
                at(x, eaves, half),
                at(x, ridge - 0.05, 0.0),
                at(x, ridge - 0.05, 0.0),
            ],
            [[0.0, 0.6], [2.0 * half, 0.6], [half, 0.0], [half, 0.0]],
            Vec3::X * n,
        );
    }
}

/// Whether `p` is under the depot's roofs.
fn inside(p: Vec3) -> bool {
    let q = p - DEPOT;
    let shed = if q.x < MAIN.x0 { ANNEX } else { MAIN };
    q.x > ANNEX.x0 && q.x < MAIN.x1 && q.z.abs() < HALF_Z + OVERHANG && q.y < roof_height(shed, q.z)
}

/// The hole cut in the workshop's roof for the slide, as a patch of the pitch it is in.
fn slide_hole(c: &Crossing) -> (f32, Patch) {
    let q = c.at - DEPOT;
    let side = if q.z < 0.0 { -1.0 } else { 1.0 };
    let s = 1.0 - q.z.abs() / (HALF_Z + OVERHANG);
    let patch = Patch {
        x0: (q.x - 2.5).max(ANNEX.x0 + 0.4),
        x1: (q.x + 2.3).min(ANNEX.x1 - 0.4),
        s0: (s - 0.2).max(0.03),
        s1: (s + 0.22).min(0.97),
        cut: Cut::Hole,
    };
    (side, patch)
}

/// Adds both roofs.
pub(super) fn add(p: &mut Parts, shared: &mut Shared) {
    let light = |centre: f32, half: f32| Patch {
        x0: centre - half,
        x1: centre + half,
        s0: 0.34,
        s1: 0.7,
        cut: Cut::Light,
    };
    let reach = (MAIN.x0 + 0.05, MAIN.x1 + 0.6);
    let lights = [
        light(-4.6, 1.7),
        light(2.6, 1.7),
        light(9.8, 1.7),
        light(16.4, 1.7),
    ];
    pitch(p, MAIN, 1.0, reach, &lights);
    // On the north side one light has lost its glass and a run of sheets has blown off.
    let mut north = lights.to_vec();
    north[1].cut = Cut::Hole;
    north.push(Patch {
        x0: 11.9,
        x1: 13.7,
        s0: 0.74,
        s1: 0.93,
        cut: Cut::Hole,
    });
    north.push(Patch {
        x0: -8.0,
        x1: -6.6,
        s0: 0.05,
        s1: 0.3,
        cut: Cut::Hole,
    });
    pitch(p, MAIN, -1.0, reach, &north);

    let crossing = collar::crossing(2, false, inside);
    let hole = crossing.as_ref().map(slide_hole);
    let reach = (ANNEX.x0 - 0.6, ANNEX.x1);
    for side in [-1.0_f32, 1.0] {
        let mut patches = Vec::new();
        match hole {
            Some((on, patch)) if on == side => patches.push(patch),
            _ => patches.push(light(-14.5, 1.6)),
        }
        pitch(p, ANNEX, side, reach, &patches);
    }
    if let Some(c) = crossing {
        let side = if c.at.z < DEPOT.z { -1.0 } else { 1.0 };
        let normal = Vec3::new(
            0.0,
            HALF_Z + OVERHANG,
            side * (ANNEX.ridge - ANNEX.eaves + 0.24),
        )
        .normalize();
        collar::flashing(&mut shared.steel, &c, normal, 0.5);
        collar::flange(&mut shared.steel, &c, 0.9, 0.2);
    }

    trusses(p, MAIN, 5, None);
    let annex_breach = hole.map(|(side, patch)| (side, patch.x0 - 0.3, patch.x1 + 0.3));
    trusses(p, ANNEX, 2, annex_breach);
    lantern(p, -6.0, 2.0);
    lantern(p, 7.0, 15.0);
    // Ridge cappings and ventilators.
    for (shed, x0, x1) in [
        (MAIN, MAIN.x0, MAIN.x1 + 0.6),
        (ANNEX, ANNEX.x0 - 0.6, ANNEX.x1),
    ] {
        let y = shed.ridge + 0.16;
        shared.steel.beam(
            DEPOT + Vec3::new(x0, y, 0.0),
            DEPOT + Vec3::new(x1, y, 0.0),
            0.1,
            0.36,
        );
    }
    for (x, shed) in [(4.5, MAIN), (17.6, MAIN), (-17.2, ANNEX), (-11.6, ANNEX)] {
        let at = DEPOT + Vec3::new(x, shed.ridge + 0.1, 0.0);
        shared.steel.rod(at, at + Vec3::Y * 0.8, 0.26, 8);
        shared
            .steel
            .cone(at + Vec3::Y * 0.85, at + Vec3::Y * 1.2, 0.46, 0.05, 8);
    }
}
