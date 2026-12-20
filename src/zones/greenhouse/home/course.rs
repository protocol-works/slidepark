//! Where she is at any moment of the two times she goes over the palm house, where her shadow is
//! when it goes over alone, and how high the water stands.

use relic::prelude::*;

use super::super::{AISLE_TOP_Y, COL_X, EAVE_Y, HALF_W, SPRING_Y, VAULT_R, sun_direction};
use super::whale::GROWN;
use crate::game::{EBB, Ending};

/// One time she goes over.
#[derive(Clone, Copy, Debug)]
struct Pass {
    /// Seconds into the show at which her middle is over the middle of the house.
    over: f32,
    /// Metres per second.
    speed: f32,
    /// When she takes her time, and how much slower she is then.
    lingers: (f32, f32),
    /// Where the lowest point of her course is, metres past the middle of the house, how high her
    /// middle is there, and how much higher [`REACH`] metres before and after it.
    dip: f32,
    high: (f32, f32),
    /// She swims an arc round the sun's side of the house: how far off the ridge she is over the
    /// middle, and how much nearer to the sun [`REACH`] metres before and after.
    off: (f32, f32),
    /// How far she leans over to the house, and how much further while her eye goes by: she looks
    /// in.
    lean: (f32, f32),
    /// How much of the light she takes.
    dark: f32,
}

const REACH: f32 = 45.0;
/// High up, all of her at once.
const FIRST: Pass = Pass {
    over: 9.5,
    lingers: (0.0, 0.0),
    speed: 7.6,
    dip: 2.0,
    high: (30.0, 2.0),
    off: (-1.0, 9.0),
    lean: (-0.10, 0.0),
    dark: 0.30,
};
/// Beside the vault, between it and the sun, with her flank an arm's length from the glass and a
/// flipper over the ridge.
const SECOND: Pass = Pass {
    over: 37.2,
    lingers: (33.4, 3.5),
    speed: 4.7,
    dip: -6.0,
    high: (13.6, 0.5),
    off: (9.0, 13.0),
    lean: (-0.36, 1.38),
    dark: 1.0,
};
/// Between how many metres past the middle of the house she turns to look, and turns away.
const LOOKS: [(f32, f32); 2] = [(-46.0, -28.0), (-11.0, 15.0)];
/// The moment between them at which one course is exchanged for the other.
const CHANGE: f32 = 20.0;
/// Seconds from one pass to the next, for whoever puts the goggles on again.
const ROUND: f32 = 64.0;
/// Beyond so many metres from the middle of the house nothing of her can be made out.
pub(super) const GONE: f32 = 80.0;

/// Seconds in the house until her shadow first goes over it, and from then to the next time.
const OMEN: (f32, f32) = (3.5, 41.0);
/// How long it takes, how fast it is, and how far off towards the sun she would have to be.
const OMEN_LASTS: f32 = 12.0;
const OMEN_SPEED: f32 = 8.5;
const OMEN_AWAY: f32 = 26.0;

/// Where the whale is and how it lies.
#[derive(Clone, Copy, Debug)]
pub struct Swim {
    /// The middle of it.
    pub at: Vec3,
    /// Its own `-Z` is the way it swims, `+Y` its back.
    pub turn: Quat,
    /// Metres along the house from the middle, the way it swims.
    pub along: f32,
    /// Its speed.
    pub speed: f32,
    /// What its body bends by on its arc: metres aside per metre squared along it, in its own
    /// size.
    pub bend: f32,
    /// How far she has turned to look into the house, `0.0..=1.0`.
    pub looks: f32,
    /// How much of the light over the house it takes, `0.0..=1.0`.
    pub covers: f32,
}

/// How high the water stands.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tide {
    /// Metres from the floor of the house to the surface.
    pub level: f32,
    /// Whether the water is drawn right against the glass, with the evening behind it.
    pub closed: bool,
    /// How far the evening has come through the surface, `0.0..=1.0`.
    pub late: f32,
    /// Seconds since it began to go down.
    pub since: f32,
}

