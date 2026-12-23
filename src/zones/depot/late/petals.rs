//! The petals of iron and glass that grow all over the shed: out of both doorways, round every arched window,
//! up the piers between them, under the eaves, round the mouth of the slide at the far end, and out of the
//! flags on their strings. All of it is one list, for one mesh.
//!
//! They come from two sides: gold and rose from the doors, and a little later blue and green from the far
//! end. Within a quarter of a minute there are some wherever one looks, and for half a minute there are more.

use std::f32::consts::PI;

use relic::core::math::hash;
use relic::prelude::*;

use super::super::shell::{WINDOW_HALF, WINDOW_SILL, WINDOW_SPRING};
use super::super::{DOOR_HALF, DOOR_SPRING, HALF_L, HALF_W, TRACKS, props};
use super::bunting::Flag;
use super::path::WALL;
use super::state::ease;

/// How much longer than wide they are.
pub const SLIM: f32 = 1.75;
/// The rows of petals round a doorway: how far out of its edge and how far along the shed each has its
/// middle, how far it leans out of the way through the door, in radians, and how wide its petals are.
const DOORS: [(f32, f32, f32, f32); 6] = [
    (-0.02, WALL + 0.10, 0.00, 0.34),
    (0.02, WALL + 0.52, 0.10, 0.38),
    (0.16, WALL + 0.98, 0.42, 0.44),
    (0.46, WALL + 1.38, 0.80, 0.52),
    (0.90, WALL + 1.68, 1.12, 0.60),
    (1.42, WALL + 1.86, 1.40, 0.66),
];
/// A row round an arched window: how far out of its edge, how far off the wall, how far it leans, how wide its
/// petals are, seconds after the first, and their colours at the doors and at the far end.
type Row = (f32, f32, f32, f32, f32, (f32, f32));
const WINDOWS: [Row; 3] = [
    (0.00, 0.10, 0.36, 0.36, 0.0, (0.82, 1.15)),
    (0.24, 0.14, 0.98, 0.44, 1.6, (0.60, 0.98)),
    (0.62, 0.13, 1.30, 0.52, 9.0, (0.40, 0.82)),
];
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

/// A point of the outline of an opening `far` out of its edge, `s` of the way round it from the foot on
/// the left to the foot on the right: where it is, and which way is out. It is `half` wide, and the arch
/// begins `jamb` over the foot.
fn outline((half, jamb): (f32, f32), far: f32, s: f32) -> (Vec2, Vec2) {
    let r = half + far;
    let arch = PI * r;
    let at = s * (jamb * 2.0 + arch);
    if at < jamb {
        (Vec2::new(-r, at), Vec2::NEG_X)
    } else if at < jamb + arch {
        let out = Vec2::from_angle(PI - (at - jamb) / r);
        (Vec2::Y * jamb + out * r, out)
    } else {
        (Vec2::new(r, jamb * 2.0 + arch - at), Vec2::X)
    }
}

/// Every petal round the doorways.
pub fn doorways() -> Vec<Petal> {
    let mut all = Vec::new();
    for (door, centre) in TRACKS.into_iter().enumerate() {
        for (row, (far, z, lean, wide)) in DOORS.into_iter().enumerate() {
            let round = DOOR_SPRING * 2.0 + PI * (DOOR_HALF + far);
            let count = (round / (wide * 0.94)).round() as usize;
            // One more at either end grows up through the floor, which cuts it off.
            for k in 0..count + 2 {
                let half = if row % 2 == 0 { 0.5 } else { 0.0 };
                let s = (k as f32 - 1.0 + half) / count as f32;
                let (at, out) = outline((DOOR_HALF, DOOR_SPRING), far, s);
                // The bricks between the doors stay in sight.
                let between = at.x * centre < 0.0 && row > 3 && at.y < DOOR_SPRING + 0.9;
                // On the far side of the car all one sees of them is the lowest, between its wheels.
                let hidden = centre > 0.0 && at.x > 0.0 && row > 1 && at.y < 1.5;
                if between || hidden {
                    continue;
                }
                let own = hash((k + door * 200) as i32, row as i32 + 60);
                let middle = Vec3::new(centre + at.x, at.y, z);
                // Violet in the doorway, and through rose to gold where they open into the shed. The further
                // out, the less light there is behind them.
                all.push(
                    Petal::round(middle, (Vec3::Z, out.extend(0.0)), lean, wide)
                        .opens(3.4 + 0.95 * row as f32 + 0.8 * own)
                        .coloured(0.82 - 0.084 * row as f32, 1.0 - 0.10 * row as f32, own),
                );
            }
        }
    }
    all
}

