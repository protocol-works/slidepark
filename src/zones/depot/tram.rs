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
const WAIST: f32 = 1.72;
const CANT: f32 = 2.62;
const EAVE: f32 = 2.84;
const CROWN: f32 = 3.2;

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
    pub(super) decal: Part,
    pub(super) black: Part,
    pub(super) porcelain: Part,
    pub(super) wire: Part,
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
            decal: Part::new(),
            black: Part::new(),
            porcelain: Part::new(),
            wire: Part::new(),
        }
    }
}

/// One arc of the roof section at `z`: points from the left eave over the crown to the right
/// eave, `squeeze` narrowing it towards the ends of the car.
fn roof_section(z: f32, squeeze: f32, drop: f32) -> Vec<Vec3> {
    const N: u32 = 12;
    (0..=N)
        .map(|i| {
            let a = PI * i as f32 / N as f32;
            Vec3::new(
                -(HALF_WID + 0.05) * a.cos() * squeeze,
                EAVE - drop + (CROWN - EAVE) * a.sin().powf(0.8) * squeeze,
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
    on!(wood).bx(v(0.0, FLOOR - 0.025, 0.0), v(2.14, 0.05, 10.5));
    // Slatted floor mats in the saloon aisle.
    for k in 0..7 {
        on!(wood).bx(
            v(-0.33 + k as f32 * 0.11, FLOOR + 0.012, 0.0),
            v(0.07, 0.024, 7.2),
        );
    }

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
                let s = Vec2::new(rng.f(), rng.f());
                let uv = [
                    s,
                    s + Vec2::new(0.5, 0.0),
                    s + Vec2::new(0.5, 0.4),
                    s + Vec2::new(0.0, 0.4),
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
        on!(upper).bx(
            v(x + side * 0.012, WAIST, 0.0),
            v(0.05, 0.07, BULKHEAD * 2.0 + 0.1),
        );
        on!(lower).bx(v(x + side * 0.014, 1.2, 0.0), v(0.04, 0.05, BULKHEAD * 2.0));
        on!(upper).bx(
            v(x, (CANT + EAVE) * 0.5, 0.0),
            v(0.06, EAVE - CANT, HALF_LEN * 2.0 - 0.9),
        );
        // Gutter.
        on!(iron).bx(
            v(x + side * 0.05, EAVE - 0.02, 0.0),
            v(0.05, 0.04, HALF_LEN * 2.0 - 0.6),
        );
        // Decals: number and crest on the waist panel.
        if !(wreck && side > 0.0) {
            let face = v(x + side * 0.027, 1.48, side * -0.6);
            on!(decal).card(
                face,
                v(0.0, 0.0, -side * 0.26),
                v(0.0, 0.17, 0.0),
                [0.0, 0.0, 0.5, 1.0],
            );
            let face = v(x + side * 0.027, 1.0, side * 0.7);
            on!(decal).card(
                face,
                v(0.0, 0.0, -side * 0.2),
                v(0.0, 0.2, 0.0),
                [0.5, 0.0, 1.0, 1.0],
            );
        }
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
                let uv = [
                    Vec2::ZERO,
                    Vec2::new(0.5, 0.0),
                    Vec2::new(0.5, 0.4),
                    Vec2::new(0.0, 0.4),
                ];
                if wreck {
                    on!(grimy).quad(quad, uv);
                } else {
                    on!(glass).quad(quad, uv);
                }
            }
            if k == 1 {
                // Headlamp, destination box and number.
                let nose = v(0.0, 1.18, zf + end * 0.03);
                on!(iron).tube(nose, nose + Vec3::Z * end * 0.1, 0.15, 0.17, 16, true);
                on!(brass).torus(nose + Vec3::Z * end * 0.1, Vec3::Z, 0.15, 0.018, (16, 6));
                let lens = nose + Vec3::Z * end * 0.105;
                if wreck {
                    on!(black).tube(lens, lens + Vec3::Z * end * 0.004, 0.14, 0.14, 14, true);
                } else {
                    on!(lamp).tube(lens, lens + Vec3::Z * end * 0.006, 0.14, 0.14, 14, true);
                }
                on!(upper).bx(v(0.0, 2.98, zf - end * 0.12), v(1.15, 0.3, 0.3));
                let face = v(0.0, 2.98, zf + end * 0.035);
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
                on!(decal).card(
                    v(0.42, 1.2, zf + end * 0.026),
                    v(end * 0.15, 0.0, 0.0),
                    v(0.0, 0.1, 0.0),
                    [0.0, 0.0, 0.5, 1.0],
                );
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
        // Controller and handbrake.
        let cz = end * 4.75;
        on!(iron).tube(
            v(-0.3, FLOOR, cz),
            v(-0.3, FLOOR + 0.92, cz),
            0.15,
            0.13,
            14,
            true,
        );
        on!(brass).tube(
            v(-0.3, FLOOR + 0.92, cz),
            v(-0.3, FLOOR + 0.95, cz),
            0.14,
            0.14,
            14,
            true,
        );
        on!(brass).rod(
            v(-0.3, FLOOR + 0.97, cz),
            v(-0.12, FLOOR + 0.97, cz - end * 0.1),
            0.014,
            6,
        );
        on!(wood).ball(v(-0.12, FLOOR + 0.99, cz - end * 0.1), 0.03, 8);
        on!(iron).rod(
            v(0.42, FLOOR, cz + end * 0.1),
            v(0.42, FLOOR + 1.02, cz + end * 0.1),
            0.02,
            8,
        );
        on!(brass).torus(
            v(0.42, FLOOR + 1.03, cz + end * 0.1),
            Vec3::Y,
            0.17,
            0.014,
            (18, 6),
        );
        for k in 0..4 {
            let a = k as f32 * PI / 4.0;
            let r = v(a.cos() * 0.17, 0.0, a.sin() * 0.17);
            on!(brass).rod(
                v(0.42, FLOOR + 1.03, cz + end * 0.1) - r,
                v(0.42, FLOOR + 1.03, cz + end * 0.1) + r,
                0.008,
                5,
            );
        }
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

/// Seats, lamps and straps.
fn interior(p: &mut CarParts, car: &Car, rng: &mut Rng) {
    let m = car.at;
    let v = Vec3::new;
    macro_rules! on {
        ($part:ident) => {
            Local {
                part: &mut p.$part,
                m,
            }
        };
    }
    for side in [-1.0_f32, 1.0] {
        // Longitudinal slatted benches.
        for k in 0..5 {
            if car.wreck && rng.chance(0.2) {
                continue;
            }
            on!(wood).bx(
                v(side * (0.68 + k as f32 * 0.085), FLOOR + 0.45, 0.0),
                v(0.065, 0.025, BULKHEAD * 2.0 - 0.3),
            );
        }
        for k in 0..4 {
            if car.wreck && rng.chance(0.25) {
                continue;
            }
            on!(wood).bx(
                v(
                    side * (1.04 - k as f32 * 0.012),
                    FLOOR + 0.56 + k as f32 * 0.1,
                    0.0,
                ),
                v(0.025, 0.075, BULKHEAD * 2.0 - 0.3),
            );
        }
        for k in 0..6 {
            let z = -3.3 + k as f32 * 1.32;
            on!(iron).bx(v(side * 0.86, FLOOR + 0.22, z), v(0.4, 0.44, 0.04));
        }
        // Hand rail with leather straps.
        on!(brass).rod(
            v(side * 0.52, 2.66, -BULKHEAD + 0.1),
            v(side * 0.52, 2.66, BULKHEAD - 0.1),
            0.014,
            6,
        );
        for k in 0..9 {
            let z = -3.2 + k as f32 * 0.8;
            let swing = if car.wreck { rng.jitter(0.06) } else { 0.0 };
            if car.wreck && rng.chance(0.3) {
                continue;
            }
            on!(black).bx(v(side * 0.52 + swing, 2.52, z), v(0.012, 0.28, 0.03));
            on!(black).torus(
                v(side * 0.52 + swing * 1.6, 2.34, z),
                Vec3::X,
                0.045,
                0.008,
                (10, 5),
            );
        }
    }
    // A row of bare bulbs in the clerestory line.
    for k in 0..7 {
        let z = -4.5 + k as f32 * 1.5;
        let at = v(0.0, CROWN - 0.14, z);
        on!(brass).tube(
            at + Vec3::Y * 0.07,
            at + Vec3::Y * 0.02,
            0.03,
            0.04,
            8,
            true,
        );
        if car.wreck {
            if rng.chance(0.5) {
                on!(grimy).ball(at - Vec3::Y * 0.03, 0.04, 8);
            }
        } else {
            on!(lamp).ball(at - Vec3::Y * 0.03, 0.042, 10);
        }
    }
}

/// Adds both cars to the stage. Returns the placement of the working car for the exit.
pub(super) fn build(stage: &mut Stage, mats: &Mats, cars: &[Car]) {
    for car in cars {
        let mut rng = Rng::new(car.seed);
        let mut p = CarParts::new();
        body(&mut p, car, &mut rng);
        interior(&mut p, car, &mut rng);
        super::gear::running_gear(&mut p, car, &mut rng);
        super::gear::roof_gear(&mut p, car, &mut rng);
        let (upper, lower) = if car.wreck {
            (mats.cream, mats.green)
        } else {
            (mats.creamg, mats.greeng)
        };
        stage.emit(p.upper, upper, Emit::PROP);
        stage.emit(p.lower, lower, Emit::PROP);
        stage.emit(p.roof, mats.canvas, Emit::PROP);
        stage.emit(
            p.wood,
            if car.wreck { mats.wood } else { mats.varnish },
            Emit::PROP,
        );
        stage.emit(p.iron, mats.iron, Emit::PROP);
        stage.emit(
            p.rust,
            if car.wreck { mats.rust } else { mats.gear },
            Emit::PROP,
        );
        stage.emit(
            p.brass,
            if car.wreck {
                mats.brass_dull
            } else {
                mats.brass
            },
            Emit::GHOST,
        );
        stage.emit(p.glass, mats.pane, Emit::GHOST);
        stage.emit(p.grimy, mats.pane_dirty, Emit::GHOST);
        stage.emit(p.lamp, mats.bulb, Emit::GHOST);
        stage.emit(p.blind, mats.blind, Emit::GHOST);
        stage.emit(p.decal, mats.decal, Emit::GHOST);
        stage.emit(p.black, mats.black, Emit::GHOST);
        stage.emit(p.porcelain, mats.porcelain, Emit::GHOST);
        stage.emit(p.wire, mats.wire, Emit::GHOST);
    }
}

/// Colliders of a car the player can board: floor, steps, walls with doorways, benches.
pub(super) fn boardable_colliders(stage: &mut Stage, at: Vec3) {
    let mut solid = |a: Vec3, b: Vec3| {
        stage
            .colliders
            .push(crate::zone::Collider::aabb(at + a, at + b))
    };
    let v = Vec3::new;
    // Everything under the floor, and the roof.
    solid(v(-HALF_WID, 0.0, -HALF_LEN), v(HALF_WID, FLOOR, HALF_LEN));
    solid(
        v(-HALF_WID, EAVE, -HALF_LEN),
        v(HALF_WID, CROWN + 0.3, HALF_LEN),
    );
    for side in [-1.0_f32, 1.0] {
        let (x0, x1) = (side * (HALF_WID - 0.06), side * HALF_WID);
        solid(
            v(x0.min(x1), FLOOR, -BULKHEAD),
            v(x0.max(x1), EAVE, BULKHEAD),
        );
        // Benches.
        let (b0, b1) = (side * 0.62, side * HALF_WID);
        solid(
            v(b0.min(b1), FLOOR, -BULKHEAD + 0.12),
            v(b0.max(b1), FLOOR + 0.5, BULKHEAD - 0.12),
        );
        for end in [-1.0_f32, 1.0] {
            // Corner of the platform beyond the doorway, and the step board.
            let (z0, z1) = (end * DOORWAY.1, end * HALF_LEN);
            solid(
                v(x0.min(x1), FLOOR, z0.min(z1)),
                v(x0.max(x1), EAVE, z0.max(z1)),
            );
            let (z0, z1) = (end * BULKHEAD, end * DOORWAY.0);
            solid(
                v(x0.min(x1), FLOOR, z0.min(z1)),
                v(x0.max(x1), EAVE, z0.max(z1)),
            );
            let (s0, s1) = (side * HALF_WID, side * (HALF_WID + 0.36));
            let (z0, z1) = (end * (DOORWAY.0 - 0.03), end * (DOORWAY.1 + 0.03));
            solid(
                v(s0.min(s1), 0.0, z0.min(z1)),
                v(s0.max(s1), STEP, z0.max(z1)),
            );
            // Bulkhead either side of its door.
            let (p0, p1) = (side * BULKHEAD_DOOR, side * HALF_WID);
            let (z0, z1) = (end * (BULKHEAD - 0.04), end * (BULKHEAD + 0.04));
            solid(
                v(p0.min(p1), FLOOR, z0.min(z1)),
                v(p0.max(p1), EAVE, z0.max(z1)),
            );
        }
    }
    for end in [-1.0_f32, 1.0] {
        let (z0, z1) = (end * (HALF_LEN - 0.08), end * (HALF_LEN + 0.15));
        solid(
            v(-HALF_WID, FLOOR, z0.min(z1)),
            v(HALF_WID, EAVE, z0.max(z1)),
        );
        // Lintel over the bulkhead door and over the doorways.
        let (z0, z1) = (end * (BULKHEAD - 0.04), end * (BULKHEAD + 0.04));
        solid(
            v(-HALF_WID, CANT, z0.min(z1)),
            v(HALF_WID, EAVE, z0.max(z1)),
        );
    }
}
