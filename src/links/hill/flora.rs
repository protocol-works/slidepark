//! The trees and bushes of the hillside, and where they stand.
//!
//! A tree is drawn at one of three levels of detail, chosen once from how close this scene's
//! camera ever comes to it (`KeepClear::camera_field`): close to the ride every tree is its
//! own individual, twig by twig, gathered into a few meshes by neighbourhood so that what is
//! out of sight is not drawn; in the middle distance trees are instances of a few simpler
//! ones; far off, two crossed cards carrying a painting of the whole tree.

use std::collections::BTreeMap;
use std::f32::consts::TAU;

use relic::prelude::*;

use super::super::meshkit::{Batch, add_batch, hash1, hash2, noise, smooth};
use super::clear::{Field, KeepClear};
use super::terrain::{self, ground};
use super::tree::{self, BarkUv, Detail, Kind};
use super::veg::{self, Atlas, Plant, instanced};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// Trees closer to the camera's path than this are built twig by twig, up to [`NEAR_TREES`].
const NEAR: f32 = 34.0;
const NEAR_TREES: usize = 16;
/// The next trees out, as far as this, are simpler but still cast shadows, up to [`RING_TREES`].
const CASTING: f32 = 60.0;
const RING_TREES: usize = 16;
/// At most this many trees are drawn as meshes beyond those; the rest are cards.
const MID_TREES: usize = 250;
/// Beyond this a tree is a pair of cards.
const FAR: f32 = super::canopy::START;
/// Side of the neighbourhoods near trees are gathered into, in metres.
const GROVE: f32 = 96.0;
/// How far the wind bends what is as tall as a tree: the crown of one moves by a hand or two. And
/// what is as tall as a bush.
const TREE_SWAY: f32 = 0.09;
const BUSH_SWAY: f32 = 0.25;

/// How densely trees stand at `(x, z)`: `0.0` is open ground, `1.0` closed forest.
pub(super) fn woodland(x: f32, z: f32) -> f32 {
    // The park itself is a long clearing down the spur, open on the east as far as the tram
    // line so the ride looks across it; the valley floor is a wet meadow.
    let west = smooth(58.0, 84.0, (x - 4.0).abs());
    let east = smooth(5.0, 24.0, x - terrain::track_east(z));
    let park = if x > 4.0 { east } else { west }.max(smooth(-56.0, -74.0, z));
    // Between the climbing curve of the line and the buildings nothing stands in the way.
    let vista = smooth(4.0, 16.0, x) * smooth(14.0, 40.0, z) * smooth(182.0, 164.0, z);
    let slope = if z < 204.0 {
        0.1 * (1.0 - vista) + 0.9 * park
    } else {
        1.0
    };
    let meadow = 1.0 - 0.92 * smooth(196.0, 210.0, z) * smooth(272.0, 256.0, z);
    let clumps = 0.35 + 0.65 * smooth(0.3, 0.62, noise(x / 34.0, z / 34.0, 41));
    slope * meadow * clumps
}

/// The tiling bark material: three kinds of bark side by side.
pub(super) fn bark(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<StandardMaterial> {
    let albedo = ctx
        .assets
        .texture("links/veg_bark_albedo.jpg", TexKind::Color)?;
    let normal = ctx
        .assets
        .normal_from_height("links/veg_bark_height.jpg", 3.0)?;
    let mut material = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.92)
        .with_albedo_map(register(scene, &albedo))
        .with_normal_map(register(scene, &normal));
    material.rim = 0.0;
    Ok(material)
}

/// A leaf tint: mostly late-summer green, a few crowns already turning.
fn leaf_tint(i: i32, k: i32, kind: Kind) -> [f32; 3] {
    let shade = 0.68 + 0.26 * hash2(i, k, 61);
    let turning = match kind {
        Kind::Birch => 0.3,
        Kind::Pine => 0.0,
        _ => 0.16,
    };
    let warm = ((hash2(i, k, 62) - (1.0 - turning)) / turning.max(0.01)).max(0.0);
    [
        shade * (1.0 + 0.45 * warm),
        shade * (1.0 + 0.05 * warm),
        shade * (0.95 - 0.4 * warm),
    ]
}

