//! Everything that grows on the hillside: trees, shrubs, ferns, grass, and the rocks between
//! them. All of it is instanced, so the whole forest is a few dozen draw calls.
//!
//! Trees are photographs keyed to alpha on three crossed planes with a real trunk inside. The
//! planes carry the normals of a rounded crown rather than their own, so the low sun shades a
//! tree as one volume: lit on one side, dark on the other, whichever plane is looked at.

use std::f32::consts::{PI, TAU};

use relic::core::Vertex;
use relic::prelude::*;

use super::super::meshkit::{fbm, hash2, noise, smooth};
use super::clear::KeepClear;
use super::terrain::{self, ground, ground_normal};
use crate::assets::{TexKind, register};
use crate::zone::{BuildCtx, BuildResult};

/// `planes` crossed upright cards, one unit tall and `aspect` wide, textured once each. Every
/// card is drawn from both sides with the same crown-shaped normals.
/// A card for ground plants, turned by `yaw` and shaded as if every blade faced `normal`:
/// grass lit from behind glows, and a card's own facing must not show.
fn ground_cards(aspect: f32, planes: u32, yaw: f32, normal: Vec3) -> MeshData {
    let mut mesh = crossed_cards(aspect, planes, false, (1, 1));
    let turn = Quat::from_rotation_y(yaw);
    for v in &mut mesh.vertices {
        v.pos = (turn * Vec3::from(v.pos)).to_array();
        v.normal = normal.to_array();
    }
    mesh
}

fn crossed_cards(aspect: f32, planes: u32, crown: bool, (nx, ny): (u32, u32)) -> MeshData {
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for plane in 0..planes {
        let angle = plane as f32 / planes as f32 * PI + 0.2;
        let across = Vec3::new(angle.cos(), 0.0, angle.sin());
        for side in 0..2 {
            let base = mesh.vertices.len() as u16;
            for j in 0..=ny {
                for i in 0..=nx {
                    let (u, v) = (i as f32 / nx as f32, j as f32 / ny as f32);
                    let p = across * ((u - 0.5) * aspect) + Vec3::Y * (1.0 - v);
                    let n = if crown {
                        // An ellipsoid centred in the crown, leaning towards the sky.
                        Vec3::new(
                            p.x / (aspect * 0.5),
                            (p.y - 0.5) * 1.6 + 0.35,
                            p.z / (aspect * 0.5),
                        )
                        .normalize_or(Vec3::Y)
                    } else {
                        (Vec3::Y + across * ((u - 0.5) * 0.9)).normalize()
                    };
                    mesh.vertices
                        .push(Vertex::new(p.to_array(), n.to_array(), [u, v]));
                }
            }
            let stride = (nx + 1) as u16;
            for j in 0..ny as u16 {
                for i in 0..nx as u16 {
                    let a = base + j * stride + i;
                    let (b, c, d) = (a + 1, a + stride, a + stride + 1);
                    if side == 0 {
                        mesh.indices.extend([a, c, b, b, c, d]);
                    } else {
                        mesh.indices.extend([a, b, c, b, d, c]);
                    }
                }
            }
        }
    }
    mesh
}

/// A trunk one unit tall with a base radius of one, flaring at the root and tapering upward.
fn trunk_mesh() -> MeshData {
    const SIDES: u32 = 7;
    const RINGS: u32 = 4;
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for ring in 0..=RINGS {
        let t = ring as f32 / RINGS as f32;
        let radius = 1.0 - 0.45 * t + 0.55 * (1.0 - t).powi(6);
        for side in 0..=SIDES {
            let a = side as f32 / SIDES as f32 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let p = out * radius + Vec3::Y * (t - 0.04);
            // UVs assume a trunk about 0.35 m in radius and 6 m tall.
            mesh.vertices.push(Vertex::new(
                p.to_array(),
                out.to_array(),
                [a * 0.35, (1.0 - t) * 6.0],
            ));
        }
    }
    let stride = (SIDES + 1) as u16;
    for ring in 0..RINGS as u16 {
        for side in 0..SIDES as u16 {
            let a = ring * stride + side;
            let (b, c, d) = (a + 1, a + stride, a + stride + 1);
            mesh.indices.extend([a, c, b, b, c, d]);
        }
    }
    mesh
}

