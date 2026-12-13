//! The greenhouse: an iron-and-glass barrel vault over a nave, with lean-to aisles down both
//! sides, a glazed lantern and a cupola on the ridge, a porch towards the valley and a rose in
//! each gable, all standing on a brick dwarf wall. The glass is real glass, dirty, green with
//! algae, with panes and whole bays missing, so the frame shows as a cage and what has grown
//! inside pushes out through the holes. The ironwork is in `glasshouse_iron.rs`.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1};
use super::buildings::Shared;
use super::collar::{self, Crossing};
use super::glass::{OldGlass, add_glass, old_glass};
use super::shapes::card;
use super::{GREENHOUSE, Hour, glasshouse_iron};
use crate::assets::TexKind;
use crate::zone::{BuildCtx, BuildResult};

pub(super) const HALF_X: f32 = 15.0;
pub(super) const HALF_Z: f32 = 8.0;
/// Half the span of the nave.
pub(super) const NAVE: f32 = 5.0;
/// Heights above the ground: top of the dwarf wall, the aisle eaves, where the aisle roofs
/// meet the nave and the springing of the vault.
pub(super) const DWARF: f32 = 1.0;
pub(super) const AISLE_EAVES: f32 = 3.5;
pub(super) const AISLE_TOP: f32 = 4.9;
pub(super) const SPRING: f32 = 5.6;
pub(super) const RISE: f32 = 4.7;
/// Spacing of the ribs, and of the panels of glass along the house.
pub(super) const BAY: f32 = 2.5;
const PANEL: f32 = 1.25;
/// Steps round the vault; the lantern stands on the middle four.
pub(super) const ARC: u32 = 24;
pub(super) const LANTERN_ARC: (u32, u32) = (10, 14);
/// Half the length of the lantern, and the heights of its eaves and ridge.
pub(super) const LANTERN: f32 = 8.75;
pub(super) const LANTERN_EAVES: f32 = 11.1;
pub(super) const LANTERN_RIDGE: f32 = 11.8;
/// The porch on the valley side: half its width, how far it stands out, its eaves and rise.
pub(super) const PORCH: (f32, f32, f32, f32) = (2.5, 2.6, 3.5, 1.7);
/// The rose in each gable: height of its centre above the springing, and its radius.
pub(super) const ROSE: (f32, f32) = (1.75, 1.3);
/// Metres of glass one repeat of the glazing picture covers.
const SHEET: f32 = 15.0;

/// A point on the vault `out` metres outside the glass: `x` along the house, `t` round the
/// arc from the north springing (`0`) to the south (`PI`).
pub(super) fn arc(x: f32, t: f32, out: f32) -> Vec3 {
    Vec3::new(x, SPRING + t.sin() * (RISE + out), -t.cos() * (NAVE + out))
}

/// The parameter of step `j` round the vault.
pub(super) fn arc_t(j: u32) -> f32 {
    j as f32 / ARC as f32 * PI
}

/// Places where the glass is gone: round the slides, and where bays have fallen in.
pub(super) struct Gaps {
    pub tubes: Vec<Crossing>,
    /// Centres (house coordinates) and radii.
    pub fallen: Vec<(Vec3, f32)>,
}

impl Gaps {
    fn open(&self, g: Vec3, p: Vec3) -> bool {
        self.tubes
            .iter()
            .any(|c| c.distance(g + p) < 1.55 && (g + p - c.at).dot(c.out).abs() < 3.0)
            || self.fallen.iter().any(|(c, r)| (p - *c).length() < *r)
    }
}

/// The glass, panel by panel, leaving out whatever lies in a gap.
struct Glazing<'a> {
    g: Vec3,
    gaps: &'a Gaps,
    batch: Batch,
}

