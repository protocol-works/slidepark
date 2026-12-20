//! The larger things that have drifted in: a swan to pedal, afloat in the floor, and a terrace
//! that hangs from the ceiling as if that were down.

use std::f32::consts::{PI, TAU};

use relic::prelude::*;

use super::kit::Sheet;
use super::play::sandals;
use super::wrong::SWAN;
use super::{Baths, HALL_H};
use crate::interact::kit::{Parts, find};
use crate::zone::Collider;

/// Adds both, and returns the swan's shell as [`rub_down`] puts it in its place.
pub(super) fn build(baths: &mut Baths<'_, '_>) -> Vec<MeshData> {
    let shell = swan(baths);
    terrace(baths);
    shell
}

/// Gives the swan the shell it is seen in. The light was worked out with its mould seams as thin
/// beads, which are thinner than a line of the picture from across the hall and break into dashes
/// there; here the one along the hull is low and broad, and the neck is rubbed down.
pub(super) fn rub_down(scene: &mut Scene, shell: Vec<MeshData>) {
    for (node, mesh) in find(scene, "swan").into_iter().zip(shell) {
        if let Some(swan) = scene.mesh_mut(node) {
            swan.geometry = Geometry::custom(mesh);
        }
    }
}

/// Half the length of the swan's hull.
const LONG: f32 = 1.0;

/// Half the swan's beam and the height of its gunwale at `s`, from the tail (`-1`) to the breast
/// (`1`).
fn lines(s: f32) -> (f32, f32) {
    let beam = 0.60
        * (1.0 - (s + 0.12 * (1.0 - s * s)).abs().powf(2.5))
            .max(0.0)
            .sqrt();
    // Narrower towards the tail.
    let beam = beam * (1.0 - 0.42 * (-s).max(0.0).powi(3));
    // The wings rise over the seats, the breast to the neck and the tail to a tip.
    let wing = 0.20 * (-((s + 0.22) / 0.42).powi(2)).exp();
    let tail = 0.26 * (-((s + 1.0) / 0.20).powi(2)).exp();
    let breast = 0.12 * (-((s - 0.95) / 0.25).powi(2)).exp();
    (beam, 0.36 + wing + tail + breast)
}

/// A point of the swan's side: `q` runs from under the floor up to the gunwale.
fn side(s: f32, q: f32, way: f32) -> Vec3 {
    let (beam, top) = lines(s);
    let y = -0.06 + (top + 0.06) * q;
    let belly = 0.80 + 0.20 * (q * PI * 0.62).sin();
    // Three rows of feathers moulded into each wing.
    let wing = (1.0 - ((s + 0.25) / 0.62).powi(2)).max(0.0) * ((q - 0.32) / 0.14).clamp(0.0, 1.0);
    let rows = q * 4.4 + 0.7 * s;
    let row = rows.fract();
    // Each row rises towards its lower edge and turns under in the last eighth of it.
    let rise = (1.0 - row) * (row / 0.12).min(1.0);
    let quill = ((s * 6.5 + rows.floor() * 0.5) * PI).sin().abs();
    let feather = wing * (0.016 * rise + 0.005 * quill * rise);
    Vec3::new(way * (beam * belly + feather), y, s * LONG)
}

/// A tube along `path` in the plane square to `X`, with a radius at every point.
fn limb(sheet: &mut Sheet, path: &[(Vec3, f32)], sides: u32) {
    strip(sheet, path, sides, (0.0, TAU));
}

/// The part of a [`limb`] between two angles, from `+x` round.
fn strip(sheet: &mut Sheet, path: &[(Vec3, f32)], sides: u32, (from, to): (f32, f32)) {
    let last = path.len() - 1;
    let frame = |j: usize| {
        let along = path[(j + 1).min(last)].0 - path[j.saturating_sub(1)].0;
        along.normalize_or(Vec3::Y).cross(Vec3::X)
    };
    sheet.grid(sides, last as u32, |i, j| {
        let (at, r) = path[j as usize];
        let a = from + i as f32 / sides as f32 * (to - from);
        let n = Vec3::X * a.cos() + frame(j as usize) * a.sin();
        // The upper half of the gelcoat's picture has no tide line.
        (
            at + n * r,
            n,
            Vec2::new(j as f32 * 0.04, -1.25 - a * r * 0.85),
        )
    });
}

