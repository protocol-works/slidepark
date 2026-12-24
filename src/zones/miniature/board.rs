//! The park on the table and the park outside: the same meshes under two groups, drawn from the
//! same state.

use std::f32::consts::{PI, TAU};

use relic::core::{MeshEntry, SceneNode};
use relic::glam::Vec4;
use relic::prelude::*;

use super::conductor;
use super::drips::DRIPS;
use super::ground::{self, DOME};
use super::loose;
use super::movers;
use super::paints::Paints;
use super::park::{self, Track};
use super::pour::{Pour, Shapes};
use super::scale::{TABLE_TOP, TIMES, grown};
use super::sides::BOATS;
use super::small::{Swatch, woven};
use super::state::{POURS_AT, PUFFS, Stage, TREE, Tram, Tree};
use super::tram;
use crate::interact::kit::{Parts, plain};
use crate::interact::things::unshadowed;
use crate::zone::FilmModel;
use crate::zones::cinema::hash;

/// What there is of the table at one size.
#[derive(Clone, Copy, Debug)]
pub struct Board {
    size: f32,
    pub root: NodeId,
    tram: NodeId,
    headlamps: NodeId,
    /// The conductor, and the light in the cabs: both are gone when the tram is home for good.
    aboard: NodeId,
    conductor: conductor::Nodes,
    tree: NodeId,
    water: NodeId,
    boats: [NodeId; BOATS],
    puffs: [NodeId; PUFFS],
    flowers: [NodeId; 3],
    reel: NodeId,
    wheel: NodeId,
    /// The rim and the spokes of the reel, which glow.
    rim: [Option<NodeId>; 4],
    snow: NodeId,
    flakes: NodeId,
    /// The drops from the can, and what comes up where they fall.
    drops: NodeId,
    opened: NodeId,
    pour: Pour,
}

/// Hangs `geometry` in `group`.
pub fn put(
    scene: &mut Scene,
    group: Group,
    geometry: &Geometry,
    paint: StandardMaterial,
    name: &str,
) -> NodeId {
    let glass = paint.blend_mode != BlendMode::Opaque;
    let mesh = Mesh::new(geometry.clone(), paint)
        .with_name(name)
        .with_cast_shadow(!glass);
    scene.add_mesh_to(group, mesh)
}

/// What stands still on the table of 1936, for a light of its own. The tram, the fallen tree, the
/// reels and all that comes with a puzzle are not in it: they would leave their shadows behind.
pub fn model(scene: &Scene) -> FilmModel {
    let graph = scene.graph();
    let here = |node: NodeId, names: &[&str]| {
        let known = |n: &SceneNode| names.contains(&n.name.as_str());
        let board = graph.node(node).filter(|n| known(n)).and_then(|n| n.parent);
        board.is_some_and(|board| {
            graph.node(board).is_some_and(|n| n.name == "board")
                && graph.world_matrix(board).x_axis.length() < 2.0
        })
    };
    let wears = |m: &&MeshEntry| {
        here(m.node, &["ground", "edge", "park"]) && m.material.blend_mode == BlendMode::Opaque
    };
    let wears: Vec<NodeId> = (scene.meshes().iter().filter(wears))
        .map(|m| m.node)
        .collect();
    FilmModel {
        // [`park::Pile::finish`] puts it last.
        painted: wears.last().map(|node| (*node, Swatch::Dark.field())),
        wears,
        stands: (scene.instanced_meshes().iter().map(|m| m.node))
            .filter(|node| here(*node, &["sponge"]))
            .collect(),
        fine: TIMES,
    }
}

