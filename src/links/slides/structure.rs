//! What holds the slides up, apart from the towers themselves (`hill/lattice.rs`): the spine
//! of two steel stringers under each flume, a yoke round the tube at every joint, the
//! maintenance catwalks with their handrails, and the ivy that has got into all of it.
//!
//! All three slides' steel is collected into a few meshes, so the whole of it costs a handful
//! of draw calls however much there is.

use relic::prelude::*;

use super::super::hill;
use super::super::meshkit::{Batch, add_batch, hash1};
use super::super::rail::Rail;
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

/// How far below the axis of a tube of radius `r` the top of a tower's headstock sits: the
/// spine of the flume rests on it.
pub(in crate::links) const fn headstock_drop(r: f32) -> f32 {
    r + 0.52
}

/// Half the gauge of the spine.
pub(in crate::links) const GAUGE: f32 = 0.48;
/// How far beyond the radius of the tube the posts of a yoke stand.
const POST: f32 = 0.27;

/// Where the towers of one slide go.
pub(in crate::links) struct Trestles<'a> {
    /// The tube's axis.
    pub rail: &'a Rail,
    /// Distance between towers along the rail, in metres.
    pub every: f32,
    /// Radius of the tube.
    pub tube_radius: f32,
    /// The stretch of rail that needs towers, in metres.
    pub range: (f32, f32),
    /// Stretches carried some other way.
    pub skip: &'a [(f32, f32)],
    /// Rails a tower must not stand in the way of.
    pub avoid: &'a [&'a [Vec3]],
    /// Whether the ground at `(x, z)` is taken (by a building).
    pub taken: &'a dyn Fn(f32, f32) -> bool,
}

/// The steel and concrete towers are collected into.
pub(in crate::links) struct Steelwork<'a> {
    /// The main steel sections, which cast shadows.
    pub steel: &'a mut Batch,
    /// Bracing, rungs and rails: too slight to be worth a shadow.
    pub fine: &'a mut Batch,
    /// Footings and anchor blocks.
    pub concrete: &'a mut Batch,
}

/// A prism from `a` to `b` with open ends: corners at `ring` (offsets across the axis, in
/// order round it), texture in metres.
fn prism(batch: &mut Batch, a: Vec3, b: Vec3, ring: &[Vec3]) {
    let length = (b - a).length();
    let mut u = 0.0;
    for (i, &p) in ring.iter().enumerate() {
        let q = ring[(i + 1) % ring.len()];
        let width = (q - p).length();
        batch.quad(
            [a + p, a + q, b + q, b + p],
            [[u, 0.0], [u + width, 0.0], [u + width, length], [u, length]],
            (p + q) * 0.5,
        );
        u += width;
    }
}

/// A main member from `a` to `b`: a box section `width` across and `depth` deep in the
/// direction nearest `up`, without end faces.
pub(in crate::links) fn girder(
    batch: &mut Batch,
    a: Vec3,
    b: Vec3,
    up: Vec3,
    width: f32,
    depth: f32,
) {
    let y = (b - a).normalize_or(Vec3::Y);
    let x = y.cross(up).normalize_or(y.any_orthonormal_vector()) * (width * 0.5);
    let z = x.cross(y).normalize_or(up) * (depth * 0.5);
    prism(batch, a, b, &[-x - z, x - z, x + z, -x + z]);
}

/// A light member from `a` to `b`, `thick` across: three faces are enough for a bar that is
/// only ever seen as a line.
pub(in crate::links) fn strut(batch: &mut Batch, a: Vec3, b: Vec3, thick: f32) {
    let y = (b - a).normalize_or(Vec3::Y);
    let x = y.any_orthonormal_vector() * (thick * 0.6);
    let turn = Quat::from_axis_angle(y, std::f32::consts::TAU / 3.0);
    prism(batch, a, b, &[x, turn * x, turn * (turn * x)]);
}

/// The supporting structure of all the slides, by material.
#[derive(Default)]
pub(super) struct Frames {
    steel: Batch,
    fine: Batch,
    concrete: Batch,
    boards: Batch,
    ivy: Batch,
}

