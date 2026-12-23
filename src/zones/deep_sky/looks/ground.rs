//! The islands: turf over torn rock, with roots and pipes hanging out of it, sand on the one over her
//! back, and tiles on that of the diving board. Many more hang further out, each with something of the
//! park still on it.

use std::f32::consts::{PI, TAU};
use std::sync::Arc;

use relic::core::Vertex;
use relic::prelude::*;

use super::super::land;
use super::super::plan::{BEACH, FUNNEL, FUNNEL_RADIUS, ISLANDS, LAWN, MIDDLE, TOWER};
use super::hash;
use crate::assets::{TexKind, register};
use crate::interact::kit::{Parts, plain};
use crate::zone::{BuildCtx, BuildResult, Collider};

/// The ones further out: where, how large next to the island they are a copy of, and how turned.
const FAR: [(Vec3, f32, f32); 26] = [
    (Vec3::new(56.0, -3.0, 10.0), 1.0, 0.4),
    (Vec3::new(-54.0, -1.0, -10.0), 1.2, 1.4),
    (Vec3::new(26.0, 13.0, -44.0), 1.1, 2.0),
    (Vec3::new(-28.0, -2.0, -46.0), 1.4, 3.1),
    (Vec3::new(66.0, 26.0, -36.0), 0.9, 0.2),
    (Vec3::new(-64.0, 30.0, -14.0), 1.3, 4.0),
    (Vec3::new(4.0, -4.5, -66.0), 1.6, 5.1),
    (Vec3::new(60.0, -2.0, 66.0), 1.5, 2.6),
    (Vec3::new(-42.0, -5.0, 80.0), 1.2, 0.9),
    (Vec3::new(6.0, -4.0, 88.0), 1.5, 3.7),
    (Vec3::new(78.0, 10.0, 8.0), 1.9, 1.1),
    (Vec3::new(-84.0, 6.0, -22.0), 2.0, 2.2),
    (Vec3::new(66.0, 34.0, -62.0), 1.6, 5.5),
    (Vec3::new(-70.0, 38.0, -58.0), 1.7, 0.6),
    (Vec3::new(-14.0, 24.0, -104.0), 2.0, 4.4),
    (Vec3::new(40.0, 2.0, -108.0), 2.4, 1.9),
    (Vec3::new(112.0, 24.0, -40.0), 2.3, 3.3),
    (Vec3::new(-118.0, 28.0, 30.0), 2.4, 2.9),
    (Vec3::new(98.0, 40.0, 62.0), 2.1, 0.1),
    (Vec3::new(-88.0, 14.0, 84.0), 2.2, 1.6),
    (Vec3::new(28.0, 32.0, 116.0), 2.3, 4.8),
    (Vec3::new(-64.0, -3.0, -112.0), 2.6, 5.9),
    (Vec3::new(136.0, 6.0, 26.0), 2.8, 2.4),
    (Vec3::new(-150.0, 10.0, -62.0), 3.0, 0.8),
    (Vec3::new(84.0, 16.0, -140.0), 3.0, 3.9),
    (Vec3::new(-30.0, 48.0, -168.0), 3.0, 1.2),
];

/// The hole in the beach, from the middle of its island.
fn hole(index: usize) -> Option<land::Hole> {
    (index == BEACH).then(|| {
        let at = FUNNEL - ISLANDS[index].at;
        (Vec2::new(at.x, at.z), FUNNEL_RADIUS)
    })
}

