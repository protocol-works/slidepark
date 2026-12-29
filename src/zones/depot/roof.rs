//! Everything overhead: the boarded roof with its skylights, the riveted trusses and purlins,
//! the tram wires and the dead pendant lamps.

use relic::prelude::*;

use super::floor::cells;
use super::kit::{Emit, Part, Rng, Stage};
use super::{EAVES, HALF_L, HALF_W, Mats, RIDGE, TRACKS};

/// Where a skylight sits along the slope (`0` eaves, `1` ridge).
pub(super) const SKY_T: (f32, f32) = (0.36, 0.72);
/// Half the length of a skylight along the shed.
pub(super) const SKY_HALF: f32 = 1.45;
/// Height of the trolley wire.
pub(super) const WIRE_Y: f32 = 5.45;

/// How a skylight has aged.
#[derive(Clone, Copy, PartialEq)]
enum Sky {
    /// Mostly broken out: the sun comes straight through.
    Broken,
    /// Glazed but filthy: some panes gone.
    Dirty,
    /// Sheeted over long ago; one sheet has slipped.
    Sheeted,
}

/// The skylights: `(side, z of the centre, state)`.
const SKYLIGHTS: [(f32, f32, Sky); 12] = [
    (1.0, -17.5, Sky::Dirty),
    (1.0, -12.5, Sky::Broken),
    (1.0, -7.5, Sky::Sheeted),
    (1.0, -2.5, Sky::Broken),
    (1.0, 2.5, Sky::Dirty),
    (1.0, 7.5, Sky::Broken),
    (1.0, 12.5, Sky::Sheeted),
    (-1.0, -12.5, Sky::Dirty),
    (-1.0, -7.5, Sky::Broken),
    (-1.0, 2.5, Sky::Broken),
    (-1.0, 7.5, Sky::Sheeted),
    (-1.0, 12.5, Sky::Dirty),
];

/// A point on the underside of the roof: `t` runs from the eaves (`0`) to the ridge (`1`) on
/// `side`, and `lift` moves it outward along the roof normal.
pub(super) fn slope(side: f32, t: f32, z: f32, lift: f32) -> Vec3 {
    let rise = RIDGE - EAVES;
    let len = (rise * rise + HALF_W * HALF_W).sqrt();
    let normal = Vec3::new(side * rise / len, HALF_W / len, 0.0);
    Vec3::new(side * HALF_W * (1.0 - t), EAVES + rise * t, z) + normal * lift
}

fn slope_len() -> f32 {
    ((RIDGE - EAVES).powi(2) + HALF_W * HALF_W).sqrt()
}

/// The meshes of the roof.
#[derive(Default)]
pub(super) struct Roof {
    /// The glass in the skylights, the timbers round it, and the boards with the sheets on them.
    pub(super) panes: Vec<NodeId>,
    pub(super) frames: Vec<NodeId>,
    pub(super) deck: Vec<NodeId>,
    /// The trusses with the purlins and ties between them, without their rivets.
    pub(super) steel: Vec<NodeId>,
    /// Those rivets, and the wires and lamps that hang from the trusses.
    pub(super) hung: Vec<NodeId>,
}

/// The skylights: on which side each is, where along the shed, and whether it is sheeted over.
pub(super) fn skylights() -> impl Iterator<Item = (f32, f32, bool)> {
    (SKYLIGHTS.iter()).map(|(side, z, state)| (*side, *z, *state == Sky::Sheeted))
}

