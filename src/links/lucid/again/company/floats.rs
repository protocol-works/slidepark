//! What everybody floats on: beds and rings of striped vinyl, two doors, and a bath with its foam still
//! on. All in one material, whose picture is a row of paints.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::register;
use crate::interact::kit::{Parts, plain};
use crate::links::meshkit::{hash1, smooth};

/// What somebody floats on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Float {
    /// An airbed with its back up.
    Bed,
    Ring,
    Door,
    Bath,
}

/// The paints, each two colours in stripes.
const PAINTS: [(u32, u32); 13] = [
    (0xd8432f, 0xf4ead8),
    (0x1f8f94, 0xf4ead8),
    (0xf0b429, 0xf6efe0),
    (0xf07a2c, 0xf6efe0),
    (0xe8689c, 0xf6efe0),
    (0xf7d447, 0xf7d447),
    (0x2f6a52, 0x2a5f4a),
    (0x356a9a, 0x2f608c),
    (0xf1ece0, 0xf1ece0),
    (0xb98a3a, 0xb98a3a),
    (0xffffff, 0xf6f8fa),
    (0xe03a34, 0xe03a34),
    (0xd8d0c4, 0xd8d0c4),
];
pub const GREEN: usize = 6;
const ENAMEL: usize = 8;
const BRASS: usize = 9;
const FOAM: usize = 10;
const RED: usize = 11;
const THREAD: usize = 12;

/// Their picture: along `u` ten stripes, along `v` one paint after the other.
fn paints() -> Texture2D {
    const WIDE: u32 = 320;
    const ROW: u32 = 16;
    let mut texels = Vec::with_capacity((WIDE * ROW * 4) as usize * PAINTS.len());
    for (one, two) in PAINTS {
        for y in 0..ROW {
            for x in 0..WIDE {
                let stripe = x as f32 / WIDE as f32 * 10.0;
                let near = (stripe.fract() - 0.5).abs() * 2.0;
                let hex = if (stripe as u32).is_multiple_of(2) {
                    one
                } else {
                    two
                };
                // The seams are welded and a little darker, and the sun has been at the rest.
                let worn = 0.94 + 0.06 * hash1(x / 3 + y * 131, one)
                    - if one == two {
                        0.0
                    } else {
                        0.16 * smooth(0.90, 1.0, near)
                    };
                for shift in [16, 8, 0] {
                    texels.push((((hex >> shift) & 0xff) as f32 * worn).min(255.0) as u8);
                }
                texels.push(255);
            }
        }
    }
    Texture2D::from_rgba8(WIDE, ROW * PAINTS.len() as u32, texels)
}

/// What all of it is made of.
pub fn vinyl(scene: &mut Scene) -> StandardMaterial {
    let picture = register(scene, &paints());
    let mut material = plain(0xffffff, 0.40, 0.0).with_clearcoat(0.35, 0.25);
    material.albedo_map = Some(picture);
    material
}

/// A closed skin: `at` is where the point `(u, v)` of it is, both `0.0..=1.0`, in so many steps, with
/// `turns` times the stripes along `u` in `paint`.
fn skin(
    (across, down): (u16, u16),
    paint: usize,
    stripes: f32,
    at: impl Fn(f32, f32) -> Vec3,
) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=down {
        for i in 0..=across {
            let (u, v) = (i as f32 / across as f32, j as f32 / down as f32);
            let e = 0.004;
            let along = at(u + e, v) - at(u - e, v);
            let over = at(u, (v + e).min(1.0)) - at(u, (v - e).max(0.0));
            let normal = along.cross(over).normalize_or(Vec3::Y);
            let row = (paint as f32 + 0.5) / PAINTS.len() as f32;
            let uv = [u * stripes, row];
            mesh.vertices
                .push(Vertex::new(at(u, v).to_array(), normal.to_array(), uv));
        }
    }
    let row = across + 1;
    for j in 0..down {
        for i in 0..across {
            let a = j * row + i;
            mesh.indices
                .extend([a, a + 1, a + row + 1, a, a + row + 1, a + row]);
        }
    }
    mesh
}

/// `mesh` in one of the paints.
fn painted(mut mesh: MeshData, paint: usize) -> MeshData {
    for v in &mut mesh.vertices {
        v.uv = [
            v.uv[0].rem_euclid(1.0),
            (paint as f32 + 0.5) / PAINTS.len() as f32,
        ];
    }
    mesh
}

/// Half as wide as an airbed is, and as thick.
const BED: (f32, f32) = (0.39, 0.085);