/// A tree to be planted.
struct Site {
    kind: Kind,
    at: Vec3,
    height: f32,
    yaw: f32,
    tint: [f32; 3],
    /// Distance to where the camera passes.
    camera: f32,
    seed: u32,
}

/// Where the trees stand: woodland on a jittered grid, then the park's own trees.
fn sites(clear: &KeepClear<'_>, camera: &Field, sun: Vec3) -> Vec<Site> {
    let (west, east, north, south) = terrain::BOUNDS;
    const STEP: f32 = 5.6;
    let (cols, rows) = (
        ((east - west - 12.0) / STEP) as i32,
        ((south - north - 12.0) / STEP) as i32,
    );
    let mut sites = Vec::new();
    for k in 0..rows {
        for i in 0..cols {
            let x = west + 6.0 + (i as f32 + hash2(i, k, 51)) * STEP;
            let z = north + 6.0 + (k as f32 + hash2(i, k, 52)) * STEP;
            let near = camera.at(x, z);
            // Far from every ride the woods close up: seen from across the valley, gaps in
            // them show as bare ground.
            let closed = 0.9 + 1.6 * smooth(110.0, 170.0, near);
            // Where the woods are drawn as one canopy no tree is drawn singly, but along its
            // edge they stand shoulder to shoulder in front of it.
            let shell = super::canopy::closed(camera, x, z);
            let rim = shell > 0.3 && shell < 0.9 && woodland(x, z) > 0.2;
            if shell >= 0.9
                || (!rim && hash2(i, k, 53) > (woodland(x, z) * closed).min(0.97))
                || terrain::terrace_weight(x, z) > 0.04
                || super::cover::path_distance(x, z) < 2.6
            {
                continue;
            }
            // Pines on the back of the hill and across the valley, broadleaves in the park,
            // thorns at the wood's edge.
            let conifer =
                smooth(50.0, 120.0, (x - 4.0).abs()).max(smooth(260.0, 320.0, z)) * 0.5 + 0.06;
            let edge = smooth(0.75, 0.25, woodland(x, z));
            let pick = hash2(i, k, 55);
            let kind = if hash2(i, k, 54) < conifer {
                Kind::Pine
            } else if pick < 0.42 {
                Kind::Oak
            } else if pick < 0.42 + 0.3 * edge {
                Kind::Thorn
            } else {
                Kind::Birch
            };
            let (low, high) = kind.height();
            let height = low + (high - low) * hash2(i, k, 56).powf(1.3);
            let crown = kind.spread() * height;
            // A crown must not hang into a ride, block a picture, or (mostly) shade a flume.
            if terrain::track_near(x, z).0 < 3.2 + crown
                || clear.tube_distance(x, z, 22.0) < 2.5 + crown
                || clear.blocks_a_view(x, z, crown)
                || (hash2(i, k, 63) < 0.6 && clear.shades_a_tube(x, z, sun))
            {
                continue;
            }
            sites.push(Site {
                kind,
                at: Vec3::new(x, ground(x, z) - 0.1, z),
                height,
                yaw: hash2(i, k, 57) * TAU,
                tint: leaf_tint(i, k, kind),
                // A tree on the canopy's edge is only ever seen from far off.
                camera: if rim { near.max(FAR) } else { near },
                seed: (i * 7919 + k) as u32,
            });
        }
    }
    sites.extend(dapple(clear, camera, sun));
    sites
}