/// Adds them, and what one stands on. Returns what is there only by night: everything far out.
pub fn add(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    colliders: &mut Vec<Collider>,
) -> BuildResult<Vec<NodeId>> {
    let mut of = |scene: &mut Scene, dir: &str, name: &str, tile: f32| {
        (ctx.assets.material(scene, dir, name, tile)).map(|look| look.with_rim(0.0))
    };
    let turf = of(scene, "greenhouse", "grass", 2.2)?.with_color_hex(0xc4d2b0);
    let sand = of(scene, "links", "beach_sand", 2.6)?.with_color_hex(0xf2e2c4);
    let tiles = of(scene, "deep-end", "deck", 2.0)?;
    let stone = of(scene, "links", "rock_moss", 3.1)?.with_color_hex(0xfff2e6);
    for (index, island) in ISLANDS.iter().enumerate() {
        let ground = land::ground(island, index as u32, hole(index));
        colliders.push(Collider::Mesh {
            mesh: Arc::new(ground.whole()),
            position: island.at,
            rotation: Quat::IDENTITY,
            scale: Vec3::ONE,
        });
        let top = match index {
            BEACH => sand,
            TOWER => tiles,
            _ => turf,
        };
        for (mesh, look, name) in [
            (ground.top, top, "island"),
            (ground.rock, stone, "island-rock"),
        ] {
            let mesh = Mesh::new(Geometry::custom(mesh), look).with_name(name);
            scene.add(mesh.with_position(island.at));
        }
    }
    roots(scene);
    tufts(scene, ctx)?;
    let hedges = hedges(scene, colliders);

    // Far off, the same three over and over.
    let models: Vec<[Geometry; 2]> = [LAWN, 1, TOWER]
        .iter()
        .map(|index| {
            let whole = land::ground(&ISLANDS[*index], 40 + *index as u32, None);
            [Geometry::custom(whole.top), Geometry::custom(whole.rock)]
        })
        .collect();
    let mut dry = Vec::from(hedges);
    for (model, pair) in models.iter().enumerate() {
        let places: Vec<Transform> = (FAR.iter().enumerate())
            .filter(|(k, _)| k % models.len() == model)
            .map(|(_, (at, size, turn))| {
                Transform::from_translation(*at)
                    .with_rotation(Quat::from_rotation_y(*turn))
                    .with_scale(Vec3::splat(*size))
            })
            .collect();
        for (geometry, look) in pair.iter().zip([turf, stone]) {
            let many = InstancedMesh::from_transforms(geometry.clone(), look, places.clone())
                .with_name("far-islands")
                .with_cast_shadow(false)
                .with_pickable(false)
                .with_frustum_culled(false);
            dry.push(scene.add_instanced_mesh(many));
        }
    }
    dry.extend(relics(scene));
    Ok(dry)
}

/// Roots and broken pipes that hang out of the rock under the edges.
fn roots(scene: &mut Scene) {
    let (mut wood, mut iron) = (Parts::new(), Parts::new());
    for (index, island) in ISLANDS.iter().enumerate() {
        for k in 0..16_u32 {
            let seed = index as u32 * 100 + k;
            let roll = |j: u32| hash(seed, 800 + j);
            let a = (k as f32 + roll(1)) / 16.0 * TAU;
            let out = Vec3::new(a.cos(), 0.0, a.sin());
            let from = island.at + out * (land::edge(island, index as u32, a) * 0.93)
                - Vec3::Y * (0.22 + 0.5 * roll(2));
            if index != BEACH && k % 8 == 3 {
                let end = from + out * (0.55 + 0.4 * roll(3)) - Vec3::Y * 0.1;
                iron.rod(from - out * 0.4, end, 0.055, 12);
                iron.ring(end, out, 0.056, 0.012);
                continue;
            }
            let long = 0.7 + 1.9 * roll(4);
            let side = out.cross(Vec3::Y);
            let points: Vec<Vec3> = (0..=5)
                .map(|j| {
                    let t = j as f32 / 5.0;
                    let sway = (t * 5.0 + k as f32).sin() * 0.16 * t;
                    from + out * (0.34 * (t * 2.6).min(1.0) * (1.0 - 0.6 * t)) + side * sway
                        - Vec3::Y * (long * t * t)
                })
                .collect();
            for (j, pair) in points.windows(2).enumerate() {
                let wide = |j: usize| 0.024 * (1.0 - j as f32 / 5.6) * (0.6 + 0.8 * roll(5));
                wood.cone(pair[0], pair[1], wide(j), wide(j + 1), 5);
            }
        }
    }
    let bark = plain(0x4a382a, 0.95, 0.0);
    let rust = plain(0x5f4234, 0.75, 0.55);
    for (parts, look) in [(wood, bark), (iron, rust)] {
        scene.add(Mesh::new(Geometry::custom(parts.mesh()), look).with_name("roots"));
    }
}

