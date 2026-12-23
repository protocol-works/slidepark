//! The masonry shell of the shed: the four brick walls with their arched openings.

use std::f32::consts::PI;

use relic::prelude::*;

use super::kit::{Emit, Part, Stage};
use super::{DOOR_HALF, DOOR_SPRING, EAVES, HALF_L, HALF_W, Mats, RIDGE, TRACKS, WALL_T};

/// Height of the whitewashed band at the foot of the walls.
const DADO: f32 = 1.55;
/// One opening in a wall, in the wall's own `(u, v)` plane.
#[derive(Clone, Copy)]
enum Opening {
    /// A round-headed opening.
    Arch {
        u: f32,
        half: f32,
        sill: f32,
        spring: f32,
    },
    /// A round window.
    Round { u: f32, v: f32, radius: f32 },
}

impl Opening {
    fn range(&self) -> (f32, f32) {
        match *self {
            Self::Arch { u, half, .. } => (u - half, u + half),
            Self::Round { u, radius, .. } => (u - radius, u + radius),
        }
    }

    /// The open interval at `u`, if any.
    fn span(&self, at: f32) -> (f32, f32) {
        match *self {
            Self::Arch {
                u,
                half,
                sill,
                spring,
            } => (
                sill,
                spring + (half * half - (at - u).powi(2)).max(0.0).sqrt(),
            ),
            Self::Round { u, v, radius } => {
                let s = (radius * radius - (at - u).powi(2)).max(0.0).sqrt();
                (v - s, v + s)
            }
        }
    }

    /// Columns the opening needs so its curve is followed.
    fn breaks(&self, out: &mut Vec<f32>) {
        let (a, b) = self.range();
        const STEPS: u32 = 16;
        for i in 0..=STEPS {
            // Cosine spacing puts more columns where the curve is steep.
            let t = 0.5 - 0.5 * (i as f32 / STEPS as f32 * PI).cos();
            out.push(a + (b - a) * t);
        }
    }
}

/// A wall plane: `p(u, v, d) = origin + along * u + Y * v - inward * d`.
#[derive(Clone, Copy)]
struct Frame {
    origin: Vec3,
    along: Vec3,
    inward: Vec3,
}

impl Frame {
    fn p(&self, u: f32, v: f32, depth: f32) -> Vec3 {
        self.origin + self.along * u + Vec3::Y * v - self.inward * depth
    }
}

/// One face of a wall: everything between the floor and `top(u)` that is not an opening.
/// Below [`DADO`] the quads go to `low` if it is given.
#[allow(clippy::too_many_arguments)]
fn wall_face(
    high: &mut Part,
    mut low: Option<&mut Part>,
    frame: &Frame,
    depth: f32,
    facing: Vec3,
    range: (f32, f32),
    top: &dyn Fn(f32) -> f32,
    extra_breaks: &[f32],
    openings: &[Opening],
) {
    let mut breaks = vec![range.0, range.1];
    breaks.extend_from_slice(extra_breaks);
    for opening in openings {
        opening.breaks(&mut breaks);
    }
    breaks.retain(|u| *u >= range.0 - 1e-4 && *u <= range.1 + 1e-4);
    breaks.sort_by(f32::total_cmp);
    breaks.dedup_by(|a, b| (*a - *b).abs() < 1e-4);
    let uv = |u: f32, v: f32| Vec2::new(u + 40.0, -v + 40.0);
    for pair in breaks.windows(2) {
        let (ua, ub) = (pair[0], pair[1]);
        let mid = (ua + ub) * 0.5;
        // Solid intervals at both edges of the column, bottom to top.
        let mut cuts: Vec<[(f32, f32); 2]> = openings
            .iter()
            .filter(|o| {
                let (a, b) = o.range();
                mid > a && mid < b
            })
            .map(|o| [o.span(ua), o.span(ub)])
            .collect();
        cuts.sort_by(|a, b| a[0].0.total_cmp(&b[0].0));
        let mut lo = [0.0_f32, 0.0];
        let mut pieces: Vec<[f32; 4]> = Vec::new();
        for cut in &cuts {
            pieces.push([lo[0], lo[1], cut[0].0, cut[1].0]);
            lo = [cut[0].1, cut[1].1];
        }
        pieces.push([lo[0], lo[1], top(ua), top(ub)]);
        for [a0, b0, a1, b1] in pieces {
            if a1 - a0 < 1e-4 && b1 - b0 < 1e-4 {
                continue;
            }
            let emit = |part: &mut Part, a0: f32, b0: f32, a1: f32, b1: f32| {
                part.quad_facing(
                    [
                        frame.p(ua, a0, depth),
                        frame.p(ub, b0, depth),
                        frame.p(ub, b1, depth),
                        frame.p(ua, a1, depth),
                    ],
                    [uv(ua, a0), uv(ub, b0), uv(ub, b1), uv(ua, a1)],
                    facing,
                );
            };
            match low.as_deref_mut() {
                Some(low) if a0 < DADO - 1e-3 && b0 < DADO - 1e-3 => {
                    let (m0, m1) = (a1.min(DADO), b1.min(DADO));
                    emit(low, a0, b0, m0, m1);
                    if a1 > DADO + 1e-3 || b1 > DADO + 1e-3 {
                        emit(high, m0, m1, a1, b1);
                    }
                }
                _ => emit(high, a0, b0, a1, b1),
            }
        }
    }
}

