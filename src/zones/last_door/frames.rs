//! What the frames round the last door are made of. Each is as large as a house, one metre before the point
//! they all run to in these measures; the nest makes them as large as they stand far out.
//!
//! All have a deep reveal of leaded glass, a gilded moulding round the hole and a thin one outside. What is between
//! those is one of three: a rose of glass, scales of gold, or wrought iron.

use std::f32::consts::{PI, TAU};

use relic::core::{sphere_mesh, torus_mesh};
use relic::prelude::*;

use crate::interact::kit::Parts;
use crate::vision::{Bloom, petal};

/// Half the opening, how deep the reveal is, and where the moulding round the hole ends.
pub(super) const HOLE: f32 = 0.36;
pub(super) const DEEP: f32 = 0.15;
pub(super) const RIM: f32 = 0.448;
/// Where the thin moulding outside begins.
pub(super) const OUTER: f32 = 0.632;
/// Kinds of frames.
pub(super) const KINDS: i64 = 3;
pub(super) const ROSE: i64 = 0;
pub(super) const GOLD: i64 = 1;
pub(super) const IRON: i64 = 2;

/// How finely the parts of a frame are made: for one that fills the picture, for one that fills a third of it, and
/// for all that are smaller.
pub(super) const FINE: [u32; 3] = [4, 2, 1];

/// `count` places in a ring, `out` from the middle, the first `from` of a step round.
pub(super) fn ring(count: usize, out: f32, from: f32) -> impl Iterator<Item = (f32, Vec3)> {
    (0..count).map(move |i| {
        let angle = (i as f32 + from) / count as f32 * TAU;
        (angle, Vec3::new(angle.cos(), angle.sin(), 0.0) * out)
    })
}

/// A hoop round Z: `out` from the middle, `thick` through.
fn hoop(parts: &mut Parts, out: f32, thick: f32, z: f32, fine: u32) {
    let mesh = torus_mesh(out, thick, 2 + fine, 32 * fine);
    parts.add(&mesh, Mat4::from_translation(Vec3::Z * z));
}

/// Something turned about the axis Z: `line` lists how far out and how far along.
fn turned(parts: &mut Parts, line: &[(f32, f32)], sides: u32) {
    parts.turned(line, sides, Vec3::ZERO, Quat::from_rotation_x(PI * 0.5));
}

/// Eggs in a ring, as large as `half`: outwards, round and forwards.
fn eggs(parts: &mut Parts, count: usize, (out, z): (f32, f32), half: Vec3, fine: u32) {
    let egg = sphere_mesh(1.0, 3 + fine, 4 + fine * 2);
    for (angle, at) in ring(count, out, 0.0) {
        parts.add(
            &egg,
            Mat4::from_scale_rotation_translation(
                half,
                Quat::from_rotation_z(angle),
                at + Vec3::Z * z,
            ),
        );
    }
}