impl Glazing<'_> {
    /// A panel with corners in house coordinates and texture coordinates in metres.
    fn panel(&mut self, p: [Vec3; 4], uv: [[f32; 2]; 4], normal: Vec3) {
        let centre = (p[0] + p[1] + p[2] + p[3]) * 0.25;
        if self.gaps.open(self.g, centre) {
            return;
        }
        self.batch.quad(p.map(|q| self.g + q), uv, normal);
    }

    /// An upright sheet from `a` to `b` along the ground between heights `y0` and `y1`, its
    /// picture starting at `(u, v)`.
    fn sheet(&mut self, a: Vec3, b: Vec3, (y0, y1): (f32, f32), normal: Vec3, (u, v): (f32, f32)) {
        let length = (b - a).length();
        let steps = (length / PANEL).round().max(1.0) as u32;
        for i in 0..steps {
            let (t0, t1) = (i as f32 / steps as f32, (i + 1) as f32 / steps as f32);
            let (p, q) = (a.lerp(b, t0), a.lerp(b, t1));
            let (u0, u1) = (u + length * t0, u + length * t1);
            self.panel(
                [
                    p + Vec3::Y * y0,
                    q + Vec3::Y * y0,
                    q + Vec3::Y * y1,
                    p + Vec3::Y * y1,
                ],
                [[u0, v + y1 - y0], [u1, v + y1 - y0], [u1, v], [u0, v]],
                normal,
            );
        }
    }
}

/// The nave's vault, the aisles and the clerestory between them.
fn long_glass(glass: &mut Glazing<'_>) {
    let columns = (2.0 * HALF_X / PANEL) as u32;
    for i in 0..columns {
        let (x0, x1) = (-HALF_X + PANEL * i as f32, -HALF_X + PANEL * (i + 1) as f32);
        // The second half of the house shows the picture the other way up.
        let far = x0 >= 0.0;
        let mut run = 0.0;
        for j in 0..ARC {
            let (t0, t1) = (arc_t(j), arc_t(j + 1));
            let step = (arc(0.0, t1, 0.0) - arc(0.0, t0, 0.0)).length();
            let (v0, v1) = if far {
                (SHEET - run, SHEET - run - step)
            } else {
                (run, run + step)
            };
            run += step;
            let under_lantern =
                (LANTERN_ARC.0..LANTERN_ARC.1).contains(&j) && x0.abs().max(x1.abs()) <= LANTERN;
            if under_lantern {
                continue;
            }
            let mid = (t0 + t1) * 0.5;
            let normal = Vec3::new(0.0, mid.sin() * NAVE, -mid.cos() * RISE).normalize();
            glass.panel(
                [
                    arc(x0, t0, 0.0),
                    arc(x1, t0, 0.0),
                    arc(x1, t1, 0.0),
                    arc(x0, t1, 0.0),
                ],
                [[x0, v0], [x1, v0], [x1, v1], [x0, v1]],
                normal,
            );
        }
    }
    for side in [-1.0_f32, 1.0] {
        let n = Vec3::Z * side;
        let shift = if side > 0.0 { 4.4 } else { 9.4 };
        let outer = Vec3::Z * (side * HALF_Z);
        // The aisle wall, broken by the porch on the valley side.
        let spans: &[(f32, f32)] = if side > 0.0 {
            &[(-HALF_X, -PORCH.0), (PORCH.0, HALF_X)]
        } else {
            &[(-HALF_X, HALF_X)]
        };
        for (x0, x1) in spans {
            glass.sheet(
                outer + Vec3::X * *x0,
                outer + Vec3::X * *x1,
                (DWARF, AISLE_EAVES),
                n,
                (*x0 + shift, shift),
            );
        }
        let inner = Vec3::Z * (side * NAVE);
        glass.sheet(
            inner - Vec3::X * HALF_X,
            inner + Vec3::X * HALF_X,
            (AISLE_TOP, SPRING),
            n,
            (shift * 2.0, shift + 3.1),
        );
        let slope = Vec3::new(0.0, AISLE_TOP - AISLE_EAVES, side * (NAVE - HALF_Z));
        let run = slope.length();
        let up = Vec3::new(0.0, HALF_Z - NAVE, side * (AISLE_TOP - AISLE_EAVES)).normalize();
        let eave = outer + Vec3::Y * AISLE_EAVES;
        for i in 0..columns {
            let (x0, x1) = (-HALF_X + PANEL * i as f32, -HALF_X + PANEL * (i + 1) as f32);
            let v = shift + 5.0;
            glass.panel(
                [
                    eave + Vec3::X * x0,
                    eave + Vec3::X * x1,
                    eave + Vec3::X * x1 + slope,
                    eave + Vec3::X * x0 + slope,
                ],
                [
                    [x0 + shift, v + run],
                    [x1 + shift, v + run],
                    [x1 + shift, v],
                    [x0 + shift, v],
                ],
                up,
            );
        }
    }
}

