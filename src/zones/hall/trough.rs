//! The nine slides as far as the hall has them: a collar in the wall, the bore behind it, and a
//! moulded trough that runs out to two steps. All nine came from one mould, but each slide's own
//! colour runs three metres into the hill before the yellow of the rides begins at a joint, and
//! what has been mended since was mended with whatever was there.

use std::f32::consts::{FRAC_PI_2, PI};

use relic::core::lathe_mesh;
use relic::prelude::*;

use super::geo::{Frame, Point, Sheets, frames, lying, smooth, tube};
use super::paint::Paint;
use super::{BACK, MOUTH_HEIGHT, fixings, mouth};
use crate::interact::kit::Parts;
use crate::route::MOUTHS;
use crate::zone::Collider;

/// Inner radius of a bore.
pub(super) const BORE: f32 = 0.85;
/// Where the collar ends and the trough begins, and where the trough ends.
pub(super) const LIP: f32 = -7.95;
pub(super) const END: f32 = -3.2;
/// Top and front of the step.
pub(super) const STEP_TOP: f32 = 0.15;
pub(super) const STEP_FRONT: f32 = -2.72;
/// Where two mouldings are bolted together.
pub(super) const JOINTS: [f32; 2] = [-6.4, -4.78];
/// How far in from the mouth a slide's own colour runs, and how far the yellow after it: as far as
/// the hall has anything. The rides line the tube from the joint on.
pub(super) const OWN: f32 = 3.0;
const YELLOW: f32 = 1.1;
/// The slide whose middle length is a spare off another one, and which slide's that was.
pub(super) const MENDED: (usize, usize) = (2, 5);
/// The slide that has lost a panel of its skirt, on its left side, and between where.
pub(super) const OPENED: usize = 5;
pub(super) const OPENING: (f32, f32) = (-6.15, -5.0);
/// The columns of a skirt's sheet that belong to such a panel.
const PANEL: std::ops::Range<usize> = 10..13;

/// The shape of the trough across the slide at one place along it.
#[derive(Clone, Copy, Debug)]
pub(super) struct Section {
    /// Half the inner width at the rim.
    pub half: f32,
    /// Height of the rim.
    pub rim: f32,
    /// Height of the bottom.
    pub floor: f32,
    /// Radius of the corners between wall and bottom.
    pub round: f32,
}

/// The trough at `z`: half the bore at the collar, a wide tub at the steps.
pub(super) fn section(z: f32) -> Section {
    let t = ((z - LIP) / (END - LIP)).clamp(0.0, 1.0);
    let mix = |a: f32, b: f32, k: f32| a + (b - a) * k;
    let half = mix(BORE, 0.6, smooth(0.04, 0.7, t)) + 0.1 * smooth(0.84, 1.0, t);
    let rim = mix(MOUTH_HEIGHT, 0.66, smooth(0.02, 0.62, t)) - 0.04 * smooth(0.84, 1.0, t);
    let floor = mix(MOUTH_HEIGHT - BORE, 0.3, t);
    let round = mix(BORE, 0.2, smooth(0.0, 0.6, t))
        .min(rim - floor)
        .min(half);
    Section {
        half,
        rim,
        floor,
        round,
    }
}

impl Section {
    /// Points of the inside from the left rim down, across and up to the right rim, each with
    /// the distance from the middle of the bottom along the skin.
    pub fn inside(&self) -> Vec<(Vec2, f32)> {
        let shoulder = self.floor + self.round;
        let flat = self.half - self.round;
        let mut side = Vec::with_capacity(16);
        for k in 0..3 {
            side.push((
                Vec2::new(flat * k as f32 / 3.0, self.floor),
                flat * k as f32 / 3.0,
            ));
        }
        for k in 0..=8 {
            let a = k as f32 / 8.0 * FRAC_PI_2;
            let p = Vec2::new(flat + self.round * a.sin(), shoulder - self.round * a.cos());
            side.push((p, flat + self.round * a));
        }
        for k in 1..=4 {
            let rise = (self.rim - shoulder) * k as f32 / 4.0;
            let s = flat + self.round * FRAC_PI_2 + rise;
            side.push((Vec2::new(self.half, shoulder + rise), s));
        }
        let left = side
            .iter()
            .skip(1)
            .rev()
            .map(|(p, s)| (Vec2::new(-p.x, p.y), -s));
        left.chain(side.iter().copied()).collect()
    }