/// `-Z` is ahead; the back is up at `+Z`.
fn bed(paint: usize) -> MeshData {
    let path = |v: f32| {
        // Metres along it, from the foot end.
        let on = v * 1.98;
        let bends = smooth(1.05, 1.42, on);
        let back = (on - 1.24).max(0.0);
        let flat = Vec3::new(0.0, 0.055, -1.12 + on.min(1.24));
        (flat + Vec3::new(0.0, 0.74, 0.67) * back, 0.83 * bends)
    };
    skin((60, 40), paint, 1.0, |u, v| {
        let (middle, up) = path(v);
        let a = u * TAU;
        let ends = (1.0 - (2.0 * v - 1.0).abs().powf(9.0)).max(0.0).sqrt();
        // Five tubes side by side, blown up hard, and a pillow.
        let x = a.cos().signum() * a.cos().abs().powf(0.55);
        let tubes = 0.72 + 0.34 * (x * 2.5 * PI).cos().abs().sqrt();
        let pillow = 1.0 + 0.7 * smooth(0.86, 0.95, v) * smooth(1.01, 0.95, v);
        let y = a.sin().signum() * a.sin().abs().powf(0.6) * tubes * pillow;
        let (sin, cos) = up.sin_cos();
        let over = Vec3::new(0.0, cos, -sin);
        middle + Vec3::X * (BED.0 * x * (0.25 + 0.75 * ends)) + over * (BED.1 * y * ends)
    })
}

fn ring(paint: usize) -> MeshData {
    skin((72, 20), paint, 1.0, |u, v| {
        let (a, b) = (-u * TAU, v * TAU);
        let out = 0.43 + 0.165 * b.cos();
        Vec3::new(out * a.cos(), 0.07 + 0.165 * b.sin(), out * a.sin())
    })
}

/// A door of the park, lying on its back.
fn door(paint: usize) -> MeshData {
    let mut all = Parts::new();
    let mut wood = Parts::new();
    wood.block(
        Vec3::new(0.92, 0.055, 2.06),
        0.008,
        Vec3::Y * 0.045,
        Quat::IDENTITY,
    );
    for (z, long) in [(-0.56, 0.72), (0.50, 0.86)] {
        for side in [-1.0_f32, 1.0] {
            let middle = Vec3::new(side * 0.205, 0.076, z);
            wood.block(
                Vec3::new(0.24, 0.014, long - 0.10),
                0.006,
                middle,
                Quat::IDENTITY,
            );
            for (size, at) in [
                (Vec3::new(0.33, 0.022, 0.026), Vec3::Z * 0.5 * long),
                (Vec3::new(0.33, 0.022, 0.026), Vec3::Z * -0.5 * long),
                (Vec3::new(0.026, 0.022, long), Vec3::X * 0.165),
                (Vec3::new(0.026, 0.022, long), Vec3::X * -0.165),
            ] {
                wood.block(size, 0.006, middle + at, Quat::IDENTITY);
            }
        }
    }
    all.add(&painted(wood.mesh(), paint), Mat4::IDENTITY);
    let mut brass = Parts::new();
    brass
        .block(
            Vec3::new(0.06, 0.012, 0.22),
            0.004,
            Vec3::new(0.40, 0.077, 0.02),
            Quat::IDENTITY,
        )
        .rod(
            Vec3::new(0.40, 0.07, 0.06),
            Vec3::new(0.40, 0.125, 0.06),
            0.011,
            10,
        )
        .rod(
            Vec3::new(0.41, 0.125, 0.06),
            Vec3::new(0.29, 0.125, 0.06),
            0.010,
            10,
        );
    all.add(&painted(brass.mesh(), BRASS), Mat4::IDENTITY);
    all.mesh()
}