impl Frames {
    /// The spine under the tube along `rail` between the first and last of `joints` (metres
    /// along the rail, one per flange), with a yoke round the tube at each.
    pub(super) fn spine(&mut self, rail: &Rail, joints: &[f32], radius: f32) {
        // Nothing here casts a shadow of its own: the tube above it casts one over all of it.
        let fine = &mut self.fine;
        let at = |s: f32, side: f32, drop: f32| {
            let (p, (_, right, up)) = (rail.position(s), rail.frame(s));
            p + right * side - up * drop
        };
        for pair in joints.windows(2) {
            let up = rail.frame(pair[0]).2;
            for side in [-GAUGE, GAUGE] {
                girder(
                    fine,
                    at(pair[0], side, radius + 0.36),
                    at(pair[1], side, radius + 0.36),
                    up,
                    0.1,
                    0.2,
                );
            }
            // A lighter lacing bar zig-zags between the stringers.
            strut(
                fine,
                at(pair[0], -GAUGE, radius + 0.4),
                at(pair[1], GAUGE, radius + 0.4),
                0.05,
            );
        }
        for &s in joints {
            let up = rail.frame(s).2;
            let out = radius + POST;
            // The yoke: a tie across under the tube, a post up each side to the rim, a cleat
            // from each post to the flange and a knee brace back to the stringer.
            girder(
                fine,
                at(s, -out - 0.06, radius + 0.2),
                at(s, out + 0.06, radius + 0.2),
                up,
                0.1,
                0.12,
            );
            for side in [-1.0_f32, 1.0] {
                strut(
                    fine,
                    at(s, side * out, radius + 0.2),
                    at(s, side * out, -0.1),
                    0.07,
                );
                strut(
                    fine,
                    at(s, side * out, 0.0),
                    at(s, side * (radius + 0.08), 0.0),
                    0.06,
                );
                strut(
                    fine,
                    at(s, side * out, radius - 0.3),
                    at(s, side * GAUGE, radius + 0.3),
                    0.045,
                );
            }
        }
    }

    /// A boarded catwalk with a handrail along the `side` (`1.0` right, `-1.0` left) of the
    /// tube, over the joints within `range` metres.
    pub(super) fn catwalk(
        &mut self,
        rail: &Rail,
        joints: &[f32],
        range: (f32, f32),
        side: f32,
        radius: f32,
    ) {
        let (inner, outer) = (radius + POST + 0.08, radius + POST + 0.78);
        let deck = radius - 0.12;
        // A walkway stays level whatever the flume beside it does.
        let at = |s: f32, out: f32, drop: f32| {
            let (p, (_, right, up)) = (rail.position(s), rail.level_frame(s));
            p + right * (side * out) - up * drop
        };
        let on: Vec<f32> = joints
            .iter()
            .copied()
            .filter(|s| *s >= range.0 && *s <= range.1)
            .collect();
        for (i, pair) in on.windows(2).enumerate() {
            let up = rail.level_frame(pair[0]).2;
            // Bearers out from the yokes, and a strut up from the spine under each.
            for &s in pair.iter().take(if i == 0 { 2 } else { 1 }).rev() {
                girder(
                    &mut self.fine,
                    at(s, inner - 0.1, deck + 0.07),
                    at(s, outer, deck + 0.07),
                    up,
                    0.07,
                    0.09,
                );
                strut(
                    &mut self.fine,
                    at(s, outer - 0.08, deck + 0.1),
                    at(s, GAUGE, radius + 0.42),
                    0.045,
                );
            }
            // Individual weathered timber deck planks with gaps and an outer kickboard; now and
            // then a single plank has rotted out for a lived-in derelict silhouette.
            if hash1(i as u32, 301) > 0.08 {
                const PLANKS: usize = 4;
                let span_w = outer - inner;
                let plank_w = span_w / PLANKS as f32 - 0.022;
                for p_idx in 0..PLANKS {
                    if hash1(i as u32 * 7 + p_idx as u32, 319) < 0.06 {
                        continue;
                    }
                    let frac = (p_idx as f32 + 0.5) / PLANKS as f32;
                    let x = inner + frac * span_w;
                    let warp = (hash1(i as u32 * 11 + p_idx as u32, 323) - 0.5) * 0.016;
                    girder(
                        &mut self.boards,
                        at(pair[0], x, deck + warp),
                        at(pair[1], x, deck - warp * 0.6),
                        up,
                        plank_w,
                        0.042,
                    );
                }
                // Timber toe-board / safety curb along the outer edge of the deck.
                girder(
                    &mut self.boards,
                    at(pair[0], outer - 0.03, deck - 0.075),
                    at(pair[1], outer - 0.03, deck - 0.075),
                    up,
                    0.035,
                    0.11,
                );
            }
            // Handrail: a post at each joint and one between, diagonal knee-brace, and two rails.
            let mid = (pair[0] + pair[1]) * 0.5;
            for s in [pair[0], mid] {
                strut(
                    &mut self.fine,
                    at(s, outer, deck),
                    at(s, outer, deck - 1.05),
                    0.045,
                );
            }
            strut(
                &mut self.fine,
                at(pair[0], outer - 0.02, deck - 0.48),
                at(pair[0], outer - 0.28, deck + 0.05),
                0.032,
            );
            for rise in [0.52, 1.05] {
                strut(
                    &mut self.fine,
                    at(pair[0], outer, deck - rise),
                    at(pair[1], outer, deck - rise),
                    0.04,
                );
            }
        }
        if let Some(&last) = on.last() {
            strut(
                &mut self.fine,
                at(last, outer, deck),
                at(last, outer, deck - 1.05),
                0.045,
            );
        }
    }