/// All that is gilded on every frame: the case of the reveal and its ribs, the moulding round the hole with eggs in
/// its hollow and beads on its edge, and the thin one outside.
pub(super) fn moulding(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let sides = 36 * fine;
    // The case that the glass is let into, from within and from without.
    turned(
        &mut parts,
        &[(HOLE + 0.012, -DEEP), (HOLE + 0.012, 0.0)],
        sides,
    );
    let round = [
        (HOLE + 0.012, -DEEP - 0.004),
        (HOLE - 0.006, -DEEP - 0.002),
        (HOLE - 0.010, -DEEP + 0.004),
        (HOLE - 0.004, -DEEP + 0.012),
        (HOLE + 0.012, -DEEP + 0.013),
    ];
    turned(&mut parts, &round, sides);
    let front = [
        (0.012, -0.012),
        (-0.003, -0.011),
        (-0.007, -0.004),
        (-0.005, 0.006),
        (0.002, 0.012),
        (0.010, 0.010),
        (0.014, 0.002),
        (0.0165, -0.008),
    ]
    .map(|(out, z)| (HOLE + out, z));
    turned(&mut parts, &front, sides);
    let roll = [
        (0.052, -0.005),
        (0.053, 0.006),
        (0.057, 0.017),
        (0.066, 0.024),
        (0.076, 0.022),
        (0.083, 0.012),
        (0.086, -0.004),
        (0.088, -0.03),
        (0.088, -DEEP),
        (0.012, -DEEP - 0.004),
    ]
    .map(|(out, z)| (HOLE + out, z));
    turned(&mut parts, &roll, sides);
    // Eggs in the hollow, with a dart between each two.
    eggs(
        &mut parts,
        48,
        (HOLE + 0.034, -0.014),
        Vec3::new(0.0125, 0.0155, 0.012),
        fine,
    );
    if fine > 1 {
        let dart = sphere_mesh(1.0, 3, 4);
        for (angle, at) in ring(48, HOLE + 0.036, 0.5) {
            let half = Vec3::new(0.0135, 0.0032, 0.009);
            let turn = Quat::from_rotation_z(angle);
            let place = Mat4::from_scale_rotation_translation(half, turn, at - Vec3::Z * 0.014);
            parts.add(&dart, place);
        }
        eggs(
            &mut parts,
            120,
            (HOLE + 0.0035, 0.0125),
            Vec3::new(0.0042, 0.0068, 0.0042),
            fine - 1,
        );
    }
    // Slender columns along the reveal, one between every four panes.
    for (_, at) in ring(12, HOLE + 0.002, 0.0) {
        parts.rod(
            at - Vec3::Z * (DEEP - 0.004),
            at - Vec3::Z * 0.004,
            0.0042,
            4 + 2 * fine,
        );
    }
    let thin = [
        (0.0, -0.05),
        (0.0, -0.012),
        (0.004, 0.0),
        (0.012, 0.005),
        (0.021, 0.002),
        (0.025, -0.008),
        (0.030, -0.012),
        (0.038, -0.010),
        (0.042, -0.018),
        (0.042, -0.06),
        (0.0, -0.05),
    ]
    .map(|(out, z)| (OUTER + out, z));
    turned(&mut parts, &thin, sides);
    if fine > 1 {
        // Leaves that lie side by side all round it.
        let half = Vec3::new(0.0085, 0.0165, 0.0055);
        eggs(&mut parts, 100, (OUTER + 0.033, -0.0125), half, fine - 1);
    }
    parts.mesh()
}

/// The hollow of the moulding round the hole, in which the eggs lie.
pub(super) fn hollow(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let line = [
        (0.0162, -0.007),
        (0.024, -0.018),
        (0.035, -0.021),
        (0.046, -0.016),
        (0.0522, -0.004),
    ]
    .map(|(out, z)| (HOLE + out, z));
    turned(&mut parts, &line, 36 * fine);
    parts.mesh()
}

/// Threads of a web over a frame, how far out their ends are, and how near they come to the middle.
const THREADS: usize = 26;
const ENDS: f32 = OUTER + 0.055;
const NEAREST: f32 = HOLE - 0.026;
/// How far before the frame it hangs.
const HANGS: f32 = 0.055;

/// The web: threads from rim to rim of a frame, each so close past the hole that together they draw a circle.
pub(super) fn web(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let half = (NEAREST / ENDS).acos();
    for (angle, _) in ring(THREADS, ENDS, 0.0) {
        let on = |angle: f32, z: f32| Vec3::new(angle.cos(), angle.sin(), 0.0) * ENDS + Vec3::Z * z;
        let (from, to) = (
            on(angle - half, HANGS - 0.01),
            on(angle + half, HANGS + 0.01),
        );
        parts.rod(from, to, 0.0007, 2 + fine);
    }
    parts.mesh()
}

/// The drops on it: one wherever two threads cross, the larger the farther out, and how far round each is.
pub(super) fn dew() -> impl Iterator<Item = (Mat4, f32)> {
    [2_usize, 4, 6, 8].into_iter().flat_map(|apart| {
        let bend = apart as f32 * PI / THREADS as f32;
        ring(THREADS, NEAREST / bend.cos(), apart as f32 * 0.5).map(move |(angle, at)| {
            let large = 0.0026 + 0.0007 * apart as f32;
            let place = Mat4::from_translation(at + Vec3::Z * HANGS);
            (place * Mat4::from_scale(Vec3::splat(large)), angle / TAU)
        })
    })
}

