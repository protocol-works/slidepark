//! What every plant on the hill is made of: the leaf and meadow atlases, cards cut from them,
//! and instancing.
//!
//! The mip-maps the renderer would make for a cut-out texture average its alpha away, so a tree
//! thins to nothing with distance. The atlases here are loaded with a mip chain of their own,
//! each level's alpha rescaled until as much of it passes the cut-off as in the full-size image.
//! The engine's alpha-to-coverage keeps distant cut-outs dense in the same way, so on top of
//! these mips it would thicken them twice: only the near trees use it, for their edges.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use relic::core::Vertex;
use relic::prelude::*;

use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// The yellow-green of sunlight through a leaf (sRGB).
pub(super) const LEAF_GLOW: u32 = 0xc4dc6a;

/// The alpha below which a card is cut away.
pub(super) const CUTOFF: f32 = 0.42;

/// An atlas of cut-outs and the material that draws them.
#[derive(Clone, Copy)]
pub(super) struct Atlas {
    pub material: StandardMaterial,
    cols: u32,
    rows: u32,
}

impl Atlas {
    /// The UV rectangle `[u0, v0, u1, v1]` of a cell, drawn in a little so that the coarsest
    /// mip level stored does not reach into its neighbours.
    pub(super) fn cell(&self, col: u32, row: u32) -> [f32; 4] {
        let (w, h) = (1.0 / self.cols as f32, 1.0 / self.rows as f32);
        let (u, v) = ((col % self.cols) as f32 * w, (row % self.rows) as f32 * h);
        [u + w * 0.02, v + h * 0.02, u + w * 0.98, v + h * 0.98]
    }
}

/// An atlas with the given cell layout over any texture, for tests of mesh builders.
#[cfg(test)]
pub(super) fn test_atlas(texture: TextureId, (cols, rows): (u32, u32)) -> Atlas {
    Atlas {
        material: StandardMaterial::new([1.0; 3], 0.0, 1.0).with_albedo_map(texture),
        cols,
        rows,
    }
}

/// The share of `alpha` values that pass the cut-off after scaling by `scale`.
fn coverage(alpha: &[f32], scale: f32) -> f32 {
    let passing = alpha.iter().filter(|a| **a * scale >= CUTOFF).count();
    passing as f32 / alpha.len().max(1) as f32
}

/// Halves an RGBA image held as `f32`, averaging colour by plain mean: the colour under the
/// transparent parts of these atlases is already that of the nearest leaf.
fn halve(src: &[f32], (w, h): (usize, usize)) -> (Vec<f32>, (usize, usize)) {
    let (nw, nh) = ((w / 2).max(1), (h / 2).max(1));
    let mut out = vec![0.0; nw * nh * 4];
    for y in 0..nh {
        for x in 0..nw {
            for c in 0..4 {
                let mut sum = 0.0;
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let (sx, sy) = ((x * 2 + dx).min(w - 1), (y * 2 + dy).min(h - 1));
                    sum += src[(sy * w + sx) * 4 + c];
                }
                out[(y * nw + x) * 4 + c] = sum * 0.25;
            }
        }
    }
    (out, (nw, nh))
}