impl Tide {
    /// No water any more, `dries` seconds after the last of it.
    pub fn gone(dries: f32) -> Self {
        Self {
            level: level(EBB.1),
            closed: true,
            late: 1.0,
            since: EBB.1 - EBB.0 + dries,
        }
    }
}

pub(super) fn ease(a: f32, b: f32, x: f32) -> f32 {
    let k = ((x - a) / (b - a)).clamp(0.0, 1.0);
    k * k * (3.0 - 2.0 * k)
}

/// Turned so that its `-Z` is `ahead` and its `+Y` as near to `up` as that allows.
fn facing(ahead: Vec3, up: Vec3) -> Quat {
    let side = up.cross(-ahead).normalize_or(Vec3::X);
    let up = (-ahead).cross(side);
    Quat::from_mat3(&relic::glam::Mat3::from_cols(side, up, -ahead))
}

impl Pass {
    /// How far along the house her middle is, from its middle, and how fast she is.
    fn along(&self, t: f32) -> (f32, f32) {
        const LONG: f32 = 1.3;
        let (when, less) = self.lingers;
        let lost = |t: f32| less * LONG * ((t - when) / LONG).tanh();
        let along = self.speed * (t - self.over) - (lost(t) - lost(self.over));
        (
            along,
            self.speed - less / ((t - when) / LONG).cosh().powi(2),
        )
    }

    /// Where she is `t` seconds into the show, swimming towards `+Z` (`way` is `1.0`) or `-Z`.
    fn swims(&self, t: f32, way: f32) -> Swim {
        let (along, speed) = self.along(t);
        let q = along / REACH;
        // She comes down to the roof and goes up again after it.
        let dip = (along - self.dip) / REACH;
        let at = Vec3::new(
            self.off.0 + self.off.1 * q * q,
            self.high.0 + self.high.1 * dip * dip,
            way * along,
        );
        let ahead = Vec3::new(
            2.0 * self.off.1 * q / REACH,
            2.0 * self.high.1 * dip / REACH,
            way,
        )
        .normalize();
        let [comes, goes] = LOOKS;
        let looks = ease(comes.0, comes.1, along) * (1.0 - ease(goes.0, goes.1, along));
        Swim {
            at,
            turn: facing(ahead, Vec3::Y)
                * Quat::from_rotation_z(-way * (self.lean.0 + self.lean.1 * looks)),
            along,
            speed,
            bend: GROWN * self.off.1 / (REACH * REACH),
            looks: if self.lean.1 > 0.0 { looks } else { 0.0 },
            covers: self.dark * ease(-34.0, -14.0, along) * (1.0 - ease(14.0, 38.0, along)),
        }
    }
}

/// Where she is in `ending`, or nothing when there is no sea.
pub(super) fn swims(ending: Ending, way: f32) -> Option<Swim> {
    match ending {
        Ending::Sea { t } if t < CHANGE => Some(FIRST.swims(t, way)),
        Ending::Sea { t } => Some(SECOND.swims(t, way)),
        Ending::Again { t } => Some(FIRST.swims(t.rem_euclid(ROUND), way)),
        _ => None,
    }
}

/// What throws the shadow that goes over the evening, `t` seconds after the player came in: she
/// lies flat against the sun, so that it is all of her, and only her shadow's own pieces are
/// there, which nobody in the house can see.
pub(super) fn omen(t: f32) -> Option<Swim> {
    let u = (t >= OMEN.0).then(|| (t - OMEN.0).rem_euclid(OMEN.1))?;
    if u > OMEN_LASTS {
        return None;
    }
    let sun = sun_direction();
    let along = OMEN_SPEED * (u - OMEN_LASTS * 0.5);
    let ahead = (Vec3::Z - sun * sun.z).normalize();
    Some(Swim {
        at: Vec3::Y * 2.5 + sun * OMEN_AWAY + ahead * along,
        turn: facing(ahead, sun),
        along,
        speed: OMEN_SPEED,
        bend: 0.0,
        looks: 0.0,
        covers: ease(-34.0, -12.0, along) * (1.0 - ease(12.0, 34.0, along)),
    })
}