/// The two boards, whose meshes are the same.
pub fn boards(
    scene: &mut Scene,
    paints: &Paints,
    track: &Track,
    meadow: &[Vec<Vec4>; 3],
) -> [Board; 2] {
    let stuff = &paints.stuff;
    let shared = |parts: Parts| Geometry::custom(parts.mesh());
    let ground = Geometry::custom(ground::mesh());
    let edges = [-9.0, 9.0].map(|proud| Geometry::custom(ground::edge(TABLE_TOP - 0.05, proud)));
    let snow = Geometry::custom(snow());
    // What stands outside is as large and in the same places, but one comes nearer to it.
    let made = |meshes: Vec<(Option<park::Kind>, MeshData)>, size: f32| -> Vec<_> {
        (meshes.into_iter())
            .map(|(kind, mesh)| (paints.of(kind, size), Geometry::custom(mesh)))
            .collect()
    };
    let park = [
        made(park::build(track, false), 1.0),
        made(park::build(track, true), TIMES),
    ];
    let car = [made(movers::tram(), 1.0), made(tram::fine(), TIMES)];
    let glass = [movers::headlamps(), tram::headlamps()].map(Geometry::custom);
    let (cabin, globes) = (
        Geometry::custom(tram::cabin()),
        Geometry::custom(tram::globes()),
    );
    let crew = conductor::Shapes::new();
    // On the table the lamps of the crew are so small that they may be as bright as the cinema's.
    let (arcs, neon) = (super::crew::light(), super::booth::neon());
    let together = {
        let mut all = Parts::new();
        all.add(&arcs, Mat4::IDENTITY);
        all.add(&neon, Mat4::IDENTITY);
        shared(all)
    };
    let (arcs, neon) = (Geometry::custom(arcs), Geometry::custom(neon));
    let fallen = Geometry::custom(movers::fallen());
    let sponges = [0, 1].map(|kind| {
        let tree = Geometry::custom(movers::sponge(kind));
        (tree, movers::grove(track, kind))
    });
    let flowers = [Swatch::Red, Swatch::Gold, Swatch::Cream]
        .map(|swatch| [false, true].map(|fine| Geometry::custom(movers::flower(swatch, fine))));
    let flake = Geometry::custom(relic::core::sphere_mesh(1.0, 3, 4));
    let boat = Geometry::custom(movers::boat().mesh());
    let flood = {
        let mut sheet = Parts::new();
        let (a, b) = (super::scale::TABLE_MIN, super::scale::TABLE_MAX);
        sheet.sheet(1, 1, |u, v| {
            let at = Vec3::new(a.x + (b.x - a.x) * u, 0.0, b.y + (a.y - b.y) * v);
            (at, [at.x, at.z])
        });
        shared(sheet)
    };
    let puff = {
        let mut cloud = Parts::new();
        for k in 0..7 {
            let a = k as f32 / 7.0 * TAU;
            let r = 0.45 + 0.3 * hash(k, 9);
            let at = Vec3::new(a.cos(), 0.25 * hash(k, 4), a.sin()) * 0.75;
            cloud.egg(Vec3::splat(r), at, Quat::IDENTITY);
        }
        shared(cloud)
    };
    let tiny = loose::tiny(stuff, super::booth::REEL_R).map(|made| {
        made.into_iter()
            .map(|(p, m)| (shared(p), m))
            .collect::<Vec<_>>()
    });
    let shapes = Shapes::new();
    let dust = plain(0xb8ab94, 1.0, 0.0).transparent(0.0);
    [1.0, TIMES].map(|size| {
        let root = scene.add_group("board", grown(size));
        let large = usize::from(size > 1.0);
        put(scene, root, &ground, paints.ground[large], "ground");
        put(scene, root, &edges[large], paints.edge, "edge");
        let snow = put(scene, root, &snow, paints.snow, "snow");
        let still = vec![Mat4::from_scale(Vec3::ZERO); FLAKES];
        let flakes = scene.add_instanced_mesh_to(
            root,
            InstancedMesh::from_matrices(flake.clone(), stuff.matt(0xffffff), still)
                .with_name("flakes")
                .with_cast_shadow(false)
                .with_frustum_culled(false),
        );
        let none = vec![Mat4::from_scale(Vec3::ZERO); DRIPS];
        let [drops, opened] = [
            (&flake, stuff.paint(0xe03a26)),
            (
                &flowers[0][usize::from(size > 1.0)],
                paints.painted(size).with_double_sided(true),
            ),
        ]
        .map(|(mesh, paint)| {
            scene.add_instanced_mesh_to(
                root,
                InstancedMesh::from_matrices(mesh.clone(), paint, none.clone())
                    .with_name("drips")
                    .with_frustum_culled(false),
            )
        });
        for (paint, mesh) in &park[large] {
            put(scene, root, mesh, *paint, "park");
        }
        let tram = scene.add_group_to(root, "tram", Transform::IDENTITY);
        for (paint, mesh) in &car[large] {
            put(scene, tram, mesh, *paint, "tram");
        }
        let aboard = scene.add_group_to(tram, "aboard", Transform::IDENTITY);
        if size > 1.0 {
            for (mesh, glows) in [(&cabin, 0.55), (&globes, 2.6)] {
                let warm = plain(0xffd9a0, 0.6, 0.0).with_emissive(glows);
                let lit = put(scene, aboard, mesh, warm, "cabin");
                unshadowed(scene, lit);
            }
        }
        let conductor = crew.seat(scene, aboard, paints, size);
        let lens = plain(0xfff2d4, 0.3, 0.0);
        let headlamps = put(scene, tram, &glass[large], lens, "headlamps");
        let arc = plain(0xf6f8ff, 0.3, 0.0).with_emissive(11.0);
        let lights: &[_] = if size > 1.0 {
            &[(&arcs, arc), (&neon, paints.neon)]
        } else {
            &[(&together, paints.neon)]
        };
        for (mesh, glows) in lights {
            let lit = put(scene, root, mesh, *glows, "neon");
            unshadowed(scene, lit);
        }
        let tree = scene.add_group_to(root, "tree", Transform::IDENTITY);
        put(scene, tree, &fallen, paints.painted(size), "fallen");
        for ((tree, grove), tint) in sponges.iter().zip(paints.sponge) {
            let trees =
                InstancedMesh::from_matrices(tree.clone(), tint, grove.clone()).with_name("sponge");
            scene.add_instanced_mesh_to(root, trees);
        }
        let pour = Pour::new(scene, paints, &shapes, root, size);
        let water = put(scene, root, &flood, paints.water, "flood");
        let boats = std::array::from_fn(|k| {
            let paper = stuff.matt([0xfbf8f0, 0xf6e7b8, 0xfbf8f0, 0xf6d2c6, 0xfbf8f0][k % 5]);
            put(scene, root, &boat, paper, "boat")
        });
        let puffs = std::array::from_fn(|_| put(scene, root, &puff, dust, "puff"));
        let flowers = std::array::from_fn(|k| {
            let none = vec![Mat4::from_scale(Vec3::ZERO); meadow[k].len()];
            let paint = paints.painted(size).with_double_sided(true);
            let mesh = flowers[k][usize::from(size > 1.0)].clone();
            scene.add_instanced_mesh_to(
                root,
                InstancedMesh::from_matrices(mesh, paint, none)
                    // Outside there are thousands of petals: more than a headset needs.
                    .with_name(if size > 1.0 {
                        "flat-flowers"
                    } else {
                        "flowers"
                    })
                    .with_cast_shadow(false)
                    .with_frustum_culled(false),
            )
        });
        let mut rim = [None; 4];
        let [reel, wheel] = [(&tiny[0], true), (&tiny[1], false)].map(|(made, glows)| {
            let at = Transform::from_translation(super::booth::reel_at())
                .with_rotation(super::booth::REEL_LEAN);
            let group = scene.add_group_to(root, "tiny", at);
            for (k, (mesh, paint)) in made.iter().enumerate() {
                let part = put(scene, group, mesh, *paint, "tiny");
                if glows && let Some(slot) = rim.get_mut(k) {
                    *slot = Some(part);
                }
            }
            group
        });
        Board {
            size,
            root,
            tram,
            headlamps,
            aboard,
            conductor,
            tree,
            water,
            boats,
            puffs,
            flowers,
            reel,
            wheel,
            rim,
            snow,
            flakes,
            drops,
            opened,
            pour,
        }
    })
}

