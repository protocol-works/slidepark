//! Shoes, where the queue would stand: one more pair each time a right slide has been found, toes
//! to the slides, as if whoever wore them had only just gone on ahead. They are the hall's own
//! count, and stand in the same place whichever slide is the right one.

use relic::prelude::*;

use super::geo::{Point, Sheets, smooth};
use super::wet::{lay, shader};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::Pose3;
use crate::interact::things::Stuff;

/// Behind the painted box before the middle slide, to the left of the way in.
const QUEUE: Vec3 = Vec3::new(-1.1, 0.0, -0.25);
/// How far along the shoe and how wide, as a share of its widest, from the heel to the toe.
const OUTLINE: [(f32, f32); 14] = [
    (0.0, 0.0),
    (0.006, 0.28),
    (0.03, 0.5),
    (0.09, 0.67),
    (0.18, 0.72),
    (0.32, 0.67),
    (0.46, 0.75),
    (0.6, 0.95),
    (0.7, 1.0),
    (0.82, 0.92),
    (0.92, 0.68),
    (0.975, 0.4),
    (0.995, 0.2),
    (1.0, 0.0),
];

/// What a pair is cut to, in metres.
#[derive(Clone, Copy, Debug)]
struct Last {
    long: f32,
    /// Half its widest.
    wide: f32,
    /// Height of the collar at the heel and of the box over the toes.
    tall: f32,
    toe: f32,
    /// How far along the foot goes in.
    open: f32,
    /// Thickness of the sole, how far it stands out, and how high the heel is on top of it.
    sole: f32,
    welt: f32,
    heel: f32,
}

/// The points of [`OUTLINE`] with a smooth curve between them.
fn outline() -> Vec<(f32, f32)> {
    const BETWEEN: usize = 4;
    let last = OUTLINE.len() - 1;
    let at = |i: usize| Vec2::new(OUTLINE[i.min(last)].0, OUTLINE[i.min(last)].1);
    (0..=last * BETWEEN)
        .map(|k| {
            let (i, f) = (k / BETWEEN, (k % BETWEEN) as f32 / BETWEEN as f32);
            let (a, b, c, d) = (at(i.saturating_sub(1)), at(i), at(i + 1), at(i + 2));
            let p = b * 2.0
                + (c - a) * f
                + (a * 2.0 - b * 5.0 + c * 4.0 - d) * f * f
                + (b * 3.0 - a - c * 3.0 + d) * f * f * f;
            (p.x * 0.5, (p.y * 0.5).max(0.0))
        })
        .collect()
}

impl Last {
    /// Height of the foot's bed: flat under the ball, up at the heel.
    fn bed(&self, t: f32) -> f32 {
        self.sole + self.heel * (1.0 - smooth(0.2, 0.62, t))
    }

    /// The middle of the shoe at `t`, which bends inwards; `inner` is the way to the other foot.
    fn middle(&self, t: f32, inner: f32) -> Vec3 {
        let bend = inner * self.wide * (0.22 * smooth(0.35, 0.8, t) - 0.12);
        Vec3::new(bend, 0.0, self.long * (0.5 - t))
    }

    /// Height of the leather over the bed: at the collar behind, over the instep before it.
    fn high(&self, t: f32) -> f32 {
        let collar =
            self.tall * (1.0 - 0.2 * smooth(0.02, 0.2, t) + 0.18 * smooth(0.25, self.open, t));
        let vamp = self.toe + (self.tall * 0.98 - self.toe) * (1.0 - smooth(self.open, 0.82, t));
        let over = if t < self.open { collar } else { vamp };
        over * (1.0 - 0.5 * smooth(0.88, 1.0, t))
    }

    /// The edge of the opening, or the ridge where it has closed, on one side.
    fn edge(&self, t: f32) -> f32 {
        let open = std::f32::consts::FRAC_PI_2
            - 0.5 * (1.0 - smooth(self.open - 0.1, self.open + 0.02, t));
        open.min(std::f32::consts::FRAC_PI_2)
    }

    /// A point of the upper: `v` runs from the sole to the edge on `side`.
    fn skin(&self, (t, w): (f32, f32), v: f32, side: f32, inner: f32) -> Vec3 {
        let edge = self.edge(t);
        let a = edge * v;
        let x = side * w * self.wide * a.cos().max(0.0).powf(0.7);
        let y = self.bed(t) + self.high(t) * a.sin() / edge.sin();
        self.middle(t, inner) + Vec3::new(x, y, 0.0)
    }