/// Those round the arched windows at `places` (where along the shed, and in which wall).
fn windows(places: &[(f32, f32)], all: &mut Vec<Petal>) {
    for (nth, &(z, side)) in places.iter().enumerate() {
        let into = Vec3::X * -side;
        for (row, (far, off, lean, wide, later, (near, end))) in WINDOWS.into_iter().enumerate() {
            let (half, jamb) = (WINDOW_HALF, WINDOW_SPRING - WINDOW_SILL + far);
            let foot = WINDOW_SILL - far;
            let round = jamb * 2.0 + PI * (half + far);
            let count = (round / (wide * 0.95)).round() as usize;
            let under = ((half + far) * 2.0 / (wide * 0.95)).round() as usize;
            for k in 0..count + under {
                let own = hash((k + nth * 97) as i32, row as i32 + 160);
                let shift = if row % 2 == 0 { 0.5 } else { 0.0 };
                let (at, out, up) = if k < count {
                    let s = (k as f32 + shift) / count as f32;
                    let (at, out) = outline((half, jamb), far, s);
                    (at, out, 1.0 - (2.0 * s - 1.0).abs())
                } else {
                    // Along the sill.
                    let s = ((k - count) as f32 + shift) / under as f32;
                    (Vec2::new((half + far) * (2.0 * s - 1.0), 0.0), Vec2::NEG_Y, 0.0)
                };
                let middle = Vec3::new(side * (HALF_W - off), foot + at.y, z + at.x);
                all.push(
                    Petal::round(middle, (into, Vec3::new(0.0, out.y, out.x)), lean, wide)
                        // Up both sides, and they meet at the top.
                        .opens(reaches(z + at.x) + later + 1.5 * up + 0.7 * own)
                        .coloured(near + (end - near) * along(z), 0.92 - 0.14 * row as f32, own),
                );
            }
        }
    }
}

/// Those that climb the piers between the windows, in pairs, like the leaves of a fern.
fn piers(all: &mut Vec<Petal>) {
    const PAIRS: usize = 12;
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
            let middle = Vec3::new(side * (HALF_W - 0.36), 2.05 + 0.40 * level, z + way * 0.19);
            let hue = 0.24 - 0.14 * along(z) + 0.10 * high * (1.0 - along(z));
            all.push(
                Petal::round(middle, (Vec3::X * -side, out), 1.12, 0.44 - 0.15 * high)
                    .opens(reaches(z) + 6.0 + 0.75 * level + 0.5 * own)
                    .coloured(hue, 0.62, 0.8 * own),
            );
        }
    }
}

/// Two rows under the eaves, one over the other, like a fringe.
fn eaves(all: &mut Vec<Petal>) {
    for (row, (high, lean, wide)) in [(7.10_f32, 0.55_f32, 0.42_f32), (7.52, 0.95, 0.54)].into_iter().enumerate() {
        let count = ((HALF_L * 2.0 - 0.8) / (wide * 0.95)) as usize;
        for k in 0..count * 2 {
            let (nth, side) = (k / 2, if k % 2 == 0 { -1.0_f32 } else { 1.0 });
            let own = hash(k as i32, row as i32 + 410);
            let shift = if row == 0 { 0.5 } else { 0.0 };
            let z = -HALF_L + 0.4 + (nth as f32 + shift) * wide * 0.95;
            let middle = Vec3::new(side * (HALF_W - 0.34), high, z);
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
pub fn all(places: &[(f32, f32)], strings: &[Flag]) -> Vec<Petal> {
    let mut all = doorways();
    windows(places, &mut all);
    piers(&mut all);
    eaves(&mut all);
    slide(&mut all);
    flags(strings, &mut all);
    all
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every window there is: see `super::super::super::shell`.
    fn everywhere() -> Vec<(f32, f32)> {
        (0..8).flat_map(|k| [(-17.5 + 5.0 * k as f32, -1.0), (-17.5 + 5.0 * k as f32, 1.0)]).collect()
    }

    #[test]
    fn the_petals_leave_the_way_through_the_door_free() {
        for petal in doorways() {
            for t in [8.0, 14.0, 20.0, 77.0] {
                let at = petal.at(t);
                assert!(at.is_finite());
                for tip in [-0.5_f32, 0.0, 0.5] {
                    let p = at.transform_point3(Vec3::Y * tip);
                    let door = if p.x < 0.0 { TRACKS[0] } else { TRACKS[1] };
                    let in_way = (p.x - door).abs() < DOOR_HALF - 0.35 && p.y < DOOR_SPRING;
                    assert!(!in_way, "{p} at {t}");
                }
            }
        }
    }

    #[test]
    fn they_grow_on_the_walls_and_nobody_walks_into_one() {
        let all = all(&everywhere(), &super::super::bunting::flags());
        assert!((1500..4000).contains(&all.len()), "{}", all.len());
        for petal in all.iter().skip(doorways().len()) {
            let at = petal.at(60.0);
            for tip in [-0.5_f32, 0.0, 0.5] {
                let p = at.transform_point3(Vec3::Y * tip);
                let by_the_wall = p.x.abs() > HALF_W - 1.1 || p.z > HALF_L - 1.0;
                assert!(by_the_wall || p.y > 3.4, "{p}");
            }
        }
    }

    #[test]
    fn there_are_some_everywhere_when_the_step_comes_down_and_more_for_half_a_minute() {
        let all = all(&everywhere(), &super::super::bunting::flags());
        let open = |t: f32, near: bool| {
            let there = |petal: &&Petal| (petal.root.z < 0.0) == near && petal.from + OPENS * 0.7 < t;
            all.iter().filter(there).count()
        };
        for near in [true, false] {
            let (early, half, late) = (open(5.0, near), open(12.6, near), open(35.0, near));
            assert!(early < 60, "{early}");
            assert!(half > 300 && late > half * 3 / 2, "{near}: {half} and then {late}");
        }
        assert!(all.iter().all(|petal| petal.from + OPENS < 38.0));
    }
}