/// `texture` with `levels` mip levels that keep as much of the image opaque as level zero.
fn with_coverage_mips(texture: Texture2D, levels: u32) -> Texture2D {
    let size = (texture.width() as usize, texture.height() as usize);
    let mut image: Vec<f32> = texture.rgba().iter().map(|v| f32::from(*v)).collect();
    let alpha_of = |image: &[f32]| -> Vec<f32> {
        image
            .as_chunks::<4>()
            .0
            .iter()
            .map(|p| p[3] / 255.0)
            .collect()
    };
    let target = coverage(&alpha_of(&image), 1.0);
    let mut size = size;
    let mut chain: Vec<Vec<u8>> = Vec::new();
    for _ in 0..levels {
        let (next, next_size) = halve(&image, size);
        if next_size == size {
            break;
        }
        (image, size) = (next, next_size);
        let alpha = alpha_of(&image);
        // Coverage falls as alpha is averaged: find the gain that restores it.
        let (mut low, mut high) = (0.5_f32, 6.0_f32);
        for _ in 0..12 {
            let mid = 0.5 * (low + high);
            if coverage(&alpha, mid) < target {
                low = mid;
            } else {
                high = mid;
            }
        }
        // The upper bound is the one known to restore it; a little over, so that rounding to
        // eight bits does not drop texels back under the cut-off.
        let gain = high * 1.03;
        chain.push(
            image
                .as_chunks::<4>()
                .0
                .iter()
                .flat_map(|p| {
                    [
                        p[0] as u8,
                        p[1] as u8,
                        p[2] as u8,
                        (p[3] * gain).clamp(0.0, 255.0) as u8,
                    ]
                })
                .collect(),
        );
    }
    texture.with_mip_levels(chain)
}

/// Loads `links/<file>` as a colour texture with `levels` mips of its own that keep as much
/// of it opaque as the image itself is. The result is shared by every link scene, so the
static LOADED_MIPS: LazyLock<Mutex<HashMap<String, Texture2D>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

/// Drops cached CPU foliage mip pyramids once all links have finished building so they do not
/// stay resident in RAM during play.
pub(in super::super) fn clear_cache() {
    if let Ok(mut loaded) = LOADED_MIPS.lock() {
        loaded.clear();
        loaded.shrink_to_fit();
    }
}

/// Lets go of the pixels of the cached pyramids that `keep` keeps a copy of.
pub(in super::super) fn release_textures(keep: &mut dyn FnMut(&mut Texture2D) -> bool) {
    if let Ok(mut loaded) = LOADED_MIPS.lock() {
        for texture in loaded.values_mut() {
            keep(texture);
        }
    }
}

/// Loads `links/<file>` with its own coverage-keeping mip chain, cached by name so the shared
/// image is uploaded once.
pub(super) fn mipped(
    ctx: &mut BuildCtx<'_>,
    file: &str,
    levels: u32,
    wrap: TextureWrap,
) -> BuildResult<Texture2D> {
    if let Ok(loaded) = LOADED_MIPS.lock()
        && let Some(texture) = loaded.get(file)
    {
        return Ok(texture.clone());
    }
    let texture = ctx
        .assets
        .pixels(&format!("links/{file}"), TexKind::Color)?
        .with_wrap(wrap);
    let texture = with_coverage_mips(texture, levels);
    if let Ok(mut loaded) = LOADED_MIPS.lock() {
        loaded.insert(file.to_owned(), texture.clone());
    }
    Ok(texture)
}

/// Loads an atlas of `cols` by `rows` cells. `glow` is a little of the picture's own light, which
/// keeps foliage in shadow from going black; `through` is how much of the light behind a leaf
/// crosses it (thin-surface translucency), which makes leaves against the low sun glow.
pub(super) fn atlas(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    file: &str,
    (cols, rows): (u32, u32),
    glow: f32,
    through: f32,
) -> BuildResult<Atlas> {
    // Deep enough that a 512 px cell is still its own 8 px at the last level.
    let wrap = if rows == 1 && cols == 1 {
        TextureWrap::Repeat
    } else {
        TextureWrap::ClampToEdge
    };
    let texture = mipped(ctx, &format!("{file}.png"), 6, wrap)?;
    let id = register(scene, &texture);
    let mut material = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 1.0)
        .with_albedo_map(id)
        .with_alpha_cutoff(CUTOFF)
        .with_cutout_mip_coverage(true)
        .with_translucency(through, LEAF_GLOW)
        .with_wind_sway(0.65);
    material.rim = 0.0;
    if glow > 0.0 {
        material = material.with_emissive_map(id).with_emissive(glow);
    }
    Ok(Atlas {
        material,
        cols,
        rows,
    })
}

