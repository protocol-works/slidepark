//! What the bucket lets go of as it rolls over: it wells over the lip as one thick tongue, is
//! drawn out into ropes as it gathers speed, and the ropes neck and come apart into drops.

use super::*;

/// Seconds over which the bucket empties.
pub(in super::super) const POURS: f32 = 0.55;

const ROPES: u32 = 17;
const STEP: f32 = 0.007;
const SEED: u32 = 70_000;

/// One of the ropes the tongue is twisted out of.
struct Rope {
    index: u32,
    /// Where it leaves the lip: across it (-1..1), and how far behind its edge.
    across: f32,
    behind: f32,
    /// When it starts and stops.
    from: f32,
    to: f32,
    thick: f32,
}

impl Rope {
    fn new(index: u32) -> Self {
        let of = |n: u32| hash(SEED + index * 13 + n);
        let across = ((index as f32 + 0.5 + 0.5 * (of(0) - 0.5)) / ROPES as f32) * 2.0 - 1.0;
        // The middle of the lip is the lowest, so it starts there; the last comes out there too.
        let edge = across * across;
        Self {
            index,
            across,
            behind: of(1),
            from: 0.16 * edge + 0.07 * of(2),
            to: POURS * (1.0 - 0.30 * edge - 0.18 * of(3)),
            thick: 0.75 + 0.5 * of(4),
        }
    }

    fn own(&self, e: f32, waves: u32, n: u32) -> f32 {
        wander(e, POURS * 1.3, waves, SEED / 10 + self.index * 17 + n * 301)
    }

    /// Where the water that left at `e` is when it is `t` old, how fast it goes, and how thick
    /// the rope is there.
    fn at(&self, e: f32, t: f32) -> (Vec3, Vec3, f32) {
        let k = (e / POURS).clamp(0.0, 1.0);
        let w = self.across;
        let turned = smooth(0.0, 0.45, k);
        // Over one side of the lip while it tips, out of the whole mouth once it has.
        let deep = self.behind * (0.05 + 0.17 * turned);
        let start = Vec3::new(
            0.31 - 0.10 * turned - 0.13 * w * w - deep,
            0.09 + 0.08 * turned - 0.02 * w * w,
            0.235 * w,
        );
        let way = Vec3::new(
            1.15 - 0.78 * smooth(0.0, 0.8, k) + 0.20 * self.own(e, 4, 1),
            0.42 + 0.75 * smooth(0.0, 0.6, k) + 0.30 * self.own(e, 3, 2) - 0.25 * w * w,
            w * (0.50 + 0.30 * self.own(e, 3, 3)) + 0.10 * self.own(e, 6, 4),
        );
        let p = start + way * t + Vec3::Y * (0.5 * G * t * t.max(0.0));
        let go = way + Vec3::Y * (G * t.max(0.0));
        let thin = (way.y.max(0.3) / go.y.max(0.3)).sqrt().powf(0.8);
        // Round at its head, drawn out to nothing at its tail.
        let head = smooth(self.from, self.from + 0.03, e);
        let knob =
            1.0 + 0.55 * smooth(0.1, 0.4, t) * (-((e - self.from - 0.02) / 0.02).powi(2)).exp();
        let tail = smooth(self.to, self.to - 0.16, e);
        let old = smooth(0.02, 0.35, t);
        let swell = self.own(e, 8, 5) * (1.0 - 0.5 * old)
            + (self.own(e, 27, 6) + 0.6 * self.own(e, 49, 7)) * old;
        let much = 1.0 + swell * (0.4 + 1.8 * old);
        let body = if much < 0.28 {
            0.0
        } else {
            much.min(2.0).sqrt()
        };
        let r = 0.034 * self.thick * thin * head.sqrt() * tail.sqrt() * knob * body;
        (p, go, if e < self.from || e > self.to { 0.0 } else { r })
    }
}

/// Makes the film. Its origin is the bucket's trunnions, and the lip it goes over is on the side
/// of `X`; it goes `rise` up.
pub(in super::super) fn film(rise: f32) -> Arc<[Geometry]> {
    let ropes: Vec<Rope> = (0..ROPES).map(Rope::new).collect();
    let low = Vec3::new(-0.12, -0.16, -0.86);
    let mut tank = Tank::new(
        low,
        Vec3::new(1.36, rise + 0.04, 0.86),
        Vec3::new(0.0155, 0.024, 0.0155),
    );
    let flight = ((0.2 + 2.0 * G * rise).sqrt() - 0.4) / G;
    let count = ((POURS + flight) * RATE) as usize;
    (1..=count)
        .map(|k| {
            let now = k as f32 / RATE;
            tank.empty(low);
            for rope in &ropes {
                let mut last: Option<(Vec3, f32)> = None;
                let last_e = rope.to.min(now + 0.05);
                let mut e = (rope.from / STEP).floor() * STEP;
                while e <= last_e + STEP {
                    let (p, _, r) = rope.at(e, now - e);
                    if let Some(last) = last
                        && last.1 > 0.0
                        && r > 0.0
                        && last.0.y.min(p.y) < rise + 0.05
                    {
                        tank.piece(last, (p, r));
                    }
                    last = Some((p, r));
                    e += STEP;
                }
                tank.join();
            }
            let mut mesh = tank.skin();
            wrinkle(&mut mesh, |p| {
                ((0.6 + 2.0 * G * p.y.max(0.0)).sqrt() - 0.77) / G
            });
            drops(&mut mesh, &ropes, now, rise);
            Geometry::custom(mesh)
        })
        .collect()
}

/// What tears off the ropes: most of it off the outer ones and off their heads.
fn drops(mesh: &mut MeshData, ropes: &[Rope], now: f32, rise: f32) {
    for k in 0..1300_u32 {
        let of = |n: u32| hash(SEED + 5000 + k * 11 + n);
        let side = of(0) * 2.0 - 1.0;
        let w = side.signum() * side.abs().powf(0.7);
        let rope = &ropes[(((w + 1.0) * 0.5 * ROPES as f32) as usize).min(ropes.len() - 1)];
        let k = of(1);
        let e = rope.from + (rope.to - rope.from) * k * k.sqrt();
        let off = 0.06 + 0.45 * of(2);
        let t = now - e;
        if t < off {
            continue;
        }
        let (from, go, _) = rope.at(e, off);
        let throw = 0.15 + 0.75 * of(3) * of(4);
        let a = std::f32::consts::TAU * of(5);
        let way = go + Vec3::new(a.cos() * throw, 0.8 * (of(6) - 0.5), a.sin() * throw);
        let since = t - off;
        let p = from + way * since + Vec3::Y * (0.5 * G * since * since);
        if p.y > rise {
            continue;
        }
        let fast = way + Vec3::Y * (G * since);
        let big = of(7);
        let r = 0.0017 + 0.0108 * big.powi(5);
        let long = streak(fast.length(), r);
        drop(mesh, p, r, fast.normalize_or(Vec3::Y), long);
    }
}
