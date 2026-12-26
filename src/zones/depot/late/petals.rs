//! The petals of lead and glass that grow all over the shed: up the piers between the windows, under the eaves, round the mouth of the slide at the far end, and out of the
//! flags on their strings. All of it is one list, for one mesh.
//!
//! They come from two sides: gold and rose from the doors, and a little later blue and green from the far
//! end. Within a quarter of a minute there are some wherever one looks, and for half a minute there are more.

use relic::core::math::hash;
use relic::prelude::*;

use super::super::{HALF_L, HALF_W, props, tram};
use super::bunting::Flag;
use super::state::{LIFT, ease};
use crate::interact::kit::Parts;

/// How much longer than wide they are.
pub const SLIM: f32 = 1.75;
/// How far into the shed the farthest of them hang that are over everybody's head, from the nearest on: they are no
/// paper on the walls.
const DEEP: f32 = 2.5;
const OVERHEAD: f32 = 3.9;
/// Those round the mouth of the slide: how far out, how wide, and their colour.
const SLIDE: [(f32, f32, f32); 4] = [
    (1.02, 0.36, 1.12),
    (1.42, 0.48, 1.00),
    (1.98, 0.62, 0.86),
    (2.72, 0.78, 1.16),
];
/// How fast they spread along the shed, in metres a second, and when they set out from the doors and from the
/// far end.
const SPREADS: f32 = 2.7;
const SETS_OUT: (f32, f32) = (4.6, 5.4);
/// Seconds one takes to open.
const OPENS: f32 = 2.8;

/// One petal: where it is hinged, and how.
#[derive(Clone, Copy, Debug)]
pub struct Petal {
    /// Its lower tip.
    root: Vec3,
    /// The way it stands when it does not lean, and the way it leans to.
    into: Vec3,
    out: Vec3,
    across: Vec3,
    lean: f32,
    wide: f32,
    /// Seconds after the car let go when it begins to open.
    from: f32,
    /// Where in a breath it is.
    breath: f32,
    /// Its colour round the wheel, and how much light it lets through.
    pub hue: f32,
    pub clear: f32,
}

impl Petal {
    /// Where it is `t` seconds after the car let go: folded, and then open. Open it goes on breathing.
    pub fn at(&self, t: f32) -> Mat4 {
        let k = ease((t - self.from) / OPENS);
        let breath = 0.07 * (t * 0.55 + self.breath).sin();
        let lean = self.lean * k - 0.9 * (1.0 - k) + breath * k;
        let up = self.into * lean.cos() + self.out * lean.sin();
        let size = self.wide * k.max(1e-3);
        let long = size * SLIM;
        // The glass bulges away from what it grows on.
        let face = self.across.cross(up);
        let (face, across) = if face.dot(self.out) > 0.0 {
            (-face, -self.across)
        } else {
            (face, self.across)
        };
        Mat4::from_cols(
            (across * size).extend(0.0),
            (up * long).extend(0.0),
            (face * size).extend(0.0),
            (self.root + up * long * 0.5).extend(1.0),
        )
    }

    /// Which way it goes when the car leaves, `1.0` for up: with the roof and the strings, if it is higher than the
    /// car, which it would come down through, or down with the walls.
    pub fn goes(&self) -> f32 {
        // Those round the slide stay together.
        let over = self.root.y > tram::CROWN + LIFT && self.root.z < HALF_L - 1.0;
        if over { 1.0 } else { -1.0 }
    }

    /// One whose middle is at `middle` when it is open.
    fn round(middle: Vec3, (into, out): (Vec3, Vec3), lean: f32, wide: f32) -> Self {
        let way = into * lean.cos() + out * lean.sin();
        Self {
            root: middle - way * wide * SLIM * 0.5,
            into,
            out,
            across: into.cross(out),
            lean,
            wide,
            from: 0.0,
            breath: middle.y * 0.35 + middle.z * 0.2,
            hue: 0.0,
            clear: 1.0,
        }
    }

