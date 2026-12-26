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
    (Vec3::new(-62.0, 3.0, -34.0), 1.2, 1.4),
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

/// Which of the islands they are copies of, in turn.
const MODELS: [usize; 3] = [LAWN, 1, TOWER];

/// Whether what is on one at `at` can be made out from where one walks.
fn near(at: Vec3) -> bool {
    (at - MIDDLE).length() < 95.0
}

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
    let sand = of(scene, "links", "beach_sand", 2.6)?.with_color_hex(0xf2e2c4);
    let tiles = of(scene, "deep-end", "deck", 2.0)?;
    let coat = of(scene, "links", "tram_paint", 1.4)?;
    let [turf, stone] = turf_and_stone(scene, ctx)?;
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
    let far = tufts(scene, ctx)?;
    let hedges = hedges(scene, colliders);

    let mut dry = Vec::from(hedges);
    dry.push(far);
    // Far off, the same three over and over.
    for (model, index) in MODELS.into_iter().enumerate() {
        let places = (0..FAR.len())
            .filter(|k| k % MODELS.len() == model)
            .map(hangs)
            .collect();
        dry.extend(copies(scene, index, places, [turf, stone]));
    }
    dry.extend(relics(scene, coat));
    Ok(dry)
}

/// The park as one sees it from the slides that lead into it and out of it: six of its islands, far off
/// round `middle`, which is as high as the top of the cloud. None comes near the `way` of the slide.
pub fn from_afar(
    scene: &mut Scene,
    ctx: &mut BuildCtx<'_>,
    middle: Vec3,
    way: &[Vec3],
) -> BuildResult<Vec<NodeId>> {
    /// Which way each is, in degrees, how far, how high, and how large.
    const ROUND: [(f32, f32, f32, f32); 6] = [
        (15.0, 78.0, 9.0, 1.6),
        (72.0, 120.0, 20.0, 2.4),
        (128.0, 84.0, 8.0, 1.4),
        (196.0, 135.0, 26.0, 2.6),
        (251.0, 92.0, 11.0, 1.8),
        (308.0, 112.0, 17.0, 2.2),
    ];
    const CLEAR: f32 = 55.0;
    let [turf, stone] = turf_and_stone(scene, ctx)?;
    let places: Vec<Transform> = (ROUND.iter().enumerate())
        .map(|(k, &(turn, mut far, high, size))| {
            let out = Vec2::from_angle(turn.to_radians());
            let at = |far: f32| middle + Vec3::new(out.x * far, high, out.y * far);
            while far < 240.0 && way.iter().any(|on| on.distance(at(far)) < CLEAR) {
                far += 10.0;
            }
            let roll = |j: u32| hash(k as u32, 880 + j);
            Transform::from_translation(at(far))
                .with_rotation(Quat::from_rotation_y(roll(1) * TAU))
                .with_scale(Vec3::new(1.0 + 0.4 * roll(2), 1.0, 1.0 + 0.3 * roll(3)) * size)
        })
        .collect();
    let mut nodes = Vec::new();
    for (k, index) in [LAWN, 1].into_iter().enumerate() {
        let own = places.iter().skip(k).step_by(2).copied().collect();
        nodes.extend(copies(scene, index, own, [turf, stone]));
    }
    Ok(nodes)
}

fn turf_and_stone(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<[StandardMaterial; 2]> {
    let mut of = |dir: &str, name: &str, tile: f32, colour: u32| {
        let look = ctx.assets.material(scene, dir, name, tile)?;
        BuildResult::Ok(look.with_rim(0.0).with_color_hex(colour))
    };
    Ok([
        of("greenhouse", "grass", 2.2, 0x98b4a6)?,
        of("pier", "rock", 3.4, 0xfff2e6)?,
    ])
}

/// Copies of island `index` at `places`, its top and its rock.
fn copies(
    scene: &mut Scene,
    index: usize,
    places: Vec<Transform>,
    looks: [StandardMaterial; 2],
) -> [NodeId; 2] {
    let whole = land::ground(&ISLANDS[index], 40 + index as u32, None);
    let [top, rock] = looks;
    [(whole.top, top), (whole.rock, rock)].map(|(mesh, look)| {
        let many = InstancedMesh::from_transforms(Geometry::custom(mesh), look, places.clone())
            .with_name("far-islands")
            .with_cast_shadow(false)
            .with_pickable(false)
            .with_frustum_culled(false);
        scene.add_instanced_mesh(many)
    })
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
            // A few are as thick as an arm, and are seen from the next island.
            let stout = roll(5) * roll(5);
            let long = 0.8 + 1.5 * roll(4) + 1.7 * stout;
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
                let wide = |j: usize| (0.020 + 0.060 * stout) * (1.0 - j as f32 / 5.6);
                wood.cone(pair[0], pair[1], wide(j), wide(j + 1), 6);
            }
        }
    }
    let bark = plain(0x4a382a, 0.95, 0.0);
    let rust = plain(0x5f4234, 0.75, 0.55);
    for (parts, look) in [(wood, bark), (iron, rust)] {
        // Their shadows would lie on the rock they hang from, where nobody looks.
        let mesh = Mesh::new(Geometry::custom(parts.mesh()), look).with_name("roots");
        scene.add(mesh.with_cast_shadow(false));
    }
}