/// Builds the roof deck and the skylights.
pub(super) fn deck(stage: &mut Stage, mats: &Mats) -> Roof {
    let mut boards = Part::new();
    let mut sheet = Part::new();
    let mut frame = Part::new();
    let mut glass = Part::new();
    let mut grime = Part::new();
    let len = slope_len();
    let mut rng = Rng::new(77);

    for side in [-1.0_f32, 1.0] {
        let normal = slope(side, 0.5, 0.0, 1.0) - slope(side, 0.5, 0.0, 0.0);
        let holes: Vec<[f32; 4]> = SKYLIGHTS
            .iter()
            .filter(|s| s.0 == side)
            .map(|s| [SKY_T.0, s.1 - SKY_HALF, SKY_T.1, s.1 + SKY_HALF])
            .collect();
        for cell in cells([-0.14, -HALF_L - 0.9, 1.0, HALF_L + 0.9], &holes) {
            let quad = |lift: f32| {
                [
                    slope(side, cell[0], cell[1], lift),
                    slope(side, cell[2], cell[1], lift),
                    slope(side, cell[2], cell[3], lift),
                    slope(side, cell[0], cell[3], lift),
                ]
            };
            let uv = [
                Vec2::new(cell[1], cell[0] * len),
                Vec2::new(cell[1], cell[2] * len),
                Vec2::new(cell[3], cell[2] * len),
                Vec2::new(cell[3], cell[0] * len),
            ];
            boards.quad_facing(quad(0.0), uv, -normal);
            sheet.quad_facing(quad(0.14), uv, normal);
        }
        // The ridge is capped so no sun leaks between the two slopes.
        sheet.bx(
            Vec3::new(0.0, RIDGE + 0.12, 0.0),
            Vec3::new(0.5, 0.12, HALF_L * 2.0 + 1.8),
        );

        for (_, z, state) in SKYLIGHTS.iter().filter(|s| s.0 == side) {
            let (z0, z1) = (z - SKY_HALF, z + SKY_HALF);
            // Curb: four timbers lining the hole through the deck.
            for (a, b) in [
                ((SKY_T.0, z0), (SKY_T.1, z0)),
                ((SKY_T.0, z1), (SKY_T.1, z1)),
                ((SKY_T.0, z0), (SKY_T.0, z1)),
                ((SKY_T.1, z0), (SKY_T.1, z1)),
            ] {
                frame.beam(
                    slope(side, a.0, a.1, 0.05),
                    slope(side, b.0, b.1, 0.05),
                    0.09,
                    0.3,
                );
            }
            // Glazing bars up the slope, and one across.
            const BARS: u32 = 6;
            for k in 1..BARS {
                let zb = z0 + (z1 - z0) * k as f32 / BARS as f32;
                frame.beam(
                    slope(side, SKY_T.0, zb, 0.12),
                    slope(side, SKY_T.1, zb, 0.12),
                    0.035,
                    0.06,
                );
            }
            let t_mid = (SKY_T.0 + SKY_T.1) * 0.5;
            frame.beam(
                slope(side, t_mid, z0, 0.12),
                slope(side, t_mid, z1, 0.12),
                0.035,
                0.05,
            );
            // Panes, or what is left of them.
            for k in 0..BARS {
                for row in 0..2 {
                    let za = z0 + (z1 - z0) * k as f32 / BARS as f32 + 0.02;
                    let zb = z0 + (z1 - z0) * (k + 1) as f32 / BARS as f32 - 0.02;
                    let (ta, tb) = if row == 0 {
                        (SKY_T.0, t_mid)
                    } else {
                        (t_mid, SKY_T.1)
                    };
                    let roll = rng.f();
                    let present = match state {
                        Sky::Broken => roll < 0.3,
                        Sky::Dirty => roll < 0.8,
                        Sky::Sheeted => false,
                    };
                    if !present {
                        continue;
                    }
                    let shift = Vec2::new(rng.f(), rng.f());
                    let uv = [
                        shift,
                        shift + Vec2::new(0.0, 0.45),
                        shift + Vec2::new(0.2, 0.45),
                        shift + Vec2::new(0.2, 0.0),
                    ];
                    let quad = [
                        slope(side, ta, za, 0.13),
                        slope(side, tb, za, 0.13),
                        slope(side, tb, zb, 0.13),
                        slope(side, ta, zb, 0.13),
                    ];
                    // Double-sided material: one quad serves both views.
                    if rng.chance(0.35) {
                        grime.quad_facing(quad, uv, -normal);
                    } else {
                        glass.quad_facing(quad, uv, -normal);
                    }
                }
            }
            if *state == Sky::Sheeted {
                // Corrugated sheets nailed over the hole; the last one has slipped and lets a
                // blade of light through.
                for k in 0..3 {
                    let za = z0 + (z1 - z0) * k as f32 / 3.0 - 0.06;
                    let zb = z0 + (z1 - z0) * (k + 1) as f32 / 3.0 + 0.06;
                    let slip = if k == 2 { 0.13 } else { 0.0 };
                    let lift = 0.16 + 0.012 * k as f32;
                    let quad = [
                        slope(side, SKY_T.0 - 0.04 - slip, za, lift),
                        slope(side, SKY_T.1 + 0.04 - slip, za, lift),
                        slope(side, SKY_T.1 + 0.04 - slip, zb, lift + slip * 0.4),
                        slope(side, SKY_T.0 - 0.04 - slip, zb, lift + slip * 0.4),
                    ];
                    let uv = [
                        Vec2::new(za, 0.0),
                        Vec2::new(za, 2.9),
                        Vec2::new(zb, 2.9),
                        Vec2::new(zb, 0.0),
                    ];
                    sheet.quad_facing(quad, uv, normal);
                    sheet.quad_facing(quad, uv, -normal);
                }
            }
        }
    }
    let mut deck = stage.emit(boards, mats.boards, Emit::PROP);
    deck.extend(stage.emit(sheet, mats.corrugated, Emit::PROP));
    let frames = stage.emit(frame, mats.wood, Emit::GHOST);
    let mut panes = stage.emit(glass, mats.glass, Emit::GHOST);
    panes.extend(stage.emit(grime, mats.glassb, Emit::GHOST));
    Roof {
        panes,
        frames,
        deck,
        steel: Vec::new(),
        hung: Vec::new(),
    }
}