    fn upper(&self, inner: f32, put: impl Fn(Vec3) -> Vec3, sheets: &mut Sheets) {
        const ROUND: usize = 9;
        let line = outline();
        for side in [-1.0, 1.0] {
            let rows: Vec<Vec<Point>> = (0..=ROUND)
                .map(|j| {
                    let v = j as f32 / ROUND as f32;
                    line.iter()
                        .map(|at| {
                            let p = self.skin(*at, v, side, inner);
                            (put(p), Vec2::new(p.z, p.x + p.y))
                        })
                        .collect()
                })
                .collect();
            sheets.whole(&rows, side < 0.0);
        }
    }

    /// The sole: all round, a little proud of the upper, with its heel.
    fn under(&self, inner: f32, put: impl Fn(Vec3) -> Vec3, sheets: &mut Sheets) {
        let line = outline();
        // Once round: up one side from the heel and back down the other.
        let round: Vec<(f32, f32, f32)> = line
            .iter()
            .map(|&(t, w)| (t, w, 1.0))
            .chain(line.iter().rev().skip(1).map(|&(t, w)| (t, w, -1.0)))
            .collect();
        let ring = |share: f32, out: f32, high: f32| -> Vec<Point> {
            round
                .iter()
                .map(|&(t, w, side)| {
                    let ends = (t - 0.5) * 2.0;
                    // Drawn together across, not along: the bed is not flat.
                    let mut p = self.middle(t, inner);
                    p.x += side * w * (self.wide + out) * share;
                    p.z -= ends * out * share;
                    p.y = self.bed(t) - self.sole + self.sole * high;
                    (put(p), Vec2::new(p.x, p.z))
                })
                .collect()
        };
        let out = self.welt;
        sheets.whole(
            &[
                ring(0.0, 0.0, 1.0),
                ring(0.8, 0.0, 1.0),
                ring(1.0, out * 0.6, 1.0),
                ring(1.0, out, 0.85),
                ring(1.0, out, 0.2),
                ring(1.0, out * 0.5, 0.0),
                ring(0.8, 0.0, 0.0),
                ring(0.0, 0.0, 0.0),
            ],
            false,
        );
    }

    /// The edge of the opening, all the way round, on the outside.
    fn collar(&self, inner: f32) -> Vec<Vec3> {
        let line = outline();
        let side = |side: f32| -> Vec<Vec3> {
            line.iter()
                .filter(|at| at.0 < self.open && at.0 > 0.004)
                .step_by(3)
                .map(|at| self.skin(*at, 1.0, side, inner))
                .collect()
        };
        let mut round: Vec<Vec3> = side(-1.0).into_iter().rev().collect();
        round.extend(side(1.0));
        round
    }

    /// `count` laces across the instep and a bow on top.
    fn laces(&self, inner: f32, count: usize, put: impl Fn(Vec3) -> Vec3, parts: &mut Parts) {
        let over = |t: f32, x: f32, up: f32| {
            let lift = self.bed(t) + self.high(t) + up - 0.5 * x * x / self.wide;
            self.middle(t, inner) + Vec3::new(x, lift, 0.0)
        };
        let (from, to) = (self.open + 0.015, self.open + 0.17);
        for k in 0..count {
            let t = from + (to - from) * k as f32 / (count - 1).max(1) as f32;
            let half = self.wide * (0.4 - 0.1 * k as f32 / count as f32);
            let line = [(-half, 0.0), (0.0, 0.004), (half, 0.0)]
                .map(|(x, up)| put(over(t + 0.02 * x / half, x, up)));
            parts.bent(&line, 0.0019, 4);
        }
        for side in [-1.0_f32, 1.0] {
            let bow = [
                (0.0, 0.004),
                (0.016, 0.016),
                (0.034, 0.008),
                (0.026, 0.001),
                (0.0, 0.005),
            ]
            .map(|(x, up)| put(over(from + x * 0.6, side * x, up)));
            parts.bent(&bow, 0.0018, 4);
            let end = [(0.0, 0.004), (0.02, 0.006), (0.04, -0.012)]
                .map(|(x, up)| put(over(from + 0.02 + x * 1.1, side * x, up)));
            parts.bent(&end, 0.0017, 4);
        }
    }
}

/// Whose they are, in the order in which they come.
const PAIRS: [(Last, Vec3); 3] = [
    // A man's black lace-ups.
    (
        Last {
            long: 0.3,
            wide: 0.051,
            tall: 0.062,
            toe: 0.04,
            open: 0.44,
            sole: 0.009,
            welt: 0.005,
            heel: 0.016,
        },
        Vec3::new(-0.52, 0.0, 0.0),
    ),
    // A woman's pale court shoes.
    (
        Last {
            long: 0.245,
            wide: 0.039,
            tall: 0.05,
            toe: 0.03,
            open: 0.72,
            sole: 0.005,
            welt: 0.001,
            heel: 0.034,
        },
        Vec3::new(0.48, 0.0, 0.03),
    ),
    // A child's red canvas shoes, between them.
    (
        Last {
            long: 0.175,
            wide: 0.034,
            tall: 0.05,
            toe: 0.031,
            open: 0.42,
            sole: 0.016,
            welt: 0.004,
            heel: 0.0,
        },
        Vec3::new(0.02, 0.0, 0.06),
    ),
];