    /// Points of the outside from the right rim over its rolled edge and down to the floor,
    /// each with the distance along the skin.
    fn outside(&self) -> Vec<(Vec2, f32)> {
        let mut points = Vec::with_capacity(16);
        let roll = 0.034;
        for k in 0..=6 {
            let a = PI * (1.0 - k as f32 / 6.0);
            points.push(Vec2::new(
                self.half + roll + roll * a.cos(),
                self.rim + roll * a.sin(),
            ));
        }
        let out = self.half + 2.0 * roll;
        for (x, y) in [(0.0, -0.05), (-0.012, -0.058), (-0.014, -0.075)] {
            points.push(Vec2::new(out + x, self.rim + y));
        }
        // The skirt flares to a bolted foot.
        let top = self.rim - 0.075;
        for k in 1..=4 {
            let t = k as f32 / 4.0;
            points.push(Vec2::new(out - 0.014 + 0.05 * t, top + (0.055 - top) * t));
        }
        points.push(Vec2::new(out + 0.045, 0.034));
        points.push(Vec2::new(out + 0.1, 0.026));
        points.push(Vec2::new(out + 0.104, 0.0));
        let mut run = 0.0;
        let mut last = points[0];
        points
            .into_iter()
            .map(|p| {
                run += (p - last).length();
                last = p;
                (p, run)
            })
            .collect()
    }
}

/// The skin of a trough at `z`, `s` metres from the middle of its bottom, for a slide at `x = 0`:
/// the point across and up, and the way out of the skin.
pub(super) fn skin(z: f32, s: f32) -> (Vec2, Vec2) {
    let shape = section(z);
    let flat = shape.half - shape.round;
    let bent = s.abs() - flat;
    let angle = (bent / shape.round.max(1e-3)).clamp(0.0, FRAC_PI_2);
    let wall = (bent - shape.round * FRAC_PI_2).max(0.0);
    let shoulder = shape.floor + shape.round;
    let at = if bent <= 0.0 {
        Vec2::new(s.abs(), shape.floor)
    } else {
        Vec2::new(
            flat + shape.round * angle.sin(),
            shoulder - shape.round * angle.cos() + wall,
        )
    };
    let side = if s < 0.0 { -1.0 } else { 1.0 };
    (
        Vec2::new(at.x * side, at.y),
        Vec2::new(-angle.sin() * side, angle.cos()),
    )
}

/// Stations along the trough between `from` and `to`, both included.
fn stations(from: f32, to: f32) -> Vec<f32> {
    let count = ((to - from) / 0.18).ceil().max(1.0) as usize;
    (0..=count)
        .map(|k| from + (to - from) * k as f32 / count as f32)
        .collect()
}

/// The inside of the trough at `x` between two stations, as a sheet lifted `lift` off the skin.
pub(super) fn basin(x: f32, (from, to): (f32, f32), lift: f32) -> Vec<Vec<Point>> {
    stations(from, to)
        .into_iter()
        .map(|z| {
            let shape = section(z);
            let shape = Section {
                half: shape.half - lift,
                floor: shape.floor + lift,
                ..shape
            };
            shape
                .inside()
                .into_iter()
                .map(|(p, s)| {
                    // Each slide shows another stretch of the same wear.
                    let uv = Vec2::new((z - LIP) / 5.0 + x * 0.137, 0.5 + s / WRAP);
                    (Vec3::new(x + p.x, p.y, z), uv)
                })
                .collect()
        })
        .collect()
}