/// Where along the slope the purlins lie, and the ties between the trusses across the shed.
pub(super) const PURLINS: [f32; 6] = [0.03, 0.2, SKY_T.0 - 0.012, SKY_T.1 + 0.012, 0.88, 0.985];
pub(super) const TIES: [f32; 3] = [-4.6, 0.0, 4.6];

/// Builds the trusses, purlins, bracing and their rivets. Returns the meshes of all but those, and theirs.
pub(super) fn trusses(stage: &mut Stage, mats: &Mats) -> [Vec<NodeId>; 2] {
    let mut steel = Part::new();
    let mut rivets: Vec<Mat4> = Vec::new();
    let rise = RIDGE - EAVES;
    // Truss nodes in the plane of one truss: `(x, y)`.
    let top = |x: f32| EAVES + rise * (1.0 - x.abs() / HALF_W) - 0.2;
    let bottom = EAVES - 0.25;
    let panel = [0.0_f32, 2.3, 4.6, 6.75];
    for k in 1..8 {
        let z = -HALF_L + k as f32 * 5.0;
        let p = |x: f32, y: f32, dz: f32| Vec3::new(x, y, z + dz);
        // Each member is a pair of angles either side of the gusset plates.
        let mut member = |steel: &mut Part, a: (f32, f32), b: (f32, f32), size: f32| {
            for dz in [-0.055, 0.055] {
                steel.beam(p(a.0, a.1, dz), p(b.0, b.1, dz), 0.05, size);
            }
            // Rivets along the member, both faces.
            let d = Vec2::new(b.0 - a.0, b.1 - a.1);
            let count = (d.length() / 0.32) as u32;
            for i in 1..count {
                let q = Vec2::new(a.0, a.1) + d * (i as f32 / count as f32);
                for dz in [-0.083, 0.083] {
                    rivets.push(Mat4::from_translation(p(q.x, q.y, dz)));
                }
            }
        };
        member(&mut steel, (-6.75, bottom), (6.75, bottom), 0.14);
        for side in [-1.0_f32, 1.0] {
            member(&mut steel, (side * 6.9, top(6.9)), (0.0, top(0.0)), 0.14);
            for i in 0..3 {
                let (x0, x1) = (side * panel[i], side * panel[i + 1]);
                // Vertical, then a diagonal falling towards the wall.
                if i > 0 {
                    member(&mut steel, (x0, bottom), (x0, top(x0)), 0.09);
                }
                member(&mut steel, (x0, top(x0)), (x1, bottom), 0.09);
            }
        }
        member(&mut steel, (0.0, bottom), (0.0, top(0.0)), 0.1);
        // Diagonal knee-braces tying the truss to each brick pier.
        for side in [-1.0_f32, 1.0] {
            member(
                &mut steel,
                (side * 6.72, bottom - 1.15),
                (side * 5.65, bottom),
                0.085,
            );
        }
        // Gusset plates at the nodes.
        let mut gusset = |steel: &mut Part, x: f32, y: f32, w: f32, h: f32| {
            steel.bx(p(x, y, 0.0), Vec3::new(w, h, 0.05));
            for (dx, dy) in [
                (-0.38, -0.36),
                (0.38, -0.36),
                (-0.38, 0.36),
                (0.38, 0.36),
                (0.0, 0.0),
            ] {
                for dz in [-0.083, 0.083] {
                    rivets.push(Mat4::from_translation(p(x + dx * w, y + dy * h, dz)));
                }
            }
        };
        for x in [-6.7, -4.6, -2.3, 0.0, 2.3, 4.6, 6.7] {
            gusset(&mut steel, x, bottom, 0.5, 0.34);
            gusset(&mut steel, x, top(x) - 0.02, 0.46, 0.38);
        }
        // Shoe on the pier pad, and knee-brace bearing plate on the pier.
        for side in [-1.0_f32, 1.0] {
            steel.bx(
                p(side * 6.72, bottom - 0.1, 0.0),
                Vec3::new(0.5, 0.06, 0.44),
            );
            steel.bx(
                p(side * 6.72, bottom - 1.18, 0.0),
                Vec3::new(0.18, 0.24, 0.22),
            );
        }
    }
    // Purlins along the shed on the top chords, and a wind brace in the end bays.
    for side in [-1.0_f32, 1.0] {
        for t in PURLINS {
            let a = slope(side, t, -HALF_L, -0.1);
            let b = slope(side, t, HALF_L, -0.1);
            steel.beam(a, b, 0.07, 0.2);
        }
        for (z0, z1) in [
            (-HALF_L + 5.0, -HALF_L + 10.0),
            (HALF_L - 10.0, HALF_L - 5.0),
        ] {
            steel.rod(
                slope(side, 0.04, z0, -0.24),
                slope(side, 0.96, z1, -0.24),
                0.014,
                6,
            );
            steel.rod(
                slope(side, 0.96, z0, -0.24),
                slope(side, 0.04, z1, -0.24),
                0.014,
                6,
            );
        }
    }
    // Longitudinal ties between the bottom chords.
    for x in TIES {
        steel.beam(
            Vec3::new(x, bottom + 0.1, -HALF_L + 0.1),
            Vec3::new(x, bottom + 0.1, HALF_L - 0.1),
            0.06,
            0.06,
        );
    }
    let steel = stage.emit(steel, mats.rust, Emit::PROP);

    // Rivet heads: too many to give each its own draw, too small to need to be round.
    let mut heads = Part::new();
    for m in rivets {
        let (_, rot, at) = m.to_scale_rotation_translation();
        heads.bxr(at, Vec3::splat(0.028), rot * Quat::from_rotation_y(0.785));
    }
    let heads = stage.emit(heads, mats.rust_plain, Emit::GHOST);
    [steel, heads]
}

