//! Water out of a standpipe. It leaves the lip as one smooth rope of a few strands, twists as it
//! gathers speed, necks, and comes apart into lumps and drops on its way to the ceiling. The film
//! has no end: what leaves the lip at its last moment is what left at its first.

use super::*;

/// A pipe's mouth and the water out of it.
#[derive(Clone, Copy)]
pub(in super::super) struct Jet {
    /// Metres a second at the lip, and its radius there.
    pub(in super::super) speed: f32,
    pub(in super::super) radius: f32,
    /// How far up it goes.
    pub(in super::super) rise: f32,
    /// How fast it drifts aside, along `X`.
    pub(in super::super) leans: f32,
    /// Seconds after which it comes round again.
    pub(in super::super) period: f32,
    pub(in super::super) seed: u32,
}

const STRANDS: u32 = 5;
/// Seconds between two points of a strand.
const STEP: f32 = 0.005;

impl Jet {
    fn flight(&self) -> f32 {
        self.age(self.rise)
    }

    /// How long it takes to get to `y`.
    fn age(&self, y: f32) -> f32 {
        ((self.speed * self.speed + 2.0 * G * y.max(0.0)).sqrt() - self.speed) / G
    }

    fn up(&self, t: f32) -> f32 {
        self.speed * t + 0.5 * G * t * t
    }

    /// The middle of `strand` where it left at `e` and is `t` old, and how thick it is there:
    /// nothing where it has come apart.
    fn at(&self, strand: u32, e: f32, t: f32) -> (Vec3, f32) {
        let seed = self.seed * 31 + strand * 7;
        let own = |waves: u32, n: u32| wander(e, self.period, waves, seed + n * 101);
        let fast = self.speed + G * t;
        let thin = (self.speed / fast).sqrt();
        // The strands lie round each other and wind as they go.
        let turns = (self.period * 1.5).round().max(1.0) / self.period;
        let a = (strand as f32 / STRANDS as f32 + e * turns + 0.12 * own(5, 1))
            * std::f32::consts::TAU
            + 2.2 * t;
        let off = self.radius * 0.46 * thin.max(0.6);
        let loose = smooth(0.06, 0.5, t) * t;
        let stray = Vec3::new(
            own(9, 2) + 0.5 * own(23, 3),
            0.0,
            own(9, 4) + 0.5 * own(23, 5),
        );
        let both = Vec3::new(
            wander(e, self.period, 7, self.seed + 900),
            0.0,
            wander(e, self.period, 7, self.seed + 901),
        );
        let p = Vec3::new(a.cos() * off + self.leans * t, self.up(t), a.sin() * off)
            + stray * (0.12 * loose)
            + both * (0.09 * loose);
        // Long swellings at first; shorter ones take over as they are drawn out.
        let old = smooth(0.14, 0.55, t);
        let swell = own(11, 6) * (1.0 - 0.6 * old) + (own(29, 7) + 0.7 * own(53, 8)) * old;
        let much = 1.0 + swell * (0.16 + 1.15 * old);
        let body = if much < 0.3 {
            0.0
        } else {
            much.min(1.9).sqrt()
        };
        (p, self.radius * 0.56 * thin * body)
    }

    /// Makes its film.
    pub(in super::super) fn film(&self) -> Arc<[Geometry]> {
        let flight = self.flight();
        let count = (self.period * RATE).round() as usize;
        let wide = self.radius * 1.35 + 0.15 * flight;
        let cell = Vec3::new(0.0095, 0.017, 0.0095);
        let aside = self.leans * flight;
        let low = Vec3::new(aside.min(0.0) - wide, -0.02, -wide);
        let high = Vec3::new(aside.max(0.0) + wide, self.rise + 0.02, wide);
        let mut tank = Tank::new(low, high, cell);
        (0..count)
            .map(|k| {
                let now = k as f32 / RATE;
                tank.empty(low);
                for strand in 0..STRANDS {
                    self.strand(&mut tank, strand, now);
                    tank.join();
                }
                let mut mesh = tank.skin();
                wrinkle(&mut mesh, |p| self.age(p.y));
                self.drops(&mut mesh, now);
                Geometry::custom(mesh)
            })
            .collect()
    }

    fn strand(&self, tank: &mut Tank, strand: u32, now: f32) {
        // Points ride with the water: they are fixed in when they left.
        let first = (now / STEP).floor();
        let mut last: Option<(Vec3, f32)> = None;
        let mut n = 0.0;
        loop {
            let e = (first - n) * STEP;
            let t = now - e;
            n += 1.0;
            // A little before the lip, so that it comes out of the pipe.
            let here = self.at(strand, e, t);
            if let Some(last) = last
                && last.1 > 0.0
                && here.1 > 0.0
            {
                tank.piece(last, here);
            }
            last = Some(here);
            if here.0.y > self.rise + 0.06 {
                return;
            }
        }
    }

