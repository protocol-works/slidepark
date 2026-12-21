//! What a stream does that meets the side of the bucket while that hangs on its side: it bursts,
//! and goes past on all sides in drops. The film has no end.

use super::*;

const PERIOD: f32 = 0.8;
const DROPS: u32 = 420;
const SEED: u32 = 91_000;
/// Seconds after which a drop is out of sight, and how thick the stream is.
const LASTS: f32 = 0.42;
const THICK: f32 = 0.05;

/// Makes the film; its origin is where the stream meets the iron.
pub(in super::super) fn film() -> Arc<[Geometry]> {
    (0..(PERIOD * RATE).round() as u32)
        .map(|k| {
            let now = k as f32 / RATE;
            let mut mesh = MeshData::new(Vec::new(), Vec::new());
            for k in 0..DROPS {
                let of = |n: u32| hash(SEED + k * 11 + n);
                let t = (now - of(0) * PERIOD).rem_euclid(PERIOD);
                let life = LASTS * (0.55 + 0.45 * of(1));
                if t > life {
                    continue;
                }
                // Out along the iron, most of it flat; what is thrown back falls up again.
                let a = std::f32::consts::TAU * of(2);
                let out = Vec3::new(a.cos(), 0.0, a.sin());
                let fast = 0.35 + 1.5 * of(3) * of(4);
                let way = out * fast + Vec3::Y * (0.25 - 1.5 * of(5) * of(6));
                let p = out * (THICK * of(7).sqrt()) + way * t + Vec3::Y * (0.5 * G * t * t);
                let go = way + Vec3::Y * (G * t);
                let big = of(8);
                // They come off the burst small and are gone into the dark as they thin out.
                let whole = smooth(0.0, 0.02, t) * smooth(life, life * 0.75, t);
                let r = (0.0014 + 0.0070 * big.powi(5)) * whole;
                if r > 4e-4 {
                    let long = streak(go.length(), r);
                    drop(&mut mesh, p, r, go.normalize_or(Vec3::Y), long.min(7.0));
                }
            }
            Geometry::custom(mesh)
        })
        .collect()
}
