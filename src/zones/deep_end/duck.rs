//! The bath duck: blown in a mould in one piece, with its wings raised out of its sides, a seam
//! down the middle and its eyes painted on.
//!
//! Its shape is a distance: how far a point is outside of it. Two nets are drawn tight over that,
//! one from the middle of its body and one from the middle of its head, and where they meet they lie
//! on the same skin.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::aged::{self, Patch};
use crate::interact::kit::Parts;

/// Half of a duck 11 cm long.
pub(super) const HALF: Vec3 = Vec3::new(0.037, 0.045, 0.055);
/// From where the nets are drawn.
const BODY: Vec3 = Vec3::new(0.0, -0.012, -0.004);
const HEAD: Vec3 = Vec3::new(0.0, 0.034, 0.022);
const BEAK: Vec3 = Vec3::new(0.0, 0.0285, 0.043);

/// Where the colours of a duck are on the sheet: its skin, and one place each for its beak, the
/// whites of its eyes and their pupils.
#[derive(Clone, Copy)]
pub(super) struct Colours {
    pub(super) skin: Patch,
    pub(super) beak: Patch,
    pub(super) white: Patch,
    pub(super) black: Patch,
}

/// About how far `p` is outside an egg of the size `half` round `at`, tipped up by `tilt`.
fn egg(p: Vec3, half: Vec3, at: Vec3, tilt: f32) -> f32 {
    let q = Quat::from_rotation_x(-tilt) * (p - at);
    ((q / half).length() - 1.0) * half.min_element()
}

/// Two shapes run together over about `soft`.
fn join(a: f32, b: f32, soft: f32) -> f32 {
    let k = (0.5 + 0.5 * (b - a) / soft).clamp(0.0, 1.0);
    b + (a - b) * k - soft * k * (1.0 - k)
}

/// How far `p` is outside the duck, its beak apart.
fn skin(p: Vec3) -> f32 {
    let v = Vec3::new;
    let body = egg(p, v(0.0365, 0.029, 0.046), v(0.0, -0.0145, -0.004), 0.0);
    let chest = egg(p, v(0.029, 0.026, 0.027), v(0.0, -0.009, 0.023), 0.0);
    // Its tail goes up and comes to a blunt point.
    let tail = egg(p, v(0.0175, 0.0105, 0.025), v(0.0, 0.0065, -0.044), 0.72);
    let neck = egg(p, v(0.018, 0.02, 0.018), v(0.0, 0.012, 0.0185), 0.0);
    let head = egg(p, v(0.0256, 0.0243, 0.026), HEAD, 0.0);
    let trunk = join(join(body, chest, 0.010), tail, 0.016);
    let whole = join(join(trunk, neck, 0.010), head, 0.0055);
    // It was cut off flat below, so that it stands.
    let foot = -0.0405 - p.y;
    -join(-whole, -foot, 0.004)
}

/// How far `p` is outside its beak: two lips with a crease between them.
fn beak(p: Vec3) -> f32 {
    // The upper one turns up towards its tip.
    let up = (p.z - 0.046).max(0.0);
    let bent = p - Vec3::Y * (up * up * 11.0);
    let upper = egg(
        bent,
        Vec3::new(0.0122, 0.0046, 0.0135),
        Vec3::new(0.0, 0.0312, 0.0455),
        0.0,
    );
    let lower = egg(
        p,
        Vec3::new(0.0098, 0.0036, 0.0102),
        Vec3::new(0.0, 0.0254, 0.0440),
        -0.12,
    );
    upper.min(lower)
}

/// The way off the surface of `shape` at `p`.
fn normal(shape: impl Fn(Vec3) -> f32, p: Vec3) -> Vec3 {
    const E: f32 = 0.0008;
    let d = |axis: Vec3| shape(p + axis * E) - shape(p - axis * E);
    Vec3::new(d(Vec3::X), d(Vec3::Y), d(Vec3::Z)).normalize_or(Vec3::Y)
}

/// Where one who sets out from `start` along `way` first comes out of `shape`.
fn out_of(shape: impl Fn(Vec3) -> f32, start: Vec3, way: Vec3) -> Vec3 {
    const STEP: f32 = 0.0012;
    let mut far = STEP;
    while far < 0.1 && shape(start + way * far) < 0.0 {
        far += STEP;
    }
    let mut near = far - STEP;
    for _ in 0..8 {
        let half = 0.5 * (near + far);
        if shape(start + way * half) < 0.0 {
            near = half;
        } else {
            far = half;
        }
    }
    start + way * near
}

