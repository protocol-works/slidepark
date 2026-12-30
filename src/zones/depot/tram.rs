//! The two tramcars: bodywork, platforms and interior. Running gear and roof gear are in
//! `gear.rs`. A car is built around its own origin (track centre at rail level, ends towards
//! `-Z` and `+Z`) and placed by a matrix.

use std::f32::consts::PI;

use relic::prelude::*;

use super::Mats;
use super::kit::{Emit, Local, Part, Rng, Stage};

/// Half the body length and width.
pub(super) const HALF_LEN: f32 = 5.3;
pub(super) const HALF_WID: f32 = 1.1;
/// Top of the car floor above the rail.
pub(super) const FLOOR: f32 = 0.78;
/// Where the saloon ends and the platforms begin.
pub(super) const BULKHEAD: f32 = 3.7;
/// Height of the step boards.
pub(super) const STEP: f32 = 0.4;
/// The platform doorway along the car: from the bulkhead side to the corner pillar.
pub(super) const DOORWAY: (f32, f32) = (3.86, 4.8);
/// Half the width of the door in the bulkhead.
pub(super) const BULKHEAD_DOOR: f32 = 0.46;
pub(super) const WAIST: f32 = 1.72;
pub(super) const CANT: f32 = 2.62;
pub(super) const EAVE: f32 = 2.84;
pub(super) const CROWN: f32 = 3.2;

/// What separates the wreck from the car that still runs.
#[derive(Clone, Copy)]
pub(super) struct Car {
    pub(super) at: Mat4,
    pub(super) wreck: bool,
    pub(super) seed: u32,
}

/// The parts of one car, by material.
pub(super) struct CarParts {
    pub(super) upper: Part,
    pub(super) lower: Part,
    pub(super) roof: Part,
    pub(super) wood: Part,
    pub(super) iron: Part,
    pub(super) rust: Part,
    pub(super) brass: Part,
    pub(super) glass: Part,
    pub(super) grimy: Part,
    pub(super) lamp: Part,
    pub(super) blind: Part,
    pub(super) black: Part,
    pub(super) porcelain: Part,
    pub(super) wire: Part,
    pub(super) deck: Part,
    pub(super) slat: Part,
    pub(super) leather: Part,
    pub(super) globe: Part,
    pub(super) cards: Part,
}

impl CarParts {
    fn new() -> Self {
        Self {
            upper: Part::new(),
            lower: Part::new(),
            roof: Part::new(),
            wood: Part::new(),
            iron: Part::new(),
            rust: Part::new(),
            brass: Part::new(),
            glass: Part::new(),
            grimy: Part::new(),
            lamp: Part::new(),
            blind: Part::new(),
            black: Part::new(),
            porcelain: Part::new(),
            wire: Part::new(),
            deck: Part::new(),
            slat: Part::new(),
            leather: Part::new(),
            globe: Part::new(),
            cards: Part::new(),
        }
    }
}

/// One arc of the roof section at `z`: points from the left eave over the crown to the right
/// eave, `squeeze` narrowing it towards the ends of the car.
pub(super) fn roof_section(z: f32, squeeze: f32, drop: f32) -> Vec<Vec3> {
    const N: u32 = 12;
    (0..=N)
        .map(|i| {
            let a = PI * i as f32 / N as f32;
            Vec3::new(
                -(HALF_WID + 0.05) * a.cos() * squeeze,
                EAVE - drop + (CROWN - EAVE) * a.sin().max(0.0).powf(0.8) * squeeze,
                z,
            )
        })
        .collect()
}

