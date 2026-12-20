//! How the pipe takes the water: each piece of it is knocked about as the front comes through, one
//! after the other, then it sweats, for the water is cold.

use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::kit::{self, sheet, smooth};
use super::super::pipes::{self, GAPS, HALF, PIPE};
use super::{ARRIVES, reaches};
use crate::interact::spec::{Effect, EffectKind, Trigger};

/// From where to where the pieces go that are there from the start.
const PIECES: [(f32, f32); 4] = [
    (11.6, GAPS[0] + HALF),
    (GAPS[0] - HALF, GAPS[1] + HALF),
    (GAPS[1] - HALF, GAPS[2] + HALF),
    (GAPS[2] - HALF, -4.75),
];
/// The knocks a length gets: when after the water has come, how long it takes to jump, and where to.
const KNOCKS: [(f32, f32, Vec3); 7] = [
    (0.00, 0.045, Vec3::new(0.0, 0.016, 0.008)),
    (0.15, 0.040, Vec3::new(0.0, -0.011, 0.010)),
    (0.29, 0.040, Vec3::new(0.0, 0.012, -0.004)),
    (0.44, 0.045, Vec3::new(0.0, 0.009, 0.008)),
    (0.62, 0.045, Vec3::new(0.0, -0.008, 0.005)),
    (0.84, 0.050, Vec3::new(0.0, 0.006, 0.004)),
    (1.12, 0.055, Vec3::new(0.0, 0.004, 0.003)),
];

/// Where piece `k` of the run is `now` seconds after the valve, off its place.
pub(super) fn piece(k: usize, now: f32) -> Vec3 {
    let Some((from, to)) = PIECES.get(k) else {
        return Vec3::ZERO;
    };
    let (came, through) = (reaches(*from), reaches(*to));
    let a = now - came;
    // Hard while the front is in it, then it hums; all of it hums less once the jets run.
    let hard = smooth(0.0, 0.10, a) * (1.0 - smooth(through - came, through - came + 1.3, a));
    let hums = 0.10 * smooth(0.0, 0.6, a) * (1.0 - 0.6 * smooth(ARRIVES, ARRIVES + 1.5, now));
    let own = k as f32 * 1.7;
    // Knocks come in bunches, as air and water take turns.
    let bunch = (0.5 + 0.5 * (now * 11.0 + own).sin()).powi(3);
    let mut shake = 0.0125 * hard * (0.30 + 0.70 * bunch) + 0.004 * hums;
    if k + 1 == PIECES.len() {
        // The ring over the slide has nothing to hold it but three lugs, and all the air that was in
        // the run goes out through it.
        let coughs = [(-1.28, 0.30), (-0.74, 0.40), (-0.26, 0.75)].map(|(from, long)| {
            let a = now - ARRIVES - from;
            smooth(0.0, 0.05, a) * smooth(long, long * 0.4, a)
        });
        shake += 0.0135 * coughs.into_iter().fold(0.0, f32::max);
    }
    Vec3::new(
        0.0,
        (now * 61.0 + own).sin(),
        0.6 * (now * 47.0 + 1.0 + own).sin(),
    ) * shake
}

/// Where the bolts of gap `k` are at the same moment: with the length they hold.
pub(super) fn bolted(k: usize, now: f32) -> Vec3 {
    let a = now - came(k);
    KNOCKS.iter().fold(Vec3::ZERO, |sum, (at, takes, to)| {
        let up = smooth(0.0, 1.0, (a - at) / takes);
        let down = smooth(0.0, 1.0, (a - at - takes) / (takes * 1.6));
        sum + *to * (up - down)
    })
}

/// When the water comes to the length in gap `k`.
fn came(k: usize) -> f32 {
    GAPS.get(k).map_or(0.0, |x| reaches(x + HALF))
}

/// The knocks of the lengths that have been fitted, which are items: the game moves them.
pub(super) fn knocks(effects: &mut Vec<Effect>) {
    for item in 0..GAPS.len() {
        for (at, takes, by) in KNOCKS {
            for (by, delay, takes) in [(by, at, takes), (-by, at + takes, takes * 1.6)] {
                effects.push(
                    Effect::new(Trigger::Solved, takes, EffectKind::ShiftItem { item, by })
                        .after(came(item) + delay),
                );
            }
        }
    }
}

/// A skin round the whole run for what it sweats. `u` is when the water gets there, `v` how far
/// round it is, up from the level of its axis, in radians.
pub(super) fn skin() -> MeshData {
    let (from, to) = (11.2_f32, -4.45_f32);
    let mut mesh = sheet(160, 40, |u, v| {
        let x = from + (to - from) * u;
        let a = (v - 0.5) * TAU;
        let (s, c) = a.sin_cos();
        let r = PIPE + 0.0030;
        (pipes::on(x) + Vec3::new(0.0, s * r, c * r), [reaches(x), a])
    });
    for v in &mut mesh.vertices {
        let p = Vec3::from(v.pos);
        v.normal = (p - pipes::on(p.x)).normalize_or(Vec3::Y).to_array();
    }
    kit::fix_winding(&mut mesh);
    mesh
}