    fn opens(mut self, from: f32) -> Self {
        self.from = from;
        self
    }

    /// Every so many there is a green one among them, as in any window with leaves in it.
    fn coloured(mut self, hue: f32, clear: f32, own: f32) -> Self {
        self.hue = if own > 0.87 { 0.22 } else { hue + 0.05 * (own - 0.5) };
        self.clear = clear;
        self
    }
}

/// Seconds until they have got to `z` along the shed.
fn reaches(z: f32) -> f32 {
    let near = SETS_OUT.0 + (z + HALF_L) / SPREADS;
    let far = SETS_OUT.1 + (HALF_L - z) / SPREADS;
    near.min(far)
}

/// How far `z` is down the shed, from `0.0` at the doors.
fn along(z: f32) -> f32 {
    ((z + HALF_L) / (HALF_L * 2.0)).clamp(0.0, 1.0)
}

/// Those that climb the piers between the windows, in pairs, like the leaves of a fern.
fn piers(all: &mut Vec<Petal>) {
    const PAIRS: usize = 8;
    for (nth, side) in (0..7).flat_map(|k| [(k, -1.0_f32), (k, 1.0)]) {
        let z = -15.0 + 5.0 * nth as f32;
        // The corner of the office is there.
        if side > 0.0 && z > 9.0 {
            continue;
        }
        for k in 0..PAIRS * 2 {
            let (level, way) = ((k / 2) as f32, if k % 2 == 0 { -1.0 } else { 1.0 });
            let own = hash((k + nth * 53) as i32, 300 + side as i32);
            let high = level / (PAIRS - 1) as f32;
            let out = Vec3::new(0.0, 0.80, way * 0.60);
            let y = 2.05 + 0.60 * level;
            let deep = if y > OVERHEAD { DEEP * 0.6 * own } else { 0.5 * own * own };
            let middle = Vec3::new(side * (HALF_W - 0.36 - deep), y, z + way * 0.19);
            let hue = 0.24 - 0.14 * along(z) + 0.10 * high * (1.0 - along(z));
            all.push(
                Petal::round(middle, (Vec3::X * -side, out), 1.12, 0.50 - 0.15 * high)
                    .opens(reaches(z) + 6.0 + 0.75 * level + 0.5 * own)
                    .coloured(hue, 0.62, 0.8 * own),
            );
        }
    }
}

/// A row under the eaves, like a fringe.
fn eaves(all: &mut Vec<Petal>) {
    for (row, (high, lean, wide)) in [(7.30_f32, 0.80_f32, 0.58_f32)].into_iter().enumerate() {
        let count = ((HALF_L * 2.0 - 0.8) / (wide * 0.95)) as usize;
        for k in 0..count * 2 {
            let (nth, side) = (k / 2, if k % 2 == 0 { -1.0_f32 } else { 1.0 });
            let own = hash(k as i32, row as i32 + 410);
            let shift = if row == 0 { 0.5 } else { 0.0 };
            let z = -HALF_L + 0.4 + (nth as f32 + shift) * wide * 0.95;
            let middle = Vec3::new(side * (HALF_W - 0.34 - DEEP * own), high, z);
            all.push(
                Petal::round(middle, (Vec3::X * -side, Vec3::NEG_Y), lean, wide)
                    .opens(reaches(z) + 9.0 + 4.0 * row as f32 + 0.9 * own)
                    .coloured(0.38 + 0.46 * along(z) + 0.12 * row as f32, 0.60, own),
            );
        }
    }
}