/// Grass that stands up, thick along the edges and thin where one walks; and a third as much on the
/// nearer ones of those far out. Returns the latter.
fn tufts(scene: &mut Scene, ctx: &mut BuildCtx<'_>) -> BuildResult<NodeId> {
    let picture = register(
        scene,
        &ctx.assets.texture("greenhouse/tuft.png", TexKind::Color)?,
    );
    // No light goes through it: there is one under the edge of the lawn when she lies at the jetty, and
    // single tufts would burn in it like flames.
    let look = StandardMaterial::new([0.50, 0.60, 0.60], 0.0, 0.9)
        .with_albedo_map(picture)
        .with_alpha_cutoff(0.42)
        .with_rim(0.0);
    // Three cards across each other, their foot at the origin. Each is seen from one side only: on the
    // back of a card the light would come from below, out of the ground.
    let mut mesh = MeshData::new(Vec::new(), Vec::new());
    for turn in [0.0, TAU / 3.0, TAU / 1.5] {
        let side = Vec3::new(turn.cos(), 0.0, turn.sin());
        // As the turf they stand in, all of them alike.
        let n = Vec3::Y.to_array();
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
    let mut far = Vec::new();
    for (k, (at, size, _)) in FAR.iter().enumerate() {
        if !near(*at) {
            continue;
        }
        let model = MODELS[k % MODELS.len()];
        let (island, stands) = (ISLANDS[model], hangs(k));
        for i in 0..((island.radius * size).powi(2) * 1.5) as u32 {
            let roll = |j: u32| hash(k as u32 * 3000 + i, 840 + j);
            let a = roll(1) * TAU;
            let out = roll(2).powf(0.42);
            let r = land::edge(&island, 40 + model as u32, a) * out * 0.98;
            let foot = Vec3::new(a.cos() * r, -0.03 - 0.10 * out.powi(14), a.sin() * r);
            let high = 0.26 + 0.34 * roll(4);
            far.push(
                Transform::from_translation(
                    stands.position + stands.rotation * (foot * stands.scale),
                )
                .with_rotation(Quat::from_rotation_y(roll(5) * TAU))
                .with_scale(Vec3::new(high * 1.6, high, high * 1.6)),
            );
        }
    }
    let mesh = Geometry::custom(mesh);
    let mut pale = look;
    pale.color = [0.85, 1.05, 0.95];
    let [_, far] = [
        ("tufts", look, places),
        // From afar their shaded side would be all one sees of them, as dark spots.
        ("far-tufts", pale, far),
    ]
    .map(|(name, look, places)| {
        let many = InstancedMesh::from_transforms(mesh.clone(), look, places)
            .with_name(name)
            .with_cast_shadow(false)
            .with_pickable(false);
        scene.add_instanced_mesh(many)
    });
    Ok(far)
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
            // It is round at its ends.
            let ends = (1.0 - (2.0 * k - 1.0).abs().powi(22)).max(0.0).sqrt();
            (
                at(
                    k,
                    -square(a.cos()) * (wide + off) * ends,
                    square(a.sin()) * (tall + off) * (0.93 + 0.07 * ends) - 0.03,
                ),
                [k, v],
            )
        };
        core.sheet(60, 16, |k, v| {
            let (p, uv) = round(k, v, -0.045);
            (p, uv)
        });
        let long = (to - from).to_radians() * island.radius;
        for i in 0..(long * 760.0) as u32 {
            let roll = |j: u32| hash(n as u32 * 9000 + i, 860 + j);
            // As many on its sides, down to the turf, as on top; and enough round its ends.
            let k = if i % 7 == 0 {
                let end = 0.03 * roll(1) * roll(1);
                if i % 2 == 0 { end } else { 1.0 - end }
            } else {
                roll(1)
            };
            let v = if roll(6) < 0.6 {
                let up = roll(2).powf(1.0 / 0.35).asin() / PI;
                if roll(7) < 0.5 { up } else { 1.0 - up }
            } else {
                roll(2)
            };
            let (p, _) = round(k, v, 0.03 * roll(3) - 0.05);
            let out = (p - at(k, 0.0, tall * 0.45)).normalize_or(Vec3::Y);
            let lean = Quat::from_rotation_arc(Vec3::Y, out);
            let size = 0.048 + 0.032 * roll(4);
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
    let dark = plain(0x2c4030, 0.95, 0.0).with_double_sided(true);
    let core = scene.add(Mesh::new(Geometry::custom(core.mesh()), dark).with_name("hedge"));
    // A sprig: four small leaves about a stalk.
    let mut sprig = MeshData::new(Vec::new(), Vec::new());
    for k in 0..4 {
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
    let green = plain(0x4c6a5a, 0.85, 0.0)
        .with_double_sided(true)
        .with_translucency(0.3, 0xa8d0a0);
    let count = leaves.len();
    let mut many = InstancedMesh::from_transforms(Geometry::custom(sprig), green, leaves)
        .with_name("hedge-leaves")
        .with_cast_shadow(false)
        .with_pickable(false);
    // No two are quite the same green.
    for index in 0..count {
        let (light, yellow) = (hash(index as u32, 870), hash(index as u32, 871));
        let light = 0.85 + 0.30 * light;
        many.set_color_at(index, [light * (0.92 + 0.16 * yellow), light, light * 0.96]);
    }
    [core, scene.add_instanced_mesh(many)]
}

/// Where far one number `k` hangs, how it leans and how it is drawn out: no two are the same.
fn hangs(k: usize) -> Transform {
    let (at, size, turn) = FAR[k];
    let roll = |j: u32| hash(k as u32, 890 + j);
    let leans = Quat::from_rotation_x(0.20 * (roll(1) - 0.5))
        * Quat::from_rotation_z(0.20 * (roll(2) - 0.5));
    let drawn = Vec3::new(
        0.80 + 0.55 * roll(3),
        0.9 + 0.4 * roll(4),
        0.80 + 0.45 * roll(5),
    );
    Transform::from_translation(at)
        .with_rotation(leans * Quat::from_rotation_y(turn))
        .with_scale(drawn * size)
}

/// A place on far one number `k`: across and along from its middle in its own metres, and how high.
fn upon(k: usize, x: f32, y: f32, z: f32) -> Vec3 {
    let (at, size, _) = FAR[k];
    let stands = hangs(k);
    at + stands.rotation * (Vec3::new(x, 0.0, z) * stands.scale / size + Vec3::Y * y)
}

/// The middle of the rock of far one number `k`: what is tied to it ends there.
pub fn rock(k: usize) -> Vec3 {
    let (at, size, _) = FAR[k];
    at - Vec3::Y * (1.2 * size)
}

/// The foot of the lamp post on it, if it has one.
fn post(k: usize) -> Option<Vec3> {
    let size = FAR[k].1;
    (k % 4 != 2).then(|| upon(k, 1.4 * size, 0.0, 1.8 * size))
}

/// Where the lamps of the nearer ones are, and how large what they stand on is.
pub fn far_lamps() -> impl Iterator<Item = (Vec3, f32)> {
    (FAR.iter().enumerate())
        .filter(|(_, (at, ..))| near(*at))
        .filter_map(|(k, (_, size, _))| Some((post(k)? + Vec3::Y * 4.7, *size)))
}

/// Where the nearer ones are and how wide, for their shadows on the cloud.
pub fn far_shadows() -> impl Iterator<Item = (Vec3, f32)> {
    (FAR.iter())
        .filter(|(at, ..)| near(*at))
        .map(|(at, size, _)| (*at, 6.4 * size))
}

/// What still stands on the far ones: lamp posts, alight, and lengths of slide that begin and end in
/// the air.
fn relics(scene: &mut Scene, coat: StandardMaterial) -> Vec<NodeId> {
    let (mut iron, mut bulbs) = (Parts::new(), Parts::new());
    let mut tubes = [Parts::new(), Parts::new(), Parts::new()];
    for (k, (at, size, _)) in FAR.iter().enumerate() {
        let on = |x: f32, y: f32, z: f32| upon(k, x, y, z);
        let near = near(*at);
        if let Some(foot) = post(k) {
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
            // It winds up out of the turf and over the edge, and is broken off there: open at both ends.
            let way = |t: f32, foot: bool| {
                let a = t * 4.4;
                let r = (1.4 + 5.2 * t) * size;
                let high = (0.2 + 6.8 * (1.0 - t)) * size.sqrt();
                on(a.cos() * r, if foot { -0.3 } else { high }, a.sin() * r)
            };
            let frame = |t: f32| {
                let on = (way(t + 0.01, false) - way(t - 0.01, false)).normalize_or(Vec3::X);
                let side = on.cross(Vec3::Y).normalize_or(Vec3::Z);
                (way(t, false), on, side, side.cross(on))
            };
            let tube = &mut tubes[k / 2 % 3];
            let (around, along) = if near { (22, 40) } else { (10, 18) };
            tube.sheet(around, along, |u, v| {
                let (at, _, side, up) = frame(v);
                let a = u * TAU;
                // Broken, not sawn.
                let torn = 0.04 * (a * 5.0 + k as f32).sin() + 0.03 * (a * 11.0).sin();
                let end = if v > 0.99 { torn } else { 0.0 };
                let at = if end == 0.0 {
                    at
                } else {
                    way(v + end * 0.3, false)
                };
                let p = at + (side * a.cos() + up * a.sin()) * 0.62;
                (p, [u * 3.9, v * 23.0 * size])
            });
            if near {
                for j in 0..9 {
                    let (at, on, ..) = frame(0.02 + j as f32 * 0.12);
                    tube.ring(at, on, 0.635, 0.035);
                }
            }
            for j in 0..5 {
                let t = j as f32 / 6.0 + 0.02;
                iron.rod(way(t, true), way(t, false) - Vec3::Y * 0.6, 0.05, 5);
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
        add(
            scene,
            parts,
            coat.with_color_hex(hex).with_double_sided(true),
        );
    }
    nodes
}
