//! The way of a star that nobody holds: home to her, or back to where it lay. It is found once, when the
//! star is let go of, round whatever hangs between, and can be watched from one end to the other.

use relic::prelude::*;

use super::super::plan::{self, FUNNEL, FUNNEL_RADIUS, ISLANDS};
use super::hull::Hull;

/// How fast a star goes, metres per second, and the least and the most seconds it takes.
const PACE: f32 = 11.0;
const TAKES: (f32, f32) = (2.6, 6.0);
/// How far from her, and from a rock, it keeps.
const SPARE: f32 = 0.45;
/// How near to its end it may touch what it goes to.
const NEARS: f32 = 1.5;
/// Into how many steps a way is cut to see whether it is free.
const STEPS: u32 = 48;

/// A curve through the air, by its two ends and what draws it aside on the way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub from: Vec3,
    pub leaves: Vec3,
    pub comes: Vec3,
    pub to: Vec3,
}

impl Way {
    /// Where it is, `k` of the way along.
    pub fn at(&self, k: f32) -> Vec3 {
        let k = k.clamp(0.0, 1.0);
        let j = 1.0 - k;
        self.from * (j * j * j)
            + (self.leaves * (j * j * k) + self.comes * (j * k * k)) * 3.0
            + self.to * (k * k * k)
    }

    /// How long it is.
    fn long(&self) -> f32 {
        let mut last = self.from;
        (1..=16)
            .map(|k| {
                let next = self.at(k as f32 / 16.0);
                std::mem::replace(&mut last, next).distance(next)
            })
            .sum()
    }

    /// Seconds a star takes for it.
    pub fn takes(&self) -> f32 {
        (self.long() / PACE).clamp(TAKES.0, TAKES.1)
    }

    /// In a bow over whatever is between, and down.
    pub fn over(from: Vec3, to: Vec3) -> Self {
        let up = Vec3::Y * ((5.0 + from.distance(to) * 0.12) * 4.0 / 3.0);
        Self {
            from,
            leaves: from.lerp(to, 0.25) + up,
            comes: from.lerp(to, 0.75) + up,
            to,
        }
    }

    /// From `from`, where it was going at `speed`, to `to`, which it comes to from the side `out`: past
    /// the rocks and past `hull`.
    pub fn round(from: Vec3, speed: Vec3, to: Vec3, out: Vec3, hull: &Hull) -> Self {
        const HIGH: [f32; 6] = [2.0, 5.0, 10.0, 17.0, -4.0, 26.0];
        const ASIDE: [f32; 7] = [0.0, 8.0, -8.0, 15.0, -15.0, 24.0, -24.0];
        const NEAR: [f32; 3] = [5.0, 2.5, 9.0];
        let throws = speed.clamp_length_max(9.0) * 0.4;
        let side = out.any_orthonormal_vector();
        let over = out.cross(side);
        let mut best = (f32::INFINITY, Self::over(from, to));
        for near in NEAR {
            for aside in ASIDE {
                for lean in [side, over] {
                    for high in HIGH {
                        let way = Self {
                            from,
                            leaves: from + throws + Vec3::Y * high + lean * (aside * 0.5),
                            comes: to + out * near + lean * aside,
                            to,
                        };
                        let costs = way.blocked(hull) as f32 * 1000.0 + way.long();
                        if costs < best.0 {
                            best = (costs, way);
                        }
                    }
                }
            }
        }
        // Through the hole in the beach, which leads to the place on her back.
        let well = Self {
            from,
            leaves: FUNNEL + Vec3::Y * 5.0,
            comes: FUNNEL - Vec3::Y * 2.0,
            to,
        };
        let above = (from - FUNNEL).with_y(0.0).length() < 7.0 && from.y > FUNNEL.y;
        if above && well.blocked(hull) == 0 && well.long() < best.0 {
            return well;
        }
        best.1
    }

    /// How many steps of it lead through a rock or through her.
    pub fn blocked(&self, hull: &Hull) -> u32 {
        let begins = self.from;
        (1..STEPS)
            .filter(|k| {
                let at = self.at(*k as f32 / STEPS as f32);
                // Where it was let go nothing was in its way, and where it goes to it is to touch her.
                let ends = at.distance(self.to) < NEARS || at.distance(begins) < 0.3;
                !ends && (in_a_rock(at) || hull.against(at, SPARE).is_some())
            })
            .count() as u32
    }
}

/// Whether there is one of the islands at `at`, or something built on it.
pub fn in_a_rock(at: Vec3) -> bool {
    let well = (at - FUNNEL).with_y(0.0).length() < FUNNEL_RADIUS - 0.15;
    let rock = ISLANDS.iter().any(|island| {
        let off = at - island.at;
        off.with_y(0.0).length() < island.radius + SPARE && (-island.deep..0.1).contains(&off.y)
    });
    let roof = plan::ROOFS.iter().any(|roof| {
        let on = Vec2::new(at.x, at.z);
        roof.over(on, on, 0.25) && (roof.under - 0.2..roof.under + 0.35).contains(&at.y)
    });
    rock && !well || roof
}
