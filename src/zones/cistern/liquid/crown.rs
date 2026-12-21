//! What something throws up when it falls into the ceiling: a crown whose wall tears into jets
//! and drops, and the column that shoots out of the middle after it. `-Y` is out of the water,
//! and all of it falls back up.

use super::*;

const JETS: u32 = 34;
const SEED: u32 = 82_000;
const STEP: f32 = 0.006;
/// Seconds until the last of it is home.
const LASTS: f32 = 1.05;

/// One jet of the wall.
struct Jet {
    a: f32,
    fast: f32,
    wide: f32,
    thick: f32,
}

impl Jet {
    fn new(k: u32) -> Self {
        let of = |n: u32| hash(SEED + k * 9 + n);
        // Most of it stays low; here and there a jet outruns the wall it stands on.
        let fast = if k.is_multiple_of(3) {
            0.80 + 0.6 * of(0)
        } else {
            0.38 + 0.45 * of(0)
        };
        Self {
            a: (k as f32 + 1.1 * (of(1) - 0.5)) / JETS as f32 * std::f32::consts::TAU,
            fast,
            wide: 0.65 + 0.8 * of(2),
            thick: 0.55 + 0.85 * of(3) * of(3),
        }
    }

    /// Where the water that was thrown out at `e` is when it is `t` old, how fast it goes and how
    /// thick the jet is.
    fn at(&self, e: f32, t: f32) -> (Vec3, Vec3, f32) {
        let hard = (-e / 0.075).exp();
        let out = Vec3::new(self.a.cos(), 0.0, self.a.sin());
        let start = out * (0.07 + 0.75 * e);
        let way =
            out * (0.62 * self.wide * (0.45 + 0.55 * hard)) - Vec3::Y * (2.55 * self.fast * hard);
        let p = start + way * t + Vec3::Y * (0.5 * G * t * t);
        let go = way + Vec3::Y * (G * t);
        let old = smooth(0.10, 0.34, t);
        let n = wander(e, 0.6, 31, SEED / 7 + (self.a * 100.0) as u32);
        let much = 1.0 + n * (0.1 + 1.3 * old);
        let body = if much < 0.35 { 0.0 } else { much.sqrt() };
        // The wall is thick where it stands in the water, and a jet has a bead at its end.
        let bead = 1.0 + 0.8 * smooth(0.04, 0.16, t) * (-(e / 0.010).powi(2)).exp();
        let r = 0.0125
            * self.thick
            * (1.0 + 3.0 * e)
            * (1.0 - 0.45 * smooth(0.0, 0.35, t))
            * body
            * bead;
        (p, go, r)
    }
}

/// The column: what leaves the middle at `e`.
fn column(e: f32, t: f32) -> (Vec3, f32) {
    let fast = 2.5 * (1.0 - smooth(0.0, 0.26, e)).max(0.0);
    // No two bits of it leave quite the same way, so that it bends, necks and comes apart.
    let aside = |seed: u32| 0.42 * wander(e, 0.5, 23, seed);
    let p = Vec3::new(
        (0.13 + aside(SEED / 6)) * t,
        0.5 * G * t * t - fast * t,
        (aside(SEED / 9) - 0.08) * t,
    );
    let n = wander(e, 0.5, 19, SEED / 5);
    let old = smooth(0.06, 0.3, t);
    let much = 1.0 + n * (0.5 + 1.1 * old);
    let body = if much < 0.35 { 0.0 } else { much.sqrt() };
    let bead = 1.0 + 0.45 * (-(e / 0.014).powi(2)).exp();
    (p, (0.012 + 0.105 * e) * body * bead)
}

/// Makes the film, for something as big as a fist.
pub(in super::super) fn film() -> Arc<[Geometry]> {
    let jets: Vec<Jet> = (0..JETS).map(Jet::new).collect();
    let low = Vec3::new(-0.5, -0.62, -0.5);
    let mut tank = Tank::new(low, Vec3::new(0.5, 0.03, 0.5), Vec3::splat(0.0088));
    let count = (LASTS * RATE) as usize;
    (1..=count)
        .map(|k| {
            let now = k as f32 / RATE;
            tank.empty(low);
            for jet in &jets {
                let mut last: Option<(Vec3, f32)> = None;
                let mut e = 0.0;
                while e <= now.min(0.22) {
                    let (p, _, r) = jet.at(e, now - e);
                    if p.y > 0.03 && e > 0.0 && last.is_none_or(|l| l.0.y > 0.03) {
                        last = Some((p, r));
                        e += STEP;
                        continue;
                    }
                    if let Some(last) = last
                        && last.1 > 0.0
                        && r > 0.0
                    {
                        tank.piece(last, (p, r));
                    }
                    last = Some((p, r));
                    e += STEP;
                }
                tank.join();
            }
            let mut last: Option<(Vec3, f32)> = None;
            let shot = now - 0.24;
            let mut e = 0.0;
            while e <= shot.min(0.26) {
                let (p, r) = column(e, shot - e);
                if let Some(last) = last
                    && last.1 > 0.0
                    && r > 0.0
                    && p.y.min(last.0.y) < 0.03
                {
                    tank.piece(last, (p, r));
                }
                last = Some((p, r));
                e += STEP;
            }
            tank.join();
            let mut mesh = tank.skin();
            wrinkle(&mut mesh, |p| -0.3 * p.y);
            drops(&mut mesh, &jets, now);
            Geometry::custom(mesh)
        })
        .collect()
}

/// The drops the jets lose.
fn drops(mesh: &mut MeshData, jets: &[Jet], now: f32) {
    for k in 0..230_u32 {
        let of = |n: u32| hash(SEED + 3000 + k * 11 + n);
        let jet = &jets[((of(0) * JETS as f32 / 3.0) as usize * 3).min(jets.len() - 1)];
        let e = 0.05 * of(1) * of(2);
        let off = 0.03 + 0.22 * of(3);
        let since = now - e - off;
        if since < 0.0 {
            continue;
        }
        let (from, go, _) = jet.at(e, off);
        let a = std::f32::consts::TAU * of(4);
        let throw = 0.1 + 0.7 * of(5) * of(6);
        let way =
            go * (0.8 + 0.5 * of(7)) + Vec3::new(a.cos() * throw, -0.5 * of(8), a.sin() * throw);
        let p = from + way * since + Vec3::Y * (0.5 * G * since * since);
        if p.y > 0.0 {
            continue;
        }
        let fast = way + Vec3::Y * (G * since);
        let big = of(9);
        let r = 0.0014 + 0.0070 * big.powi(5);
        let long = streak(fast.length(), r);
        drop(mesh, p, r, fast.normalize_or(Vec3::Y), long);
    }
}