/// How far the gable's glass reaches from the centre of its rose in the direction `angle`
/// (from `+Z` towards up): to the arch above, or to the springing line below.
pub(super) fn gable_reach(angle: f32) -> f32 {
    let (dz, dy) = (angle.cos(), angle.sin());
    // (t dz / NAVE)^2 + ((ROSE.0 + t dy) / RISE)^2 = 1
    let a = (dz / NAVE).powi(2) + (dy / RISE).powi(2);
    let b = 2.0 * ROSE.0 * dy / (RISE * RISE);
    let c = (ROSE.0 / RISE).powi(2) - 1.0;
    let t = (-b + (b * b - 4.0 * a * c).max(0.0).sqrt()) / (2.0 * a);
    if dy < 0.0 { t.min(-ROSE.0 / dy) } else { t }
}

/// The two ends: wall, aisle ends and the fan of glass round the rose. The west door is open.
fn gable_glass(glass: &mut Glazing<'_>) {
    for side in [-1.0_f32, 1.0] {
        let at = Vec3::X * (side * HALF_X);
        let n = Vec3::X * side;
        let shift = if side > 0.0 { 2.0 } else { 8.0 };
        if side < 0.0 {
            for z_side in [-1.0_f32, 1.0] {
                glass.sheet(
                    at + Vec3::Z * (z_side * 1.3),
                    at + Vec3::Z * (z_side * NAVE),
                    (DWARF, SPRING),
                    n,
                    (shift, 1.0),
                );
            }
            glass.sheet(
                at - Vec3::Z * 1.3,
                at + Vec3::Z * 1.3,
                (2.7, SPRING),
                n,
                (shift + 5.0, 6.0),
            );
        } else {
            glass.sheet(
                at - Vec3::Z * NAVE,
                at + Vec3::Z * NAVE,
                (DWARF, SPRING),
                n,
                (shift, 1.0),
            );
        }
        for z_side in [-1.0_f32, 1.0] {
            let p = |z: f32, y: f32| at + Vec3::new(0.0, y, z_side * z);
            glass.panel(
                [
                    p(NAVE, DWARF),
                    p(HALF_Z, DWARF),
                    p(HALF_Z, AISLE_EAVES),
                    p(NAVE, AISLE_TOP),
                ],
                [
                    [shift, 9.0 + AISLE_TOP - DWARF],
                    [shift + HALF_Z - NAVE, 9.0 + AISLE_TOP - DWARF],
                    [shift + HALF_Z - NAVE, 9.0 + AISLE_TOP - AISLE_EAVES],
                    [shift, 9.0],
                ],
                n,
            );
        }
        const FAN: u32 = 32;
        let centre = at + Vec3::Y * (SPRING + ROSE.0);
        for k in 0..FAN {
            let a = |j: u32| j as f32 / FAN as f32 * TAU;
            let p = |angle: f32, r: f32| centre + Vec3::new(0.0, angle.sin() * r, angle.cos() * r);
            let uv = |q: Vec3| [q.z + shift + 6.0, 12.0 - q.y];
            for (f0, f1) in [(0.0_f32, 0.5_f32), (0.5, 1.0)] {
                let r = |angle: f32, f: f32| ROSE.1 + (gable_reach(angle) - ROSE.1) * f;
                let q = [
                    p(a(k), r(a(k), f0)),
                    p(a(k + 1), r(a(k + 1), f0)),
                    p(a(k + 1), r(a(k + 1), f1)),
                    p(a(k), r(a(k), f1)),
                ];
                glass.panel(q, q.map(uv), n);
            }
        }
    }
}