/// The moulded swan, up to its waterline in the tiles of the left side.
fn swan(baths: &mut Baths<'_, '_>) -> Vec<MeshData> {
    const ALONG: u32 = 112;
    const UP: u32 = 44;
    // The floor's `v` is `-z`.
    let home = Vec3::new(SWAN.centre.0, 0.0, -SWAN.centre.1);
    // Closer together at the breast and the tail, where the sides turn in to meet.
    let s = |i: u32| ((i as f32 / ALONG as f32 - 0.5) * PI).sin();
    let (mut white, mut inside) = (Sheet::new(), Sheet::new());
    let slope = |a: Vec3, b: Vec3, out: Vec3| {
        let n = a.cross(b);
        let n = if n.dot(out) < 0.0 { -n } else { n };
        n.normalize_or(out)
    };
    for way in [-1.0_f32, 1.0] {
        let out = Vec3::X * way;
        white.grid(ALONG, UP, |i, j| {
            let q = j as f32 / UP as f32;
            let p = side(s(i), q, way);
            let (e, up) = (0.002, 0.012);
            let n = slope(
                side((s(i) + e).min(1.0), q, way) - side((s(i) - e).max(-1.0), q, way),
                side(s(i), q + up, way) - side(s(i), q - up, way),
                out,
            );
            (home + p, n, Vec2::new(p.z, -p.y))
        });
        // The rolled gunwale and the skin down to the footwell.
        let rolled = |i: u32, j: u32| {
            let top = side(s(i), 1.0, way);
            let a = j as f32 / 8.0 * PI;
            let wide = 0.028_f32.min(top.x.abs() * 0.5);
            let off = Vec3::new(-way * wide * (1.0 - a.cos()), wide * a.sin(), 0.0);
            let n = Vec3::new(way * a.cos(), a.sin(), 0.0);
            (home + top + off, n, Vec2::new(top.z, -1.3 - a * wide))
        };
        white.grid(ALONG, 8, rolled);
        inside.grid(ALONG, 6, |i, j| {
            let t = j as f32 / 6.0;
            let top = side(s(i), 1.0, way);
            let wide = 0.056_f32.min(top.x.abs());
            let low = 0.055 + 0.5 * (s(i).abs() - 0.62).max(0.0);
            let x = (top.x.abs() - wide) * (1.0 - 0.14 * t);
            let y = top.y + (low - top.y) * t;
            (
                home + Vec3::new(way * x, y, top.z),
                -out,
                Vec2::new(top.z, y),
            )
        });
    }
    // The footwell.
    inside.grid(ALONG, 8, |i, j| {
        let top = side(s(i), 1.0, 1.0);
        let wide = (top.x - 0.056).max(0.0) * 0.86;
        let low = 0.055 + 0.5 * (s(i).abs() - 0.62).max(0.0);
        let x = wide * (j as f32 / 4.0 - 1.0);
        (
            home + Vec3::new(x, low, top.z),
            Vec3::Y,
            Vec2::new(x, top.z),
        )
    });

    // Decks over the breast and the tail, crowned to shed water, each closed below by a bulkhead.
    for (from, to) in [(0.44_f32, 1.0_f32), (-1.0, -0.70)] {
        let deck = |i: u32, j: u32| {
            let z = from + (to - from) * (i as f32 / 20.0 * PI * 0.5).sin();
            let z = if from < 0.0 { to - (z - from) } else { z };
            let top = side(z, 1.0, 1.0);
            let across = j as f32 / 8.0 - 1.0;
            let crown = 0.05 * (1.0 - across * across) * (top.x / 0.4).min(1.0);
            Vec3::new(
                (top.x - 0.02).max(0.0) * across,
                top.y + 0.006 + crown,
                z * LONG,
            )
        };
        white.grid(20, 16, |i, j| {
            let p = deck(i, j);
            (
                home + p,
                Vec3::new(p.x * 0.5, 1.0, 0.0).normalize(),
                Vec2::new(p.z, -1.8 - p.x),
            )
        });
        let (edge, way) = if from < 0.0 { (to, 1.0) } else { (from, -1.0) };
        let top = side(edge, 1.0, 1.0);
        white.grid(16, 1, |i, j| {
            let across = i as f32 / 8.0 - 1.0;
            let crown = 0.05 * (1.0 - across * across) * (top.x / 0.4).min(1.0);
            let y = if j == 0 { 0.02 } else { top.y + 0.006 + crown };
            let wide = (top.x - 0.02) * if j == 0 { 0.80 } else { 1.0 };
            let p = Vec3::new(wide * across, y, edge * LONG);
            (home + p, Vec3::Z * way, Vec2::new(p.x, -1.3 - p.y))
        });
    }

    // The neck, up out of the breast, over and forward into the head.
    let spine = [
        (0.10_f32, 0.74_f32, 0.205_f32),
        (0.30, 0.83, 0.185),
        (0.50, 0.88, 0.145),
        (0.72, 0.86, 0.112),
        (0.94, 0.78, 0.092),
        (1.14, 0.69, 0.082),
        (1.32, 0.655, 0.078),
        (1.46, 0.70, 0.078),
        (1.545, 0.79, 0.088),
        (1.555, 0.88, 0.092),
        (1.525, 0.97, 0.078),
        (1.49, 1.04, 0.052),
        (1.475, 1.075, 0.030),
    ];
    let curve = CatmullRomCurve3::new(
        spine
            .iter()
            .map(|(y, z, _)| Vec3::new(0.0, *y, *z))
            .collect(),
    );
    let width = CatmullRomCurve3::new(
        spine
            .iter()
            .map(|(_, _, r)| Vec3::new(*r, 0.0, 0.0))
            .collect(),
    );
    let neck: Vec<(Vec3, f32)> = (0..=64)
        .map(|k| {
            let t = k as f32 / 64.0;
            (home + curve.point(t), width.point(t).x.max(0.008))
        })
        .collect();
    limb(&mut white, &neck, 32);
    // The two halves of the mould met down the front and the back of the neck and along the hull,
    // and the flash was never quite rubbed down.
    let on_neck = |way: f32| -> Vec<(Vec3, f32)> {
        (1..neck.len() - 4)
            .map(|k| {
                let along = (neck[k + 1].0 - neck[k - 1].0).normalize_or(Vec3::Y);
                let (at, r) = neck[k];
                (at + along.cross(Vec3::X) * (way * r), 0.0032)
            })
            .collect()
    };
    // A bead `r` thick along the hull, its middle `sunk` deep in the shell.
    let on_hull = |way: f32, r: f32, sunk: f32| -> Vec<(Vec3, f32)> {
        (2..=ALONG - 2)
            .map(|i| (home + side(s(i), 0.30, way) - Vec3::X * (way * sunk), r))
            .collect()
    };
    let mut seen = white.clone();
    for way in [-1.0_f32, 1.0] {
        limb(&mut white, &on_neck(way), 6);
        limb(&mut white, &on_hull(way, 0.0048, 0.0), 6);
        // No more of the low one than stands out of the shell.
        let out = if way > 0.0 { 0.0 } else { PI };
        let low = on_hull(way, 0.019, 0.0167);
        strip(&mut seen, &low, 4, (out - 0.6, out + 0.6));
    }

    let mut seats = Parts::new();
    for x in [-0.235_f32, 0.235] {
        let at = |y: f32, z: f32| home + Vec3::new(x, y, z);
        seats.block(
            Vec3::new(0.37, 0.05, 0.36),
            0.02,
            at(0.24, -0.30),
            Quat::IDENTITY,
        );
        seats.block(
            Vec3::new(0.37, 0.36, 0.045),
            0.02,
            at(0.43, -0.49),
            Quat::from_rotation_x(-0.16),
        );
        seats.block(
            Vec3::new(0.30, 0.18, 0.28),
            0.02,
            at(0.14, -0.30),
            Quat::IDENTITY,
        );
    }
    let mut steel = Parts::new();
    steel.rod(
        home + Vec3::new(-0.44, 0.22, 0.24),
        home + Vec3::new(0.44, 0.22, 0.24),
        0.011,
        12,
    );
    for (x, turn) in [
        (-0.33_f32, 0.4_f32),
        (-0.14, 0.4 + PI),
        (0.14, 1.5),
        (0.33, 1.5 + PI),
    ] {
        let end = home + Vec3::new(x, 0.22 + 0.09 * turn.sin(), 0.24 + 0.09 * turn.cos());
        steel.rod(home + Vec3::new(x, 0.22, 0.24), end, 0.008, 10);
        steel.block(
            Vec3::new(0.10, 0.022, 0.07),
            0.006,
            end,
            Quat::from_rotation_x(0.3),
        );
    }
    steel.rod(
        home + Vec3::new(0.0, 0.05, 0.10),
        home + Vec3::new(0.0, 0.52, 0.02),
        0.011,
        12,
    );
    steel.ring(
        home + Vec3::new(0.0, 0.50, 0.02),
        Vec3::new(0.0, 0.2, 1.0),
        0.035,
        0.009,
    );

    let mut beak = Parts::new();
    beak.egg(
        Vec3::new(0.036, 0.024, 0.115),
        home + Vec3::new(0.0, 1.462, 1.125),
        Quat::from_rotation_x(0.22),
    );
    let mut black = Parts::new();
    black.egg(
        Vec3::new(0.050, 0.047, 0.050),
        home + Vec3::new(0.0, 1.486, 1.052),
        Quat::from_rotation_x(0.35),
    );
    black.egg(
        Vec3::new(0.020, 0.022, 0.030),
        home + Vec3::new(0.0, 1.520, 1.080),
        Quat::from_rotation_x(0.5),
    );
    for x in [-1.0_f32, 1.0] {
        black.egg(
            Vec3::splat(0.017),
            home + Vec3::new(x * 0.071, 1.572, 0.958),
            Quat::IDENTITY,
        );
    }

    let stuff = baths.stuff;
    let skin = baths.mats.swan;
    for mesh in white.finish() {
        baths.fitting("swan", mesh, skin);
    }
    for mesh in inside.finish() {
        let node = baths.fitting(
            "swan-inside",
            mesh,
            stuff.plastic(0x9db5ad).with_double_sided(true),
        );
        baths.no_shadow(node);
    }
    let worn = baths.mats.things.with_color_hex(0xd8d2c2);
    baths.fitting("swan-seats", super::aged::seats(seats, home), worn);
    let steel_skin = baths.mats.steel;
    let mut small = vec![baths.fitting("swan-pedals", steel.mesh(), steel_skin)];
    small.push(
        baths.fitting(
            "swan-beak",
            beak.mesh(),
            stuff
                .plastic(0xb57a42)
                .with_roughness(0.55)
                .with_clearcoat(0.1, 0.4),
        ),
    );
    small.push(baths.fitting("swan-eyes", black.mesh(), stuff.plastic(0x17181a)));
    for node in small {
        baths.no_shadow(node);
    }
    // Low enough at the sides to climb in and out of.
    let hull = Vec3::new(0.60, 0.20, LONG);
    baths.solid(
        home + Vec3::new(-hull.x, 0.0, -hull.z),
        home + Vec3::new(hull.x, 0.40, hull.z),
    );
    baths.solid(
        home + Vec3::new(-0.16, 0.3, 0.62),
        home + Vec3::new(0.16, 1.64, 1.02),
    );
    seen.finish()
}