/// How the water goes down: seconds after it has begun, metres over the floor, and metres per
/// second. Fast while it is far up, at a walk down the vault, slowest where the line is level with
/// the eye, and with a rush out of the garden at the last.
const FALL: [(f32, f32, f32); 7] = [
    (0.0, 38.0, 0.0),
    (5.2, 11.0, -1.5),
    (10.8, 5.2, -0.92),
    (12.8, 3.5, -0.76),
    (16.1, 1.25, -0.66),
    (17.4, 0.1, -1.2),
    (18.5, -2.2, -2.8),
];
/// Just over the ridge: below it some of the glass is bare.
pub(super) const RIDGE: f32 = SPRING_Y + VAULT_R + 0.1;
/// The level at which the water closes on the glass.
const CLOSES: f32 = 14.0;

/// How high the water stands `since` seconds after it has begun to go.
pub(super) fn level(since: f32) -> f32 {
    let [first, .., last] = FALL;
    if since >= last.0 {
        return last.1;
    }
    let part = FALL.windows(2).find(|w| since < w[1].0);
    let Some(&[(t0, y0, v0), (t1, y1, v1)]) = part else {
        return first.1;
    };
    let long = t1 - t0;
    let k = ((since - t0) / long).clamp(0.0, 1.0);
    let (k2, k3) = (k * k, k * k * k);
    (2.0 * k3 - 3.0 * k2 + 1.0) * y0
        + (k3 - 2.0 * k2 + k) * long * v0
        + (3.0 * k2 - 2.0 * k3) * y1
        + (k3 - k2) * long * v1
}

/// When the surface passes the height `y`, in seconds after it has begun to go.
pub(super) fn passes(y: f32) -> f32 {
    let (mut before, mut after) = (0.0, EBB.1 - EBB.0);
    for _ in 0..24 {
        let mid = (before + after) * 0.5;
        if level(mid) > y {
            before = mid;
        } else {
            after = mid;
        }
    }
    after
}

/// How high the water stands in `ending`: thirty-eight metres over the floor until it goes.
pub(super) fn tide(ending: Ending) -> Tide {
    let since = match ending {
        Ending::Sea { t } => (t - EBB.0).clamp(0.0, EBB.1 - EBB.0),
        _ => 0.0,
    };
    let level = level(since);
    Tide {
        level,
        closed: level < CLOSES,
        late: ease(34.0, 17.0, level),
        since,
    }
}

/// How far from the middle of the house its glass is at the height `y`.
pub(super) fn half_wide(y: f32) -> f32 {
    if y > SPRING_Y {
        (VAULT_R * VAULT_R - (y - SPRING_Y).powi(2)).max(0.0).sqrt()
    } else {
        let k = (y - EAVE_Y) / (AISLE_TOP_Y - EAVE_Y);
        HALF_W + (COL_X - HALF_W) * k.clamp(0.0, 1.0)
    }
}

#[cfg(test)]
mod tests {
    use super::super::super::HALF_L;
    use super::super::whale;
    use super::*;

    /// How far `p` is outside the glass, or under nought inside it.
    fn clear(p: Vec3) -> f32 {
        if p.z.abs() > HALF_L + 0.3 || p.x.abs() > HALF_W + 0.3 {
            return f32::MAX;
        }
        if p.x.abs() < COL_X + 0.1 && p.y > SPRING_Y {
            return Vec2::new(p.x, p.y - SPRING_Y).length() - VAULT_R - 0.1;
        }
        let t = (p.x.abs() - COL_X) / (HALF_W - COL_X);
        p.y - (AISLE_TOP_Y + (EAVE_Y - AISLE_TOP_Y) * t)
    }