/// A boulder: a sphere pushed about by noise and sunk a little into the ground.
fn rock_mesh(seed: u32) -> MeshData {
    let mut mesh = SphereGeometry::new(1.0, 14).to_mesh_data();
    for v in &mut mesh.vertices {
        let p = Vec3::from(v.pos);
        let bump = fbm(p.x * 1.3 + seed as f32, p.z * 1.3 + p.y * 1.7, seed) * 0.32
            + fbm(p.x * 3.1, p.y * 3.1 + p.z * 2.3, seed + 5) * 0.1;
        let mut q = p * (1.0 + bump);
        q.y = q.y.max(-0.35) * 0.72;
        v.pos = q.to_array();
        v.normal = (p + Vec3::Y * 0.25).normalize().to_array();
    }
    crate::assets::uv::box_project(&mut mesh, Vec3::ONE);
    mesh
}

/// One kind of tree.
struct Species {
    file: &'static str,
    /// Height range in metres.
    height: (f32, f32),
    /// Trunk radius as a fraction of the height; `0.0` leaves the trunk to the photograph.
    trunk: f32,
}

const SPECIES: [Species; 4] = [
    Species {
        file: "tree_beech",
        height: (15.0, 23.0),
        trunk: 0.017,
    },
    Species {
        file: "tree_oak",
        height: (12.0, 18.0),
        trunk: 0.026,
    },
    Species {
        file: "tree_spruce",
        height: (17.0, 29.0),
        trunk: 0.013,
    },
    Species {
        file: "tree_birch",
        height: (10.0, 16.0),
        trunk: 0.0,
    },
];

/// How densely trees stand at `(x, z)`: `0.0` is open ground, `1.0` closed forest.
pub(super) fn woodland(x: f32, z: f32) -> f32 {
    // The park itself is a long clearing down the spur, open on the east as far as the tram
    // line so the ride looks across it; the valley floor is a wet meadow.
    let west = smooth(58.0, 84.0, (x - 4.0).abs());
    let east = smooth(5.0, 24.0, x - terrain::track_east(z));
    let park = if x > 4.0 { east } else { west }.max(smooth(-56.0, -74.0, z));
    let slope = if z < 204.0 { 0.1 + 0.9 * park } else { 1.0 };
    let meadow = 1.0 - 0.92 * smooth(196.0, 210.0, z) * smooth(272.0, 256.0, z);
    let clumps = 0.35 + 0.65 * smooth(0.3, 0.62, noise(x / 34.0, z / 34.0, 41));
    slope * meadow * clumps
}

/// A cut-out material for a keyed photograph.
fn cutout(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    file: &str,
) -> BuildResult<(StandardMaterial, f32)> {
    let texture = ctx
        .assets
        .texture(&format!("links/{file}_albedo.png"), TexKind::Color)?;
    let aspect = texture.width() as f32 / texture.height() as f32;
    let material = StandardMaterial::new([1.0, 1.0, 1.0], 0.0, 0.92)
        .with_albedo_map(register(scene, &texture))
        .with_alpha_cutoff(0.42);
    Ok((material, aspect))
}

/// A placement: position, yaw, size and tint.
struct Plant {
    at: Vec3,
    yaw: f32,
    width: f32,
    height: f32,
    tint: [f32; 3],
}

fn instanced(
    scene: &mut Scene,
    geometry: MeshData,
    material: StandardMaterial,
    plants: &[Plant],
    name: &str,
    cast_shadow: bool,
) {
    if plants.is_empty() {
        return;
    }
    let mut mesh = InstancedMesh::from_matrices(
        Geometry::custom(geometry),
        material,
        plants.iter().map(|p| {
            Mat4::from_scale_rotation_translation(
                Vec3::new(p.width, p.height, p.width),
                Quat::from_rotation_y(p.yaw),
                p.at,
            )
        }),
    )
    .with_name(name)
    .with_pickable(false)
    .with_cast_shadow(cast_shadow);
    for (i, p) in plants.iter().enumerate() {
        mesh.set_color_at(i, p.tint);
    }
    scene.add_instanced_mesh(mesh);
}