/// The place along slide `index`, and the metres from the middle of its bottom, that show the point
/// `(u, v)` of its skin.
pub(super) fn station(index: usize, u: f32, v: f32) -> (f32, f32) {
    let t = (u - mouth(index).x * 0.137).rem_euclid(1.0);
    (LIP + 5.0 * t, (v - 0.5) * WRAP)
}

/// Metres of skin to one turn of the wear map: half way round the bore, so that it closes there.
const WRAP: f32 = PI * BORE;

/// The first metres of bore `index`, under the same wear as its trough.
pub(super) fn throat(index: usize) -> Vec<Vec<Point>> {
    let m = mouth(index);
    let line = frames(&bore_line(index, 0.0, OWN + 0.06, 9), Vec3::Y);
    let mut rows = tube(&line, BORE, 40, Vec2::ONE);
    // It slopes, and its collar stands upright: cut its first ring level with the collar.
    for (at, uv) in rows.iter_mut().filter_map(|row| row.first_mut()) {
        let over = at.z - m.z;
        *at += WAY * over;
        uv.x += over;
    }
    for (_, uv) in rows.iter_mut().flatten() {
        *uv = Vec2::new(
            (m.z - LIP - uv.x) / 5.0 + m.x * 0.137,
            0.5 + (0.5 - uv.y) * 2.0,
        );
    }
    rows
}

/// The way down the outside at one station as a picture of it goes: `0` at the rim, `1` at the foot.
fn down(points: Vec<(Vec2, f32)>, z: f32) -> Vec<(Vec2, Vec2)> {
    let whole = points.last().map_or(1.0, |(_, run)| *run);
    let uv = |run: f32| Vec2::new(z * 0.5, run / whole);
    points.into_iter().map(|(p, run)| (p, uv(run))).collect()
}

/// One side of the skirt at `x` between two stations, as a sheet moved `off` outwards.
pub(super) fn skirt(x: f32, side: f32, (from, to): (f32, f32), off: f32) -> Vec<Vec<Point>> {
    stations(from, to)
        .into_iter()
        .map(|z| {
            down(section(z).outside(), z)
                .into_iter()
                .map(|(p, uv)| (Vec3::new(x + side * (p.x + off), p.y, z), uv))
                .collect()
        })
        .collect()
}

/// The stations between which the parts of slide `index` are its own.
fn own(index: usize) -> &'static [(f32, f32)] {
    if index == MENDED.0 {
        &[(LIP, JOINTS[0]), (JOINTS[1], END)]
    } else {
        &[(LIP, END)]
    }
}