/// A sagging wire between two points, as a few straight pieces.
fn sag(part: &mut Part, a: Vec3, b: Vec3, drop: f32, radius: f32) {
    const PIECES: u32 = 8;
    let at = |i: u32| {
        let t = i as f32 / PIECES as f32;
        a.lerp(b, t) - Vec3::Y * (drop * 4.0 * t * (1.0 - t))
    };
    let points: Vec<Vec3> = (0..=PIECES).map(at).collect();
    part.pipe(&points, radius, 5);
}

/// Builds the overhead line, the span wires that carry it and the pendant lamps, and returns where
/// the bulbs of those are, and the meshes of all of it.
pub(super) fn overhead(stage: &mut Stage, mats: &Mats) -> (Vec<Vec3>, Vec<NodeId>) {
    let mut bulbs = Vec::new();
    let mut wire = Part::new();
    let mut iron = Part::new();
    let mut enamel = Part::new();
    let mut porcelain = Part::new();
    let mut rng = Rng::new(5);
    let ends = [16.0_f32, 10.6];
    for (x, end) in TRACKS.iter().zip(ends) {
        // Trolley wire in spans between the hangers, sagging a little; it runs out through
        // the doors.
        let mut z = -44.0;
        while z < end - 0.1 {
            let next = (z + 5.0).min(end);
            let (a, b) = (Vec3::new(*x, WIRE_Y, z), Vec3::new(*x, WIRE_Y, next));
            sag(&mut wire, a, b, 0.035, 0.011);
            z = next;
        }
    }
    // Span wires at every truss, from eyebolts in the piers, with an insulator and a hanger
    // ear over each track.
    for k in 1..8 {
        let z = -HALF_L + k as f32 * 5.0 + 0.35;
        let y = WIRE_Y + 0.75;
        let anchors = [
            Vec3::new(-HALF_W + 0.3, y + 0.5, z),
            Vec3::new(TRACKS[0], y, z),
            Vec3::new(TRACKS[1], y, z),
            Vec3::new(HALF_W - 0.3, y + 0.5, z),
        ];
        for pair in anchors.windows(2) {
            sag(&mut wire, pair[0], pair[1], 0.06, 0.009);
        }
        for (x, end) in TRACKS.iter().zip(ends) {
            if z > end {
                continue;
            }
            let hang = Vec3::new(*x, y, z);
            // Double-shed porcelain bell insulator with cast-iron cap and trolley-wire ear.
            iron.tube(
                hang + Vec3::Y * 0.01,
                hang - Vec3::Y * 0.08,
                0.034,
                0.055,
                10,
                true,
            );
            porcelain.tube(
                hang - Vec3::Y * 0.07,
                hang - Vec3::Y * 0.30,
                0.046,
                0.062,
                10,
                true,
            );
            for dy in [0.14_f32, 0.23] {
                porcelain.torus(hang - Vec3::Y * dy, Vec3::Y, 0.068, 0.014, (10, 5));
            }
            // Span-wire strain insulators flanking the hanger.
            for dx in [-0.42_f32, 0.42] {
                porcelain.tube(
                    Vec3::new(*x + dx - 0.06, y + 0.02, z),
                    Vec3::new(*x + dx + 0.06, y + 0.02, z),
                    0.032,
                    0.032,
                    8,
                    true,
                );
            }
            iron.rod(
                hang - Vec3::Y * 0.3,
                Vec3::new(*x, WIRE_Y + 0.02, z),
                0.012,
                6,
            );
            iron.bx(Vec3::new(*x, WIRE_Y + 0.035, z), Vec3::new(0.036, 0.055, 0.36));
            // Diagonal steady-wire pull-offs at the doorway and arrival trusses.
            if k == 1 || k == 7 {
                for dz in [-0.45_f32, 0.45] {
                    wire.rod(
                        hang - Vec3::Y * 0.04,
                        Vec3::new(*x, WIRE_Y + 0.03, z + dz),
                        0.007,
                        5,
                    );
                }
            }
        }
        for side in [-1.0_f32, 1.0] {
            let eye = Vec3::new(side * (HALF_W - 0.3), y + 0.5, z);
            iron.torus(eye, Vec3::Z, 0.04, 0.012, (10, 6));
            porcelain.tube(
                eye - Vec3::X * side * 0.5,
                eye - Vec3::X * side * 0.75,
                0.04,
                0.04,
                8,
                true,
            );
        }
    }
    // Pendant lamps on conduit drops from the bottom chords: long dead.
    for k in 1..8 {
        let z = -HALF_L + k as f32 * 5.0;
        for x in [-5.6_f32, 0.0, 5.6] {
            if rng.chance(0.2) {
                continue;
            }
            let top = Vec3::new(x, EAVES - 0.32, z - 0.2);
            let drop = rng.range(1.7, 2.2);
            let tilt = Vec3::new(rng.jitter(0.05), 0.0, rng.jitter(0.05));
            let bottom = top - Vec3::Y * drop + tilt;
            iron.rod(top, bottom, 0.013, 6);
            enamel.tube(
                bottom,
                bottom - Vec3::Y * 0.16 + tilt * 0.2,
                0.05,
                0.24,
                14,
                false,
            );
            enamel.tube(bottom + Vec3::Y * 0.07, bottom, 0.05, 0.05, 10, true);
            let bulb = bottom - Vec3::Y * 0.13;
            porcelain.ball(bulb, 0.045, 8);
            bulbs.push(bulb);
        }
    }
    // A conduit run along each wall with drops to switch boxes.
    for side in [-1.0_f32, 1.0] {
        let x = side * (HALF_W - 0.33);
        iron.rod(
            Vec3::new(x, 5.95, -HALF_L + 0.4),
            Vec3::new(x, 5.95, HALF_L - 0.4),
            0.02,
            6,
        );
    }
    let mut hung = stage.emit(wire, mats.wire, Emit::GHOST);
    hung.extend(stage.emit(iron, mats.iron, Emit::PROP));
    hung.extend(stage.emit(enamel, mats.enamel, Emit::GHOST));
    hung.extend(stage.emit(porcelain, mats.porcelain, Emit::GHOST));
    (bulbs, hung)
}
