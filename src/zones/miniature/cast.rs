//! Everything that is there, and where it is drawn from: one state, at two sizes and sometimes at
//! three. What is on the table hangs under one group in the model and under another on the set.

use std::f32::consts::TAU;

use relic::glam::Vec4;
use relic::prelude::*;

use super::fittings::{self, CORD, LAMP};
use super::ground;
use super::loft::{self, BORE, LIP, Shell};
use super::loose::{self, Pair};
use super::movers;
use super::paints::Paints;
use super::park::{self, Track};
use super::scale::{TABLE_TOP, TIMES, grown};
use super::sides::{BOATS, SKYLIGHT};
use super::small::Swatch;
use super::state::{MOUTH, PUFFS, Stage, TREE, Tree};
use crate::interact::kit::{Parts, plain};
use crate::interact::spec::{Item, Pose3};
use crate::zones::cinema::hash;
use crate::zones::guests::{Dress, Figure, Hat};

const HERE: Pose3 = Pose3::new(Vec3::ZERO, Quat::IDENTITY);
/// Length of the flex of the lamp.
const FLEX: f32 = 2.0;

/// How the guests are dressed.
const GUESTS: [Dress; 3] = [
    Dress {
        hat: Hat::Cloche,
        coat: 0x3f5a6a,
        felt: 0x8a3d36,
    },
    Dress {
        hat: Hat::Trilby,
        coat: 0x5a4a36,
        felt: 0x3a3a34,
    },
    Dress {
        hat: Hat::Bowler,
        coat: 0x2f3a4a,
        felt: 0x1c1b1e,
    },
];

/// What there is of the table at one size.
#[derive(Clone, Copy, Debug)]
struct Board {
    size: f32,
    root: NodeId,
    tram: NodeId,
    tree: NodeId,
    water: NodeId,
    boats: [NodeId; BOATS],
    puffs: [NodeId; PUFFS],
    flowers: [NodeId; 3],
    reel: NodeId,
    wheel: NodeId,
}

/// All the nodes that move.
pub struct Cast {
    boards: [Board; 2],
    pairs: Vec<Pair>,
    guests: Vec<Figure>,
    /// The player, tiny and giant.
    selves: [NodeId; 2],
    lamps: [NodeId; 2],
    bulbs: Vec<NodeId>,
    marble: NodeId,
    finger: NodeId,
    patches: Vec<NodeId>,
    meadow: [Vec<Vec4>; 3],
    bloomed: f32,
    /// What there is only in the film, in both years, and only today.
    pub film: Vec<NodeId>,
    pub today: Vec<NodeId>,
    pub wheel: NodeId,
    pub cord: NodeId,
    pub roof: NodeId,
}

fn spawn(
    scene: &mut Scene,
    group: Group,
    parts: Parts,
    paint: StandardMaterial,
    name: &str,
) -> NodeId {
    put(scene, group, &Geometry::custom(parts.mesh()), paint, name)
}