/// Beads of dew that grow, run together and run down, over paint that is darker for being wet.
///
/// Uniforms: 0 = (seconds since the valve, -, -, the wall); 1 = the flood lamp.
pub(super) const SWEAT_WGSL: &str = r#"
// A bead in its cell of `grid` to the metre: (how high it stands there, its slope).
fn bead(q: vec2<f32>, grid: f32, grown: f32, seed: f32) -> vec3<f32> {
    let c = q * grid;
    let cell = floor(c);
    let h = hash21(cell + seed);
    let size = (0.16 + 0.30 * h) * smoothstep(h * 0.75, h * 0.75 + 0.35, grown);
    if (size < 0.05) { return vec3<f32>(0.0); }
    let at = vec2<f32>(hash21(cell + seed + 7.0), hash21(cell + seed + 19.0)) * 0.36 + 0.32;
    let d = (fract(c) - at) / size;
    let r = length(d);
    return vec3<f32>(smoothstep(1.0, 0.80, r), d * step(r, 1.0));
}
@fragment
fn fs_main(in: VertOut) -> @location(0) vec4<f32> {
    let p = in.world_pos;
    let a = in.uv.y;
    let q = vec2<f32>(p.x, a * 0.11);
    // Beads smaller than a pixel would only glitter: from far off it is just wet.
    let pixel = length(fwidth(q));
    let near_big = smoothstep(0.42, 0.16, pixel * 95.0);
    let near_small = smoothstep(0.42, 0.16, pixel * 210.0);
    let near_run = smoothstep(0.0042, 0.0016, pixel);
    let patchy = noise2(q * vec2<f32>(5.0, 9.0));
    let age = model.custom[0].x - in.uv.x - 0.5 - 1.3 * patchy;
    if (age <= 0.0) { discard; }
    let grown = smoothstep(0.0, 3.2, age);
    let n = normalize(in.world_normal);
    let t = model.custom[0].x;
    // Runs: here and there one sets off over the round of it and takes the beads along.
    let lane = floor(p.x * 26.0);
    let own = hash21(vec2<f32>(lane, 3.0));
    let wander = (noise2(vec2<f32>(q.y * 60.0, lane)) - 0.5) * 0.35;
    let side = (fract(p.x * 26.0) - 0.5 - wander) / 26.0;
    let head = 0.19 - fract(t * (0.05 + 0.09 * own) + own * 7.0) * 0.62;
    let trail = near_run * smoothstep(0.0042, 0.0018, abs(side)) * step(head, q.y) * step(q.y, 0.19) * step(0.45, own) * smoothstep(1.5, 2.5, age);
    let drop = near_run * smoothstep(0.0055, 0.0035, length(vec2<f32>(side, (q.y - head) * 0.7))) * step(0.45, own) * smoothstep(1.5, 2.5, age);
    let big = bead(q, 95.0, grown, 1.0) * near_big;
    let small = bead(q, 210.0, grown * 1.2, 40.0) * near_small;
    var high = max(big.x, small.x * 0.8) * (1.0 - trail);
    var tilt = select(small.yz, big.yz, big.x > 0.1);
    if (drop > 0.3) { high = drop; tilt = vec2<f32>(side, (q.y - head) * 0.7) / 0.0055; }
    let round = normalize(vec3<f32>(0.0, cos(a), -sin(a)));
    let m = normalize(n + vec3<f32>(1.0, 0.0, 0.0) * tilt.x * 0.95 + round * tilt.y * 0.95);
    let view = normalize(p - scene.camera_pos.xyz);
    let to = normalize(model.custom[1].xyz - p);
    let half = normalize(to - view);
    let light = lit(p, n);
    let spark = pow(max(dot(m, half), 0.0), 60.0) * 4.0;
    let sky = pow(max(reflect(view, m).y, 0.0), 6.0) * 1.1;
    // A bead gathers light at its foot and is dark at its head.
    let lens = smoothstep(0.9, -0.9, tilt.y);
    let wet = 0.34 * smoothstep(0.0, 1.4, age);
    // The film itself is clear water: a narrow streak, broken where it has not closed yet, and
    // paler than the lamp, or the paint under it looks like copper.
    let shine = pow(max(dot(n, half), 0.0), 80.0) * 0.5 * grown * (0.35 + 0.65 * patchy);
    let pale = mix(vec3<f32>(dot(light, vec3<f32>(0.3, 0.6, 0.1))), light, 0.4);
    let glow = light * (high * (0.10 + 0.55 * lens + sky) + trail * 0.30) + vec3<f32>(1.0, 0.75, 0.5) * light * spark * high + pale * shine;
    let alpha = clamp(wet + 0.42 * high + 0.25 * trail, 0.0, 0.85);
    return vec4<f32>(glow / max(alpha, 0.1) * 0.9, alpha);
}
"#;

#[cfg(test)]
mod check {
    use super::*;

    /// The shudder runs along the pipe: no piece moves before the water is there, every one does
    /// when it is, and all of it comes to rest but for a hum.
    #[test]
    fn it_runs_from_length_to_length() {
        for (k, (from, _)) in PIECES.iter().enumerate() {
            let came = reaches(*from);
            assert_eq!(piece(k, came - 0.01), Vec3::ZERO);
            let most = (0..90).map(|i| piece(k, came + i as f32 / 60.0).length());
            assert!(most.fold(0.0, f32::max) > 0.006, "piece {k} hardly moves");
            assert!(piece(k, 15.0).length() < 0.001, "piece {k} never rests");
        }
        for k in 0..GAPS.len() {
            assert_eq!(bolted(k, came(k) - 0.01), Vec3::ZERO);
            assert!(bolted(k, came(k) + 0.045).length() > 0.01);
            assert!(bolted(k, 15.0).length() < 1e-5);
        }
    }

    /// What knocks a length away puts it back.
    #[test]
    fn a_knocked_length_is_back_in_its_place() {
        let mut effects = Vec::new();
        knocks(&mut effects);
        for length in 0..GAPS.len() {
            let sum = effects.iter().fold(Vec3::ZERO, |sum, e| match e.kind {
                EffectKind::ShiftItem { item, by } if item == length => sum + by,
                _ => sum,
            });
            assert!(sum.length() < 1e-6, "{sum}");
        }
    }
}