/// Builds the body of `car` into `p`.
fn body(p: &mut CarParts, car: &Car, rng: &mut Rng) {
    let m = car.at;
    let wreck = car.wreck;
    macro_rules! on {
        ($part:ident) => {
            Local {
                part: &mut p.$part,
                m,
            }
        };
    }
    let v = Vec3::new;

    // Underframe: solebars, headstocks, cross members and the floor.
    for side in [-1.0_f32, 1.0] {
        on!(iron).bx(v(side * 1.0, 0.66, 0.0), v(0.1, 0.2, 10.2));
        on!(iron).bx(v(side * 1.06, 0.58, 0.0), v(0.08, 0.04, 10.2));
    }
    for z in [-5.16_f32, 5.16] {
        on!(iron).bx(v(0.0, 0.66, z), v(2.1, 0.2, 0.12));
    }
    for k in -4..=4 {
        on!(iron).bx(v(0.0, 0.68, k as f32 * 1.1), v(1.9, 0.12, 0.07));
    }
    on!(deck).bx(v(0.0, FLOOR - 0.025, 0.0), v(2.14, 0.05, 10.5));

    // Saloon sides.
    let bay = BULKHEAD * 2.0 / 6.0;
    for side in [-1.0_f32, 1.0] {
        let x = side * HALF_WID;
        for i in 0..6 {
            let z = -BULKHEAD + bay * (i as f32 + 0.5);
            // The wreck has lost a panel or two on the side facing the aisle.
            let gone = wreck && side > 0.0 && (i == 2 || i == 4);
            if gone {
                for k in 0..4 {
                    on!(rust).bx(
                        v(
                            x - side * 0.02,
                            1.25,
                            z - bay * 0.5 + bay * (k as f32 + 0.5) / 4.0,
                        ),
                        v(0.04, 0.94, 0.035),
                    );
                }
                on!(rust).bx(v(x - side * 0.02, 1.22, z), v(0.03, 0.05, bay));
            } else {
                on!(lower).bx(
                    v(x, (FLOOR + WAIST) * 0.5 - 0.06, z),
                    v(0.045, WAIST - FLOOR + 0.12, bay),
                );
            }
            // Window: glass, or what is left.
            let roll = rng.f();
            let pane = if wreck { roll < 0.3 } else { roll < 0.96 };
            if pane {
                let quad = [
                    v(x, WAIST + 0.04, z - bay * 0.5 + 0.05),
                    v(x, WAIST + 0.04, z + bay * 0.5 - 0.05),
                    v(x, CANT - 0.02, z + bay * 0.5 - 0.05),
                    v(x, CANT - 0.02, z - bay * 0.5 + 0.05),
                ];
                let flip = if rng.chance(0.5) { 1.0 } else { 0.0 };
                let uv = [
                    Vec2::new(flip, 1.0),
                    Vec2::new(1.0 - flip, 1.0),
                    Vec2::new(1.0 - flip, 0.0),
                    Vec2::new(flip, 0.0),
                ];
                if wreck {
                    on!(grimy).quad(quad, uv);
                } else {
                    on!(glass).quad(quad, uv);
                }
            } else if wreck && rng.chance(0.6) {
                // A shard left in a corner of the frame.
                let (z0, z1) = (z - bay * 0.5 + 0.05, z - bay * 0.5 + rng.range(0.3, 0.7));
                let top = WAIST + rng.range(0.25, 0.6);
                let tri = [
                    v(x, WAIST + 0.04, z0),
                    v(x, WAIST + 0.04, z1),
                    v(x, top, z0),
                ];
                let uv = [Vec2::ZERO, Vec2::new(0.3, 0.0), Vec2::new(0.0, 0.3)];
                p.grimy.tri(tri.map(|q| m.transform_point3(q)), uv);
            }
            // Drop-light rail across each window.
            on!(upper).bx(v(x, CANT - 0.2, z), v(0.04, 0.03, bay));
        }
        for i in 0..=6 {
            let z = -BULKHEAD + bay * i as f32;
            on!(upper).bx(v(x, (WAIST + CANT) * 0.5, z), v(0.06, CANT - WAIST, 0.09));
        }
        // Waist rail, rubbing strip and cant rail.
        // In two lengths each, so no piece of painted bodywork spans the middle of the car
        // (the two halves of a side are painted from different rows of the livery sheet).
        for half in [-1.0_f32, 1.0] {
            let rail = BULKHEAD + 0.05;
            on!(upper).bx(
                v(x + side * 0.012, WAIST, half * rail * 0.5),
                v(0.05, 0.07, rail),
            );
            on!(lower).bx(
                v(x + side * 0.014, 1.2, half * BULKHEAD * 0.5),
                v(0.04, 0.05, BULKHEAD),
            );
            let cant = HALF_LEN - 0.45;
            on!(upper).bx(
                v(x, (CANT + EAVE) * 0.5, half * cant * 0.5),
                v(0.06, EAVE - CANT, cant),
            );
        }
        // Gutter.
        on!(iron).bx(
            v(x + side * 0.05, EAVE - 0.02, 0.0),
            v(0.05, 0.04, HALF_LEN * 2.0 - 0.6),
        );
    }

    // Platforms: dash, windscreen, pillars, bulkhead.
    for end in [-1.0_f32, 1.0] {
        let zf = end * HALF_LEN;
        let zc = end * 4.86;
        // Three facets: flat centre, two cheeks swept back to the corner pillars.
        let facets = [
            (v(-HALF_WID, 0.0, zc), v(-0.62, 0.0, zf)),
            (v(-0.62, 0.0, zf), v(0.62, 0.0, zf)),
            (v(0.62, 0.0, zf), v(HALF_WID, 0.0, zc)),
        ];
        for (k, (a, b)) in facets.iter().enumerate() {
            let mid = (*a + *b) * 0.5;
            let d = *b - *a;
            let yaw = (-d.z).atan2(d.x);
            let rot = Quat::from_rotation_y(yaw);
            let len = d.length();
            on!(lower).bxr(
                mid + Vec3::Y * ((FLOOR + WAIST) * 0.5 - 0.06),
                v(len, WAIST - FLOOR + 0.12, 0.045),
                rot,
            );
            on!(upper).bxr(mid + Vec3::Y * WAIST, v(len + 0.02, 0.07, 0.07), rot);
            on!(upper).bxr(
                mid + Vec3::Y * (CANT + EAVE) * 0.5,
                v(len, EAVE - CANT, 0.06),
                rot,
            );
            // Windscreen.
            let pane = if wreck { rng.chance(0.25) } else { true };
            if pane {
                let up = Vec3::Y;
                let c = mid + up * (WAIST + CANT) * 0.5;
                let half = d * 0.5 * 0.9;
                let quad = [
                    c - half - up * 0.42,
                    c + half - up * 0.42,
                    c + half + up * 0.42,
                    c - half + up * 0.42,
                ];
                let uv = [Vec2::Y, Vec2::ONE, Vec2::X, Vec2::ZERO];
                if wreck {
                    on!(grimy).quad(quad, uv);
                } else {
                    on!(glass).quad(quad, uv);
                }
            }
            if k == 1 {
                // Headlamp, destination box and number.
                let nose = v(0.0, 1.18, zf + end * 0.03);
                // The headlamp: a drum on the dash, a reflector bowl inside it with the bulb
                // at the bottom, a brass bezel and a glass in front.
                let out = Vec3::Z * end;
                on!(iron).tube(nose, nose + out * 0.1, 0.15, 0.17, 16, true);
                on!(iron).tube(nose + out * 0.1, nose + out * 0.19, 0.17, 0.165, 16, false);
                on!(brass).torus(nose + out * 0.19, Vec3::Z, 0.158, 0.02, (20, 6));
                let rings: [(f32, f32); 5] = [
                    (0.150, 0.185),
                    (0.128, 0.150),
                    (0.095, 0.122),
                    (0.058, 0.108),
                    (0.0, 0.104),
                ];
                const SIDES: usize = 20;
                for (k, pair) in rings.windows(2).enumerate() {
                    for i in 0..SIDES {
                        let at = |r: f32, d: f32, i: usize| {
                            let a = i as f32 / SIDES as f32 * 2.0 * PI;
                            m.transform_point3(nose + out * d + v(a.cos() * r, a.sin() * r, 0.0))
                        };
                        let quad = [
                            at(pair[0].0, pair[0].1, i),
                            at(pair[0].0, pair[0].1, i + 1),
                            at(pair[1].0, pair[1].1, i + 1),
                            at(pair[1].0, pair[1].1, i),
                        ];
                        let towards = m.transform_vector3(out);
                        let uv = [Vec2::ZERO; 4];
                        // The bowl is silvered brass; one band of it glows where the
                        // filament is mirrored, round the small bulb at the bottom.
                        match (wreck, k) {
                            (true, 0 | 1) => p.rust.quad_facing(quad, uv, towards),
                            (true, _) => p.black.quad_facing(quad, uv, towards),
                            (false, 2 | 3) => p.globe.quad_facing(quad, uv, towards),
                            (false, _) => p.brass.quad_facing(quad, uv, towards),
                        }
                        // The glass, as a fan over the mouth.
                        if k == 0 && !wreck {
                            let centre = m.transform_point3(nose + out * 0.188);
                            let rim = |i: usize| {
                                let a = i as f32 / SIDES as f32 * 2.0 * PI;
                                (
                                    m.transform_point3(
                                        nose + out * 0.186 + v(a.cos() * 0.15, a.sin() * 0.15, 0.0),
                                    ),
                                    Vec2::new(0.5 + a.cos() * 0.2, 0.5 + a.sin() * 0.2),
                                )
                            };
                            let (a, b) = (rim(i), rim(i + 1));
                            let (tri, uv) = if (a.0 - centre).cross(b.0 - centre).dot(towards) > 0.0
                            {
                                ([centre, a.0, b.0], [Vec2::splat(0.5), a.1, b.1])
                            } else {
                                ([centre, b.0, a.0], [Vec2::splat(0.5), b.1, a.1])
                            };
                            p.glass.tri(tri, uv);
                        }
                    }
                }
                if !wreck {
                    on!(lamp).ball(nose + out * 0.13, 0.036, 10);
                    on!(porcelain).tube(
                        nose + out * 0.104,
                        nose + out * 0.12,
                        0.022,
                        0.018,
                        8,
                        false,
                    );
                }
                // Stepped brass headlight bezel with 4 mounting lugs + curved rain hood visor.
                on!(brass).torus(nose + out * 0.175, Vec3::Z, 0.168, 0.022, (24, 7));
                for k in 0..4 {
                    let a = k as f32 * PI * 0.5 + PI * 0.25;
                    let lug = nose + out * 0.03 + v(a.cos() * 0.19, a.sin() * 0.19, 0.0);
                    on!(brass).tube(lug, lug + out * 0.04, 0.018, 0.015, 8, true);
                }
                for seg in 0..6 {
                    let a = 0.35 + seg as f32 * ((PI - 0.7) / 5.0);
                    let vp = nose + out * 0.215 + v(a.cos() * 0.174, a.sin() * 0.174, 0.0);
                    on!(brass).bxr(
                        vp,
                        v(0.075, 0.014, 0.11),
                        Quat::from_rotation_z(a - PI * 0.5),
                    );
                }
                // Recessed destination roller blind box with dark iron surround & brass trim.
                on!(upper).bx(v(0.0, 2.98, zf - end * 0.12), v(1.15, 0.3, 0.3));
                for dy in [-0.125_f32, 0.125] {
                    on!(iron).bx(v(0.0, 2.98 + dy, zf + end * 0.038), v(1.06, 0.026, 0.045));
                }
                for dx in [-0.515_f32, 0.515] {
                    on!(iron).bx(v(dx, 2.98, zf + end * 0.038), v(0.03, 0.276, 0.045));
                }
                let face = v(0.0, 2.98, zf + end * 0.028);
                if wreck {
                    on!(black).card(face, v(end * 0.5, 0.0, 0.0), v(0.0, 0.11, 0.0), [0.0; 4]);
                } else {
                    on!(blind).card(
                        face,
                        v(end * 0.5, 0.0, 0.0),
                        v(0.0, 0.11, 0.0),
                        [0.0, 0.0, 1.0, 1.0],
                    );
                }
            }
        }
        // Windscreen and corner pillars.
        for x in [-HALF_WID, -0.62, 0.62, HALF_WID] {
            let z = if x.abs() > 1.0 { zc } else { zf };
            on!(upper).bx(v(x, (WAIST + CANT) * 0.5, z), v(0.08, CANT - WAIST, 0.08));
        }
        for side in [-1.0_f32, 1.0] {
            let x = side * HALF_WID;
            // Bulkhead pillar, and the cant rail over the doorway.
            on!(upper).bx(
                v(x, (FLOOR + CANT) * 0.5, end * BULKHEAD),
                v(0.07, CANT - FLOOR, 0.14),
            );
            on!(lower).bx(
                v(x, (FLOOR + WAIST) * 0.5, end * 4.83),
                v(0.05, WAIST - FLOOR, 0.1),
            );
            // Grab handles either side of the doorway.
            for z in [end * (BULKHEAD + 0.1), end * 4.8] {
                on!(brass).rod(
                    v(x + side * 0.05, 1.15, z),
                    v(x + side * 0.05, 2.05, z),
                    0.016,
                    8,
                );
            }
            // Step board on two hangers.
            let zs = end * (DOORWAY.0 + DOORWAY.1) * 0.5;
            let sag = if wreck && side * end > 0.0 {
                -0.12
            } else {
                0.0
            };
            on!(wood).bxr(
                v(side * 1.28, STEP - 0.02 + sag * 0.5, zs),
                v(0.36, 0.04, 1.0),
                Quat::from_rotation_z(-side * sag * 2.0),
            );
            for dz in [-0.42_f32, 0.42] {
                on!(iron).bx(v(side * 1.12, 0.52, zs + dz), v(0.04, 0.3, 0.04));
                on!(iron).bx(v(side * 1.28, STEP - 0.05, zs + dz), v(0.34, 0.03, 0.04));
            }
        }
        // Bulkhead: two panels with a window each, and a lintel over the door.
        for side in [-1.0_f32, 1.0] {
            let w = HALF_WID - BULKHEAD_DOOR;
            let x = side * (BULKHEAD_DOOR + w * 0.5);
            on!(wood).bx(
                v(x, (FLOOR + WAIST) * 0.5, end * BULKHEAD),
                v(w, WAIST - FLOOR, 0.045),
            );
            on!(upper).bx(
                v(
                    side * (BULKHEAD_DOOR + 0.03),
                    (FLOOR + CANT) * 0.5,
                    end * BULKHEAD,
                ),
                v(0.06, CANT - FLOOR, 0.07),
            );
            on!(upper).bx(v(x, WAIST, end * BULKHEAD), v(w, 0.06, 0.06));
        }
        on!(upper).bx(
            v(0.0, (CANT + EAVE) * 0.5 + 0.02, end * BULKHEAD),
            v(HALF_WID * 2.0, EAVE - CANT + 0.1, 0.05),
        );
        // Bumper and coupler pocket.
        let by = 0.62;
        let pts = [
            v(-1.08, by, end * 5.02),
            v(-0.6, by, end * 5.42),
            v(0.6, by, end * 5.42),
            v(1.08, by, end * 5.02),
        ];
        for pair in pts.windows(2) {
            on!(iron).beam(pair[0], pair[1], 0.07, 0.16);
        }
        on!(iron).bx(v(0.0, 0.5, end * 5.3), v(0.22, 0.16, 0.3));
    }

    // Roof: outer skin with bull-nosed ends, and the ceiling under it.
    let stations: [(f32, f32, f32); 7] = [
        (-HALF_LEN - 0.16, 0.5, 0.1),
        (-HALF_LEN + 0.12, 0.9, 0.02),
        (-HALF_LEN + 0.6, 1.0, 0.0),
        (0.0, 1.0, 0.0),
        (HALF_LEN - 0.6, 1.0, 0.0),
        (HALF_LEN - 0.12, 0.9, 0.02),
        (HALF_LEN + 0.16, 0.5, 0.1),
    ];
    let to_world = |s: Vec<Vec3>| {
        s.into_iter()
            .map(|q| m.transform_point3(q))
            .collect::<Vec<_>>()
    };
    let outer: Vec<Vec<Vec3>> = stations
        .iter()
        .map(|(z, sq, drop)| to_world(roof_section(*z, *sq, *drop)))
        .collect();
    p.roof.loft(&outer, true);
    let inner: Vec<Vec<Vec3>> = stations
        .iter()
        .map(|(z, sq, drop)| {
            to_world(
                roof_section(*z, sq * 0.97, *drop + 0.05)
                    .into_iter()
                    .collect(),
            )
        })
        .collect();
    p.upper.loft(&inner, false);
    // Close the nose of the roof.
    for (z, end) in [(-HALF_LEN - 0.16, -1.0_f32), (HALF_LEN + 0.16, 1.0)] {
        let ring = roof_section(z, 0.5, 0.1);
        let centre = v(0.0, EAVE - 0.1, z);
        for pair in ring.windows(2) {
            let tri = [centre, pair[0], pair[1]].map(|q| m.transform_point3(q));
            let towards = m.transform_vector3(Vec3::Z * end);
            let n = (tri[1] - tri[0]).cross(tri[2] - tri[0]);
            let uv = [Vec2::ZERO, Vec2::new(0.1, 0.0), Vec2::new(0.1, 0.1)];
            if n.dot(towards) >= 0.0 {
                p.roof.tri(tri, uv);
            } else {
                p.roof.tri([tri[0], tri[2], tri[1]], uv);
            }
        }
    }
}

