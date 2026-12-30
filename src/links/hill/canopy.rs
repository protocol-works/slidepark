//! Closed woodland beyond the trees that are planted one by one. From far off a wood is not
//! trees but one surface: the tops of its crowns, lumpy, following the ground underneath and
//! paling with the haze. It is drawn as that surface, a shell over the ground at crown
//! height, and the single trees along its edge and poking through it give it a silhouette.

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{noise, smooth};
use super::clear::Field;
use super::flora::woodland;
use super::terrain::{self, ground};
use super::veg;
use crate::assets::register;
use crate::zone::{BuildCtx, BuildResult};

/// Single trees stop and the shell starts this far from where the camera passes.
pub(super) const START: f32 = 82.0;
/// Spacing of the shell's grid, metres: a crown is about two of them across.
const STEP: f32 = 4.0;
/// The canopy texture shows this many metres of forest.
const TILE: f32 = 30.0;

/// How much of a closed wood stands at a place that the camera never comes near: 0 to 1.
pub(super) fn closed(camera: &Field, x: f32, z: f32) -> f32 {
    // The edge of what is drawn this way wanders, so that it never shows as a line.
    let start = START + 12.0 * noise(x / 13.0, z / 13.0, 140);
    smooth(0.10, 0.62, woodland(x, z)) * smooth(start - 14.0, start + 14.0, camera.at(x, z))
}

/// Height of the crowns' tops over the ground at a place in a closed wood.
fn crowns(x: f32, z: f32) -> f32 {
    let stand = 12.0 + 5.0 * noise(x / 46.0, z / 46.0, 141);
    let lump = 1.0 - (2.0 * noise(x / 7.5, z / 7.5, 142) - 1.0).abs();
    stand + 3.4 * lump + 1.2 * noise(x / 3.1, z / 3.1, 143)
}

/// The shell's surface at a place, and how closed the wood is there.
fn surface(camera: &Field, x: f32, z: f32) -> (Vec3, f32) {
    let m = closed(camera, x, z);
    (Vec3::new(x, ground(x, z) + crowns(x, z) * m - 0.6, z), m)
}

/// Adds the canopy over the site's own woods, and over the hills round it.
pub(super) fn add_canopy(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    camera: &Field,
) -> BuildResult<()> {
    let albedo = veg::mipped(ctx, "veg_canopy.jpg", 8, TextureWrap::Repeat)?;
    let mut material = StandardMaterial::new([0.86, 0.90, 0.84], 0.0, 1.0)
        .with_albedo_map(register(scene, &albedo))
        .with_hex_tiling(true);
    material.rim = 0.0;

    let (west, east, north, south) = terrain::BOUNDS;
    let (cols, rows) = (
        ((east - west) / STEP) as usize,
        ((south - north) / STEP) as usize,
    );
    // In bands across the slope, each small enough to index.
    const BAND: usize = 48;
    for band in 0..rows.div_ceil(BAND) {
        let mut mesh = MeshData::new(Vec::new(), Vec::new());
        let first = band * BAND;
        let last = (first + BAND).min(rows);
        let mut index = vec![u16::MAX; (cols + 1) * (BAND + 1)];
        for k in first..last {
            for i in 0..cols {
                let corners = [(i, k), (i + 1, k), (i, k + 1), (i + 1, k + 1)];
                let place =
                    |(i, k): (usize, usize)| (west + i as f32 * STEP, north + k as f32 * STEP);
                if !corners.iter().any(|&c| {
                    let (x, z) = place(c);
                    closed(camera, x, z) > 0.03
                }) {
                    continue;
                }
                let mut quad = [0_u16; 4];
                for (n, &(ci, ck)) in corners.iter().enumerate() {
                    let slot = &mut index[(ck - first) * (cols + 1) + ci];
                    if *slot == u16::MAX {
                        let (x, z) = place((ci, ck));
                        let (p, _) = surface(camera, x, z);
                        let e = STEP * 0.5;
                        let slope_x = surface(camera, x + e, z).0.y - surface(camera, x - e, z).0.y;
                        let slope_z = surface(camera, x, z + e).0.y - surface(camera, x, z - e).0.y;
                        // Softer than the surface really is: crowns are round, not faceted.
                        let n = Vec3::new(-slope_x, 2.0 * e * 4.0, -slope_z).normalize_or(Vec3::Y);
                        *slot = mesh.vertices.len() as u16;
                        mesh.vertices.push(Vertex::new(
                            p.to_array(),
                            n.to_array(),
                            [x / TILE, z / TILE],
                        ));
                    }
                    quad[n] = *slot;
                }
                let [a, b, c, d] = quad;
                mesh.indices.extend([a, c, b, b, c, d]);
            }
        }
        if !mesh.indices.is_empty() {
            scene.add(
                Mesh::new(Geometry::custom(mesh), material)
                    .with_name("canopy")
                    .with_pickable(false)
                    .with_cast_shadow(false)
                    .with_receive_shadow(false),
            );
        }
    }

    // The hills round the site are wooded to their crests: the same surface, a little over
    // the ground, with deeper woodland colour and larger hex-tiled grain so far ridges read
    // softly through the valley haze.
    let mut hills = terrain::far_hills();
    for v in &mut hills.vertices {
        let (x, z) = (v.pos[0], v.pos[2]);
        v.pos[1] += 4.0 + 9.0 * noise(x / 23.0, z / 23.0, 144);
        v.uv = [x / (TILE * 2.4), z / (TILE * 2.4)];
        v.normal = (Vec3::from(v.normal) + Vec3::Y * 1.4)
            .normalize()
            .to_array();
    }
    let mut far_material = material;
    far_material.color = [0.64, 0.74, 0.64];
    scene.add(
        Mesh::new(Geometry::custom(hills), far_material)
            .with_name("canopy-hills")
            .with_pickable(false)
            .with_cast_shadow(false)
            .with_receive_shadow(false),
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crowns_stand_at_tree_height_and_the_shell_lies_on_open_ground() {
        for i in 0..400 {
            let (x, z) = (i as f32 * 1.7 - 300.0, i as f32 * 0.9);
            let h = crowns(x, z);
            assert!((10.0..24.0).contains(&h), "{h}");
        }
        // Nothing is closed where the camera passes.
        let near = Field::sample(|_, _| 0.0);
        let far = Field::sample(|_, _| 500.0);
        let (mut open, mut wooded) = (0, 0);
        for i in 0..400 {
            let (x, z) = (i as f32 * 1.1 - 220.0, 300.0 + (i % 7) as f32 * 9.0);
            assert!(closed(&near, x, z) < 1e-6);
            if closed(&far, x, z) > 0.9 {
                wooded += 1;
            } else {
                open += 1;
            }
            let (p, m) = surface(&far, x, z);
            assert!(p.y >= ground(x, z) - 0.7 && p.y <= ground(x, z) + 24.0 * m.max(0.05));
        }
        assert!(wooded > 50, "{wooded} wooded, {open} open");
    }
}