/// How long the parasol's pole is, and the reach and drop of its canopy.
const POLE: f32 = 1.72;
const SPREAD: (f32, f32) = (0.84, 0.30);

/// A parasol between two deck chairs, with somebody's sandals.
fn terrace(baths: &mut Baths<'_, '_>) {
    // Everything stands up from the floor here and is turned over as one.
    let over =
        Mat4::from_rotation_translation(Quat::from_rotation_z(PI), Vec3::new(5.02, HALL_H, 0.75));
    let (mut wood, mut iron) = (Parts::new(), Parts::new());
    let mut cloth = [Parts::new(), Parts::new()];
    let mut shade = [Sheet::new(), Sheet::new()];

    // Eight gores, each sagging between its ribs, and a scalloped edge hanging from them.
    let canopy = |a: f32, t: f32| {
        let sag = (4.0 * a).sin().powi(2);
        let r = SPREAD.0 * t * (1.0 - 0.075 * sag * t);
        let y = POLE - SPREAD.1 * t.powf(1.7) - 0.018 * sag * (PI * t).sin() + 0.030 * sag * t * t;
        Vec3::new(r * a.cos(), y, r * a.sin())
    };
    for gore in 0..8_u32 {
        let angle = |i: u32| (gore as f32 + i as f32 / 8.0) * TAU / 8.0;
        let sheet = &mut shade[(gore % 2) as usize];
        sheet.grid(8, 10, |i, j| {
            let (a, t) = (angle(i), 0.03 + 0.97 * j as f32 / 10.0);
            let e = 0.01;
            let n =
                (canopy(a + e, t) - canopy(a - e, t)).cross(canopy(a, t + e) - canopy(a, t - e));
            let n = if n.y < 0.0 { -n } else { n };
            (canopy(a, t), n.normalize_or(Vec3::Y), Vec2::new(a * t, t))
        });
        // The valance: three soft folds to a gore, and a rounded edge.
        let hem = |i: f32, t: f32| {
            let (s, a) = (i / 16.0, (gore as f32 + i / 16.0) * TAU / 8.0);
            let drop = 0.030 + 0.105 * (s * PI).sin().max(0.0).powf(0.6);
            let fold = 0.010 * (s * 3.0 * TAU + gore as f32).sin() * (s * PI).sin();
            canopy(a, 1.0) - Vec3::Y * (drop * t)
                + Vec3::new(a.cos(), 0.0, a.sin()) * (0.012 * (PI * t * 0.8).sin() + fold * t)
        };
        sheet.grid(16, 4, |i, j| {
            let (s, t) = (i as f32, j as f32 / 4.0);
            let n = (hem(s + 0.1, t) - hem(s - 0.1, t)).cross(hem(s, t + 0.01) - hem(s, t - 0.01));
            let a = angle(0) + s / 16.0 * TAU / 8.0;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let n = if n.dot(out) < 0.0 { -n } else { n };
            (hem(s, t), n.normalize_or(out), Vec2::new(a, t * 0.12))
        });
        let a = gore as f32 * TAU / 8.0;
        let rib: Vec<Vec3> = (0..=6)
            .map(|k| canopy(a, 0.06 + 0.93 * k as f32 / 6.0) - Vec3::Y * 0.007)
            .collect();
        iron.bent(&rib, 0.0035, 6);
        iron.rod(
            canopy(a, 0.52) - Vec3::Y * 0.01,
            Vec3::new(0.0, POLE - 0.42, 0.0),
            0.003,
            6,
        );
    }
    wood.rod(Vec3::ZERO, Vec3::Y * (POLE + 0.05), 0.017, 16);
    wood.egg(Vec3::splat(0.026), Vec3::Y * (POLE + 0.065), Quat::IDENTITY);
    iron.turned(
        &[
            (0.16, 0.0),
            (0.16, 0.012),
            (0.05, 0.03),
            (0.028, 0.14),
            (0.0, 0.14),
        ],
        28,
        Vec3::ZERO,
        Quat::IDENTITY,
    );
    iron.turned(
        &[(0.026, 0.0), (0.026, 0.05), (0.0, 0.05)],
        16,
        Vec3::Y * (POLE - 0.44),
        Quat::IDENTITY,
    );

    for (z, yaw) in [(-0.98_f32, 1.75_f32), (0.96, 1.35)] {
        let turn = Quat::from_rotation_y(yaw);
        let put = |p: Vec3| Vec3::new(0.05, 0.0, z) + turn * p;
        chair(&mut wood, &mut cloth, put, turn);
    }
    let mut shoes = Parts::new();
    sandals(
        &mut shoes,
        Vec3::new(0.52, 0.001, -0.42),
        Quat::from_rotation_y(0.5),
        0.06,
    );

    let stuff = baths.stuff;
    let turned = |parts: Parts| {
        let mut all = Parts::new();
        all.add(&parts.mesh(), over);
        all.mesh()
    };
    baths.fitting("terrace-wood", turned(wood), stuff.timber(0xa87a48));
    let iron_skin = baths.mats.white;
    let node = baths.fitting("terrace-iron", turned(iron), iron_skin);
    baths.no_shadow(node);
    let node = baths.fitting("terrace-shoes", turned(shoes), stuff.matt(0x2f6f9a));
    baths.no_shadow(node);
    let colours = [0xb84632_u32, 0xddd5bd];
    for ((parts, sheet), colour) in cloth.into_iter().zip(shade).zip(colours) {
        let mut all = parts;
        for mesh in sheet.finish() {
            all.add(&mesh, Mat4::IDENTITY);
        }
        baths.fitting(
            "terrace-cloth",
            turned(all),
            stuff.matt(colour).with_double_sided(true),
        );
    }
    // What is thrown up there comes down again.
    for (x, z, half, low) in [
        (5.02, 0.75, (0.6, 0.6), 1.45),
        (5.0, -0.23, (0.42, 0.45), 1.0),
        (5.0, 1.71, (0.42, 0.45), 1.0),
    ] {
        baths.colliders.push(Collider::aabb(
            Vec3::new(x - half.0, HALL_H - low, z - half.1),
            Vec3::new(x + half.0, HALL_H, z + half.1),
        ));
    }
}

