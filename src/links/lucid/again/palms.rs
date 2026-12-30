//! Palms: a ringed trunk that leans a little, and a crown of feathered leaves.

use std::f32::consts::TAU;

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::register;
use crate::links::meshkit::{hash1, noise, smooth};
use crate::zone::{BuildCtx, BuildResult};

/// How high one is, in metres.
const HIGH: f32 = 12.5;

/// How the middle of its trunk goes, `t` from its foot to its crown.
fn stem(t: f32) -> Vec3 {
    Vec3::new(1.7 * t * t, HIGH * t, 0.5 * (t * 2.6).sin())
}

/// Its trunk with `round` sides.
fn trunk(round: u16, rows: u16) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for j in 0..=rows {
        let t = f32::from(j) / f32::from(rows);
        // Thick at its foot, and a ring where every old leaf was.
        let r = 0.30 - 0.12 * smooth(0.0, 0.3, t) + 0.05 * smooth(0.10, 0.0, t);
        let r = r + if j % 2 == 0 { 0.022 } else { 0.0 };
        for i in 0..=round {
            let a = f32::from(i) / f32::from(round) * TAU;
            let n = Vec3::new(a.cos(), 0.0, a.sin());
            let uv = [f32::from(i) / f32::from(round) * 2.0, t * HIGH * 0.8];
            mesh.vertices
                .push(Vertex::new((stem(t) + n * r).to_array(), n.to_array(), uv));
        }
    }
    let row = round + 1;
    for j in 0..rows {
        for i in 0..round {
            let p = j * row + i;
            (mesh.indices).extend([p, p + row, p + 1, p + 1, p + row, p + row + 1]);
        }
    }
    mesh
}

/// Its crown: so many leaves with so many pairs of blades, each blade in so many pieces.
fn crown(leaves: u32, pairs: u32, pieces: u16) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    let top = stem(1.0);
    for k in 0..leaves {
        let h = |seed: u32| hash1(k, seed);
        // The young ones stand up, and the old ones hang.
        let age = k as f32 / leaves as f32;
        let a = k as f32 * 2.399 + 0.5 * h(841);
        let out = Vec3::new(a.cos(), 0.0, a.sin());
        let long = 4.4 + 1.2 * h(842);
        let (rise, falls) = (3.4 - 3.0 * age, 3.2 + 2.4 * age);
        let rib = |t: f32| top + out * (long * t) + Vec3::Y * (rise * t - falls * t * t);
        let across = out.cross(Vec3::Y);
        for j in 0..pairs {
            let t = 0.10 + 0.90 * j as f32 / pairs as f32;
            let on = (rib(t + 0.02) - rib(t)).normalize_or(out);
            let up = across.cross(on).normalize_or(Vec3::Y);
            let reach = 1.25 * (1.0 - 0.75 * t * t) * (0.45 + 0.55 * smooth(0.0, 0.3, t));
            let half = 0.45 * long * 0.9 / pairs as f32;
            for side in [-1.0_f32, 1.0] {
                let to = (across * side + on * 0.85 - up * 0.18).normalize_or(on);
                let wide = to.cross(up).normalize_or(on) * half;
                let first = mesh.vertices.len() as u16;
                for n in 0..=pieces {
                    let v = f32::from(n) / f32::from(pieces);
                    let thin = (1.0 - v * v) * 0.95 + 0.05;
                    let at = rib(t) + to * (reach * v) - Vec3::Y * (0.55 * reach * v * v);
                    for u in [-1.0_f32, 1.0] {
                        mesh.vertices.push(Vertex::new(
                            (at + wide * (u * thin)).to_array(),
                            up.to_array(),
                            [0.5 + 0.5 * u, v],
                        ));
                    }
                }
                for n in 0..pieces {
                    let p = first + 2 * n;
                    (mesh.indices).extend([p, p + 1, p + 2, p + 1, p + 3, p + 2]);
                }
            }
        }
    }
    mesh
}

/// What a blade looks like: along `v` from the rib to its tip.
fn blade() -> Texture2D {
    const WIDE: u32 = 32;
    const LONG: u32 = 128;
    let mut texels = Vec::with_capacity((WIDE * LONG * 4) as usize);
    for y in 0..LONG {
        let v = y as f32 / LONG as f32;
        for x in 0..WIDE {
            let u = x as f32 / WIDE as f32;
            let rib = smooth(0.14, 0.0, (u - 0.5).abs());
            let grain = 0.82 + 0.3 * noise(u * 14.0, v * 5.0, 846);
            let dry = smooth(0.80, 1.0, v + 0.12 * noise(u * 5.0, v * 9.0, 847));
            let green = Vec3::new(0.25, 0.46, 0.17).lerp(Vec3::new(0.40, 0.58, 0.22), v);
            let color = (green * grain)
                .lerp(Vec3::new(0.62, 0.64, 0.34), 0.6 * rib)
                .lerp(Vec3::new(0.66, 0.52, 0.28), dry);
            for c in color.to_array() {
                texels.push((c.clamp(0.0, 1.0) * 255.0) as u8);
            }
            texels.push(255);
        }
    }
    Texture2D::from_rgba8(WIDE, LONG, texels)
}

/// Plants one at each of `places`.
pub fn plant(scene: &mut Scene, ctx: &mut BuildCtx<'_>, places: Vec<Mat4>) -> BuildResult<()> {
    let bark = ctx.material(scene, "bark", 1.0)?.with_color_hex(0xd8bfa0);
    let picture = register(scene, &blade());
    let leaf = StandardMaterial::new([1.0; 3], 0.0, 0.55)
        .with_albedo_map(picture)
        .with_double_sided(true)
        .with_translucency(0.6, 0xc4dc6a);
    let mut stand = |(near, far): (MeshData, MeshData), look, places, casts| {
        scene.add_instanced_mesh(
            InstancedMesh::from_matrices(Geometry::custom(near), look, places)
                .with_screen_height_lod(0.22, Geometry::custom(far))
                .with_name("again-palms")
                .with_cast_shadow(casts)
                .with_pickable(false),
        );
    };
    stand((trunk(12, 40), trunk(6, 8)), bark, places.clone(), true);
    stand((crown(17, 26, 3), crown(17, 13, 1)), leaf, places, false);
    Ok(())
}