/// The outside of trough `index`: rims, skirts, the end, the belts where its parts are bolted
/// together, the steps and the collar.
fn casing(index: usize) -> Sheets {
    let x = mouth(index).x;
    let mut skin = Sheets::new();
    for side in [-1.0, 1.0] {
        if index == OPENED && side < 0.0 {
            let (a, b) = OPENING;
            for (span, open) in [((LIP, a), false), ((a, b), true), ((b, END), false)] {
                let rows = skirt(x, side, span, 0.0);
                skin.sheet(&rows, false, |_, c| open && PANEL.contains(&c));
            }
        } else {
            for span in own(index) {
                skin.whole(&skirt(x, side, *span, 0.0), side > 0.0);
            }
        }
        for joint in JOINTS {
            // A belt of two flanges face to face, standing proud of the skirt.
            let line = |z: f32, off: f32| -> Vec<Point> {
                down(section(joint).outside(), z)
                    .into_iter()
                    .skip(8)
                    .take(7)
                    .map(|(p, uv)| (Vec3::new(x + side * (p.x + off), p.y, z), uv))
                    .collect()
            };
            let (a, b, off) = (joint - 0.016, joint + 0.016, 0.042);
            for (from, to) in [
                (line(a, -0.01), line(a, off)),
                (line(a, off), line(b, off)),
                (line(b, off), line(b, -0.01)),
            ] {
                skin.whole(&[from, to], side > 0.0);
            }
        }
    }
    // The end: the gap between the inside and the outside, closed.
    let s = section(END);
    let outer = s.half + 0.06;
    let inner = s.inside();
    let end = |p: Vec2| Vec2::new(0.23 + p.x * 0.5, 1.0 - p.y / s.rim);
    let rim: Vec<Point> = inner
        .iter()
        .map(|(p, _)| {
            let side = p.x.signum();
            let shoulder = s.floor + s.round;
            let q = if p.y >= shoulder {
                Vec2::new(side * outer, p.y)
            } else if p.x.abs() > s.half - s.round {
                let a = (p.x.abs() - s.half + s.round).atan2(shoulder - p.y) / FRAC_PI_2;
                if a > 0.5 {
                    Vec2::new(side * outer, shoulder * (a - 0.5) * 2.0)
                } else {
                    let w = s.half - s.round + (outer - s.half + s.round) * a * 2.0;
                    Vec2::new(side * w, 0.0)
                }
            } else {
                Vec2::new(p.x, 0.0)
            };
            (Vec3::new(x + q.x, q.y, END), end(q))
        })
        .collect();
    let lip: Vec<Point> = inner
        .iter()
        .map(|(p, _)| (Vec3::new(x + p.x, p.y, END), end(*p)))
        .collect();
    skin.whole(&[lip.clone(), rim], true);
    // Its lip is rolled, so nobody is cut.
    let bead: Vec<Vec3> = lip.iter().map(|(p, _)| *p - Vec3::Y * 0.012).collect();
    skin.whole(&tube(&frames(&bead, Vec3::Z), 0.026, 10, Vec2::ONE), true);

    // The steps are a separate moulding.
    let mut step = Parts::new();
    let deep = STEP_FRONT - END;
    step.block(
        Vec3::new(1.32, STEP_TOP, deep + 0.02),
        0.03,
        Vec3::new(x, STEP_TOP * 0.5, END + deep * 0.5),
        Quat::IDENTITY,
    );
    let mut step = step.mesh();
    for v in &mut step.vertices {
        let [px, py, pz] = v.pos;
        v.uv = [px * 0.5, 0.97 - py * 1.6 - (pz - END) * 0.3];
    }
    skin.mesh(&step, Mat4::IDENTITY);

    // The collar: a flange on the wall, a barrel, and a rolled lip.
    let profile = [
        (1.13, 0.0),
        (1.13, 0.018),
        (1.122, 0.026),
        (1.0, 0.03),
        (0.982, 0.045),
        (0.974, 0.08),
        (0.966, 0.84),
        (0.972, 0.87),
        (0.986, 0.895),
        (0.986, 0.93),
        (0.966, 0.955),
        (0.925, 0.966),
        (0.885, 0.955),
        (0.862, 0.93),
        (BORE, 0.89),
    ];
    let points: Vec<Vec2> = profile.iter().map(|(r, y)| Vec2::new(*r, *y)).collect();
    let mut collar = lathe_mesh(&points, &LatheOptions::new(56));
    for v in &mut collar.vertices {
        v.uv = [v.uv[0] * 3.0, 0.04 + v.uv[1] * 0.6];
    }
    let at = Vec3::new(x, MOUTH_HEIGHT, BACK);
    skin.mesh(&collar, Mat4::from_rotation_translation(lying(), at));
    skin
}

/// The panel slide [`OPENED`] has lost, where it was.
pub(super) fn panel() -> Sheets {
    let rows: Vec<Vec<Point>> = skirt(mouth(OPENED).x, -1.0, OPENING, 0.0)
        .into_iter()
        .map(|row| row[PANEL.start..=PANEL.end].to_vec())
        .collect();
    let mut sheet = Sheets::new();
    sheet.whole(&rows, false);
    sheet
}