/// The lantern on the ridge, the cupola in the middle of it and the porch.
fn upper_glass(glass: &mut Glazing<'_>) {
    let foot = arc(0.0, arc_t(LANTERN_ARC.0), 0.0);
    let (half, base) = (foot.z.abs(), foot.y);
    for side in [-1.0_f32, 1.0] {
        let z = Vec3::Z * (side * half);
        glass.sheet(
            z - Vec3::X * LANTERN,
            z + Vec3::X * LANTERN,
            (base, LANTERN_EAVES),
            Vec3::Z * side,
            (3.0, 7.0 + side),
        );
        let rise = Vec3::new(0.0, LANTERN_RIDGE - LANTERN_EAVES, -side * half);
        let eave = z + Vec3::Y * LANTERN_EAVES;
        let columns = (2.0 * LANTERN / PANEL) as u32;
        for i in 0..columns {
            let (x0, x1) = (
                -LANTERN + PANEL * i as f32,
                -LANTERN + PANEL * (i + 1) as f32,
            );
            glass.panel(
                [
                    eave + Vec3::X * x0,
                    eave + Vec3::X * x1,
                    eave + Vec3::X * x1 + rise,
                    eave + Vec3::X * x0 + rise,
                ],
                [
                    [x0 + 20.0, 4.0 + side],
                    [x1 + 20.0, 4.0 + side],
                    [x1 + 20.0, 2.6 + side],
                    [x0 + 20.0, 2.6 + side],
                ],
                Vec3::new(0.0, half, side * (LANTERN_RIDGE - LANTERN_EAVES)).normalize(),
            );
        }
        // Its ends.
        let x = Vec3::X * (side * LANTERN);
        glass.panel(
            [
                x - Vec3::Z * half + Vec3::Y * base,
                x + Vec3::Z * half + Vec3::Y * base,
                x + Vec3::Z * half + Vec3::Y * LANTERN_EAVES,
                x - Vec3::Z * half + Vec3::Y * LANTERN_EAVES,
            ],
            [[0.0, 1.0], [2.0 * half, 1.0], [2.0 * half, 0.0], [0.0, 0.0]],
            Vec3::X * side,
        );
    }
    // The cupola: eight glazed sides.
    for k in 0..8 {
        let a = |j: u32| (j as f32 + 0.5) / 8.0 * TAU;
        let p = |j: u32| Vec3::new(a(j).cos() * 1.8, 0.0, a(j).sin() * 1.8);
        glass.sheet(
            p(k),
            p(k + 1),
            (LANTERN_EAVES - 0.4, LANTERN_EAVES + 1.5),
            (p(k) + p(k + 1)).normalize(),
            (k as f32 * 1.7, 11.0),
        );
    }
    // The porch: two cheeks, a front with a doorway and its own small vault.
    let (half, out, eaves, rise) = PORCH;
    let front = HALF_Z + out;
    for side in [-1.0_f32, 1.0] {
        let x = Vec3::X * (side * half);
        glass.sheet(
            x + Vec3::Z * HALF_Z,
            x + Vec3::Z * front,
            (DWARF, eaves),
            Vec3::X * side,
            (11.0, 2.0 + side),
        );
        glass.sheet(
            Vec3::new(side * 0.95, 0.0, front),
            Vec3::new(side * half, 0.0, front),
            (DWARF, eaves),
            Vec3::Z,
            (6.0, 3.0),
        );
    }
    glass.sheet(
        Vec3::new(-0.95, 0.0, front),
        Vec3::new(0.95, 0.0, front),
        (2.7, eaves),
        Vec3::Z,
        (7.5, 3.0),
    );
    const STEPS: u32 = 10;
    for j in 0..STEPS {
        let t = |j: u32| j as f32 / STEPS as f32 * PI;
        let p = |j: u32, z: f32| Vec3::new(-t(j).cos() * half, eaves + t(j).sin() * rise, z);
        let v = j as f32 * 0.6;
        glass.panel(
            [
                p(j, HALF_Z - 1.6),
                p(j, front),
                p(j + 1, front),
                p(j + 1, HALF_Z - 1.6),
            ],
            [
                [1.0, v],
                [1.0 + out + 1.6, v],
                [1.0 + out + 1.6, v + 0.6],
                [1.0, v + 0.6],
            ],
            Vec3::new(-t(j).cos(), t(j).sin(), 0.0),
        );
        // The lunette over the porch door.
        let q = |j: u32| Vec3::new(-t(j).cos() * half, eaves + t(j).sin() * rise, front);
        let floor = |j: u32| Vec3::new(-t(j).cos() * half, eaves, front);
        glass.panel(
            [floor(j), floor(j + 1), q(j + 1), q(j)],
            [[v, 9.0], [v + 0.5, 9.0], [v + 0.5, 8.0], [v, 8.0]],
            Vec3::Z,
        );
    }
}

