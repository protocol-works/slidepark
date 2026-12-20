//! The last week of work, as it shows on the floor and the walls: mortar that was squeezed out of
//! the joints and swept against the foot of the wall, the chalk line a metre up and the marks that
//! say so, notes from one trade to the next, boots in screed that was still wet, what runs rusty
//! from under the bars, and the line where the water stood when the roof was not on yet.

use std::f32::consts::{FRAC_PI_2, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::kit::{Batch, Rng, fix_winding, sheet};
use super::phases::Side;
use super::pipes::GAPS;
use super::shell::{bank, passage, river, towards};
use super::{BACK_X, FRONT_X, Set, WALL_X, WALL_Z, ground, planks, roof, shell};
use crate::zone::BuildResult;

/// Where everything is in the lower half of [`ground::MARKS`]: left, top, width, height in pixels.
/// `tools/paint_wear.py` draws it there.
pub mod cells {
    pub type Cell = [f32; 4];
    /// These two and the chalk line carry on from one end of the picture to the other.
    pub const JOINT: Cell = [0.0, 0.0, 1024.0, 40.0];
    pub const TIDE: Cell = [0.0, 48.0, 1024.0, 112.0];
    pub const SNAP: Cell = [0.0, 168.0, 1024.0, 16.0];
    pub const WEEP: [Cell; 3] = [
        [0.0, 192.0, 128.0, 320.0],
        [128.0, 192.0, 128.0, 320.0],
        [256.0, 192.0, 128.0, 320.0],
    ];
    pub const RUST: [Cell; 2] = [[384.0, 192.0, 128.0, 256.0], [512.0, 192.0, 128.0, 256.0]];
    pub const SOCKET: [Cell; 2] = [[640.0, 192.0, 64.0, 64.0], [704.0, 192.0, 64.0, 64.0]];
    pub const SHADE: Cell = [650.0, 272.0, 108.0, 164.0];
    pub const RINGS: Cell = [768.0, 192.0, 256.0, 256.0];
    pub const NUMBER: Cell = [0.0, 520.0, 512.0, 72.0];
    pub const OUTSIDE: Cell = [0.0, 600.0, 512.0, 72.0];
    pub const NOT_THIS: Cell = [0.0, 680.0, 512.0, 72.0];
    pub const SKIM: Cell = [520.0, 672.0, 504.0, 80.0];
    pub const LEVEL: Cell = [520.0, 520.0, 256.0, 144.0];
    pub const BOOT: [Cell; 4] = [
        [0.0, 756.0, 128.0, 264.0],
        [128.0, 756.0, 128.0, 264.0],
        [256.0, 756.0, 128.0, 264.0],
        [384.0, 756.0, 128.0, 264.0],
    ];
    pub const GULL: [Cell; 2] = [[512.0, 756.0, 64.0, 64.0], [576.0, 756.0, 64.0, 64.0]];
    pub const FLOAT: Cell = [640.0, 760.0, 384.0, 264.0];
    pub const MORTAR: [Cell; 2] = [[512.0, 828.0, 128.0, 92.0], [512.0, 924.0, 128.0, 92.0]];
}

/// Where the lower half begins.
const HALF: f32 = 1024.0;

/// The place `(u, v)` of `cell`, half a pixel inside its upper and lower end.
fn spot(cell: cells::Cell, u: f32, v: f32) -> [f32; 2] {
    [
        (cell[0] + cell[2] * u) / 1024.0,
        (HALF + cell[1] + 0.5 + (cell[3] - 1.0) * v) / 2048.0,
    ]
}

/// All that lies flat on something, in one picture.
#[derive(Default)]
pub struct Marks(Batch);

impl Marks {
    /// `cell` laid over `[from, to]` along `side` and `[top, bottom]` up it, `off` it; its picture
    /// begins at `u0` and is gone through `times`.
    fn piece(
        &mut self,
        side: Side,
        (from, to): (f32, f32),
        (top, bottom): (f32, f32),
        (cell, u0, times): (cells::Cell, f32, f32),
        off: f32,
    ) {
        // The back and the right-hand wall are read along the axis, the other two against it.
        let back = if matches!(side, Side::Back | Side::Right) {
            1.0
        } else {
            -1.0
        };
        let (middle, half) = ((from + to) * 0.5, (to - from) * 0.5 * back);
        let point = |u: f32, v: f32| {
            (
                side.at(
                    middle + half * (2.0 * u - 1.0),
                    top + (bottom - top) * v,
                    off,
                ),
                spot(cell, u0 + times * u, v),
            )
        };
        self.0
            .add(&towards(sheet(1, 1, point), side.out()), Mat4::IDENTITY);
    }

    /// `cell` with its middle at `(along, up)` of a wall, `wide` metres wide.
    pub fn wall(&mut self, side: Side, at: (f32, f32), wide: f32, cell: cells::Cell, off: f32) {
        let half = Vec2::new(wide, wide * cell[3] / cell[2]) * 0.5;
        let along = (at.0 - half.x, at.0 + half.x);
        self.piece(
            side,
            along,
            (at.1 + half.y, at.1 - half.y),
            (cell, 0.0, 1.0),
            off,
        );
    }

    /// A face a shade darker, from `along.0` to `along.1` and from `up.0` down to `up.1`.
    pub fn shade(&mut self, side: Side, along: (f32, f32), up: (f32, f32), off: f32) {
        self.piece(side, along, up, (cells::SHADE, 0.0, 1.0), off);
    }

    /// The same upside down.
    pub fn over(&mut self, side: Side, at: (f32, f32), wide: f32, cell: cells::Cell, off: f32) {
        let half = Vec2::new(wide, wide * cell[3] / cell[2]) * 0.5;
        let along = (at.0 - half.x, at.0 + half.x);
        self.piece(
            side,
            along,
            (at.1 - half.y, at.1 + half.y),
            (cell, 1.0, -1.0),
            off,
        );
    }

    /// `cell` hanging down from `(along, up)`.
    pub fn hang(&mut self, side: Side, at: (f32, f32), wide: f32, cell: cells::Cell, off: f32) {
        let high = wide * cell[3] / cell[2];
        self.wall(side, (at.0, at.1 - high * 0.5), wide, cell, off);
    }

    /// A strip that carries on from one end to the other, its top at `top`.
    pub fn strip(&mut self, side: Side, along: (f32, f32), top: f32, cell: cells::Cell, off: f32) {
        let (wide, high) = if cell == cells::TIDE {
            (3.2, 0.35)
        } else {
            (2.4, 2.4 * cell[3] / 1024.0)
        };
        let begins = (along.0 * 0.37 + top * 1.7).fract();
        let times = (along.1 - along.0) / wide;
        self.piece(side, along, (top, top - high), (cell, begins, times), off);
    }

    /// `cell` on the floor at `(x, z)`, its top pointing along `-Z` turned by `yaw`.
    fn floor(&mut self, at: (f32, f32), yaw: f32, wide: f32, cell: cells::Cell) {
        let size = (wide, wide * cell[3] / cell[2]);
        let [left, top, across, down] = cell;
        ground::lay(&mut self.0, [left, HALF + top, across, down], at, yaw, size);
    }
}

/// Puts all of it there, and the planks of the back wall with it.
pub fn build(set: &mut Set<'_, '_>) -> BuildResult<()> {
    let mut marks = Marks::default();
    planks::build(set, &mut marks)?;
    water_line(&mut marks);
    setting_out(&mut marks);
    boots(&mut marks);
    floor(&mut marks);
    rust(&mut marks);
    let look = ground::layer(set, ground::MARKS)?;
    set.trim(marks.0, look, "week-marks");
    let mut mortar = Batch::new();
    squeezed(&mut mortar);
    swept(&mut mortar);
    set.trim(mortar, set.stuff.matt(0x8b8376), "mortar");
    Ok(())
}

/// The stretches of block wall that stand free, from pier to pier, as far along as anybody sees
/// them: not the panels of the tubes, and not where the planks are.
fn blocks() -> Vec<(Side, (f32, f32))> {
    let mut all = Vec::new();
    for (side, tube) in [(Side::Back, BACK_X), (Side::Front, FRONT_X)] {
        let mut ends = vec![
            (-WALL_X, -9.6),
            (-9.2, 0.7),
            (1.1, 5.7),
            (6.1, 10.7),
            (11.1, WALL_X),
        ];
        if side == Side::Back {
            ends.retain(|bay| !planks::BAYS.contains(bay));
        }
        ends[1].0 = tube + 1.27;
        all.push((side, (-9.2, tube - 1.27)));
        all.extend(ends.into_iter().map(|bay| (side, bay)));
    }
    let rows = [-WALL_Z, -8.0, -4.0, 0.0, 4.0, 8.0, WALL_Z];
    debug_assert_eq!(rows[1..6], roof::BEAMS);
    for side in [Side::Left, Side::Right] {
        for pair in rows.windows(2) {
            let trim = |z: f32, by: f32| if z.abs() < WALL_Z { z + by } else { z };
            all.push((side, (trim(pair[0], 0.2), trim(pair[1], -0.2))));
        }
    }
    all
}

/// How high water once stood in the hall, for long enough to leave a line.
const STOOD: f32 = 0.29;

/// Round the whole hall at one height: over blocks, planks and piers.
fn water_line(marks: &mut Marks) {
    let top = STOOD + 0.35 * 20.0 / 112.0;
    for (side, bay) in blocks() {
        marks.strip(side, bay, top, cells::TIDE, 0.0046);
    }
    for bay in planks::BAYS {
        marks.strip(Side::Back, bay, top, cells::TIDE, 0.0200);
    }
    // The faces of the piers, and what is seen of their sides.
    let mut pier = |side: Side, at: f32, half: f32, proud: f32| {
        let ends = (at - half, at + half);
        marks.strip(side, ends, top, cells::TIDE, proud + 0.0015);
        for s in [-1.0_f32, 1.0] {
            let point = |u: f32, v: f32| {
                let p = side.at(at + s * (half + 0.0015), top - 0.35 * v, proud * u);
                let x = at + proud * u;
                (p, spot(cells::TIDE, x / 3.2, v))
            };
            let out = (side.at(s, 0.0, 0.0) - side.at(0.0, 0.0, 0.0)).normalize();
            marks
                .0
                .add(&towards(sheet(1, 1, point), out), Mat4::IDENTITY);
        }
    };
    for x in [-9.4_f32, 0.9, 5.9, 10.9] {
        pier(Side::Back, x, 0.20, 0.18);
        pier(Side::Front, x, 0.20, 0.18);
    }
    for z in roof::BEAMS {
        pier(Side::Left, z, 0.20, 0.26);
        pier(Side::Right, z, 0.20, 0.26);
    }
}

/// The chalk line a metre over the floor, the marks that say what it is, and a word or two for
/// whoever comes next.
fn setting_out(marks: &mut Marks) {
    const METRE: f32 = 1.0;
    for (side, (from, to)) in blocks() {
        let quiet = match side {
            Side::Back => to < -5.0 || from > 11.0,
            Side::Front => from < -9.0,
            // Rockwork and the toy corner stand there.
            Side::Right => from < -0.3,
            Side::Left => false,
        };
        if !quiet {
            // It was held at two nails a little way in, and hangs through by nothing.
            let ends = (from + 0.06, to - 0.11);
            marks.strip(side, ends, METRE + 0.018, cells::SNAP, 0.0050);
        }
    }
    // The line of the mark is 109 of 144 down its picture.
    let high = 0.40 * 144.0 / 256.0;
    let up = METRE + high * (109.0 / 144.0 - 0.5);
    for (side, along) in [
        (Side::Back, -4.75),
        (Side::Left, -5.2),
        (Side::Left, 5.0),
        (Side::Front, 2.4),
        (Side::Right, 9.6),
    ] {
        marks.wall(side, (along, up), 0.40, cells::LEVEL, 0.0054);
    }
    marks.wall(Side::Back, (-3.75, 2.05), 1.05, cells::NOT_THIS, 0.0052);
    marks.wall(Side::Right, (2.3, 1.92), 0.95, cells::SKIM, 0.0170);
}

/// The point `t` of the way along the line through `points`.
fn on_way(points: &[(f32, f32)], t: f32) -> (Vec2, Vec2) {
    let f = t.clamp(0.0, 1.0) * (points.len() - 1) as f32;
    let i = (f as usize).min(points.len() - 2);
    let (a, b) = (Vec2::from(points[i]), Vec2::from(points[i + 1]));
    (a.lerp(b, f - i as f32), (b - a).normalize_or(Vec2::X))
}

/// Who walked over it before it had set: somebody in boots, twice, and a gull.
fn boots(marks: &mut Marks) {
    let mut rng = Rng::new(88);
    let walks: [(&[(f32, f32)], usize); 2] = [
        (&[(5.9, -5.2), (5.2, -7.4), (4.3, -9.0), (2.2, -10.0)], 11),
        (&[(-1.6, 9.9), (-0.2, 7.2), (-0.6, 5.0)], 9),
    ];
    for (walk, steps) in walks {
        for k in 0..steps {
            let (p, way) = on_way(walk, (k as f32 + rng.range(0.4, 0.6)) / steps as f32);
            let left = k % 2 == 0;
            let off = Vec2::new(-way.y, way.x) * if left { -0.10 } else { 0.10 };
            let yaw = (-way.x).atan2(-way.y) + if left { 0.10 } else { -0.10 } + rng.jitter(0.06);
            let cell = cells::BOOT[k % 4];
            marks.floor((p.x + off.x, p.y + off.y), yaw, 0.142, cell);
        }
    }
    // It came down by the edge of the channel, looked about, and left.
    let path = [(1.2, 9.4), (0.5, 8.4), (-0.7, 8.0), (-1.3, 8.9)];
    for k in 0..26 {
        let (p, way) = on_way(&path, k as f32 / 25.0);
        let side = if k % 2 == 0 { -0.035 } else { 0.035 };
        let off = Vec2::new(-way.y, way.x) * side;
        let yaw = (-way.x).atan2(-way.y) + rng.jitter(0.25);
        marks.floor((p.x + off.x, p.y + off.y), yaw, 0.085, cells::GULL[k % 2]);
    }
}

/// Whether there is floor at `(x, z)` with `room` about it.
fn dry(x: f32, z: f32, room: f32) -> bool {
    let (middle, slope) = river(x);
    let half = (shell::HALF + 0.3) * slope.hypot(1.0);
    (z - middle).abs() > half + room
        && x.abs() < WALL_X - room * 0.5
        && z.abs() < WALL_Z - room * 0.5
}

/// The strokes of the float, what stood about on it, and what fell on it.
fn floor(marks: &mut Marks) {
    let mut rng = Rng::new(27);
    let mut laid = 0;
    while laid < 26 {
        let at = (rng.jitter(WALL_X - 1.0), rng.jitter(WALL_Z - 1.0));
        if dry(at.0, at.1, 1.0) {
            marks.floor(at, rng.range(0.0, TAU), rng.range(1.5, 2.0), cells::FLOAT);
            laid += 1;
        }
    }
    for (x, z, yaw) in [
        (6.9, -9.9, 0.3),
        (-11.6, 6.1, 1.9),
        (2.6, 10.6, 2.7),
        (11.9, 8.9, 4.1),
        (-12.6, -5.8, 5.2),
    ] {
        marks.floor((x, z), yaw, 0.60, cells::RINGS);
    }
    for k in 0..70 {
        // Most of it at the foot of a wall, where they laid the blocks.
        let (x, z) = match k % 5 {
            0 => (rng.jitter(WALL_X - 0.6), -WALL_Z + rng.range(0.12, 0.8)),
            1 => (rng.jitter(WALL_X - 0.6), WALL_Z - rng.range(0.12, 0.8)),
            2 => (-WALL_X + rng.range(0.12, 0.8), rng.jitter(WALL_Z - 0.6)),
            3 => (WALL_X - rng.range(0.12, 0.8), rng.jitter(WALL_Z - 0.6)),
            _ => (rng.jitter(WALL_X - 1.0), rng.jitter(WALL_Z - 1.0)),
        };
        // Nothing near a gap: each of them has to look like the next.
        let gap = GAPS.iter().any(|g| (g - x).abs() < 0.95) && z < -WALL_Z + 1.4;
        if dry(x, z, 0.2) && !gap {
            let cell = cells::MORTAR[k % 2];
            marks.floor((x, z), rng.range(0.0, TAU), rng.range(0.14, 0.30), cell);
        }
    }
}

/// From under the bars along the channel, over the edge of the kerb and down its side.
fn rust(marks: &mut Marks) {
    let mut rng = Rng::new(5);
    let mut x = -WALL_X + 0.35;
    let mut k = 0_usize;
    while x < WALL_X {
        for side in [-1.0_f32, 1.0] {
            k += 1;
            if passage(x) || rng.unit() < 0.25 {
                continue;
            }
            let (_, _, across) = bank(x, 0.0);
            let out = across * side;
            let edge = shell::HALF + 0.27;
            let top = |off: f32| bank(x, side * off).0.with_y(shell::RIM + 0.0025);
            let along = Vec3::Y.cross(out);
            let (wide, cell) = (rng.range(0.10, 0.17), cells::RUST[k % 2]);
            let (from, over) = (top(edge - 0.11), top(edge - 0.004));
            let down = shell::RIM * rng.range(0.6, 0.95);
            // One picture over both: its first third on the top, the rest down the side.
            for (a, b, v0, v1, way) in [
                (from, over, 0.0, 0.36, Vec3::Y),
                (
                    over + out * 0.0065,
                    over + out * 0.0065 - Vec3::Y * down,
                    0.36,
                    1.0,
                    out,
                ),
            ] {
                let point = |u: f32, v: f32| {
                    let p = a.lerp(b, v) + along * ((u - 0.5) * wide);
                    let t = v0 + (v1 - v0) * v;
                    (p, spot(cell, u, t))
                };
                marks
                    .0
                    .add(&towards(sheet(1, 1, point), way), Mat4::IDENTITY);
            }
        }
        x += 0.30;
    }
}

/// How far apart the bed joints of the blocks are.
const COURSE: f32 = 0.2;

/// A lip of mortar that came out of a joint and was never struck off: `half` wide and high, `deep`
/// thick, its thickest part above its middle.
fn lip(batch: &mut Batch, at: Vec3, out: Vec3, half: Vec2, deep: f32, seed: f32) {
    const ROUND: usize = 7;
    const RINGS: [(f32, f32); 2] = [(1.0, 0.0), (0.62, 0.86)];
    let along = Vec3::Y.cross(out);
    let place = |ring: usize, k: usize| {
        let (r, d) = RINGS[ring];
        let a = k as f32 / ROUND as f32 * TAU;
        let rag = 1.0 + 0.26 * (a * 2.0 + seed).sin() + 0.16 * (a * 3.0 + seed * 2.3).sin();
        let p = Vec2::new(a.cos() * half.x, a.sin() * half.y) * r * rag;
        at + along * p.x + Vec3::Y * (p.y + (1.0 - r) * half.y * 0.35) + out * (deep * d + 0.0005)
    };
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut add = |p: Vec3, n: Vec3| {
        let uv = [p.dot(along) + seed, 0.2 - p.y];
        mesh.vertices.push(Vertex::new(
            p.to_array(),
            n.normalize_or(out).to_array(),
            uv,
        ));
    };
    for (ring, lean) in [(0, 0.35), (1, 1.2)] {
        for k in 0..ROUND {
            let p = place(ring, k);
            let flat = p - at - out * (p - at).dot(out);
            add(p, flat.normalize_or_zero() + out * lean);
        }
    }
    add(at + Vec3::Y * half.y * 0.3 + out * (deep * 1.04), out);
    for k in 0..ROUND {
        let [a, b] = [k, (k + 1) % ROUND].map(|k| k as u16);
        let (c, d) = (a + ROUND as u16, b + ROUND as u16);
        mesh.indices
            .extend([a, b, c, b, d, c, c, d, 2 * ROUND as u16]);
    }
    fix_winding(&mut mesh);
    batch.add(&mesh, Mat4::IDENTITY);
}

/// Mortar that came out of the bed joints, here and there in groups as one man's work leaves it.
fn squeezed(batch: &mut Batch) {
    let mut rng = Rng::new(61);
    for (side, (from, to)) in blocks() {
        for _ in 0..((to - from) * 1.3) as usize {
            let course = 1 + (rng.unit().powf(1.3) * 14.0) as usize;
            let s = rng.range(from + 0.1, to - 0.1);
            let y = course as f32 * COURSE;
            // Not where a gap of the run is looked at: they are all the same.
            let gap = side == Side::Back && GAPS.iter().any(|g| (g - s).abs() < 0.85);
            if gap || (y - 3.28).abs() < 0.2 {
                continue;
            }
            let half = Vec2::new(rng.range(0.018, 0.075), rng.range(0.007, 0.017));
            let at = side.at(s, y - half.y * 0.45, 0.0);
            let deep = rng.range(0.007, 0.017);
            lip(batch, at, side.out(), half, deep, rng.range(0.0, 6.0));
            if rng.unit() < 0.4 {
                // And what dropped off it and stuck further down.
                let small = Vec2::splat(rng.range(0.005, 0.013));
                let at = side.at(s + rng.jitter(0.06), y - rng.range(0.05, 0.30), 0.0);
                lip(batch, at, side.out(), small, 0.006, rng.range(0.0, 6.0));
            }
        }
    }
}

/// What fell and was swept against the wall: a low bank that comes and goes along its foot.
fn swept(batch: &mut Batch) {
    const STEP: f32 = 0.125;
    for (side, (from, to)) in blocks() {
        let phase = match side {
            Side::Back => 0.0_f32,
            Side::Right => 11.0,
            Side::Front => 23.0,
            Side::Left => 37.0,
        };
        let count = ((to - from) / STEP).ceil().max(1.0) as u32;
        let size = |s: f32| {
            let w = |f: f32, p: f32| ((s + phase) * f + p).sin();
            let broad = (0.5 + 0.34 * w(0.9, 0.4) + 0.28 * w(2.3, 1.9)).max(0.0);
            let crumbs = 1.0 + 0.30 * w(17.0, 0.6) + 0.24 * w(41.0, 2.2) + 0.16 * w(73.0, 0.1);
            ((0.006 + 0.040 * broad) * crumbs).max(0.003)
        };
        let shape = |u: f32, v: f32| {
            let s = from + (to - from) * u;
            let r = size(s);
            let a = v * FRAC_PI_2;
            // Steep at the wall and flat at its foot.
            let (out, up) = (1.5 * r * (1.0 - a.cos()), 0.95 * r * (1.0 - a.sin()));
            (side.at(s, up + 0.0012, out + 0.0005), [s, v * r * 2.0])
        };
        let way = side.out() + Vec3::Y;
        batch.add(&towards(sheet(count, 2, shape), way), Mat4::IDENTITY);
    }
}