/// A few birches on the sunward side of the second slide's bends, tall and close enough that
/// their crowns stand between the flume and the low sun and dapple it.
fn dapple(clear: &KeepClear<'_>, camera: &Field, sun: Vec3) -> Vec<Site> {
    let Some(rail) = clear.tubes.get(1) else {
        return Vec::new();
    };
    let toward = Vec2::new(sun.x, sun.z).normalize_or(Vec2::Y);
    let rise = sun.y / Vec2::new(sun.x, sun.z).length().max(1e-3);
    let mut sites = Vec::new();
    let mut travelled = 0.0;
    let mut next = 68.0;
    for pair in rail.windows(2) {
        travelled += pair[0].distance(pair[1]);
        if travelled < next || travelled > 132.0 {
            continue;
        }
        next = travelled + 11.0;
        let n = sites.len() as u32;
        let away = 9.0 + 5.0 * hash1(n, 71);
        let p = Vec2::new(pair[0].x, pair[0].z)
            + toward * away
            + toward.perp() * (hash1(n, 72) - 0.5) * 5.0;
        let foot = ground(p.x, p.y);
        // The sun's ray to the flume passes the tree this high: put the crown there.
        let ray = pair[0].y + away * rise - foot;
        let height = (ray / 0.68).clamp(9.0, 19.0);
        let crown = Kind::Birch.spread() * height;
        if clear.tube_distance(p.x, p.y, 40.0) < 2.0 + crown
            || clear.blocks_a_view(p.x, p.y, crown)
            || terrain::terrace_weight(p.x, p.y) > 0.04
        {
            continue;
        }
        sites.push(Site {
            kind: Kind::Birch,
            at: Vec3::new(p.x, foot - 0.1, p.y),
            height,
            yaw: hash1(n, 73) * TAU,
            tint: [1.0, 1.0, 0.95],
            camera: camera.at(p.x, p.y),
            seed: 9000 + n,
        });
    }
    sites
}

/// Plants the hillside's trees and bushes.
pub(super) fn add_flora(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    clear: &KeepClear<'_>,
    hour: &super::Hour,
) -> BuildResult<()> {
    let leaf = veg::atlas(scene, ctx, "veg_leaf_atlas", (5, 4), 0.11, 0.45)?;
    let bark = bark(scene, ctx)?;
    let camera = clear.camera_field();
    let mut sites = sites(clear, &camera, hour.sun_dir);
    sites.sort_by(|a, b| a.camera.total_cmp(&b.camera));

    // Near trees: each its own, in world space, gathered by neighbourhood. The first few
    // are built twig by twig; a ring of simpler ones round them still cast real shadows.
    let near = sites
        .iter()
        .take_while(|s| s.camera < NEAR)
        .take(NEAR_TREES)
        .count();
    let ring = near
        + sites[near..]
            .iter()
            .take_while(|s| s.camera < CASTING)
            .take(RING_TREES)
            .count();
    let mut groves: BTreeMap<(i32, i32), [Batch; 3]> = BTreeMap::new();
    for (n, site) in sites[..ring].iter().enumerate() {
        let detail = if n < near { Detail::Near } else { Detail::Mid };
        let built = tree::build(
            site.kind,
            site.height,
            site.seed,
            detail,
            BarkUv::Tiling,
            &leaf,
        );
        let key = (
            (site.at.x / GROVE).floor() as i32,
            (site.at.z / GROVE).floor() as i32,
        );
        let [wood, boughs, sprays] = groves.entry(key).or_default();
        let place = Mat4::from_translation(site.at);
        wood.append(&built.wood, place);
        boughs.append(&built.boughs, place);
        sprays.append(&built.sprays, place);
    }
    // Only the near trees get smooth edges: alpha-to-coverage also thickens a cut-out with
    // distance, which these atlases' own mips already do, so further away it would double up.
    // Nor do they move in the wind, which bends a plant by its height over its mesh's own zero:
    // whole groves in one mesh have no such height, and the wood stands still.
    let lit = (leaf.material)
        .with_alpha_to_coverage(true)
        .with_wind_sway(0.0);
    for [wood, boughs, sprays] in groves.into_values() {
        add_batch(scene, wood, bark, "near-wood", true);
        add_batch(scene, boughs, lit, "near-boughs", true);
        add_batch(scene, sprays, lit, "near-sprays", false);
    }

    // The middle distance: instances of three trees of each kind. Every tree grown from one of
    // them stands the same way round, so that its crown can be lit for where the sun is.
    const VARIANTS: usize = 3;
    let heading = |kind: usize, variant: usize| hash2(kind as i32, variant as i32, 67) * TAU;
    let mut middle: [[Vec<Plant>; VARIANTS]; 4] = Default::default();
    let mut distant: [Vec<Plant>; 4] = Default::default();
    for (n, site) in sites[ring..].iter().enumerate() {
        let kind = site.kind as usize;
        if site.camera < FAR && n < MID_TREES {
            let nominal = 0.5 * (site.kind.height().0 + site.kind.height().1);
            let scale = site.height / nominal;
            let variant = site.seed as usize % VARIANTS;
            middle[kind][variant].push(Plant {
                at: site.at,
                up: Vec3::Y,
                yaw: heading(kind, variant),
                width: scale * (0.9 + 0.2 * hash1(site.seed, 65)),
                height: scale,
                tint: site.tint,
            });
        } else {
            let spread = 0.88 + 0.28 * hash1(site.seed, 66);
            distant[kind].push(Plant {
                at: site.at,
                up: Vec3::Y,
                yaw: site.yaw,
                width: site.height * spread,
                height: site.height,
                tint: [
                    site.tint[0] * 0.56 + 0.025,
                    site.tint[1] * 0.54 + 0.02,
                    site.tint[2] * 0.52 + 0.02,
                ],
            });
        }
    }
    for kind in Kind::ALL {
        let nominal = 0.5 * (kind.height().0 + kind.height().1);
        for (variant, plants) in middle[kind as usize].iter().enumerate() {
            let seed = 40 + variant as u32;
            let mut grown = tree::build(kind, nominal, seed, Detail::Mid, BarkUv::Tiling, &leaf);
            let wood = std::mem::replace(&mut grown.wood, veg::empty());
            let mut crown = tree::merged(grown);
            let turned = Quat::from_rotation_y(-heading(kind as usize, variant));
            veg::light_through(&mut crown, turned * hour.sun_dir);
            let (through, colour) = veg::THROUGH;
            let lit = leaf.material.with_translucency(through, colour);
            let [bark, lit] = [bark, lit].map(|m| m.with_wind_sway(TREE_SWAY));
            veg::instanced_wood(scene, wood, bark, plants, "mid-wood");
            instanced(scene, crown, lit, plants, "mid-trees", false);
        }
    }
    add_distant(scene, ctx, &distant)?;
    let mut bushy = leaf;
    bushy.material = leaf.material.with_wind_sway(BUSH_SWAY);
    add_bushes(scene, clear, &camera, &bushy);
    super::canopy::add_canopy(scene, ctx, &camera)?;
    super::rocks::add_rocks(scene, ctx, clear)?;
    Ok(())
}