fn put(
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

/// The two boards, whose meshes are the same.
fn boards(
    scene: &mut Scene,
    paints: &Paints,
    track: &Track,
    meadow: &[Vec<Vec4>; 3],
) -> [Board; 2] {
    let stuff = &paints.stuff;
    let shared = |parts: Parts| Geometry::custom(parts.mesh());
    let ground = Geometry::custom(ground::mesh());
    let edge = Geometry::custom(ground::edge(TABLE_TOP - 0.05));
    let park: Vec<_> = (park::build(track).into_iter())
        .map(|(kind, mesh)| (paints.of(kind), Geometry::custom(mesh)))
        .collect();
    let car: Vec<_> = (movers::tram().into_iter())
        .map(|(kind, mesh)| (paints.of(kind), Geometry::custom(mesh)))
        .collect();
    let fallen = Geometry::custom(movers::fallen());
    let sponges = [0, 1].map(|kind| {
        let tree = Geometry::custom(movers::sponge(kind));
        (tree, movers::grove(track, kind))
    });
    let flowers = [Swatch::Red, Swatch::Gold, Swatch::Cream]
        .map(|swatch| Geometry::custom(movers::flower(swatch)));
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
    let tiny = loose::tiny(stuff, super::buildings::REEL_R).map(|made| {
        made.into_iter()
            .map(|(p, m)| (shared(p), m))
            .collect::<Vec<_>>()
    });
    let dust = plain(0xb8ab94, 1.0, 0.0).transparent(0.0);
    [1.0, TIMES].map(|size| {
        let root = scene.add_group("board", grown(size));
        put(scene, root, &ground, paints.ground, "ground");
        put(scene, root, &edge, paints.edge, "edge");
        for (paint, mesh) in &park {
            put(scene, root, mesh, *paint, "park");
        }
        let tram = scene.add_group_to(root, "tram", Transform::IDENTITY);
        for (paint, mesh) in &car {
            put(scene, tram, mesh, *paint, "tram");
        }
        let tree = scene.add_group_to(root, "tree", Transform::IDENTITY);
        put(scene, tree, &fallen, paints.paint, "fallen");
        for ((tree, grove), tint) in sponges.iter().zip([0xffffff, 0x9fb8a8]) {
            let paint = paints.paint.with_color_hex(tint);
            let trees = InstancedMesh::from_matrices(tree.clone(), paint, grove.clone())
                .with_name("sponge");
            scene.add_instanced_mesh_to(root, trees);
        }
        let water = put(scene, root, &flood, paints.water, "flood");
        let boats = std::array::from_fn(|k| {
            let paper = stuff.matt([0xf2efe6, 0xe8d9b0, 0xcfe0e4, 0xf0d0c6, 0xf2efe6][k % 5]);
            put(scene, root, &boat, paper.with_double_sided(true), "boat")
        });
        let puffs = std::array::from_fn(|_| put(scene, root, &puff, dust, "puff"));
        let flowers = std::array::from_fn(|k| {
            let none = vec![Mat4::from_scale(Vec3::ZERO); meadow[k].len()];
            let paint = paints.paint.with_double_sided(true);
            scene.add_instanced_mesh_to(
                root,
                InstancedMesh::from_matrices(flowers[k].clone(), paint, none)
                    .with_name("flowers")
                    .with_cast_shadow(false)
                    .with_frustum_culled(false),
            )
        });
        let [reel, wheel] = [&tiny[0], &tiny[1]].map(|made| {
            let lean = Quat::from_rotation_x(-0.7);
            let at = Transform::from_translation(super::buildings::reel_at()).with_rotation(lean);
            let group = scene.add_group_to(root, "tiny", at);
            for (mesh, paint) in made {
                put(scene, group, mesh, *paint, "tiny");
            }
            group
        });
        Board {
            size,
            root,
            tram,
            tree,
            water,
            boats,
            puffs,
            flowers,
            reel,
            wheel,
        }
    })
}

impl Cast {
    /// Makes everything that is not part of the baked loft. Returns the loose things too.
    pub fn new(
        scene: &mut Scene,
        paints: &Paints,
        shell: &Lofts,
        stage: &Stage,
    ) -> (Self, Vec<Item>) {
        let stuff = &paints.stuff;
        let meadow = [0, 1, 2].map(|k| movers::meadow(&stage.track, k));
        let boards = boards(scene, paints, &stage.track, &meadow);
        let mut film: Vec<NodeId> = boards.iter().map(|b| b.root).collect();

        // The model of the loft on the edge of the table, and the giant one round the set.
        let [tiny, _] = [1.0 / TIMES, TIMES].map(|size| {
            let root = scene.add_group("loft", grown(size));
            for (mesh, paint) in &shell.0 {
                put(scene, root, mesh, *paint, "loft");
            }
            film.push(root);
            root
        });
        let bracket = {
            let mut iron = Parts::new();
            let low = super::scale::inside(Vec3::ZERO).y - 0.004;
            for x in [0.16, 0.54] {
                iron.bent(
                    &[
                        Vec3::new(x, 0.50, 0.70),
                        Vec3::new(x, 0.66, 0.78),
                        Vec3::new(x, low - 0.03, 0.90),
                        Vec3::new(x, low, 1.06),
                    ],
                    0.008,
                    8,
                );
                iron.rod(Vec3::new(x, low, 0.77), Vec3::new(x, low, 1.08), 0.006, 6);
            }
            iron.spawn(scene, stuff.metal(0x4a4844, 0.5), "bracket", HERE)
        };
        film.push(bracket);

        let lamp = fittings::lamp(FLEX).map(|parts| Geometry::custom(parts.mesh()));
        let mut bulbs = Vec::new();
        let lamps = [1.0, TIMES].map(|size| {
            let root = scene.add_group("lamp-size", grown(size));
            let hang = Transform::from_translation(LAMP + Vec3::Y * FLEX);
            let group = scene.add_group_to(root, "lamp", hang);
            put(scene, group, &lamp[0], stuff.metal(0x3a3936, 0.5), "flex");
            let enamel = stuff.paint(0x2f5a4a).with_double_sided(true);
            let shade = put(scene, group, &lamp[1], enamel, "shade");
            if let Some(mesh) = scene.mesh_mut(shade) {
                mesh.cast_shadow = false;
            }
            let glass = plain(0xfff2d8, 0.3, 0.0).with_emissive(6.0);
            let bulb = put(scene, group, &lamp[2], glass, "bulb");
            if let Some(mesh) = scene.mesh_mut(bulb) {
                mesh.cast_shadow = false;
            }
            bulbs.push(bulb);
            if size > 1.0 {
                film.push(root);
            }
            group
        });
        let cord = fittings::cord().spawn(
            scene,
            stuff.matt(0xb39d74),
            "cord",
            Pose3::new(CORD, Quat::IDENTITY),
        );
        let wheel = fittings::helm(scene, paints);
        fittings::hook(scene, paints);
        fittings::rack(scene, paints);

        let body = fittings::somebody().map(|parts| Geometry::custom(parts.mesh()));
        let coats = [
            stuff.paint(0xe8b81e).with_double_sided(true),
            stuff.paint(0x2f4a3a),
            stuff.matt(0xd9a883),
        ];
        let selves = [1.0 / TIMES, TIMES].map(|size| {
            let root = scene.add_group("self-size", grown(size));
            film.push(root);
            let group = scene.add_group_to(root, "self", Transform::IDENTITY);
            for (mesh, paint) in body.iter().zip(coats) {
                put(scene, group, mesh, paint, "self");
            }
            group
        });
        let finger = scene.add_group("finger", Transform::IDENTITY.with_uniform_scale(TIMES));
        for (parts, paint) in fittings::finger()
            .into_iter()
            .zip([stuff.matt(0xd9a883), stuff.paint(0xe8b81e)])
        {
            spawn(scene, finger, parts, paint, "finger");
        }

        let marble = {
            let mut glass = Parts::new();
            glass.egg(Vec3::splat(0.011), Vec3::ZERO, Quat::IDENTITY);
            glass.spawn(scene, stuff.paint(0x2a6fb0), "marble", HERE)
        };
        let patches = mouth(scene, paints);
        film.push(marble);

        let guests: Vec<Figure> = (GUESTS.iter().zip(&stage.guests))
            .map(|(dress, manner)| Figure::new(scene, stuff, *dress, manner))
            .collect();
        film.extend(guests.iter().flat_map(Figure::nodes));
        let (items, pairs) = loose::build(scene, stuff);

        // Today the table is bare ground.
        let ruin = scene.add_group("ruin", Transform::IDENTITY);
        put(
            scene,
            ruin,
            &Geometry::custom(ground::mesh()),
            paints.worn,
            "ground",
        );
        put(
            scene,
            ruin,
            &Geometry::custom(ground::edge(TABLE_TOP - 0.05)),
            paints.edge,
            "edge",
        );
        let cast = Self {
            boards,
            pairs,
            guests,
            selves,
            lamps,
            bulbs,
            marble,
            finger,
            patches,
            meadow,
            bloomed: -1.0,
            film,
            today: vec![ruin],
            wheel,
            cord,
            roof: tiny,
        };
        (cast, items)
    }

    /// Draws `stage`.
    pub fn draw(&mut self, scene: &mut Scene, stage: &Stage) {
        for board in &self.boards {
            board.draw(scene, stage);
        }
        for (index, pair) in self.pairs.iter().enumerate() {
            pair.draw(scene, stage, index);
        }
        for (figure, manner) in self.guests.iter().zip(&stage.guests) {
            figure.pose(scene, &manner.posture());
        }
        for me in self.selves {
            if let (Some(node), Some((feet, yaw))) = (scene.transform_mut(me), stage.player) {
                node.position = feet;
                node.rotation = Quat::from_rotation_y(yaw);
            }
        }
        for lamp in self.lamps {
            if let Some(node) = scene.transform_mut(lamp) {
                node.rotation = Quat::from_rotation_z(stage.shake.x)
                    * Quat::from_rotation_x(stage.shake.x * 0.6);
            }
        }
        for bulb in &self.bulbs {
            if let Some(paint) = scene.material_mut(*bulb) {
                paint.emissive = 6.0 * stage.lamp;
            }
        }
        if let Some(node) = scene.transform_mut(self.marble) {
            let z = super::scale::TABLE_MAX.y - 0.02;
            let x = -0.75 + 0.62 * stage.marble.0;
            node.position = stage
                .rocked
                .place(Vec3::new(x, ground::height(x, z) + 0.009, z));
            node.rotation = Quat::from_rotation_z(-stage.marble.0 * 56.0);
        }
        self.tap(scene, stage);
        for (index, patch) in self.patches.iter().enumerate() {
            // The paint gives way to the real thing from the middle outwards.
            let gone = stage.mouth * (self.patches.len() as f32 + 0.5) > index as f32 + 0.5;
            if scene.graph().world_visible(*patch) == gone {
                scene.set_visible(*patch, !gone);
            }
        }
        if (stage.bloom - self.bloomed).abs() > 1e-4 {
            self.bloomed = stage.bloom;
            self.grow(scene, stage.bloom);
        }
        for (index, light) in scene.spot_lights_mut().iter_mut().enumerate() {
            if let Some(full) = super::LIGHTS.get(index) {
                let own = if index < 2 { stage.lamp } else { 1.0 };
                let year = if stage.film { full.film } else { full.today };
                light.intensity = year * own;
            }
        }
    }

    /// The finger on the skylight.
    fn tap(&self, scene: &mut Scene, stage: &Stage) {
        let far = stage.sides.finger();
        scene.set_visible(self.finger, far.is_some());
        let (Some(far), Some(node)) = (far, scene.transform_mut(self.finger)) else {
            return;
        };
        let lean = Quat::from_rotation_z(-0.42) * Quat::from_rotation_x(0.18);
        node.rotation = lean;
        node.position = SKYLIGHT + Vec3::Y * 0.16 + lean * Vec3::Y * (far * 2.2);
    }

    /// The meadow as it comes up while the colour spreads.
    fn grow(&self, scene: &mut Scene, bloom: f32) {
        let from = super::state::POURS_AT;
        for board in &self.boards {
            for (node, meadow) in board.flowers.iter().zip(&self.meadow) {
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
                    let up = k * (1.0 + 0.35 * (k * std::f32::consts::PI).sin());
                    let turn = Quat::from_rotation_y(index as f32 * 2.4)
                        * Quat::from_rotation_x(0.25 * (index as f32).sin());
                    *matrix =
                        Mat4::from_scale_rotation_translation(Vec3::splat(flower.w * up), turn, at);
                });
            }
        }
    }
}