impl Board {
    /// Draws `stage`.
    pub fn draw(&self, scene: &mut Scene, stage: &Stage) {
        let place = |scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat, size: Vec3| {
            if let Some(node) = scene.transform_mut(node) {
                (node.position, node.rotation, node.scale) = (at, turn, size);
            }
        };
        let root = stage.rocked.transform(self.size);
        place(scene, self.root, root.position, root.rotation, root.scale);
        let (at, turn) = stage.car();
        place(scene, self.tram, at, turn, Vec3::ONE);
        if let Some(paint) = scene.material_mut(self.headlamps) {
            // So near the window the same lamp would blind the camera.
            let full = if self.size > 1.0 { 1.3 } else { 14.0 };
            paint.emissive = full * stage.headlamp();
        }
        scene.set_visible(self.aboard, stage.tram != Tram::Home);
        self.conductor.draw(scene, &stage.conductor);
        let rolled = stage.rolled();
        let shaken = match stage.tree {
            Tree::Across(shaken) => shaken * (stage.time * 38.0).sin() * 0.15,
            _ => 0.0,
        };
        let away = rolled * rolled * (3.0 - 2.0 * rolled);
        let lies = TREE + Vec2::new(0.30, 0.10) * away;
        let at = ground::on(lies)
            + Vec3::Y
                * (0.012
                    + 0.11 * (rolled * 2.0 * PI).sin().abs() * (1.0 - rolled)
                    + 0.05 * shaken.abs());
        let turn =
            Quat::from_rotation_y(away * 0.9 + shaken) * Quat::from_rotation_z(-away * (TAU + 5.2));
        place(scene, self.tree, at, turn, Vec3::ONE);

        let flood = stage.sides.flood;
        scene.set_visible(self.water, flood > 0.001);
        let level = water(flood);
        let flat = stage.rocked.turn().inverse();
        let middle = Vec3::new(ground::VALLEY_X, level, 0.0);
        place(
            scene,
            self.water,
            middle - flat * middle.with_y(0.0),
            flat,
            Vec3::ONE,
        );
        for (k, boat) in self.boats.iter().enumerate() {
            let here = flood > 0.25;
            scene.set_visible(*boat, here);
            if !here {
                continue;
            }
            let along = (stage.sides.sail + k as f32 / BOATS as f32).rem_euclid(1.0);
            // From the near shore of the lake down to the end of the table.
            let phase = along * 7.0 + k as f32 * 2.1;
            let x = 0.0 + 1.60 * along;
            let z = ground::VALLEY_Z - 0.06 + 0.10 * phase.sin();
            let bob = 0.0016 * (stage.time * 2.1 + k as f32).sin();
            let ends = (along.min(1.0 - along) * 14.0).min(1.0);
            place(
                scene,
                *boat,
                Vec3::new(x, level + bob - 0.002, z),
                Quat::from_rotation_y(phase.cos() * -0.42)
                    * Quat::from_rotation_x((stage.time * 1.7 + k as f32).sin() * 0.06),
                Vec3::splat(2.3 * ends),
            );
        }
        for (node, puff) in self.puffs.iter().zip(&stage.puffs) {
            let life = puff.age / 1.6;
            let here = puff.size > 0.0 && life < 1.0;
            scene.set_visible(*node, here);
            if here {
                let r = 0.05_f32.min(0.22 * puff.size)
                    + 0.16 * puff.size * (1.0 - (1.0 - life).powi(3));
                place(
                    scene,
                    *node,
                    puff.at + Vec3::Y * (0.05 * life),
                    Quat::from_rotation_y(life),
                    Vec3::new(r, r * 0.45, r),
                );
                if let Some(paint) = scene.material_mut(*node) {
                    paint.opacity = 0.34 * puff.size.clamp(0.6, 1.0) * (1.0 - life).powi(2);
                }
            }
        }
        self.snows(scene, stage);
        self.pour.draw(scene, stage);
        let drips = &stage.sides.drips;
        // Nothing is drawn of what is not there.
        scene.set_visible(self.drops, drips.falling());
        scene.set_visible(self.opened, drips.opened());
        if let Some(mesh) = scene.instanced_mesh_mut(self.drops) {
            mesh.refit_matrices(|index, matrix| *matrix = drips.drop(index));
        }
        if let Some(mesh) = scene.instanced_mesh_mut(self.opened) {
            mesh.refit_matrices(|index, matrix| *matrix = drips.flower(index));
        }
        for part in self.rim.into_iter().flatten() {
            if let Some(paint) = scene.material_mut(part) {
                paint.emissive = stage.beckons();
            }
        }
        for (node, here) in [(self.reel, !stage.taken()), (self.wheel, stage.taken())] {
            scene.set_visible(node, here);
            if let Some(node) = scene.transform_mut(node) {
                node.rotation = super::booth::REEL_LEAN * Quat::from_rotation_z(stage.turning.0);
            }
        }
    }