/// What the missing panel shows: the raw glass fibre of the trough's underside and of the skirts'
/// inner faces, between the two bulkheads of that length.
fn raw() -> Sheets {
    let x = mouth(OPENED).x;
    let span = (JOINTS[0], JOINTS[1]);
    let metres = |rows: Vec<Vec<Point>>| -> Vec<Vec<Point>> {
        rows.into_iter()
            .map(|row| {
                row.into_iter()
                    .map(|(p, _)| (p, Vec2::new(p.z, p.x * 0.8 + p.y)))
                    .collect()
            })
            .collect()
    };
    let mut sheet = Sheets::new();
    sheet.whole(&metres(basin(x, span, -0.008)), false);
    for side in [-1.0, 1.0] {
        let (a, b) = OPENING;
        for (span, open) in [((span.0, a), false), ((a, b), true), ((b, span.1), false)] {
            let rows = metres(skirt(x, side, span, -0.006));
            let gap = open && side < 0.0;
            sheet.sheet(&rows, side < 0.0, |_, c| gap && PANEL.contains(&c));
        }
    }
    for (z, flip) in [(span.0 + 0.02, true), (span.1 - 0.02, false)] {
        let top: Vec<Point> = section(z)
            .inside()
            .into_iter()
            .map(|(p, _)| (Vec3::new(x + p.x * 1.1, p.y - 0.01, z), Vec2::new(p.x, p.y)))
            .collect();
        let low = top
            .iter()
            .map(|(p, uv)| (p.with_y(0.0), Vec2::new(uv.x, 0.0)))
            .collect();
        sheet.whole(&[low, top], flip);
    }
    sheet
}

/// The centreline of bore `index` between two distances in from the mouth.
fn bore_line(index: usize, from: f32, to: f32, count: usize) -> Vec<Vec3> {
    let m = mouth(index);
    (0..=count)
        .map(|k| {
            let d = from + (to - from) * k as f32 / count as f32;
            m + WAY * d
        })
        .collect()
}

/// The way every bore goes, for each metre in.
pub(super) const WAY: Vec3 = Vec3::new(0.0, -0.1, -1.0);

/// The length of bore `index` a ride takes over: where its path begins, and where it goes on.
pub(super) fn chute(index: usize) -> Vec<Vec3> {
    bore_line(index, OWN, OWN + 1.0, 1)
}

/// Where a bore goes on when no ride is joined to it: round a bend, into the dark.
fn bend(index: usize) -> Vec<Vec<Point>> {
    const ROUND: f32 = 1.35;
    let from = mouth(index) + WAY * (OWN + YELLOW - 0.02);
    let mut line = vec![from];
    line.extend((1..=10).map(|k| {
        let a = k as f32 / 10.0 * 1.9;
        from + Vec3::new(ROUND * (1.0 - a.cos()), -0.1 * a, -ROUND * a.sin() - 0.12)
    }));
    let all = frames(&line, Vec3::Y);
    tube(&all, BORE, 30, Vec2::new(0.2, 2.0))
}

/// What can be bumped into.
fn solids(x: f32, colliders: &mut Vec<Collider>) {
    let mut block = |x0: f32, x1: f32, y0: f32, y1: f32, z0: f32, z1: f32| {
        colliders.push(Collider::aabb(
            Vec3::new(x + x0, y0, z0),
            Vec3::new(x + x1, y1, z1),
        ));
    };
    const PARTS: usize = 4;
    for k in 0..PARTS {
        let at = |k: f32| LIP + (END - LIP) * k / PARTS as f32;
        let (a, b) = (at(k as f32), at(k as f32 + 1.0));
        let s = section((a + b) * 0.5);
        let a = if k == 0 { BACK - 1.2 } else { a };
        block(-s.half - 0.06, s.half + 0.06, 0.0, s.floor, a, b);
        let a = if k == 0 { LIP } else { a };
        for side in [-1.0, 1.0] {
            let (p, q) = (side * (s.half - 0.01), side * (s.half + 0.11));
            block(p.min(q), p.max(q), 0.0, s.rim + 0.03, a, b);
        }
    }
    block(-0.66, 0.66, 0.0, STEP_TOP, END, STEP_FRONT);
    for side in [-1.0_f32, 1.0] {
        let (p, q) = (side * BORE, side * 1.0);
        block(p.min(q), p.max(q), 0.0, 2.23, BACK - 1.2, LIP);
        let rail = side * 0.82;
        block(
            rail - 0.02,
            rail + 0.02,
            0.0,
            0.97,
            END - 0.66,
            STEP_FRONT + 0.07,
        );
    }
    block(-1.0, 1.0, 2.1, 2.24, BACK - 1.2, LIP);
    block(-1.0, 1.0, 0.0, 2.24, BACK - 1.4, BACK - 1.1);
    // The wall between this mouth and the next, and over it.
    for side in [-1.0_f32, 1.0] {
        let (p, q) = (side, side * 1.52);
        block(p.min(q), p.max(q), -0.5, 4.2, BACK - 0.5, BACK);
    }
    block(-1.0, 1.0, 2.24, 4.2, BACK - 0.5, BACK);
}