/// Adds a card to `mesh`, seen from both sides: `base` is the
/// middle of its bottom edge, `half` reaches from there to the bottom right corner and `up` to
/// the middle of the top edge.
pub(super) fn card(
    mesh: &mut MeshData,
    base: Vec3,
    half: Vec3,
    up: Vec3,
    normal: Vec3,
    uv: [f32; 4],
) {
    card_shaded(mesh, base, half, up, |_| normal, uv);
}

/// How far a card's shading normal leans towards the face being drawn, against the normal it is
/// given. The normals cards are given lie in their own plane (a crown's side, the volume a tuft
/// stands in), so a card seen face on would be seen exactly edge on to its normal: lit by the
/// grazing case of the shading, pale where its neighbour is dark, and switching between the two
/// as the eye moves. Leaning each face's normal its own way keeps the eye in front of it.
const FACE_LEAN: f32 = 1.2;

/// A [`card`] whose corners each take their shading from `normal_at` their own position, so
/// that many cards are shaded as the one volume they stand in.
pub(super) fn card_shaded(
    mesh: &mut MeshData,
    base: Vec3,
    half: Vec3,
    up: Vec3,
    normal_at: impl Fn(Vec3) -> Vec3,
    [u0, v0, u1, v1]: [f32; 4],
) {
    let face = half.cross(up).normalize_or_zero();
    let first = mesh.vertices.len() as u16;
    // Each side its own four corners, its normal leaning out of that side.
    for side in [1.0_f32, -1.0] {
        for (p, uv) in [
            (base - half, [u0, v1]),
            (base + half, [u1, v1]),
            (base + half + up, [u1, v0]),
            (base - half + up, [u0, v0]),
        ] {
            let given = normal_at(p);
            let normal = (given + face * side * FACE_LEAN).normalize_or(given);
            mesh.vertices
                .push(Vertex::new(p.to_array(), normal.to_array(), uv));
        }
    }
    mesh.indices.extend(
        [0, 1, 2, 0, 2, 3, 4, 6, 5, 4, 7, 6]
            .iter()
            .map(|i| first + i),
    );
}

/// How much of the light on a crown lit by [`light_through`] crosses its leaves, and its colour
/// when it has.
pub(super) const THROUGH: (f32, u32) = (0.8, 0xd6e29a);

/// Turns the shading of `crown`, a mesh of [`card`]s and nothing else, so that the sun towards
/// `sun` only ever shines through its leaves and is never thrown back by them; as bright as the
/// side of the crown they are on was before. Whatever it is made of, a surface seen edge on
/// with the sun beyond it is a mirror to the renderer: from afar the odd card that happens to
/// stand that way is a pale stick or a pale patch in a dark tree, gone again a metre further on.
pub(super) fn light_through(crown: &mut MeshData, sun: Vec3) {
    for card in crown.vertices.as_chunks_mut::<8>().0 {
        let (front, back) = card.split_at_mut(4);
        for (front, back) in front.iter_mut().zip(back) {
            // What the two sides lean away from is the crown's own side here.
            let side = (Vec3::from(front.normal) + Vec3::from(back.normal)).normalize_or(Vec3::Y);
            let facing = side.dot(sun);
            let light = if facing > 0.0 { 0.83 } else { -0.45 } * facing;
            let light = light.max(0.08);
            let across = (side - sun * facing).normalize_or(sun.any_orthonormal_vector());
            let normal = across * (1.0 - light * light).sqrt() - sun * light;
            front.normal = normal.to_array();
            back.normal = front.normal;
        }
    }
}

/// An empty mesh to add cards to.
pub(super) fn empty() -> MeshData {
    MeshData::new(Vec::new(), Vec::new())
}