    /// The nearest that anything of her comes to the glass on `pass`.
    fn nearest(pass: Pass, way: f32) -> f32 {
        let skin = whale::skin();
        let mut nearest = f32::MAX;
        for tick in 0..240 {
            let t = pass.over + (tick as f32 - 120.0) * 0.15;
            let swim = pass.swims(t, way);
            let pose = whale::Pose::of(&swim, t, way);
            for v in skin.vertices.iter().step_by(3) {
                let off = clear(swim.at + swim.turn * (whale::swum(v, &pose) * GROWN));
                nearest = nearest.min(off);
            }
        }
        nearest
    }

    #[test]
    fn she_passes_close_over_the_glass_and_never_touches_it() {
        for way in [1.0_f32, -1.0] {
            // Once it is the edge of a flipper, and once the tip of her flukes.
            let low = nearest(SECOND, way);
            assert!((0.15..1.0).contains(&low), "{way}: {low}");
            assert!(nearest(FIRST, way) > 8.0, "the first time she is far up");
        }
    }

    #[test]
    fn she_comes_twice_and_is_gone_before_the_water_is_against_the_glass() {
        for way in [1.0_f32, -1.0] {
            let start = FIRST.swims(0.0, way);
            assert!(start.at.z * way + whale::HALF < -HALF_L, "behind the house");
            // She is nowhere near when one pass is exchanged for the other.
            let (gone, comes) = (FIRST.swims(CHANGE, way), SECOND.swims(CHANGE, way));
            assert!(gone.along > 0.99 * GONE, "{gone:?}");
            assert!(comes.at.z * way + whale::HALF < -2.5 * HALF_L, "{comes:?}");
            assert!(gone.covers < 0.01 && comes.covers < 0.01);
            let end = SECOND.swims(EBB.0, way);
            assert!(end.at.z * way - whale::HALF > HALF_L, "{end:?}");
        }
        assert!(SECOND.swims(SECOND.over, 1.0).covers > 0.99);
    }

    /// Her shadow is in the house before any of her is over it, whichever way she swims.
    #[test]
    fn her_shadow_comes_first() {
        let sea = super::super::water().sun;
        for way in [1.0_f32, -1.0] {
            let sun = sea * Vec3::new(1.0, 1.0, way);
            let swim = SECOND.swims(SECOND.over - 10.4, way);
            let jaw = swim.at.z * way + whale::HALF;
            let shadow = (swim.at - sun * (swim.at.y / sun.y)).z * way + whale::HALF;
            assert!(jaw < -HALF_L, "{jaw}");
            assert!(shadow > -HALF_L + 5.0, "{shadow}");
        }
    }

    /// Nothing is in the sky to throw it, and it does not come while the player is still looking
    /// round.
    #[test]
    fn a_shadow_goes_over_the_evening_now_and_then() {
        assert!(omen(OMEN.0 - 0.1).is_none());
        let middle = OMEN.0 + OMEN_LASTS * 0.5;
        for round in [0.0, 1.0, 20.0] {
            let swim = omen(middle + round * OMEN.1).expect("it comes back");
            assert!(swim.covers > 0.99);
            assert!(omen(middle + OMEN_LASTS + round * OMEN.1).is_none());
        }
        let (first, last) = (omen(OMEN.0), omen(OMEN.0 + OMEN_LASTS));
        for end in [first, last].into_iter().flatten() {
            assert!(end.covers < 1e-3 && end.along.abs() > whale::HALF + HALF_L);
        }
    }

    /// It never comes back up, and never jumps.
    #[test]
    fn the_water_goes_down_and_only_down() {
        assert_eq!(FALL[0].1, super::super::water().depth);
        assert_eq!(FALL[FALL.len() - 1].0, EBB.1 - EBB.0);
        let mut last = level(0.0);
        for step in 1..=1850 {
            let now = level(step as f32 * 0.01);
            assert!(now <= last && last - now < 0.1, "{now} after {last}");
            last = now;
        }
        for y in [10.0_f32, 5.0, 1.5] {
            assert!((level(passes(y)) - y).abs() < 0.01);
        }
        for pair in [(RIDGE, 0.0), (SPRING_Y, VAULT_R), (EAVE_Y, HALF_W)] {
            assert!((half_wide(pair.0) - pair.1).abs() < 0.01, "{pair:?}");
        }
    }
}