/// The surfaces inside an opening, through the thickness of the wall.
fn reveal(part: &mut Part, frame: &Frame, opening: &Opening, sill: bool) {
    let uv = |a: f32, d: f32| Vec2::new(a, d);
    let mut strip = |p0: (f32, f32), p1: (f32, f32), s: f32, centre: (f32, f32)| {
        let quad = [
            frame.p(p0.0, p0.1, -0.02),
            frame.p(p1.0, p1.1, -0.02),
            frame.p(p1.0, p1.1, WALL_T + 0.02),
            frame.p(p0.0, p0.1, WALL_T + 0.02),
        ];
        let len = ((p1.0 - p0.0).powi(2) + (p1.1 - p0.1).powi(2)).sqrt();
        let mid = frame.p((p0.0 + p1.0) * 0.5, (p0.1 + p1.1) * 0.5, 0.0);
        let towards = frame.p(centre.0, centre.1, 0.0) - mid;
        part.quad_facing(
            quad,
            [
                uv(s, 0.0),
                uv(s + len, 0.0),
                uv(s + len, WALL_T),
                uv(s, WALL_T),
            ],
            towards,
        );
    };
    match *opening {
        Opening::Arch {
            u,
            half,
            sill: bottom,
            spring,
        } => {
            let centre = (u, (bottom + spring) * 0.5);
            strip((u - half, bottom), (u - half, spring), 0.0, centre);
            strip((u + half, bottom), (u + half, spring), 0.0, centre);
            if sill {
                strip((u - half, bottom), (u + half, bottom), 0.0, centre);
            }
            const STEPS: u32 = 20;
            for i in 0..STEPS {
                let a0 = PI * i as f32 / STEPS as f32;
                let a1 = PI * (i + 1) as f32 / STEPS as f32;
                strip(
                    (u + half * a0.cos(), spring + half * a0.sin()),
                    (u + half * a1.cos(), spring + half * a1.sin()),
                    a0 * half,
                    (u, spring),
                );
            }
        }
        Opening::Round { u, v, radius } => {
            const STEPS: u32 = 28;
            for i in 0..STEPS {
                let a0 = 2.0 * PI * i as f32 / STEPS as f32;
                let a1 = 2.0 * PI * (i + 1) as f32 / STEPS as f32;
                strip(
                    (u + radius * a0.cos(), v + radius * a0.sin()),
                    (u + radius * a1.cos(), v + radius * a1.sin()),
                    a0 * radius,
                    (u, v),
                );
            }
        }
    }
}

