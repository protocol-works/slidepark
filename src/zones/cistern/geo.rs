//! The bricklayer's geometry: piers, ribs and groin vaults whose texture runs in metres along
//! the courses, and the few other shapes the hall is made of.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::{GREEN, PIER, RIB, SPAN, SPRING};

/// Nothing yet.
pub(super) fn empty() -> MeshData {
    MeshData::new(Vec::new(), Vec::new())
}

/// Adds a curved sheet: `f` gives the position, the normal and the metre UV at `(0..1, 0..1)`.
/// Every triangle is wound to face its normal; those without area are left out.
pub(super) fn patch(
    mesh: &mut MeshData,
    (nu, nv): (u16, u16),
    f: impl Fn(f32, f32) -> (Vec3, Vec3, [f32; 2]),
) {
    let base = mesh.vertices.len() as u16;
    for j in 0..=nv {
        for i in 0..=nu {
            let (p, n, uv) = f(f32::from(i) / f32::from(nu), f32::from(j) / f32::from(nv));
            mesh.vertices
                .push(Vertex::new(p.to_array(), n.to_array(), uv));
        }
    }
    let across = nu + 1;
    for j in 0..nv {
        for i in 0..nu {
            let a = base + j * across + i;
            let (b, c, d) = (a + 1, a + across, a + across + 1);
            for tri in [[a, b, c], [b, d, c]] {
                let p = tri.map(|k| Vec3::from(mesh.vertices[usize::from(k)].pos));
                let n: Vec3 = tri
                    .iter()
                    .map(|k| Vec3::from(mesh.vertices[usize::from(*k)].normal))
                    .sum();
                let face = (p[1] - p[0]).cross(p[2] - p[0]);
                if face.length() < 1e-7 {
                    continue;
                }
                mesh.indices.extend(if face.dot(n) >= 0.0 {
                    tri
                } else {
                    [tri[0], tri[2], tri[1]]
                });
            }
        }
    }
}

/// A flat rectangle: `centre`, its half edges `u` and `v`, facing `normal`. Metre UVs measured in
/// the world along both edges, so neighbouring rectangles carry the same courses on.
pub(super) fn slab(mesh: &mut MeshData, centre: Vec3, u: Vec3, v: Vec3, normal: Vec3) {
    let (eu, ev) = (u.normalize_or(Vec3::X), v.normalize_or(Vec3::Z));
    patch(mesh, (1, 1), |a, b| {
        let p = centre + u * (a * 2.0 - 1.0) + v * (b * 2.0 - 1.0);
        (p, normal, [p.dot(eu), p.dot(ev)])
    });
}

/// An upright wall panel facing `normal`, with the courses level. A round `hole` is
/// `(centre, radius)`.
pub(super) fn panel(
    mesh: &mut MeshData,
    centre: Vec3,
    half: Vec2,
    normal: Vec3,
    hole: Option<(Vec3, f32)>,
) {
    let side = Vec3::Y.cross(normal);
    let uv = |p: Vec3| [p.dot(side), SPRING - p.y];
    let Some((at, radius)) = hole else {
        patch(mesh, (2, 2), |a, b| {
            let p =
                centre + side * (half.x * (a * 2.0 - 1.0)) + Vec3::Y * (half.y * (b * 2.0 - 1.0));
            (p, normal, uv(p))
        });
        return;
    };
    let off = at - centre;
    let (ox, oy) = (off.dot(side), off.y);
    patch(mesh, (96, 2), |a, b| {
        let angle = a * TAU;
        let (s, c) = angle.sin_cos();
        let reach = |o: f32, d: f32, h: f32| {
            if d.abs() < 1e-5 {
                f32::MAX
            } else {
                (h * d.signum() - o) / d
            }
        };
        let far = reach(ox, c, half.x).min(reach(oy, s, half.y));
        let r = radius + (far - radius) * b;
        let p = centre + side * (ox + c * r) + Vec3::Y * (oy + s * r);
        (p, normal, uv(p))
    });
}