/// Where each kind's painting lies in the far atlas: `(left, width)` in pixels of 2048.
const FAR_CELLS: [(f32, f32); 4] = [
    (0.0, 768.0),
    (768.0, 448.0),
    (1216.0, 384.0),
    (1600.0, 448.0),
];

fn add_distant(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    distant: &[Vec<Plant>; 4],
) -> BuildResult<()> {
    let far = veg::atlas(scene, ctx, "veg_far_atlas", (1, 1), 0.14, 0.28)?;
    for (kind, plants) in distant.iter().enumerate() {
        let (left, width) = FAR_CELLS[kind];
        let uv = [
            (left + 6.0) / 2048.0,
            0.004,
            (left + width - 6.0) / 2048.0,
            0.996,
        ];
        instanced(
            scene,
            tree::far_cards(width / 1024.0, uv),
            far.material,
            plants,
            "far-trees",
            false,
        );
    }
    Ok(())
}

/// Thorn bushes and bramble: scattered through the meadow, thick at the wood's edge, and in a
/// broken line where hedges ran beside the paths.
fn add_bushes(scene: &mut Scene, clear: &KeepClear<'_>, camera: &Field, leaf: &Atlas) {
    let (west, east, north, south) = terrain::BOUNDS;
    const VARIANTS: usize = 2;
    let mut thorns: [Vec<Plant>; VARIANTS] = Default::default();
    let mut brambles: Vec<Plant> = Vec::new();
    const STEP: f32 = 3.4;
    let (cols, rows) = (
        ((east - west) / STEP) as i32,
        ((south - north) / STEP) as i32,
    );
    for k in 0..rows {
        for i in 0..cols {
            let x = west + (i as f32 + hash2(i, k, 81)) * STEP;
            let z = north + (k as f32 + hash2(i, k, 82)) * STEP;
            let near = camera.at(x, z);
            if near > 70.0
                || terrain::terrace_weight(x, z) > 0.5
                || terrain::track_near(x, z).0 < 3.6
                || clear.tube_distance(x, z, 6.0) < 3.0
                || clear.blocks_a_view(x, z, 1.5)
                || super::cover::path_distance(x, z) < 2.2
            {
                continue;
            }
            let wood = woodland(x, z);
            // Scrub comes in thickets, and likes the edge of the wood.
            let thicket = smooth(0.52, 0.75, noise(x / 19.0, z / 19.0, 83));
            let edge = smooth(0.12, 0.35, wood) * smooth(0.8, 0.45, wood);
            let chance = (0.012 + 0.19 * thicket + 0.2 * edge) * (1.0 - smooth(40.0, 70.0, near));
            let roll = hash2(i, k, 84);
            if roll > chance {
                continue;
            }
            let shade = 0.66 + 0.26 * hash2(i, k, 85);
            let plant = Plant {
                at: Vec3::new(x, ground(x, z) - 0.08, z),
                up: Vec3::Y,
                yaw: hash2(i, k, 86) * TAU,
                width: 0.0,
                height: 0.0,
                tint: [shade, shade, shade * 0.95],
            };
            if hash2(i, k, 87) < 0.38 {
                let size = 0.8 + 0.7 * hash2(i, k, 88);
                brambles.push(Plant {
                    width: size * 1.2,
                    height: size,
                    ..plant
                });
            } else {
                let size = 0.7 + 0.75 * hash2(i, k, 88);
                thorns[(hash2(i, k, 89) * VARIANTS as f32) as usize % VARIANTS].push(Plant {
                    width: size * 1.15,
                    height: size,
                    ..plant
                });
            }
        }
    }
    for (n, plant) in super::props::hedge(clear).into_iter().enumerate() {
        thorns[n % VARIANTS].push(plant);
    }
    for (variant, plants) in thorns.iter().enumerate() {
        let mesh = tree::merged(tree::build(
            Kind::Thorn,
            3.0,
            70 + variant as u32,
            Detail::Shrub,
            BarkUv::Cell(leaf.cell(4, 0)),
            leaf,
        ));
        instanced(scene, mesh, leaf.material, plants, "thorn", false);
    }
    instanced(
        scene,
        bramble(leaf, 5),
        leaf.material,
        &brambles,
        "bramble",
        false,
    );
}