/// One instance of a plant: where, turned how, how large and what colour.
#[derive(Clone, Copy, Debug)]
pub(super) struct Plant {
    pub at: Vec3,
    /// The way its own `+Y` points: upright for whatever grows, the ground's normal for what
    /// lies on it.
    pub up: Vec3,
    pub yaw: f32,
    pub width: f32,
    pub height: f32,
    pub tint: [f32; 3],
}

/// Indices of one [`card`]: two triangles for each of its sides.
const CARD: usize = 12;

/// A tuft of at least three cards with every other one left out, for the far distance. Whole
/// cards: one with only its front is gone for whoever stands behind it.
fn far_card_lod(geometry: &MeshData) -> Option<MeshData> {
    if geometry.indices.len() < 3 * CARD || !geometry.indices.len().is_multiple_of(CARD) {
        return None;
    }
    let mut indices = Vec::with_capacity(geometry.indices.len() / 2 + CARD);
    for (card, chunk) in (geometry.indices.as_chunks::<CARD>().0.iter()).enumerate() {
        if card % 2 == 0 {
            indices.extend_from_slice(chunk);
        }
    }
    Some(MeshData::new(geometry.vertices.clone(), indices))
}

/// Adds `plants`, tufts of cards, as one instanced mesh that thins out with distance.
pub(super) fn instanced_tufts(
    scene: &mut Scene,
    geometry: MeshData,
    material: StandardMaterial,
    plants: &[Plant],
    name: &str,
    cast_shadow: bool,
) {
    let far = far_card_lod(&geometry);
    add_instances(scene, (geometry, far), material, plants, name, cast_shadow);
}

/// Adds `plants` as one instanced mesh, whole at every distance: a crown is a few large cards,
/// and one without every other card has holes the sky shows through.
pub(super) fn instanced(
    scene: &mut Scene,
    geometry: MeshData,
    material: StandardMaterial,
    plants: &[Plant],
    name: &str,
    cast_shadow: bool,
) {
    add_instances(scene, (geometry, None), material, plants, name, cast_shadow);
}

/// Adds the wood of `plants` as one instanced mesh, whole at every distance: a trunk is a surface,
/// and one without every other face is a bundle of laths.
pub(super) fn instanced_wood(
    scene: &mut Scene,
    geometry: MeshData,
    material: StandardMaterial,
    plants: &[Plant],
    name: &str,
) {
    // Their tints are for leaves.
    let plants: Vec<Plant> = (plants.iter())
        .map(|p| Plant {
            tint: [0.8; 3],
            ..*p
        })
        .collect();
    add_instances(scene, (geometry, None), material, &plants, name, false);
}