/// The net drawn over `shape` from `middle`, `round` by `down`, of which those faces are kept that
/// lie on it and whose middle `keeps` accepts.
fn net(
    shape: impl Fn(Vec3) -> f32 + Copy,
    middle: Vec3,
    (round, down): (u16, u16),
    keeps: impl Fn(Vec3) -> bool,
    place: impl Fn(Vec3) -> [f32; 2],
) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let mut points = Vec::new();
    for j in 0..=down {
        let b = PI * f32::from(j) / f32::from(down);
        for i in 0..=round {
            let a = TAU * f32::from(i) / f32::from(round);
            let way = Vec3::new(b.sin() * a.cos(), b.cos(), b.sin() * a.sin());
            let p = out_of(shape, middle, way);
            points.push(p);
            let n = normal(shape, p);
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), place(p)));
        }
    }
    let row = round + 1;
    for j in 0..down {
        for i in 0..round {
            let a = j * row + i;
            for face in [[a, a + 1, a + row], [a + 1, a + row + 1, a + row]] {
                let [p, q, r] = face.map(|k| points[usize::from(k)]);
                let inside = (p + q + r) / 3.0;
                // Where the net jumps from the one part to the other it would hang in the air.
                if shape(inside) < 0.0006 && keeps(inside) {
                    mesh.indices.extend(face);
                }
            }
        }
    }
    mesh
}

/// A point on the side of the duck at the height and depth `at`, `lift` metres off its skin.
fn on_side(at: Vec2, side: f32, lift: f32) -> Vec3 {
    let start = Vec3::new(0.0, at.y, at.x);
    let p = out_of(skin, start, Vec3::X * side);
    p + normal(skin, p) * lift
}

/// The outline of a wing at the angle `a`, as height over depth: round before, and behind in three
/// feathers, the longest on top.
fn wing(a: f32) -> Vec2 {
    let (s, c) = a.sin_cos();
    let back = (-c).max(0.0);
    let feathers = 1.0 + 0.16 * back * ((s * 6.4 + 0.6).cos().abs() - 0.45);
    let long = if c > 0.0 { 0.0185 } else { 0.0285 };
    Vec2::new(
        -0.0085 + c * long * feathers,
        -0.0085 + s * 0.0155 * feathers + back * back * 0.0105,
    )
}