/// A ring of bricks on edge around the head of an arch (or all round a circle), standing a
/// little proud of the wall.
fn arch_ring(part: &mut Part, frame: &Frame, u: f32, v: f32, radius: f32, full: bool) {
    let steps = if full { 40 } else { 22 };
    let sweep = if full { 2.0 * PI } else { PI };
    let (r0, r1) = (radius, radius + 0.34);
    for i in 0..steps {
        let a0 = sweep * i as f32 / steps as f32;
        let a1 = sweep * (i + 1) as f32 / steps as f32;
        let p = |a: f32, r: f32| frame.p(u + r * a.cos(), v + r * a.sin(), -0.035);
        // The texture is turned so its courses run radially.
        part.quad_facing(
            [p(a0, r0), p(a1, r0), p(a1, r1), p(a0, r1)],
            [
                Vec2::new(0.11, a0 * r1),
                Vec2::new(0.11, a1 * r1),
                Vec2::new(0.45, a1 * r1),
                Vec2::new(0.45, a0 * r1),
            ],
            frame.inward,
        );
        // The lip that stands proud.
        part.quad_facing(
            [
                p(a0, r1),
                p(a1, r1),
                frame.p(u + r1 * a1.cos(), v + r1 * a1.sin(), 0.0),
                frame.p(u + r1 * a0.cos(), v + r1 * a0.sin(), 0.0),
            ],
            [
                Vec2::ZERO,
                Vec2::new(0.1, 0.0),
                Vec2::new(0.1, 0.04),
                Vec2::new(0.0, 0.04),
            ],
            Vec3::new(0.0, 1.0, 0.0) * a0.sin().signum() + frame.along * a0.cos(),
        );
    }
}

/// What the window and door builders need to know about the openings.
pub(super) struct Openings {
    /// Side windows: `(z of the centre, wall side: -1 or 1)`.
    pub(super) windows: Vec<(f32, f32)>,
    /// The meshes of the brick, without the whitewashed foot of it.
    pub(super) brick: Vec<NodeId>,
}

/// Side-window geometry shared with the glazing code.
pub(super) const WINDOW_HALF: f32 = 1.2;
pub(super) const WINDOW_SILL: f32 = 2.0;
pub(super) const WINDOW_SPRING: f32 = 4.7;
/// Round window over the doors: height of its centre and its radius.
pub(super) const OCULUS: (f32, f32) = (8.55, 1.0);

