//! Mushrooms as high as houses. The light of the rose comes through their caps, and one sees every gill.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::register;
use crate::links::meshkit::{hash1, noise, smooth};

/// Their picture: above, the skin of the cap from its edge to its middle; under that the gills from the
/// stem to the edge; and the stem at the bottom.
fn skin() -> Texture2D {
    const WIDE: u32 = 1024;
    const HIGH: u32 = 512;
    let mut texels = Vec::with_capacity((WIDE * HIGH * 4) as usize);
    let mix =
        |a: [f32; 3], b: [f32; 3], t: f32| Vec3::from(a).lerp(Vec3::from(b), t.clamp(0.0, 1.0));
    for y in 0..HIGH {
        let v = y as f32 / HIGH as f32;
        for x in 0..WIDE {
            let u = x as f32 / WIDE as f32;
            let grain =
                noise(u * 210.0, v * 90.0, 971) * 0.5 + noise(u * 61.0, v * 33.0, 972) * 0.5;
            let color = if v < 0.5 {
                // The cap: rust and rose, paler at its hem, with the rags of its veil on it.
                let up = 1.0 - v * 2.0;
                let base = mix([0.80, 0.34, 0.20], [0.46, 0.10, 0.09], up);
                let hem = smooth(0.13, 0.0, up);
                let streaks = 0.86 + 0.24 * noise(u * 330.0, up * 5.0, 973);
                let around = (12.0 + 34.0 * (1.0 - up)).floor();
                let cell = (u * around, up * 9.0);
                let id = (cell.0.floor() * 57.0 + cell.1.floor() * 131.0) as u32;
                let off = Vec2::new(
                    cell.0.fract() - 0.3 - 0.4 * hash1(id, 974),
                    cell.1.fract() - 0.3 - 0.4 * hash1(id, 975),
                )
                .length();
                let rag = smooth(0.30, 0.20, off + 0.16 * (grain - 0.5))
                    * f32::from(u8::from(hash1(id, 976) < 0.46));
                (base * streaks)
                    .lerp(Vec3::new(0.86, 0.66, 0.50), hem * 0.7)
                    .lerp(Vec3::new(0.93, 0.87, 0.76), rag)
            } else if v < 0.82 {
                // Gills: every other one goes only half way in.
                let out = (v - 0.5) / 0.32;
                let blade = |many: f32| ((u * many).fract() - 0.5).abs() * 2.0;
                let long = smooth(0.18, 0.62, blade(96.0));
                let short = smooth(0.18, 0.62, ((u * 96.0 + 0.5).fract() - 0.5).abs() * 2.0);
                let depth = long * (1.0 - (1.0 - short) * smooth(0.35, 0.5, out));
                mix([0.34, 0.13, 0.08], [0.96, 0.78, 0.58], 0.15 + 0.85 * depth)
                    * (0.88 + 0.2 * grain)
            } else {
                let up = (v - 0.82) / 0.18;
                let fibres = noise(u * 150.0, up * 4.0, 977);
                mix(
                    [0.88, 0.78, 0.64],
                    [0.60, 0.47, 0.36],
                    up * 0.6 + 0.5 * fibres,
                ) * (0.9 + 0.2 * grain)
            };
            for c in color.to_array() {
                texels.push((c.clamp(0.0, 1.0) * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(WIDE, HIGH, texels)
}

/// One, a metre high, with `round` sides.
fn mushroom(round: u16) -> MeshData {
    // The stem from the ground, the gills out to the hem, and the cap from there to its top: how far out,
    // how high, and where in the picture.
    const LINE: [&[(f32, f32, f32)]; 3] = [
        &[
            (0.100, 0.00, 0.99),
            (0.074, 0.10, 0.95),
            (0.056, 0.35, 0.92),
            (0.050, 0.62, 0.87),
            (0.062, 0.84, 0.83),
        ],
        &[
            (0.060, 0.835, 0.51),
            (0.170, 0.800, 0.58),
            (0.290, 0.742, 0.68),
            (0.400, 0.665, 0.80),
        ],
        &[
            (0.400, 0.662, 0.49),
            (0.424, 0.672, 0.47),
            (0.418, 0.715, 0.42),
            (0.372, 0.800, 0.33),
            (0.285, 0.890, 0.22),
            (0.165, 0.962, 0.11),
            (0.000, 1.000, 0.005),
        ],
    ];
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for (part, line) in LINE.into_iter().enumerate() {
        let first = mesh.vertices.len() as u16;
        for (j, (r, y, v)) in line.iter().enumerate() {
            let a = line[j.saturating_sub(1)];
            let b = line[(j + 1).min(line.len() - 1)];
            let on = Vec2::new(b.0 - a.0, b.1 - a.1).normalize_or(Vec2::Y);
            for i in 0..=round {
                let t = f32::from(i) / f32::from(round);
                let (sin, cos) = (t * TAU).sin_cos();
                // The hem hangs a little unevenly.
                let sags = if part == 0 {
                    0.0
                } else {
                    0.018 * r / 0.42 * (t * TAU * 3.0).sin()
                };
                let out = Vec3::new(cos, 0.0, sin);
                let normal = (out * on.y - Vec3::Y * on.x).normalize_or(Vec3::Y);
                let at = out * *r + Vec3::Y * (y + sags);
                (mesh.vertices).push(Vertex::new(at.to_array(), normal.to_array(), [t, *v]));
            }
        }
        let row = round + 1;
        for j in 0..line.len() as u16 - 1 {
            for i in 0..round {
                let p = first + j * row + i;
                (mesh.indices).extend([p, p + row, p + 1, p + 1, p + row, p + row + 1]);
            }
        }
    }
    mesh
}

/// All of them, each at its place and as large as that says.
pub fn grow(scene: &mut Scene, places: Vec<Mat4>) {
    let picture = register(scene, &skin());
    let stuff = StandardMaterial::new([1.0; 3], 0.0, 0.62)
        .with_albedo_map(picture)
        .with_double_sided(true)
        .with_translucency(0.55, 0xff9a5a);
    scene.add_instanced_mesh(
        InstancedMesh::from_matrices(Geometry::custom(mushroom(40)), stuff, places)
            .with_screen_height_lod(0.12, Geometry::custom(mushroom(14)))
            .with_name("again-caps")
            .with_pickable(false),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its normals look out of it: the cap's up, the gills' down.
    #[test]
    fn a_mushroom_is_right_side_out() {
        let mesh = mushroom(16);
        for v in &mesh.vertices {
            let p = Vec3::from(v.pos);
            if v.uv[1] < 0.35 {
                assert!(v.normal[1] > 0.0, "{p}");
            }
            if (0.55..0.75).contains(&v.uv[1]) {
                assert!(v.normal[1] < 0.0, "{p}");
            }
        }
    }
}