impl Board {
    fn draw(&self, scene: &mut Scene, stage: &Stage) {
        let place = |scene: &mut Scene, node: NodeId, at: Vec3, turn: Quat, size: Vec3| {
            if let Some(node) = scene.transform_mut(node) {
                (node.position, node.rotation, node.scale) = (at, turn, size);
            }
        };
        let root = stage.rocked.transform(self.size);
        place(scene, self.root, root.position, root.rotation, root.scale);
        let (at, turn) = stage.car();
        place(scene, self.tram, at, turn, Vec3::ONE);
        let rolled = stage.rolled();
        let shaken = match stage.tree {
            Tree::Across(shaken) => shaken * (stage.time * 38.0).sin() * 0.05,
            _ => 0.0,
        };
        let away = rolled * rolled * (3.0 - 2.0 * rolled);
        let lies = TREE + Vec2::new(0.30, 0.10) * away;
        let at = ground::on(lies) + Vec3::Y * (0.012 + 0.05 * (away * std::f32::consts::PI).sin());
        let turn = Quat::from_rotation_y(away * 0.9 + shaken) * Quat::from_rotation_z(-away * 5.2);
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
            let x = -1.25 + 2.35 * along;
            let z = ground::VALLEY_Z + 0.075 * (along * 9.0 + k as f32 * 2.1).sin();
            let bob = 0.0016 * (stage.time * 2.1 + k as f32).sin();
            let ends = (along.min(1.0 - along) * 14.0).min(1.0);
            place(
                scene,
                *boat,
                Vec3::new(x, level + bob - 0.002, z),
                Quat::from_rotation_y((along * 9.0 + k as f32 * 2.1).cos() * -0.3)
                    * Quat::from_rotation_x((stage.time * 1.7 + k as f32).sin() * 0.06),
                Vec3::splat(1.5 * ends),
            );
        }
        for (node, puff) in self.puffs.iter().zip(&stage.puffs) {
            let life = puff.age / 1.6;
            let here = puff.size > 0.0 && life < 1.0;
            scene.set_visible(*node, here);
            if here {
                let r = 0.05 + 0.16 * puff.size * (1.0 - (1.0 - life).powi(3));
                place(
                    scene,
                    *node,
                    puff.at + Vec3::Y * (0.05 * life),
                    Quat::from_rotation_y(life),
                    Vec3::new(r, r * 0.45, r),
                );
                if let Some(paint) = scene.material_mut(*node) {
                    paint.opacity = 0.34 * puff.size.min(1.0) * (1.0 - life).powi(2);
                }
            }
        }
        scene.set_visible(self.reel, !stage.taken);
        scene.set_visible(self.wheel, stage.taken);
    }
}

