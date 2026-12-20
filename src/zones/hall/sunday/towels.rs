//! The towels over the rims of the slides and the rails.

use std::f32::consts::PI;

use relic::prelude::*;

use crate::zones::hall::geo::{Cut, Point, Sheets, hash};
use crate::zones::hall::mouth;
use crate::zones::hall::trough::{END, section};

/// Where a towel hangs: over a bar or a rim that runs along Z.
struct Hung {
    at: Vec3,
    /// Half the width of what it hangs over.
    over: f32,
    /// How far down it comes on the side of `+X` and on the other.
    down: [f32; 2],
    wide: f32,
    design: usize,
}

impl Hung {
    /// The towel as a sheet: it lies over the bar and hangs in soft folds.
    fn rows(&self) -> Vec<Vec<Point>> {
        let cut = Cut {
            texels: [1024.0 + self.design as f32 * 256.0, 0.0, 256.0, 1024.0],
            side: Vec2::new(2048.0, 1024.0),
        };
        let [right, left] = self.down;
        let mut line = Vec::with_capacity(16);
        for k in 0..4 {
            let t = k as f32 / 4.0;
            line.push(Vec2::new(
                self.over + 0.02 * (1.0 - t),
                -right * (1.0 - t) - 0.01 * t,
            ));
        }
        line.extend((0..=6).map(|k| {
            let a = PI * k as f32 / 6.0;
            Vec2::new(a.cos() * self.over, a.sin() * self.over.min(0.036))
        }));
        for k in 1..=4 {
            let t = k as f32 / 4.0;
            line.push(Vec2::new(-self.over - 0.02 * t, -left * t - 0.01));
        }
        let mut run = vec![0.0];
        for pair in line.windows(2) {
            let last = run[run.len() - 1];
            run.push(last + (pair[1] - pair[0]).length());
        }
        let whole = run[run.len() - 1];
        let salt = self.at.z * 7.0 + self.at.x;
        (0..=14)
            .map(|j| {
                let t = j as f32 / 14.0;
                line.iter()
                    .zip(&run)
                    .map(|(p, r)| {
                        let free = (p.y / -0.3).clamp(0.0, 1.0);
                        let fold = (t * 17.0 + salt + p.y * 2.0).sin() * 0.6
                            + (t * 31.0 + salt * 2.0).sin() * 0.4;
                        // It is drawn together where it is free, and nobody hangs one straight.
                        let z = (t - 0.5) * self.wide * (1.0 - 0.07 * free) + 0.05 * p.y;
                        let off = p.x.signum() * 0.02 * free * (fold + 1.0);
                        let at = self.at + Vec3::new(p.x + off, p.y, z);
                        (at, cut.uv(t, r / whole))
                    })
                    .collect()
            })
            .collect()
    }
}

/// The towels: over the rims of some slides, and over the rails between all of them.
pub(super) fn all() -> Sheets {
    let mut cloths = Sheets::new();
    let mut hang = |towel: &Hung| {
        cloths.whole(&towel.rows(), true);
    };
    for (index, side, z, design) in [
        (1, 1.0, -4.1, 0),
        (2, -1.0, -5.4, 1),
        (4, 1.0, -4.3, 2),
        (6, -1.0, -5.2, 3),
        (7, 1.0, -4.0, 0),
    ] {
        let s = section(z);
        hang(&Hung {
            at: Vec3::new(mouth(index).x + side * (s.half + 0.036), s.rim + 0.012, z),
            over: 0.048,
            down: if side > 0.0 { [0.5, 0.4] } else { [0.4, 0.5] },
            wide: 0.72,
            design,
        });
    }
    for (index, side, design, wide) in [
        (0, 1.0, 1, 0.5),
        (1, -1.0, 2, 0.46),
        (2, 1.0, 3, 0.52),
        (3, -1.0, 0, 0.55),
        (4, -1.0, 1, 0.5),
        (5, 1.0, 3, 0.54),
        (6, 1.0, 2, 0.48),
        (7, -1.0, 1, 0.5),
        (8, -1.0, 0, 0.52),
    ] {
        let spin = hash(index as i32, 4, 88);
        hang(&Hung {
            at: Vec3::new(
                mouth(index).x + side * 0.82,
                0.972,
                END - 0.02 - 0.12 * spin,
            ),
            over: 0.024,
            down: [0.32 + 0.22 * spin, 0.5 - 0.2 * spin],
            wide,
            design,
        });
    }
    cloths
}