/// Grass that stands up, thick along the edges and thin where one walks.
fn tufts(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<()> {
    let picture = register(
        scene,
        &ctx.assets.texture("greenhouse/tuft.png", TexKind::Color)?,
    );
    let look = StandardMaterial::new([0.62, 0.74, 0.52], 0.0, 0.9)
        .with_albedo_map(picture)
        .with_alpha_cutoff(0.42)
        .with_double_sided(true)
        .with_rim(0.0)
        .with_translucency(0.45, 0xd8f0b0);
    // Two cards across each other, their foot at the origin.
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for turn in [0.0, 1.05, 2.1_f32] {
        let side = Vec3::new(turn.cos(), 0.0, turn.sin());
        let n = (side.cross(Vec3::Y) * 0.35 + Vec3::Y)
            .normalize()
            .to_array();
        let base = mesh.vertices.len() as u16;
        for (x, y, uv) in [
            (-0.5, 0.0, [0.0, 1.0]),
            (0.5, 0.0, [1.0, 1.0]),
            (0.5, 1.0, [1.0, 0.0]),
            (-0.5, 1.0, [0.0, 0.0]),
        ] {
            let p = side * x + Vec3::Y * y;
            mesh.vertices.push(Vertex::new(p.to_array(), n, uv));
        }
        mesh.indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let mut places = Vec::new();
    for (index, island) in ISLANDS.iter().enumerate() {
        if matches!(index, BEACH | TOWER) {
            continue;
        }
        for k in 0..(island.radius * island.radius * 9.0) as u32 {
            let seed = index as u32 * 4000 + k;
            let roll = |j: u32| hash(seed, 820 + j);
            let a = roll(1) * TAU;
            let far = roll(2).powf(0.36);
            if far < 0.55 && roll(3) < 0.75 {
                continue;
            }
            let r = land::edge(island, index as u32, a) * far * 0.985;
            let size = 0.16 + 0.20 * roll(4) + 0.10 * far;
            places.push(
                Transform::from_translation(
                    island.at + Vec3::new(a.cos() * r, -0.05 - 0.10 * far.powi(14), a.sin() * r),
                )
                .with_rotation(Quat::from_rotation_y(roll(5) * TAU))
                .with_scale(Vec3::new(size * 1.3, size, size * 1.3)),
            );
        }
    }
    let many = InstancedMesh::from_transforms(Geometry::custom(mesh), look, places)
        .with_name("tufts")
        .with_cast_shadow(false)
        .with_pickable(false);
    scene.add_instanced_mesh(many);
    Ok(())
}

/// Where a clipped hedge stands on the edge of the lawn: from and to, in degrees round it. In the sea
/// the kelp is there.
pub const HEDGES: [(f32, f32); 4] = [
    (-80.0, -48.0),
    (-132.0, -103.0),
    (22.0, 66.0),
    (114.0, 158.0),
];

/// The hedges of the lawn: box, cut square and grown out again since.
fn hedges(scene: &mut Scene, colliders: &mut Vec<Collider>) -> [NodeId; 2] {
    let island = ISLANDS[LAWN];
    let mut core = Parts::new();
    let mut leaves = Vec::new();
    let (tall, wide) = (0.78, 0.30);
    for (n, (from, to)) in HEDGES.into_iter().enumerate() {
        let at = |k: f32, side: f32, y: f32| {
            let a = (from + (to - from) * k).to_radians();
            let r = island.radius - 0.85 + side;
            island.at + Vec3::new(a.cos() * r, y, a.sin() * r)
        };
        let round = |k: f32, v: f32, off: f32| {
            // Round it from one foot over the top to the other.
            let a = v * PI;
            let square = |x: f32| x.signum() * x.abs().powf(0.35);
            let ends = 1.0 - (2.0 * k - 1.0).abs().powi(16) * 0.5;
            (
                at(
                    k,
                    -square(a.cos()) * (wide + off) * ends,
                    square(a.sin()) * (tall + off) - 0.03,
                ),
                [k, v],
            )
        };
        core.sheet(30, 16, |k, v| {
            let (p, uv) = round(k, v, -0.045);
            (p, uv)
        });
        let long = (to - from).to_radians() * island.radius;
        for i in 0..(long * 330.0) as u32 {
            let roll = |j: u32| hash(n as u32 * 9000 + i, 860 + j);
            let (k, v) = (roll(1), roll(2));
            let (p, _) = round(k, v, 0.03 * roll(3) - 0.05);
            let out = (p - at(k, 0.0, tall * 0.45)).normalize_or(Vec3::Y);
            let lean = Quat::from_rotation_arc(Vec3::Y, out);
            let size = 0.075 + 0.06 * roll(4);
            leaves.push(
                Transform::from_translation(p)
                    .with_rotation(lean * Quat::from_rotation_y(roll(5) * TAU))
                    .with_scale(Vec3::splat(size)),
            );
        }
        for i in 0..5 {
            let k = (i as f32 + 0.5) / 5.0;
            let a = (from + (to - from) * k).to_radians();
            colliders.push(Collider::Box {
                center: at(k, 0.0, tall * 0.5),
                half_extents: Vec3::new(wide, tall * 0.5, long / 10.0),
                rotation: Quat::from_rotation_y(-a),
            });
        }
    }
    let dark = plain(0x16240f, 0.95, 0.0).with_double_sided(true);
    let core = scene.add(Mesh::new(Geometry::custom(core.mesh()), dark).with_name("hedge"));
    // A sprig: five small leaves about a stalk.
    let mut sprig = MeshData::new(Vec::new(), Vec::new());
    for k in 0..5 {
        let a = k as f32 * 2.4;
        let out = Vec3::new(a.cos(), 0.7, a.sin()).normalize();
        let side = out.cross(Vec3::Y).normalize_or(Vec3::X) * 0.24;
        let foot = Vec3::Y * (0.12 * k as f32);
        let n = (Vec3::Y * 0.8 + out * 0.5).normalize().to_array();
        let base = sprig.vertices.len() as u16;
        for p in [
            foot,
            foot + out * 0.45 + side,
            foot + out * 0.85,
            foot + out * 0.45 - side,
        ] {
            sprig
                .vertices
                .push(Vertex::new(p.to_array(), n, [0.0, 0.0]));
        }
        sprig
            .indices
            .extend([base, base + 1, base + 2, base, base + 2, base + 3]);
    }
    let green = plain(0x5f8544, 0.55, 0.0)
        .with_double_sided(true)
        .with_translucency(0.4, 0xc8e890);
    let many = InstancedMesh::from_transforms(Geometry::custom(sprig), green, leaves)
        .with_name("hedge-leaves")
        .with_cast_shadow(false)
        .with_pickable(false);
    [core, scene.add_instanced_mesh(many)]
}

/// What still stands on the far ones: lamp posts, alight, and lengths of slide that begin and end in
/// the air.
fn relics(scene: &mut Scene) -> Vec<NodeId> {
    let (mut iron, mut bulbs) = (Parts::new(), Parts::new());
    let mut tubes = [Parts::new(), Parts::new(), Parts::new()];
    for (k, (at, size, turn)) in FAR.iter().enumerate() {
        let spin = Quat::from_rotation_y(*turn);
        let on = |x: f32, y: f32, z: f32| *at + spin * Vec3::new(x, y, z);
        let near = (*at - MIDDLE).length() < 95.0;
        if k % 4 != 2 {
            let foot = on(1.4 * size, 0.0, 1.8 * size);
            iron.cone(
                foot,
                foot + Vec3::Y * 4.4,
                0.11,
                0.055,
                if near { 9 } else { 5 },
            );
            iron.cone(foot + Vec3::Y * 4.95, foot + Vec3::Y * 5.2, 0.27, 0.04, 6);
            bulbs.bead(0.20, foot + Vec3::Y * 4.7, Quat::IDENTITY);
        }
        if k % 2 == 0 {
            // It winds up out of the turf and over the edge, and is broken off there.
            let points: Vec<Vec3> = (0..=6)
                .map(|j| {
                    let t = j as f32 / 6.0;
                    let a = t * 4.4;
                    let r = (1.4 + 5.2 * t) * size;
                    on(
                        a.cos() * r,
                        (0.2 + 6.8 * (1.0 - t)) * size.sqrt(),
                        a.sin() * r,
                    )
                })
                .collect();
            tubes[k / 2 % 3].bent(&points, 0.62, if near { 18 } else { 9 });
            for p in points.iter().take(5) {
                iron.rod(p.with_y(at.y - 0.3), *p, 0.05, 5);
            }
        }
    }
    let mut nodes = Vec::new();
    let mut add = |scene: &mut Scene, parts: Parts, look: StandardMaterial| {
        let mesh = Mesh::new(Geometry::custom(parts.mesh()), look)
            .with_name("relics")
            .with_cast_shadow(false)
            .with_pickable(false);
        nodes.push(scene.add(mesh));
    };
    add(scene, iron, plain(0x2c342f, 0.6, 0.4));
    let lamp = plain(0xffd090, 0.6, 0.0).with_emissive(5.0);
    add(scene, bulbs, lamp);
    for (parts, hex) in tubes.into_iter().zip([0x2f8a88, 0xd06a52, 0xd8a83a]) {
        add(scene, parts, plain(hex, 0.34, 0.0).with_clearcoat(0.6, 0.2));
    }
    nodes
}