/// The little light that gets under a shoe: `uv` is `-1..1` both ways.
const SHADE: &str = r#"
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let d = length(in.uv * vec2<f32>(1.0 + 0.18 * in.uv.y, 1.0));
    return vec4<f32>(vec3<f32>(0.0), 0.72 * smoothstep(1.0, 0.38, d));
}
"#;

/// Stands the pairs there that have come after `found` right slides; returns their nodes.
pub(super) fn stand(scene: &mut Scene, stuff: &Stuff, found: usize) -> Vec<NodeId> {
    const STILL: Pose3 = Pose3 {
        position: Vec3::ZERO,
        rotation: Quat::IDENTITY,
    };
    let skins = [
        plain(0x241d18, 0.42, 0.0).with_clearcoat(0.6, 0.22),
        stuff.matt(0xd8cbb4).with_roughness(0.6),
        stuff.matt(0xb4281f),
    ];
    let soles = [
        plain(0x0e0c0b, 0.7, 0.0),
        plain(0x6d4f36, 0.6, 0.0),
        stuff.matt(0xd9d6ca),
    ];
    let (mut nodes, mut shade) = (Vec::new(), Sheets::new());
    for (k, ((last, stood), (skin, sole))) in PAIRS
        .into_iter()
        .zip(skins.into_iter().zip(soles))
        .take(found)
        .enumerate()
    {
        let (mut upper, mut under) = (Sheets::new(), Sheets::new());
        let (mut trim, mut caps) = (Parts::new(), Parts::new());
        for inner in [-1.0_f32, 1.0] {
            // Nobody puts them down quite straight.
            let yaw = inner * -0.07 + [0.05, -0.04, 0.12][k];
            let turn = Quat::from_rotation_y(yaw);
            let step = inner * [0.0, 0.006, -0.018][k];
            let at = QUEUE + stood + Vec3::new(-inner * (last.wide + 0.012), 0.002, step);
            let put = |p: Vec3| at + turn * p;
            let corner = |s: f32, t: f32| {
                let reach = Vec3::new(last.wide + 0.022, 0.0, last.long * 0.5 + 0.02);
                let p = put(reach * Vec3::new(s, 0.0, -t)).with_y(0.006);
                (p, Vec2::new(s, t))
            };
            shade.whole(
                &[-1.0, 1.0].map(|t| vec![corner(-1.0, t), corner(1.0, t)]),
                false,
            );
            last.upper(inner, put, &mut upper);
            last.under(inner, put, &mut under);
            let collar: Vec<Vec3> = last.collar(inner).into_iter().map(put).collect();
            trim.bent(&collar, 0.0021, 4);
            if last.heel > 0.0 {
                // The block under the heel.
                let wide = last.wide * if k == 0 { 1.36 } else { 0.95 };
                let long = last.long * if k == 0 { 0.25 } else { 0.16 };
                let tall = last.heel + 0.003;
                let behind = put(Vec3::new(
                    0.0,
                    tall * 0.5,
                    last.long * 0.5 - long * 0.5 - 0.004,
                ));
                trim.block(Vec3::new(wide, tall, long), 0.006, behind, turn);
            }
            if k != 1 {
                last.laces(inner, 4, put, &mut trim);
            }
            if k == 2 {
                // The rubber over the toes.
                let toe = last.middle(0.87, inner) + Vec3::Y * last.sole;
                let half = Vec3::new(last.wide * 0.86, last.toe * 0.86, last.long * 0.135);
                caps.egg(half, put(toe), turn);
            }
        }
        let trims = [plain(0x0b0a0a, 0.6, 0.0), skin, plain(0xe9e5da, 0.8, 0.0)][k];
        nodes.extend(upper.spawn(scene, skin.with_double_sided(true), "shoes-upper"));
        nodes.extend(under.spawn(scene, sole, "shoes-sole"));
        nodes.push(trim.spawn(scene, trims, "shoes-trim", STILL));
        if k == 2 {
            nodes.push(caps.spawn(scene, sole, "shoes-caps", STILL));
        }
    }
    let look = shader(SHADE).transparent();
    nodes.push(lay(scene, shade, look, "shoes-shade", Vec3::ZERO));
    nodes
}