/// A bath on its way down the river, its taps ahead.
fn bath() -> MeshData {
    // Out from the plug, over the lip and in again: shares of its half sizes, and heights.
    const SIDE: [(f32, f32); 9] = [
        (0.02, -0.30),
        (0.62, -0.28),
        (0.86, -0.10),
        (0.97, 0.34),
        (1.09, 0.40),
        (1.03, 0.45),
        (0.93, 0.38),
        (0.78, -0.06),
        (0.02, -0.14),
    ];
    let mut all = Parts::new();
    let shell = skin((48, 32), ENAMEL, 1.0, |u, v| {
        let on = v.clamp(0.0, 1.0) * (SIDE.len() - 1) as f32;
        let k = (on as usize).min(SIDE.len() - 2);
        let (a, b) = (SIDE[k], SIDE[k + 1]);
        let t = on - k as f32;
        let (out, y) = (a.0 + (b.0 - a.0) * t, a.1 + (b.1 - a.1) * t);
        let a = -u * TAU;
        // The end one leans on is higher.
        let high = 0.10 * smooth(0.2, 1.0, a.sin()) * smooth(0.0, 0.4, y);
        Vec3::new(0.42 * out * a.cos(), y + high, 0.84 * out * a.sin())
    });
    all.add(&shell, Mat4::IDENTITY);
    let mut foam = Parts::new();
    for k in 0..64_u32 {
        let (a, r) = (hash1(k, 5) * TAU, hash1(k, 6).sqrt() * 0.88);
        let size = 0.045 + 0.075 * hash1(k, 7);
        foam.egg(
            Vec3::splat(size),
            Vec3::new(
                0.40 * r * a.cos(),
                0.24 + 0.10 * hash1(k, 8) * (1.2 - r),
                0.78 * r * a.sin(),
            ),
            Quat::IDENTITY,
        );
    }
    all.add(&painted(foam.mesh(), FOAM), Mat4::IDENTITY);
    let mut taps = Parts::new();
    for x in [-0.09_f32, 0.09] {
        taps.rod(
            Vec3::new(x, 0.38, -0.88),
            Vec3::new(x, 0.56, -0.88),
            0.017,
            10,
        )
        .rod(
            Vec3::new(x - 0.05, 0.57, -0.88),
            Vec3::new(x + 0.05, 0.57, -0.88),
            0.010,
            8,
        );
    }
    taps.bent(
        &[
            Vec3::new(0.0, 0.44, -0.90),
            Vec3::new(0.0, 0.58, -0.86),
            Vec3::new(0.0, 0.58, -0.76),
            Vec3::new(0.0, 0.52, -0.73),
        ],
        0.018,
        10,
    );
    all.add(&painted(taps.mesh(), BRASS), Mat4::IDENTITY);
    all.mesh()
}

impl Float {
    /// It, in one of the paints.
    pub fn mesh(self, paint: usize) -> MeshData {
        match self {
            Self::Bed => bed(paint),
            Self::Ring => ring(paint),
            Self::Door => door(paint),
            Self::Bath => bath(),
        }
    }

    /// Where the hips of somebody on it are, or their feet if they stand, and how far they lean back.
    pub fn holds(self) -> (Vec3, f32) {
        match self {
            Self::Bed => (Vec3::new(0.0, 0.235, -0.02), 0.66),
            Self::Ring => (Vec3::new(0.0, 0.085, 0.10), 0.62),
            Self::Door => (Vec3::new(0.0, 0.075, 0.05), 0.0),
            Self::Bath => (Vec3::new(0.0, 0.10, 0.34), 0.34),
        }
    }
}

/// A balloon on its thread: the end of that is where it is held.
pub fn balloon() -> MeshData {
    let mut all = Parts::new();
    let mut skin = Parts::new();
    skin.egg(Vec3::new(0.15, 0.185, 0.15), Vec3::Y * 0.98, Quat::IDENTITY)
        .cone(Vec3::Y * 0.80, Vec3::Y * 0.77, 0.006, 0.022, 10);
    all.add(&painted(skin.mesh(), RED), Mat4::IDENTITY);
    let mut thread = Parts::new();
    thread.rod(Vec3::Y * -0.05, Vec3::Y * 0.79, 0.0022, 5);
    all.add(&painted(thread.mesh(), THREAD), Mat4::IDENTITY);
    all.mesh()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Everything floats: some of it is over the water and some of it under, and it is no larger than
    /// the room that is kept for it.
    #[test]
    fn they_float() {
        for float in [Float::Bed, Float::Ring, Float::Door, Float::Bath] {
            let mesh = float.mesh(0);
            let (mut low, mut high) = (Vec3::MAX, Vec3::MIN);
            for v in &mesh.vertices {
                let p = Vec3::from(v.pos);
                assert!(p.is_finite());
                (low, high) = (low.min(p), high.max(p));
            }
            assert!(low.y < 0.03 && high.y > 0.05, "{float:?} {low} {high}");
            assert!(high.x - low.x < 1.25 && high.z - low.z < 2.3, "{float:?}");
            assert!(mesh.triangle_count() < 20_000, "{}", mesh.triangle_count());
            // The normals of the closed ones look outwards.
            let out = (mesh.vertices.iter())
                .filter(|v| v.normal[1] * (v.pos[1] - 0.06) > 0.0)
                .count();
            if matches!(float, Float::Bed | Float::Ring) {
                assert!(out * 10 > mesh.vertices.len() * 7, "{float:?} {out}");
            }
        }
    }
}