/// A leaf tint: mostly late-summer green, some crowns already turning.
fn leaf_tint(i: i32, k: i32, turning: f32) -> [f32; 3] {
    let shade = 0.62 + 0.36 * hash2(i, k, 61);
    let warm = (hash2(i, k, 62) - (1.0 - turning)).max(0.0) / turning.max(0.01);
    [
        shade * (1.0 + 0.5 * warm),
        shade * (1.0 + 0.08 * warm),
        shade * (0.92 - 0.45 * warm),
    ]
}

/// Plants the hillside.
pub(super) fn add_flora(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    clear: &KeepClear<'_>,
    hour: &super::Hour,
) -> BuildResult<()> {
    let (west, east, north, south) = terrain::BOUNDS;

    // Trees on a jittered grid, thinned by the woodland density.
    let mut trees: [Vec<Plant>; SPECIES.len()] = Default::default();
    let mut far_trees: [Vec<Plant>; SPECIES.len()] = Default::default();
    let mut trunks: Vec<Plant> = Vec::new();
    const TREE_STEP: f32 = 5.6;
    let (cols, rows) = (
        ((east - west - 12.0) / TREE_STEP) as i32,
        ((south - north - 12.0) / TREE_STEP) as i32,
    );
    for k in 0..rows {
        for i in 0..cols {
            let x = west + 6.0 + (i as f32 + hash2(i, k, 51)) * TREE_STEP;
            let z = north + 6.0 + (k as f32 + hash2(i, k, 52)) * TREE_STEP;
            if hash2(i, k, 53) > woodland(x, z) * 0.9
                || terrain::terrace_weight(x, z) > 0.04
                || (hash2(i, k, 63) < 0.7 && clear.shades_a_tube(x, z, hour.sun_dir))
            {
                continue;
            }
            // Conifers on the back of the hill and across the valley, broadleaves in the park.
            let conifer =
                smooth(40.0, 110.0, (x - 4.0).abs()).max(smooth(260.0, 320.0, z)) * 0.75 + 0.12;
            let pick = hash2(i, k, 54);
            let kind = if pick < conifer {
                if hash2(i, k, 55) < 0.8 { 2 } else { 3 }
            } else {
                match hash2(i, k, 55) {
                    r if r < 0.4 => 0,
                    r if r < 0.7 => 1,
                    _ => 3,
                }
            };
            let species = &SPECIES[kind];
            let height = species.height.0
                + (species.height.1 - species.height.0) * hash2(i, k, 56).powf(1.4);
            // A crown must not hang into a ride.
            let width = height * (0.9 + 0.2 * hash2(i, k, 58));
            let crown = width * 0.42 * if kind == 2 { 0.57 } else { 0.9 };
            if terrain::track_near(x, z).0 < 3.0 + crown
                || clear.tube_distance(x, z, 18.0) < 2.5 + crown
                || clear.blocks_a_view(x, z, crown)
            {
                continue;
            }
            let at = Vec3::new(x, ground(x, z) - 0.25, z);
            let tint = match kind {
                // The photographs carry their own shade, so crowns are lifted to catch the sun.
                2 => {
                    let s = 1.15 + 0.4 * hash2(i, k, 61);
                    [s, s, s * 0.9]
                }
                _ => leaf_tint(i, k, 0.22).map(|c| c * 1.6),
            };
            let near = clear.ride_distance(x, z);
            let lod = if near < 85.0 {
                &mut trees
            } else {
                &mut far_trees
            };
            lod[kind].push(Plant {
                at,
                yaw: hash2(i, k, 57) * TAU,
                width,
                height,
                tint,
            });
            if species.trunk > 0.0 && near < 70.0 {
                let radius = height * species.trunk * (0.85 + 0.3 * hash2(i, k, 59));
                trunks.push(Plant {
                    at,
                    yaw: hash2(i, k, 60) * TAU,
                    width: radius,
                    height: height * if kind == 4 { 0.6 } else { 0.42 },
                    tint: if kind == 4 {
                        [1.25, 0.9, 0.7]
                    } else {
                        [0.8, 0.8, 0.8]
                    },
                });
            }
        }
    }
    // Near the rides every tree is three shaded cards that cast shadows; further off, two flat
    // ones that do not.
    for ((species, near), far) in SPECIES.iter().zip(&trees).zip(&far_trees) {
        let (material, aspect) = cutout(scene, ctx, species.file)?;
        instanced(
            scene,
            crossed_cards(aspect, 3, true, (2, 2)),
            material,
            near,
            species.file,
            true,
        );
        instanced(
            scene,
            crossed_cards(aspect, 2, true, (1, 1)),
            material,
            far,
            species.file,
            false,
        );
    }
    let bark = ctx.material(scene, "bark", 1.0)?;
    instanced(scene, trunk_mesh(), bark, &trunks, "trunks", true);

    // Undergrowth: dense where the rides pass, thinning out with distance.
    let mut shrubs = Vec::new();
    let mut ferns = Vec::new();
    let mut grass = Vec::new();
    let mut flowers = Vec::new();
    const STEP: f32 = 1.5;
    let (cols, rows) = (
        ((east - west) / STEP) as i32,
        ((south - north) / STEP) as i32,
    );
    for k in 0..rows {
        for i in 0..cols {
            let x = west + (i as f32 + hash2(i, k, 81)) * STEP;
            let z = north + (k as f32 + hash2(i, k, 82)) * STEP;
            // Cheap rejection first: most of the terrain is far from every ride.
            let roll = hash2(i, k, 83);
            if roll > 0.5 && (z > 300.0 || x.abs() > 150.0) {
                continue;
            }
            let near = clear.ride_distance(x, z);
            let keep = 1.0 - smooth(20.0, 62.0, near);
            if roll > keep
                || terrain::terrace_weight(x, z) > 0.55
                || terrain::track_near(x, z).0 < 1.9
            {
                continue;
            }
            let wood = woodland(x, z);
            let far_scale = 1.0 + 1.2 * smooth(40.0, 120.0, near);
            let at = Vec3::new(x, ground(x, z) - 0.06, z);
            let yaw = hash2(i, k, 84) * TAU;
            let pick = hash2(i, k, 85);
            let size = 0.75 + 0.6 * hash2(i, k, 86);
            let shade = 0.6 + 0.4 * hash2(i, k, 87);
            if pick < 0.012 + 0.05 * wood {
                let h = (1.6 + 1.8 * hash2(i, k, 88)) * far_scale.min(1.5);
                shrubs.push(Plant {
                    at,
                    yaw,
                    width: h,
                    height: h,
                    tint: leaf_tint(i, k, 0.15),
                });
            } else if pick < 0.12 + 0.5 * wood {
                let h = 0.75 * size * far_scale;
                ferns.push(Plant {
                    at,
                    yaw,
                    width: h,
                    height: h,
                    tint: [shade * 0.85, shade, shade * 0.8],
                });
            } else if pick < 0.93 || wood > 0.5 {
                let h = 0.85 * size * far_scale;
                // Grass dries to straw in the open and stays green in the shade.
                let dry = hash2(i, k, 89) * (1.0 - wood);
                grass.push(Plant {
                    at,
                    yaw,
                    width: h * 1.15,
                    height: h,
                    tint: [
                        shade * (0.85 + 0.3 * dry),
                        shade * (0.95 + 0.05 * dry),
                        shade * (0.7 - 0.1 * dry),
                    ],
                });
            } else {
                let h = 1.15 * size * far_scale;
                flowers.push(Plant {
                    at,
                    yaw,
                    width: h,
                    height: h,
                    tint: [shade + 0.1; 3],
                });
            }
        }
    }
    // The meadow itself: broad strips of long grass, close-set wherever a ride or a review
    // camera passes.
    let mut strips = Vec::new();
    const STRIP_STEP: f32 = 1.15;
    let (cols, rows) = (
        ((east - west) / STRIP_STEP) as i32,
        ((south - north) / STRIP_STEP) as i32,
    );
    for k in 0..rows {
        for i in 0..cols {
            let x = west + (i as f32 + hash2(i, k, 181)) * STRIP_STEP;
            let z = north + (k as f32 + hash2(i, k, 182)) * STRIP_STEP;
            if z > 300.0 || x.abs() > 170.0 || z < -40.0 {
                continue;
            }
            let near = clear.ride_distance(x, z).min(clear.view_distance(x, z));
            if hash2(i, k, 183) > 1.0 - smooth(18.0, 44.0, near)
                || terrain::terrace_weight(x, z) > 0.7
                || terrain::track_near(x, z).0 < 1.7
                || woodland(x, z) > 0.55
            {
                continue;
            }
            let shade = 0.55 + 0.45 * hash2(i, k, 187);
            let dry = hash2(i, k, 189).powi(2);
            let size = 0.55 + 0.6 * hash2(i, k, 186);
            strips.push(Plant {
                at: Vec3::new(x, ground(x, z) - 0.05, z),
                yaw: hash2(i, k, 184) * TAU,
                width: size,
                height: size * (0.6 + 0.45 * hash2(i, k, 188)),
                tint: [
                    shade * (0.8 + 0.35 * dry),
                    shade * (1.0 + 0.05 * dry),
                    shade * (0.62 - 0.1 * dry),
                ],
            });
        }
    }
    // Ground plants are lit as if they leaned towards the evening sun, and are drawn in a few
    // fixed orientations so that shading does not turn with each plant.
    let lit = (hour.sun_dir + Vec3::Y * 0.7).normalize();
    const TURNS: usize = 6;
    let turned = |plants: &[Plant], turn: usize| -> Vec<Plant> {
        plants
            .iter()
            .enumerate()
            .filter(|(i, _)| i % TURNS == turn)
            .map(|(_, p)| Plant {
                at: p.at,
                yaw: 0.0,
                width: p.width,
                height: p.height,
                tint: p.tint,
            })
            .collect()
    };
    let (strip, aspect) = cutout(scene, ctx, "grass_strip")?;
    for turn in 0..TURNS {
        let yaw = turn as f32 / TURNS as f32 * PI + 0.3;
        instanced(
            scene,
            ground_cards(aspect * 0.9, 1, yaw, lit),
            strip,
            &turned(&strips, turn),
            "grass",
            false,
        );
    }

    let (material, aspect) = cutout(scene, ctx, "shrub")?;
    instanced(
        scene,
        crossed_cards(aspect, 3, true, (1, 1)),
        material,
        &shrubs,
        "shrub",
        true,
    );
    for (file, plants) in [
        ("fern", &ferns),
        ("grass_tuft", &grass),
        ("wildflowers", &flowers),
    ] {
        let (material, aspect) = cutout(scene, ctx, file)?;
        for turn in 0..2 {
            let yaw = turn as f32 * 0.9 + 0.2;
            let half: Vec<Plant> = plants
                .iter()
                .enumerate()
                .filter(|(i, _)| i % 2 == turn)
                .map(|(_, p)| Plant {
                    at: p.at,
                    yaw: 0.0,
                    width: p.width,
                    height: p.height,
                    tint: p.tint,
                })
                .collect();
            instanced(
                scene,
                ground_cards(aspect, 2, yaw, lit),
                material,
                &half,
                file,
                false,
            );
        }
    }

    // Boulders, mostly on the steeper ground and the banks of the terraces.
    let rock = ctx.material(scene, "rock_moss", 2.0)?;
    let mut rocks: [Vec<Mat4>; 3] = Default::default();
    for i in 0..520 {
        let x = -150.0 + hash2(i, 3, 91) * 300.0;
        let z = -40.0 + hash2(i, 4, 92) * 300.0;
        let steep = 1.0 - ground_normal(x, z).y;
        let bank = terrain::terrace_weight(x, z);
        if (steep < 0.035 + 0.05 * hash2(i, 5, 93) && !(0.05..0.6).contains(&bank))
            || bank > 0.9
            || terrain::track_near(x, z).0 < 3.0
            || clear.tube_distance(x, z, 4.0) < 2.0
        {
            continue;
        }
        let size = 0.35 + 1.5 * hash2(i, 6, 94).powi(3);
        let squash = Vec3::new(
            1.0 + 0.5 * hash2(i, 7, 95),
            0.7 + 0.4 * hash2(i, 8, 96),
            1.0,
        );
        rocks[(i % 3) as usize].push(Mat4::from_scale_rotation_translation(
            squash * size,
            Quat::from_rotation_y(hash2(i, 9, 97) * TAU),
            Vec3::new(x, ground(x, z) + size * 0.12, z),
        ));
    }
    for (seed, matrices) in rocks.into_iter().enumerate() {
        if !matrices.is_empty() {
            scene.add_instanced_mesh(
                InstancedMesh::from_matrices(
                    Geometry::custom(rock_mesh(seed as u32 * 7 + 3)),
                    rock,
                    matrices,
                )
                .with_name("rocks")
                .with_pickable(false),
            );
        }
    }
    Ok(())
}