/// A bramble mound about a metre high and two across: canes arching out of a clump, leaves
/// along them.
fn bramble(leaf: &Atlas, seed: u32) -> MeshData {
    let mut mesh = veg::empty();
    const CANES: u32 = 10;
    for cane in 0..CANES {
        let h = |k: u32| hash1(cane, seed + k);
        let around = (cane as f32 + h(0)) / CANES as f32 * TAU;
        let out = Vec3::new(around.cos(), 0.0, around.sin());
        let reach = 0.5 + 0.7 * h(1);
        let top = 0.55 + 0.5 * h(2);
        for part in 0..3 {
            // Up from the clump, over, and down to the ground again.
            let t = (part as f32 + 0.5) / 3.0;
            let at = out * reach * t + Vec3::Y * top * (1.0 - (2.0 * t - 1.0).powi(2)) * 0.9;
            let grow = (out * 0.8 + Vec3::Y * (1.0 - 2.0 * t) * 1.2).normalize();
            let size = 0.75 + 0.35 * h(3 + part);
            let side = grow.cross(Vec3::Y).normalize_or(Vec3::X);
            let half = Quat::from_axis_angle(grow, (h(7 + part) - 0.5) * 2.4) * side * size * 0.5;
            let normal = (out * 0.6 + Vec3::Y).normalize();
            veg::card(
                &mut mesh,
                at - grow * size * 0.4,
                half,
                grow * size,
                normal,
                leaf.cell(if h(11 + part) < 0.75 { 2 } else { 3 }, 3),
            );
        }
    }
    mesh
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_park_is_a_clearing_in_a_wood() {
        assert!(woodland(20.0, 100.0) < 0.2, "{}", woodland(20.0, 100.0));
        let mut wooded = 0;
        for i in 0..40 {
            if woodland(-200.0 + i as f32, 40.0 + i as f32 * 3.0) > 0.3 {
                wooded += 1;
            }
        }
        assert!(wooded > 20, "{wooded}");
    }
}