/// A square column lofted through `(half width, height)` rings, its arrises rounded to `round`.
pub(super) fn column(mesh: &mut MeshData, base: Vec3, rings: &[(f32, f32)], round: f32) {
    // Courses are counted down from the springing, along the face, so that a moulding does not
    // stretch them.
    let top = rings.last().map_or(0.0, |(_, y)| SPRING - base.y - y);
    let on = elsewhere(base);
    for (n, pair) in rings.windows(2).enumerate() {
        let ((h0, y0), (h1, y1)) = (pair[0], pair[1]);
        let deep = |n: usize| {
            top + rings[n..]
                .windows(2)
                .map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1))
                .sum::<f32>()
        };
        let (v0, v1) = (deep(n), deep(n + 1));
        let slope = Vec2::new(y1 - y0, h0 - h1).normalize_or(Vec2::X);
        patch(mesh, (16, 1), |a, b| {
            // Four points to a side: across the flat, round the corner.
            let k = (a * 16.0).round() as u32;
            let (side, step) = (k / 4, k % 4);
            let h = h0 + (h1 - h0) * b;
            let y = y0 + (y1 - y0) * b;
            let turn = Quat::from_rotation_y(-(side as f32) * PI * 0.5);
            let flat = h - round;
            let (x, z, n) = match step {
                0 => (-flat, h, Vec3::Z),
                1 => (flat, h, Vec3::Z),
                2 => {
                    let d = round * std::f32::consts::FRAC_1_SQRT_2;
                    (flat + d, flat + d, Vec3::new(1.0, 0.0, 1.0).normalize())
                }
                _ => (h, flat, Vec3::X),
            };
            let n = turn * n;
            let u = on
                + side as f32 * 2.0 * h
                + match step {
                    0 => round,
                    1 => 2.0 * h - round,
                    2 => 2.0 * h,
                    _ => 2.0 * h + round * 0.6,
                };
            (
                base + turn * Vec3::new(x, 0.0, z) + Vec3::Y * y,
                (n * slope.x + Vec3::Y * slope.y).normalize_or(n),
                [u, v0 + (v1 - v0) * b],
            )
        });
    }
}

/// The groin vault over the bay centred on `(x, z)`: two barrels of radius [`SPAN`] / 2 crossing.
/// `eye` leaves a round hole of that radius at the crown.
/// `fine` cuts it for a close look.
pub(super) fn groin(mesh: &mut MeshData, x: f32, z: f32, eye: Option<f32>, fine: bool) {
    let r = SPAN * 0.5;
    for quarter in 0..4 {
        let turn = Quat::from_rotation_y(quarter as f32 * PI * 0.5);
        let (along, across) = (turn * Vec3::Z, turn * Vec3::X);
        patch(mesh, if fine { (36, 4) } else { (18, 2) }, |a, b| {
            let angle = a * PI;
            let side = -r * angle.cos();
            let mut start = side.abs();
            if let Some(hole) = eye
                && side.abs() < hole
            {
                start = start.max((hole * hole - side * side).sqrt());
            }
            let out = start + (r - start) * b;
            let p = Vec3::new(x, SPRING + r * angle.sin(), z) + across * side + along * out;
            let n = -(across * (side / r) + Vec3::Y * angle.sin());
            (
                p,
                n.normalize_or(Vec3::NEG_Y),
                [p.dot(along.abs()), over_arch(r, angle)],
            )
        });
    }
}

/// The rib between two bays: an arch spanning along `span`, as wide as a pier, its face standing
/// [`RIB`] proud of the vault.
pub(super) fn rib(mesh: &mut MeshData, centre: Vec3, span: Vec3, fine: bool) {
    let steps = if fine { 32 } else { 16 };
    let (outer, inner) = (SPAN * 0.5, SPAN * 0.5 - RIB);
    let depth = Vec3::Y.cross(span);
    let half = PIER * 0.5;
    let on = elsewhere(centre + span);
    let at = |angle: f32, radius: f32, off: f32| {
        centre
            + Vec3::Y * (SPRING + radius * angle.sin())
            + span * (-radius * angle.cos())
            + depth * off
    };
    patch(mesh, (steps, 1), |a, b| {
        let angle = a * PI;
        let off = half * (b * 2.0 - 1.0);
        let n = -(Vec3::Y * angle.sin() - span * angle.cos());
        (
            at(angle, inner, off),
            n,
            [off + half + on, over_arch(inner, angle)],
        )
    });
    for side in [-1.0, 1.0] {
        patch(mesh, (steps, 1), |a, b| {
            let angle = a * PI;
            let radius = inner + (outer - inner) * b;
            (
                at(angle, radius, half * side),
                depth * side,
                [radius - inner + 0.04 + on, over_arch(inner, angle)],
            )
        });
    }
}