/// A deck chair: two crossed frames and a sling of striped canvas, `put` into place.
pub(super) fn chair(
    wood: &mut Parts,
    cloth: &mut [Parts; 2],
    put: impl Fn(Vec3) -> Vec3,
    turn: Quat,
) {
    let side = turn * Vec3::X;
    let (low, back) = (Vec3::new(0.0, 0.02, 0.50), Vec3::new(0.0, 0.98, -0.46));
    let (heel, knee) = (Vec3::new(0.0, 0.02, -0.40), Vec3::new(0.0, 0.40, 0.44));
    for s in [-1.0_f32, 1.0] {
        let x = |w: f32| Vec3::X * (s * w);
        wood.strap(
            &[put(low + x(0.29)), put(back + x(0.29))],
            side,
            0.022,
            0.042,
        );
        wood.strap(
            &[put(heel + x(0.262)), put(knee + x(0.262))],
            side,
            0.022,
            0.042,
        );
    }
    for (at, wide) in [(back, 0.29), (low, 0.29), (heel, 0.262), (knee, 0.262)] {
        wood.rod(
            put(at - Vec3::X * wide),
            put(at + Vec3::X * wide),
            0.0125,
            12,
        );
    }
    let sling = CatmullRomCurve3::new(vec![
        back + Vec3::new(0.0, 0.014, 0.0),
        Vec3::new(0.0, 0.70, -0.27),
        Vec3::new(0.0, 0.40, -0.10),
        Vec3::new(0.0, 0.27, 0.08),
        Vec3::new(0.0, 0.31, 0.28),
        knee + Vec3::new(0.0, 0.014, 0.0),
    ]);
    for stripe in 0..7_usize {
        let x = Vec3::X * ((stripe as f32 - 3.0) * 0.068);
        let path: Vec<Vec3> = (0..=18)
            .map(|k| put(sling.point(k as f32 / 18.0) + x))
            .collect();
        cloth[stripe % 2].strap(&path, side, 0.068, 0.003);
    }
}

/// The swan and its seats with the skins they had when they were new: the cleanest corner of the
/// same gelcoat, and plain blue.
pub(super) fn swan_when_new(scene: &Scene, mats: &super::Mats) -> Vec<(NodeId, StandardMaterial)> {
    let spot = |skin: StandardMaterial, at: [f32; 2]| StandardMaterial {
        uv_scale: [0.012; 2],
        uv_offset: at,
        ..skin
    };
    let shell = spot(mats.swan, [0.855, 0.55]);
    let blue = spot(mats.things.with_color_hex(0x4a95bf), [0.0415, 0.058]);
    [("swan", shell), ("swan-seats", blue)]
        .into_iter()
        .flat_map(|(name, skin)| find(scene, name).into_iter().map(move |node| (node, skin)))
        .collect()
}
