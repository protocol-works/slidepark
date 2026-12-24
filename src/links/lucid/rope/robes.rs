//! The robes: they lie in their tubes feet first, stiff as boards, with their slippers up, and keep their
//! distance from the rider. The rider's own sleeve comes up when they wave.

use relic::prelude::*;

use super::super::super::rail::Rail;
use super::super::crowd::{Crowd, Figure, HANGS, WEARS, stands};
use super::strands::{ALL, place, there};
use super::waves::{Does, Waves};
use crate::links::meshkit::{hash1, smooth};
use crate::zone::{BuildCtx, BuildResult};
use crate::zones::guests::robe::SHOULDER;

/// How many there are one behind the other in every tube, how far apart, and how far ahead the first is.
const ROWS: usize = 5;
const APART: f32 = 8.0;
const LEAD: f32 = 3.4;
/// How far ahead of that they are before one has caught up with them, for every row.
const QUEUE: f32 = 26.0;

/// How far ahead of a rider at `s` row `row` is; the last is behind them.
fn lead(i: usize, row: i32, s: f32) -> f32 {
    let far = smooth(108.0, 88.0, s) + smooth(164.0, 182.0, s);
    let ring = if i < super::strands::INNER { 0.0 } else { 3.6 };
    // The first comes nearer in the end, as it waves first.
    let near = if i == 0 && row == 0 {
        0.9 * smooth(154.0, 170.0, s)
    } else {
        0.0
    };
    LEAD - near + ring + row as f32 * APART + row.max(0) as f32 * QUEUE * far
}

/// Where the first of them are in the inner tubes and in the outer ones, in metres along the ride, and how far behind
/// them the next.
pub fn first(s: f32) -> [f32; 3] {
    let inner = lead(1, 0, s);
    [s + inner, s + lead(ALL - 1, 0, s), lead(1, 1, s) - inner]
}

/// How one lies who is `s` metres along tube `i` and does what `does` says. The rider is at `eye`.
fn lies(rail: &Rail, i: usize, row: i32, s: f32, does: Does, eye: Vec3) -> Figure {
    let at = place(rail, i, s);
    let on = (place(rail, i, s + 0.2) - place(rail, i, s - 0.2)).normalize_or(Vec3::X);
    let own = hash1((i * 8 + (row + 1) as usize) as u32, 57);
    // From the feet to the collar: back, and thirty degrees up.
    let flat = Vec3::Y - on * on.y;
    let up = (-on * 0.87 + flat.normalize_or(Vec3::Y) * (0.50 - 0.05 * does.dips)).normalize();
    let faces = (Vec3::Y - up * up.y).normalize_or(on);
    let turn = stands(faces, up);
    // The collar turns to the rider: all of it turns about its own length.
    let to = turn.inverse() * (eye - at);
    let side = (-to.x).atan2(-to.z).clamp(-0.9, 0.9);
    let rocks = 0.05 * (s * 0.8 + own * 9.0).sin();
    let turn = turn * Quat::from_rotation_y(side * 0.7 * does.turns + rocks);
    // The sleeve on the far side goes up, and one sees it over the rest of it.
    let far = usize::from(to.x > 0.0);
    let mut hands = HANGS;
    let sign = if far == 0 { 1.0 } else { -1.0 };
    let high = SHOULDER * Vec3::new(sign, 1.0, 1.0)
        + Vec3::new(sign * (0.17 + 0.17 * does.swings), 0.38, -0.36);
    // On its way up it goes round outside.
    let round = Vec3::new(sign * 0.35, 0.0, -0.20) * (does.lifts * (1.0 - does.lifts) * 4.0);
    hands[far] = HANGS[far].lerp(high, does.lifts) + round;
    Figure {
        at: at + on * 0.66 - Vec3::Y * (0.52 + 0.06 * does.dips),
        turn,
        hands,
        full: 0.0,
    }
}

pub struct Robes {
    crowd: Crowd,
    all: Vec<Option<Figure>>,
}

impl Robes {
    pub fn new(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<Self> {
        let wears: Vec<u32> = (0..ALL * ROWS).map(|n| WEARS[(n / ROWS) % 4 % 3]).collect();
        Ok(Self {
            crowd: Crowd::new(scene, ctx, &wears, WEARS[0])?,
            all: vec![None; ALL * ROWS],
        })
    }

    /// For a rider at `s`.
    pub fn show(&mut self, scene: &mut Scene, rail: &Rail, s: f32, waves: &Waves) {
        let eye = rail.position(s) + Vec3::Y * 0.27;
        for (n, one) in self.all.iter_mut().enumerate() {
            let (i, row) = (n / ROWS, (n % ROWS) as i32 - 1);
            let at = s + lead(i, row, s);
            let near = at - s < super::mist::far(s) * 1.1;
            *one = (near && there(i, at) && (row > 0 || i > 0 || row == 0))
                .then(|| lies(rail, i, row, at, waves.does(i, row), eye));
        }
        // One's own sleeve, from below on the right.
        let own = waves.own();
        let (on, right, up) = rail.level_frame(s);
        let sleeve = (own.lifts > 0.01).then(|| {
            let from = eye + on * 0.50 + right * 0.56 - up * (0.86 - 0.12 * own.lifts);
            let to = eye + on * 1.20 + right * (0.54 + 0.13 * own.swings)
                - up * (1.00 - 0.70 * own.lifts);
            (from, to)
        });
        self.crowd.show(scene, &self.all, sleeve);
    }
}

#[cfg(test)]
mod tests {
    use super::super::strands::RADIUS;
    use super::super::tests::rail;
    use super::*;

    /// Whoever lies in a tube is in it with all of their length, but for a sleeve.
    #[test]
    fn they_fit_into_their_tubes() {
        let rail = rail();
        for s in [40.0, 90.0, 120.0, 140.0, 176.0] {
            for i in [0, 1, 3, 5, 9, 14] {
                if !there(i, s) {
                    continue;
                }
                let one = lies(&rail, i, 0, s, Does::default(), rail.position(s - 3.0));
                for h in [0.0, 0.4, 0.8, 1.2, 1.48] {
                    let at = one.at + one.turn * (Vec3::Y * h);
                    let (off, _) = (-20..=20)
                        .map(|k| place(&rail, i, s + k as f32 * 0.1))
                        .map(|on| (on.distance(at), 0))
                        .min_by(|a, b| a.0.total_cmp(&b.0))
                        .expect("some");
                    assert!(off < RADIUS - 0.12, "{i} at {s}, {h} up: {off}");
                }
            }
        }
    }

    /// The first is always the one beside the rider, and nobody overtakes anybody.
    #[test]
    fn they_keep_their_places() {
        for i in [0, 7] {
            for k in 0..1700 {
                let s = 20.0 + k as f32 * 0.1;
                for row in 0..3 {
                    assert!(lead(i, row + 1, s) - lead(i, row, s) > 7.0);
                    let slips = lead(i, row, s + 0.1) - lead(i, row, s);
                    assert!(slips.abs() < 0.9, "{i} {row} at {s}: {slips}");
                }
            }
        }
    }
}