    /// Ivy hanging from the spine at some of `joints`, thicker the nearer the ground it is.
    pub(super) fn ivy(&mut self, rail: &Rail, joints: &[f32], radius: f32, seed: u32) {
        for (i, &s) in joints.iter().enumerate() {
            let (p, (tangent, right, up)) = (rail.position(s), rail.frame(s));
            let height = p.y - hill::ground(p.x, p.z);
            let chance = 0.4 - 0.03 * height;
            if hash1(i as u32, seed) > chance {
                continue;
            }
            let side = if hash1(i as u32, seed + 1) < 0.5 {
                -1.0
            } else {
                1.0
            };
            let top = p + right * (side * (radius + POST + 0.05)) - up * (radius - 0.25);
            let size = 1.3 + 2.0 * hash1(i as u32, seed + 2);
            // Two crossed cards, so the strand has some body from every side.
            for (across, normal) in [(tangent, right * side), (right, tangent)] {
                let half = across * (size * 0.3);
                let foot = Vec3::Y * size;
                self.ivy.quad(
                    [top - half - foot, top + half - foot, top + half, top - half],
                    [[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
                    normal,
                );
            }
        }
    }

    /// The towers of one slide.
    pub(super) fn towers(&mut self, trestles: &Trestles<'_>) {
        hill::add_towers(
            &mut Steelwork {
                steel: &mut self.steel,
                fine: &mut self.fine,
                concrete: &mut self.concrete,
            },
            trestles,
        );
    }

    /// The mast the stretch `range` of `rail` hangs from (see [`hill::add_mast`]).
    pub(super) fn mast(&mut self, rail: &Rail, range: (f32, f32), joints: &[f32], radius: f32) {
        hill::add_mast(
            &mut Steelwork {
                steel: &mut self.steel,
                fine: &mut self.fine,
                concrete: &mut self.concrete,
            },
            rail,
            range,
            joints,
            radius,
        );
    }

    /// Adds everything collected to `scene`.
    pub(super) fn finish(self, scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
        let rust = ctx.material(scene, "rust_steel", 1.0)?.with_metallic(0.55);
        let mut footing = ctx.material(scene, "concrete", 2.0)?.with_roughness(0.95);
        footing.color = [0.54, 0.56, 0.50];
        let boards = ctx.material(scene, "wood_planks", 1.6)?;
        add_batch(scene, self.steel, rust, "slide-steel", true);
        add_batch(scene, self.fine, rust, "slide-bracing", false);
        add_batch(scene, self.concrete, footing, "slide-footings", false);
        add_batch(scene, self.boards, boards, "slide-catwalks", false);
        if !self.ivy.is_empty() {
            let leaves = ctx.texture(scene, "ivy_albedo.png", TexKind::Color)?;
            let ivy = StandardMaterial::new([0.75, 0.85, 0.6], 0.0, 0.9)
                .with_albedo_map(leaves)
                .with_alpha_cutoff(0.4)
                .with_alpha_to_coverage(true)
                .with_translucency(0.45, 0xc4dc6a)
                .with_double_sided(true);
            add_batch(scene, self.ivy, ivy, "slide-ivy", false);
        }
        Ok(())
    }
}