/// How high the water stands on the table.
pub fn water(flood: f32) -> f32 {
    ground::height(ground::VALLEY_X, ground::VALLEY_Z) - 0.004 + 0.034 * flood
}

/// The mouth that is painted on the wall, in rings, the innermost first.
fn mouth(scene: &mut Scene, paints: &Paints) -> Vec<NodeId> {
    const RINGS: usize = 9;
    let paint = paints.tube;
    (0..RINGS)
        .map(|k| {
            let r = |k: usize| BORE * 1.03 * k as f32 / RINGS as f32;
            let mut ring = Parts::new();
            ring.sheet(40, 1, |u, v| {
                let a = u * TAU;
                let d = r(k) + (r(k + 1) - r(k)) * v;
                let at = Vec3::new(-0.012, d * a.sin(), d * a.cos());
                (at, [a * 0.8, 1.0 / (0.25 + d)])
            });
            ring.spawn(
                scene,
                paint.with_double_sided(true),
                "painted-mouth",
                Pose3::new(MOUTH, Quat::IDENTITY),
            )
        })
        .collect()
}

/// The meshes of the loft that the tiny one and the giant one are made of.
pub struct Lofts(pub Vec<(Geometry, StandardMaterial)>);

/// Puts the loft itself in the scene, and keeps what the other two are made of.
pub fn raise(scene: &mut Scene, paints: &Paints, shell: Shell) -> Lofts {
    let Shell {
        floor,
        lining,
        plaster,
        beams,
        frame,
        back,
        ..
    } = shell;
    let mut kept = Vec::new();
    for (parts, paint, name) in [
        (floor, paints.floor, "floor"),
        (lining, paints.lining, "lining"),
        (plaster, paints.plaster, "plaster"),
        (beams, paints.beams, "beams"),
        (frame, paints.frame, "frame"),
    ] {
        let mesh = Geometry::custom(parts.mesh());
        scene.add(Mesh::new(mesh.clone(), paint).with_name(name));
        kept.push((mesh, paint));
    }
    back.spawn(scene, paints.plaster, "back", HERE);
    loft::trestle().spawn(scene, paints.beams, "trestle", HERE);
    loft::bench().spawn(scene, paints.lining, "bench", HERE);
    for (a, b) in [(LIP + Vec3::Z * 2.4, LIP), (MOUTH, MOUTH + Vec3::X * 2.4)] {
        let mesh = Geometry::custom(loft::tube(a, b, BORE));
        scene.add(Mesh::new(mesh, paints.tube).with_name("bore"));
    }
    Lofts(kept)
}

/// The panes of the window, which nothing baked may see.
pub fn glaze(scene: &mut Scene, paints: &Paints) {
    let mesh = Mesh::new(Geometry::custom(loft::panes()), paints.pane)
        .with_name("panes")
        .with_cast_shadow(false);
    scene.add(mesh);
}