/// Builds the nine slides; returns what is too small for a lightmap.
pub(super) fn build(
    scene: &mut Scene,
    paint: &Paint,
    colliders: &mut Vec<Collider>,
) -> Vec<NodeId> {
    let mut bores = Sheets::new();
    for index in 0..MOUTHS {
        let x = mouth(index).x;
        let mut inside = Sheets::new();
        for span in own(index) {
            inside.whole(&basin(x, *span, 0.0), true);
        }
        inside.whole(&throat(index), false);
        inside.spawn(scene, paint.trough(index), TROUGH_NAMES[index]);
        casing(index).spawn(scene, paint.gel(index), CASING_NAMES[index]);
        let line = bore_line(index, OWN + 0.02, OWN + YELLOW, 5);
        let line: Vec<Frame> = frames(&line, Vec3::Y);
        // The bottom of the wear map is its middle, and the bore's is half way round.
        bores.whole(&tube(&line, BORE, 40, Vec2::new(0.2, 2.0)), false);
        let mut round = Sheets::new();
        round.whole(&bend(index), false);
        round.lay(scene, paint.bore(), "bore-bend");
        solids(x, colliders);
    }
    // The spare length in the mended one.
    let (at, span) = (mouth(MENDED.0).x, (JOINTS[0], JOINTS[1]));
    let mut inside = Sheets::new();
    let mut spare = basin(at, span, 0.0);
    for (_, uv) in spare.iter_mut().flatten() {
        uv.x += (mouth(MENDED.1).x - at) * 0.137;
    }
    inside.whole(&spare, true);
    inside.spawn(scene, paint.trough(MENDED.1), MENDED_NAMES[0]);
    let mut outside = Sheets::new();
    for side in [-1.0, 1.0] {
        outside.whole(&skirt(at, side, span, 0.0), side > 0.0);
    }
    outside.spawn(scene, paint.gel(MENDED.1), MENDED_NAMES[1]);
    raw().spawn(scene, paint.fibre, "hall-raw");
    for side in [-1.0, 1.0] {
        let (p, q) = (side * 13.5, side * 14.5);
        colliders.push(Collider::aabb(
            Vec3::new(f32::min(p, q), -0.5, BACK - 0.5),
            Vec3::new(f32::max(p, q), 4.2, BACK),
        ));
    }
    bores.spawn(scene, paint.bore(), "hall-bore");
    let mut small = fixings::fixings(scene, paint);
    small.extend(fixings::ghosts(scene, paint));
    small
}

/// The nodes of each slide's inside and outside, for the goggles to repaint.
pub(super) const TROUGH_NAMES: [&str; MOUTHS] = [
    "trough-1", "trough-2", "trough-3", "trough-4", "trough-5", "trough-6", "trough-7", "trough-8",
    "trough-9",
];
pub(super) const CASING_NAMES: [&str; MOUTHS] = [
    "casing-1", "casing-2", "casing-3", "casing-4", "casing-5", "casing-6", "casing-7", "casing-8",
    "casing-9",
];
/// Inside and outside of the spare length in slide [`MENDED`].
pub(super) const MENDED_NAMES: [&str; 2] = ["trough-spare", "casing-spare"];