/// The dwarf wall with its piers and coping, round the aisles and the porch.
fn plinth(g: Vec3, shared: &mut Shared) {
    let (half, out, ..) = PORCH;
    let mut wall = |a: Vec3, b: Vec3, normal: Vec3| {
        let mid = g + (a + b) * 0.5;
        let along = (b - a).length() * 0.5;
        let size = |thick: f32, tall: f32| {
            if normal.x.abs() > 0.5 {
                Vec3::new(thick, tall, along + thick)
            } else {
                Vec3::new(along + thick, tall, thick)
            }
        };
        shared.brick.cuboid(
            mid + Vec3::Y * (DWARF * 0.5 - 0.3),
            size(0.16, DWARF * 0.5 + 0.3),
            Quat::IDENTITY,
        );
        shared.stone.cuboid(
            mid + Vec3::Y * (DWARF + 0.05),
            size(0.23, 0.06),
            Quat::IDENTITY,
        );
        shared.weather.wall(
            g + a + normal * 0.17 - Vec3::Y * 0.2,
            g + b + normal * 0.17 - Vec3::Y * 0.2,
            DWARF + 0.2,
            normal,
        );
    };
    let corner = |x: f32, z: f32| Vec3::new(x, 0.0, z);
    wall(
        corner(-HALF_X, -HALF_Z),
        corner(HALF_X, -HALF_Z),
        Vec3::NEG_Z,
    );
    wall(corner(HALF_X, -HALF_Z), corner(HALF_X, HALF_Z), Vec3::X);
    wall(corner(-HALF_X, HALF_Z), corner(-half, HALF_Z), Vec3::Z);
    wall(corner(half, HALF_Z), corner(HALF_X, HALF_Z), Vec3::Z);
    wall(corner(-HALF_X, -HALF_Z), corner(-HALF_X, -1.3), Vec3::NEG_X);
    wall(corner(-HALF_X, 1.3), corner(-HALF_X, HALF_Z), Vec3::NEG_X);
    for side in [-1.0_f32, 1.0] {
        wall(
            corner(side * half, HALF_Z),
            corner(side * half, HALF_Z + out),
            Vec3::X * side,
        );
        wall(
            corner(side * 0.95, HALF_Z + out),
            corner(side * half, HALF_Z + out),
            Vec3::Z,
        );
    }
    // A brick pier with a stone cap under every rib, and stone thresholds at the doors.
    let ribs = (2.0 * HALF_X / BAY) as u32;
    for i in 0..=ribs {
        let x = -HALF_X + BAY * i as f32;
        for side in [-1.0_f32, 1.0] {
            if side > 0.0 && x.abs() < half - 0.1 {
                continue;
            }
            let at = g + Vec3::new(x, 0.0, side * (HALF_Z + 0.2));
            shared.brick.cuboid(
                at + Vec3::Y * 0.42,
                Vec3::new(0.3, 0.72, 0.12),
                Quat::IDENTITY,
            );
            shared.stone.cuboid(
                at + Vec3::Y * 1.17,
                Vec3::new(0.34, 0.07, 0.16),
                Quat::IDENTITY,
            );
            // An iron ventilator in the wall of every other bay.
            if i % 2 == 0 && i < ribs {
                let vent = at + Vec3::new(BAY * 0.5, 0.45, -side * 0.025);
                super::atlas::panel(
                    &mut shared.details,
                    super::atlas::GRILLE,
                    vent,
                    Vec3::X * (side * 0.3),
                    Vec3::Y * 0.22,
                );
            }
        }
    }
    shared.stone.cuboid(
        g + Vec3::new(-HALF_X - 0.3, 0.02, 0.0),
        Vec3::new(0.6, 0.1, 1.5),
        Quat::IDENTITY,
    );
    shared.stone.cuboid(
        g + Vec3::new(0.0, 0.02, HALF_Z + out + 0.3),
        Vec3::new(1.2, 0.1, 0.6),
        Quat::IDENTITY,
    );
}