/// Where a point of painted bodywork lies on the livery: `(end, u, v)`, with `u` along the
/// side from the front of the car (or across an end) and `v` down from the roof, both `0..1`.
fn livery_uv(p: Vec3, n: Vec3) -> (bool, f32, f32) {
    let v = ((3.3 - p.y) / 2.8).clamp(0.004, 0.996);
    if n.z.abs() > 0.35 {
        let u = (p.x * n.z.signum() + 1.4) / 2.8;
        (true, u.clamp(0.004, 0.996), v)
    } else {
        let side = if n.x.abs() > 0.1 {
            n.x.signum()
        } else {
            p.x.signum()
        };
        (false, ((5.6 - p.z * side) / 11.2).clamp(0.002, 0.998), v)
    }
}

/// How many metres of bodywork the whole of the wreck's livery atlas covers, along and up.
pub(super) const SHEET: [f32; 2] = [11.2, 5.6];

/// Projects the wreck's livery atlas onto its painted bodywork, so rust, dirt and lettering
/// sit where the atlas was painted for them: the side along the top half of the sheet, the end
/// in the bottom left corner.
fn paint(part: &mut Part, at: Mat4) {
    let inv = at.inverse();
    part.remap(|p, n| {
        let (end, u, v) = livery_uv(inv.transform_point3(p), inv.transform_vector3(n));
        if end {
            Vec2::new(u * 0.25, 0.5 + v * 0.5)
        } else {
            Vec2::new(u, v * 0.5)
        }
    });
}