/// Builds the four walls with piers. Returns where the side windows are.
pub(super) fn walls(stage: &mut Stage, mats: &Mats) -> Openings {
    let mut brick = Part::new();
    let mut white = Part::new();
    let mut stone = Part::new();
    let mut windows = Vec::new();
    let flat = |_: f32| EAVES + 0.1;
    let gable = |u: f32| EAVES + 0.05 + (RIDGE - EAVES) * (1.0 - u.abs() / HALF_W).max(-0.2);

    // Side walls. `u` is z.
    for side in [-1.0_f32, 1.0] {
        let frame = Frame {
            origin: Vec3::new(side * HALF_W, 0.0, 0.0),
            along: Vec3::Z,
            inward: Vec3::new(-side, 0.0, 0.0),
        };
        let mut openings = Vec::new();
        for bay in 0..8 {
            let z = -17.5 + bay as f32 * 5.0;
            // The office corner and the bay behind the slide have no window.
            if side > 0.0 && bay == 7 {
                continue;
            }
            openings.push(Opening::Arch {
                u: z,
                half: WINDOW_HALF,
                sill: WINDOW_SILL,
                spring: WINDOW_SPRING,
            });
            windows.push((z, side));
        }
        let range = (-HALF_L - WALL_T, HALF_L + WALL_T);
        wall_face(
            &mut brick,
            Some(&mut white),
            &frame,
            0.0,
            frame.inward,
            range,
            &flat,
            &[],
            &openings,
        );
        wall_face(
            &mut brick,
            None,
            &frame,
            WALL_T,
            -frame.inward,
            range,
            &flat,
            &[],
            &openings,
        );
        for opening in &openings {
            reveal(&mut brick, &frame, opening, false);
            if let Opening::Arch {
                u,
                half,
                sill,
                spring,
            } = *opening
            {
                arch_ring(&mut brick, &frame, u, spring, half, false);
                // A stone sill, sloped by its own thickness.
                stone.bx(
                    Vec3::new(side * (HALF_W + WALL_T * 0.5 - 0.06), sill - 0.07, u),
                    Vec3::new(WALL_T + 0.22, 0.14, half * 2.0 + 0.3),
                );
            }
        }
        // Piers under the trusses, with a stone pad on top.
        for k in 0..=8 {
            let z = -HALF_L + k as f32 * 5.0;
            let z = z.clamp(-HALF_L + 0.3, HALF_L - 0.3);
            let x = side * (HALF_W - 0.14);
            brick.bx(
                Vec3::new(x, EAVES * 0.5 - 0.2, z),
                Vec3::new(0.28, EAVES - 0.4, 0.9),
            );
            stone.bx(
                Vec3::new(x - side * 0.03, EAVES - 0.3, z),
                Vec3::new(0.4, 0.22, 1.05),
            );
            stage.solid(
                Vec3::new(x - 0.14, 0.0, z - 0.45),
                Vec3::new(x + 0.14, EAVES, z + 0.45),
            );
        }
        // A brick plinth course along the foot of the wall.
        white.bx(
            Vec3::new(side * (HALF_W - 0.05), 0.2, 0.0),
            Vec3::new(0.1, 0.4, HALF_L * 2.0),
        );
        stage.solid(
            Vec3::new(side * HALF_W, -2.0, -HALF_L - 1.0),
            Vec3::new(side * (HALF_W + 1.0), 12.0, HALF_L + 1.0),
        );
    }

    // End walls. `u` is x.
    for end in [-1.0_f32, 1.0] {
        let frame = Frame {
            origin: Vec3::new(0.0, 0.0, end * HALF_L),
            along: Vec3::X,
            inward: Vec3::new(0.0, 0.0, -end),
        };
        let openings: Vec<Opening> = if end < 0.0 {
            vec![
                Opening::Arch {
                    u: TRACKS[0],
                    half: DOOR_HALF,
                    sill: 0.0,
                    spring: DOOR_SPRING,
                },
                Opening::Arch {
                    u: TRACKS[1],
                    half: DOOR_HALF,
                    sill: 0.0,
                    spring: DOOR_SPRING,
                },
                Opening::Round {
                    u: 0.0,
                    v: OCULUS.0,
                    radius: OCULUS.1,
                },
            ]
        } else {
            Vec::new()
        };
        let range = (-HALF_W - WALL_T, HALF_W + WALL_T);
        wall_face(
            &mut brick,
            Some(&mut white),
            &frame,
            0.0,
            frame.inward,
            range,
            &gable,
            &[0.0],
            &openings,
        );
        wall_face(
            &mut brick,
            None,
            &frame,
            WALL_T,
            -frame.inward,
            range,
            &gable,
            &[0.0],
            &openings,
        );
        for opening in &openings {
            reveal(&mut brick, &frame, opening, false);
            match *opening {
                Opening::Arch {
                    u, half, spring, ..
                } => {
                    arch_ring(&mut brick, &frame, u, spring, half, false);
                }
                Opening::Round { u, v, radius } => {
                    arch_ring(&mut brick, &frame, u, v, radius, true);
                }
            }
        }
        if end > 0.0 {
            stage.solid(
                Vec3::new(-HALF_W - 1.0, -2.0, HALF_L),
                Vec3::new(HALF_W + 1.0, 12.0, HALF_L + 1.0),
            );
        } else {
            // Solid masonry beside and between the doors; the doorways are closed off further
            // out by the yard.
            for (x0, x1) in [
                (-HALF_W - 1.0, TRACKS[0] - DOOR_HALF),
                (TRACKS[0] + DOOR_HALF, TRACKS[1] - DOOR_HALF),
                (TRACKS[1] + DOOR_HALF, HALF_W + 1.0),
            ] {
                stage.solid(
                    Vec3::new(x0, -2.0, -HALF_L - WALL_T),
                    Vec3::new(x1, 12.0, -HALF_L),
                );
            }
        }
    }

    let brick = stage.emit(brick, mats.brick, Emit::BAKED);
    stage.emit(white, mats.brickw, Emit::BAKED);
    stage.emit(stone, mats.stone, Emit::BAKED);
    Openings { windows, brick }
}