/// What has grown inside, dark behind the glass, and what has found its way out.
fn growth(g: Vec3, gaps: &Gaps, ivy: &mut Batch) {
    // Curtains down from the ribs along the nave.
    for i in 0..22 {
        let x = -HALF_X + 1.0 + 28.0 * (i as f32 + hash1(i, 61)) / 22.0;
        let z = (hash1(i, 62) - 0.5) * 2.0 * (NAVE - 0.4);
        let top = SPRING + RISE * (1.0 - (z / NAVE).powi(2)).max(0.0).sqrt() - 0.3;
        let size = 2.6 + 3.2 * hash1(i, 63);
        let turn = hash1(i, 64) * PI;
        card(
            ivy,
            g + Vec3::new(x, top - size, z),
            Vec3::new(turn.sin(), 0.0, turn.cos()),
            size * 0.9,
            size,
        );
    }
    // Thickets standing in the water.
    for i in 0..16 {
        let x = -HALF_X + 1.5 + 27.0 * hash1(i, 65);
        let z = (hash1(i, 66) - 0.5) * 2.0 * (HALF_Z - 0.8);
        let size = 2.2 + 2.4 * hash1(i, 67);
        let turn = hash1(i, 68) * PI;
        card(
            ivy,
            g + Vec3::new(x, 0.2, z),
            Vec3::new(turn.sin(), 0.0, turn.cos()),
            size,
            size,
        );
    }
    // Out through every fallen bay: a crown of leaves standing clear of the frame.
    for (k, (centre, radius)) in gaps.fallen.iter().enumerate() {
        for j in 0..5 {
            // Sprays leaning out all round, each its own size, so the clump has no outline.
            let seed = k as u32 * 5 + j;
            let turn = (j as f32 + hash1(k as u32, 69)) * TAU / 5.0;
            let out = Vec3::new(turn.cos(), 0.0, turn.sin());
            let size = radius * (0.8 + 0.9 * hash1(seed, 70));
            let foot = g + *centre + out * (0.15 * radius) - Vec3::Y * (0.5 * size);
            let up = (Vec3::Y + out * (0.35 + 0.5 * hash1(seed, 71))).normalize() * (1.5 * size);
            let across = Vec3::Y.cross(out) * (0.55 * size);
            ivy.quad(
                [
                    foot - across,
                    foot + across,
                    foot + across + up,
                    foot - across + up,
                ],
                [[0.0, 0.0], [1.0, 0.0], [1.0, 1.0], [0.0, 1.0]],
                out,
            );
        }
    }
    // And over the aisle roofs from outside.
    for side in [-1.0_f32, 1.0] {
        let top = g + Vec3::new(0.0, AISLE_EAVES + 0.35, side * (HALF_Z + 0.08));
        super::shapes::ivy_run(
            ivy,
            top - Vec3::X * (HALF_X - 1.0),
            top + Vec3::X * (HALF_X - 10.0),
            Vec3::Z * side,
            6,
            200,
        );
    }
}