/// The same for the car that runs, which is painted at twice the detail: returns the sides
/// (their front and rear halves on the top and bottom rows of one sheet) and the ends (a
/// sheet of their own).
fn paint_fine(part: Part, at: Mat4) -> (Part, Part) {
    let inv = at.inverse();
    part.sort(|centre, n, p| {
        let n = inv.transform_vector3(n);
        let (end, cu, _) = livery_uv(inv.transform_point3(centre), n);
        let (_, u, v) = livery_uv(inv.transform_point3(p), n);
        if end {
            (false, Vec2::new(u, v))
        } else if cu < 0.5 {
            (true, Vec2::new((u * 2.0).min(0.999), v * 0.5))
        } else {
            (true, Vec2::new((u * 2.0 - 1.0).max(0.001), 0.5 + v * 0.5))
        }
    })
}

/// The working car, as far as anything happens to it.
#[derive(Clone, Default)]
pub(super) struct Running {
    /// All of its meshes: on the last lap it leaves the ground.
    pub(super) parts: Vec<NodeId>,
    /// Those of its lamps, which the depot's puzzle lights when the power comes back.
    pub(super) lamps: Vec<NodeId>,
    /// What its roof is in: its painted sides with the ceiling, its wood with the planks up there, and the canvas.
    pub(super) lid: [Vec<NodeId>; 3],
}