/// Those round the place where the slide comes through the far wall.
fn slide(all: &mut Vec<Petal>) {
    let centre = Vec3::new(props::TUBE_X, 6.45, HALF_L);
    for (row, (far, wide, hue)) in SLIDE.into_iter().enumerate() {
        let count = (std::f32::consts::TAU * far / (wide * 0.92)).round() as usize;
        for k in 0..count {
            let own = hash(k as i32, row as i32 + 500);
            let shift = if row % 2 == 0 { 0.5 } else { 0.0 };
            let turn = (k as f32 + shift) / count as f32 * std::f32::consts::TAU;
            let out = Vec3::new(turn.sin(), turn.cos(), 0.0);
            let middle = centre + out * far - Vec3::Z * (0.10 + 0.05 * row as f32);
            all.push(
                Petal::round(middle, (Vec3::NEG_Z, out), 1.02 + 0.10 * row as f32, wide)
                    .opens(SETS_OUT.1 - 0.8 + 1.5 * row as f32 + 0.8 * own)
                    .coloured(hue, 0.90 - 0.12 * row as f32, own),
            );
        }
    }
}

/// What the flags turn into: petals that stand up on their string.
fn flags(flags: &[Flag], all: &mut Vec<Petal>) {
    for (k, flag) in flags.iter().enumerate() {
        let out = flag.out * if k % 2 == 0 { 1.0 } else { -1.0 };
        let hue = [0.38, 0.60, 0.84, 1.10][k % 4];
        all.push(
            Petal::round(flag.at + Vec3::Y * 0.16, (Vec3::Y, out), 0.42, 0.23)
                .opens(flag.from + 0.5)
                .coloured(hue, 0.85, 0.5),
        );
    }
}

/// All of them.
pub fn all(strings: &[Flag]) -> Vec<Petal> {
    let mut all = Vec::new();
    piers(&mut all);
    eaves(&mut all);
    slide(&mut all);
    flags(strings, &mut all);
    all
}

/// A thin tube round the edge of a petal one metre wide and one long.
pub fn edge() -> MeshData {
    const ROUND: u32 = 22;
    const SIDES: u32 = 3;
    let middle = |i: u32| {
        // Up one side and down the other.
        let k = i as f32 / ROUND as f32 * 4.0;
        let (side, v) = if k < 2.0 { (0.53, k - 1.0) } else { (-0.53, 3.0 - k) };
        Vec3::new(side * (1.0 - v * v), v * 0.51, 0.03)
    };
    let mut tube = Parts::new();
    tube.sheet(SIDES, ROUND, |u, v| {
        let i = v * ROUND as f32;
        let at = middle(i as u32).lerp(middle(i as u32 + 1), i.fract());
        let (sin, cos) = (u * std::f32::consts::TAU).sin_cos();
        (at + at.with_z(0.0).normalize_or(Vec3::X) * 0.02 * cos + Vec3::Z * 0.02 * sin, [u, v])
    });
    tube.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_grow_on_the_walls_and_nobody_walks_into_one() {
        let all = all(&super::super::bunting::flags());
        assert!((500..1100).contains(&all.len()), "{}", all.len());
        for petal in &all {
            let at = petal.at(60.0);
            for tip in [-0.5_f32, 0.0, 0.5] {
                let p = at.transform_point3(Vec3::Y * tip);
                let by_the_wall = p.x.abs() > HALF_W - 1.6 || p.z > HALF_L - 1.0;
                assert!(by_the_wall || p.y > 3.4, "{p}");
            }
        }
    }

    #[test]
    fn there_are_some_everywhere_when_the_shed_is_a_tunnel_and_more_for_half_a_minute() {
        let all = all(&super::super::bunting::flags());
        let open = |t: f32, near: bool| {
            let there = |petal: &&Petal| (petal.root.z < 0.0) == near && petal.from + OPENS * 0.7 < t;
            all.iter().filter(there).count()
        };
        for near in [true, false] {
            let (early, half, late) = (open(5.0, near), open(18.0, near), open(35.0, near));
            assert!(early < 60, "{early}");
            assert!(half > 60 && late > half * 5 / 4, "{near}: {half} and then {late}");
        }
        assert!(all.iter().all(|petal| petal.from + OPENS < 38.0));
    }
}