/// What lies behind the glass or the gold of a frame.
pub(super) fn plate(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let flat = [(RIM - 0.004, -0.030), (OUTER + 0.004, -0.048)];
    // Both ways, as it is seen from behind when one looks back.
    turned(&mut parts, &flat, 32 * fine);
    turned(&mut parts, &[flat[1], flat[0]], 32 * fine);
    parts.mesh()
}

/// Medallions on a frame of iron, how far out they sit and how large they are.
pub(super) const MEDALS: usize = 7;
pub(super) const MEDAL: (f32, f32) = (0.54, 0.062);

/// Wrought iron: a hoop round every medallion, and scrolls between them.
pub(super) fn scrolls(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    let half = PI / MEDALS as f32;
    let on = |angle: f32, out: f32| Vec3::new(angle.cos(), angle.sin(), 0.0) * out;
    for (angle, at) in ring(MEDALS, MEDAL.0, 0.0) {
        parts.add(
            &torus_mesh(MEDAL.1 + 0.006, 0.0075, 2 + fine, 14 * fine),
            Mat4::from_translation(at),
        );
        for out in [RIM - 0.004, OUTER + 0.004] {
            let from = MEDAL.0 + (out - MEDAL.0).signum() * (MEDAL.1 + 0.006);
            parts.rod(on(angle, from), on(angle, out), 0.0055, 3 + fine);
        }
        // Three pairs of scrolls that lean on each other half way to the next medallion.
        for (large, off, out, way) in [
            (1.0_f32, 0.066_f32, 0.505_f32, 1.0_f32),
            (0.86, 0.060, 0.586, -1.0),
            (0.42, 0.185, 0.605, 1.0),
        ] {
            for side in [-1.0_f32, 1.0] {
                let middle = angle + half + side * off;
                let eye = on(middle, out);
                let pieces = 10 * fine;
                let line: Vec<Vec3> = (0..=pieces)
                    .map(|k| {
                        let k = k as f32 / pieces as f32;
                        let wound = middle + side * way * (k * 3.3 * PI + 0.4);
                        let far = (0.004 + 0.036 * k.powf(1.5)) * large;
                        eye + Vec3::new(wound.cos(), wound.sin(), 0.0) * far
                    })
                    .collect();
                for (k, pair) in line.windows(2).enumerate() {
                    let thick = 0.0030 + 0.0026 * k as f32 / pieces as f32;
                    parts.rod(pair[0], pair[1], thick * large.sqrt(), 3 + fine);
                }
            }
        }
        let bar = [on(angle + half, RIM - 0.004), on(angle + half, OUTER)];
        parts.rod(bar[0], bar[1], 0.0055, 3 + fine);
    }
    parts.mesh()
}

/// The tubes of neon: one in the shadow of the reveal's far end, and one behind the outer edge.
pub(super) fn tubes(fine: u32) -> MeshData {
    let mut parts = Parts::new();
    hoop(&mut parts, HOLE - 0.0125, 0.0024, -DEEP - 0.004, fine);
    hoop(&mut parts, OUTER + 0.052, 0.0030, -0.03, fine);
    parts.mesh()
}

/// A medallion one metre in radius: a small rose with a boss in its middle, as metal or as glass.
pub(super) fn medallion(metal: bool, fine: u32) -> MeshData {
    let inner = if fine > 1 { 0.2 } else { 0.42 };
    let rose = Bloom::over(
        &[Vec2::new(inner, 0.0), Vec2::new(1.0, 0.0)],
        12,
        1.9,
        0.0,
        (0.0, 0.0),
    );
    let mut parts = Parts::new();
    let mesh = petal(metal, 2 * fine.max(2));
    for (at, _) in rose.places() {
        parts.add(&mesh, at);
    }
    if metal {
        parts.add(&torus_mesh(inner, 0.04, 2 + fine, 8 * fine), Mat4::IDENTITY);
        let boss = [(0.17, 0.0), (0.15, 0.06), (0.09, 0.1), (0.0, 0.115)];
        turned(&mut parts, &boss, 6 * fine);
    }
    parts.mesh()
}