    /// The small drops it loses.
    fn drops(&self, mesh: &mut MeshData, now: f32) {
        let flight = self.flight();
        let count = (self.period * 460.0 * (flight / 0.8)) as u32;
        for k in 0..count {
            let of = |n: u32| hash(self.seed * 4001 + k * 11 + n + 90_000);
            let e = of(0) * self.period;
            let off = flight * (0.28 + 0.6 * of(1));
            let mut t = (now - e).rem_euclid(self.period);
            while t < flight {
                if t > off {
                    let strand = k % STRANDS;
                    let (from, _) = self.at(strand, e, off);
                    let since = t - off;
                    let aside = std::f32::consts::TAU * of(2);
                    let throw = 0.08 + 0.5 * of(3) * of(4);
                    let way = Vec3::new(aside.cos() * throw + self.leans, 0.0, aside.sin() * throw);
                    let fast = self.speed + G * t + 0.5 * (of(5) - 0.5);
                    let y = self.up(off)
                        + (self.speed + G * off + 0.5 * (of(5) - 0.5)) * since
                        + 0.5 * G * since * since;
                    if y < self.rise {
                        let big = of(6);
                        let r = 0.0014 + 0.0082 * big.powi(5);
                        let go = way + Vec3::Y * fast;
                        let long = streak(fast, r);
                        drop(
                            mesh,
                            (from + way * since).with_y(y),
                            r,
                            go.normalize_or(Vec3::Y),
                            long,
                        );
                    }
                }
                t += self.period;
            }
        }
    }
}

/// Seconds over which the pipe coughs up what a turn of its wheel has held back.
const COUGH: f32 = 0.15;
const GOBS: u32 = 9;

impl Jet {
    /// One rope of the gulp, as [`Self::at`].
    fn gob(&self, index: u32, e: f32, t: f32) -> (Vec3, f32) {
        let of = |n: u32| hash(self.seed * 53 + index * 13 + n + 40_000);
        let own = |waves: u32, n: u32| wander(e, 0.31, waves, self.seed * 7 + index * 19 + n * 211);
        let ring = if index == 0 { 0.0 } else { 0.62 + 0.3 * of(0) };
        let a = (index as f32 + 0.6 * of(1)) * 2.4 + 5.0 * e;
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let (from, to) = (0.035 * of(2) * ring, COUGH * (1.0 - 0.35 * of(3)));
        // The first of it is the fastest, and shoulders aside what is before it.
        let speed = self.speed - 0.55 * e / COUGH + 0.16 * own(3, 1) - 0.10 * ring;
        let y = speed * t + 0.5 * G * t * t;
        let aside = out * (ring * self.radius * 0.9 + (0.10 + 0.22 * of(4)) * ring * t)
            + Vec3::new(own(5, 2), 0.0, own(5, 3)) * (0.10 * t);
        let thin = (self.speed / (self.speed + G * t)).sqrt();
        let old = smooth(0.14, 0.6, t);
        let swell = own(5, 5) * (1.0 - 0.5 * old) + (own(11, 6) + 0.6 * own(23, 7)) * old;
        let much = 1.0 + swell * (0.18 + 1.1 * old);
        let body = if much < 0.3 {
            0.0
        } else {
            much.min(1.9).sqrt()
        };
        let head = smooth(from - 0.004, from + 0.018, e).sqrt();
        let tail = smooth(to, to - 0.07, e).sqrt();
        let knob = 1.0 + 0.5 * (-((e - from - 0.014) / 0.016).powi(2)).exp();
        let p = Vec3::new(self.leans * t, y, 0.0) + aside;
        let r =
            self.radius * 0.70 * (1.0 - 0.25 * ring) * thin.powf(0.8) * body * head * tail * knob;
        (p, if e < from || e > to { 0.0 } else { r })
    }

    /// What a turn of the wheel sends up: one ragged lump that tears as it goes.
    pub(in super::super) fn gulp(&self) -> Arc<[Geometry]> {
        let flight = self.flight();
        let wide = self.radius * 1.9 + 0.34 * flight;
        let aside = self.leans * flight;
        let low = Vec3::new(aside.min(0.0) - wide, -0.06, -wide);
        let high = Vec3::new(aside.max(0.0) + wide, self.rise + 0.03, wide);
        let mut tank = Tank::new(low, high, Vec3::new(0.0115, 0.019, 0.0115));
        let count = ((flight + COUGH) * RATE) as usize;
        (1..=count)
            .map(|k| {
                let now = k as f32 / RATE;
                tank.empty(low);
                for index in 0..GOBS {
                    let mut last: Option<(Vec3, f32)> = None;
                    let mut e = 0.0;
                    while e <= COUGH.min(now + 0.03) {
                        let here = self.gob(index, e, now - e);
                        if let Some(last) = last
                            && last.1 > 0.0
                            && here.1 > 0.0
                            && here.0.y.min(last.0.y) < self.rise + 0.05
                        {
                            tank.piece(last, here);
                        }
                        last = Some(here);
                        e += STEP;
                    }
                    tank.join();
                }
                let mut mesh = tank.skin();
                wrinkle(&mut mesh, |p| self.age(p.y));
                for k in 0..150_u32 {
                    let of = |n: u32| hash(self.seed * 5003 + k * 11 + n + 45_000);
                    let e = COUGH * of(0) * of(0);
                    let off = 0.05 + 0.5 * of(1);
                    let since = now - e - off;
                    if since < 0.0 {
                        continue;
                    }
                    let (from, _) = self.gob(1 + k % (GOBS - 1), e, off);
                    let a = std::f32::consts::TAU * of(2);
                    let throw = 0.12 + 0.6 * of(3) * of(4);
                    let way = Vec3::new(
                        a.cos() * throw + self.leans,
                        self.speed + G * off + 1.1 * (of(5) - 0.5),
                        a.sin() * throw,
                    );
                    let p = from + way * since + Vec3::Y * (0.5 * G * since * since);
                    if p.y > self.rise {
                        continue;
                    }
                    let fast = way + Vec3::Y * (G * since);
                    let big = of(6);
                    let r = 0.0014 + 0.0092 * big.powi(5);
                    let long = streak(fast.length(), r);
                    drop(&mut mesh, p, r, fast.normalize_or(Vec3::Y), long);
                }
                Geometry::custom(mesh)
            })
            .collect()
    }
}