    /// The snow that lies on the hill, and what is still coming down.
    fn snows(&self, scene: &mut Scene, stage: &Stage) {
        let (cover, falls) = (stage.sides.cover, stage.sides.snow);
        scene.set_visible(self.snow, cover > 0.01);
        if cover > 0.01
            && let Some(paint) = scene.material_mut(self.snow)
        {
            paint.opacity = (cover * 1.6).min(0.96);
        }
        let here = falls > 0.02;
        scene.set_visible(self.flakes, here);
        if !here {
            return;
        }
        let time = stage.time;
        if let Some(mesh) = scene.instanced_mesh_mut(self.flakes) {
            mesh.refit_matrices(|index, matrix| {
                let h = |c: u32| hash(index as u32, c);
                let around = DOME + (Vec2::new(h(1), h(2)) - 0.5) * Vec2::new(1.0, 0.85);
                let speed = 0.05 + 0.03 * h(3);
                let y = 1.55 - (h(4) * 0.6 + time * speed).rem_euclid(0.6);
                let sway = 0.016 * (time * (0.7 + h(5)) + h(6) * 9.0).sin();
                let size = (0.0050 + 0.0036 * h(7)) * (falls * 1.4 - h(8) * 0.4).clamp(0.0, 1.0);
                *matrix = Mat4::from_scale_rotation_translation(
                    Vec3::splat(size),
                    Quat::IDENTITY,
                    Vec3::new(around.x + sway, y, around.y),
                );
            });
        }
    }