/// Adds both cars to the stage, each with meshes of its own.
pub(super) fn build(stage: &mut Stage, mats: &Mats, cars: &[Car]) -> Running {
    let mut running = Running::default();
    for car in cars {
        let first = stage.probe_lit.len();
        let mut rng = Rng::new(car.seed);
        let mut p = CarParts::new();
        body(&mut p, car, &mut rng);
        let mut livery = std::mem::replace(&mut p.upper, Part::new());
        livery.extend(std::mem::replace(&mut p.lower, Part::new()));
        super::saloon::fit(&mut p, car, &mut rng);
        super::gear::running_gear(&mut p, car, &mut rng);
        super::gear::roof_gear(&mut p, car, &mut rng);
        if car.wreck {
            paint(&mut livery, car.at);
            stage.emit(livery, mats.livery_wreck, Emit::PROP);
        } else {
            let (sides, ends) = paint_fine(livery, car.at);
            running.lid[0] = stage.emit(sides, mats.livery_run, Emit::PROP);
            stage.emit(ends, mats.livery_run_end, Emit::PROP);
        }
        // Slats run the length of the car: turn the grain to follow them.
        let inv = car.at.inverse();
        p.slat.remap(|q, _| {
            let q = inv.transform_point3(q);
            Vec2::new((q.x + q.y) / 0.7, q.z / 0.7)
        });
        let wood = stage.emit(
            p.wood,
            if car.wreck { mats.wood } else { mats.varnish },
            Emit::PROP,
        );
        stage.emit(
            p.rust,
            if car.wreck { mats.rust } else { mats.gear },
            Emit::GHOST.no_mirror(),
        );
        stage.emit(
            p.brass,
            if car.wreck {
                mats.brass_dull
            } else {
                mats.brass
            },
            Emit::GHOST.no_mirror(),
        );
        let glowing = stage.emit(p.lamp, mats.bulb, Emit::GHOST);
        if !car.wreck {
            running.lamps = glowing;
        }
        stage.emit(
            p.slat,
            if car.wreck { mats.wood } else { mats.slat },
            Emit::GHOST.no_mirror(),
        );
        stage.emit(
            p.globe,
            if car.wreck {
                mats.porcelain
            } else {
                mats.globe
            },
            Emit::GHOST,
        );
        let roof = stage.emit(p.roof, mats.canvas, Emit::PROP);
        if !car.wreck {
            [running.lid[1], running.lid[2]] = [wood, roof];
        }
        stage.emit(p.iron, mats.iron, Emit::PROP);
        stage.emit(p.glass, mats.tram_glass, Emit::GHOST);
        stage.emit(p.grimy, mats.tram_glass_dead, Emit::GHOST);
        stage.emit(p.blind, mats.blind, Emit::GHOST);
        stage.emit(p.black, mats.black, Emit::GHOST.no_mirror());
        stage.emit(p.porcelain, mats.porcelain, Emit::GHOST.no_mirror());
        stage.emit(p.wire, mats.wire, Emit::GHOST.no_mirror());
        stage.emit(p.deck, mats.deck, Emit::GHOST.no_mirror());
        stage.emit(p.leather, mats.leather, Emit::GHOST.no_mirror());
        stage.emit(p.cards, mats.notices, Emit::GHOST.no_mirror());
        if !car.wreck {
            // All of a car is lit by the probes: what has come since is what it is made of.
            running.parts = stage.probe_lit.split_off(first);
            stage.probe_lit.extend(&running.parts);
        }
    }
    running
}