/// Adds the greenhouse.
pub(super) fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    hour: &Hour,
    shared: &mut Shared,
) -> BuildResult<()> {
    let g = GREENHOUSE;
    // The frame was painted pale green; the paint has chipped to rust.
    let iron = ctx
        .material(scene, "tram_paint", 1.2)?
        .with_color_hex(0x9cb09a);

    // Where the slides come and go: in through the north haunch of the vault, out through
    // the rose of the west gable.
    let inside = |p: Vec3| {
        let q = p - g;
        q.x.abs() < HALF_X
            && q.z.abs() < NAVE
            && q.y < SPRING + RISE * (1.0 - (q.z / NAVE).powi(2)).max(0.0).sqrt()
    };
    let arrival = collar::crossing(0, false, inside);
    let departure = collar::crossing(1, true, inside);
    let gaps = Gaps {
        tubes: arrival.into_iter().chain(departure).collect(),
        fallen: vec![
            (arc(7.2, 0.68 * PI, 0.0), 1.7),
            (Vec3::new(-9.4, 4.2, -6.4), 1.6),
            (Vec3::new(10.6, 3.6, 7.5), 1.5),
            (arc(-8.0, 0.3 * PI, 0.0), 1.3),
            (Vec3::new(HALF_X, SPRING + 2.9, 2.6), 1.2),
            (Vec3::new(4.0, LANTERN_EAVES, 1.2), 1.0),
        ],
    };

    plinth(g, shared);
    let mut frame = Batch::new();
    let mut trim = Batch::new();
    glasshouse_iron::frame(g, &gaps, &mut frame, &mut trim);
    glasshouse_iron::ornament(g, &mut trim);
    glasshouse_iron::wreckage(g, &gaps, &mut trim);
    add_batch(scene, frame, iron, "greenhouse-frame", true);
    // The lighter ironwork has lost more of its paint.
    let worn = iron.with_color_hex(0xa0a88e);
    add_batch(scene, trim, worn, "greenhouse-trim", false);
    glasshouse_iron::tower(g, &mut shared.steel);
    if let Some(c) = arrival {
        let q = c.at - g;
        let normal = Vec3::new(0.0, (q.y - SPRING) / (RISE * RISE), q.z / (NAVE * NAVE))
            .normalize_or(Vec3::Y);
        collar::flashing(&mut shared.steel, &c, normal, 0.3);
        collar::flange(&mut shared.steel, &c, 0.5, 0.2);
    }
    if let Some(c) = departure {
        collar::flange(&mut shared.steel, &c, 0.12, 0.16);
    }

    // The flood inside, dark and still.
    let water = StandardMaterial::new([0.03, 0.045, 0.035], 0.0, 0.08);
    scene.add(
        Mesh::new(
            Geometry::custom(crate::assets::uv::plane_m(
                2.0 * HALF_X - 0.3,
                2.0 * HALF_Z - 0.3,
            )),
            water,
        )
        .with_name("greenhouse-flood")
        .with_position(g + Vec3::Y * 0.55)
        .with_cast_shadow(false),
    );

    let panes = ctx.texture(scene, "ext_glazing_albedo.png", TexKind::Color)?;
    let material = old_glass(
        hour,
        panes,
        OldGlass {
            tile: [1.0 / SHEET, 1.0 / SHEET],
            glint: 0.5,
            tint: [0.82, 0.86, 0.8],
            glow: 0.7,
            ..OldGlass::default()
        },
    );
    let mut glass = Glazing {
        g,
        gaps: &gaps,
        batch: Batch::new(),
    };
    long_glass(&mut glass);
    gable_glass(&mut glass);
    upper_glass(&mut glass);
    for mesh in glass.batch.finish() {
        add_glass(scene, None, mesh, &material, "greenhouse-glass");
    }
    growth(g, &gaps, &mut shared.ivy);
    Ok(())
}