fn add_instances(
    scene: &mut Scene,
    (geometry, far_lod): (MeshData, Option<MeshData>),
    material: StandardMaterial,
    plants: &[Plant],
    name: &str,
    cast_shadow: bool,
) {
    if plants.is_empty() || geometry.indices.is_empty() {
        return;
    }
    let mut mesh = InstancedMesh::from_matrices(
        Geometry::custom(geometry),
        material,
        plants.iter().map(|p| {
            Mat4::from_scale_rotation_translation(
                Vec3::new(p.width, p.height, p.width),
                Quat::from_rotation_arc(Vec3::Y, p.up) * Quat::from_rotation_y(p.yaw),
                p.at,
            )
        }),
    )
    .with_name(name)
    .with_pickable(false)
    .with_cast_shadow(cast_shadow);
    if let Some(lod) = far_lod {
        mesh = mesh.with_lod_level(65.0, Geometry::custom(lod));
    }
    for (i, p) in plants.iter().enumerate() {
        mesh.set_color_at(i, p.tint);
    }
    scene.add_instanced_mesh(mesh);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_sun_is_never_thrown_back_by_a_crown_it_shines_through() {
        let sun = Vec3::new(0.6, 0.3, -0.7).normalize();
        let mut crown = empty();
        for k in 0..24 {
            let turn = k as f32 * 0.7;
            let half = Vec3::new(turn.cos(), 0.0, turn.sin());
            card_shaded(
                &mut crown,
                Vec3::new(turn.sin(), k as f32 * 0.1 - 1.2, turn.cos()),
                half,
                Vec3::Y,
                |p| p.normalize_or(Vec3::Y),
                [0.0, 0.0, 1.0, 1.0],
            );
        }
        light_through(&mut crown, sun);
        for v in &crown.vertices {
            let n = Vec3::from(v.normal);
            assert!(n.is_normalized() && n.dot(sun) < -0.07, "{n}");
        }
        // Its sunny side is still the bright one.
        let lit = |p: Vec3| {
            let mut one = empty();
            card_shaded(&mut one, p, Vec3::X, Vec3::Y, |_| p, [0.0; 4]);
            light_through(&mut one, sun);
            -Vec3::from(one.vertices[0].normal).dot(sun)
        };
        assert!(lit(sun) > 1.5 * lit(-sun));
    }

    #[test]
    fn mips_keep_a_thin_pattern_as_opaque_as_the_full_image() {
        // One texel in four is opaque: plain averaging would leave nothing above the cut-off.
        let (w, h) = (64_u32, 64_u32);
        let mut rgba = vec![0_u8; (w * h * 4) as usize];
        for y in 0..h {
            for x in 0..w {
                let i = ((y * w + x) * 4) as usize;
                rgba[i..i + 3].copy_from_slice(&[40, 120, 30]);
                // Stripes two texels wide every eight, with soft edges.
                rgba[i + 3] = match x % 8 {
                    0 | 1 => 255,
                    2 | 7 => 110,
                    _ => 0,
                };
            }
        }
        let texture = with_coverage_mips(Texture2D::from_rgba8(w, h, rgba), 3);
        assert_eq!(texture.mip_level_count(), 4);
        for level in 1..4 {
            let Some(mip) = texture.mip_level(level) else {
                panic!("level {level} is missing");
            };
            let alpha: Vec<f32> = mip
                .as_chunks::<4>()
                .0
                .iter()
                .map(|p| f32::from(p[3]) / 255.0)
                .collect();
            let kept = coverage(&alpha, 1.0);
            assert!(kept > 0.15, "level {level} kept {kept}");
        }
    }

    #[test]
    fn a_card_is_drawn_from_both_sides_within_its_cell() {
        let mut mesh = empty();
        card(
            &mut mesh,
            Vec3::ZERO,
            Vec3::X * 0.5,
            Vec3::Y,
            Vec3::Z,
            [0.25, 0.5, 0.5, 0.75],
        );
        assert_eq!((mesh.vertices.len(), mesh.indices.len()), (8, 12));
        assert_eq!(mesh.vertices[0].uv, [0.25, 0.75]);
        assert_eq!(mesh.vertices[2].uv, [0.5, 0.5]);
        assert_eq!(mesh.vertices[4].uv, mesh.vertices[0].uv);
    }

    #[test]
    fn each_side_of_a_card_is_shaded_as_facing_whoever_sees_it() {
        // A crown's side normal lies in the card's own plane. Shaded with it as given, a card
        // seen face on is seen edge on to its normal, which is what made the far woods break
        // into pale and dark patches that swapped as the tram moved.
        let mut mesh = empty();
        card(
            &mut mesh,
            Vec3::ZERO,
            Vec3::X * 0.5,
            Vec3::Y,
            Vec3::X,
            [0.0, 0.0, 1.0, 1.0],
        );
        for triangle in mesh.indices.chunks(3) {
            let [a, b, c] = [0, 1, 2].map(|k| Vec3::from(mesh.vertices[triangle[k] as usize].pos));
            let facing = (b - a).cross(c - a).normalize();
            for &i in triangle {
                let normal = Vec3::from(mesh.vertices[i as usize].normal);
                assert!(
                    normal.dot(facing) > 0.5,
                    "vertex {i} of a triangle facing {facing} is shaded towards {normal}"
                );
            }
        }
    }
}