/// A ring of cut blocks round `axis` at `centre` (a portal, a collar): from `inner` to `outer`
/// radius, standing from `back` to `face` along the axis, each block a little out of true.
pub(super) fn voussoirs(
    mesh: &mut MeshData,
    centre: Vec3,
    axis: Vec3,
    (inner, outer): (f32, f32),
    (back, face): (f32, f32),
    count: u32,
) {
    let turn = Quat::from_rotation_arc(Vec3::Y, axis);
    let gap = 0.005 / inner;
    for k in 0..count {
        let jitter = |salt: u32| (hash(k * 7 + salt) - 0.5) * 0.012;
        let (a0, a1) = (
            k as f32 / count as f32 * TAU + gap,
            (k + 1) as f32 / count as f32 * TAU - gap,
        );
        let (ri, ro) = (inner + jitter(1) * 0.3, outer + jitter(2));
        let (y0, y1) = (back, face + jitter(3));
        let e = 0.012;
        // The block's outline in (radius, height), its edges eased.
        let outline = [
            (ri, y0),
            (ri, y1 - e),
            (ri + e, y1),
            (ro - e, y1),
            (ro, y1 - e),
            (ro, y0),
        ];
        let spot = |r: f32, y: f32, a: f32| turn * Vec3::new(r * a.cos(), y, r * a.sin()) + centre;
        let mut along = 0.0;
        for pair in outline.windows(2) {
            let ((r0, h0), (r1, h1)) = (pair[0], pair[1]);
            let (dr, dh) = (r1 - r0, h1 - h0);
            let length = (dr * dr + dh * dh).sqrt();
            patch(mesh, (6, 1), |a, b| {
                let angle = a0 + (a1 - a0) * a;
                let (r, h) = (r0 + dr * b, h0 + dh * b);
                let n = Vec3::new(
                    -dh / length * angle.cos(),
                    dr / length,
                    -dh / length * angle.sin(),
                );
                (
                    spot(r, h, angle),
                    turn * n,
                    [angle * outer + k as f32 * 0.37, along + length * b],
                )
            });
            along += length;
        }
        for (a, way) in [(a0, 1.0), (a1, -1.0)] {
            patch(mesh, (1, 1), |u, v| {
                let n = Vec3::new(a.sin(), 0.0, -a.cos()) * way;
                (
                    spot(ri + (ro - ri) * u, y0 + (y1 - y0) * v, a),
                    turn * n,
                    [u * (ro - ri), v * (y1 - y0)],
                )
            });
        }
    }
}

/// A round pipe wall along `axis` from `back` to `face`, seen from inside (`inward`) or outside.
pub(super) fn bore(
    mesh: &mut MeshData,
    centre: Vec3,
    axis: Vec3,
    radius: f32,
    (back, face): (f32, f32),
    inward: bool,
) {
    let turn = Quat::from_rotation_arc(Vec3::Y, axis);
    patch(mesh, (48, 1), |a, b| {
        let angle = a * TAU;
        let out = Vec3::new(angle.cos(), 0.0, angle.sin());
        let y = back + (face - back) * b;
        let n = if inward { -out } else { out };
        (
            centre + turn * (out * radius + Vec3::Y * y),
            turn * n,
            [y, angle * radius],
        )
    });
}

/// Courses are counted from the springing for the whole hall, down the piers and up the arches, so
/// that what the water has left on them lies at one height everywhere: `v` at `angle` round an
/// arch of `radius`, the same from either foot.
fn over_arch(radius: f32, angle: f32) -> f32 {
    -radius * angle.min(PI - angle)
}

/// Where along the brickwork what stands at `p` is cut from: whole bricks on, so that no two piers
/// show the same ones or have aged alike. The piers by the streams are cut from the green end.
fn elsewhere(p: Vec3) -> f32 {
    let green = GREEN
        .iter()
        .position(|g| g.distance(Vec2::new(p.x, p.z)) < 0.1);
    if let Some(k) = green {
        return k as f32 * 0.9;
    }
    let n = (p.x * 4.0 + 400.0) as u32 * 977 + (p.z * 4.0 + 400.0) as u32 * 13;
    5.4 + (hash(n) * 44.0).floor() * 0.225
}

/// A hash of `n` in `0..1`: the level's only chance.
pub(super) fn hash(n: u32) -> f32 {
    let mut x = n.wrapping_mul(0x9e37_79b1) ^ 0x5bd1_e995;
    x ^= x >> 15;
    x = x.wrapping_mul(0x85eb_ca77);
    x ^= x >> 13;
    x = x.wrapping_mul(0xc2b2_ae3d);
    x ^= x >> 16;
    (x & 0x00ff_ffff) as f32 / 16_777_216.0
}

/// `low..high` by [`hash`].
pub(super) fn between(n: u32, low: f32, high: f32) -> f32 {
    low + (high - low) * hash(n)
}

/// Bars, boards and stones whose edges need only a chamfer.
pub(super) trait Plain {
    /// A block of `size` with its edges cut back by `radius`.
    fn plain(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self;
}

impl Plain for crate::interact::kit::Parts {
    fn plain(&mut self, size: Vec3, radius: f32, at: Vec3, rotation: Quat) -> &mut Self {
        self.add(
            &crate::assets::uv::rounded_box_m(size, radius, 1),
            Mat4::from_rotation_translation(rotation, at),
        )
    }
}