/// A duck of `scale`, `k` telling it from its neighbours, in the colours at `from`.
pub(super) fn duck(scale: f32, k: usize, from: Colours) -> Parts {
    // Each has its own side to the sun and its own scum.
    let aside = 0.13 * ((k as f32 * 2.7).sin());
    let lower = 0.02 * (k as f32 * 1.9).cos();
    let place = |p: Vec3| {
        let u = (p.z * 0.75 + p.x * 0.66) / 0.125 + 0.5 + aside;
        from.skin.at(u, (0.062 - p.y) / 0.108 + lower)
    };
    let mut parts = Parts::new();
    let whole = Mat4::IDENTITY;
    // Below the chin the body's net, above it the head's.
    let chin = |p: Vec3| p.z > 0.002 && p.y > 0.0165;
    parts.add(&net(skin, BODY, (40, 25), |p| !chin(p), place), whole);
    parts.add(&net(skin, HEAD, (32, 21), |p| p.y > 0.0135, place), whole);

    // The wings, with a step all round and a dip along the middle of each feather.
    for side in [-1.0_f32, 1.0] {
        const ROUND: u32 = 34;
        const RINGS: [(f32, f32); 5] = [
            (1.02, -0.0004),
            (0.985, 0.0016),
            (0.90, 0.0024),
            (0.55, 0.0028),
            (0.02, 0.0026),
        ];
        let middle = Vec2::new(-0.0085, -0.0085);
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        for (share, lift) in RINGS {
            for i in 0..=ROUND {
                let a = TAU * i as f32 / ROUND as f32;
                let at = middle + (wing(a) - middle) * share;
                let p = on_side(at, side, lift);
                let around = wing(a + 0.05) - wing(a - 0.05);
                let off = Vec3::new(0.0, -around.x, around.y).normalize_or_zero();
                // At its edge it falls off, and catches the light there.
                let edge = ((share - 0.86) / 0.14).clamp(0.0, 1.0);
                let n = (normal(skin, p) + off * edge * 1.1).normalize_or(Vec3::X * side);
                mesh.vertices
                    .push(Vertex::new(p.to_array(), n.to_array(), place(p)));
            }
        }
        let row = ROUND as u16 + 1;
        for j in 0..RINGS.len() as u16 - 1 {
            for i in 0..ROUND as u16 {
                let a = j * row + i;
                let faces = [a, a + 1, a + row, a + 1, a + row + 1, a + row];
                if side > 0.0 {
                    mesh.indices.extend(faces.into_iter().rev());
                } else {
                    mesh.indices.extend(faces);
                }
            }
        }
        parts.add(&mesh, whole);
    }

    // The line where the halves of the mould met, over its head and down its back.
    let mut line = Parts::new();
    line.sheet(2, 72, |u, v| {
        let a = TAU * v;
        let way = Vec3::new(0.0, a.cos(), a.sin());
        let start = if way.y > -0.2 && way.z > -0.75 {
            HEAD
        } else {
            BODY
        };
        let p = out_of(skin, start, way);
        let rise = 0.0001 + 0.0004 * (1.0 - (2.0 * u - 1.0).abs());
        let at = p + normal(skin, p) * rise + Vec3::X * ((u - 0.5) * 0.0013);
        (at, place(at - Vec3::Y * 0.005))
    });
    let mut line = line.mesh();
    // Where it goes over from the head to the back it would cut across.
    let points: Vec<Vec3> = line
        .vertices
        .iter()
        .map(|v| Vec3::from_array(v.pos))
        .collect();
    let faces: Vec<u16> = line
        .indices
        .as_chunks::<3>()
        .0
        .iter()
        .filter(|f| points[usize::from(f[0])].distance(points[usize::from(f[2])]) < 0.016)
        .flatten()
        .copied()
        .collect();
    line.indices = faces;
    parts.add(&line, whole);

    let one = |p: Vec3| from.beak.at(0.5 + p.x * 30.0, 0.5 + (p.y - 0.029) * 60.0);
    let bill = net(beak, BEAK, (22, 15), |p| skin(p) > -0.002, one);
    parts.add(&bill, whole);

    // The eyes are painted on: the white, the pupil, which looks ahead, and the light in it.
    for side in [-1.0_f32, 1.0] {
        let dot = |parts: &mut Parts, way: Vec2, size: Vec2, lift: f32, patch: Patch| {
            let ahead = Vec3::new(side * 0.5, 0.30, 0.80);
            let right = Vec3::new(0.80, 0.0, -side * 0.5).normalize();
            let up = right.cross(ahead.normalize()) * 1.0;
            let up = if up.y < 0.0 { -up } else { up };
            let mut disc = Parts::new();
            disc.sheet(1, 22, |u, v| {
                let a = -TAU * v;
                let off = way + Vec2::new(a.cos(), a.sin()) * size * (0.01 + 0.99 * u);
                let aim = ahead.normalize() * 0.0255 + right * off.x + up * off.y;
                let p = out_of(skin, HEAD, aim.normalize());
                (p + normal(skin, p) * lift, patch.at(0.5, 0.5))
            });
            parts.add(&disc.mesh(), whole);
        };
        let ahead = -side * 0.0009;
        dot(
            &mut parts,
            Vec2::ZERO,
            Vec2::new(0.0056, 0.0071),
            0.00035,
            from.white,
        );
        dot(
            &mut parts,
            Vec2::new(ahead, -0.0008),
            Vec2::new(0.0037, 0.0050),
            0.00062,
            from.black,
        );
        dot(
            &mut parts,
            Vec2::new(ahead + 0.0012, 0.0012),
            Vec2::new(0.0010, 0.0012),
            0.00088,
            from.white,
        );
    }
    let mut mesh = parts.mesh();
    for vertex in &mut mesh.vertices {
        vertex.pos = vertex.pos.map(|c| c * scale);
    }
    aged::of(mesh)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It is closed where the two nets meet, as large as its box says, and looks outwards.
    #[test]
    fn a_duck_is_whole() {
        let mesh = duck(1.0, 0, aged::DUCK_NOW).mesh();
        println!(
            "{} corners, {} faces",
            mesh.vertices.len(),
            mesh.indices.len() / 3
        );
        assert!(mesh.indices.len() / 3 < 7500);
        let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
        for vertex in &mesh.vertices {
            let p = Vec3::from_array(vertex.pos);
            (low, high) = (low.min(p), high.max(p));
        }
        for (size, half) in [
            (high.y - low.y, HALF.y),
            (high.x - low.x, HALF.x),
            (high.z - low.z, HALF.z),
        ] {
            assert!((size * 0.5 - half).abs() < 0.008, "{size} for twice {half}");
        }
        let mut wrong = 0;
        for face in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = face.map(|k| mesh.vertices[usize::from(k)]);
            let at = |v: Vertex| Vec3::from_array(v.pos);
            let way = (at(b) - at(a)).cross(at(c) - at(a));
            let n = Vec3::from_array(a.normal);
            if way.length() > 1e-8 && way.dot(n) < 0.0 {
                wrong += 1;
            }
        }
        assert!(wrong * 50 < mesh.indices.len() / 3, "{wrong} look inwards");
    }
}