    /// The meadow as it comes up while the colour spreads.
    pub fn grow(&self, scene: &mut Scene, meadow: &[Vec<Vec4>; 3], bloom: f32) {
        let from = POURS_AT;
        {
            for (node, meadow) in self.flowers.iter().zip(meadow) {
                scene.set_visible(*node, bloom > 0.0);
                let Some(mesh) = scene.instanced_mesh_mut(*node) else {
                    continue;
                };
                mesh.refit_matrices(|index, matrix| {
                    let Some(flower) = meadow.get(index) else {
                        return;
                    };
                    let at = flower.truncate();
                    let late = at.distance(from) / 2.2;
                    let k = ((bloom * 1.25 - late) / 0.22).clamp(0.0, 1.0);
                    // A flower opens a little too far at first.
                    let up = k * (1.0 + 0.35 * (k * PI).sin());
                    let turn = Quat::from_rotation_y(index as f32 * 2.4)
                        * Quat::from_rotation_x(0.25 * (index as f32).sin());
                    *matrix =
                        Mat4::from_scale_rotation_translation(Vec3::splat(flower.w * up), turn, at);
                });
            }
        }
    }
}

/// Flakes in the air over the hill.
const FLAKES: usize = 320;

/// The snow on the hill: the ground again, a little higher; its picture runs out at the edge.
fn snow() -> MeshData {
    const N: u16 = 64;
    woven(N, N, |i, j| {
        let k = |i: u16| f32::from(i) / f32::from(N) * 2.0 - 1.0;
        // Knots in rings about the dome, so that the edge is round.
        let (x, z) = (k(i), -k(j));
        let square = x.abs().max(z.abs());
        let way = Vec2::new(x, z).normalize_or_zero();
        let round = way.y.atan2(way.x);
        let ragged = 1.0
            + 0.10 * (round * 3.0 + 1.0).sin()
            + 0.06 * (round * 8.0).sin()
            + 0.035 * (round * 21.0 + 2.0).sin()
            + 0.02 * (round * 47.0).sin();
        let at = DOME + way * square * 0.60 * ragged;
        let inside = at.clamp(super::scale::TABLE_MIN, super::scale::TABLE_MAX);
        let lift = 0.007 * (1.0 - square.powi(4)) + 0.0015;
        let map = (at - DOME) / (2.0 * 0.62) + 0.5;
        (ground::on(inside) + Vec3::Y * lift, map.to_array())
    })
}

/// How high the water stands on the table.
pub fn water(flood: f32) -> f32 {
    ground::height(ground::VALLEY_X, ground::VALLEY_Z) - 0.004 + 0.034 * flood
}
